//! フルスクリーン表示画面。

use std::path::PathBuf;
use std::rc::Rc;

use eframe::egui;
use image::DynamicImage;

use crate::app::{NegaposiApp, Screen};
use crate::dialogs::{DialogAction, PendingDialog};
use crate::file_io;
use crate::image_ops;
use crate::model::ImageEditSession;
use crate::util::{fit_within, to_color_image_fit};

pub struct FullscreenState {
    pub path: PathBuf,
    pub session: ImageEditSession,
    texture: Option<egui::TextureHandle>,
    rendered_image: Option<Rc<DynamicImage>>,
}

impl FullscreenState {
    pub fn new(path: PathBuf, image: Rc<DynamicImage>) -> Self {
        Self {
            path,
            session: ImageEditSession::new(image),
            texture: None,
            rendered_image: None,
        }
    }
}

fn ensure_texture(ctx: &egui::Context, state: &mut FullscreenState, available: egui::Vec2) {
    let needs_update = match &state.rendered_image {
        Some(img) => !Rc::ptr_eq(img, &state.session.current),
        None => true,
    };
    if needs_update {
        let color_image = to_color_image_fit(&state.session.current, available.x as u32, available.y as u32);
        state.texture = Some(ctx.load_texture("fullscreen_image", color_image, egui::TextureOptions::LINEAR));
        state.rendered_image = Some(Rc::clone(&state.session.current));
    }
}

impl NegaposiApp {
    pub fn open_fullscreen(&mut self, ctx: &egui::Context, path: PathBuf) {
        // サムネイル一覧から1枚を選んでフルスクリーンに入ると、一括アンドゥ履歴をリセットする。
        if let Some(batch) = &mut self.batch {
            batch.reset_history();
        }
        let image = self.batch.as_ref().and_then(|b| b.images.get(&path)).cloned();
        if let Some(image) = image {
            self.screen = Screen::Fullscreen(FullscreenState::new(path, image));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
    }

    pub(crate) fn close_fullscreen(&mut self, ctx: &egui::Context) {
        self.screen = Screen::Thumbnails;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    }

    fn request_close_fullscreen(&mut self, ctx: &egui::Context) {
        let Screen::Fullscreen(state) = &self.screen else { return };
        if state.session.unsaved_changes() {
            self.pending_dialog = Some(PendingDialog::new(
                "確認",
                "加工内容は保存されていません。閉じると破棄されます。よろしいですか?",
                "閉じる(破棄)",
                "キャンセル",
                DialogAction::CloseFullscreenDiscard,
            ));
        } else {
            self.close_fullscreen(ctx);
        }
    }

    fn request_save_fullscreen(&mut self) {
        let Screen::Fullscreen(state) = &self.screen else { return };
        if !state.session.has_changes() {
            self.pending_dialog = Some(PendingDialog::new(
                "保存確認",
                "加工していません。同じ内容で保存しますか?",
                "保存する",
                "保存しない",
                DialogAction::SaveFullscreenUnconditional,
            ));
        } else {
            self.do_save_fullscreen();
        }
    }

    pub(crate) fn do_save_fullscreen(&mut self) {
        let Screen::Fullscreen(state) = &mut self.screen else { return };
        match file_io::save_image(&state.session.current, &state.path) {
            Ok(out_path) => {
                state.session.mark_saved();
                self.status = format!("保存しました: {}", out_path.display());
            }
            Err(err) => {
                self.status = format!("保存に失敗しました: {err}");
            }
        }
    }

    pub fn update_fullscreen_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        // 保存確認など他の確認ダイアログへの応答待ちの間は、ESCで別の確認を重ねて出さない。
        let escape_pressed =
            self.pending_dialog.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if escape_pressed {
            self.request_close_fullscreen(ctx);
            return;
        }

        let mut clicked_invert = false;
        let mut clicked_grayscale = false;
        let mut clicked_rotate_right = false;
        let mut clicked_rotate_left = false;
        let mut clicked_mirror = false;
        let mut clicked_undo = false;
        let mut clicked_save = false;
        let can_undo;

        {
            let Screen::Fullscreen(state) = &mut self.screen else { return };
            can_undo = state.session.can_undo();

            egui::CentralPanel::default().show(ui, |ui| {
                let available = ui.available_size();
                ensure_texture(ctx, state, available);

                if let Some(texture) = &state.texture {
                    let size = fit_within(texture.resolution_vec2(), available);
                    ui.centered_and_justified(|ui| {
                        egui::Image::new(texture).fit_to_exact_size(size).paint_at(
                            ui,
                            egui::Rect::from_center_size(ui.max_rect().center(), size),
                        );
                    });
                }
            });

            egui::Area::new(egui::Id::unique("fullscreen_buttons"))
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.vertical(|ui| {
                            clicked_invert = ui.button("色反転").clicked();
                            clicked_grayscale = ui.button("白黒化").clicked();
                            clicked_rotate_right = ui.button("右回転").clicked();
                            clicked_rotate_left = ui.button("左回転").clicked();
                            clicked_mirror = ui.button("左右反転").clicked();
                            clicked_undo = ui.add_enabled(can_undo, egui::Button::new("戻す")).clicked();
                            clicked_save = ui.button("保存").clicked();
                        });
                    });
                });
        }

        let Screen::Fullscreen(state) = &mut self.screen else { return };
        if clicked_invert {
            state.session.apply(image_ops::invert);
        }
        if clicked_grayscale {
            state.session.apply(image_ops::grayscale);
        }
        if clicked_rotate_right {
            state.session.apply(image_ops::rotate_right);
        }
        if clicked_rotate_left {
            state.session.apply(image_ops::rotate_left);
        }
        if clicked_mirror {
            state.session.apply(image_ops::mirror);
        }
        if clicked_undo {
            state.session.undo();
        }
        if clicked_save {
            self.request_save_fullscreen();
        }
    }
}
