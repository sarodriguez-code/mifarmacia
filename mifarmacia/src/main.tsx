import React from 'react'
import ReactDOM from 'react-dom/client'
import App from './App'
import ScreenGallery, { getScreenEntry, StaticScreen } from './ScreenGallery'
import './index.css'

const galleryPath = `${import.meta.env.BASE_URL}pantallas`
const isGallery = window.location.pathname.replace(/\/$/, '') === galleryPath
const entry = isGallery ? getScreenEntry(new URLSearchParams(window.location.search).get('vista')) : undefined

if (isGallery) document.title = entry ? `${entry.name} · MiFarmacia` : 'Galería de pantallas · MiFarmacia'

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {entry ? <StaticScreen entry={entry} /> : isGallery ? <ScreenGallery path={galleryPath} /> : <App />}
  </React.StrictMode>,
)

if ('serviceWorker' in navigator && import.meta.env.PROD) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch(() => {})
  })
}
