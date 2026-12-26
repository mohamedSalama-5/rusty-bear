use std::mem::size_of;
use std::ptr::null_mut;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetWindowLongPtrW, GetWindowRect, PostQuitMessage,
    RegisterClassW, SetTimer, SetWindowLongPtrW, SystemParametersInfoW, UpdateLayeredWindow,
    GWLP_USERDATA, HTCAPTION, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ULW_ALPHA,
    WINDOW_EX_STYLE, WM_COMMAND, WM_DESTROY, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_NCHITTEST,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    LoadIconW,
};

use crate::sprites::BearState;
use crate::state::BearApp;
use crate::tray;

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTCAPTION as isize),

        WM_TIMER => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BearApp };
            if !ptr.is_null() {
                let app = unsafe { &mut *ptr };
                let prev_state = app.state;
                let prev_falling = app.falling;
                let (min_x, max_x, ground_y) = work_area_bounds(app.width, app.height);
                let (w, h) = (app.width, app.height);

                if !app.falling && is_typing_key_pressed() {
                    app.on_typing_activity();
                }
                let (frame, new_pos) = app.tick(min_x, max_x, ground_y);
                let _ = render_bgra_to_window(hwnd, frame, w, h, new_pos);

                // Update timer interval when state or falling status changes
                if app.state != prev_state || app.falling != prev_falling {
                    unsafe {
                        let _ = SetTimer(hwnd, 1, app.frame_delay_ms(), None);
                    }
                }
            }
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BearApp };
            if !ptr.is_null() {
                let app = unsafe { &mut *ptr };
                let (_, _, ground_y) = work_area_bounds(app.width, app.height);

                // Sync the dragged window position and start falling if above ground
                let mut rect = RECT::default();
                if unsafe { GetWindowRect(hwnd, &mut rect) }.is_ok() {
                    app.x = rect.left;
                    app.y = rect.top;
                }
                app.release_drag(ground_y);
                unsafe {
                    let _ = SetTimer(hwnd, 1, app.frame_delay_ms(), None);
                }
            }
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BearApp };
            if !ptr.is_null() {
                let app = unsafe { &mut *ptr };
                // Sync the dragged window position so walking starts from here
                let mut rect = RECT::default();
                if unsafe { GetWindowRect(hwnd, &mut rect) }.is_ok() {
                    app.x = rect.left;
                    app.y = rect.top;
                }
                app.set_state(BearState::Idle);
                unsafe {
                    let _ = SetTimer(hwnd, 1, app.frame_delay_ms(), None);
                }
            }
            LRESULT(0)
        }
        // Handle right-click on the system tray icon
        tray::WM_TRAYICON => {
            let event = (lparam.0 & 0xFFFF) as u32;
            if event == WM_RBUTTONUP {
                tray::show_context_menu(hwnd);
            }
            LRESULT(0)
        }
        // Handle clicks on tray context menu items
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BearApp };
            if !ptr.is_null() {
                let app = unsafe { &mut *ptr };
                match cmd {
                    tray::IDM_IDLE => app.set_state(BearState::Idle),
                    tray::IDM_WALK => app.set_state(BearState::Walking),
                    tray::IDM_TYPING => app.set_state(BearState::Typing),
                    tray::IDM_SLEEP => app.set_state(BearState::Sleeping),
                    tray::IDM_QUIT => unsafe { PostQuitMessage(0) },
                    _ => {}
                }
                unsafe {
                    let _ = SetTimer(hwnd, 1, app.frame_delay_ms(), None);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            tray::remove_tray_icon(hwnd);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub fn attach_app(hwnd: HWND, app: *mut BearApp) {
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, app as isize);
    }
}

pub fn bottom_right_pos(width: i32, height: i32) -> (i32, i32) {
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };

    if ok.is_ok() {
        (rect.right - width, rect.bottom - height)
    } else {
        (200, 200)
    }
}

/// Returns `(min_x, max_x, ground_y)` within the primary monitor work area.
fn work_area_bounds(width: i32, height: i32) -> (i32, i32, i32) {
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };

    if ok.is_ok() {
        (rect.left, rect.right - width, rect.bottom - height)
    } else {
        (0, 1200, 600)
    }
}

pub fn create_bear_window(width: i32, height: i32, x: i32, y: i32) -> Result<HWND, String> {
    unsafe {
        let module =
            GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
        let hinstance = HINSTANCE(module.0);
        let class_name = w!("RustyBearClass");
        // Load the embedded application icon (resource ID 1 from winres/build.rs)
        let app_icon = LoadIconW(hinstance, windows::core::PCWSTR(1 as *const u16))
            .unwrap_or_default();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            hIcon: app_icon,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let ex_style: WINDOW_EX_STYLE = WS_EX_LAYERED | WS_EX_TOPMOST;
        CreateWindowExW(
            ex_style,
            class_name,
            w!("Rusty Bear"),
            WS_POPUP | WS_VISIBLE,
            x,
            y,
            width,
            height,
            None,
            None,
            None,
            None,
        )
            .map_err(|e| format!("CreateWindowExW failed: {e}"))
    }
}

pub fn render_bgra_to_window(
    hwnd: HWND,
    bgra: &[u8],
    width: i32,
    height: i32,
    pos: Option<(i32, i32)>,
) -> Result<(), String> {
    let expected = (width as usize) * (height as usize) * 4;
    if bgra.len() != expected {
        return Err(format!(
            "bgra len mismatch: got {}, expected {expected}",
            bgra.len()
        ));
    }

    unsafe {
        let mem_dc = CreateCompatibleDC(None);
        if mem_dc.is_invalid() {
            return Err("CreateCompatibleDC(mem) failed".into());
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits_ptr: *mut core::ffi::c_void = null_mut();
        let dib = match CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0) {
            Ok(d) => d,
            Err(e) => {
                let _ = DeleteDC(mem_dc);
                return Err(format!("CreateDIBSection failed: {e}"));
            }
        };

        if bits_ptr.is_null() {
            let _ = DeleteObject(dib);
            let _ = DeleteDC(mem_dc);
            return Err("DIB bits pointer is null".into());
        }

        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits_ptr as *mut u8, expected);
        let old_obj = SelectObject(mem_dc, dib);

        let pt_src = POINT { x: 0, y: 0 };
        let pt_dst = pos.map(|(x, y)| POINT { x, y });
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let res = UpdateLayeredWindow(
            hwnd,
            None,
            pt_dst.as_ref().map(|p| p as *const POINT),
            Some(&size),
            mem_dc,
            Some(&pt_src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);

        res.map_err(|e| format!("UpdateLayeredWindow failed: {e}"))
    }
}
/// Returns true if any common typing key is currently pressed.
fn is_typing_key_pressed() -> bool {
    unsafe {
        // Letters A-Z, digits 0-9, Space, Enter, Backspace
        for vk in 0x30..=0x5A {
            if (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 {
                return true;
            }
        }
        for vk in [0x08, 0x0D, 0x20] {
            if (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 {
                return true;
            }
        }
    }
    false
}