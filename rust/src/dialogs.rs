//! 仕様で指定されたボタン文言を持つ確認ダイアログの状態と描画。

use eframe::egui;

/// 確認後に実行する処理。
#[derive(Clone, Copy)]
pub enum DialogAction {
    SaveBatchUnconditional,
    SaveFullscreenUnconditional,
    CloseFullscreenDiscard,
    ExitApp,
}

pub struct PendingDialog {
    pub title: String,
    pub message: String,
    pub yes_label: String,
    pub no_label: String,
    pub action: DialogAction,
}

impl PendingDialog {
    pub fn new(title: &str, message: &str, yes_label: &str, no_label: &str, action: DialogAction) -> Self {
        Self {
            title: title.to_string(),
            message: message.to_string(),
            yes_label: yes_label.to_string(),
            no_label: no_label.to_string(),
            action,
        }
    }
}

/// 確認ダイアログを描画する。背後のUI(ツールバー等)への入力はブロックされる。
/// 戻り値: `Some(true)`=Yes側が押された、`Some(false)`=No側が押された、`None`=まだ応答待ち。
///
/// 背後からの誤操作を防ぐため、背景クリックやESCキーでは閉じない
/// (`ModalResponse::should_close` は使わず、必ずボタンのクリックでのみ応答を確定する)。
pub fn show(ctx: &egui::Context, dialog: &PendingDialog) -> Option<bool> {
    let mut result = None;
    egui::Modal::new(egui::Id::unique("pending_dialog")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading(&dialog.title);
        ui.separator();
        ui.label(&dialog.message);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(&dialog.yes_label).clicked() {
                result = Some(true);
            }
            if ui.button(&dialog.no_label).clicked() {
                result = Some(false);
            }
        });
    });
    result
}
