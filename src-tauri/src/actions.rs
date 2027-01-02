//! What the keyboard shortcuts and the menu of macOS do.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, Theme};
use tauri_plugin_dialog::DialogExt;

use crate::{MAIN_WINDOW, files, i18n::t, settings::Settings};

/// Used for the filter of the open dialog only. Images with other extensions
/// can be opened as well (see sniff.rs).
#[cfg(not(target_os = "macos"))]
const IMAGE_EXTENSIONS: &[&str] = &[
    "apng", "avif", "bmp", "gif", "icns", "ico", "jpe", "jpeg", "jpg", "jxl", "png", "svg", "tif",
    "tiff", "webp",
];

/// The names are also used as menu item ids and by src/shortcuts.ts.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Open,
    Next,
    Prev,
    Remove,
    ToggleGrid,
    ToggleDarkMode,
    ToggleFullscreen,
    Minimize,
    Close,
    Support,
    About,
}

impl Action {
    #[cfg(target_os = "macos")]
    pub fn from_id(id: &str) -> Option<Self> {
        serde_json::from_value(id.into()).ok()
    }
}

pub fn run(app: &AppHandle, action: Action) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return Ok(());
    };

    match action {
        Action::Open => show_open_dialog(app),
        Action::Next => app.emit("next", ())?,
        Action::Prev => app.emit("prev", ())?,
        Action::Remove => app.emit("remove", ())?,
        Action::ToggleGrid => app.emit("toggle-grid", ())?,
        Action::ToggleDarkMode => toggle_dark_mode(app)?,
        Action::ToggleFullscreen => window.set_fullscreen(!window.is_fullscreen()?)?,
        Action::Minimize => window.minimize()?,
        Action::Close => window.close()?,
        Action::Support => {
            use tauri_plugin_opener::OpenerExt;
            if let Err(err) = app.opener().open_url(
                "https://github.com/sprout2000/leafview/#readme",
                None::<&str>,
            ) {
                eprintln!("{err}");
            }
        }
        Action::About => show_about(app),
    }

    Ok(())
}

pub fn theme(dark_mode: bool) -> Theme {
    if dark_mode { Theme::Dark } else { Theme::Light }
}

fn toggle_dark_mode(app: &AppHandle) -> tauri::Result<()> {
    let settings = app.state::<Settings>();
    settings.update(|values| values.dark_mode = !values.dark_mode);
    let dark_mode = settings.get().dark_mode;

    app.set_theme(Some(theme(dark_mode)));

    #[cfg(target_os = "macos")]
    crate::menu::set_dark_mode(app, dark_mode)?;

    Ok(())
}

/// Shows the dialog to open an image, starting in the folder opened last time.
fn show_open_dialog(app: &AppHandle) {
    // The folder may have been moved or deleted since then.
    let dir = app
        .state::<Settings>()
        .get()
        .last_dir
        .filter(|dir| dir.is_dir())
        .or_else(|| app.path().picture_dir().ok());

    let mut dialog = app.dialog().file().set_title(t("Select an image"));
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        dialog = dialog.set_parent(&window);
    }
    if let Some(dir) = dir {
        dialog = dialog.set_directory(dir);
    }
    // The dialog of macOS has no way to switch filters, so a filter would
    // make images with other extensions impossible to open.
    #[cfg(not(target_os = "macos"))]
    {
        dialog = dialog
            .add_filter(t("Image files"), IMAGE_EXTENSIONS)
            .add_filter(t("All files"), &["*"]);
    }

    let app = app.clone();
    dialog.pick_file(move |file| {
        if let Some(path) = file.and_then(|file| file.into_path().ok()) {
            open_file(&app, path);
        }
    });
}

/// The file to open, kept until the frontend takes it. On launch, the
/// frontend is not ready to listen for events yet.
#[derive(Default)]
pub struct PendingFile(pub std::sync::Mutex<Option<PathBuf>>);

/// Makes the frontend show the file, if it is an image.
pub fn open_file(app: &AppHandle, path: PathBuf) {
    if files::format_of(Path::new(&path)).is_none() {
        return;
    }
    *app.state::<PendingFile>().0.lock().unwrap() = Some(path);
    let _ = app.emit("open", ());
}

#[cfg(target_os = "macos")]
fn show_about(_app: &AppHandle) {
    if let Some(mtm) = objc2::MainThreadMarker::new() {
        objc2_app_kit::NSApplication::sharedApplication(mtm).orderFrontStandardAboutPanel(None);
    }
}

#[cfg(not(target_os = "macos"))]
fn show_about(app: &AppHandle) {
    let info = app.package_info();
    // Set by scripts/package.mjs, so missing in development.
    let build = option_env!("LEAFVIEW_BUILD_NUMBER")
        .map(|number| format!(" ({number})"))
        .unwrap_or_default();
    let mut dialog = app
        .dialog()
        .message(format!(
            "v{}{build}\nTauri v{}\n© 2020-present sprout2000",
            info.version,
            tauri::VERSION
        ))
        .title("LeafView");
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        dialog = dialog.parent(&window);
    }
    dialog.show(|_| {});
}
