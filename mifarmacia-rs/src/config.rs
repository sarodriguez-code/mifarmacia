//! Datos públicos del proyecto de Supabase.
//!
//! La clave "publishable" está pensada para ir dentro de la app: no da acceso por sí sola.
//! Quien protege los datos son las reglas de acceso por fila definidas en `supabase/schema.sql`.
//! Nunca se debe poner aquí la clave "secret" ni "service_role".

pub const SUPABASE_URL: &str = "https://yfpgsjsjpybajmwuptjw.supabase.co";
pub const SUPABASE_KEY: &str = "sb_publishable_djK20SwJaxYHSbvvoxaXxQ_X086K9wV";

/// Dominio interno con el que se forma el correo de cada usuario. No recibe correo: no se envía ninguno.
pub const USER_DOMAIN: &str = "usuarios.mifarmacia.app";
