// Prevents an additional console window on Windows in release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod convert;
mod files;
mod folder;
mod i18n;
#[cfg(target_os = "macos")]
mod menu;
mod platform;
mod protocol;
mod settings;
mod sniff;
mod thumbnails;
mod watcher;

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::Deserialize;
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    webview::PageLoadEvent, window::Color,
};
use tauri_plugin_window_state::StateFlags;

use actions::{Action, PendingFile};
use folder::Folder;
use settings::Settings;
use watcher::DirWatcher;

const MAIN_WINDOW: &str = "main";
const WIDTH: f64 = 960.0;
const HEIGHT: f64 = 640.0;

#[tauri::command]
fn run_action(app: AppHandle, action: Action) -> tauri::Result<()> {
    actions::run(&app, action)
}

#[tauri::command]
fn messages() -> &'static i18n::Messages {
    &i18n::MESSAGES
}

/// Returns the file that the app was asked to open, if there is one.
#[tauri::command]
fn take_pending_file(pending: State<PendingFile>) -> Option<PathBuf> {
    pending.0.lock().unwrap().take()
}

#[tauri::command(async)]
fn is_image(path: PathBuf) -> bool {
    files::format_of(&path).is_some()
}

#[tauri::command(async)]
fn is_animated(path: PathBuf) -> bool {
    files::format_of(&path).is_some_and(|format| sniff::is_animated(&path, format).unwrap_or(false))
}

/// Returns the images in the folder of `path`, or None if there are none or
/// the folder cannot be read.
#[tauri::command(async)]
fn read_folder(path: PathBuf) -> Option<Folder> {
    Folder::of(&path).ok()?
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Next,
    Prev,
}

/// Returns the image next to `path`, or None as `read_folder` does.
#[tauri::command(async)]
fn neighbor(path: String, direction: Direction) -> Option<String> {
    let folder = Folder::of(Path::new(&path)).ok()??;
    let image = match direction {
        Direction::Next => folder.next(&path),
        Direction::Prev => folder.prev(&path),
    };
    Some(image.to_string())
}

/// Returns the image to show after the removal, or None if there is none.
#[tauri::command(async)]
fn move_to_trash(app: AppHandle, path: PathBuf) -> Result<Option<String>, String> {
    #[allow(unused_mut)]
    let mut context = trash::TrashContext::default();
    // The default asks for the permission to control Finder.
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        context.set_delete_method(DeleteMethod::NsFileManager);
    }

    // If the file is already gone, just go on to the next image.
    if path.exists() {
        context.delete(&path).map_err(|err| err.to_string())?;
        let _ = app.run_on_main_thread(platform::beep);
    }

    Ok(read_folder(path).map(Folder::into_current))
}

/// Called when another image is shown, or none (an empty path).
#[tauri::command]
fn set_current_image(
    window: WebviewWindow,
    settings: State<Settings>,
    watcher: State<Mutex<DirWatcher>>,
    path: PathBuf,
) -> tauri::Result<()> {
    let mut watcher = watcher.lock().unwrap();

    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        watcher.close();
        return window.set_title("LeafView");
    };

    window.set_title(&name.to_string_lossy())?;
    platform::add_recent_document(&path);
    settings.update(|values| values.last_dir = Some(dir.to_path_buf()));

    let app = window.app_handle().clone();
    if let Err(err) = watcher.watch(dir, move || {
        let _ = app.emit("dir-changed", ());
    }) {
        eprintln!("{}: {err}", dir.display());
    }

    Ok(())
}

fn create_window(app: &AppHandle, dark_mode: bool) -> tauri::Result<WebviewWindow> {
    let background = if dark_mode {
        Color(0x1e, 0x1e, 0x1e, 0xff)
    } else {
        Color(0xf6, 0xf6, 0xf6, 0xff)
    };

    WebviewWindowBuilder::new(app, MAIN_WINDOW, WebviewUrl::default())
        .title("LeafView")
        .inner_size(WIDTH, HEIGHT)
        .min_inner_size(WIDTH, HEIGHT)
        .theme(Some(actions::theme(dark_mode)))
        .background_color(background)
        // Shown when the page is ready, not to flash an empty window.
        .visible(false)
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .build()
}

/// Returns the file given on the command line (Windows and Linux).
fn file_from_args() -> Option<PathBuf> {
    let arg = std::env::args_os().skip(1).last()?;

    // Linux desktops may pass a URL.
    if let Some(path) = arg
        .to_str()
        .filter(|arg| arg.starts_with("file://"))
        .and_then(|arg| url::Url::parse(arg).ok()?.to_file_path().ok())
    {
        return Some(path);
    }

    std::path::absolute(Path::new(&arg)).ok()
}

fn main() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE | StateFlags::MAXIMIZED)
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol(protocol::SCHEME, protocol::handle)
        .manage(PendingFile::default())
        .manage(Mutex::<DirWatcher>::default())
        .invoke_handler(tauri::generate_handler![
            run_action,
            messages,
            take_pending_file,
            is_image,
            is_animated,
            read_folder,
            neighbor,
            move_to_trash,
            set_current_image,
        ])
        .setup(|app| {
            let app = app.handle();
            let settings = Settings::load(app)?;
            let dark_mode = settings.get().dark_mode;
            app.manage(settings);

            #[cfg(target_os = "macos")]
            app.set_menu(menu::create(app, dark_mode)?)?;

            if let Some(path) = file_from_args() {
                actions::open_file(app, path);
            }

            create_window(app, dark_mode)?;
            Ok(())
        });

    #[cfg(target_os = "macos")]
    let builder = builder
        .enable_macos_default_menu(false)
        .on_menu_event(menu::handle_event);

    builder
        .build(tauri::generate_context!())
        .expect("error while building LeafView")
        .run(|_app, _event| {
            // Files opened from Finder or dropped on the Dock icon.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = _event
                && let Some(path) = urls.last().and_then(|url| url.to_file_path().ok())
            {
                if let Some(window) = _app.get_webview_window(MAIN_WINDOW) {
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
                actions::open_file(_app, path);
            }
        });
}
