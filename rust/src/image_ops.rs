//! 画像加工処理。カラー画像とモノクロ画像でそれぞれ適した処理を行う。
//!
//! 各関数は加工後の新しい `DynamicImage` を返す。処理の意味がない場合(例: モノクロ画像への
//! 白黒化)は `None` を返し、呼び出し側はこれを「無加工」として扱う(アンドゥ履歴に積まない)。

use image::DynamicImage;

pub const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "tif", "tiff", "bmp"];

pub fn is_color(image: &DynamicImage) -> bool {
    !matches!(
        image,
        DynamicImage::ImageLuma8(_)
            | DynamicImage::ImageLumaA8(_)
            | DynamicImage::ImageLuma16(_)
            | DynamicImage::ImageLumaA16(_)
    )
}

fn has_alpha(image: &DynamicImage) -> bool {
    matches!(
        image,
        DynamicImage::ImageRgba8(_)
            | DynamicImage::ImageRgba16(_)
            | DynamicImage::ImageRgba32F(_)
            | DynamicImage::ImageLumaA8(_)
            | DynamicImage::ImageLumaA16(_)
    )
}

/// ネガポジ反転(255-値)。`DynamicImage::invert` はアルファチャンネルを変更しないため、
/// カラー/モノクロのいずれでもそのまま使える。
pub fn invert(image: &DynamicImage) -> Option<DynamicImage> {
    let mut result = image.clone();
    result.invert();
    Some(result)
}

/// 白黒化。元がモノクロ画像の場合は何もしない(None を返す)。
pub fn grayscale(image: &DynamicImage) -> Option<DynamicImage> {
    if !is_color(image) {
        return None;
    }

    // to_luma8は常に8bitへ変換する(他の加工は元のビット深度を保持する点と異なる)。
    // 詳細仕様8節により16bit画像は対象外のため、実用上は問題にならない。
    let luma = image.to_luma8();
    if has_alpha(image) {
        let alpha_src = image.to_rgba8();
        let mut out = image::RgbaImage::new(luma.width(), luma.height());
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            let image::Luma([l]) = *luma.get_pixel(x, y);
            let a = alpha_src.get_pixel(x, y)[3];
            *pixel = image::Rgba([l, l, l, a]);
        }
        Some(DynamicImage::ImageRgba8(out))
    } else {
        let mut out = image::RgbImage::new(luma.width(), luma.height());
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            let image::Luma([l]) = *luma.get_pixel(x, y);
            *pixel = image::Rgb([l, l, l]);
        }
        Some(DynamicImage::ImageRgb8(out))
    }
}

/// 時計回りに90度回転する。
pub fn rotate_right(image: &DynamicImage) -> Option<DynamicImage> {
    Some(image.rotate90())
}

/// 反時計回りに90度回転する。
pub fn rotate_left(image: &DynamicImage) -> Option<DynamicImage> {
    Some(image.rotate270())
}

/// 左右反転する。
pub fn mirror(image: &DynamicImage) -> Option<DynamicImage> {
    Some(image.fliph())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma, Rgb, RgbImage, Rgba, RgbaImage};

    fn gradient_rgb(w: u32, h: u32) -> RgbImage {
        let mut img = RgbImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                img.put_pixel(x, y, Rgb([x as u8, y as u8, 0]));
            }
        }
        img
    }

    #[test]
    fn is_color_distinguishes_mono_from_color() {
        let gray = DynamicImage::ImageLuma8(GrayImage::from_pixel(1, 1, Luma([10])));
        let rgb = DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, Rgb([10, 20, 30])));
        assert!(!is_color(&gray));
        assert!(is_color(&rgb));
    }

    #[test]
    fn invert_negates_each_channel_and_keeps_alpha() {
        let rgba = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([0, 10, 255, 128])));
        let inverted = invert(&rgba).unwrap();
        let DynamicImage::ImageRgba8(buf) = inverted else { panic!("unexpected variant") };
        assert_eq!(buf.get_pixel(0, 0), &Rgba([255, 245, 0, 128]));
    }

    #[test]
    fn invert_mono_negates_luma() {
        let luma = DynamicImage::ImageLuma8(GrayImage::from_pixel(1, 1, Luma([10])));
        let inverted = invert(&luma).unwrap();
        let DynamicImage::ImageLuma8(buf) = inverted else { panic!("unexpected variant") };
        assert_eq!(buf.get_pixel(0, 0), &Luma([245]));
    }

    #[test]
    fn grayscale_mono_image_is_noop() {
        let luma = DynamicImage::ImageLuma8(GrayImage::from_pixel(2, 2, Luma([50])));
        assert!(grayscale(&luma).is_none());
    }

    #[test]
    fn grayscale_color_image_equalizes_channels_and_keeps_alpha() {
        let rgba = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([10, 200, 50, 77])));
        let result = grayscale(&rgba).unwrap();
        let DynamicImage::ImageRgba8(buf) = result else { panic!("unexpected variant") };
        let p = buf.get_pixel(0, 0);
        assert_eq!(p[0], p[1]);
        assert_eq!(p[1], p[2]);
        assert_eq!(p[3], 77);
    }

    #[test]
    fn rotate_right_then_rotate_left_restores_original() {
        let rgb = DynamicImage::ImageRgb8(gradient_rgb(3, 2));
        let rotated = rotate_right(&rgb).unwrap();
        assert_eq!((rotated.width(), rotated.height()), (2, 3));
        let restored = rotate_left(&rotated).unwrap();
        assert_eq!(restored, rgb);
    }

    #[test]
    fn mirror_flips_horizontally() {
        let rgb = DynamicImage::ImageRgb8(gradient_rgb(2, 1));
        let mirrored = mirror(&rgb).unwrap();
        let DynamicImage::ImageRgb8(buf) = mirrored else { panic!("unexpected variant") };
        assert_eq!(buf.get_pixel(0, 0), &Rgb([1, 0, 0]));
        assert_eq!(buf.get_pixel(1, 0), &Rgb([0, 0, 0]));
    }
}
