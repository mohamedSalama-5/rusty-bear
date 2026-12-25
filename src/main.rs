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

    let mut app = Box::new(state::BearApp::new(width, height, sprite_bank));

    let (x, y) = window::bottom_right_pos(width, height);
    let hwnd = match window::create_bear_window(width, height, x, y) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("window error: {err}");
            return;
        }
    };

    let first_frame = app.sprites.frames_for(app.state)[0].clone();
    if let Err(err) = window::render_bgra_to_window(hwnd, &first_frame, width, height, Some((x, y))) {
        eprintln!("render error: {err}");
        return;
    }

    // ربط بيانات الدب بالنافذة عشان wnd_proc تقدر تقرأها وتحدّثها
    window::attach_app(hwnd, app.as_mut());
    // Add the icon to the Windows system tray
    tray::add_tray_icon(hwnd);

    unsafe {
        // تشغيل تايمر يغيّر الفريم كل 180 مللي ثانية
        let _ = SetTimer(hwnd, 1, 450, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = KillTimer(hwnd, 1);
    }
}