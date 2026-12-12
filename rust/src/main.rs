//! フィルムスキャン画像管理アプリ(Rust移植版)のエントリポイント。

mod app;
mod dialogs;
mod file_io;
mod fullscreen;
mod image_ops;
mod model;
mod util;

use app::NegaposiApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "フィルムスキャン画像管理",
        options,
        Box::new(|_cc| Ok(Box::new(NegaposiApp::default()))),
    )
}
