//! Pantalla que exige instalar la app en el móvil antes de usarla.
//!
//! Una PWA no se puede instalar a la fuerza, pero sí se puede no mostrar nada más hasta que
//! esté instalada. Esto es importante en iOS: la app instalada y Safari tienen almacenamiento
//! separado, así que cualquier dato creado antes de instalar no pasaría a la app.

use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::ui::FOCUS_RING;

fn user_agent() -> String {
    window().navigator().user_agent().unwrap_or_default()
}

fn matches(pattern: &str, text: &str) -> bool {
    js_sys::RegExp::new(pattern, "i").test(text)
}

fn is_ios() -> bool {
    let navigator = window().navigator();
    let ipad_as_mac = navigator.platform().map(|p| p == "MacIntel").unwrap_or(false) && navigator.max_touch_points() > 1;
    matches("iPhone|iPad|iPod", &user_agent()) || ipad_as_mac
}

fn is_mobile() -> bool {
    is_ios() || matches("Android", &user_agent())
}

/// Navegadores integrados en otras apps (redes sociales, mensajería): desde ahí no se puede instalar.
fn is_in_app_browser() -> bool {
    matches("FBAN|FBAV|Instagram|WhatsApp|Line/|Twitter|MicroMessenger|TikTok|; wv\\)", &user_agent())
}

fn is_standalone() -> bool {
    let media = window()
        .match_media("(display-mode: standalone)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    // Safari en iOS no responde a display-mode: usa su propia propiedad.
    let ios_flag = js_sys::Reflect::get(&window().navigator(), &"standalone".into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    media || ios_flag
}

/// Muestra la app solo si ya está instalada (o si se abre desde un ordenador).
#[component]
pub fn InstallGate(children: ChildrenFn) -> impl IntoView {
    if is_mobile() && !is_standalone() {
        view! { <InstallScreen /> }.into_any()
    } else {
        children().into_any()
    }
}

#[component]
fn InstallScreen() -> impl IntoView {
    let ios = is_ios();
    let embedded = is_in_app_browser();
    let deferred = StoredValue::new_local(None::<JsValue>);
    let can_prompt = RwSignal::new(false);
    let declined = RwSignal::new(false);

    // Android (Chrome) avisa cuando la app se puede instalar con un botón propio.
    window_event_listener_untyped("beforeinstallprompt", move |event| {
        event.prevent_default();
        deferred.set_value(Some(event.into()));
        can_prompt.set(true);
    });

    let install = move |_| {
        let Some(event) = deferred.get_value() else { return };
        let Ok(prompt) = js_sys::Reflect::get(&event, &"prompt".into()).and_then(|f| f.dyn_into::<js_sys::Function>()) else {
            return;
        };
        let Ok(result) = prompt.call0(&event) else { return };
        leptos::task::spawn_local(async move {
            let outcome = JsFuture::from(js_sys::Promise::from(result)).await;
            let accepted = outcome
                .ok()
                .and_then(|o| js_sys::Reflect::get(&o, &"outcome".into()).ok())
                .and_then(|v| v.as_string())
                .map(|v| v == "accepted")
                .unwrap_or(false);
            declined.set(!accepted);
        });
    };

    view! {
        <main class="mx-auto flex min-h-dvh w-full max-w-[560px] flex-col gap-5 bg-white px-6 py-10 text-[#121212]">
            <img src="/icon-192.png" alt="" class="size-24 rounded-3xl" />
            <h1 class="text-[2rem] leading-tight font-bold">"Instala MiFarmacia"</h1>
            <p class="text-[1.125rem] leading-[1.5]">
                "Para usarla en el móvil, primero hay que añadirla a la pantalla de inicio. "
                "Así se abre como una app, funciona sin cobertura y guarda bien tus fotos."
            </p>

            {if embedded {
                view! {
                    <p role="alert" class="rounded-2xl bg-[#FFF3E0] p-4 text-[1.125rem] font-semibold">
                        "Estás dentro de otra aplicación y desde aquí no se puede instalar. "
                        "Abre este enlace en "
                        {if ios { "Safari" } else { "Chrome" }}
                        " (menú ⋮ o botón de compartir → \"Abrir en el navegador\")."
                    </p>
                }
                .into_any()
            } else if ios {
                view! {
                    <ol class="grid list-decimal gap-3 pl-6 text-[1.125rem] leading-[1.5]">
                        <li>
                            "Pulsa el botón Compartir "
                            <svg aria-hidden="true" class="inline size-6 align-text-bottom" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                <path d="M12 3v12M8 7l4-4 4 4M6 11H5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-8a1 1 0 0 0-1-1h-1" />
                            </svg>
                            " (el cuadrado con una flecha hacia arriba, abajo o arriba del navegador)."
                        </li>
                        <li>"Baja y elige " <strong>"Añadir a pantalla de inicio"</strong> "."</li>
                        <li>"Pulsa " <strong>"Añadir"</strong> "."</li>
                        <li>"Cierra el navegador y abre MiFarmacia desde su icono."</li>
                    </ol>
                }
                .into_any()
            } else {
                view! {
                    <Show
                        when=move || can_prompt.get()
                        fallback=|| view! {
                            <ol class="grid list-decimal gap-3 pl-6 text-[1.125rem] leading-[1.5]">
                                <li>"Abre el menú del navegador (los tres puntos ⋮)."</li>
                                <li>"Elige " <strong>"Instalar aplicación"</strong> " o " <strong>"Añadir a pantalla de inicio"</strong> "."</li>
                                <li>"Abre MiFarmacia desde su icono."</li>
                            </ol>
                        }
                    >
                        <button
                            type="button"
                            on:click=install
                            class=format!("min-h-16 rounded-3xl bg-[#71be52] px-6 text-[1.25rem] font-bold text-[#121212] {FOCUS_RING}")
                        >
                            "Instalar la app"
                        </button>
                    </Show>
                    <Show when=move || declined.get()>
                        <p role="status" class="text-[1.125rem]">"No se ha instalado. Pulsa el botón cuando quieras volver a intentarlo."</p>
                    </Show>
                }
                .into_any()
            }}
        </main>
    }
}
