//! Cliente mínimo de Supabase (usuario y contraseña, y tabla `personas`) sobre `fetch`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, RequestInit, Response};

use crate::config::{PRIVACY_VERSION, SUPABASE_KEY, SUPABASE_URL, USER_DOMAIN};

const SESSION_KEY: &str = "mifarmacia:session";

#[derive(Clone, PartialEq, Debug)]
pub enum Error {
    /// Sin conexión o servidor inalcanzable.
    Offline,
    /// La sesión ya no vale: hay que volver a entrar.
    Auth,
    /// El paciente todavía no tiene su ficha guardada en la nube.
    NoRecord,
    /// El servidor ha respondido con un error; lleva un mensaje listo para mostrar.
    Server(String),
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Error::Offline => "No hay conexión. Se guardará en este dispositivo y se subirá cuando vuelva la cobertura.".into(),
            Error::Auth => "La sesión ha caducado. Vuelve a entrar con tu usuario y contraseña.".into(),
            Error::NoRecord => "Todavía no se han guardado los datos en la nube. Inténtalo de nuevo en unos segundos.".into(),
            Error::Server(text) => text.clone(),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Segundos desde 1970 en los que caduca el token de acceso.
    pub expires_at: f64,
    pub user_id: String,
    pub email: String,
    /// "paciente" o "tutor". Las sesiones guardadas antes de existir esta distinción eran de paciente.
    #[serde(default = "default_kind")]
    pub kind: String,
}

fn default_kind() -> String {
    "paciente".into()
}

impl Session {
    pub fn is_tutor(&self) -> bool {
        self.kind == "tutor"
    }
}

/// Lo que hay guardado en la nube para este tutor.
#[derive(Clone, Debug)]
pub struct Remote {
    pub ajustes: Value,
    pub rutas: Value,
    pub updated_at: String,
}

fn now_secs() -> f64 {
    js_sys::Date::now() / 1000.0
}

fn local_storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

pub fn stored_session() -> Option<Session> {
    let raw = local_storage()?.get_item(SESSION_KEY).ok().flatten()?;
    serde_json::from_str(&raw).ok()
}

fn store_session(session: &Session) {
    if let (Some(storage), Ok(json)) = (local_storage(), serde_json::to_string(session)) {
        let _ = storage.set_item(SESSION_KEY, &json);
    }
}

fn clear_session() {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(SESSION_KEY);
    }
}

async fn request(method: &str, path: &str, token: Option<&str>, body: Option<Value>, prefer: Option<&str>) -> Result<(u16, Value), Error> {
    let headers = Headers::new().map_err(|_| Error::Offline)?;
    let _ = headers.set("apikey", SUPABASE_KEY);
    let _ = headers.set("Content-Type", "application/json");
    if let Some(token) = token {
        let _ = headers.set("Authorization", &format!("Bearer {token}"));
    }
    if let Some(prefer) = prefer {
        let _ = headers.set("Prefer", prefer);
    }
    let init = RequestInit::new();
    init.set_method(method);
    init.set_headers(&headers);
    if let Some(body) = body {
        init.set_body(&JsValue::from_str(&body.to_string()));
    }
    let response = JsFuture::from(window().fetch_with_str_and_init(&format!("{SUPABASE_URL}{path}"), &init))
        .await
        .map_err(|_| Error::Offline)?
        .dyn_into::<Response>()
        .map_err(|_| Error::Offline)?;
    let status = response.status();
    let text = match response.text() {
        Ok(promise) => JsFuture::from(promise).await.ok().and_then(|v| v.as_string()).unwrap_or_default(),
        Err(_) => String::new(),
    };
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
}

/// Nombre de usuario de una sesión (la parte anterior a la arroba del correo interno).
pub fn username_of(session: &Session) -> String {
    session.email.split('@').next().unwrap_or_default().to_string()
}

fn session_from(value: &Value) -> Option<Session> {
    Some(Session {
        access_token: value["access_token"].as_str()?.to_string(),
        refresh_token: value["refresh_token"].as_str()?.to_string(),
        expires_at: now_secs() + value["expires_in"].as_f64().unwrap_or(3600.0),
        user_id: value["user"]["id"].as_str()?.to_string(),
        email: value["user"]["email"].as_str().unwrap_or_default().to_string(),
        kind: match value["user"]["user_metadata"]["tipo"].as_str() {
            Some("tutor") => "tutor".into(),
            _ => default_kind(),
        },
    })
}

/// Un usuario vale con 3 a 30 letras minúsculas, números, punto, guion o guion bajo.
pub fn valid_username(name: &str) -> bool {
    (3..=30).contains(&name.len()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
}

/// Supabase identifica a las personas por un correo. Aquí el tutor elige un usuario y la app
/// lo convierte en una dirección interna que nunca recibe mensajes.
fn email_of(username: &str) -> String {
    format!("{username}@{USER_DOMAIN}")
}

fn auth_error(status: u16, value: &Value) -> Error {
    let code = ["error_code", "code"].iter().find_map(|k| value[*k].as_str()).unwrap_or("");
    let text = match code {
        "invalid_credentials" => "Usuario o contraseña incorrectos.",
        "user_already_exists" | "email_exists" => "Ese nombre de usuario ya está en uso. Elige otro.",
        "captcha_failed" => "No se pudo comprobar que eres una persona. Vuelve a intentarlo.",
        "weak_password" => "La contraseña es demasiado débil. Usa al menos 8 caracteres con letras y números.",
        "signup_disabled" => "Ahora mismo no se pueden crear cuentas nuevas.",
        _ if status == 429 || code.contains("rate_limit") => "Demasiados intentos seguidos. Espera unos minutos y vuelve a probar.",
        _ => "No se pudo completar. Revisa los datos e inténtalo de nuevo.",
    };
    Error::Server(text.into())
}

/// Si hay verificación activa, el token viaja en el cuerpo de la petición.
fn add_captcha(body: &mut Value, token: Option<String>) {
    if let Some(token) = token {
        body["gotrue_meta_security"] = json!({ "captcha_token": token });
    }
}

/// Crea una cuenta nueva y deja la sesión iniciada.
pub async fn sign_up(username: &str, password: &str, tutor: bool, captcha: Option<String>) -> Result<Session, Error> {
    let kind = if tutor { "tutor" } else { "paciente" };
    // Se deja constancia de qué versión de la política se aceptó y cuándo.
    let accepted_at = js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default();
    let mut body = json!({
        "email": email_of(username),
        "password": password,
        "data": { "tipo": kind, "privacidad": PRIVACY_VERSION, "privacidad_fecha": accepted_at },
    });
    add_captcha(&mut body, captcha);
    let (status, value) = request("POST", "/auth/v1/signup", None, Some(body), None).await?;
    if !(200..300).contains(&status) {
        return Err(auth_error(status, &value));
    }
    let session = session_from(&value)
        .ok_or_else(|| Error::Server("El servidor todavía pide confirmar el correo: hay que desactivarlo en Supabase (Authentication → Sign In / Providers → Email).".into()))?;
    store_session(&session);
    Ok(session)
}

/// Entra con una cuenta existente.
pub async fn sign_in(username: &str, password: &str, captcha: Option<String>) -> Result<Session, Error> {
    let mut body = json!({ "email": email_of(username), "password": password });
    add_captcha(&mut body, captcha);
    let (status, value) = request("POST", "/auth/v1/token?grant_type=password", None, Some(body), None).await?;
    if !(200..300).contains(&status) {
        return Err(auth_error(status, &value));
    }
    let session = session_from(&value).ok_or_else(|| Error::Server("Respuesta inesperada del servidor.".into()))?;
    store_session(&session);
    Ok(session)
}

/// Devuelve una sesión con el token en vigor, renovándolo si está a punto de caducar.
pub async fn ensure_session() -> Result<Session, Error> {
    let session = stored_session().ok_or(Error::Auth)?;
    if session.expires_at - now_secs() > 60.0 {
        return Ok(session);
    }
    let body = json!({ "refresh_token": session.refresh_token });
    let (status, value) = request("POST", "/auth/v1/token?grant_type=refresh_token", None, Some(body), None).await?;
    if status == 400 || status == 401 || status == 403 {
        clear_session();
        return Err(Error::Auth);
    }
    if !(200..300).contains(&status) {
        return Err(Error::Server("No se pudo renovar la sesión.".into()));
    }
    let renewed = session_from(&value).ok_or(Error::Auth)?;
    store_session(&renewed);
    Ok(renewed)
}

/// Cierra la sesión en este dispositivo (y en el servidor, si hay conexión).
pub async fn sign_out() {
    if let Some(session) = stored_session() {
        let _ = request("POST", "/auth/v1/logout", Some(&session.access_token), None, None).await;
    }
    clear_session();
}

pub async fn pull(session: &Session) -> Result<Option<Remote>, Error> {
    let path = format!("/rest/v1/personas?select=ajustes,rutas,updated_at&usuario_id=eq.{}&limit=1", session.user_id);
    let (status, value) = request("GET", &path, Some(&session.access_token), None, None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if !(200..300).contains(&status) {
        return Err(Error::Server("No se pudieron leer los datos de la nube.".into()));
    }
    Ok(value.as_array().and_then(|rows| rows.first()).map(|row| Remote {
        ajustes: row["ajustes"].clone(),
        rutas: row["rutas"].clone(),
        updated_at: row["updated_at"].as_str().unwrap_or_default().to_string(),
    }))
}

/// Sube los datos (crea la fila la primera vez) y devuelve la fecha que les ha puesto el servidor.
pub async fn push(session: &Session, ajustes: &Value, rutas: &Value) -> Result<String, Error> {
    let body = json!({ "usuario_id": session.user_id, "ajustes": ajustes, "rutas": rutas });
    let (status, value) = request(
        "POST",
        "/rest/v1/personas?on_conflict=usuario_id",
        Some(&session.access_token),
        Some(body),
        Some("resolution=merge-duplicates,return=representation"),
    )
    .await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if !(200..300).contains(&status) {
        return Err(Error::Server("No se pudieron guardar los datos en la nube.".into()));
    }
    value
        .as_array()
        .and_then(|rows| rows.first())
        .and_then(|row| row["updated_at"].as_str())
        .map(str::to_string)
        .ok_or_else(|| Error::Server("Respuesta inesperada del servidor.".into()))
}

/// Borra la cuenta y todos sus datos en la nube.
pub async fn delete_account(session: &Session) -> Result<(), Error> {
    let (status, _) = request("POST", "/rest/v1/rpc/borrar_mi_cuenta", Some(&session.access_token), Some(json!({})), None).await?;
    if (200..300).contains(&status) {
        clear_session();
        Ok(())
    } else if status == 401 {
        Err(Error::Auth)
    } else {
        Err(Error::Server("No se pudo borrar la cuenta. Inténtalo de nuevo.".into()))
    }
}

/// Un tutor vinculado a este paciente.
#[derive(Clone, PartialEq, Debug)]
pub struct Linked {
    pub id: String,
    pub username: String,
}

/// Genera un código de un solo uso (10 caracteres, válido 15 minutos) para vincular a un tutor.
pub async fn generate_code(session: &Session) -> Result<String, Error> {
    let (status, value) = request("POST", "/rest/v1/rpc/generar_codigo_vinculo", Some(&session.access_token), Some(json!({})), None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if value["message"].as_str() == Some("sin_ficha") {
        return Err(Error::NoRecord);
    }
    match (status, value.as_str()) {
        (200..=299, Some(code)) => Ok(code.to_string()),
        _ => Err(Error::Server("No se pudo generar el código. Inténtalo de nuevo.".into())),
    }
}

pub async fn tutors(session: &Session) -> Result<Vec<Linked>, Error> {
    let (status, value) = request("POST", "/rest/v1/rpc/mis_tutores", Some(&session.access_token), Some(json!({})), None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    let rows = value.as_array().ok_or_else(|| Error::Server("No se pudo leer la lista de tutores.".into()))?;
    Ok(rows
        .iter()
        .map(|row| Linked {
            id: row["tutor_id"].as_str().unwrap_or_default().to_string(),
            username: row["usuario"].as_str().unwrap_or_default().to_string(),
        })
        .collect())
}

/// El paciente quita a un tutor: deja de poder ver y editar sus datos.
pub async fn remove_tutor(session: &Session, tutor_id: &str) -> Result<(), Error> {
    let path = format!("/rest/v1/vinculos?tutor_id=eq.{tutor_id}");
    let (status, _) = request("DELETE", &path, Some(&session.access_token), None, None).await?;
    match status {
        200..=299 => Ok(()),
        401 => Err(Error::Auth),
        _ => Err(Error::Server("No se pudo quitar al tutor. Inténtalo de nuevo.".into())),
    }
}

/// Un paciente al que gestiona este tutor.
#[derive(Clone, PartialEq, Debug)]
pub struct Person {
    pub id: String,
    pub username: String,
    pub name: String,
}

pub async fn people(session: &Session) -> Result<Vec<Person>, Error> {
    let (status, value) = request("POST", "/rest/v1/rpc/mis_personas", Some(&session.access_token), Some(json!({})), None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    let rows = value.as_array().ok_or_else(|| Error::Server("No se pudo leer la lista de personas.".into()))?;
    Ok(rows
        .iter()
        .map(|row| Person {
            id: row["persona_id"].as_str().unwrap_or_default().to_string(),
            username: row["usuario"].as_str().unwrap_or_default().to_string(),
            name: row["nombre"].as_str().unwrap_or_default().to_string(),
        })
        .collect())
}

/// Canjea el código que ha dado el paciente y queda vinculado a él.
pub async fn redeem_code(session: &Session, code: &str) -> Result<(), Error> {
    let (status, value) = request("POST", "/rest/v1/rpc/canjear_codigo", Some(&session.access_token), Some(json!({ "p_codigo": code })), None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if value["ok"].as_bool() == Some(true) {
        return Ok(());
    }
    let text = match value["error"].as_str() {
        Some("codigo_invalido") => "El código no es correcto o ha caducado. Pide uno nuevo al paciente.",
        Some("demasiados_intentos") => "Demasiados códigos erróneos seguidos. Espera unos minutos y vuelve a probar.",
        Some("es_tu_cuenta") => "Ese código es de tu propia cuenta. Debe darte el código otra persona.",
        _ => "No se pudo vincular. Inténtalo de nuevo.",
    };
    Err(Error::Server(text.into()))
}

/// Lee los datos de un paciente que gestiona este tutor.
pub async fn pull_person(session: &Session, id: &str) -> Result<Option<Remote>, Error> {
    let path = format!("/rest/v1/personas?select=ajustes,rutas,updated_at&id=eq.{id}&limit=1");
    let (status, value) = request("GET", &path, Some(&session.access_token), None, None).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if !(200..300).contains(&status) {
        return Err(Error::Server("No se pudieron leer los datos de la persona.".into()));
    }
    Ok(value.as_array().and_then(|rows| rows.first()).map(|row| Remote {
        ajustes: row["ajustes"].clone(),
        rutas: row["rutas"].clone(),
        updated_at: row["updated_at"].as_str().unwrap_or_default().to_string(),
    }))
}

pub enum PersonSave {
    /// Guardado; lleva la nueva fecha del servidor.
    Saved(String),
    /// Alguien (normalmente el propio paciente) cambió los datos mientras se editaban, o ya no hay acceso.
    Changed,
}

/// Guarda los cambios de un tutor. Solo se aplica si nadie más ha tocado la ficha desde que se leyó.
pub async fn push_person(session: &Session, id: &str, read_at: &str, ajustes: &Value, rutas: &Value) -> Result<PersonSave, Error> {
    let path = format!("/rest/v1/personas?id=eq.{id}&updated_at=eq.{}", read_at.replace('+', "%2B"));
    let body = json!({ "ajustes": ajustes, "rutas": rutas });
    let (status, value) = request("PATCH", &path, Some(&session.access_token), Some(body), Some("return=representation")).await?;
    if status == 401 {
        return Err(Error::Auth);
    }
    if !(200..300).contains(&status) {
        return Err(Error::Server("No se pudieron guardar los cambios.".into()));
    }
    Ok(match value.as_array().and_then(|rows| rows.first()).and_then(|row| row["updated_at"].as_str()) {
        Some(at) => PersonSave::Saved(at.to_string()),
        None => PersonSave::Changed,
    })
}

/// El tutor deja de gestionar a este paciente (el paciente y sus datos no se tocan).
pub async fn leave_person(session: &Session, id: &str) -> Result<(), Error> {
    let path = format!("/rest/v1/vinculos?persona_id=eq.{id}&tutor_id=eq.{}", session.user_id);
    let (status, _) = request("DELETE", &path, Some(&session.access_token), None, None).await?;
    match status {
        200..=299 => Ok(()),
        401 => Err(Error::Auth),
        _ => Err(Error::Server("No se pudo dejar de gestionar a la persona.".into())),
    }
}

/// Borra la cuenta del paciente y todos sus datos.
pub async fn delete_person_account(session: &Session, id: &str) -> Result<(), Error> {
    let (status, _) = request("POST", "/rest/v1/rpc/borrar_cuenta_persona", Some(&session.access_token), Some(json!({ "p_persona": id })), None).await?;
    match status {
        200..=299 => Ok(()),
        401 => Err(Error::Auth),
        _ => Err(Error::Server("No se pudo borrar la cuenta de la persona.".into())),
    }
}

/// Un tutor vinculado restablece la contraseña de la cuenta del paciente (función de servidor).
pub async fn reset_password(session: &Session, person_id: &str, password: &str) -> Result<(), Error> {
    let body = json!({ "persona_id": person_id, "password": password });
    let (status, value) = request("POST", "/functions/v1/restablecer-password", Some(&session.access_token), Some(body), None).await?;
    let text = match status {
        200..=299 => return Ok(()),
        400 if value["error"].as_str().map_or(false, |e| e.starts_with("password")) => {
            "La contraseña debe tener entre 8 y 72 caracteres y no ser demasiado fácil."
        }
        401 => "No se pudo comprobar tu sesión. Cierra sesión, vuelve a entrar e inténtalo de nuevo.",
        403 => "No tienes permiso: ya no eres tutor de esta persona.",
        404 => "El servidor todavía no tiene activada la función para restablecer contraseñas.",
        _ => "No se pudo cambiar la contraseña. Inténtalo de nuevo.",
    };
    Err(Error::Server(text.into()))
}
