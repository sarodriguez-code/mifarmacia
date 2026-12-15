//! Editor de la ruta (hitos): fotos desde cámara o galería, orden y textos.

use leptos::ev::{Event, SubmitEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    CanvasRenderingContext2d, FileReader, HtmlCanvasElement, HtmlInputElement, MediaStream,
    MediaStreamConstraints, MediaStreamTrack,
};

use super::forms::{SaveBack, CARD, FIELD, FOCUS, PRIMARY, SECONDARY};
use super::{Glyph, Icon};
use crate::photos;
use crate::model::{example_steps, Direction, RouteKey, RouteStep};
use crate::route::DirectionArrow;

const MAX_PHOTO_BYTES: f64 = 12.0 * 1024.0 * 1024.0;
const MAX_PHOTO_SIDE: f64 = 1024.0;

#[derive(Clone, PartialEq)]
struct Draft {
    index: Option<usize>,
    step: RouteStep,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CameraState {
    Off,
    Pending,
    Live,
}

fn stop_stream(stream: &MediaStream) {
    for track in stream.get_tracks().iter() {
        if let Ok(track) = track.dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}

async fn request_stream() -> Result<MediaStream, JsValue> {
    let devices = window().navigator().media_devices()?;
    let facing = js_sys::Object::new();
    js_sys::Reflect::set(&facing, &"ideal".into(), &"environment".into())?;
    let video = js_sys::Object::new();
    js_sys::Reflect::set(&video, &"facingMode".into(), &facing)?;
    let constraints = MediaStreamConstraints::new();
    constraints.set_video(&video);
    constraints.set_audio(&JsValue::FALSE);
    let stream = JsFuture::from(devices.get_user_media_with_constraints(&constraints)?).await?;
    stream.dyn_into::<MediaStream>()
}

#[component]
fn Photo(#[prop(into)] src: String, class: &'static str, position: String) -> impl IntoView {
    let failed = RwSignal::new(false);
    let url = photos::display_signal(src);
    move || match (failed.get(), url.get()) {
        (true, _) | (_, Some(None)) => view! {
            <span role="img" aria-label="Foto no disponible" class=format!("{class} grid place-items-center bg-[#E8F5E9] text-[#71be52]")>
                <Icon name=Glyph::Camera />
            </span>
        }
        .into_any(),
        (_, None) => view! { <span aria-hidden="true" class=format!("{class} bg-[#E8F5E9]") /> }.into_any(),
        (_, Some(Some(shown))) => view! {
            <img
                src=shown
                alt=""
                class=format!("{class} object-cover")
                style=format!("object-position: {position} center")
                on:error=move |_| failed.set(true)
            />
        }
        .into_any(),
    }
}

#[component]
pub fn WalkRoute(
    saved_steps: Vec<RouteStep>,
    on_save: Callback<Vec<RouteStep>>,
    on_back: Callback<()>,
    route: RouteKey,
    allow_photos: bool,
    /// Edición a distancia por un tutor: las fotos viven en el móvil del paciente, así que aquí
    /// solo se cambian textos, direcciones y orden de los hitos que ya existen.
    #[prop(optional)]
    remote: bool,
) -> impl IntoView {
    let steps = RwSignal::new(saved_steps);
    let draft = RwSignal::new(None::<Draft>);
    let show_camera = RwSignal::new(false);
    let reorder = RwSignal::new(false);
    let camera = RwSignal::new(CameraState::Off);
    let notice = RwSignal::new(String::new());
    let video = NodeRef::<html::Video>::new();
    let file = NodeRef::<html::Input>::new();
    let camera_file = NodeRef::<html::Input>::new();
    let draft_heading = NodeRef::<html::H2>::new();
    let add_button = NodeRef::<html::Button>::new();
    let stream = StoredValue::new_local(None::<MediaStream>);
    let mounted = StoredValue::new(true);
    let is_mounted = move || mounted.try_get_value() == Some(true);

    // Al salir de la pantalla hay que apagar la cámara.
    on_cleanup(move || {
        let _ = mounted.try_set_value(false);
        let _ = stream.try_update_value(|s| {
            if let Some(s) = s.take() {
                stop_stream(&s);
            }
        });
    });

    let draft_open = Memo::new(move |_| draft.with(|d| d.is_some()));
    let draft_key = Memo::new(move |_| draft.with(|d| d.as_ref().map(|d| d.index)));
    let draft_photo = Memo::new(move |_| {
        draft.with(|d| d.as_ref().map(|d| (d.step.image.clone(), d.step.position.clone())).unwrap_or_default())
    });
    let draft_field = move |select: fn(&RouteStep) -> String| {
        move || draft.with(|d| d.as_ref().map(|d| select(&d.step)).unwrap_or_default())
    };

    // Al abrir un hito, el foco va a su título.
    Effect::new(move |_| {
        if draft_key.get().is_some() {
            if let Some(heading) = draft_heading.get() {
                let _ = heading.focus();
            }
        }
    });

    let close_draft = move || {
        draft.set(None);
        request_animation_frame(move || {
            if let Some(button) = add_button.get_untracked() {
                let _ = button.focus();
            }
        });
    };

    let apply_photo = move |image: String, position: String| {
        notice.set(String::new());
        draft.update(|current| match current {
            Some(d) => {
                d.step.image = image;
                d.step.position = position;
            }
            None => {
                *current = Some(Draft { index: None, step: RouteStep { image, position, ..RouteStep::default() } });
            }
        });
    };

    let read_photo = move |event: Event| {
        let Some(input) = event.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
        let selected = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(selected) = selected else { return };
        if !selected.type_().starts_with("image/") || selected.size() > MAX_PHOTO_BYTES {
            notice.set("Elige una imagen de hasta 12 MB.".into());
            return;
        }
        let Ok(reader) = FileReader::new() else { return };
        let finished = reader.clone();
        let on_load = Closure::once_into_js(move || {
            if !is_mounted() {
                return;
            }
            if let Some(url) = finished.result().ok().and_then(|r| r.as_string()) {
                apply_photo(url, "50%".into());
            }
        });
        let on_error = Closure::once_into_js(move || {
            if is_mounted() {
                notice.set("No se pudo leer la imagen. Prueba con otra foto.".into());
            }
        });
        reader.set_onload(Some(on_load.unchecked_ref()));
        reader.set_onerror(Some(on_error.unchecked_ref()));
        let _ = reader.read_as_data_url(&selected);
    };

    let open_gallery = move || {
        if allow_photos {
            if let Some(input) = file.get_untracked() {
                input.click();
            }
        } else {
            notice.set("Autoriza las fotos en Consentimientos para elegir una imagen.".into());
        }
    };

    let open_camera = move || {
        if !allow_photos {
            notice.set("Autoriza las fotos en Consentimientos para usar la cámara.".into());
            return;
        }
        camera.set(CameraState::Pending);
        notice.set(String::new());
        spawn_local(async move {
            let result = request_stream().await;
            if !is_mounted() {
                if let Ok(s) = &result {
                    stop_stream(s);
                }
                return;
            }
            match (result, video.get_untracked()) {
                (Ok(s), Some(view)) => {
                    view.set_src_object(Some(&s));
                    stream.set_value(Some(s));
                    camera.set(CameraState::Live);
                }
                (Ok(s), None) => {
                    stop_stream(&s);
                    camera.set(CameraState::Off);
                }
                (Err(_), _) => {
                    camera.set(CameraState::Off);
                    notice.set("No se pudo abrir la cámara. Puedes elegir una imagen o usar la foto de ejemplo.".into());
                }
            }
        });
    };

    let stop_camera = move || {
        stream.update_value(|s| {
            if let Some(s) = s.take() {
                stop_stream(&s);
            }
        });
        if let Some(view) = video.get_untracked() {
            view.set_src_object(None);
        }
        camera.set(CameraState::Off);
    };

    let capture = move || {
        if !allow_photos {
            notice.set("Autoriza las fotos en Consentimientos para hacer una foto.".into());
            return;
        }
        let view = video.get_untracked().filter(|v| v.video_width() > 0);
        let Some(view) = view.filter(|_| camera.get_untracked() == CameraState::Live) else {
            // Sin cámara en directo, se abre la cámara del sistema mediante el selector de archivos.
            if let Some(input) = camera_file.get_untracked() {
                input.click();
            }
            return;
        };
        let (width, height) = (f64::from(view.video_width()), f64::from(view.video_height()));
        let ratio = (MAX_PHOTO_SIDE / width.max(height)).min(1.0);
        let (width, height) = ((width * ratio).round(), (height * ratio).round());
        let canvas: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
        canvas.set_width(width as u32);
        canvas.set_height(height as u32);
        let context = canvas.get_context("2d").ok().flatten().and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok());
        let Some(context) = context else {
            open_gallery();
            return;
        };
        let _ = context.draw_image_with_html_video_element_and_dw_and_dh(&view, 0.0, 0.0, width, height);
        if let Ok(url) = canvas.to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(0.85)) {
            apply_photo(url, "50%".into());
        }
    };

    let save_draft = move |event: SubmitEvent| {
        event.prevent_default();
        let Some(current) = draft.get_untracked() else { return };
        let landmark = current.step.landmark.trim().to_string();
        let instruction = current.step.instruction.trim().to_string();
        if landmark.is_empty() || instruction.is_empty() {
            notice.set("Escribe una descripción y una frase para el hito.".into());
            if let Some(input) = event.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|f| f.query_selector("input").ok().flatten()) {
                let _ = input.unchecked_into::<web_sys::HtmlElement>().focus();
            }
            return;
        }
        if current.step.image.is_empty() {
            notice.set("Añade una foto antes de guardar el hito.".into());
            return;
        }
        let index = current.index;
        let step = RouteStep { landmark, instruction, ..current.step };
        spawn_local(async move {
            let mut updated = step;
            // La foto recién hecha pasa a IndexedDB; si no se puede, se queda en el propio hito.
            if updated.image.starts_with("data:") {
                if let Ok(saved) = photos::save_data_url(&updated.image).await {
                    updated.image = saved;
                }
            }
            if !is_mounted() {
                return;
            }
            steps.update(|list| match index {
                None => list.push(updated),
                Some(i) => {
                    if let Some(slot) = list.get_mut(i) {
                        *slot = updated;
                    }
                }
            });
            close_draft();
            notice.set("Hito listo. Guarda la ruta para aplicar el cambio.".into());
        });
    };

    view! {
        <div class="mb-4">
            <h1 id="tutor-title" tabindex="-1" class="rounded-sm text-[2rem] leading-tight font-bold">
                {move || if show_camera.get() { "Caminar la ruta" } else { route.name() }}
            </h1>
            <p class="mt-1.5 text-base text-[#3D4D43]">
                {move || if show_camera.get() { route.name() } else { "Ordena los hitos como se recorren a pie." }}
            </p>
        </div>
        <div class="grid gap-2">
            <Show when=move || !show_camera.get() && !remote>
                <button type="button" on:click=move |_| show_camera.set(true) class=SECONDARY>
                    <Icon name=Glyph::Camera />
                    "Caminar la ruta"
                </button>
            </Show>
            {remote.then(|| view! {
                <p class="rounded-xl bg-[#E3F2FD] px-3 py-2.5 text-sm text-[#0D47A1]">
                    "Las fotos se hacen caminando la ruta en el móvil de la persona. Desde aquí puedes cambiar textos, direcciones y el orden."
                </p>
            })}
            <Show when=move || !remote>
                <button
                    node_ref=add_button
                    type="button"
                    class=PRIMARY
                    on:click=move |_| {
                        notice.set(String::new());
                        draft.set(Some(Draft { index: None, step: RouteStep::default() }));
                    }
                >
                    <Icon name=Glyph::Plus />
                    "Añadir hito"
                </button>
            </Show>
            <Show when=move || !draft_open.get() && !show_camera.get() && !remote>
                <div class="grid grid-cols-2 gap-2">
                    <button type="button" class=SECONDARY on:click=move |_| capture()>"Hacer foto"</button>
                    <button type="button" class=SECONDARY on:click=move |_| open_gallery()>"Subir foto de la galería"</button>
                </div>
            </Show>
        </div>

        <Show when=move || show_camera.get()>
            <section aria-label="Cámara" class=format!("{CARD} mt-3 overflow-hidden")>
                <div class="relative aspect-[16/9] bg-[#E8F5E9]">
                    <Show when=move || camera.get() != CameraState::Live>
                        <Photo src=example_steps()[0].image.clone() class="absolute inset-0 size-full" position="50%".to_string() />
                    </Show>
                    <video
                        node_ref=video
                        aria-label="Vista previa de la cámara"
                        autoplay=true
                        muted=true
                        playsinline=true
                        class=move || format!(
                            "absolute inset-0 size-full object-cover {}",
                            if camera.get() == CameraState::Live { "" } else { "invisible" }
                        )
                    />
                    <span class="absolute top-2 left-2 flex max-w-[calc(100%-16px)] items-center gap-2 rounded-full bg-white px-3 py-1.5 text-sm font-bold text-[#71be52]">
                        <span class="size-2 shrink-0 rounded-full bg-[#71be52]" />
                        {move || if camera.get() == CameraState::Live { "Cámara activa" } else { "Vista de ejemplo" }}
                    </span>
                </div>
                <div class="grid gap-2 p-3">
                    <button type="button" class=PRIMARY on:click=move |_| capture()>
                        <Icon name=Glyph::Camera />
                        "Hacer foto"
                    </button>
                    {move || if camera.get() == CameraState::Live {
                        view! { <button type="button" class=SECONDARY on:click=move |_| stop_camera()>"Apagar cámara"</button> }.into_any()
                    } else {
                        view! {
                            <div class="flex flex-wrap gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| open_camera()
                                    disabled=move || camera.get() == CameraState::Pending
                                    class=format!("{SECONDARY} flex-1")
                                >
                                    <Icon name=Glyph::Camera class="size-4 shrink-0" />
                                    {move || if camera.get() == CameraState::Pending { "Abriendo cámara…" } else { "Activar cámara" }}
                                </button>
                                <button
                                    type="button"
                                    class=format!("{SECONDARY} flex-1")
                                    on:click=move |_| apply_photo(example_steps()[0].image.clone(), "50%".into())
                                >
                                    "Usar foto de ejemplo"
                                </button>
                            </div>
                        }
                        .into_any()
                    }}
                    <button type="button" class=SECONDARY on:click=move |_| open_gallery()>"Subir foto de la galería"</button>
                    <button
                        type="button"
                        class=SECONDARY
                        disabled=move || camera.get() == CameraState::Pending
                        on:click=move |_| {
                            stop_camera();
                            show_camera.set(false);
                        }
                    >
                        "Cerrar vista de cámara"
                    </button>
                </div>
            </section>
        </Show>

        <input node_ref=file class="hidden" type="file" accept="image/*" on:change=read_photo />
        <input node_ref=camera_file class="hidden" type="file" accept="image/*" capture="environment" on:change=read_photo />
        <p role="status" class=move || if notice.with(|n| n.is_empty()) { "sr-only" } else { "mt-2 rounded-xl bg-[#E3F2FD] px-3 py-2 text-sm text-[#0D47A1]" }>
            {move || notice.get()}
        </p>

        <Show when=move || draft_open.get()>
            <form class=format!("{CARD} mt-4 grid gap-3 p-4") on:submit=save_draft>
                <h2 node_ref=draft_heading tabindex="-1" class="text-lg font-bold">
                    {move || if draft_key.get().flatten().is_none() { "Nuevo hito" } else { "Editar hito" }}
                </h2>
                {move || {
                    let (image, position) = draft_photo.get();
                    (!image.is_empty()).then(|| view! { <Photo src=image position class="h-32 w-full rounded-xl" /> })
                }}
                <div class="grid grid-cols-2 gap-2" class:hidden=remote>
                    <button type="button" class=SECONDARY on:click=move |_| capture()>"Hacer foto"</button>
                    <button type="button" class=SECONDARY on:click=move |_| open_gallery()>"Subir foto de la galería"</button>
                    <Show when=move || draft_photo.get().0.is_empty()>
                        <button
                            type="button"
                            class=format!("{SECONDARY} col-span-2")
                            on:click=move |_| apply_photo(example_steps()[0].image.clone(), "50%".into())
                        >
                            "Usar foto de ejemplo"
                        </button>
                    </Show>
                </div>
                <label class="text-sm font-bold">
                    "Descripción del hito"
                    <input
                        name="landmark"
                        required=true
                        maxlength="70"
                        prop:value=draft_field(|s| s.landmark.clone())
                        on:input=move |e| {
                            let value = event_target_value(&e);
                            draft.update(|d| if let Some(d) = d { d.step.landmark = value });
                        }
                        class=FIELD
                    />
                </label>
                <label class="text-sm font-bold">
                    "Dirección"
                    <select
                        name="direction"
                        on:change=move |e| {
                            let value = Direction::from_key(&event_target_value(&e));
                            draft.update(|d| if let Some(d) = d { d.step.direction = value });
                        }
                        class=FIELD
                    >
                        {Direction::ALL
                            .into_iter()
                            .map(|direction| view! {
                                <option
                                    value=direction.key()
                                    selected=move || draft.with(|d| d.as_ref().is_some_and(|d| d.step.direction == direction))
                                >
                                    {direction.name()}
                                </option>
                            })
                            .collect_view()}
                    </select>
                </label>
                <label class="text-sm font-bold">
                    "Frase en Lectura Fácil"
                    <input
                        name="instruction"
                        required=true
                        maxlength="85"
                        placeholder="Ej. Gira en esta esquina"
                        prop:value=draft_field(|s| s.instruction.clone())
                        on:input=move |e| {
                            let value = event_target_value(&e);
                            draft.update(|d| if let Some(d) = d { d.step.instruction = value });
                        }
                        class=FIELD
                    />
                </label>
                <button type="submit" class=PRIMARY>"Guardar hito"</button>
                <div class="flex flex-wrap gap-2">
                    <button type="button" class=format!("{SECONDARY} flex-1") on:click=move |_| close_draft()>"Cancelar"</button>
                    <Show when=move || draft_key.get().flatten().is_some()>
                        <button
                            type="button"
                            class=format!("{SECONDARY} flex-1")
                            on:click=move |_| {
                                if let Some(index) = draft.with_untracked(|d| d.as_ref().and_then(|d| d.index)) {
                                    steps.update(|list| {
                                        if index < list.len() {
                                            list.remove(index);
                                        }
                                    });
                                }
                                close_draft();
                                notice.set("Hito eliminado.".into());
                            }
                        >
                            "Borrar"
                        </button>
                    </Show>
                </div>
            </form>
        </Show>

        <section aria-labelledby="landmarks" class="mt-5">
            <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
                <h2 id="landmarks" class="text-xl font-bold">"Hitos guardados"</h2>
                <Show when=move || steps.with(|s| s.len() > 1)>
                    <button
                        type="button"
                        class=SECONDARY
                        aria-pressed=move || reorder.get().to_string()
                        on:click=move |_| reorder.update(|r| *r = !*r)
                    >
                        {move || if reorder.get() { "Terminar orden" } else { "Reordenar" }}
                    </button>
                </Show>
            </div>
            <Show when=move || steps.with(|s| *s == example_steps())>
                <p class="mb-2 text-sm text-[#3D4D43]">"Puedes editar o quitar los hitos de ejemplo."</p>
            </Show>
            {move || {
                let list = steps.get();
                if list.is_empty() {
                    return view! {
                        <p class=format!("{CARD} p-4 text-sm text-[#3D4D43]")>"Todavía no hay hitos. Añade una foto para empezar."</p>
                    }
                    .into_any();
                }
                let count = list.len();
                view! {
                    <ol class="grid gap-2">
                        {list
                            .into_iter()
                            .enumerate()
                            .map(|(index, step)| {
                                let edit = step.clone();
                                let name = step.landmark.clone();
                                view! {
                                    <li>
                                        <button
                                            type="button"
                                            aria-label=format!("Editar {}. Dirección: {}", step.landmark, step.direction.name())
                                            on:click=move |_| {
                                                draft.set(Some(Draft { index: Some(index), step: edit.clone() }));
                                            }
                                            class=format!("{CARD} {FOCUS} flex min-h-[72px] w-full cursor-pointer items-center gap-2.5 p-2 text-left")
                                        >
                                            <Photo src=step.image.clone() position=step.position.clone() class="size-12 shrink-0 rounded-[10px]" />
                                            <span class="min-w-0 flex-1">
                                                <span class="block text-sm leading-snug font-bold break-words">{step.landmark.clone()}</span>
                                                <span class="mt-1 block text-sm text-[#3D4D43]">
                                                    {format!("Hito {} · {}", index + 1, step.direction.name())}
                                                </span>
                                                <span class="block text-sm break-words text-[#3D4D43]">{step.instruction.clone()}</span>
                                            </span>
                                            <span class="grid size-10 shrink-0 place-items-center rounded-xl bg-[#E8F5E9] text-[#71be52]">
                                                <DirectionArrow direction=step.direction class="size-6" />
                                            </span>
                                        </button>
                                        <Show when=move || reorder.get()>
                                            <div class="mt-1 flex gap-2">
                                                {[(-1_isize, "Subir"), (1, "Bajar")]
                                                    .into_iter()
                                                    .map(|(offset, label)| {
                                                        let target = index as isize + offset;
                                                        let name = name.clone();
                                                        view! {
                                                            <button
                                                                type="button"
                                                                disabled={target < 0 || target >= count as isize}
                                                                class=format!("{SECONDARY} flex-1 disabled:cursor-not-allowed disabled:bg-[#E4EBE6] disabled:text-[#506357]")
                                                                aria-label=format!("{label} {name}")
                                                                on:click=move |_| {
                                                                    steps.update(|list| list.swap(index, target as usize));
                                                                    draft.set(None);
                                                                }
                                                            >
                                                                {label}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </Show>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                }
                .into_any()
            }}
        </section>
        <SaveBack
            on_back
            on_save=Callback::new(move |_| {
                if draft.with_untracked(|d| d.is_some()) {
                    notice.set("Guarda o cancela el hito abierto antes de guardar la ruta.".into());
                    return;
                }
                on_save.run(steps.get_untracked());
            })
        />
    }
}
