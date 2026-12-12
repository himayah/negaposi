//! 編集状態(アンドゥ履歴)の管理。
//!
//! フルスクリーン表示での単一画像の編集([`ImageEditSession`])と、サムネイル一覧での
//! フォルダ全体への一括編集([`BatchEditSession`])は、それぞれ独立した履歴を持つ。
//!
//! 「未保存かどうか」は、保存時点の画像(Rc)と現在の画像(Rc)が同一オブジェクトかどうかで
//! 判定する(Python版の `is` 比較に相当)。加工処理は常に新しい画像を生成するため、
//! 保存後にアンドゥで保存時点の状態まで戻れば自動的に未保存扱いが解除される。

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use image::DynamicImage;

/// 加工処理の関数ポインタ型。すべての加工は環境を捕捉しない自由関数なので、
/// トレイトオブジェクトではなく単純な関数ポインタで表せる。
pub type ImageOp = fn(&DynamicImage) -> Option<DynamicImage>;

/// フルスクリーン表示で1枚の画像を編集する際のアンドゥ履歴を管理する。
pub struct ImageEditSession {
    pub current: Rc<DynamicImage>,
    undo_stack: Vec<Rc<DynamicImage>>,
    saved_image: Rc<DynamicImage>,
}

impl ImageEditSession {
    pub fn new(image: Rc<DynamicImage>) -> Self {
        Self {
            current: Rc::clone(&image),
            undo_stack: Vec::new(),
            saved_image: image,
        }
    }

    pub fn has_changes(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// 現在の表示内容が、直前に保存した内容と異なるか。
    pub fn unsaved_changes(&self) -> bool {
        !Rc::ptr_eq(&self.current, &self.saved_image)
    }

    pub fn apply(&mut self, op: ImageOp) {
        if let Some(result) = op(&self.current) {
            self.undo_stack.push(Rc::clone(&self.current));
            self.current = Rc::new(result);
        }
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.current = prev;
        }
    }

    /// 保存操作の直後に呼ぶ。アンドゥ履歴は保持したまま、保存時点を現在の状態に更新する。
    pub fn mark_saved(&mut self) {
        self.saved_image = Rc::clone(&self.current);
    }
}

/// サムネイル一覧でのフォルダ全体への一括編集のアンドゥ履歴を管理する。
pub struct BatchEditSession {
    pub images: HashMap<PathBuf, Rc<DynamicImage>>,
    undo_stack: Vec<HashMap<PathBuf, Rc<DynamicImage>>>,
    saved_images: HashMap<PathBuf, Rc<DynamicImage>>,
}

impl BatchEditSession {
    pub fn new(images: HashMap<PathBuf, Rc<DynamicImage>>) -> Self {
        Self {
            images: images.clone(),
            undo_stack: Vec::new(),
            saved_images: images,
        }
    }

    pub fn has_changes(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// 現在の各画像が、直前に保存した内容と異なるか(アプリ終了時の確認に使う)。
    pub fn unsaved_changes(&self) -> bool {
        if self.images.len() != self.saved_images.len() {
            return true;
        }
        self.images.iter().any(|(path, image)| match self.saved_images.get(path) {
            Some(saved) => !Rc::ptr_eq(image, saved),
            None => true,
        })
    }

    pub fn apply(&mut self, op: ImageOp) {
        let mut changed = false;
        let mut new_images = HashMap::with_capacity(self.images.len());
        for (path, image) in &self.images {
            match op(image) {
                Some(result) => {
                    new_images.insert(path.clone(), Rc::new(result));
                    changed = true;
                }
                None => {
                    new_images.insert(path.clone(), Rc::clone(image));
                }
            }
        }
        if changed {
            let old = std::mem::replace(&mut self.images, new_images);
            self.undo_stack.push(old);
        }
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.images = prev;
        }
    }

    /// アンドゥ可能な段数のみを破棄する(現在の画像の状態は変更しない)。
    pub fn reset_history(&mut self) {
        self.undo_stack.clear();
    }

    /// 保存操作の直後に呼ぶ。保存時点を現在の状態に更新する。
    pub fn mark_saved(&mut self) {
        self.saved_images = self.images.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_ops;
    use image::{GrayImage, Luma, Rgb, RgbImage};

    fn color_image() -> Rc<DynamicImage> {
        Rc::new(DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, Rgb([10, 20, 30]))))
    }

    fn mono_image() -> Rc<DynamicImage> {
        Rc::new(DynamicImage::ImageLuma8(GrayImage::from_pixel(1, 1, Luma([10]))))
    }

    #[test]
    fn image_edit_session_tracks_undo_and_unsaved_state() {
        let original = color_image();
        let mut session = ImageEditSession::new(Rc::clone(&original));
        assert!(!session.has_changes());
        assert!(!session.unsaved_changes());

        session.apply(image_ops::invert);
        assert!(session.has_changes());
        assert!(session.unsaved_changes());
        assert!(!Rc::ptr_eq(&session.current, &original));

        session.undo();
        assert!(!session.has_changes());
        assert!(!session.unsaved_changes());
        assert!(Rc::ptr_eq(&session.current, &original));
    }

    #[test]
    fn image_edit_session_noop_does_not_register_as_change() {
        let mono = mono_image();
        let mut session = ImageEditSession::new(Rc::clone(&mono));
        session.apply(image_ops::grayscale); // モノクロへの白黒化は無加工
        assert!(!session.has_changes());
        assert!(!session.unsaved_changes());
        assert!(Rc::ptr_eq(&session.current, &mono));
    }

    #[test]
    fn image_edit_session_undo_after_save_can_return_to_presave_state() {
        let original = color_image();
        let mut session = ImageEditSession::new(Rc::clone(&original));
        session.apply(image_ops::invert);
        session.mark_saved();
        assert!(!session.unsaved_changes());
        assert!(session.can_undo()); // 保存してもアンドゥ履歴は消えない

        session.undo();
        assert!(Rc::ptr_eq(&session.current, &original));
        // 保存前の状態まで戻したので、保存時点とは異なり再び未保存扱いになる
        assert!(session.unsaved_changes());
    }

    #[test]
    fn batch_edit_session_apply_and_undo() {
        let mut images = HashMap::new();
        images.insert(PathBuf::from("a.png"), color_image());
        images.insert(PathBuf::from("b.png"), color_image());
        let original = images.clone();

        let mut batch = BatchEditSession::new(images);
        assert!(!batch.unsaved_changes());

        batch.apply(image_ops::invert);
        assert!(batch.has_changes());
        assert!(batch.unsaved_changes());
        for (path, image) in &original {
            assert!(!Rc::ptr_eq(&batch.images[path], image));
        }

        batch.undo();
        assert!(!batch.has_changes());
        for (path, image) in &original {
            assert!(Rc::ptr_eq(&batch.images[path], image));
        }
    }

    #[test]
    fn batch_edit_session_reset_history_keeps_applied_edits() {
        let mut images = HashMap::new();
        images.insert(PathBuf::from("a.png"), color_image());

        let mut batch = BatchEditSession::new(images);
        batch.apply(image_ops::invert);
        let edited = Rc::clone(&batch.images[&PathBuf::from("a.png")]);

        batch.reset_history();
        assert!(!batch.can_undo());
        // reset_historyはアンドゥ段数のみを消し、既に適用した加工結果は保持する
        assert!(Rc::ptr_eq(&batch.images[&PathBuf::from("a.png")], &edited));
    }

    #[test]
    fn batch_edit_session_mark_saved_clears_unsaved_flag() {
        let mut images = HashMap::new();
        images.insert(PathBuf::from("a.png"), color_image());

        let mut batch = BatchEditSession::new(images);
        batch.apply(image_ops::invert);
        assert!(batch.unsaved_changes());

        batch.mark_saved();
        assert!(!batch.unsaved_changes());
    }
}
