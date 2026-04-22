use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("no `window` in this context")
            .document()
            .expect("no `document` in this context");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("canvas element `the_canvas_id` not found")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("element `the_canvas_id` is not an HtmlCanvasElement");

        let web_options = eframe::WebOptions::default();

        let result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(crate::App::new(cc)))),
            )
            .await;

        if let Err(err) = result {
            log::error!("failed to start eframe: {err:?}");
        }
    });

    Ok(())
}
