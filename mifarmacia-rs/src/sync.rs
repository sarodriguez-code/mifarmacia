//! Copia de los ajustes y las rutas en la nube.
//!
//! La app sigue funcionando sin cuenta y sin conexión: lo local manda y la nube es una copia.
//! No se suben las fotos ni el PIN.
//!
//! Para saber si hay cambios sin subir se guarda un resumen (hash) de lo último sincronizado
//! junto con la fecha que le puso el servidor. Si alguien cambió la nube desde otro dispositivo
//! y aquí también hay cambios, se pregunta qué copia conservar.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::Value;

use crate::cloud::{self, Error, Remote, Session};
use crate::model::{Routes, Settings};
use crate::storage::{ROUTES_KEY, SETTINGS_KEY};

const SYNCED_AT: &str = "mifarmacia:synced_at";
const SYNCED_HASH: &str = "mifarmacia:synced_hash";
const NOTICE_KEY: &str = "mifarmacia:aviso";

#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    Idle,
    Syncing,
    Synced,
    /// La nube y este dispositivo tienen datos distintos y hay que elegir cuál conservar.
    Conflict,
    Failed(String),
}

#[derive(Clone, Copy)]
pub struct Cloud {
    /// Nombre de usuario con la sesión iniciada.
    pub username: RwSignal<Option<String>>,
    /// La cuenta es de tutor: no tiene ficha propia y no sincroniza los datos de este móvil.
    pub tutor: RwSignal<bool>,
    pub status: RwSignal<Status>,
    settings: RwSignal<Settings>,
    routes: RwSignal<Routes>,
    generation: StoredValue<u32>,
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

fn forget_markers() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(SYNCED_AT);
        let _ = storage.remove_item(SYNCED_HASH);
    }
}

/// Resumen de los datos que trae la app antes de que nadie los cambie.
fn untouched_digest() -> String {
    let (ajustes, rutas) = payload_of(&Settings::default(), &Routes::default());
    digest(&ajustes, &rutas)
}

/// Ajustes sin el PIN y rutas, tal como se guardan en la nube.
pub fn payload_of(settings: &Settings, routes: &Routes) -> (Value, Value) {
    let mut settings = settings.clone();
    settings.safety.pin.clear();
    (serde_json::to_value(settings).unwrap_or(Value::Null), serde_json::to_value(routes).unwrap_or(Value::Null))
}

/// Resumen estable (FNV-1a) para comparar datos sin guardarlos dos veces.
pub fn digest(ajustes: &Value, rutas: &Value) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in format!("{ajustes}|{rutas}").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

impl Cloud {
    pub fn new(settings: RwSignal<Settings>, routes: RwSignal<Routes>) -> Self {
        let cloud = Self {
            username: RwSignal::new(cloud::stored_session().map(|s| cloud::username_of(&s))),
            tutor: RwSignal::new(cloud::stored_session().map(|s| s.is_tutor()).unwrap_or(false)),
            status: RwSignal::new(Status::Idle),
            settings,
            routes,
            generation: StoredValue::new(0),
        };

        // Cada cambio local se sube pasado un momento, para no enviar una petición por cada tecla.
        Effect::new(move |previous: Option<()>| {
            settings.track();
            routes.track();
            if previous.is_none() || cloud.username.get_untracked().is_none() || cloud.tutor.get_untracked() {
                return;
            }
            let generation = cloud.generation.get_value() + 1;
            cloud.generation.set_value(generation);
            set_timeout(
                move || {
                    if cloud.generation.get_value() == generation && cloud.is_dirty() && cloud.status.get_untracked() != Status::Conflict {
                        cloud.sync();
                    }
                },
                Duration::from_millis(1500),
            );
        });

        // Al volver la cobertura se suben los cambios pendientes.
        window_event_listener_untyped("online", move |_| {
            if cloud.username.get_untracked().is_some() && !cloud.tutor.get_untracked() {
                cloud.sync();
            }
        });

        // Al volver a la app se recogen los cambios que haya hecho un tutor desde otro móvil.
        window_event_listener_untyped("visibilitychange", move |_| {
            let visible = document().visibility_state() == web_sys::VisibilityState::Visible;
            if visible && cloud.username.get_untracked().is_some() && !cloud.tutor.get_untracked() {
                cloud.sync();
            }
        });

        if cloud.username.get_untracked().is_some() && !cloud.tutor.get_untracked() {
            cloud.sync();
        }
        cloud
    }

    fn payload(&self) -> (Value, Value) {
        payload_of(&self.settings.get_untracked(), &self.routes.get_untracked())
    }

    fn is_dirty(&self) -> bool {
        let (ajustes, rutas) = self.payload();
        read(SYNCED_HASH).as_deref() != Some(digest(&ajustes, &rutas).as_str())
    }

    pub fn sync(self) {
        if self.status.get_untracked() == Status::Syncing {
            return;
        }
        self.status.set(Status::Syncing);
        spawn_local(async move {
            let result = self.run().await;
            self.finish(result);
        });
    }

    fn finish(self, result: Result<Status, Error>) {
        match result {
            Ok(status) => self.status.set(status),
            Err(Error::Auth) => {
                self.username.set(None);
                self.tutor.set(false);
                forget_markers();
                self.status.set(Status::Failed(Error::Auth.message()));
            }
            Err(error) => self.status.set(Status::Failed(error.message())),
        }
    }

    async fn run(self) -> Result<Status, Error> {
        let session = cloud::ensure_session().await?;
        let Some(remote) = cloud::pull(&session).await? else {
            return self.upload(&session).await;
        };
        let (ajustes, rutas) = self.payload();
        let local_hash = digest(&ajustes, &rutas);
        let remote_hash = digest(&remote_settings_value(&remote), &remote_routes_value(&remote));
        if local_hash == remote_hash {
            self.mark_synced(&remote.updated_at, &local_hash);
            return Ok(Status::Synced);
        }
        match read(SYNCED_AT) {
            // Móvil sin nada propio (recién instalado o borrado): se recogen los datos de la nube.
            None if local_hash == untouched_digest() => {
                self.apply(&remote);
                Ok(Status::Synced)
            }
            // Primera vez en este dispositivo y los dos lados tienen datos distintos.
            None => Ok(Status::Conflict),
            Some(at) if at == remote.updated_at => {
                if self.is_dirty() {
                    self.upload(&session).await
                } else {
                    Ok(Status::Synced)
                }
            }
            // Cambió en la nube desde otro dispositivo.
            Some(_) if !self.is_dirty() => {
                self.apply(&remote);
                Ok(Status::Synced)
            }
            Some(_) => Ok(Status::Conflict),
        }
    }

    fn mark_synced(&self, updated_at: &str, hash: &str) {
        write(SYNCED_AT, updated_at);
        write(SYNCED_HASH, hash);
    }

    /// Sube ya los datos de este móvil (crea la ficha si aún no existe).
    pub async fn upload_now(self) -> Result<(), Error> {
        let session = cloud::ensure_session().await?;
        self.upload(&session).await.map(|_| ())
    }

    async fn upload(&self, session: &Session) -> Result<Status, Error> {
        let (ajustes, rutas) = self.payload();
        let updated_at = cloud::push(session, &ajustes, &rutas).await?;
        self.mark_synced(&updated_at, &digest(&ajustes, &rutas));
        Ok(Status::Synced)
    }

    /// Sustituye lo local por lo de la nube, conservando el PIN de este dispositivo.
    fn apply(&self, remote: &Remote) {
        let hash = digest(&remote_settings_value(remote), &remote_routes_value(remote));
        self.mark_synced(&remote.updated_at, &hash);
        let mut next: Settings = serde_json::from_value(remote.ajustes.clone()).unwrap_or_default();
        next.safety.pin = self.settings.get_untracked().safety.pin;
        let routes: Routes = serde_json::from_value(remote.rutas.clone()).unwrap_or_default();
        self.settings.set(next);
        self.routes.set(routes);
    }

    /// Resuelve un conflicto quedándose con lo de este dispositivo.
    pub fn keep_local(self) {
        self.status.set(Status::Syncing);
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                self.upload(&session).await
            }
            .await;
            self.finish(result);
        });
    }

    /// Resuelve un conflicto quedándose con lo de la nube.
    pub fn keep_remote(self) {
        self.status.set(Status::Syncing);
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                match cloud::pull(&session).await? {
                    Some(remote) => {
                        self.apply(&remote);
                        Ok(Status::Synced)
                    }
                    None => self.upload(&session).await,
                }
            }
            .await;
            self.finish(result);
        });
    }

    /// Llamar justo después de iniciar sesión.
    pub fn signed_in(self, username: String, tutor: bool) {
        forget_markers();
        self.tutor.set(tutor);
        self.username.set(Some(username));
        if !tutor {
            self.sync();
        }
    }

    /// El servidor ya no acepta la sesión: se vuelve a la pantalla de entrada.
    pub fn session_expired(self) {
        self.finish(Err(Error::Auth));
    }

    pub fn sign_out(self) {
        spawn_local(async move {
            cloud::sign_out().await;
            forget_markers();
            self.username.set(None);
            self.tutor.set(false);
            self.status.set(Status::Idle);
        });
    }

    /// Borra de este dispositivo las fotos, las rutas, los ajustes y la sesión, sin tocar la cuenta.
    /// Sin `force`, solo sigue si antes se ha podido guardar todo en la nube.
    pub fn wipe_device(self, force: bool, on_fail: impl FnOnce(String) + 'static) {
        spawn_local(async move {
            if !force {
                match self.run().await {
                    Ok(Status::Synced) => {}
                    Ok(status) => {
                        self.status.set(status);
                        return on_fail("Hay datos distintos en la nube y en este móvil.".into());
                    }
                    Err(error) => return on_fail(error.message()),
                }
            }
            if crate::photos::delete_all().await.is_err() {
                return on_fail("No se han podido borrar las fotos. No se ha borrado nada.".into());
            }
            cloud::sign_out().await;
            forget_device();
        });
    }

    /// Borra la cuenta y, si el servidor lo confirma, todo lo que quede de ella en este dispositivo.
    pub fn delete_account(self, on_fail: impl FnOnce(Error) + 'static) {
        spawn_local(async move {
            let result = async {
                let session = cloud::ensure_session().await?;
                cloud::delete_account(&session).await
            }
            .await;
            match result {
                Ok(()) => {
                    // La cuenta ya no existe: se limpia el resto aunque las fotos fallen, y se avisa.
                    let notice = if crate::photos::delete_all().await.is_ok() {
                        "Cuenta borrada, junto con las fotos y los datos de este móvil."
                    } else {
                        "Cuenta borrada, pero no se han podido borrar las fotos. Borra los datos de la app en el móvil."
                    };
                    if let Ok(Some(session)) = window().session_storage() {
                        let _ = session.set_item(NOTICE_KEY, notice);
                    }
                    forget_device();
                }
                Err(error) => on_fail(error),
            }
        });
    }
}

/// Aviso que dejó la pantalla anterior antes de recargar. Solo se muestra una vez.
pub fn take_notice() -> Option<String> {
    let session = window().session_storage().ok().flatten()?;
    let notice = session.get_item(NOTICE_KEY).ok().flatten()?;
    let _ = session.remove_item(NOTICE_KEY);
    Some(notice)
}

/// Quita las rutas y los ajustes de este dispositivo y recarga para descartar lo que haya en memoria.
fn forget_device() {
    forget_markers();
    if let Some(storage) = storage() {
        let _ = storage.remove_item(SETTINGS_KEY);
        let _ = storage.remove_item(ROUTES_KEY);
    }
    let _ = window().location().reload();
}

/// Las rutas de la nube pasadas por el modelo, igual que las locales, para poder comparar.
fn remote_routes_value(remote: &Remote) -> Value {
    let routes: Routes = serde_json::from_value(remote.rutas.clone()).unwrap_or_default();
    serde_json::to_value(routes).unwrap_or(Value::Null)
}

/// Los ajustes de la nube se guardan sin PIN; se normalizan igual que los locales para poder comparar.
fn remote_settings_value(remote: &Remote) -> Value {
    let mut settings: Settings = serde_json::from_value(remote.ajustes.clone()).unwrap_or_default();
    settings.safety.pin.clear();
    serde_json::to_value(settings).unwrap_or(Value::Null)
}
