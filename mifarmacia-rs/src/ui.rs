use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{FocusOptions, HtmlElement};

pub const FOCUS_RING: &str = "focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-[#121212]";

/// Da el foco sin mover el scroll.
pub fn focus_el(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

pub fn scroll_top() {
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

pub fn performance_now() -> f64 {
    window().performance().map(|p| p.now()).unwrap_or(0.0)
}

pub fn open_url(url: &str) {
    let _ = window().location().set_href(url);
}

/// Número de teléfono dejando solo dígitos y "+".
pub fn dial_number(raw: &str) -> String {
    raw.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect()
}

pub fn unique_id() -> String {
    format!("{:x}-{:x}", js_sys::Date::now() as u64, (js_sys::Math::random() * 1e12) as u64)
}

/// Enfoca un elemento de tipo cualquiera guardado en un NodeRef, si ya existe.
pub fn focus_ref<E>(node: NodeRef<E>)
where
    E: leptos::tachys::html::element::ElementType,
    E::Output: JsCast + Clone + 'static,
{
    if let Some(element) = node.get_untracked() {
        focus_el(element.unchecked_ref());
    }
}

#[component]
pub fn BackIcon() -> impl IntoView {
    view! {
        <svg aria-hidden="true" class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M20 12H4m7-7-7 7 7 7" />
        </svg>
    }
}
