//! The menu bar of macOS. Windows and Linux have no menu.

use tauri::{
    AppHandle, Wry,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
};

use crate::{
    actions::{self, Action},
    i18n::t,
};

const DARK_MODE: &str = "toggle-dark-mode";
const VIEW: &str = "view";

fn item(app: &AppHandle, id: &str, label: &str, key: Option<&str>) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, t(label), true, key)
}

pub fn create(app: &AppHandle, dark_mode: bool) -> tauri::Result<Menu<Wry>> {
    let separator = || PredefinedMenuItem::separator(app);

    let app_menu = Submenu::with_items(
        app,
        "LeafView",
        true,
        &[
            &item(app, "about", "About LeafView", Some("Cmd+I"))?,
            &separator()?,
            &PredefinedMenuItem::hide(app, Some(t("Hide LeafView")))?,
            &PredefinedMenuItem::hide_others(app, Some(t("Hide Others")))?,
            &PredefinedMenuItem::show_all(app, Some(t("Show All")))?,
            &separator()?,
            &PredefinedMenuItem::quit(app, Some(t("Quit LeafView")))?,
        ],
    )?;

    let file = Submenu::with_items(
        app,
        t("File"),
        true,
        &[
            &item(app, "open", "Open...", Some("Cmd+O"))?,
            &separator()?,
            &item(app, "remove", "Move to Trash", Some("Delete"))?,
            &separator()?,
            &PredefinedMenuItem::close_window(app, Some(t("Close")))?,
        ],
    )?;

    let view = Submenu::with_id_and_items(
        app,
        VIEW,
        t("View"),
        true,
        &[
            &item(app, "next", "Next Image", Some("J"))?,
            &item(app, "prev", "Prev Image", Some("K"))?,
            &item(app, "toggle-grid", "Toggle Grid View", Some("H"))?,
            &separator()?,
            &CheckMenuItem::with_id(
                app,
                DARK_MODE,
                t("Toggle Dark Mode"),
                true,
                dark_mode,
                Some("Cmd+T"),
            )?,
            &separator()?,
            &PredefinedMenuItem::fullscreen(app, Some(t("Toggle Fullscreen")))?,
        ],
    )?;

    let window = Submenu::with_items(
        app,
        t("Window"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some(t("Minimize")))?,
            &PredefinedMenuItem::maximize(app, Some(t("Zoom")))?,
            &separator()?,
            &PredefinedMenuItem::bring_all_to_front(app, Some(t("Bring All to Front")))?,
        ],
    )?;

    let help = Submenu::with_items(
        app,
        t("Help"),
        true,
        &[&item(app, "support", "Support URL...", None)?],
    )?;

    Menu::with_items(app, &[&app_menu, &file, &view, &window, &help])
}

pub fn handle_event(app: &AppHandle, event: MenuEvent) {
    if let Some(action) = Action::from_id(event.id().as_ref())
        && let Err(err) = actions::run(app, action)
    {
        eprintln!("{err}");
    }
}

pub fn set_dark_mode(app: &AppHandle, dark_mode: bool) -> tauri::Result<()> {
    if let Some(menu) = app.menu()
        && let Some(view) = menu.get(VIEW)
        && let Some(view) = view.as_submenu()
        && let Some(item) = view.get(DARK_MODE)
        && let Some(item) = item.as_check_menuitem()
    {
        item.set_checked(dark_mode)?;
    }
    Ok(())
}
