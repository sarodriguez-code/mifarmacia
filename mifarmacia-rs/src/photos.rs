//! Fotos de los hitos: se guardan como blobs en IndexedDB, solo en este dispositivo.
//!
//! En la ruta, `RouteStep::image` guarda `idb:<id>` en lugar de la foto. Las imágenes
//! normales (`/hito-*.webp`) siguen funcionando tal cual.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, IdbDatabase, IdbRequest, IdbTransactionMode, Response, Url};

use crate::model::Routes;
use crate::ui::unique_id;

const DB_NAME: &str = "mifarmacia";
const STORE: &str = "photos";
const PREFIX: &str = "idb:";

thread_local! {
    /// Direcciones temporales ya creadas, para no leer la misma foto varias veces.
    static URLS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

pub fn is_local(image: &str) -> bool {
    image.starts_with(PREFIX)
}

/// Convierte el resultado de una petición de IndexedDB en una promesa que se puede esperar.
async fn request(req: &IdbRequest) -> Result<JsValue, JsValue> {
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let done = req.clone();
        let on_success = Closure::once_into_js(move || {
            let _ = resolve.call1(&JsValue::NULL, &done.result().unwrap_or(JsValue::UNDEFINED));
        });
        let on_error = Closure::once_into_js(move || {
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("IndexedDB"));
        });
        req.set_onsuccess(Some(on_success.unchecked_ref()));
        req.set_onerror(Some(on_error.unchecked_ref()));
    });
    JsFuture::from(promise).await
}

async fn open() -> Result<IdbDatabase, JsValue> {
    let factory = window().indexed_db()?.ok_or_else(|| JsValue::from_str("sin IndexedDB"))?;
    let req = factory.open_with_u32(DB_NAME, 1)?;
    let upgrading = req.clone();
    let on_upgrade = Closure::once_into_js(move || {
        if let Some(db) = upgrading.result().ok().and_then(|r| r.dyn_into::<IdbDatabase>().ok()) {
            let _ = db.create_object_store(STORE);
        }
    });
    req.set_onupgradeneeded(Some(on_upgrade.unchecked_ref()));
    request(&req).await?.dyn_into::<IdbDatabase>()
}

fn store(db: &IdbDatabase, mode: IdbTransactionMode) -> Result<web_sys::IdbObjectStore, JsValue> {
    db.transaction_with_str_and_mode(STORE, mode)?.object_store(STORE)
}

/// Guarda una foto y devuelve el valor para `RouteStep::image`.
pub async fn save(blob: &Blob) -> Result<String, JsValue> {
    let db = open().await?;
    let id = unique_id();
    request(&store(&db, IdbTransactionMode::Readwrite)?.put_with_key(blob, &JsValue::from_str(&id))?).await?;
    db.close();
    Ok(format!("{PREFIX}{id}"))
}

/// Guarda una foto que está en memoria como `data:` (la que sale de la cámara o del selector).
pub async fn save_data_url(data_url: &str) -> Result<String, JsValue> {
    let response: Response = JsFuture::from(window().fetch_with_str(data_url)).await?.dyn_into()?;
    let blob: Blob = JsFuture::from(response.blob()?).await?.dyn_into()?;
    save(&blob).await
}

/// Dirección que el navegador puede mostrar en un `<img>`. Las imágenes que no son locales se devuelven igual.
pub async fn display_url(image: &str) -> Option<String> {
    let Some(id) = image.strip_prefix(PREFIX) else { return Some(image.to_string()) };
    if let Some(url) = URLS.with(|urls| urls.borrow().get(image).cloned()) {
        return Some(url);
    }
    let db = open().await.ok()?;
    let value = request(&store(&db, IdbTransactionMode::Readonly).ok()?.get(&JsValue::from_str(id)).ok()?).await.ok()?;
    db.close();
    let url = Url::create_object_url_with_blob(&value.dyn_into::<Blob>().ok()?).ok()?;
    URLS.with(|urls| urls.borrow_mut().insert(image.to_string(), url.clone()));
    Some(url)
}

/// Borra todas las fotos de este dispositivo.
pub async fn delete_all() -> Result<(), JsValue> {
    let db = open().await?;
    request(&store(&db, IdbTransactionMode::Readwrite)?.clear()?).await?;
    db.close();
    Ok(())
}

/// Borra las fotos que ya no usa ninguna ruta (hitos eliminados o ediciones sin guardar).
async fn remove_unused(keep: HashSet<String>) -> Result<(), JsValue> {
    let db = open().await?;
    let keys = request(&store(&db, IdbTransactionMode::Readonly)?.get_all_keys()?).await?;
    for key in js_sys::Array::from(&keys).iter() {
        let Some(id) = key.as_string() else { continue };
        if !keep.contains(&format!("{PREFIX}{id}")) {
            request(&store(&db, IdbTransactionMode::Readwrite)?.delete(&key)?).await?;
        }
    }
    db.close();
    Ok(())
}

/// Al arrancar: pasa a IndexedDB las fotos antiguas guardadas dentro de localStorage y limpia las que sobran.
pub async fn migrate_and_clean(routes: RwSignal<Routes>) {
    let mut current = routes.get_untracked();
    let mut changed = false;
    for step in current.out.iter_mut().chain(current.back.iter_mut()) {
        if step.image.starts_with("data:") {
            match save_data_url(&step.image).await {
                Ok(image) => {
                    step.image = image;
                    changed = true;
                }
                // Si no se puede migrar, la foto sigue donde estaba y se reintenta en el próximo arranque.
                Err(_) => return,
            }
        }
    }
    if changed {
        routes.set(current.clone());
    }
    let keep: HashSet<String> = current.out.iter().chain(current.back.iter()).map(|s| s.image.clone()).collect();
    let _ = remove_unused(keep).await;
}

/// Pide al navegador que no borre los datos de la app cuando falte espacio.
pub fn request_persistence() {
    if let Ok(storage) = js_sys::Reflect::get(&window().navigator(), &"storage".into()) {
        if let Ok(persist) = js_sys::Reflect::get(&storage, &"persist".into()).and_then(|f| f.dyn_into::<js_sys::Function>()) {
            let _ = persist.call0(&storage);
        }
    }
}

/// Estado de una foto en pantalla: `None` mientras carga, `Some(None)` si no se pudo leer.
pub fn display_signal(image: String) -> RwSignal<Option<Option<String>>> {
    let shown = RwSignal::new(None);
    if is_local(&image) {
        leptos::task::spawn_local(async move {
            let _ = shown.try_set(Some(display_url(&image).await));
        });
    } else {
        shown.set(Some(Some(image)));
    }
    shown
}
