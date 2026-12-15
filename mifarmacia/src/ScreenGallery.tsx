import { useLayoutEffect, useRef, useState } from 'react'
import App from './App'
import type { RouteKey, TutorPreview } from './TutorSettings'

type Preview =
  | { kind: 'home'; dialog?: boolean }
  | { kind: 'route'; index: number; route?: RouteKey }
  | { kind: 'sos'; screen: 'hold' | 'calm' | 'card'; progress?: number }
  | ({ kind: 'tutor' } & TutorPreview)

export type { Preview }

type Entry = { id: string; name: string; preview: Preview }

const groups: { title: string; color: string; entries: Entry[] }[] = [
  {
    title: 'Inicio',
    color: 'bg-[#E8F5E9] text-[#71be52]',
    entries: [
      { id: 'inicio', name: 'Pantalla de inicio', preview: { kind: 'home' } },
      { id: 'volver-casa', name: 'Volver a casa', preview: { kind: 'home', dialog: true } },
    ],
  },
  {
    title: 'Navegación guiada',
    color: 'bg-[#E8F5E9] text-[#71be52]',
    entries: [
      { id: 'recto', name: 'Caminar recto', preview: { kind: 'route', index: 0 } },
      { id: 'derecha', name: 'Girar a la derecha', preview: { kind: 'route', index: 1 } },
      { id: 'izquierda', name: 'Girar a la izquierda', preview: { kind: 'route', index: 2 } },
      { id: 'llegada', name: 'Llegada a la farmacia', preview: { kind: 'route', index: 3 } },
      { id: 'llegada-casa', name: 'Llegada a casa', preview: { kind: 'route', index: 1, route: 'back' } },
    ],
  },
  {
    title: 'Pedir ayuda',
    color: 'bg-[#FFEBEE] text-[#B71C1C]',
    entries: [
      { id: 'sos-activacion', name: 'Activación protegida', preview: { kind: 'sos', screen: 'hold' } },
      { id: 'sos-progreso', name: 'Activación al 60 %', preview: { kind: 'sos', screen: 'hold', progress: 60 } },
      { id: 'sos-calma', name: 'Pantalla de calma', preview: { kind: 'sos', screen: 'calm' } },
      { id: 'sos-rescate', name: 'Tarjeta de rescate', preview: { kind: 'sos', screen: 'card' } },
    ],
  },
  {
    title: 'Modo tutor',
    color: 'bg-[#E3F2FD] text-[#0D47A1]',
    entries: [
      { id: 'tutor-pin', name: 'Acceso con PIN', preview: { kind: 'tutor', page: 'pin' } },
      { id: 'tutor-ajustes', name: 'Configuración', preview: { kind: 'tutor', page: 'settings' } },
      { id: 'tutor-casa', name: 'Perfil de la persona', preview: { kind: 'tutor', page: 'profile' } },
      { id: 'tutor-farmacia', name: 'Farmacias', preview: { kind: 'tutor', page: 'pharmacies' } },
      { id: 'tutor-farmacia-nueva', name: 'Añadir farmacia', preview: { kind: 'tutor', page: 'pharmacies', pharmacyForm: true } },
      { id: 'tutor-rutas', name: 'Rutas y fotos', preview: { kind: 'tutor', page: 'routes' } },
      { id: 'tutor-ruta-ida', name: 'Hitos · Casa → Farmacia', preview: { kind: 'tutor', page: 'walk', route: 'out' } },
      { id: 'tutor-ruta-vuelta', name: 'Hitos · Farmacia → Casa', preview: { kind: 'tutor', page: 'walk', route: 'back' } },
      { id: 'tutor-reordenar', name: 'Reordenar hitos', preview: { kind: 'tutor', page: 'walk', reorder: true } },
      { id: 'tutor-ruta', name: 'Caminar la ruta · cámara', preview: { kind: 'tutor', page: 'walk', camera: true } },
      { id: 'tutor-hito-nuevo', name: 'Añadir hito', preview: { kind: 'tutor', page: 'walk', draft: 'new' } },
      { id: 'tutor-hito-editar', name: 'Editar o borrar hito', preview: { kind: 'tutor', page: 'walk', draft: 'edit' } },
      { id: 'tutor-contactos', name: 'Contactos de emergencia', preview: { kind: 'tutor', page: 'contacts' } },
      { id: 'tutor-seguridad', name: 'Seguridad y cambio de PIN', preview: { kind: 'tutor', page: 'safety' } },
      { id: 'tutor-consentimientos', name: 'Consentimientos', preview: { kind: 'tutor', page: 'consent' } },
    ],
  },
]

export function getScreenEntry(id: string | null) {
  return groups.flatMap((group) => group.entries).find((entry) => entry.id === id)
}

export function StaticScreen({ entry }: { entry: Entry }) {
  const content = useRef<HTMLDivElement>(null)
  const [scale, setScale] = useState(1)

  useLayoutEffect(() => {
    const node = content.current
    if (!node) return
    const fit = () => setScale(Math.min(1, window.innerHeight / node.scrollHeight))
    fit()
    const observer = new ResizeObserver(fit)
    observer.observe(node)
    window.addEventListener('resize', fit)
    return () => {
      observer.disconnect()
      window.removeEventListener('resize', fit)
    }
  }, [])

  return (
    <div className="fixed inset-0 overflow-hidden" inert>
      <div ref={content} className="origin-top" style={{ transform: scale < 1 ? `scale(${scale})` : undefined }}>
        <App preview={entry.preview} />
      </div>
    </div>
  )
}

export default function ScreenGallery({ path }: { path: string }) {
  const count = groups.reduce((total, group) => total + group.entries.length, 0)
  let number = 0

  return (
    <main className="mx-auto max-w-[1312px] px-4 pt-8 pb-16 sm:px-8 sm:pt-12">
      <header className="mb-10 border-b border-[#CFD9D2] pb-7">
        <div className="mb-5 flex items-center gap-3 text-[#71be52]">
          <span className="grid size-11 shrink-0 place-items-center rounded-[14px] bg-[#E8F5E9]">
            <svg aria-hidden="true" className="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
              <path d="M9 3.5h6V9h5.5v6H15v5.5H9V15H3.5V9H9z" />
            </svg>
          </span>
          <span className="text-lg font-bold">MiFarmacia</span>
        </div>
        <h1 className="text-[clamp(2.25rem,5vw,3.5rem)] leading-tight font-bold tracking-[-0.025em]">Galería de pantallas</h1>
        <p className="mt-2 text-lg text-[#3D4D43]">Todas las vistas de la app, sin necesidad de navegar.</p>
        <p className="mt-4 flex flex-wrap gap-2 text-sm font-semibold text-[#3D4D43]">
          <span className="rounded-full bg-[#E8F5E9] px-3 py-1.5 text-[#71be52]">{count} vistas</span>
          <span className="rounded-full border border-[#CFD9D2] bg-white px-3 py-1.5">390 × 844</span>
          <span className="rounded-full border border-[#CFD9D2] bg-white px-3 py-1.5">Vistas estáticas</span>
        </p>
      </header>

      <div className="grid gap-12">
        {groups.map((group, groupIndex) => (
          <section key={group.title} aria-labelledby={`screen-group-${groupIndex}`}>
            <h2 id={`screen-group-${groupIndex}`} className={`mb-5 w-fit rounded-full px-4 py-1.5 text-base font-bold ${group.color}`}>{group.title}</h2>
            <div className="grid grid-cols-1 gap-x-4 gap-y-8 min-[650px]:grid-cols-2 min-[960px]:grid-cols-3 min-[1250px]:grid-cols-4">
              {group.entries.map((entry) => {
                number += 1
                return (
                  <figure key={entry.id} className="min-w-0 justify-self-center">
                    <div className="overflow-hidden rounded-[28px] border-[5px] border-[#202B24] bg-[#F5F5F7]">
                      <div className="relative h-[590.8px] w-[273px] overflow-hidden">
                        <iframe
                          title={entry.name}
                          src={`${path}?vista=${entry.id}`}
                          inert
                          aria-hidden="true"
                          tabIndex={-1}
                          className="pointer-events-none absolute top-0 left-0 h-[844px] w-[390px] max-w-none origin-top-left scale-[0.7] border-0"
                        />
                      </div>
                    </div>
                    <figcaption className="mt-3 flex items-start gap-2 px-1 text-base font-semibold">
                      <span aria-hidden="true" className="rounded-md bg-[#E4EBE6] px-1.5 py-0.5 text-sm text-[#3D4D43]">{String(number).padStart(2, '0')}</span>
                      {entry.name}
                    </figcaption>
                  </figure>
                )
              })}
            </div>
          </section>
        ))}
      </div>
    </main>
  )
}
