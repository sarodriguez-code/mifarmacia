//! Pantalla de inicio de una cuenta de tutor: las personas que gestiona y su edición a distancia.

use std::time::Duration;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::cloud::{self, Error, Person, PersonSave};
use crate::model::{Routes, Settings};
use crate::sync::{digest, payload_of, Cloud};
use crate::tutor::{TutorMode, CARD, FIELD, FOCUS, PRIMARY, SECONDARY};

#[component]
pub fn TutorHome() -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    let people = RwSignal::new(Vec::<Person>::new());
    let loaded = RwSignal::new(false);
    let open = RwSignal::new(None::<Person>);
    let code = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::people(&session).await
            }
            .await;
            match result {
                Ok(list) => {
                    let _ = people.try_set(list);
                    let _ = loaded.try_set(true);
                }
                Err(Error::Auth) => cloud.session_expired(),
                Err(error) => {
                    let _ = message.try_set(error.message());
                    let _ = loaded.try_set(true);
                }
            }
        });
    };
    load();

    let link = move |event: SubmitEvent| {
        event.prevent_default();
        let text = code.get_untracked().trim().to_string();
        if text.chars().filter(char::is_ascii_alphanumeric).count() < 10 {
            message.set("Escribe el código completo que te ha dado la persona.".into());
            return;
        }
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::redeem_code(&session, &text).await
            }
            .await;
            match result {
                Ok(()) => {
                    code.set(String::new());
                    message.set("Persona añadida.".into());
                    load();
                }
                Err(Error::Auth) => cloud.session_expired(),
                Err(error) => message.set(error.message()),
            }
            let _ = busy.try_set(false);
        });
    };

    move || match open.get() {
        Some(person) => view! {
            <PersonEditor
                person
                on_exit=Callback::new(move |_| {
                    open.set(None);
                    load();
                })
            />
        }
        .into_any(),
        None => view! {
            <main class="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col gap-4 bg-[#F5F5F7] px-5 py-8 text-[#121212]">
                <header class="flex items-center gap-3 border-b border-[#DEE5DF] pb-3">
                    <p class="min-w-0 flex-1 text-lg font-bold text-[#71be52]">"MiFarmacia"</p>
                    <span class="rounded-full bg-[#E8F5E9] px-3 py-1 text-xs font-bold tracking-[0.08em] text-[#71be52] uppercase">"Tutor"</span>
                </header>
                <div>
                    <h1 class="text-[2rem] leading-tight font-bold">"Mis personas"</h1>
                    <p class="mt-1.5 text-sm text-[#3D4D43]">{move || cloud.username.get().map(|u| format!("Sesión de {u}")).unwrap_or_default()}</p>
                </div>

                <Show when=move || !message.with(String::is_empty)>
                    <p role="status" class="rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#124416]">{move || message.get()}</p>
                </Show>

                <Show
                    when=move || !people.with(Vec::is_empty)
                    fallback=move || view! {
                        <p class=format!("{CARD} p-4 text-base text-[#3D4D43]")>
                            {move || if loaded.get() {
                                "Todavía no gestionas a nadie. Pide a la persona que genere un código de vinculación en su móvil (Modo tutor → Cuenta) y escríbelo abajo."
                            } else {
                                "Cargando…"
                            }}
                        </p>
                    }
                >
                    <ul class=format!("{CARD} divide-y divide-[#DEE5DF]")>
                        <For each=move || people.get() key=|p| p.id.clone() let:person>
                            {
                                let chosen = person.clone();
                                let title = if person.name.is_empty() { person.username.clone() } else { person.name.clone() };
                                view! {
                                    <li>
                                        <button
                                            type="button"
                                            class=format!("flex min-h-[64px] w-full cursor-pointer items-center justify-between gap-3 px-4 py-2 text-left first:rounded-t-[20px] last:rounded-b-[20px] hover:bg-[#F7FAF7] {FOCUS}")
                                            on:click=move |_| open.set(Some(chosen.clone()))
                                        >
                                            <span class="min-w-0">
                                                <span class="block text-base font-semibold break-words">{title}</span>
                                                <span class="block text-sm break-all text-[#3D4D43]">{person.username.clone()}</span>
                                            </span>
                                            <span class="text-sm font-semibold text-[#71be52]">"Gestionar"</span>
                                        </button>
                                    </li>
                                }
                            }
                        </For>
                    </ul>
                </Show>

                <form on:submit=link class=format!("{CARD} grid gap-3 p-4")>
                    <h2 class="text-lg font-bold">"Añadir persona"</h2>
                    <label class="block text-sm font-bold">
                        "Código de vinculación"
                        <input class=FIELD type="text" name="code" autocomplete="off" autocapitalize="characters" spellcheck="false" maxlength="14" required
                            prop:value=move || code.get()
                            on:input=move |e| code.set(event_target_value(&e)) />
                    </label>
                    <button type="submit" class=PRIMARY disabled=move || busy.get()>"Vincular"</button>
                    <p class="text-sm text-[#3D4D43]">"El código vale 15 minutos y un solo uso."</p>
                </form>

                <button type="button" class=format!("{SECONDARY} {FOCUS}") on:click=move |_| cloud.sign_out()>"Cerrar sesión"</button>
            </main>
        }
        .into_any(),
    }
}

#[derive(Clone, PartialEq)]
enum Load {
    Loading,
    Failed(String),
    Ready,
}

/// Edita los datos de una persona desde la cuenta del tutor. Los cambios se guardan solos, pero
/// solo si nadie más los ha cambiado mientras tanto (por ejemplo, la propia persona).
#[component]
fn PersonEditor(person: Person, on_exit: Callback<()>) -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    let settings = RwSignal::new(Settings::default());
    let routes = RwSignal::new(Routes::default());
    let state = RwSignal::new(Load::Loading);
    let status = RwSignal::new(String::new());
    let changed_elsewhere = RwSignal::new(false);
    let id = StoredValue::new(person.id.clone());
    let read_at = StoredValue::new(String::new());
    let saved_hash = StoredValue::new(String::new());
    let generation = StoredValue::new(0u32);
    let name = if person.name.is_empty() { person.username.clone() } else { person.name.clone() };

    let load = move || {
        state.set(Load::Loading);
        changed_elsewhere.set(false);
        status.set(String::new());
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::pull_person(&session, &id.get_value()).await
            }
            .await;
            match result {
                Ok(Some(remote)) => {
                    let next_settings: Settings = serde_json::from_value(remote.ajustes).unwrap_or_default();
                    let next_routes: Routes = serde_json::from_value(remote.rutas).unwrap_or_default();
                    let (a, r) = payload_of(&next_settings, &next_routes);
                    let _ = saved_hash.try_set_value(digest(&a, &r));
                    let _ = read_at.try_set_value(remote.updated_at);
                    let _ = settings.try_set(next_settings);
                    let _ = routes.try_set(next_routes);
                    let _ = state.try_set(Load::Ready);
                }
                Ok(None) => {
                    let _ = state.try_set(Load::Failed("Ya no tienes acceso a esta persona.".into()));
                }
                Err(Error::Auth) => cloud.session_expired(),
                Err(error) => {
                    let _ = state.try_set(Load::Failed(error.message()));
                }
            }
        });
    };
    load();

    // Sube los cambios pendientes. Devuelve cuando termina, para poder esperar antes de salir.
    let push = move || async move {
        if state.get_untracked() != Load::Ready || changed_elsewhere.get_untracked() {
            return;
        }
        let (ajustes, rutas) = payload_of(&settings.get_untracked(), &routes.get_untracked());
        let hash = digest(&ajustes, &rutas);
        if saved_hash.get_value() == hash {
            return;
        }
        let _ = status.try_set("Guardando…".into());
        let result = async {
            let session = cloud::ensure_session().await?;
            cloud::push_person(&session, &id.get_value(), &read_at.get_value(), &ajustes, &rutas).await
        }
        .await;
        match result {
            Ok(PersonSave::Saved(at)) => {
                let _ = read_at.try_set_value(at);
                let _ = saved_hash.try_set_value(hash);
                let _ = status.try_set("Guardado en la nube.".into());
            }
            Ok(PersonSave::Changed) => {
                let _ = changed_elsewhere.try_set(true);
                let _ = status.try_set(String::new());
            }
            Err(Error::Auth) => cloud.session_expired(),
            Err(error) => {
                let _ = status.try_set(error.message());
            }
        }
    };

    // Cada cambio se guarda pasado un momento, para no enviar una petición por cada tecla.
    Effect::new(move |previous: Option<()>| {
        settings.track();
        routes.track();
        if previous.is_none() || state.get_untracked() != Load::Ready {
            return;
        }
        let current = generation.get_value() + 1;
        generation.set_value(current);
        set_timeout(
            move || {
                if generation.try_get_value() == Some(current) {
                    spawn_local(push());
                }
            },
            Duration::from_millis(1200),
        );
    });

    // Antes de salir se guarda lo que quede pendiente.
    let leave_screen = move || {
        spawn_local(async move {
            push().await;
            on_exit.run(());
        });
    };
    let stop_managing = move || {
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::leave_person(&session, &id.get_value()).await
            }
            .await;
            match result {
                Ok(()) => on_exit.run(()),
                Err(error) => status.set(error.message()),
            }
        });
    };
    let delete_account = move || {
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::delete_person_account(&session, &id.get_value()).await
            }
            .await;
            match result {
                Ok(()) => on_exit.run(()),
                Err(error) => status.set(error.message()),
            }
        });
    };

    move || match state.get() {
        Load::Loading => view! {
            <main class="mx-auto grid min-h-dvh w-full max-w-[460px] place-content-center bg-[#F5F5F7] px-5 text-center">
                <p role="status" class="text-lg font-semibold">"Cargando los datos de la persona…"</p>
            </main>
        }
        .into_any(),
        Load::Failed(text) => view! {
            <main class="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col justify-center gap-3 bg-[#F5F5F7] px-5">
                <p role="alert" class="rounded-xl bg-[#FFEBEE] px-3 py-2 text-base font-semibold text-[#B71C1C]">{text}</p>
                <button type="button" class=PRIMARY on:click=move |_| load()>"Reintentar"</button>
                <button type="button" class=SECONDARY on:click=move |_| on_exit.run(())>"Volver a mis personas"</button>
            </main>
        }
        .into_any(),
        Load::Ready => view! {
            <Show when=move || !status.with(String::is_empty) || changed_elsewhere.get()>
                <div role="status" class="fixed inset-x-3 bottom-3 z-50 mx-auto grid max-w-[440px] gap-2 rounded-2xl bg-[#124416] px-4 py-3 text-sm font-semibold text-white">
                    <Show
                        when=move || changed_elsewhere.get()
                        fallback=move || view! { <span>{move || status.get()}</span> }
                    >
                        <span>"La persona ha cambiado sus datos mientras editabas, o ya no tienes acceso. Tus últimos cambios no se han guardado."</span>
                        <button type="button" class="min-h-11 cursor-pointer rounded-xl bg-white px-3 text-[#124416]" on:click=move |_| load()>
                            "Recargar los datos de la persona"
                        </button>
                    </Show>
                </div>
            </Show>
            <TutorMode
                settings
                routes
                remote=true
                person_name=name.clone()
                person_id=id.get_value()
                on_exit=Callback::new(move |_| leave_screen())
                on_leave=Callback::new(move |_| stop_managing())
                on_delete=Callback::new(move |_| delete_account())
            />
        }
        .into_any(),
    }
}
