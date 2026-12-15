mod account;
mod forms;
mod walk;

use leptos::ev::{KeyboardEvent, SubmitEvent};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::model::{RouteKey, Routes, Settings};
use crate::sync::Cloud;
use crate::ui::{focus_el, scroll_top, BackIcon};
pub use forms::{CARD, FIELD, FOCUS, PRIMARY, SECONDARY};
use forms::{Pharmacies, SaveBack, SettingsForm, TutorTitle};
pub use account::AuthForm;
use account::{Account, RemoteAccount};
use walk::WalkRoute;

/// PIN con el que nace toda cuenta. Mientras no se cambie, el modo tutor no deja pasar de ahí.
pub const INITIAL_PIN: &str = "1234";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Pin,
    ChangePin,
    Settings,
    Profile,
    Pharmacies,
    RouteList,
    Walk,
    Contacts,
    Safety,
    Consent,
    Account,
}

#[derive(Clone, Copy)]
pub enum Glyph {
    Lock,
    Pharmacy,
    Profile,
    Phone,
    Radius,
    Walk,
    Camera,
    Chevron,
    Erase,
    Plus,
    Consent,
    Cloud,
}

impl Glyph {
    fn path(self) -> &'static str {
        match self {
            Glyph::Lock => "M8 10V7a4 4 0 0 1 8 0v3M6 10h12a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1Zm6 5v2",
            Glyph::Pharmacy => "M9 4h6v5h5v6h-5v5H9v-5H4V9h5z",
            Glyph::Profile => "M20 21H4v-3a5 5 0 0 1 5-5h6a5 5 0 0 1 5 5v3ZM16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
            Glyph::Phone => "M6 3 3 6c1 8 7 14 15 15l3-3-1-2-4-2-2 2c-3-1-5-3-6-6l2-2-2-4-2-1Z",
            Glyph::Radius => "M12 3v4m0 10v4M3 12h4m10 0h4m-9 7a7 7 0 1 0 0-14 7 7 0 0 0 0 14Zm0-7h.01",
            Glyph::Walk => "M4 18c7 0 4-12 12-12h4m-4-3 4 3-4 3M4 21a3 3 0 1 1 0-6 3 3 0 0 1 0 6Z",
            Glyph::Camera => "M4 7h4l2-3h4l2 3h4a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1Zm8 10a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z",
            Glyph::Chevron => "m9 5 7 7-7 7",
            Glyph::Erase => "M9 5h12v14H9l-7-7 7-7Zm3 4 6 6m0-6-6 6",
            Glyph::Plus => "M12 5v14M5 12h14",
            Glyph::Cloud => "M7 18a4 4 0 0 1-.5-7.97A5.5 5.5 0 0 1 17 8.5 4.5 4.5 0 0 1 17.5 18H7Z",
            Glyph::Consent => "M7 3h7l5 5v13H5V3h2Zm7 0v6h5m-10 6 2 2 4-4",
        }
    }
}

#[component]
pub fn Icon(name: Glyph, #[prop(default = "size-5")] class: &'static str) -> impl IntoView {
    view! {
        <svg aria-hidden="true" class=class viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
            <path d=name.path() />
        </svg>
    }
}

#[component]
fn PinPad(valid_pin: String, on_unlock: Callback<()>) -> impl IntoView {
    let pin = RwSignal::new(String::new());
    let error = RwSignal::new(false);
    let show_hint = valid_pin == "1234";

    let add = move |digit: char| {
        error.set(false);
        pin.update(|p| {
            if p.len() < 4 {
                p.push(digit);
            }
        });
    };
    let erase = move || {
        error.set(false);
        pin.update(|p| {
            p.pop();
        });
    };

    view! {
        <form
            class="mx-auto flex w-full max-w-[320px] flex-1 flex-col justify-center py-8"
            on:submit=move |event: SubmitEvent| {
                event.prevent_default();
                if pin.get_untracked() == valid_pin {
                    on_unlock.run(());
                } else {
                    error.set(true);
                    pin.set(String::new());
                }
            }
            on:keydown=move |event: KeyboardEvent| {
                let key = event.key();
                if let Some(digit) = key.chars().next().filter(|c| key.len() == 1 && c.is_ascii_digit()) {
                    event.prevent_default();
                    add(digit);
                } else if key == "Backspace" {
                    event.prevent_default();
                    erase();
                }
            }
        >
            <div class="mb-4 text-center">
                <div class="mx-auto mb-4 grid size-16 place-items-center rounded-[22px] bg-[#E8F5E9] text-[#71be52]">
                    <Icon name=Glyph::Lock class="size-8" />
                </div>
                <h1 id="tutor-title" tabindex="-1" class="rounded-sm text-[2rem] leading-tight font-bold text-[#121212]">"Modo tutor"</h1>
                <p class="mt-2 text-base text-[#3D4D43]">"Introduce el PIN de 4 dígitos."</p>
            </div>
            <div class="flex justify-center gap-3" aria-hidden="true">
                {(0..4)
                    .map(|i| view! {
                        <span class=move || format!(
                            "grid h-12 w-11 place-items-center rounded-xl border {}",
                            if i < pin.with(|p| p.len()) { "border-[#71be52] bg-[#E8F5E9] text-[#71be52]" } else { "border-[#B6C5BB] bg-white" }
                        )>
                            {move || if i < pin.with(|p| p.len()) {
                                view! { <span class="size-2.5 rounded-full bg-current" /> }.into_any()
                            } else {
                                view! { <span class="h-0.5 w-3 rounded-full bg-[#526558]" /> }.into_any()
                            }}
                        </span>
                    })
                    .collect_view()}
            </div>
            <p role="status" class="sr-only">{move || pin.with(|p| p.len())} " de 4 dígitos ingresados"</p>
            <p class="mt-1.5 min-h-6 text-center text-sm font-semibold text-[#0D47A1]" role="alert">
                {move || error.get().then_some("PIN incorrecto. Inténtalo de nuevo.")}
            </p>
            <div class="grid grid-cols-3 gap-2" role="group" aria-label="Teclado numérico">
                {"1234567890"
                    .chars()
                    .map(|digit| view! {
                        <button
                            type="button"
                            on:click=move |_| add(digit)
                            class=format!("{CARD} {FOCUS} min-h-14 cursor-pointer text-[1.5rem] font-semibold active:bg-[#E8F5E9] {}", if digit == '0' { "col-start-2" } else { "" })
                        >
                            {digit}
                        </button>
                    })
                    .collect_view()}
                <button
                    type="button"
                    on:click=move |_| erase()
                    aria-label="Borrar último dígito"
                    class=format!("{CARD} {FOCUS} grid min-h-[50px] cursor-pointer place-items-center text-[#71be52] active:bg-[#E8F5E9]")
                >
                    <Icon name=Glyph::Erase />
                </button>
            </div>
            <button
                type="submit"
                class=format!("{PRIMARY} mt-3")
                aria-disabled=move || (pin.with(|p| p.len()) != 4).to_string()
                on:click=move |event| {
                    if pin.with_untracked(|p| p.len()) != 4 {
                        event.prevent_default();
                    }
                }
            >
                "Entrar"
            </button>
            {show_hint.then(|| view! {
                <p class="mt-4 rounded-xl bg-[#E8F5E9] px-3 py-2 text-center text-sm text-[#71be52]">
                    "PIN inicial de prueba: " <strong>"1234"</strong>
                </p>
            })}
        </form>
    }
}

#[component]
fn ChangePin(on_done: Callback<String>) -> impl IntoView {
    let new_pin = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let (first, second) = (new_pin.get_untracked(), repeat.get_untracked());
        if first.len() != 4 || !first.chars().all(|c| c.is_ascii_digit()) {
            error.set("El PIN debe tener cuatro dígitos.".into());
        } else if first == INITIAL_PIN {
            error.set("Elige un PIN distinto del inicial.".into());
        } else if first != second {
            error.set("Los dos PIN no coinciden.".into());
        } else {
            on_done.run(first);
        }
    };

    view! {
        <TutorTitle title="Elige tu PIN" sub="El PIN inicial es 1234 y hay que cambiarlo. Servirá para entrar en el modo tutor." />
        <form on:submit=submit class=format!("{CARD} grid gap-3 p-4")>
            <label class="block text-sm font-bold">
                "Nuevo PIN"
                <input class=FIELD type="password" inputmode="numeric" maxlength="4" pattern="[0-9]{4}" autocomplete="off" required
                    prop:value=move || new_pin.get()
                    on:input=move |e| new_pin.set(event_target_value(&e)) />
            </label>
            <label class="block text-sm font-bold">
                "Repetir PIN"
                <input class=FIELD type="password" inputmode="numeric" maxlength="4" pattern="[0-9]{4}" autocomplete="off" required
                    prop:value=move || repeat.get()
                    on:input=move |e| repeat.set(event_target_value(&e)) />
            </label>
            <Show when=move || !error.with(String::is_empty)>
                <p role="alert" class="rounded-xl bg-[#FFEBEE] px-3 py-2 text-sm font-semibold text-[#B71C1C]">{move || error.get()}</p>
            </Show>
            <button type="submit" class=PRIMARY>"Guardar PIN"</button>
            <p class="text-sm text-[#3D4D43]">"El PIN es un bloqueo de este móvil: si cambias de móvil se pedirá de nuevo."</p>
        </form>
    }
}

#[component]
fn MenuRow(title: &'static str, icon: Glyph, subtitle: String, on_click: Callback<()>) -> impl IntoView {
    let blue = matches!(icon, Glyph::Phone | Glyph::Radius | Glyph::Consent | Glyph::Cloud);
    view! {
        <button
            type="button"
            on:click=move |_| on_click.run(())
            class=format!("relative flex min-h-[68px] w-full cursor-pointer items-center gap-3 px-3 py-2 text-left first:rounded-t-[20px] last:rounded-b-[20px] hover:bg-[#F7FAF7] focus-visible:z-10 {FOCUS}")
        >
            <span class=format!(
                "grid size-10 shrink-0 place-items-center rounded-xl {}",
                if blue { "bg-[#E3F2FD] text-[#0D47A1]" } else { "bg-[#E8F5E9] text-[#71be52]" }
            )>
                <Icon name=icon />
            </span>
            <span class="min-w-0 flex-1">
                <span class="block text-base font-semibold">{title}</span>
                <span class="block text-sm break-words text-[#3D4D43]">{subtitle}</span>
            </span>
            <Icon name=Glyph::Chevron class="size-5 shrink-0 text-[#3D4D43]" />
        </button>
    }
}

#[component]
fn SettingsMenu(settings: Settings, notice: String, on_page: Callback<Page>, #[prop(optional)] remote: bool) -> impl IntoView {
    let usual = settings
        .pharmacies
        .iter()
        .find(|p| p.id == settings.usual)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Sin farmacia habitual".into());
    let rows = [
        (Page::Profile, "Perfil de la persona", Glyph::Profile, format!("{} · datos y accesibilidad", settings.profile.preferred)),
        (Page::Pharmacies, "Farmacias", Glyph::Pharmacy, usual),
        (Page::RouteList, "Rutas y fotos", Glyph::Walk, "Trayectos de ida y vuelta · hitos".to_string()),
        (Page::Contacts, "Contactos de emergencia", Glyph::Phone, "Contacto principal y secundario".to_string()),
        (Page::Safety, "Seguridad", Glyph::Radius, format!("{} m de tolerancia · PIN y avisos", settings.safety.radius)),
        (Page::Consent, "Consentimientos", Glyph::Consent, "Autorizaciones, firma y fecha".to_string()),
        if remote {
            (Page::Account, "Esta persona", Glyph::Cloud, "Dejar de gestionarla o borrar su cuenta".to_string())
        } else {
            (
                Page::Account,
                "Cuenta y copia en la nube",
                Glyph::Cloud,
                use_context::<Cloud>()
                    .and_then(|cloud| cloud.username.get_untracked())
                    .unwrap_or_else(|| "Sin cuenta · opcional".into()),
            )
        },
    ];

    view! {
        <TutorTitle title="Configuración" sub=format!("Prepara el trayecto y la ayuda de {}.", settings.profile.preferred) />
        {(!notice.is_empty()).then(|| view! {
            <p role="status" class="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#71be52]">{notice.clone()}</p>
        })}
        <div class=format!("{CARD} divide-y divide-[#DEE5DF]")>
            {rows
                .into_iter()
                .map(|(page, title, icon, subtitle)| view! {
                    <MenuRow title icon subtitle on_click=Callback::new(move |_| on_page.run(page)) />
                })
                .collect_view()}
        </div>
        <p class="mt-4 rounded-xl bg-[#E3F2FD] px-3 py-2.5 text-sm text-[#0D47A1]">
            <strong>"Modo de prueba."</strong>
            " Los cambios se guardan solo durante esta sesión. No uses datos personales reales."
        </p>
    }
}

#[component]
pub fn TutorMode(
    settings: RwSignal<Settings>,
    routes: RwSignal<Routes>,
    on_exit: Callback<()>,
    /// Un tutor edita a distancia a otra persona: sin PIN, sin fotos nuevas y con acciones sobre la persona.
    #[prop(optional)]
    remote: bool,
    #[prop(optional)] on_leave: Option<Callback<()>>,
    #[prop(optional)] on_delete: Option<Callback<()>>,
    #[prop(optional, into)] person_name: String,
    #[prop(optional, into)] person_id: String,
) -> impl IntoView {
    let person_name = StoredValue::new(person_name);
    let person_id = StoredValue::new(person_id);
    let page = RwSignal::new(if remote { Page::Settings } else { Page::Pin });
    let route = RwSignal::new(RouteKey::Out);
    let notice = RwSignal::new(String::new());
    let frame = NodeRef::<html::Main>::new();

    Effect::new(move |_| {
        page.track();
        scroll_top();
        request_animation_frame(move || {
            if let Some(main) = frame.get_untracked() {
                if let Ok(Some(title)) = main.query_selector("h1") {
                    if let Ok(title) = title.dyn_into::<web_sys::HtmlElement>() {
                        focus_el(&title);
                    }
                }
            }
        });
    });

    let go_back = move || match page.get_untracked() {
        Page::Pin | Page::ChangePin | Page::Settings => on_exit.run(()),
        Page::Walk => page.set(Page::RouteList),
        _ => page.set(Page::Settings),
    };
    let go_back_cb = Callback::new(move |_| go_back());
    let save_settings = Callback::new(move |next: Settings| {
        settings.set(next);
        notice.set("Cambios guardados en esta sesión.".into());
        page.set(Page::Settings);
    });

    view! {
        <main
            node_ref=frame
            aria-labelledby="tutor-title"
            class="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col bg-[#F5F5F7] px-5 pt-[max(16px,env(safe-area-inset-top))] pb-[max(24px,env(safe-area-inset-bottom))] min-[520px]:my-6 min-[520px]:min-h-[min(844px,calc(100dvh-48px))] min-[520px]:rounded-[32px] min-[520px]:border min-[520px]:border-[#DDE3DE] min-[520px]:px-6"
        >
            <header class="mb-5 flex items-center gap-3 border-b border-[#DEE5DF] pb-3">
                <button
                    type="button"
                    on:click=move |_| go_back()
                    aria-label=move || match page.get() {
                        Page::Pin | Page::ChangePin | Page::Settings => "Volver al inicio",
                        Page::Walk => "Volver a rutas y fotos",
                        _ => "Volver a configuración",
                    }
                    class=format!("{CARD} {FOCUS} grid size-11 shrink-0 cursor-pointer place-items-center text-[#71be52]")
                >
                    <BackIcon />
                </button>
                <p class="min-w-0 flex-1 text-lg font-bold text-[#71be52]">"MiFarmacia"</p>
                <span class="rounded-full bg-[#E8F5E9] px-3 py-1 text-xs font-bold tracking-[0.08em] text-[#71be52] uppercase">"Tutor"</span>
            </header>

            {move || match page.get() {
                Page::Pin => view! {
                    <PinPad valid_pin=settings.with_untracked(|s| s.safety.pin.clone()) on_unlock=Callback::new(move |_| {
                        // Con el PIN inicial toca elegir uno propio antes de seguir.
                        let initial = settings.with_untracked(|s| s.safety.pin == INITIAL_PIN);
                        page.set(if initial { Page::ChangePin } else { Page::Settings });
                    }) />
                }
                .into_any(),
                Page::Settings => view! {
                    <SettingsMenu
                        settings=settings.get_untracked()
                        notice=notice.get_untracked()
                        remote
                        on_page=Callback::new(move |next| {
                            notice.set(String::new());
                            page.set(next);
                        })
                    />
                }
                .into_any(),
                section @ (Page::Profile | Page::Contacts | Page::Safety | Page::Consent) => view! {
                    <SettingsForm page=section settings=settings.get_untracked() on_save=save_settings on_back=go_back_cb remote />
                }
                .into_any(),
                Page::ChangePin => view! {
                    <ChangePin on_done=Callback::new(move |pin: String| {
                        settings.update(|s| s.safety.pin = pin);
                        notice.set("PIN cambiado. Apúntalo: no se puede recuperar.".into());
                        page.set(Page::Settings);
                    }) />
                }
                .into_any(),
                Page::Account if remote => view! {
                    <RemoteAccount
                        name=person_name.get_value()
                        person_id=person_id.get_value()
                        on_leave=on_leave.unwrap_or_else(|| Callback::new(|_| {}))
                        on_delete=on_delete.unwrap_or_else(|| Callback::new(|_| {}))
                        on_back=go_back_cb
                    />
                }
                .into_any(),
                Page::Account => view! { <Account on_back=go_back_cb /> }.into_any(),
                Page::Pharmacies => view! {
                    <Pharmacies settings=settings.get_untracked() on_save=save_settings on_back=go_back_cb />
                }
                .into_any(),
                Page::RouteList => view! {
                    <TutorTitle title="Rutas y fotos" sub="Configura los hitos de ida y de vuelta por separado." />
                    {move || {
                        let text = notice.get();
                        (!text.is_empty()).then(|| view! {
                            <p role="status" class="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#71be52]">{text}</p>
                        })
                    }}
                    <div class=format!("{CARD} divide-y divide-[#DEE5DF]")>
                        {[RouteKey::Out, RouteKey::Back]
                            .into_iter()
                            .map(|key| {
                                let count = routes.with_untracked(|r| r.get(key).len());
                                view! {
                                    <MenuRow
                                        title=key.name()
                                        icon=Glyph::Walk
                                        subtitle=format!("{count} {}", if count == 1 { "hito" } else { "hitos" })
                                        on_click=Callback::new(move |_| {
                                            notice.set(String::new());
                                            route.set(key);
                                            page.set(Page::Walk);
                                        })
                                    />
                                }
                            })
                            .collect_view()}
                    </div>
                    <SaveBack
                        on_back=go_back_cb
                        on_save=Callback::new(move |_| {
                            notice.set("Rutas guardadas en esta sesión.".into());
                            page.set(Page::Settings);
                        })
                    />
                }
                .into_any(),
                Page::Walk => {
                    let key = route.get_untracked();
                    view! {
                        <WalkRoute
                            route=key
                            saved_steps=routes.with_untracked(|r| r.get(key).clone())
                            allow_photos=settings.with_untracked(|s| s.consent.photos)
                            remote
                            on_back=go_back_cb
                            on_save=Callback::new(move |steps| {
                                routes.update(|r| r.set(key, steps));
                                notice.set("Ruta guardada en esta sesión.".into());
                                page.set(Page::RouteList);
                            })
                        />
                    }
                    .into_any()
                }
            }}
        </main>
    }
}
