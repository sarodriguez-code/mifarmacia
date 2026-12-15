use leptos::prelude::*;

mod app;
mod captcha;
mod cloud;
mod config;
mod install;
mod model;
mod photos;
mod privacy;
mod route;
mod sos;
mod storage;
mod sync;
mod tutor;
mod tutor_home;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| {
        view! { <install::InstallGate><app::App /></install::InstallGate> }
    });
    register_service_worker();
}

/// Registra el service worker (solo en la versión publicada) para poder abrir la app sin cobertura.
fn register_service_worker() {
    if cfg!(debug_assertions) {
        return;
    }
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().service_worker().register("/sw.js");
    }
}
