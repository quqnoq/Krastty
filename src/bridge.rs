use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = storageGet)]
    pub fn storage_get(key: &str) -> Option<String>;
    #[wasm_bindgen(js_name = storageSet)]
    pub fn storage_set(key: &str, value: &str);
    #[wasm_bindgen(js_name = storageRemove)]
    pub fn storage_remove(key: &str);
    #[wasm_bindgen(js_name = showAlert)]
    pub fn alert(text: &str);
    #[wasm_bindgen(js_name = showConfirm)]
    pub fn confirm(text: &str) -> bool;
    #[wasm_bindgen(js_name = nowText)]
    pub fn now_text() -> String;
    #[wasm_bindgen(js_name = nowMillis)]
    pub fn now_millis() -> f64;
    pub fn vibrate();
    #[wasm_bindgen(js_name = scrollToId)]
    pub fn scroll_to(id: &str);
    #[wasm_bindgen(js_name = startScanner)]
    pub fn start_scanner(id: &str, on_code: &JsValue, on_error: &JsValue);
    #[wasm_bindgen(js_name = stopScanner)]
    pub fn stop_scanner();
    #[wasm_bindgen(js_name = printText)]
    pub fn print_text(text: &str);
    #[wasm_bindgen(js_name = publishCart)]
    pub fn publish_cart(json: &str);
    #[wasm_bindgen(js_name = showDisplayLink)]
    pub fn show_display_link();
}

pub fn js_callback(f: impl FnMut(String) + 'static) -> JsValue {
    Closure::<dyn FnMut(String)>::new(f).into_js_value()
}
