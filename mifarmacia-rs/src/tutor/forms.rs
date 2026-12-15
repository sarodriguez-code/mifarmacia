//! Piezas de formulario del modo tutor, ajustes y farmacias.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{FormData, HtmlButtonElement, HtmlFormElement};

use super::Page;
use crate::model::{Contact, Contacts, Consent, Pharmacy, Profile, Reading, Safety, Settings, TextSize};
use crate::ui::{open_url, unique_id};

pub const FOCUS: &str = "focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
pub const PRIMARY: &str = "inline-flex min-h-12 cursor-pointer items-center justify-center gap-2 rounded-[14px] bg-[#71be52] px-4 py-3 text-center text-base leading-[1.4] font-semibold text-white active:bg-[#124416] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
pub const SECONDARY: &str = "inline-flex min-h-11 cursor-pointer items-center justify-center gap-2 rounded-[14px] border border-[#A3B4A8] bg-white px-3 py-2 text-center text-[0.9375rem] font-semibold text-[#71be52] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
pub const FIELD: &str = "mt-1.5 min-h-11 w-full min-w-0 rounded-xl border border-[#9FAEA4] bg-white px-3 py-2 text-base font-normal text-[#121212] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
pub const CARD: &str = "rounded-[20px] border border-[#DEE5DF] bg-white";

fn text(values: &FormData, key: &str) -> String {
    values.get(key).as_string().unwrap_or_default().trim().to_string()
}

fn normalize_phone(number: &str) -> String {
    number.chars().filter(|c| !matches!(c, ' ' | '\t' | '(' | ')' | '.' | '-')).collect()
}

/// Un teléfono vale si, quitando separadores, tiene de 7 a 15 dígitos y quizá un "+" delante.
fn is_phone(number: &str) -> bool {
    let normalized = normalize_phone(number);
    let digits = normalized.strip_prefix('+').unwrap_or(&normalized);
    (7..=15).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit())
}

fn form_of(event: &SubmitEvent) -> Option<HtmlFormElement> {
    event.target()?.dyn_into::<HtmlFormElement>().ok()
}

#[component]
pub fn TutorTitle(#[prop(into)] title: String, #[prop(optional, into)] sub: String) -> impl IntoView {
    view! {
        <div class="mb-4">
            <h1 id="tutor-title" tabindex="-1" class="rounded-sm text-[2rem] leading-tight font-bold">{title}</h1>
            {(!sub.is_empty()).then(|| view! { <p class="mt-1.5 text-base text-[#3D4D43]">{sub}</p> })}
        </div>
    }
}

#[component]
pub fn SaveBack(on_back: Callback<()>, #[prop(optional)] on_save: Option<Callback<()>>) -> impl IntoView {
    view! {
        <div class="mt-2 grid grid-cols-2 gap-2.5">
            <button
                type=if on_save.is_some() { "button" } else { "submit" }
                on:click=move |_| {
                    if let Some(save) = on_save {
                        save.run(());
                    }
                }
                class=format!("{PRIMARY} min-h-14 uppercase")
            >
                "Guardar"
            </button>
            <button type="button" on:click=move |_| on_back.run(()) class=format!("{SECONDARY} min-h-14 uppercase")>
                "Volver"
            </button>
        </div>
    }
}

#[component]
fn TextField(
    label: &'static str,
    #[prop(into)] name: String,
    #[prop(optional, into)] value: String,
    #[prop(default = "text")] type_: &'static str,
    #[prop(optional)] required: bool,
    #[prop(optional)] inputmode: Option<&'static str>,
    #[prop(default = 100)] maxlength: u32,
    #[prop(optional)] pattern: Option<&'static str>,
    #[prop(optional)] placeholder: Option<&'static str>,
) -> impl IntoView {
    view! {
        <label class="block min-w-0 text-sm font-bold">
            {label}
            <input
                name=name
                value=value
                type=type_
                required=required
                inputmode=inputmode
                maxlength=maxlength
                pattern=pattern
                placeholder=placeholder
                autocomplete="off"
                class=FIELD
            />
        </label>
    }
}

#[component]
fn SelectField(
    label: &'static str,
    name: &'static str,
    value: String,
    options: Vec<(&'static str, &'static str)>,
) -> impl IntoView {
    view! {
        <label class="block min-w-0 text-sm font-bold">
            {label}
            <select name=name class=FIELD>
                {options
                    .into_iter()
                    .map(|(key, text)| view! { <option value=key selected={key == value}>{text}</option> })
                    .collect_view()}
            </select>
        </label>
    }
}

#[component]
fn Check(name: &'static str, checked: bool, children: Children) -> impl IntoView {
    view! {
        <label class="flex min-h-11 cursor-pointer items-center gap-3 py-2 text-[0.9375rem] font-semibold">
            <input name=name type="checkbox" checked=checked class=format!("size-5 shrink-0 accent-[#71be52] {FOCUS}") />
            <span>{children()}</span>
        </label>
    }
}

#[component]
fn OptionSet(
    name: &'static str,
    title: &'static str,
    value: u32,
    options: Vec<(u32, &'static str)>,
) -> impl IntoView {
    view! {
        <fieldset>
            <legend class="mb-2 text-sm font-bold">{title}</legend>
            <div class="flex flex-wrap gap-2">
                {options
                    .into_iter()
                    .map(|(key, label)| {
                        view! {
                            <label class="relative flex min-h-11 flex-1 cursor-pointer items-center justify-center rounded-xl border border-[#9FAEA4] px-2.5 text-center text-sm font-semibold whitespace-nowrap has-checked:border-[#71be52] has-checked:bg-[#E8F5E9] has-checked:text-[#71be52] has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-[#0D47A1]">
                                <input type="radio" name=name value=key.to_string() checked={value == key} class="sr-only" />
                                {label}
                            </label>
                        }
                    })
                    .collect_view()}
            </div>
        </fieldset>
    }
}

fn form_info(page: Page) -> (&'static str, &'static str) {
    match page {
        Page::Profile => ("Perfil de la persona", "Personaliza cómo Ane ve y usa MiFarmacia."),
        Page::Contacts => ("Contactos de emergencia", "Ten a mano los teléfonos de dos personas de confianza."),
        Page::Safety => ("Seguridad", "Configura las preferencias de acompañamiento."),
        _ => ("Consentimientos", "Registra las autorizaciones del tutor para esta sesión."),
    }
}

#[component]
pub fn SettingsForm(
    page: Page,
    settings: Settings,
    on_save: Callback<Settings>,
    on_back: Callback<()>,
    /// Edición a distancia por un tutor: el PIN es del móvil del paciente y no se toca desde aquí.
    #[prop(optional)]
    remote: bool,
) -> impl IntoView {
    let notice = RwSignal::new(String::new());
    let (title, description) = form_info(page);
    let current = StoredValue::new(settings.clone());
    let Settings { profile, contacts, safety, consent, .. } = settings;

    let on_submit = move |event: SubmitEvent| {
        event.prevent_default();
        let Some(form) = form_of(&event) else { return };
        let Ok(values) = FormData::new_with_form(&form) else { return };
        let get = |key: &str| text(&values, key);
        let mut next = current.get_value();

        match page {
            Page::Profile => {
                let full_name = get("fullName");
                let preferred = match get("preferred") {
                    name if !name.is_empty() => name,
                    _ => full_name.split(' ').next().filter(|n| !n.is_empty()).unwrap_or("Ane").to_string(),
                };
                next.profile = Profile {
                    full_name,
                    preferred,
                    birth: get("birth"),
                    address: get("address"),
                    reading: Reading::from_key(&get("reading")),
                    hand: get("hand"),
                    fine_motor: values.has("fineMotor"),
                    text_size: TextSize::from_key(&get("textSize")),
                };
            }
            Page::Contacts => {
                let read = |key: &str| Contact {
                    name: get(&format!("{key}Name")),
                    relation: get(&format!("{key}Relation")),
                    phone: get(&format!("{key}Phone")),
                };
                let (primary, secondary) = (read("primary"), read("secondary"));
                if [&primary, &secondary].iter().any(|c| !c.phone.is_empty() && !is_phone(&c.phone)) {
                    notice.set("Revisa los teléfonos: cada número debe tener de 7 a 15 dígitos.".into());
                    return;
                }
                next.contacts = Contacts { primary, secondary };
            }
            Page::Safety => {
                let (pin, confirmation) = (get("pin"), get("confirmation"));
                let valid_pin = pin.len() == 4 && pin.chars().all(|c| c.is_ascii_digit());
                if (!pin.is_empty() || !confirmation.is_empty()) && (!valid_pin || pin != confirmation) {
                    notice.set("Escribe el mismo PIN de cuatro dígitos en los dos campos.".into());
                    return;
                }
                if pin == super::INITIAL_PIN {
                    notice.set("Elige un PIN distinto del inicial.".into());
                    return;
                }
                next.safety = Safety {
                    radius: get("radius").parse().unwrap_or(35),
                    delay: get("delay").parse().unwrap_or(1),
                    pin: if pin.is_empty() { next.safety.pin.clone() } else { pin },
                    departure: values.has("departure"),
                    arrival: values.has("arrival"),
                };
            }
            _ => {
                next.consent = Consent {
                    location: values.has("location"),
                    photos: values.has("photos"),
                    emergency: values.has("emergency"),
                    signature: get("signature"),
                    date: get("date"),
                };
            }
        }
        on_save.run(next);
    };

    let fields = match page {
        Page::Profile => view! {
            <TextField label="Nombre completo" name="fullName" value=profile.full_name.clone() />
            <TextField label="Nombre preferido" name="preferred" value=profile.preferred.clone() maxlength=32 />
            <TextField label="Fecha de nacimiento" name="birth" value=profile.birth.clone() type_="date" />
            <TextField label="Dirección del domicilio" name="address" value=profile.address.clone() />
            <SelectField
                label="Nivel de lectoescritura"
                name="reading"
                value=profile.reading.key().to_string()
                options=vec![("pictograms", "Solo pictogramas"), ("uppercase", "Palabras en mayúsculas"), ("autonomous", "Lectura autónoma")]
            />
            <SelectField
                label="Motricidad · mano preferida"
                name="hand"
                value=profile.hand.clone()
                options=vec![("", "Sin indicar"), ("right", "Diestro/a"), ("left", "Zurdo/a")]
            />
            <Check name="fineMotor" checked=profile.fine_motor>"Dificultad de motricidad fina"</Check>
            <SelectField
                label="Tamaño de texto"
                name="textSize"
                value=profile.text_size.key().to_string()
                options=vec![("regular", "Estándar"), ("large", "Grande")]
            />
        }
        .into_any(),
        Page::Contacts => {
            let sections = [("primary", "Contacto principal", contacts.primary.clone()), ("secondary", "Contacto secundario", contacts.secondary.clone())];
            view! {
                {sections
                    .into_iter()
                    .map(|(key, title, contact)| view! {
                        <fieldset class="grid gap-2.5">
                            <legend class="mb-2 font-bold text-[#71be52]">{title}</legend>
                            <TextField label="Nombre" name=format!("{key}Name") value=contact.name />
                            <TextField label="Parentesco" name=format!("{key}Relation") value=contact.relation />
                            <TextField label="Teléfono" name=format!("{key}Phone") value=contact.phone type_="tel" maxlength=24 />
                        </fieldset>
                    })
                    .collect_view()}
                <button
                    type="button"
                    class=SECONDARY
                    on:click=move |event| {
                        let Some(form) = event.current_target().and_then(|t| t.dyn_into::<HtmlButtonElement>().ok()).and_then(|b| b.form()) else { return };
                        let Ok(data) = FormData::new_with_form(&form) else { return };
                        let number = Some(text(&data, "primaryPhone")).filter(|n| !n.is_empty()).unwrap_or_else(|| text(&data, "secondaryPhone"));
                        if is_phone(&number) {
                            notice.set("Confirma la llamada en el marcador de tu dispositivo.".into());
                            open_url(&format!("tel:{}", normalize_phone(&number)));
                        } else {
                            notice.set("Introduce un teléfono válido para abrir el marcador.".into());
                        }
                    }
                >
                    "Probar llamada SOS"
                </button>
                <p class="text-sm text-[#3D4D43]">"La prueba abre el marcador; no envía avisos."</p>
            }
            .into_any()
        }
        Page::Safety => view! {
            <OptionSet name="radius" title="Radio de tolerancia de desvío" value=safety.radius options=vec![(20, "20 m"), (35, "35 m"), (50, "50 m")] />
            <OptionSet name="delay" title="Tiempo antes del aviso silencioso" value=safety.delay options=vec![(1, "1 min"), (2, "2 min")] />
            {(!remote).then(|| view! {
                <fieldset class="grid gap-2 border-y border-[#DEE5DF] py-3">
                    <legend class="pr-2 text-sm font-bold">"Cambiar PIN del tutor"</legend>
                    <TextField label="Nuevo PIN" name="pin" type_="password" inputmode="numeric" maxlength=4 pattern="[0-9]{4}" placeholder="4 dígitos" />
                    <TextField label="Repetir PIN" name="confirmation" type_="password" inputmode="numeric" maxlength=4 pattern="[0-9]{4}" />
                </fieldset>
            })}
            <fieldset>
                <legend class="text-sm font-bold">"Avisos al tutor"</legend>
                <Check name="departure" checked=safety.departure>"Al salir"</Check>
                <Check name="arrival" checked=safety.arrival>"Al llegar"</Check>
            </fieldset>
            <p class="rounded-xl bg-[#E3F2FD] px-3 py-2 text-sm text-[#0D47A1]">"El prototipo no detecta desvíos ni envía avisos automáticos."</p>
        }
        .into_any(),
        _ => view! {
            <fieldset class="divide-y divide-[#DEE5DF]">
                <legend class="mb-1 text-sm font-bold text-[#71be52]">"Autorizaciones"</legend>
                <Check name="location" checked=consent.location>"Autorizo el uso de la geolocalización."</Check>
                <Check name="photos" checked=consent.photos>"Autorizo el almacenamiento de fotos de los hitos."</Check>
                <Check name="emergency" checked=consent.emergency>"Entiendo que MiFarmacia no es un servicio de emergencias."</Check>
            </fieldset>
            <TextField label="Firma del tutor" name="signature" value=consent.signature.clone() />
            <TextField label="Fecha" name="date" value=consent.date.clone() type_="date" />
            <p class="text-sm text-[#3D4D43]">"Este registro de prueba no activa servicios ni se guarda fuera de la sesión."</p>
        }
        .into_any(),
    };

    view! {
        <TutorTitle title=title sub=description />
        <form on:submit=on_submit class=format!("{CARD} grid gap-3 p-4")>
            {fields}
            <Show when=move || !notice.get().is_empty()>
                <p role="status" class="text-sm font-bold text-[#0D47A1]">{move || notice.get()}</p>
            </Show>
            <SaveBack on_back />
        </form>
    }
}

#[derive(Clone, PartialEq)]
enum Editing {
    No,
    New,
    Existing(Pharmacy),
}

#[component]
pub fn Pharmacies(settings: Settings, on_save: Callback<Settings>, on_back: Callback<()>) -> impl IntoView {
    let list = RwSignal::new(settings.pharmacies.clone());
    let usual = RwSignal::new(settings.usual.clone());
    let editing = RwSignal::new(Editing::No);
    let notice = RwSignal::new(String::new());
    let base = StoredValue::new(settings);
    let is_editing = Memo::new(move |_| editing.with(|e| *e != Editing::No));

    let form = move || {
        let item = match editing.get_untracked() {
            Editing::Existing(pharmacy) => Some(pharmacy),
            _ => None,
        };
        let is_usual = item.as_ref().is_some_and(|p| p.id == usual.get_untracked());
        let existing_id = item.as_ref().map(|p| p.id.clone());
        let field = |select: fn(&Pharmacy) -> &String| item.as_ref().map(|p| select(p).clone()).unwrap_or_default();
        let (name, address, hours, pharmacist) = (field(|p| &p.name), field(|p| &p.address), field(|p| &p.hours), field(|p| &p.pharmacist));
        let title = if existing_id.is_some() { "Editar farmacia" } else { "Añadir farmacia" };

        view! {
            <TutorTitle title=title sub="Introduce los datos que verá el tutor." />
            <form
                class=format!("{CARD} grid gap-3 p-4")
                on:submit=move |event: SubmitEvent| {
                    event.prevent_default();
                    let Some(form) = form_of(&event) else { return };
                    let Ok(data) = FormData::new_with_form(&form) else { return };
                    let next = Pharmacy {
                        id: existing_id.clone().unwrap_or_else(unique_id),
                        name: text(&data, "name"),
                        address: text(&data, "address"),
                        hours: text(&data, "hours"),
                        pharmacist: text(&data, "pharmacist"),
                    };
                    if next.name.is_empty() || next.address.is_empty() {
                        notice.set("Escribe el nombre y la dirección.".into());
                        return;
                    }
                    if existing_id.is_some() {
                        list.update(|l| l.iter_mut().filter(|p| p.id == next.id).for_each(|p| *p = next.clone()));
                    } else {
                        list.update(|l| l.push(next.clone()));
                    }
                    if data.has("usual") || usual.with_untracked(|u| u.is_empty()) {
                        usual.set(next.id.clone());
                    }
                    notice.set(String::new());
                    editing.set(Editing::No);
                }
            >
                <TextField name="name" label="Nombre" value=name required=true />
                <TextField name="address" label="Dirección" value=address required=true />
                <TextField name="hours" label="Horario" value=hours />
                <TextField name="pharmacist" label="Farmacéutico/a de referencia" value=pharmacist />
                <Check name="usual" checked=is_usual>"Marcar como farmacia habitual"</Check>
                <Show when=move || !notice.get().is_empty()>
                    <p role="alert" class="text-sm font-semibold text-[#0D47A1]">{move || notice.get()}</p>
                </Show>
                <SaveBack on_back=Callback::new(move |_| {
                    notice.set(String::new());
                    editing.set(Editing::No);
                }) />
            </form>
        }
    };

    let overview = move || {
        view! {
            <TutorTitle title="Farmacias" sub="Guarda farmacias y selecciona una como habitual." />
            <fieldset class="grid gap-3">
                <legend class="sr-only">"Seleccionar farmacia habitual"</legend>
                {move || {
                    list.get()
                        .into_iter()
                        .map(|pharmacy| {
                            let id = pharmacy.id.clone();
                            let radio_id = pharmacy.id.clone();
                            let edit = pharmacy.clone();
                            view! {
                                <article class=format!("{CARD} p-4")>
                                    <div class="flex flex-wrap items-center justify-between gap-2">
                                        <h2 class="text-lg font-bold break-words">{pharmacy.name.clone()}</h2>
                                        <Show when=move || usual.get() == id>
                                            <span class="rounded-full bg-[#E8F5E9] px-2.5 py-1 text-sm font-bold text-[#71be52]">"Habitual"</span>
                                        </Show>
                                    </div>
                                    <p class="mt-1 text-sm break-words text-[#3D4D43]">{pharmacy.address.clone()}</p>
                                    <p class="mt-1 text-sm break-words text-[#3D4D43]">
                                        "Horario: " {if pharmacy.hours.is_empty() { "Sin indicar".to_string() } else { pharmacy.hours.clone() }}
                                    </p>
                                    <p class="mt-1 text-sm break-words text-[#3D4D43]">
                                        "Profesional de referencia: "
                                        {if pharmacy.pharmacist.is_empty() { "Sin indicar".to_string() } else { pharmacy.pharmacist.clone() }}
                                    </p>
                                    <div class="mt-2 flex flex-wrap items-center gap-x-3">
                                        <label class="flex min-h-11 cursor-pointer items-center gap-2 text-sm font-semibold">
                                            <input
                                                name="usual-pharmacy"
                                                type="radio"
                                                prop:checked={
                                                    let id = radio_id.clone();
                                                    move || usual.get() == id
                                                }
                                                on:change=move |_| usual.set(radio_id.clone())
                                                class=format!("size-5 accent-[#71be52] {FOCUS}")
                                            />
                                            "Farmacia habitual"
                                        </label>
                                        <button
                                            type="button"
                                            class=SECONDARY
                                            aria-label=format!("Editar {}", pharmacy.name)
                                            on:click=move |_| editing.set(Editing::Existing(edit.clone()))
                                        >
                                            "Editar"
                                        </button>
                                    </div>
                                </article>
                            }
                        })
                        .collect_view()
                }}
            </fieldset>
            <button type="button" class=format!("{SECONDARY} mt-3") on:click=move |_| editing.set(Editing::New)>"+ Añadir farmacia"</button>
            <SaveBack
                on_back
                on_save=Callback::new(move |_| {
                    let mut next = base.get_value();
                    next.pharmacies = list.get_untracked();
                    next.usual = usual.get_untracked();
                    on_save.run(next);
                })
            />
        }
    };

    move || if is_editing.get() { form().into_any() } else { overview().into_any() }
}
