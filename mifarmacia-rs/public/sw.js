// Service worker de MiFarmacia: permite abrir la app sin cobertura.
// Al instalarse descarga la página, el wasm, el JS, el CSS y las fuentes, cuyos nombres
// llevan un hash que cambia en cada compilación, así que se leen de la propia página.
const CACHE = 'mifarmacia-rs-v2'
const STATIC = [
  '/manifest.webmanifest',
  '/favicon.png',
  '/icon-192.png',
  '/icon-512.png',
  '/icon-512-maskable.png',
  '/hito-panaderia.webp',
  '/hito-derecha.webp',
  '/hito-izquierda.webp',
]
const ASSET = /["'(](\/[^"'()\s]+\.(?:js|wasm|css|woff2|png|webp))["')]/g

function assetUrls(text) {
  return [...text.matchAll(ASSET)].map((match) => match[1])
}

async function precache() {
  const cache = await caches.open(CACHE)
  const page = await fetch('/', { cache: 'reload' })
  const html = await page.clone().text()
  await cache.put('/', page)

  const urls = new Set([...STATIC, ...assetUrls(html)])
  for (const url of [...urls].filter((url) => url.endsWith('.css'))) {
    const css = await (await fetch(url)).text()
    // Las fuentes se declaran dentro del CSS con rutas absolutas.
    for (const font of assetUrls(css)) urls.add(font)
  }
  await Promise.all([...urls].map((url) => cache.add(url).catch(() => {})))
}

self.addEventListener('install', (event) => {
  event.waitUntil(precache())
  self.skipWaiting()
})

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key)))),
  )
  self.clients.claim()
})

self.addEventListener('fetch', (event) => {
  const { request } = event
  if (request.method !== 'GET' || !request.url.startsWith(self.location.origin)) return

  // Páginas: primero la red (para tener la última versión) y, si no hay cobertura, la copia guardada.
  if (request.mode === 'navigate') {
    event.respondWith(
      fetch(request)
        .then((response) => {
          const copy = response.clone()
          caches.open(CACHE).then((cache) => cache.put('/', copy))
          return response
        })
        .catch(() => caches.match('/')),
    )
    return
  }

  // Resto de archivos (wasm, JS, CSS, fuentes, fotos): primero la copia guardada.
  event.respondWith(
    caches.match(request).then(
      (cached) =>
        cached ||
        fetch(request).then((response) => {
          if (response.ok) {
            const copy = response.clone()
            caches.open(CACHE).then((cache) => cache.put(request, copy))
          }
          return response
        }),
    ),
  )
})
