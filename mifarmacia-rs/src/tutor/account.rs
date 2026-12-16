//! Cuenta del tutor y copia en la nube.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::forms::{TutorTitle, CARD, FIELD, PRIMARY, SECONDARY};
use crate::captcha;
use crate::cloud::{self, Linked};
use crate::privacy::PrivacyPolicy;
use crate::sync::{Cloud, Status};

const DANGER: &str = "inline-flex min-h-11 cursor-pointer items-center justify-center rounded-[14px] border border-[#B71C1C] bg-white px-3 py-2 text-center text-[0.9375rem] font-semibold text-[#B71C1C] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
const LABEL: &str = "block text-sm font-bold";

/// Formulario para entrar o crear una cuenta. Se usa en la pantalla de inicio y en la cuenta del tutor.
#[component]
pub fn AuthForm() -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let repeat = RwSignal::new(String::new());
    let creating = RwSignal::new(false);
    let tutor_account = RwSignal::new(false);
    let accepted = RwSignal::new(false);
    let authorized = RwSignal::new(false);
    let show_policy = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let notice = crate::sync::take_notice();

    // Verificación contra cuentas falsas (solo si hay clave de sitio configurada).
    let captcha_token = RwSignal::new(None::<String>);
    let captcha_box = NodeRef::<leptos::html::Div>::new();
    let captcha_widget = StoredValue::new_local(None::<wasm_bindgen::JsValue>);
    if captcha::enabled() {
        captcha_box.on_load(move |container| {
            captcha::render(container.into(), Callback::new(move |token| captcha_token.set(token)), captcha_widget);
        });
    }

    on_cleanup(move || captcha::remove(captcha_widget));

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let name = username.get_untracked().trim().to_lowercase();
        let pass = password.get_untracked();
        let signing_up = creating.get_untracked();
        let as_tutor = tutor_account.get_untracked();
        if !cloud::valid_username(&name) {
            message.set("El usuario debe tener de 3 a 30 caracteres: letras minúsculas sin tildes, números, punto, guion o guion bajo.".into());
            return;
        }
        if signing_up {
            if pass.chars().count() < 8 {
                message.set("La contraseña debe tener al menos 8 caracteres.".into());
                return;
            }
            if pass != repeat.get_untracked() {
                message.set("Las dos contraseñas no coinciden.".into());
                return;
            }
            if !accepted.get_untracked() {
                message.set("Para crear la cuenta hay que aceptar la política de privacidad.".into());
                return;
            }
            if !as_tutor && !authorized.get_untracked() {
                message.set("Confirma que tienes la autorización de la persona o de su representante legal.".into());
                return;
            }
        } else if pass.is_empty() {
            message.set("Escribe la contraseña.".into());
            return;
        }
        let token = captcha_token.get_untracked();
        if captcha::enabled() && token.is_none() {
            message.set("Espera a que termine la verificación antes de continuar.".into());
            return;
        }
        username.set(name.clone());
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            let result = if signing_up { cloud::sign_up(&name, &pass, as_tutor, token).await } else { cloud::sign_in(&name, &pass, token).await };
            match result {
                Ok(session) => {
                    password.set(String::new());
                    repeat.set(String::new());
                    cloud.signed_in(cloud::username_of(&session), session.is_tutor());
                }
                Err(error) => {
                    message.set(error.message());
                    // El token solo sirve una vez: tras un fallo hay que pedir otro.
                    captcha_token.set(None);
                    captcha::reset(captcha_widget);
                }
            }
            let _ = busy.try_set(false);
        });
    };

    view! {
        <Show when=move || show_policy.get()>
            <PrivacyPolicy on_close=Callback::new(move |_| show_policy.set(false)) />
        </Show>
        {notice.map(|text| view! { <p role="status" class="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#124416]">{text}</p> })}
        <Show when=move || !message.with(String::is_empty)>
            <p role="alert" class="mb-3 rounded-xl bg-[#FFEBEE] px-3 py-2 text-sm font-semibold text-[#B71C1C]">{move || message.get()}</p>
        </Show>
                <form on:submit=submit class=format!("{CARD} grid gap-3 p-4")>
                    <h2 class="text-lg font-bold">{move || if creating.get() { "Crear cuenta" } else { "Entrar" }}</h2>
                    <label class=LABEL>
                        "Usuario"
                        <input class=FIELD type="text" name="username" autocomplete="username" autocapitalize="none" spellcheck="false" maxlength="30" required
                            prop:value=move || username.get()
                            on:input=move |e| username.set(event_target_value(&e)) />
                    </label>
                    <label class=LABEL>
                        "Contraseña"
                        <input class=FIELD type="password" name="password" required
                            autocomplete=move || if creating.get() { "new-password" } else { "current-password" }
                            prop:value=move || password.get()
                            on:input=move |e| password.set(event_target_value(&e)) />
                    </label>
                    <Show when=move || creating.get()>
                        <fieldset class="grid gap-2 rounded-xl border border-[#DEE5DF] p-3">
                            <legend class="px-1 text-sm font-bold">"Tipo de cuenta"</legend>
                            <label class="flex items-start gap-2 text-sm">
                                <input type="radio" name="kind" class="mt-1 size-5 shrink-0" prop:checked=move || !tutor_account.get() on:change=move |_| tutor_account.set(false) />
                                <span><strong>"Paciente"</strong>" · la cuenta de la persona que usa la app. Créala en su móvil."</span>
                            </label>
                            <label class="flex items-start gap-2 text-sm">
                                <input type="radio" name="kind" class="mt-1 size-5 shrink-0" prop:checked=move || tutor_account.get() on:change=move |_| tutor_account.set(true) />
                                <span><strong>"Tutor"</strong>" · para gestionar a varios pacientes desde tu móvil."</span>
                            </label>
                        </fieldset>
                        <label class=LABEL>
                            "Repite la contraseña"
                            <input class=FIELD type="password" name="repeat" autocomplete="new-password" required
                                prop:value=move || repeat.get()
                                on:input=move |e| repeat.set(event_target_value(&e)) />
                        </label>
                        <p class="rounded-xl bg-[#FFF3E0] px-3 py-2 text-sm">
                            <strong>"Apúntala en un sitio seguro."</strong>
                            {move || if tutor_account.get() {
                                " No hay correo: si olvidas la contraseña de una cuenta de tutor no se puede recuperar. Tendrías que crear otra y volver a vincular a tus pacientes."
                            } else {
                                " No hay correo: si se olvida, un tutor vinculado puede restablecerla desde su cuenta. Si no hay ningún tutor vinculado, no se puede recuperar."
                            }}
                        </p>
                        <label class="flex items-start gap-2 text-sm">
                            <input type="checkbox" name="privacy" class="mt-1 size-5 shrink-0" prop:checked=move || accepted.get() on:change=move |e| accepted.set(event_target_checked(&e)) />
                            <span>
                                "He leído la "
                                <button type="button" class="cursor-pointer font-semibold text-[#0D47A1] underline" on:click=move |_| show_policy.set(true)>"política de privacidad"</button>
                                " y la acepto."
                            </span>
                        </label>
                        <Show when=move || !tutor_account.get()>
                            <label class="flex items-start gap-2 text-sm">
                                <input type="checkbox" name="authority" class="mt-1 size-5 shrink-0" prop:checked=move || authorized.get() on:change=move |e| authorized.set(event_target_checked(&e)) />
                                <span>"Tengo la autorización de la persona (o de su representante legal) para guardar sus datos."</span>
                            </label>
                        </Show>
                    </Show>
                    <div node_ref=captcha_box class="min-h-[65px]" class:hidden=!captcha::enabled()></div>
                    <button type="submit" class=PRIMARY disabled=move || busy.get()>
                        {move || if creating.get() { "Crear cuenta" } else { "Entrar" }}
                    </button>
                    <button type="button" class=SECONDARY on:click=move |_| { creating.update(|c| *c = !*c); message.set(String::new()); }>
                        {move || if creating.get() { "Ya tengo cuenta" } else { "No tengo cuenta: crear una" }}
                    </button>
                </form>
    }
}

#[component]
pub fn Account(on_back: Callback<()>) -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let confirm_delete = RwSignal::new(false);
    let show_policy = RwSignal::new(false);
    // Borrado de este móvil: 0 sin pedir, 1 pide confirmación, 2 no se pudo guardar en la nube.
    let wipe_step = RwSignal::new(0u8);

    // Vinculación de tutores.
    let linked = RwSignal::new(Vec::<Linked>::new());
    let code = RwSignal::new(None::<(String, f64)>);
    let load_tutors = move || {
        spawn_local(async move {
            if let Ok(session) = cloud::ensure_session().await {
                if let Ok(list) = cloud::tutors(&session).await {
                    let _ = linked.try_set(list);
                }
            }
        });
    };
    Effect::new(move |_| {
        if cloud.username.get().is_some() {
            load_tutors();
        }
    });
    let new_code = move |_| {
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                match cloud::generate_code(&session).await {
                    // Si la ficha aún no está en la nube, se sube y se reintenta.
                    Err(cloud::Error::NoRecord) => {
                        cloud.upload_now().await?;
                        cloud::generate_code(&session).await
                    }
                    other => other,
                }
            }
            .await;
            match result {
                Ok(text) => code.set(Some((text, js_sys::Date::now() + 15.0 * 60.0 * 1000.0))),
                Err(error) => message.set(error.message()),
            }
            let _ = busy.try_set(false);
        });
    };
    let remove = move |id: String| {
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::remove_tutor(&session, &id).await
            }
            .await;
            match result {
                Ok(()) => load_tutors(),
                Err(error) => message.set(error.message()),
            }
        });
    };

    let delete = move |_| {
        if !confirm_delete.get_untracked() {
            confirm_delete.set(true);
            return;
        }
        busy.set(true);
        cloud.delete_account(move |error| {
            let _ = busy.try_set(false);
            let _ = confirm_delete.try_set(false);
            let _ = message.try_set(error.message());
        });
    };

    let wipe = move |force: bool| {
        busy.set(true);
        message.set(String::new());
        cloud.wipe_device(force, move |problem| {
            let _ = busy.try_set(false);
            let _ = wipe_step.try_set(2);
            let _ = message.try_set(problem);
        });
    };

    view! {
        <TutorTitle title="Cuenta y copia en la nube" sub="Guarda los ajustes y las rutas para no perderlos si cambias de móvil." />

        <p class="mb-3 rounded-xl bg-[#E3F2FD] px-3 py-2.5 text-sm text-[#0D47A1]">
            "Las fotos de los hitos no se suben: se quedan solo en este dispositivo. El PIN tampoco. "
            <button type="button" class="cursor-pointer font-semibold underline" on:click=move |_| show_policy.set(true)>"Política de privacidad"</button>
        </p>
        <Show when=move || show_policy.get()>
            <PrivacyPolicy on_close=Callback::new(move |_| show_policy.set(false)) />
        </Show>

        <Show when=move || !message.with(String::is_empty)>
            <p role="status" class="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#124416]">{move || message.get()}</p>
        </Show>

        {move || match cloud.username.get() {
            None => view! { <AuthForm /> }.into_any(),
            Some(address) => view! {
                <section class=format!("{CARD} grid gap-3 p-4")>
                    <p class="text-sm">"Sesión iniciada como " <strong class="break-all">{address}</strong></p>
                    <p role="status" class="text-sm text-[#3D4D43]">
                        {move || match cloud.status.get() {
                            Status::Idle => "Pendiente de sincronizar.".to_string(),
                            Status::Syncing => "Sincronizando…".to_string(),
                            Status::Synced => "Todo guardado en la nube.".to_string(),
                            Status::Conflict => "Hay datos distintos en la nube y en este dispositivo.".to_string(),
                            Status::Failed(text) => text,
                        }}
                    </p>
                    <Show when=move || cloud.status.get() == Status::Conflict>
                        <div class="grid gap-2 rounded-xl border border-[#DEE5DF] p-3">
                            <p class="text-sm font-semibold">"¿Qué copia quieres conservar?"</p>
                            <button type="button" class=PRIMARY on:click=move |_| cloud.keep_remote()>"Usar los datos de la nube"</button>
                            <button type="button" class=SECONDARY on:click=move |_| cloud.keep_local()>"Usar los de este dispositivo"</button>
                            <p class="text-sm text-[#3D4D43]">"La que no elijas se sustituye. Las fotos no se ven afectadas."</p>
                        </div>
                    </Show>
                    <div class="grid gap-2 rounded-xl border border-[#DEE5DF] p-3">
                        <h2 class="text-base font-bold">"Tutores vinculados"</h2>
                        <Show
                            when=move || !linked.with(Vec::is_empty)
                            fallback=|| view! { <p class="text-sm text-[#3D4D43]">"Nadie más gestiona esta cuenta."</p> }
                        >
                            <ul class="grid gap-2">
                                <For each=move || linked.get() key=|t| t.id.clone() let:tutor>
                                    {
                                        let id = tutor.id.clone();
                                        view! {
                                            <li class="flex items-center justify-between gap-2 text-sm">
                                                <span class="min-w-0 break-all font-semibold">{tutor.username.clone()}</span>
                                                <button type="button" class=SECONDARY on:click=move |_| remove(id.clone())>"Quitar"</button>
                                            </li>
                                        }
                                    }
                                </For>
                            </ul>
                        </Show>
                        <button type="button" class=SECONDARY disabled=move || busy.get() on:click=new_code>"Generar código para vincular un tutor"</button>
                        {move || code.get().map(|(text, expires)| {
                            let shown = format!("{}-{}", &text[..text.len().min(5)], text.get(5..).unwrap_or(""));
                            let at = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(expires));
                            let hour = format!("{:02}:{:02}", at.get_hours(), at.get_minutes());
                            view! {
                                <div role="status" class="grid gap-1 rounded-xl bg-[#E3F2FD] p-3 text-center">
                                    <p class="text-3xl font-bold tracking-[0.12em] text-[#0D47A1]">{shown}</p>
                                    <p class="text-sm text-[#0D47A1]">"Díselo al tutor. Vale hasta las " {hour} " y un solo uso."</p>
                                </div>
                            }
                        })}
                    </div>
                    <button type="button" class=SECONDARY on:click=move |_| cloud.sync()>"Sincronizar ahora"</button>
                    <button type="button" class=SECONDARY on:click=move |_| cloud.sign_out()>"Cerrar sesión"</button>
                    <Show
                        when=move || wipe_step.get() != 0
                        fallback=move || view! { <button type="button" class=SECONDARY on:click=move |_| wipe_step.set(1)>"Borrar los datos de este móvil y cerrar sesión"</button> }
                    >
                        <div class="grid gap-2 rounded-xl border border-[#B71C1C] p-3">
                            <p class="text-sm">
                                <strong>"Las fotos se borran para siempre."</strong>
                                " La cuenta no se borra: los ajustes y las rutas siguen en la nube y vuelven al entrar. El PIN vuelve a 1234."
                            </p>
                            <Show
                                when=move || wipe_step.get() == 2
                                fallback=move || view! { <button type="button" class=DANGER disabled=move || busy.get() on:click=move |_| wipe(false)>"Sí, borrar y cerrar sesión"</button> }
                            >
                                <p class="text-sm font-semibold text-[#B71C1C]">"No se ha podido guardar todo en la nube. Si continúas, se pierden los cambios sin guardar."</p>
                                <button type="button" class=DANGER disabled=move || busy.get() on:click=move |_| wipe(true)>"Borrar de todas formas"</button>
                            </Show>
                            <button type="button" class=SECONDARY disabled=move || busy.get() on:click=move |_| wipe_step.set(0)>"Cancelar"</button>
                        </div>
                    </Show>
                    <Show when=move || confirm_delete.get()>
                        <p class="text-sm font-semibold text-[#B71C1C]">"También se borran para siempre las fotos y las rutas guardadas en este móvil."</p>
                    </Show>
                    <button type="button" class=DANGER disabled=move || busy.get() on:click=delete>
                        {move || if confirm_delete.get() { "Pulsa otra vez para borrar la cuenta y sus datos" } else { "Borrar mi cuenta y todos sus datos" }}
                    </button>
                </section>
            }
            .into_any(),
        }}

        <button type="button" class=format!("{SECONDARY} mt-3 min-h-14 uppercase")  on:click=move |_| on_back.run(())>"Volver"</button>
    }
}

/// Acciones de un tutor sobre la persona que está editando.
#[component]
pub fn RemoteAccount(name: String, person_id: String, on_leave: Callback<()>, on_delete: Callback<()>, on_back: Callback<()>) -> impl IntoView {
    let person_id = StoredValue::new(person_id);
    let new_password = RwSignal::new(String::new());
    let reset_message = RwSignal::new(String::new());
    let reset_busy = RwSignal::new(false);
    let confirm_leave = RwSignal::new(false);
    let confirm_delete = RwSignal::new(false);
    let shown = if name.is_empty() { "esta persona".to_string() } else { name };

    let reset = move |event: SubmitEvent| {
        event.prevent_default();
        let password = new_password.get_untracked();
        if password.chars().count() < 8 {
            reset_message.set("La contraseña debe tener al menos 8 caracteres.".into());
            return;
        }
        reset_busy.set(true);
        reset_message.set(String::new());
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::reset_password(&session, &person_id.get_value(), &password).await
            }
            .await;
            match result {
                Ok(()) => {
                    let _ = new_password.try_set(String::new());
                    let _ = reset_message.try_set("Contraseña cambiada. Dísela a la persona o úsala para entrar en su móvil nuevo.".into());
                }
                Err(error) => {
                    let _ = reset_message.try_set(error.message());
                }
            }
            let _ = reset_busy.try_set(false);
        });
    };

    view! {
        <TutorTitle title="Esta persona" sub=format!("Estás gestionando a {shown}.") />
        <form on:submit=reset class=format!("{CARD} mb-3 grid gap-3 p-4")>
            <h2 class="text-base font-bold">"Restablecer su contraseña"</h2>
            <p class="text-sm text-[#3D4D43]">
                "Úsalo si se ha olvidado o si la persona va a entrar en un móvil nuevo. Se cambia al momento; el móvil donde ya tenga la sesión iniciada sigue funcionando."
            </p>
            <label class=LABEL>
                "Nueva contraseña"
                <input class=FIELD type="password" name="new-password" autocomplete="new-password" minlength="8" maxlength="72" required
                    prop:value=move || new_password.get()
                    on:input=move |e| new_password.set(event_target_value(&e)) />
            </label>
            <button type="submit" class=SECONDARY disabled=move || reset_busy.get()>"Cambiar la contraseña"</button>
            <Show when=move || !reset_message.with(String::is_empty)>
                <p role="status" class="rounded-xl bg-[#E3F2FD] px-3 py-2 text-sm font-semibold text-[#0D47A1]">{move || reset_message.get()}</p>
            </Show>
        </form>
        <section class=format!("{CARD} grid gap-3 p-4")>
            <p class="text-sm text-[#3D4D43]">
                "Los cambios que haces aquí llegan al móvil de la persona la próxima vez que abra la app. Las fotos y el PIN no se tocan desde aquí."
            </p>
            <button type="button" class=SECONDARY on:click=move |_| {
                if confirm_leave.get_untracked() { on_leave.run(()) } else { confirm_leave.set(true) }
            }>
                {move || if confirm_leave.get() { "Pulsa otra vez para dejar de gestionarla" } else { "Dejar de gestionar a esta persona" }}
            </button>
            <p class="text-sm text-[#3D4D43]">"La persona y sus datos no se borran: solo dejas de verla en tu lista."</p>
            <button type="button" class=DANGER on:click=move |_| {
                if confirm_delete.get_untracked() { on_delete.run(()) } else { confirm_delete.set(true) }
            }>
                {move || if confirm_delete.get() { "Pulsa otra vez para borrar su cuenta y sus datos" } else { "Borrar la cuenta de la persona y sus datos" }}
            </button>
        </section>
        <button type="button" class=format!("{SECONDARY} mt-3 min-h-14 uppercase") on:click=move |_| on_back.run(())>"Volver"</button>
    }
}
