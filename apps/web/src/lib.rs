//! Web entry point. Empty on non-wasm targets so `cargo test --workspace` stays native.

#[cfg(target_arch = "wasm32")]
mod web {
    use eframe::wasm_bindgen::{self, JsCast, prelude::*};

    #[wasm_bindgen(start)]
    pub fn start() {
        let window = web_sys::window().expect("window");
        let lang = window
            .navigator()
            .language()
            .map(|l| len_i18n::Lang::from_locale(&l))
            .unwrap_or_default();
        let canvas = window
            .document()
            .and_then(|d| d.get_element_by_id("leneditor"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("canvas #leneditor");
        wasm_bindgen_futures::spawn_local(async move {
            let options = eframe::WebOptions::default();
            let result = eframe::WebRunner::new()
                .start(
                    canvas,
                    options,
                    Box::new(move |cc| Ok(Box::new(len_ui::LenApp::new(cc, lang)))),
                )
                .await;
            if let Err(e) = result {
                web_sys::console::error_1(&e);
            }
        });
    }
}
