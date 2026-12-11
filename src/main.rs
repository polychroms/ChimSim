#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chimsim::app::ChimSimApp;

#[cfg(target_os = "linux")]
fn ensure_linux_desktop_icon() {
    let Some(data_dir) = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|h| std::path::PathBuf::from(h).join(".local/share"))
        })
    else {
        return;
    };
    let write_if_changed = |path: std::path::PathBuf, bytes: &[u8]| {
        if std::fs::read(&path).ok().as_deref() == Some(bytes) {
            return;
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, bytes);
    };
    write_if_changed(
        data_dir.join("icons/hicolor/scalable/apps/chimsim.svg"),
        include_bytes!("../logo.svg"),
    );
    write_if_changed(
        data_dir.join("icons/hicolor/256x256/apps/chimsim.png"),
        include_bytes!("../assets/icon.png"),
    );
    let user_desktop = data_dir.join("applications/chimsim.desktop");
    let sys_desktop = std::path::Path::new("/usr/share/applications/chimsim.desktop");
    if !user_desktop.exists() && !sys_desktop.exists() {
        let entry = "[Desktop Entry]\nType=Application\nName=ChimSim\nIcon=chimsim\nNoDisplay=true\nStartupWMClass=chimsim\n";
        write_if_changed(user_desktop, entry.as_bytes());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    #[cfg(target_os = "linux")]
    ensure_linux_desktop_icon();

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_app_id("chimsim")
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
