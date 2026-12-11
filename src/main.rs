#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chimsim::app::ChimSimApp;
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("ChimSim - 2D Chemistry Equation Calculator"),
        ..Default::default()
    };

    eframe::run_native(
        "ChimSim",
        options,
        Box::new(|cc| Ok(Box::new(ChimSimApp::new(cc)))),
    )
}
