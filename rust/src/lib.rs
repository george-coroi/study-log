// Orbit in Rust: the whole app, compiled to WebAssembly, including motion and cloud sync.
// Only Firebase itself is JavaScript (Google ships it that way); cloud.rs loads and calls it.
mod cards;
mod cards_core;
mod cloud;
mod dom;
mod grades;
mod habits;
mod js;
mod model;
mod motion;
mod plan;
mod prelude;
mod settings;
mod shell;
mod side;
mod state;
mod stats;
mod status;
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
