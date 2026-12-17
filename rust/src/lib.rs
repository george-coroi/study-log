// Orbit in Rust: the whole app, compiled to WebAssembly. cloud.js (Google sign-in and sync) stays JavaScript, as Firebase only comes as a JavaScript library.
mod dom;
mod grades;
mod habits;
mod model;
mod plan;
mod prelude;
mod settings;
mod shell;
mod side;
mod state;
mod stats;
mod study;
mod tasks;
mod topics;
mod util;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    std::panic::set_hook(Box::new(|info| dom::log_error(&format!("Orbit: {info}"))));
    shell::start();
}
