use leptos::html;
use leptos::prelude::*;

use crate::app::{ActionId, Pictogram};
use crate::photos;
use crate::model::{example_steps, Direction, Reading, RouteStep};
use crate::ui::{focus_ref, scroll_top, BackIcon, FOCUS_RING};

const PRIMARY_BUTTON: &str = "min-h-[84px] w-full cursor-pointer rounded-[28px] bg-[#71be52] px-4 py-4 text-[1.375rem] leading-[1.4] font-semibold tracking-[0.045em] text-[#E8F5E9] uppercase active:bg-[#124416]";

#[component]
pub fn DirectionArrow(
    direction: Direction,
    #[prop(default = "mx-auto size-[clamp(72px,11dvh,92px)] text-[#71be52]")] class: &'static str,
) -> impl IntoView {
    view! {
        <svg aria-hidden="true" class=class viewBox="0 0 96 96" fill="none" stroke="currentColor" stroke-width="9" stroke-linecap="round" stroke-linejoin="round">
            {match direction {
                Direction::Straight => view! { <path d="M48 80V16M26 38l22-22 22 22" /> }.into_any(),
                _ => view! {
                    <path
                        d="M24 79V56c0-14 11-25 25-25h27M59 14l17 17-17 17"
                        transform=(direction == Direction::Left).then_some("translate(96 0) scale(-1 1)")
                    />
                }
                .into_any(),
            }}
        </svg>
    }
}

#[component]
fn Confetti() -> impl IntoView {
    view! {
        <svg aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" viewBox="0 0 350 334" fill="none">
            <g stroke-width="6" stroke-linecap="round">
                <path stroke="#569461" d="m44 78 9 15m245 138 11 11M93 281l-9 12m171-247-8 15" />
                <path stroke="#6493C6" d="m298 103-12 11M57 222l-13 6m166 68 5 13m-97-266 5 14" />
                <path stroke="#D49D39" d="m33 143 10 4m261 23 14-5M164 36l8 11m77 235 10 9" />
            </g>
            <g fill="#569461">
                <circle cx="66" cy="170" r="4" />
                <circle cx="268" cy="254" r="5" />
            </g>
            <g fill="#6493C6">
                <circle cx="278" cy="70" r="4" />
                <circle cx="130" cy="266" r="5" />
            </g>
            <g fill="#D49D39">
                <circle cx="79" cy="110" r="4" />
                <circle cx="279" cy="197" r="4" />
            </g>
        </svg>
    }
}

#[component]
pub fn GuidedRoute(
    on_exit: Callback<()>,
    steps: Vec<RouteStep>,
    #[prop(optional)] home: bool,
    #[prop(optional, into)] destination_label: String,
    #[prop(default = Reading::Uppercase)] reading: Reading,
    #[prop(optional)] large_text: bool,
) -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let failed_images = RwSignal::new(Vec::<String>::new());
    let heading = NodeRef::<html::H1>::new();
    let is_example = steps == example_steps();
    let steps = StoredValue::new(steps);

    Effect::new(move |_| {
        index.track();
        scroll_top();
        focus_ref(heading);
    });

    let heading_class = move |extra: &'static str| {
        format!("{extra} leading-[1.4] font-semibold tracking-[0.025em] {FOCUS_RING}")
    };

    view! {
        <main
            aria-labelledby="route-instruction"
            class="mx-auto flex min-h-(--route-height) w-full max-w-[390px] flex-col bg-white px-5 pt-[max(12px,env(safe-area-inset-top))] pb-[max(20px,env(safe-area-inset-bottom))] [--route-height:100dvh] min-[460px]:my-6 min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4] min-[460px]:[--route-height:min(844px,calc(100dvh-48px))]"
        >
            <header class="mb-2 grid grid-cols-[44px_minmax(0,1fr)_44px] items-center gap-2">
                <button
                    type="button"
                    on:click=move |_| on_exit.run(())
                    aria-label="Salir al inicio"
                    class=format!("grid size-11 cursor-pointer place-items-center rounded-2xl bg-[#E8F5E9] text-[#71be52] active:bg-[#CBE7CD] {FOCUS_RING}")
                >
                    <BackIcon />
                </button>
                <p class="justify-self-center text-center text-[1rem] leading-[1.4] font-semibold break-words text-[#71be52]">
                    {if is_example { "Ruta de ejemplo" } else { "Ruta de práctica" }}
                    {(!destination_label.is_empty()).then(|| view! { <span class="block text-sm">{destination_label.clone()}</span> })}
                </p>
            </header>

            {move || {
                let i = index.get();
                match steps.with_value(|s| s.get(i).cloned()) {
                    Some(step) => {
                        let image = step.image.clone();
                        let image_for_check = step.image.clone();
                        let url = photos::display_signal(step.image.clone());
                        let landmark = step.landmark.clone();
                        let direction = step.direction;
                        view! {
                            <div class="h-[clamp(200px,calc(var(--route-height)*0.57),490px)] shrink-0 overflow-hidden rounded-[30px] bg-[#E8F5E9]">
                                {move || {
                                    if failed_images.with(|f| f.contains(&image_for_check)) || url.get() == Some(None) {
                                        view! {
                                            <div class="grid h-full place-content-center gap-2 px-6 text-center text-[1.125rem] text-[#71be52]">
                                                <p class="font-semibold">"No se pudo cargar la foto."</p>
                                                <p>{landmark.clone()}</p>
                                            </div>
                                        }
                                        .into_any()
                                    } else if let Some(Some(shown)) = url.get() {
                                        let on_failure = image.clone();
                                        view! {
                                            <img
                                                src=shown
                                                alt=landmark.clone()
                                                class="size-full object-cover"
                                                style=format!("object-position: {} center", step.position)
                                                on:error=move |_| failed_images.update(|f| f.push(on_failure.clone()))
                                            />
                                        }
                                        .into_any()
                                    } else {
                                        view! { <div aria-hidden="true" class="size-full" /> }.into_any()
                                    }
                                }}
                            </div>
                            <div class="mt-2 mb-4 flex flex-1 flex-col items-center justify-center gap-1 text-center">
                                <DirectionArrow direction />
                                <h1
                                    id="route-instruction"
                                    node_ref=heading
                                    tabindex="-1"
                                    class=heading_class(if large_text {
                                        "w-fit rounded-sm px-1 text-[1.625rem]"
                                    } else {
                                        "w-fit rounded-sm px-1 text-[1.375rem]"
                                    }) + match reading {
                                        Reading::Pictograms => " sr-only",
                                        Reading::Uppercase => " uppercase",
                                        Reading::Autonomous => "",
                                    }
                                >
                                    {step.instruction.clone()}
                                    {match direction {
                                        Direction::Straight => None,
                                        Direction::Right => Some(", a la derecha"),
                                        Direction::Left => Some(", a la izquierda"),
                                    }
                                    .map(|text| view! { <span class="sr-only">{text}</span> })}
                                </h1>
                            </div>
                            <button type="button" on:click=move |_| index.update(|n| *n += 1) class=format!("{PRIMARY_BUTTON} {FOCUS_RING}")>
                                "Ya estoy aquí"
                            </button>
                        }
                        .into_any()
                    }
                    None => view! {
                        <div class=format!(
                            "flex flex-1 flex-col items-center justify-center pb-8 text-center {}",
                            if home { "text-[#0D47A1]" } else { "text-[#71be52]" }
                        )>
                            <div class="relative grid aspect-[350/334] w-full place-items-center">
                                <Confetti />
                                <div class=format!(
                                    "grid size-[154px] place-items-center rounded-full {}",
                                    if home { "bg-[#E3F2FD]" } else { "bg-[#E8F5E9]" }
                                )>
                                    <Pictogram kind=if home { ActionId::Home } else { ActionId::Pharmacy } />
                                </div>
                            </div>
                            <h1
                                id="route-instruction"
                                node_ref=heading
                                tabindex="-1"
                                class=heading_class("w-fit rounded-sm px-2 text-[1.5rem] uppercase")
                            >
                                <span class="mb-2 block text-[2rem] font-bold">"¡Muy bien!"</span>
                                {if home { "Has llegado a casa" } else { "Has llegado a la farmacia" }}
                            </h1>
                        </div>
                        <button type="button" on:click=move |_| on_exit.run(()) class=format!("{PRIMARY_BUTTON} {FOCUS_RING}")>
                            "Volver al inicio"
                        </button>
                    }
                    .into_any(),
                }
            }}
        </main>
    }
}
