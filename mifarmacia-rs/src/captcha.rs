//! Verificación contra cuentas falsas con Cloudflare Turnstile.
//!
//! Si `TURNSTILE_SITE_KEY` está vacía, todo esto se salta. Si no, el formulario de entrada
//! pinta el widget y manda el token a Supabase, que lo comprueba con la clave secreta.

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::config::TURNSTILE_SITE_KEY;

const SCRIPT: &str = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";

pub fn enabled() -> bool {
    !TURNSTILE_SITE_KEY.is_empty()
}

fn turnstile() -> Option<JsValue> {
    js_sys::Reflect::get(&window(), &"turnstile".into()).ok().filter(|v| !v.is_undefined())
}

fn call(target: &JsValue, name: &str, args: &[&JsValue]) -> Option<JsValue> {
    let function = js_sys::Reflect::get(target, &name.into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
    match args {
        [] => function.call0(target).ok(),
        [a] => function.call1(target, a).ok(),
        [a, b] => function.call2(target, a, b).ok(),
        _ => None,
    }
}

fn load_script() {
    if document().query_selector("script[data-turnstile]").ok().flatten().is_some() {
        return;
    }
    if let (Ok(script), Some(body)) = (document().create_element("script"), document().body()) {
        let _ = script.set_attribute("src", SCRIPT);
        let _ = script.set_attribute("async", "");
        let _ = script.set_attribute("data-turnstile", "");
        let _ = body.append_child(&script);
    }
}

/// Pinta el widget dentro de `container` y avisa con el token cada vez que se resuelve
/// (`Some`) o caduca o falla (`None`). Devuelve el identificador del widget cuando está listo.
pub fn render(container: web_sys::HtmlElement, on_token: Callback<Option<String>>, widget: StoredValue<Option<JsValue>, LocalStorage>) {
    load_script();
    let tries = StoredValue::new(0u32);
    fn attempt(container: web_sys::HtmlElement, on_token: Callback<Option<String>>, widget: StoredValue<Option<JsValue>, LocalStorage>, tries: StoredValue<u32>) {
        let Some(api) = turnstile() else {
            // El script aún no ha cargado: se reintenta unos segundos.
            let n = tries.get_value() + 1;
            tries.set_value(n);
            if n < 60 {
                set_timeout(move || attempt(container, on_token, widget, tries), std::time::Duration::from_millis(250));
            }
            return;
        };
        let options = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&options, &"sitekey".into(), &TURNSTILE_SITE_KEY.into());
        let _ = js_sys::Reflect::set(&options, &"language".into(), &"es".into());
        let on_ok = Closure::<dyn Fn(JsValue)>::new(move |token: JsValue| on_token.run(token.as_string()));
        let on_bad = Closure::<dyn Fn()>::new(move || on_token.run(None));
        let _ = js_sys::Reflect::set(&options, &"callback".into(), on_ok.as_ref());
        let _ = js_sys::Reflect::set(&options, &"expired-callback".into(), on_bad.as_ref());
        let _ = js_sys::Reflect::set(&options, &"error-callback".into(), on_bad.as_ref());
        // Los callbacks deben seguir vivos mientras exista el widget.
        on_ok.forget();
        on_bad.forget();
        if let Some(id) = call(&api, "render", &[container.as_ref(), options.as_ref()]) {
            widget.set_value(Some(id));
        }
    }
    attempt(container, on_token, widget, tries);
}

/// El token solo vale una vez: tras cada intento hay que pedir uno nuevo.
pub fn reset(widget: StoredValue<Option<JsValue>, LocalStorage>) {
    if let (Some(api), Some(id)) = (turnstile(), widget.get_value()) {
        let _ = call(&api, "reset", &[&id]);
    }
}

/// Quita el widget (al salir de la pantalla) para que Turnstile no se quede con referencias a nodos que ya no existen.
pub fn remove(widget: StoredValue<Option<JsValue>, LocalStorage>) {
    if let (Some(api), Some(id)) = (turnstile(), widget.try_get_value().flatten()) {
        let _ = call(&api, "remove", &[&id]);
    }
}
