//! Başlangıç ekranındaki ilk sayfa önizlemeleri.
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;

pub const WIDTH: u32 = 280;

pub fn path(key: &str) -> PathBuf {
    crate::store::data_dir().join("onizleme").join(format!("{key}.png"))
}

#[derive(Default)]
pub struct Previews(HashMap<String, Option<TextureHandle>>);

impl Previews {
    pub fn get(&mut self, ctx: &Context, key: &str) -> Option<TextureHandle> {
        self.0
            .entry(key.into())
            .or_insert_with(|| {
                let i = image::open(path(key)).ok()?.into_rgba8();
                let img = ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw());
                Some(ctx.load_texture("onizleme", img, TextureOptions::LINEAR))
            })
            .clone()
    }
    /// Yeni önizleme yazılmış olabilir; bir sonraki gösterimde yeniden bak.
    pub fn forget_missing(&mut self) {
        self.0.retain(|_, t| t.is_some());
    }
}

/// PDF açılırken bir kez üretilir.
pub fn write(key: &str, w: u32, h: u32, px: &[[u8; 4]]) {
    let p = path(key);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = image::save_buffer(p, px.as_flattened(), w, h, image::ColorType::Rgba8);
}
