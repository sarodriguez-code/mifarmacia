# MiFarmacia

App web instalable (PWA) para ir a la farmacia, volver a casa y pedir ayuda, paso a paso.
React + Vite + Tailwind. Diseño original de Figma Make.

## Arrancar

    npm install
    npm run dev

Abre la dirección que aparece (normalmente http://localhost:5173).
Galería de todas las pantallas: http://localhost:5173/pantallas

## Probar en el móvil

Con `npm run dev` la terminal también muestra una dirección "Network" (por ejemplo http://192.168.1.20:5173).
Ábrela en el móvil conectado a la misma wifi.
Nota: la cámara y la instalación como app solo funcionan en HTTPS o en localhost, así que para probarlas
en el móvil hay que publicar la app (ver abajo).

## Publicar (necesario para instalarla en el móvil)

    npm run build

La carpeta `dist` se puede subir tal cual a Netlify, Vercel, Cloudflare Pages o GitHub Pages.
Con la web abierta en el móvil: menú del navegador → "Instalar app" / "Añadir a pantalla de inicio".

## Qué guarda

Ajustes del tutor, farmacias, contactos, rutas y fotos se guardan en el propio móvil (localStorage).
Funcionan sin cobertura una vez abierta la app una vez con internet.
PIN del tutor por defecto: 1234 (cámbialo en Modo Tutor → Seguridad).

## Qué NO hace todavía

- GPS: no avanza solo al llegar al hito (hay que pulsar "Ya estoy aquí").
- Aviso al tutor: el SOS abre el marcador del móvil (tel:), no envía SMS ni ubicación sola.
- Voz y vibración: no hay locución ni háptica todavía.
- Datos en el móvil de la persona: no hay panel web para el tutor desde otro móvil.
Para eso hace falta ampliar la app (geolocalización, voz, backend) o pasar a app nativa.
