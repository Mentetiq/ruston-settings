//! WASM-интерфейс Ruston Settings (Leptos CSR). Точка входа — `mount_settings`,
//! вызываемая из `frontend/main.js`.

mod app;
mod bridge;
mod fields;
mod icons;
mod sections;
mod ui;

use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

/// Монтирует приложение настроек в переданный контейнер.
#[wasm_bindgen]
pub fn mount_settings(container: HtmlElement) {
    leptos::mount::mount_to(container, || leptos::prelude::view! { <app::Root /> }).forget();
}
