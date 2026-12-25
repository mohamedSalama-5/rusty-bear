use image::RgbaImage;
use std::path::{Path, PathBuf};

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

pub fn load_png(path: &Path) -> Result<RgbaImage, image::ImageError> {
    let img = image::open(path)?;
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

fn load_bgra_frame(path: &Path) -> Result<Vec<u8>, String> {
    let img = load_png(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(rgba_to_premultiplied_bgra(img.as_raw()))
}

fn load_group(dir: &Path, names: &[&str], fallback: &[u8]) -> Vec<Vec<u8>> {
    let frames: Vec<Vec<u8>> = names
        .iter()
        .filter_map(|name| load_bgra_frame(&dir.join(name)).ok())
        .collect();

    if frames.is_empty() {
        vec![fallback.to_vec()]
    } else {
        frames
    }
}

impl SpriteBank {
    pub fn load() -> Result<(u32, u32, Self), String> {
        let dir = assets_dir();
        let idle_first_path = dir.join("idle_1.png");
        let first_img = load_png(&idle_first_path)
            .map_err(|e| format!("failed to load {}: {e}", idle_first_path.display()))?;

        let (width, height) = (first_img.width(), first_img.height());
        let first_bgra = rgba_to_premultiplied_bgra(first_img.as_raw());

        let mut idle = vec![first_bgra.clone()];
        for name in ["idle_2.png", "idle_3.png", "idle_4.png"] {
            if let Ok(frame) = load_bgra_frame(&dir.join(name)) {
                idle.push(frame);
            }
        }


        let walk = load_group(&dir, &["walk_1.png", "walk_2.png", "walk_3.png", "walk_4.png"], &first_bgra);
        let walk_left = walk
            .iter()
            .map(|f| flip_bgra_horizontal(f, width as usize, height as usize))
            .collect();
        let picked_up = load_group(
            &dir,
            &["picked_up_1.png", "picked_up_2.png", "picked_up_3.png", "picked_up_4.png"],
            &first_bgra,
        );
        let typing = load_group(
            &dir,
            &["typing_1.png", "typing_2.png", "typing_3.png", "typing_4.png"],
            &first_bgra,
        );
        let sleeping = load_group(
            &dir,
            &["sleep_1.png", "sleep_2.png", "sleep_3.png", "sleep_4.png"],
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