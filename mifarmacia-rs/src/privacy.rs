//! Política de privacidad, a pantalla completa sobre la que haya en ese momento.

use leptos::prelude::*;

use crate::config::{PRIVACY_VERSION, RESPONSABLE_CONTACTO, RESPONSABLE_NOMBRE, SUPABASE_REGION};

const H2: &str = "mt-6 mb-2 text-xl font-bold";
const P: &str = "mb-2 text-base leading-[1.5]";
const LI: &str = "mb-1 text-base leading-[1.5]";

#[component]
pub fn PrivacyPolicy(on_close: Callback<()>) -> impl IntoView {
    view! {
        <div role="dialog" aria-modal="true" aria-labelledby="privacy-title" class="fixed inset-0 z-50 overflow-y-auto bg-white text-[#121212]">
            <div class="mx-auto w-full max-w-[640px] px-5 py-6">
                <button
                    type="button"
                    on:click=move |_| on_close.run(())
                    class="min-h-12 cursor-pointer rounded-[14px] border border-[#A3B4A8] bg-white px-4 text-base font-semibold text-[#71be52] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]"
                >
                    "Cerrar"
                </button>
                <h1 id="privacy-title" class="mt-4 text-[2rem] leading-tight font-bold">"Política de privacidad"</h1>
                <p class="mt-1 text-sm text-[#3D4D43]">"Versión " {PRIVACY_VERSION}</p>

                <h2 class=H2>"1. Quién es el responsable"</h2>
                <p class=P>{RESPONSABLE_NOMBRE}</p>
                <p class=P>"Contacto para cualquier cuestión sobre tus datos: " <strong>{RESPONSABLE_CONTACTO}</strong></p>

                <h2 class=H2>"2. Qué hace MiFarmacia"</h2>
                <p class=P>
                    "MiFarmacia ayuda a una persona a ir a la farmacia, volver a casa y pedir ayuda, paso a paso. "
                    "La configura un tutor (familiar o cuidador), que puede gestionar a una o varias personas."
                </p>

                <h2 class=H2>"3. Qué datos se tratan"</h2>
                <ul class="list-disc pl-6">
                    <li class=LI>"De la cuenta: nombre de usuario y contraseña. La contraseña se guarda cifrada y nadie, tampoco el responsable, puede leerla."</li>
                    <li class=LI>"De la persona: nombre, nombre completo, fecha de nacimiento y dirección si se rellenan, y preferencias de uso y accesibilidad (tipo de lectura, tamaño de texto, mano dominante, motricidad fina)."</li>
                    <li class=LI>"Farmacias habituales y contactos de emergencia (nombre, relación y teléfono)."</li>
                    <li class=LI>"Ajustes de seguridad (radio de tolerancia y avisos) y las autorizaciones que se hayan marcado, con su firma y fecha."</li>
                    <li class=LI>"Rutas: descripciones, direcciones e instrucciones de cada hito."</li>
                </ul>
                <p class=P>
                    "Algunos de estos datos pueden revelar información sobre la salud o la discapacidad de la persona. "
                    "Por eso solo se tratan con consentimiento expreso."
                </p>
                <p class=P>
                    <strong>"Las fotos de los hitos no se envían a ningún servidor."</strong>
                    " Se guardan únicamente en el dispositivo de la persona. Si se borra la app o los datos del navegador, se pierden."
                </p>
                <p class=P>"El PIN del modo tutor tampoco se envía: es un bloqueo local de ese dispositivo."</p>

                <h2 class=H2>"4. Para qué y con qué base"</h2>
                <p class=P>
                    "Los datos se usan solo para prestar el servicio: mostrar las rutas, guardar la copia en la nube y permitir que "
                    "los tutores vinculados gestionen a la persona. No se usan para publicidad, no se venden y no se elaboran perfiles."
                </p>
                <p class=P>
                    "La base es tu consentimiento, que das al crear la cuenta (artículo 6.1.a del RGPD y, cuando sean datos de salud, "
                    "artículo 9.2.a). Puedes retirarlo en cualquier momento borrando la cuenta."
                </p>
                <p class=P>
                    "Si creas la cuenta de otra persona, confirmas que cuentas con su autorización o, si no puede darla, con la de su representante legal."
                </p>

                <h2 class=H2>"5. Quién puede ver los datos"</h2>
                <ul class="list-disc pl-6">
                    <li class=LI>"La propia persona y los tutores que ella haya vinculado con un código de un solo uso."</li>
                    <li class=LI>"Cualquier tutor vinculado puede ver y cambiar los datos de la persona, y también borrar su cuenta. La persona puede quitar a un tutor en cualquier momento."</li>
                    <li class=LI>
                        "El proveedor de la base de datos, Supabase, que aloja los datos como encargado del tratamiento. "
                        "Región del proyecto: " {SUPABASE_REGION} "."
                    </li>
                    <li class=LI>
                        "Si se activa la verificación contra cuentas falsas, el servicio Turnstile de Cloudflare se carga al crear la cuenta "
                        "o entrar, y recibe datos técnicos del navegador."
                    </li>
                </ul>

                <h2 class=H2>"6. Cuánto tiempo se guardan"</h2>
                <p class=P>
                    "Mientras exista la cuenta. Al borrarla desde la app, se eliminan de inmediato la cuenta, la ficha y los vínculos, y las fotos y datos del móvil desde el que se borra. "
                    "Los datos guardados en el propio dispositivo los controlas tú: se quitan con «Borrar los datos de este móvil» (en la cuenta) o borrando los datos de la app."
                </p>

                <h2 class=H2>"7. Tus derechos"</h2>
                <p class=P>
                    "Puedes acceder a tus datos, rectificarlos, suprimirlos, limitar u oponerte a su tratamiento y pedir su portabilidad. "
                    "Casi todo se hace desde la propia app: los datos se ven y se editan en el modo tutor, y la cuenta se borra desde "
                    "Cuenta y copia en la nube. Para lo demás, escribe a " {RESPONSABLE_CONTACTO} "."
                </p>
                <p class=P>
                    "Si crees que no se han respetado tus derechos, puedes reclamar ante la Agencia Española de Protección de Datos (aepd.es)."
                </p>

                <h2 class=H2>"8. Almacenamiento en el dispositivo"</h2>
                <p class=P>
                    "La app guarda en el dispositivo la sesión, los ajustes, las rutas y las fotos para funcionar, también sin cobertura. "
                    "No usa cookies de seguimiento ni herramientas de analítica."
                </p>

                <h2 class=H2>"9. Contraseña olvidada"</h2>
                <p class=P>
                    "La cuenta no está ligada a ningún correo, así que no hay un enlace de recuperación. Guarda la contraseña en un sitio seguro."
                </p>
                <ul class="list-disc pl-6">
                    <li class=LI>"En una cuenta de paciente, cualquier tutor vinculado puede restablecer la contraseña desde su cuenta."</li>
                    <li class=LI>"Una cuenta de tutor no se puede recuperar: habría que crear otra y volver a vincular a las personas."</li>
                </ul>

                <h2 class=H2>"10. Cambios"</h2>
                <p class=P>"Si esta política cambia, se publicará una versión nueva con su fecha."</p>

                <button
                    type="button"
                    on:click=move |_| on_close.run(())
                    class="mt-6 mb-4 min-h-14 w-full cursor-pointer rounded-[14px] bg-[#71be52] px-4 text-base font-semibold text-white focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]"
                >
                    "Cerrar"
                </button>
            </div>
        </div>
    }
}
