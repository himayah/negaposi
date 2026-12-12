//! 加工済み画像の保存処理。

use std::path::{Path, PathBuf};

use image::DynamicImage;

pub const PROCESSED_DIR_NAME: &str = "加工済み";

/// 保存先パスを決定する。同名ファイルが存在する場合は連番を付けて衝突を避ける。
pub fn resolve_output_path(original_path: &Path) -> std::io::Result<PathBuf> {
    let parent = original_path.parent().unwrap_or_else(|| Path::new("."));
    let out_dir = parent.join(PROCESSED_DIR_NAME);
    std::fs::create_dir_all(&out_dir)?;

    let stem = original_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let suffix = original_path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut candidate = out_dir.join(format!("{stem}_r.{suffix}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = out_dir.join(format!("{stem}_r({n}).{suffix}"));
        n += 1;
    }
    Ok(candidate)
}

/// 元画像と同じ形式で、加工済みフォルダに保存する。
pub fn save_image(image: &DynamicImage, original_path: &Path) -> anyhow::Result<PathBuf> {
    let out_path = resolve_output_path(original_path)?;

    let suffix = out_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    if suffix == "jpg" || suffix == "jpeg" {
        // JPEGはアルファチャンネルを扱えないためRGBに変換する。
        DynamicImage::ImageRgb8(image.to_rgb8()).save(&out_path)?;
    } else {
        image.save(&out_path)?;
    }
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};
    use std::sync::atomic::{AtomicU64, Ordering};

    /// テストごとに一意な一時ディレクトリを作り、drop時に自動で削除する。
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir()
                .join(format!("negaposi_test_{label}_{}_{n}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn resolve_output_path_creates_processed_dir_with_suffix() {
        let tmp = TempDir::new("resolve_basic");
        let original = tmp.path().join("photo.png");

        let out = resolve_output_path(&original).unwrap();

        assert_eq!(out, tmp.path().join(PROCESSED_DIR_NAME).join("photo_r.png"));
        assert!(out.parent().unwrap().is_dir());
    }

    #[test]
    fn resolve_output_path_numbers_on_collision() {
        let tmp = TempDir::new("resolve_collision");
        let original = tmp.path().join("photo.png");
        let processed_dir = tmp.path().join(PROCESSED_DIR_NAME);
        std::fs::create_dir_all(&processed_dir).unwrap();
        std::fs::write(processed_dir.join("photo_r.png"), b"x").unwrap();
        std::fs::write(processed_dir.join("photo_r(2).png"), b"x").unwrap();

        let out = resolve_output_path(&original).unwrap();

        assert_eq!(out, processed_dir.join("photo_r(3).png"));
    }

    #[test]
    fn save_image_writes_same_format_as_original() {
        let tmp = TempDir::new("save_same_format");
        let original = tmp.path().join("a.png");
        let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(2, 2, Rgb([10, 20, 30])));

        let out = save_image(&image, &original).unwrap();

        assert_eq!(out, tmp.path().join(PROCESSED_DIR_NAME).join("a_r.png"));
        let reloaded = image::open(&out).unwrap();
        assert_eq!(reloaded, image);
    }

    #[test]
    fn save_image_converts_rgba_to_rgb_for_jpeg() {
        let tmp = TempDir::new("save_jpeg_alpha");
        let original = tmp.path().join("a.jpg");
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 128])));

        let out = save_image(&image, &original).unwrap();

        let reloaded = image::open(&out).unwrap();
        assert!(!matches!(reloaded, DynamicImage::ImageRgba8(_)));
    }
}
