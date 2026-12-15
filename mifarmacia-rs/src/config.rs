//! Datos públicos del proyecto de Supabase.
//!
//! La clave "publishable" está pensada para ir dentro de la app: no da acceso por sí sola.
//! Quien protege los datos son las reglas de acceso por fila definidas en `supabase/schema.sql`.
//! Nunca se debe poner aquí la clave "secret" ni "service_role".

pub const SUPABASE_URL: &str = "https://yfpgsjsjpybajmwuptjw.supabase.co";
pub const SUPABASE_KEY: &str = "sb_publishable_djK20SwJaxYHSbvvoxaXxQ_X086K9wV";

/// Dominio interno con el que se forma el correo de cada usuario. No recibe correo: no se envía ninguno.
pub const USER_DOMAIN: &str = "usuarios.mifarmacia.app";

/// Versión de la política de privacidad que se acepta al crear la cuenta (fecha de la última revisión).
pub const PRIVACY_VERSION: &str = "2026-12-15";

/// Datos del responsable del tratamiento que aparecen en la política de privacidad.
/// SON DATOS DE EJEMPLO: hay que sustituirlos por los reales antes de abrir la app a usuarios.
pub const RESPONSABLE_NOMBRE: &str = "Asociación MiFarmacia (datos de ejemplo), Calle del Olmo 12, 28000 Madrid";
pub const RESPONSABLE_CONTACTO: &str = "privacidad@mifarmacia.example";
pub const SUPABASE_REGION: &str = "Unión Europea (dato de ejemplo)";

/// Clave de sitio (pública) de Cloudflare Turnstile. Vacía = sin verificación.
/// Si se rellena, hay que activar también el CAPTCHA en Supabase (Authentication → Attack Protection)
/// con la clave secreta de Turnstile, que se guarda solo allí.
pub const TURNSTILE_SITE_KEY: &str = "";
