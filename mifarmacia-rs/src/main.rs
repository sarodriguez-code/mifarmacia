mod app;
mod model;
mod route;
mod sos;
mod storage;
mod tutor;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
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
