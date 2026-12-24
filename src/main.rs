mod sprites;
mod window;
mod state;
mod tray;
mod startup;

use std::path::Path;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, TranslateMessage, MSG};

fn main() {
    let path = Path::new("./assets/idle_1.png");

    let (width, height, bgra) = match sprites::load_png(path) {
        Ok(img) => {
            let bgra = sprites::rgba_to_premultiplied_bgra(img.as_raw());
            (img.width() as i32, img.height() as i32, bgra)
        }
        Err(err) => {
            eprintln!("error: {err}");
            return;
        }
    };

    let (x, y) = window::bottom_right_pos(width, height);
    let hwnd = match window::create_bear_window(width, height, x, y) {
        Ok(h) => h,
        Err(err) => {
            eprintln!("window error: {err}");
            return;
        }
    };

    if let Err(err) = window::render_bgra_to_window(hwnd, &bgra, width, height, x, y) {
        eprintln!("render error: {err}");
        return;
    }

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}