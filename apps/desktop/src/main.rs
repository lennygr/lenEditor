#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let lang = std::env::var("LANG")
        .map(|l| len_i18n::Lang::from_locale(&l))
        .unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("LenEditor")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([480.0, 360.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "LenEditor",
        options,
        Box::new(move |cc| Ok(Box::new(len_ui::LenApp::new(cc, lang)))),
    )
}
