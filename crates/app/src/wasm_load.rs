use rdf_core::RdfFormat;
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

pub struct PendingLoad {
    pub bytes: Vec<u8>,
    pub format: RdfFormat,
}

thread_local! {
    static PENDING: RefCell<Vec<PendingLoad>> = const { RefCell::new(Vec::new()) };
}

/// Drain any file loads queued by the file-input or drag-drop handlers.
pub fn take_pending() -> Vec<PendingLoad> {
    PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

fn push_pending(load: PendingLoad) {
    PENDING.with(|p| p.borrow_mut().push(load));
}

/// Pop a transient `<input type="file">` and click it. The change handler
/// reads the selected file's bytes and queues them for the egui loop.
pub fn open_file_dialog() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(elem) = doc.create_element("input") else {
        return;
    };
    let input: web_sys::HtmlInputElement = match elem.dyn_into() {
        Ok(i) => i,
        Err(_) => return,
    };
    input.set_type("file");
    input.set_accept(".ttl,.nt,.nq,text/turtle,application/n-triples,application/n-quads");

    let on_change = Closure::<dyn FnMut(web_sys::Event)>::new(|ev: web_sys::Event| {
        let Some(target) = ev.target() else {
            return;
        };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        if let Some(file) = files.get(0) {
            queue_file(file);
        }
    });
    if let Err(err) =
        input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())
    {
        log::error!("failed to attach file-input change handler: {err:?}");
        return;
    }
    on_change.forget();
    input.click();
}

/// Wire dragover+drop handlers on the given canvas element so dropping an
/// RDF file on the viewport queues it for loading.
pub fn install_drag_drop(canvas_id: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(canvas_el) = doc.get_element_by_id(canvas_id) else {
        log::warn!("install_drag_drop: canvas `{canvas_id}` not found");
        return;
    };
    let target: web_sys::EventTarget = canvas_el.into();

    let on_dragover = Closure::<dyn FnMut(web_sys::DragEvent)>::new(|ev: web_sys::DragEvent| {
        // preventDefault is required on dragover for drop to fire.
        ev.prevent_default();
    });
    let _ =
        target.add_event_listener_with_callback("dragover", on_dragover.as_ref().unchecked_ref());
    on_dragover.forget();

    let on_drop = Closure::<dyn FnMut(web_sys::DragEvent)>::new(|ev: web_sys::DragEvent| {
        ev.prevent_default();
        let Some(dt) = ev.data_transfer() else {
            return;
        };
        let Some(files) = dt.files() else {
            return;
        };
        if let Some(file) = files.get(0) {
            queue_file(file);
        }
    });
    let _ = target.add_event_listener_with_callback("drop", on_drop.as_ref().unchecked_ref());
    on_drop.forget();
}

fn queue_file(file: web_sys::File) {
    let format = RdfFormat::from_extension(&file.name());
    wasm_bindgen_futures::spawn_local(async move {
        match read_file_bytes(&file).await {
            Ok(bytes) => push_pending(PendingLoad { bytes, format }),
            Err(err) => log::error!("failed reading `{}`: {err:?}", file.name()),
        }
    });
}

async fn read_file_bytes(file: &web_sys::File) -> Result<Vec<u8>, JsValue> {
    let buffer_promise = file.array_buffer();
    let buffer = wasm_bindgen_futures::JsFuture::from(buffer_promise).await?;
    let array = js_sys::Uint8Array::new(&buffer);
    Ok(array.to_vec())
}
