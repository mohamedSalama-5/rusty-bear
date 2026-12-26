use image::RgbaImage;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BearState {
    Idle,
    Walking,
    PickedUp,
    Typing,
    Sleeping,
}

pub struct SpriteBank {
    pub idle: Vec<Vec<u8>>,
    pub walk: Vec<Vec<u8>>,
    pub walk_left: Vec<Vec<u8>>,
    pub picked_up: Vec<Vec<u8>>,
    pub typing: Vec<Vec<u8>>,
    pub sleeping: Vec<Vec<u8>>,
}

pub fn assets_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let candidate = dir.join("assets");
        if candidate.exists() {
            return candidate;
        }
    }
    PathBuf::from("assets")
}

pub fn load_png_bytes(bytes: &[u8]) -> Result<RgbaImage, image::ImageError> {
    let img = image::load_from_memory(bytes)?;
    Ok(img.into_rgba8())
}

pub fn rgba_to_premultiplied_bgra(rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        let (r, g, b, a) = (px[0] as u16, px[1] as u16, px[2] as u16, px[3] as u16);
        let premul = |c: u16| ((c * a + 127) / 255) as u8;
        out.extend_from_slice(&[premul(b), premul(g), premul(r), a as u8]);
    }
    out
}

/// Horizontally mirrors a premultiplied BGRA frame.
pub fn flip_bgra_horizontal(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut dst = vec![0u8; src.len()];
    let row_bytes = width * 4;
    for y in 0..height {
        let row_start = y * row_bytes;
        for x in 0..width {
            let src_i = row_start + x * 4;
            let dst_i = row_start + (width - 1 - x) * 4;
            dst[dst_i..dst_i + 4].copy_from_slice(&src[src_i..src_i + 4]);
        }
    }
    dst
}

fn load_bgra_bytes(bytes: &[u8], expected_w: u32, expected_h: u32) -> Result<Vec<u8>, String> {
    let img = load_png_bytes(bytes).map_err(|e| format!("failed to decode embedded png: {e}"))?;
    if img.width() != expected_w || img.height() != expected_h {
        return Err(format!(
            "dimension mismatch: got {}x{}, expected {}x{}",
            img.width(),
            img.height(),
            expected_w,
            expected_h
        ));
    }
    Ok(rgba_to_premultiplied_bgra(img.as_raw()))
}

fn load_group(
    sources: &[&[u8]],
    expected_w: u32,
    expected_h: u32,
    fallback: &[u8],
) -> Vec<Vec<u8>> {
    let frames: Vec<Vec<u8>> = sources
        .iter()
        .filter_map(|bytes| load_bgra_bytes(bytes, expected_w, expected_h).ok())
        .collect();

    if frames.is_empty() {
        vec![fallback.to_vec()]
    } else {
        frames
    }
}

impl SpriteBank {
    pub fn load() -> Result<(u32, u32, Self), String> {
        let idle_1_bytes = include_bytes!("../assets/idle_1.png");
        let first_img = load_png_bytes(idle_1_bytes)
            .map_err(|e| format!("failed to decode embedded idle_1.png: {e}"))?;

        let (width, height) = (first_img.width(), first_img.height());
        let first_bgra = rgba_to_premultiplied_bgra(first_img.as_raw());

        let mut idle = vec![first_bgra.clone()];
        for bytes in [
            include_bytes!("../assets/idle_2.png").as_slice(),
            include_bytes!("../assets/idle_3.png").as_slice(),
            include_bytes!("../assets/idle_4.png").as_slice(),
        ] {
            if let Ok(frame) = load_bgra_bytes(bytes, width, height) {
                idle.push(frame);
            }
        }

        let walk = load_group(
            &[
                include_bytes!("../assets/walk_1.png"),
                include_bytes!("../assets/walk_2.png"),
                include_bytes!("../assets/walk_3.png"),
                include_bytes!("../assets/walk_4.png"),
            ],
            width,
            height,
            &first_bgra,
        );

        let walk_left = walk
            .iter()
            .map(|f| flip_bgra_horizontal(f, width as usize, height as usize))
            .collect();

        let picked_up = load_group(
            &[
                include_bytes!("../assets/picked_up_1.png"),
                include_bytes!("../assets/picked_up_2.png"),
                include_bytes!("../assets/picked_up_3.png"),
                include_bytes!("../assets/picked_up_4.png"),
            ],
            width,
            height,
            &first_bgra,
        );

        let typing = load_group(
            &[
                include_bytes!("../assets/typing_1.png"),
                include_bytes!("../assets/typing_2.png"),
                include_bytes!("../assets/typing_3.png"),
                include_bytes!("../assets/typing_4.png"),
            ],
            width,
            height,
            &first_bgra,
        );

        let sleeping = load_group(
            &[
                include_bytes!("../assets/sleep_1.png"),
                include_bytes!("../assets/sleep_2.png"),
                include_bytes!("../assets/sleep_3.png"),
                include_bytes!("../assets/sleep_4.png"),
            ],
            width,
            height,
            &first_bgra,
        );

        Ok((
            width,
            height,
            Self {
                idle,
                walk,
                walk_left,
                picked_up,
                typing,
                sleeping,
            },
        ))
    }

    pub fn frames_for(&self, state: BearState) -> &[Vec<u8>] {
        match state {
            BearState::Idle => &self.idle,
            BearState::Walking => &self.walk,
            BearState::PickedUp => &self.picked_up,
            BearState::Typing => &self.typing,
            BearState::Sleeping => &self.sleeping,
        }
    }
}