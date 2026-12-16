use leptos::html;
use leptos::prelude::*;

use crate::model::{Reading, RouteKey, Routes, Settings, TextSize};
use crate::route::GuidedRoute;
use crate::sos::SosFlow;
use crate::storage::{persistent, StorageFull};
use crate::tutor::{AuthForm, TutorMode};
use crate::ui::{focus_el, scroll_top, FOCUS_RING};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Route,
    Sos,
    Tutor,
}

/// Desde qué pantalla se vuelve al inicio, para devolver el foco al botón que la abrió.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReturnFocus {
    Route,
    Sos,
    Tutor,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionId {
    Pharmacy,
    Home,
    Help,
}

#[derive(Clone, Copy)]
struct Action {
    id: ActionId,
    label: &'static str,
    colors: &'static str,
    message: &'static str,
}

const ACTIONS: [Action; 3] = [
    Action {
        id: ActionId::Pharmacy,
        label: "Ir a la farmacia",
        colors: "border-[#71be52] bg-[#71be52] text-[#E8F5E9] active:border-[#E8F5E9]",
        message: "Todavía no hay un camino guardado para ir a la farmacia.",
    },
    Action {
        id: ActionId::Home,
        label: "Volver a casa",
        colors: "border-[#0D47A1] bg-[#0D47A1] text-[#E3F2FD] active:border-[#E3F2FD]",
        message: "Todavía no hay un camino guardado para volver a casa.",
    },
    Action {
        id: ActionId::Help,
        label: "Pedir ayuda",
        colors: "border-[#B71C1C] bg-[#B71C1C] text-[#FFEBEE] active:border-[#FFEBEE]",
        message: "",
    },
];

#[component]
pub fn Pictogram(kind: ActionId) -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            focusable="false"
            class="size-[86px] shrink-0"
            viewBox="0 0 72 72"
            fill="none"
            stroke="currentColor"
            stroke-width="3.5"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            {match kind {
                ActionId::Pharmacy => view! {
                    <path d="M30 7h12a4 4 0 0 1 4 4v15h15a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4H46v15a4 4 0 0 1-4 4H30a4 4 0 0 1-4-4V46H11a4 4 0 0 1-4-4V30a4 4 0 0 1 4-4h15V11a4 4 0 0 1 4-4Z" />
                }
                .into_any(),
                ActionId::Home => view! {
                    <path d="M5 33 33.5 8.5a4 4 0 0 1 5 0L67 33M12 27v31a5 5 0 0 0 5 5h38a5 5 0 0 0 5-5V27" />
                    <path d="M28 63V45a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v18" />
                }
                .into_any(),
                ActionId::Help => view! {
                    <path d="m14 7-5 3a8 8 0 0 0-4 8c3 24 26 47 50 49a8 8 0 0 0 8-4l3-5a4 4 0 0 0-1-5l-12-8a4 4 0 0 0-5 1l-5 6c-10-4-19-13-23-23l6-5a4 4 0 0 0 1-5L19 7a4 4 0 0 0-5 0Z" />
                    <path d="M52 8v17m0 8h.01" />
                }
                .into_any(),
            }}
        </svg>
    }
}

#[component]
pub fn App() -> impl IntoView {
    let storage_full = RwSignal::new(false);
    provide_context(StorageFull(storage_full));

    let settings = persistent(crate::storage::SETTINGS_KEY, Settings::default());
    let routes = persistent(crate::storage::ROUTES_KEY, Routes::default());
    let cloud = crate::sync::Cloud::new(settings, routes);
    provide_context(cloud);
    // Las fotos viven en IndexedDB; se migran las antiguas y se pide no perder los datos por falta de espacio.
    crate::photos::request_persistence();
    leptos::task::spawn_local(crate::photos::migrate_and_clean(routes));
    let screen = RwSignal::new(Screen::Home);
    let active_route = RwSignal::new(RouteKey::Out);
    let return_focus = StoredValue::new(None::<ReturnFocus>);

    let exit = move |from: ReturnFocus| {
        return_focus.set_value(Some(from));
        screen.set(Screen::Home);
    };

    move || {
        // Sin sesión iniciada solo se ve la pantalla de entrada. Una vez dentro, la sesión se
        // conserva y la app funciona sin conexión.
        if cloud.username.get().is_none() {
            return view! { <LoginScreen /> }.into_any();
        }
        if cloud.tutor.get() {
            return view! { <crate::tutor_home::TutorHome /> }.into_any();
        }
        match screen.get() {
        Screen::Tutor => view! {
            <Show when=move || storage_full.get()>
                <p role="alert" class="fixed inset-x-3 top-3 z-50 rounded-2xl bg-[#B71C1C] px-4 py-3 text-base font-semibold text-white">
                    "No hay espacio para guardar. Borra algún hito o reduce las fotos."
                </p>
            </Show>
            <TutorMode settings routes on_exit=Callback::new(move |_| exit(ReturnFocus::Tutor)) />
        }
        .into_any(),
        Screen::Sos => {
            let s = settings.get_untracked();
            let contact = if s.contacts.primary.phone.is_empty() {
                s.contacts.secondary.phone.clone()
            } else {
                s.contacts.primary.phone.clone()
            };
            view! {
                <SosFlow contact name=s.profile.preferred on_exit=Callback::new(move |_| exit(ReturnFocus::Sos)) />
            }
            .into_any()
        }
        Screen::Route => {
            let key = active_route.get_untracked();
            let back = key == RouteKey::Back;
            let s = settings.get_untracked();
            let steps = routes.with_untracked(|r| r.get(key).clone());
            let destination_label = if back {
                String::new()
            } else {
                s.pharmacies.iter().find(|p| p.id == s.usual && p.id != "example").map(|p| p.name.clone()).unwrap_or_default()
            };
            view! {
                <GuidedRoute
                    home=back
                    reading=s.profile.reading
                    large_text={s.profile.text_size == TextSize::Large}
                    destination_label
                    steps
                    on_exit=Callback::new(move |_| exit(ReturnFocus::Route))
                />
            }
            .into_any()
        }
        Screen::Home => {
            let focus = return_focus.get_value();
            return_focus.set_value(None);
            view! {
                <Home
                    settings
                    routes
                    focus
                    active_route=active_route.get_untracked()
                    on_route=Callback::new(move |key| {
                        active_route.set(key);
                        screen.set(Screen::Route);
                    })
                    on_sos=Callback::new(move |_| screen.set(Screen::Sos))
                    on_tutor=Callback::new(move |_| screen.set(Screen::Tutor))
                />
            }
            .into_any()
        }
        }
    }
}

#[component]
fn Home(
    settings: RwSignal<Settings>,
    routes: RwSignal<Routes>,
    focus: Option<ReturnFocus>,
    active_route: RouteKey,
    on_route: Callback<RouteKey>,
    on_sos: Callback<()>,
    on_tutor: Callback<()>,
) -> impl IntoView {
    let selection = RwSignal::new(None::<Action>);
    let dialog = NodeRef::<html::Dialog>::new();
    let opener = StoredValue::new(None::<NodeRef<html::Button>>);
    let pharmacy_button = NodeRef::<html::Button>::new();
    let home_button = NodeRef::<html::Button>::new();
    let help_button = NodeRef::<html::Button>::new();
    let tutor_button = NodeRef::<html::Button>::new();

    // Al volver de otra pantalla, el foco regresa al botón que la abrió.
    if let Some(target) = focus {
        Effect::new(move |_| {
            scroll_top();
            let button = match target {
                ReturnFocus::Tutor => tutor_button,
                ReturnFocus::Sos => help_button,
                ReturnFocus::Route if active_route == RouteKey::Back => home_button,
                ReturnFocus::Route => pharmacy_button,
            };
            if let Some(element) = button.get_untracked() {
                focus_el(&element);
            }
        });
    }

    Effect::new(move |_| {
        if selection.get().is_some() {
            if let Some(panel) = dialog.get() {
                if !panel.open() {
                    let _ = panel.show_modal();
                }
            }
        }
    });

    let profile = move || settings.with(|s| s.profile.clone());
    let has_route = move |id: ActionId| match id {
        ActionId::Pharmacy => routes.with(|r| !r.out.is_empty()),
        ActionId::Home => routes.with(|r| !r.back.is_empty()),
        ActionId::Help => false,
    };

    view! {
        <main
            aria-labelledby="greeting"
            class="mx-auto flex min-h-dvh w-full max-w-[390px] flex-col bg-white px-5 pt-[max(48px,env(safe-area-inset-top))] pb-[max(clamp(24px,6.65dvh,56px),env(safe-area-inset-bottom))] min-[460px]:my-6 min-[460px]:min-h-[min(844px,calc(100dvh-48px))] min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4]"
        >
            <header class="relative mb-6 px-1 pr-12">
                <h1
                    id="greeting"
                    class=move || format!(
                        "{} leading-[1.4] font-bold break-words",
                        if profile().text_size == TextSize::Large { "text-[28px]" } else { "text-[24px]" }
                    )
                >
                    "Hola, " {move || profile().preferred}
                </h1>
                <button
                    node_ref=tutor_button
                    type="button"
                    aria-label="Ajustes del modo tutor"
                    on:click=move |_| on_tutor.run(())
                    class="absolute right-0 -top-1 grid size-11 cursor-pointer place-items-center rounded-xl text-[#52525B] hover:bg-[#F5F5F7] focus-visible:bg-[#E8F5E9] focus-visible:text-[#71be52] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#121212]"
                >
                    <svg aria-hidden="true" class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <circle cx="12" cy="12" r="3" />
                        <path d="M10 3h4l.65 2.5a7 7 0 0 1 1.6.93l2.5-.7 2 3.47-1.85 1.8a7 7 0 0 1 0 2l1.85 1.8-2 3.47-2.5-.7a7 7 0 0 1-1.6.93L14 21h-4l-.65-2.5a7 7 0 0 1-1.6-.93l-2.5.7-2-3.47L5.1 13a7 7 0 0 1 0-2L3.25 9.2l2-3.47 2.5.7a7 7 0 0 1 1.6-.93L10 3Z" />
                    </svg>
                </button>
            </header>

            <div class="grid flex-1 auto-rows-fr gap-4">
                {ACTIONS
                    .into_iter()
                    .map(|action| {
                        let button = match action.id {
                            ActionId::Pharmacy => pharmacy_button,
                            ActionId::Home => home_button,
                            ActionId::Help => help_button,
                        };
                        view! {
                            <button
                                node_ref=button
                                type="button"
                                aria-haspopup=move || {
                                    (action.id != ActionId::Help && !has_route(action.id)).then_some("dialog")
                                }
                                on:click=move |_| {
                                    if action.id == ActionId::Help {
                                        on_sos.run(());
                                    } else if has_route(action.id) {
                                        on_route.run(if action.id == ActionId::Home { RouteKey::Back } else { RouteKey::Out });
                                    } else {
                                        opener.set_value(Some(button));
                                        selection.set(Some(action));
                                    }
                                }
                                class=format!(
                                    "{} flex min-h-[160px] w-full cursor-pointer flex-col items-center justify-center gap-3 rounded-[32px] border-[1.5px] px-3 py-3 text-center {FOCUS_RING}",
                                    action.colors
                                )
                            >
                                <Pictogram kind=action.id />
                                <span class=move || {
                                    let p = profile();
                                    format!(
                                        "{} {} {} leading-[1.4] font-semibold tracking-[0.045em]",
                                        if p.reading == Reading::Pictograms { "sr-only" } else { "" },
                                        if p.text_size == TextSize::Large { "text-[2rem]" } else { "text-[1.75rem]" },
                                        if p.reading == Reading::Uppercase { "uppercase" } else { "" },
                                    )
                                }>{action.label}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <dialog
                node_ref=dialog
                aria-labelledby="action-title"
                aria-describedby="action-message"
                on:close=move |_| {
                    selection.set(None);
                    if let Some(Some(button)) = opener.try_get_value() {
                        if let Some(element) = button.get_untracked() {
                            let _ = element.focus();
                        }
                    }
                }
                class="m-auto max-h-[calc(100dvh-32px)] w-[calc(100%-40px)] max-w-[350px] overflow-auto rounded-[28px] border border-[#DFDFE4] bg-white p-6 text-[#121212] backdrop:bg-[#121212]/40"
            >
                <h2 id="action-title" class="text-[24px] leading-[1.4] font-bold">
                    {move || selection.get().map(|a| a.label)}
                </h2>
                <p id="action-message" class="mt-3 text-[18px] leading-[1.4]">
                    {move || selection.get().map(|a| a.message)}
                </p>
                <button
                    type="button"
                    on:click=move |_| {
                        if let Some(panel) = dialog.get_untracked() {
                            panel.close();
                        }
                    }
                    class=format!("mt-6 min-h-14 w-full cursor-pointer rounded-2xl bg-[#121212] px-4 py-3 text-[18px] font-bold text-white {FOCUS_RING}")
                >
                    "Volver al inicio"
                </button>
            </dialog>
        </main>
    }
}

/// Primera pantalla: el tutor entra o crea su cuenta una sola vez; después la sesión se conserva.
#[component]
fn LoginScreen() -> impl IntoView {
    view! {
        <main class="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col gap-5 bg-[#F5F5F7] px-5 py-8 text-[#121212]">
            <img src="/icon-192.png" alt="" class="size-20 rounded-3xl" />
            <div>
                <h1 class="text-[2rem] leading-tight font-bold">"MiFarmacia"</h1>
                <p class="mt-1.5 text-base text-[#3D4D43]">
                    "Entra con tu cuenta. Solo hace falta la primera vez: después la app se abre sin pedirlo y funciona sin cobertura."
                </p>
            </div>
            <AuthForm />
        </main>
    }
}
