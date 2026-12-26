#![windows_subsystem = "windows"]
mod sprites;
mod startup;
mod state;
mod tray;
mod window;

use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, SetTimer, TranslateMessage, MSG,
};

fn main() {
    let (width, height, sprite_bank) = match sprites::SpriteBank::load() {
        Ok(data) => data,
        Err(err) => {
            eprintln!("sprite loading error: {err}");
            return;
        }
    };

    let width = width as i32;
    let height = height as i32;

    // Get initial bottom-right position and create app state
    let (x, y) = window::bottom_right_pos(width, height);
    let mut app = Box::new(state::BearApp::new(width, height, sprite_bank, x, y));

    let hwnd = match window::create_bear_window(width, height, x, y) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("window error: {err}");
            return;
        }
    };

    let first_frame = app.sprites.frames_for(app.state)[0].clone();
    if let Err(err) =
        window::render_bgra_to_window(hwnd, &first_frame, width, height, Some((x, y)))
    {
        eprintln!("render error: {err}");
        return;
    }

    // Attach app state pointer to window so wnd_proc can access it
    window::attach_app(hwnd, app.as_mut());

    // Add the icon to the Windows system tray
    tray::add_tray_icon(hwnd);

    unsafe {
        // Start animation timer using the delay for the initial state
        let _ = SetTimer(hwnd, 1, app.frame_delay_ms(), None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = KillTimer(hwnd, 1);
    }
}