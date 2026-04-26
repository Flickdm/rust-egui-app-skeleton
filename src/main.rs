//! Entry point: launches the egui application via eframe.

mod app;
mod model;
mod controller;
mod view;

pub(crate) use app::MyApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native("egui App", options, Box::new(|cc| Ok(Box::new(MyApp::new(cc)))))
}
