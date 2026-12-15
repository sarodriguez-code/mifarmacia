//! Pantalla de inicio de una cuenta de tutor: las personas que gestiona.

use leptos::prelude::*;

use crate::sync::Cloud;
use crate::tutor::{CARD, FOCUS, SECONDARY};

#[component]
pub fn TutorHome() -> impl IntoView {
    let cloud = expect_context::<Cloud>();
    view! {
        <main class="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col gap-4 bg-[#F5F5F7] px-5 py-8 text-[#121212]">
            <header class="flex items-center gap-3 border-b border-[#DEE5DF] pb-3">
                <p class="min-w-0 flex-1 text-lg font-bold text-[#71be52]">"MiFarmacia"</p>
                <span class="rounded-full bg-[#E8F5E9] px-3 py-1 text-xs font-bold tracking-[0.08em] text-[#71be52] uppercase">"Tutor"</span>
            </header>
            <h1 class="text-[2rem] leading-tight font-bold">"Mis personas"</h1>
            <p class=format!("{CARD} p-4 text-base text-[#3D4D43]")>
                "Todavía no gestionas a nadie. Pide a la persona su código de vinculación para añadirla."
            </p>
            <button type="button" class=format!("{SECONDARY} {FOCUS}") on:click=move |_| cloud.sign_out()>"Cerrar sesión"</button>
        </main>
    }
}
