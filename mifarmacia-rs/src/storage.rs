use leptos::prelude::*;
use serde::{de::DeserializeOwned, Serialize};

pub const SETTINGS_KEY: &str = "mifarmacia:settings";
pub const ROUTES_KEY: &str = "mifarmacia:routes";

/// Se activa si el navegador no deja guardar (por ejemplo, por falta de espacio).
#[derive(Clone, Copy)]
pub struct StorageFull(pub RwSignal<bool>);

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Como `RwSignal::new`, pero guarda el valor en localStorage para que las rutas,
/// fotos y ajustes del tutor sigan ahí al recargar o cerrar la app. Si el guardado
/// falla, la app sigue funcionando y se activa `StorageFull`.
pub fn persistent<T>(key: &'static str, initial: T) -> RwSignal<T>
where
    T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
{
    let loaded = local_storage()
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| serde_json::from_str::<T>(&raw).ok())
        .unwrap_or(initial);
    let signal = RwSignal::new(loaded);
    let full = use_context::<StorageFull>();

    Effect::new(move |previous: Option<()>| {
        let value = signal.get();
        // La primera ejecución solo registra la dependencia: no hace falta volver a guardar lo recién leído.
        if previous.is_none() {
            return;
        }
        let saved = serde_json::to_string(&value)
            .ok()
            .and_then(|json| local_storage().map(|storage| storage.set_item(key, &json).is_ok()))
            .unwrap_or(false);
        if !saved {
            if let Some(StorageFull(flag)) = full {
                flag.set(true);
            }
        }
    });

    signal
}
