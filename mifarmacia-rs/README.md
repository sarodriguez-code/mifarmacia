# MiFarmacia (Rust)

App web instalable (PWA) para ir a la farmacia, volver a casa y pedir ayuda, paso a paso.
Reescritura en Rust con [Leptos](https://leptos.dev) (CSR, compilada a WebAssembly) y Tailwind.
Mantiene las mismas claves y formato de `localStorage` que la versión de React, así que los datos guardados se conservan.

## Requisitos (una vez)

    rustup target add wasm32-unknown-unknown
    cargo install trunk --locked

La primera compilación descarga solas las herramientas que Trunk necesita (wasm-bindgen, wasm-opt y Tailwind).

## Desarrollo

    trunk serve

Abre http://localhost:5173. En desarrollo no se registra el service worker.

## Publicar

    trunk build --release

La carpeta `dist` se puede subir tal cual a Netlify, Vercel, Cloudflare Pages o GitHub Pages (debe servirse en la raíz del dominio y con HTTPS).
Con la web abierta en el móvil: menú del navegador → "Instalar app" / "Añadir a pantalla de inicio".

## Cómo funciona lo offline

`public/sw.js` se instala al abrir la app por primera vez. Lee de la propia página los nombres (con hash) del wasm, JS, CSS y
fuentes, y los guarda junto con las fotos de ejemplo. Después la app abre sin cobertura. Al publicar una versión nueva,
cambia `CACHE` en `sw.js` para que los móviles descarten la copia anterior.

## Estructura

- `src/model.rs`: datos (ajustes, rutas, hitos) y su formato JSON.
- `src/storage.rs`: estado que se guarda solo en `localStorage`.
- `src/app.rs`: inicio y navegación entre pantallas.
- `src/route.rs`: ruta guiada. `src/sos.rs`: pedir ayuda (botón de mantener pulsado).
- `src/tutor/`: modo tutor (PIN, formularios, farmacias, editor de rutas con cámara).

PIN del tutor por defecto: 1234.
