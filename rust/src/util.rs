//! サムネイル/フルスクリーン表示で共通に使う画像サイズ計算・テクスチャ変換。

use eframe::egui;
use image::DynamicImage;

/// アスペクト比を保持したまま `bounds` に収まるサイズを求める(拡大はしない)。
pub fn fit_within(natural: egui::Vec2, bounds: egui::Vec2) -> egui::Vec2 {
    if natural.x <= 0.0 || natural.y <= 0.0 || bounds.x <= 0.0 || bounds.y <= 0.0 {
        return egui::Vec2::ZERO;
    }
    let scale = (bounds.x / natural.x).min(bounds.y / natural.y).min(1.0).max(0.0);
    natural * scale
}

/// `max_w` x `max_h` に収まるようにアスペクト比を保持してリサイズし、`egui::ColorImage` に変換する。
pub fn to_color_image_fit(image: &DynamicImage, max_w: u32, max_h: u32) -> egui::ColorImage {
    let (w, h) = (image.width().max(1), image.height().max(1));
    let max_w = max_w.max(1);
    let max_h = max_h.max(1);
    let scale = (max_w as f32 / w as f32).min(max_h as f32 / h as f32).min(1.0);
    let new_w = ((w as f32) * scale).round().max(1.0) as u32;
    let new_h = ((h as f32) * scale).round().max(1.0) as u32;

    let resized = image.resize(new_w, new_h, image::imageops::FilterType::Triangle);
    let rgba = resized.to_rgba8();
    egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw())
}
