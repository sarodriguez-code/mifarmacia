use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::app::{ActionId, Pictogram};
use crate::ui::{dial_number, focus_ref, open_url, performance_now, scroll_top, BackIcon, FOCUS_RING};

const HOLD_DURATION_MS: f64 = 1500.0;
const FULL_BUTTON: &str = "flex min-h-[88px] w-full cursor-pointer items-center justify-center gap-3 rounded-[28px] px-4 py-4 text-center text-[1.375rem] leading-[1.4] font-semibold tracking-[0.04em] uppercase";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Hold,
    Calm,
    Card,
}

/// Qué está manteniendo pulsado la persona: un dedo (puntero) o una tecla.
#[derive(Clone, PartialEq)]
enum HoldInput {
    Pointer(i32),
    Key(String),
}

#[component]
fn CalmIcon() -> impl IntoView {
    view! {
        <svg aria-hidden="true" class="size-28" viewBox="0 0 96 96" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M48 58 30 40c-11-12 6-26 18-13 12-13 29 1 18 13L48 58Z" />
            <path d="M42 82v-7c0-4-2-8-5-11l-8-8a4.5 4.5 0 0 0-7 5l4 6m-4-7-7-13a4.5 4.5 0 0 0-8 4l7 17 13 14m27 0v-7c0-4 2-8 5-11l8-8a4.5 4.5 0 0 1 7 5l-4 6m4-7 7-13a4.5 4.5 0 0 1 8 4l-7 17-13 14" />
        </svg>
    }
}

/// Avanza el progreso cuadro a cuadro mientras haya algo pulsado y lo activa al llegar a 1,5 s.
fn run_hold(start: f64, input: StoredValue<Option<HoldInput>>, progress: RwSignal<f64>, on_activate: Callback<()>) {
    request_animation_frame(move || {
        if !matches!(input.try_get_value(), Some(Some(_))) {
            return;
        }
        let next = ((performance_now() - start) / HOLD_DURATION_MS * 100.0).min(100.0);
        if next >= 100.0 {
            input.set_value(None);
            on_activate.run(());
            return;
        }
        progress.set(next);
        run_hold(start, input, progress, on_activate);
    });
}

#[component]
fn HoldControl(on_activate: Callback<()>) -> impl IntoView {
    let progress = RwSignal::new(0.0_f64);
    let input = StoredValue::new(None::<HoldInput>);

    let cancel = move || {
        if input.get_value().is_some() {
            input.set_value(None);
            progress.set(0.0);
        }
    };
    let start = move |source: HoldInput| {
        if input.get_value().is_some() {
            return;
        }
        input.set_value(Some(source));
        run_hold(performance_now(), input, progress, on_activate);
    };
    let started = move || progress.get() > 0.0;
    let end_pointer = move |pointer: i32| {
        if input.get_value() == Some(HoldInput::Pointer(pointer)) {
            cancel();
        }
    };

    // Si la app pierde el foco o se oculta, se cancela para no activar el aviso sin querer.
    window_event_listener(ev::blur, move |_| cancel());
    window_event_listener_untyped("visibilitychange", move |_| {
        if document().hidden() {
            cancel();
        }
    });
    on_cleanup(move || {
        let _ = input.try_set_value(None);
    });

    view! {
        <div class="flex flex-col items-center text-center">
            <button
                type="button"
                aria-describedby="hold-instruction"
                on:pointerdown=move |event| {
                    if event.button() != 0 || !event.is_primary() || input.get_value().is_some() {
                        return;
                    }
                    if let Some(target) = event.current_target() {
                        let _ = target.unchecked_into::<web_sys::Element>().set_pointer_capture(event.pointer_id());
                    }
                    start(HoldInput::Pointer(event.pointer_id()));
                }
                on:pointermove=move |event| {
                    if input.get_value() != Some(HoldInput::Pointer(event.pointer_id())) {
                        return;
                    }
                    if let Some(target) = event.current_target() {
                        let bounds = target.unchecked_into::<web_sys::Element>().get_bounding_client_rect();
                        let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
                        if x < bounds.left() || x > bounds.right() || y < bounds.top() || y > bounds.bottom() {
                            cancel();
                        }
                    }
                }
                on:pointerup=move |event| end_pointer(event.pointer_id())
                on:pointercancel=move |event| end_pointer(event.pointer_id())
                on:lostpointercapture=move |event| end_pointer(event.pointer_id())
                on:keydown=move |event| {
                    let key = event.key();
                    if key != " " && key != "Enter" {
                        return;
                    }
                    event.prevent_default();
                    if !event.repeat() {
                        start(HoldInput::Key(key));
                    }
                }
                on:keyup=move |event| {
                    if input.get_value() == Some(HoldInput::Key(event.key())) {
                        event.prevent_default();
                        cancel();
                    }
                }
                on:blur=move |_| cancel()
                on:contextmenu=move |event| event.prevent_default()
                class=format!("flex w-full touch-none cursor-pointer flex-col items-center gap-6 rounded-[32px] px-1 py-2 select-none {FOCUS_RING}")
            >
                <span aria-hidden="true" class="relative grid aspect-square w-[min(100%,256px)] place-items-center">
                    <svg class="absolute inset-0 size-full -rotate-90" viewBox="0 0 240 240" fill="none">
                        <circle cx="120" cy="120" r="111" pathLength="100" stroke="#E8A6A6" stroke-width="9" />
                        <Show when=started>
                            <circle
                                cx="120"
                                cy="120"
                                r="111"
                                pathLength="100"
                                stroke="currentColor"
                                stroke-width="9"
                                stroke-linecap="round"
                                stroke-dasharray=move || format!("{} 100", progress.get())
                            />
                        </Show>
                    </svg>
                    <span class="grid size-[74%] place-items-center rounded-full bg-white">
                        <Pictogram kind=ActionId::Help />
                    </span>
                </span>
                <span class="text-[1.75rem] leading-[1.4] font-semibold tracking-[0.045em] uppercase">"Mantén pulsado"</span>
            </button>
            <p id="hold-instruction" class="mt-2 text-[1.125rem] leading-[1.4]">"Mantén el botón pulsado 1,5 segundos."</p>
            <span
                role="progressbar"
                aria-label="Progreso de activación"
                aria-valuenow=move || ((progress.get() / 10.0).floor() * 10.0) as i32
                class="sr-only"
            />
        </div>
    }
}

#[component]
pub fn SosFlow(on_exit: Callback<()>, contact: String, name: String) -> impl IntoView {
    let step = RwSignal::new(Step::Hold);
    let show_call_notice = RwSignal::new(false);
    let heading = NodeRef::<html::H1>::new();

    Effect::new(move |_| {
        step.track();
        scroll_top();
        focus_ref(heading);
    });

    let go_back = move |_| {
        if step.get_untracked() == Step::Card {
            show_call_notice.set(false);
            step.set(Step::Calm);
        } else {
            on_exit.run(());
        }
    };
    let has_contact = !contact.is_empty();
    let shown_number = if has_contact { contact.clone() } else { "6XX XXX XXX".to_string() };
    let call = {
        let contact = contact.clone();
        move |_| {
            if has_contact {
                open_url(&format!("tel:{}", dial_number(&contact)));
            } else {
                show_call_notice.set(true);
            }
        }
    };

    view! {
        <main
            aria-labelledby="sos-heading"
            class=move || format!(
                "{} mx-auto flex min-h-dvh w-full max-w-[390px] flex-col px-5 pt-[max(16px,env(safe-area-inset-top))] pb-[max(24px,env(safe-area-inset-bottom))] min-[460px]:my-6 min-[460px]:min-h-[min(844px,calc(100dvh-48px))] min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4]",
                match step.get() {
                    Step::Hold => "bg-[#FFEBEE] text-[#B71C1C]",
                    Step::Calm => "bg-[#E3F2FD] text-[#0D47A1]",
                    Step::Card => "bg-white text-[#121212]",
                }
            )
        >
            <header class="grid grid-cols-[44px_1fr_44px] items-center gap-2">
                <button
                    type="button"
                    on:click=go_back
                    aria-label=move || if step.get() == Step::Card { "Volver a la pantalla de calma" } else { "Volver al inicio" }
                    class=move || format!(
                        "grid size-11 cursor-pointer place-items-center rounded-2xl {} {FOCUS_RING}",
                        if step.get() == Step::Card { "bg-[#E8F5E9] text-[#71be52]" } else { "bg-white" }
                    )
                >
                    <BackIcon />
                </button>
                {move || match step.get() {
                    Step::Hold => view! {
                        <h1 id="sos-heading" node_ref=heading tabindex="-1" class=format!("justify-self-center rounded-sm px-1 text-center text-lg font-semibold {FOCUS_RING}")>
                            "Pedir ayuda"
                        </h1>
                    }
                    .into_any(),
                    Step::Calm => view! { <p class="text-center text-lg font-semibold">"Pedir ayuda"</p> }.into_any(),
                    Step::Card => view! { <p class="text-center text-lg font-semibold">"Tarjeta de rescate"</p> }.into_any(),
                }}
            </header>

            {
                let name = name.clone();
                move || match step.get() {
                    Step::Hold => view! {
                        <div class="grid flex-1 content-center py-8">
                            <HoldControl on_activate=Callback::new(move |_| step.set(Step::Calm)) />
                        </div>
                        <p class="self-center rounded-full bg-white px-4 py-2 text-center text-base font-semibold">"Modo de prueba"</p>
                    }
                    .into_any(),
                    Step::Calm => view! {
                        <div class="flex flex-1 flex-col items-center justify-center gap-6 py-8 text-center">
                            <div class="grid size-[170px] max-w-full place-items-center rounded-full bg-white">
                                <CalmIcon />
                            </div>
                            <h1 id="sos-heading" node_ref=heading tabindex="-1" class=format!("rounded-sm px-1 text-[1.625rem] leading-[1.4] font-semibold tracking-[0.025em] uppercase {FOCUS_RING}")>
                                <span class="mb-2 block text-[2rem]">"Tranquilo/a."</span>
                                "Quédate donde estás."
                            </h1>
                            <p class="max-w-[300px] rounded-2xl bg-white px-4 py-3 text-[1.125rem] leading-[1.4]">
                                "Esto es una prueba. No se ha avisado a nadie."
                            </p>
                        </div>
                        <button type="button" on:click=move |_| step.set(Step::Card) class=format!("{FULL_BUTTON} {FOCUS_RING} bg-[#0D47A1] text-[#E3F2FD] active:bg-[#093477]")>
                            "Mostrar tarjeta"
                        </button>
                    }
                    .into_any(),
                    Step::Card => view! {
                        <div class="my-5 flex flex-1 flex-col justify-center gap-6 rounded-[30px] bg-[#E8F5E9] p-6">
                            <h1 id="sos-heading" node_ref=heading tabindex="-1" class=format!("rounded-sm text-[1.75rem] leading-[1.4] font-semibold uppercase {FOCUS_RING}")>
                                <span class="block break-words">"Hola, me llamo " {name.clone()} "."</span>
                                <span class="mt-4 block">"Estoy desorientada."</span>
                            </h1>
                            <div>
                                <p class="text-[1.5rem] leading-[1.4] font-semibold uppercase">"Por favor, llama a mi familia al:"</p>
                                <p class="mt-2 text-[clamp(1.75rem,10vw,2.5rem)] leading-[1.4] font-bold tracking-[0.015em] break-words text-[#71be52]">{shown_number.clone()}</p>
                                <p role="status" class="mt-1 text-base leading-[1.4]">
                                    {move || if has_contact {
                                        "Número de contacto familiar."
                                    } else if show_call_notice.get() {
                                        "No se puede llamar. No hay un número guardado."
                                    } else {
                                        "Número de ejemplo. No está activo."
                                    }}
                                </p>
                            </div>
                        </div>
                        <button type="button" on:click=call.clone() class=format!("{FULL_BUTTON} {FOCUS_RING} bg-[#71be52] text-[#E8F5E9] active:bg-[#124416]")>
                            <svg aria-hidden="true" class="size-7 shrink-0" viewBox="0 0 32 32" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round">
                                <path d="M7 4 4.5 5.5a4 4 0 0 0-1.7 4.1c1.3 8.9 11 18.5 19.8 19.7a4 4 0 0 0 4.1-1.8l1.5-2.5a2 2 0 0 0-.7-2.7l-5-3.1a2 2 0 0 0-2.5.4l-2 2.2a19 19 0 0 1-8-8l2.2-2a2 2 0 0 0 .4-2.5l-3-5A2 2 0 0 0 7 4Z" />
                            </svg>
                            "Llamar directamente"
                        </button>
                    }
                    .into_any(),
                }
            }
        </main>
    }
}
