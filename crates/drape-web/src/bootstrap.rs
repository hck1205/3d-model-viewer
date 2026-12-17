use wasm_bindgen::prelude::*;

/// Runs once when the module is instantiated: routes Rust panics and `log`
/// output to the browser console.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
    // Fails only when a logger is already installed, which is harmless.
    console_log::init_with_level(log::Level::Info).ok();
}
