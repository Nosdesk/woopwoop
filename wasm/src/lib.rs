//! Searches an address pack from WebAssembly. The module has no imports, so a
//! Worker can load it directly, and results come back as JSON.

mod json;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use json::to_json;
