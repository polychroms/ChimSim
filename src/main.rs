#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chimsim::app::ChimSimApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([980.0, 640.0])
        .with_title("ChimSim - 2D Chemistry Equation Calculator");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "ChimSim",
        options,
        Box::new(|cc| Ok(Box::new(ChimSimApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("no browser window")
            .document()
            .expect("no document");
        let canvas = document
            .get_element_by_id("chimsim_canvas")
            .expect("missing #chimsim_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#chimsim_canvas is not a canvas element");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(ChimSimApp::new(cc)))),
            )
            .await;

        if let Some(loading) = document.get_element_by_id("loading") {
            match start_result {
                Ok(_) => loading.remove(),
                Err(err) => loading.set_inner_html(&format!(
                    "<p>Failed to start ChimSim (WebGL required): {err:?}</p>"
                )),
            }
        }
    });
}
