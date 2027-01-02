//! Small features for which Tauri has no API. Call them on the main thread.

use std::path::Path;

/// Plays the alert sound of the OS.
pub fn beep() {
    #[cfg(target_os = "macos")]
    objc2_app_kit::NSBeep();

    #[cfg(windows)]
    // SAFETY: MessageBeep has no preconditions.
    unsafe {
        use windows_sys::Win32::{
            System::Diagnostics::Debug::MessageBeep, UI::WindowsAndMessaging::MB_OK,
        };
        MessageBeep(MB_OK);
    }

    #[cfg(target_os = "linux")]
    if let Some(display) = gtk::gdk::Display::default() {
        display.beep();
    }
}

/// Adds the file to the recent documents of the OS (Dock / Jump List).
pub fn add_recent_document(path: &Path) {
    #[cfg(target_os = "macos")]
    if let (Some(mtm), Some(path)) = (objc2::MainThreadMarker::new(), path.to_str()) {
        use objc2_app_kit::NSDocumentController;
        use objc2_foundation::{NSString, NSURL};

        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSDocumentController::sharedDocumentController(mtm).noteNewRecentDocumentURL(&url);
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::{SHARD_PATHW, SHAddToRecentDocs};

        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: `wide` is a null-terminated UTF-16 string, as SHARD_PATHW
        // requires, and outlives the call.
        unsafe { SHAddToRecentDocs(SHARD_PATHW as u32, wide.as_ptr().cast()) };
    }

    #[cfg(target_os = "linux")]
    let _ = path;
}
