use std::mem::size_of;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    ExtractIconW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, SetForegroundWindow,
    TrackPopupMenu, HICON, IDI_APPLICATION, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
};

pub const WM_TRAYICON: u32 = WM_APP + 1;

// Menu item IDs
pub const IDM_IDLE: usize = 1001;
pub const IDM_WALK: usize = 1002;
pub const IDM_TYPING: usize = 1003;
pub const IDM_SLEEP: usize = 1004;
pub const IDM_STARTUP: usize = 1006;
pub const IDM_QUIT: usize = 1005;

const TRAY_ICON_ID: u32 = 1;

/// Loads the first embedded icon directly from the running executable.
fn load_tray_icon() -> HICON {
    unsafe {
        if let Ok(exe_path) = std::env::current_exe() {
            let wide_path: Vec<u16> = exe_path
                .to_string_lossy()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();

            if let Ok(module) = GetModuleHandleW(None) {
                let hinstance = HINSTANCE(module.0);
                let icon = ExtractIconW(hinstance, PCWSTR(wide_path.as_ptr()), 0);
                if !icon.is_invalid() && icon.0 != 1 as _ {
                    return icon;
                }
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

/// Adds the bear icon to the Windows system tray.
pub fn add_tray_icon(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: load_tray_icon(),
        ..Default::default()
    };

    // Set hover tooltip text ("Rusty Bear")
    let tip = "Rusty Bear";
    for (i, ch) in tip.encode_utf16().enumerate().take(nid.szTip.len() - 1) {
        nid.szTip[i] = ch;
    }

    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

/// Removes the bear icon from the Windows system tray on exit.
pub fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };

    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

/// Displays the right-click context menu at the cursor position.
pub fn show_context_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        let _ = AppendMenuW(menu, MF_STRING, IDM_IDLE, w!("Idle"));
        let _ = AppendMenuW(menu, MF_STRING, IDM_WALK, w!("Walk"));
        let _ = AppendMenuW(menu, MF_STRING, IDM_TYPING, w!("Typing"));
        let _ = AppendMenuW(menu, MF_STRING, IDM_SLEEP, w!("Sleep"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let startup_flags = if crate::startup::is_startup_enabled().unwrap_or(false){
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING | MF_UNCHECKED
        };
        let _ = AppendMenuW(menu, startup_flags, IDM_STARTUP, w!("Launch on Startup"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, IDM_QUIT, w!("Quit"));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);

        // Required so the menu closes properly when clicking outside
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
    }
}