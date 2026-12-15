//! Cuenta del tutor y copia en la nube.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::forms::{TutorTitle, CARD, FIELD, PRIMARY, SECONDARY};
use crate::cloud;
use crate::sync::{Cloud, Status};

const DANGER: &str = "inline-flex min-h-11 cursor-pointer items-center justify-center rounded-[14px] border border-[#B71C1C] bg-white px-3 py-2 text-center text-[0.9375rem] font-semibold text-[#B71C1C] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]";
const LABEL: &str = "block text-sm font-bold";

#[component]
pub fn Account(on_back: Callback<()>) -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    let email = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let sent = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let confirm_delete = RwSignal::new(false);

    let send_code = move |event: SubmitEvent| {
        event.prevent_default();
        let address = email.get_untracked().trim().to_lowercase();
        if !address.contains('@') || address.len() < 5 {
            message.set("Escribe un correo válido.".into());
            return;
        }
        email.set(address.clone());
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            match cloud::send_code(&address).await {
                Ok(()) => {
                    sent.set(true);
                    message.set("Te hemos enviado un código al correo. Puede tardar un minuto; mira también en spam.".into());
                }
                Err(error) => message.set(error.message()),
            }
            busy.set(false);
        });
    };

    let verify = move |event: SubmitEvent| {
        event.prevent_default();
        let digits: String = code.get_untracked().chars().filter(char::is_ascii_digit).collect();
        if digits.len() < 6 {
            message.set("Escribe el código completo que llegó al correo.".into());
            return;
        }
        let address = email.get_untracked();
        busy.set(true);
        message.set(String::new());
        spawn_local(async move {
            match cloud::verify_code(&address, &digits).await {
                Ok(session) => {
                    code.set(String::new());
                    sent.set(false);
                    cloud.signed_in(session.email);
                }
                Err(error) => message.set(error.message()),
            }
            busy.set(false);
        });
    };

    let delete = move |_| {
        if !confirm_delete.get_untracked() {
            confirm_delete.set(true);
            return;
        }
        busy.set(true);
        cloud.delete_account(move |result| {
            busy.set(false);
            confirm_delete.set(false);
            message.set(match result {
                Ok(()) => "Cuenta borrada. Los datos de la nube se han eliminado; los de este dispositivo siguen aquí.".into(),
                Err(error) => error.message(),
            });
        });
    };

    view! {
        <TutorTitle title="Cuenta y copia en la nube" sub="Guarda los ajustes y las rutas para no perderlos si cambias de móvil." />

        <p class="mb-3 rounded-xl bg-[#E3F2FD] px-3 py-2.5 text-sm text-[#0D47A1]">
            "Las fotos de los hitos no se suben: se quedan solo en este dispositivo. El PIN tampoco."
        </p>

        <Show when=move || !message.with(String::is_empty)>
            <p role="status" class="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#124416]">{move || message.get()}</p>
        </Show>

        {move || match cloud.email.get() {
            None if !sent.get() => view! {
                <form on:submit=send_code class=format!("{CARD} grid gap-3 p-4")>
                    <label class=LABEL>
                        "Correo del tutor"
                        <input class=FIELD type="email" name="email" autocomplete="email" inputmode="email" required
                            prop:value=move || email.get()
                            on:input=move |e| email.set(event_target_value(&e)) />
                    </label>
                    <button type="submit" class=PRIMARY disabled=move || busy.get()>"Enviar código"</button>
                    <p class="text-sm text-[#3D4D43]">"Si no tienes cuenta, se crea al entrar con el código. No hay contraseña."</p>
                </form>
            }
            .into_any(),
            None => view! {
                <form on:submit=verify class=format!("{CARD} grid gap-3 p-4")>
                    <p class="text-sm">"Código enviado a " <strong>{move || email.get()}</strong></p>
                    <label class=LABEL>
                        "Código de acceso"
                        <input class=FIELD type="text" name="code" inputmode="numeric" autocomplete="one-time-code" maxlength="10" required
                            prop:value=move || code.get()
                            on:input=move |e| code.set(event_target_value(&e)) />
                    </label>
                    <button type="submit" class=PRIMARY disabled=move || busy.get()>"Entrar"</button>
                    <button type="button" class=SECONDARY on:click=move |_| { sent.set(false); code.set(String::new()); message.set(String::new()); }>
                        "Cambiar correo o pedir otro código"
                    </button>
                </form>
            }
            .into_any(),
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
                    <button type="button" class=SECONDARY on:click=move |_| cloud.sync()>"Sincronizar ahora"</button>
                    <button type="button" class=SECONDARY on:click=move |_| cloud.sign_out()>"Cerrar sesión"</button>
                    <button type="button" class=DANGER disabled=move || busy.get() on:click=delete>
                        {move || if confirm_delete.get() { "Pulsa otra vez para borrar la cuenta y sus datos" } else { "Borrar mi cuenta y los datos de la nube" }}
                    </button>
                </section>
            }
            .into_any(),
        }}

        <button type="button" class=format!("{SECONDARY} mt-3 min-h-14 uppercase")  on:click=move |_| on_back.run(())>"Volver"</button>
    }
}
