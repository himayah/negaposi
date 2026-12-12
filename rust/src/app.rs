//! ファイラー兼サムネイル一覧画面と、アプリ全体の状態。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use eframe::egui;
use image::DynamicImage;

use crate::dialogs::{self, DialogAction, PendingDialog};
use crate::file_io;
use crate::fullscreen::FullscreenState;
use crate::image_ops;
use crate::model::{BatchEditSession, ImageOp};
use crate::util::fit_within;

pub const THUMB_SIZE: f32 = 200.0;
pub const THUMB_PADDING: f32 = 10.0;

pub enum Screen {
    Thumbnails,
    Fullscreen(FullscreenState),
}

pub struct NegaposiApp {
    pub folder: Option<PathBuf>,
    pub image_paths: Vec<PathBuf>,
    pub batch: Option<BatchEditSession>,
    pub screen: Screen,
    pub thumbnails: HashMap<PathBuf, egui::TextureHandle>,
    pub status: String,
    pub pending_dialog: Option<PendingDialog>,
    initial_prompt_done: bool,
}

impl Default for NegaposiApp {
    fn default() -> Self {
        Self {
            folder: None,
            image_paths: Vec::new(),
            batch: None,
            screen: Screen::Thumbnails,
            thumbnails: HashMap::new(),
            status: "フォルダを開いてください".to_string(),
            pending_dialog: None,
            initial_prompt_done: false,
        }
    }
}

impl eframe::App for NegaposiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if !self.initial_prompt_done {
            self.initial_prompt_done = true;
            self.prompt_open_folder();
        }

        self.handle_close_request(&ctx);

        if matches!(self.screen, Screen::Fullscreen(_)) {
            self.update_fullscreen_screen(ui, &ctx);
        } else {
            self.update_thumbnails_screen(ui, &ctx);
        }

        self.render_pending_dialog(&ctx);
    }
}

fn is_supported_image(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| image_ops::SUPPORTED_EXTENSIONS.contains(&e.to_lowercase().as_str()))
            .unwrap_or(false)
}

impl NegaposiApp {
    fn handle_close_request(&mut self, ctx: &egui::Context) {
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if !close_requested {
            return;
        }

        if self.pending_dialog.is_some() {
            // 既に別の確認ダイアログへの応答待ちなので、それより先にアプリを閉じない。
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            return;
        }

        let unsaved = self.batch.as_ref().is_some_and(|b| b.unsaved_changes());
        if unsaved {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending_dialog = Some(PendingDialog::new(
                "確認",
                "加工内容は保存されていません。終了すると破棄されます。よろしいですか?",
                "終了する(破棄)",
                "キャンセル",
                DialogAction::ExitApp,
            ));
        }
    }

    fn render_pending_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.pending_dialog.take() else { return };
        match dialogs::show(ctx, &dialog) {
            Some(true) => self.execute_action(dialog.action, ctx),
            Some(false) => {}
            None => self.pending_dialog = Some(dialog),
        }
    }

    fn execute_action(&mut self, action: DialogAction, ctx: &egui::Context) {
        match action {
            DialogAction::SaveFullscreenUnconditional => self.do_save_fullscreen(),
            DialogAction::CloseFullscreenDiscard => self.close_fullscreen(ctx),
            DialogAction::SaveBatchUnconditional => self.do_save_batch(),
            DialogAction::ExitApp => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    pub fn prompt_open_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            self.load_folder(folder);
        }
    }

    fn load_folder(&mut self, folder: PathBuf) {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(e) => {
                self.status = format!("フォルダを読み込めませんでした: {} ({e})", folder.display());
                return;
            }
        };
        let mut candidates: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| is_supported_image(p))
            .collect();
        candidates.sort();

        let mut images: HashMap<PathBuf, Rc<DynamicImage>> = HashMap::new();
        let mut failed = 0usize;
        for path in &candidates {
            match image::open(path) {
                Ok(img) => {
                    images.insert(path.clone(), Rc::new(img));
                }
                Err(_) => failed += 1,
            }
        }

        self.image_paths = candidates.into_iter().filter(|p| images.contains_key(p)).collect();
        self.batch = Some(BatchEditSession::new(images));
        self.thumbnails.clear();

        let mut message = format!("{} ({}枚)", folder.display(), self.image_paths.len());
        if failed > 0 {
            message.push_str(&format!(" / 読み込み失敗 {failed}件"));
        }
        self.status = message;
        self.folder = Some(folder);
    }

    fn apply_batch_op(&mut self, op: ImageOp) {
        if let Some(batch) = &mut self.batch {
            batch.apply(op);
            self.thumbnails.clear();
        }
    }

    fn undo_batch(&mut self) {
        if let Some(batch) = &mut self.batch {
            batch.undo();
            self.thumbnails.clear();
        }
    }

    fn request_save_batch(&mut self) {
        let Some(batch) = &self.batch else { return };
        if self.image_paths.is_empty() {
            return;
        }
        if !batch.has_changes() {
            self.pending_dialog = Some(PendingDialog::new(
                "保存確認",
                "加工していません。同じ内容で保存しますか?",
                "保存する",
                "保存しない",
                DialogAction::SaveBatchUnconditional,
            ));
        } else {
            self.do_save_batch();
        }
    }

    fn do_save_batch(&mut self) {
        let Some(batch) = &mut self.batch else { return };
        let mut saved = 0usize;
        for path in &self.image_paths {
            let image = batch.images.get(path).expect("読み込み済みの画像一覧に含まれるはず");
            match file_io::save_image(image, path) {
                Ok(_) => saved += 1,
                Err(err) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    self.status = format!("{name} の保存に失敗したため、保存を中止しました({saved}枚保存済み)。\n{err}");
                    return;
                }
            }
        }
        batch.mark_saved();
        let folder = self.folder.as_ref().map(|f| f.display().to_string()).unwrap_or_default();
        self.status = format!("{saved}枚を保存しました({folder})");
    }

    fn update_thumbnails_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut open_folder_clicked = false;
        let mut op_clicked: Option<ImageOp> = None;
        let mut undo_clicked = false;
        let mut save_clicked = false;
        let can_undo = self.batch.as_ref().is_some_and(|b| b.can_undo());

        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("フォルダを開く").clicked() {
                    open_folder_clicked = true;
                }
                ui.separator();
                if ui.button("色反転").clicked() {
                    op_clicked = Some(image_ops::invert);
                }
                if ui.button("白黒化").clicked() {
                    op_clicked = Some(image_ops::grayscale);
                }
                if ui.button("右回転").clicked() {
                    op_clicked = Some(image_ops::rotate_right);
                }
                if ui.button("左回転").clicked() {
                    op_clicked = Some(image_ops::rotate_left);
                }
                if ui.button("左右反転").clicked() {
                    op_clicked = Some(image_ops::mirror);
                }
                if ui.add_enabled(can_undo, egui::Button::new("戻す")).clicked() {
                    undo_clicked = true;
                }
                if ui.button("保存").clicked() {
                    save_clicked = true;
                }
            });
        });

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(&self.status);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.render_thumbnail_grid(ui, ctx);
            });
        });

        if open_folder_clicked {
            self.prompt_open_folder();
        }
        if let Some(op) = op_clicked {
            self.apply_batch_op(op);
        }
        if undo_clicked {
            self.undo_batch();
        }
        if save_clicked {
            self.request_save_batch();
        }
    }

    fn render_thumbnail_grid(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let available_width = ui.available_width();
        let columns = ((available_width / (THUMB_SIZE + THUMB_PADDING * 2.0)).floor() as usize).max(1);

        let paths = self.image_paths.clone();
        let mut clicked_path: Option<PathBuf> = None;

        egui::Grid::new("thumbnail_grid")
            .spacing([THUMB_PADDING, THUMB_PADDING])
            .show(ui, |ui| {
                for (index, path) in paths.iter().enumerate() {
                    let texture = self.get_thumbnail_texture(ctx, path);
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(THUMB_SIZE, THUMB_SIZE), egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        let size = fit_within(texture.resolution_vec2(), egui::vec2(THUMB_SIZE, THUMB_SIZE));
                        let image_rect = egui::Rect::from_center_size(rect.center(), size);
                        egui::Image::new(&texture).paint_at(ui, image_rect);
                    }
                    if response.clicked() {
                        clicked_path = Some(path.clone());
                    }
                    if (index + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });

        if let Some(path) = clicked_path {
            self.open_fullscreen(ctx, path);
        }
    }

    fn get_thumbnail_texture(&mut self, ctx: &egui::Context, path: &Path) -> egui::TextureHandle {
        if let Some(tex) = self.thumbnails.get(path) {
            return tex.clone();
        }
        let image = self.batch.as_ref().and_then(|b| b.images.get(path)).cloned();
        let texture = match image {
            Some(image) => {
                let color_image = crate::util::to_color_image_fit(&image, THUMB_SIZE as u32, THUMB_SIZE as u32);
                ctx.load_texture(path.to_string_lossy(), color_image, egui::TextureOptions::LINEAR)
            }
            None => ctx.load_texture(
                "placeholder",
                egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT),
                egui::TextureOptions::LINEAR,
            ),
        };
        self.thumbnails.insert(path.to_path_buf(), texture.clone());
        texture
    }
}
