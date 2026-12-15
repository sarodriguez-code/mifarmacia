import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import GuidedRoute, { exampleSteps } from './GuidedRoute'
import SosFlow from './SosFlow'
import TutorMode from './TutorMode'
import { initialSettings, type RouteKey } from './TutorSettings'
import { usePersistentState } from './storage'
import type { RouteStep } from './GuidedRoute'
import type { Preview } from './ScreenGallery'

const actions = [
  {
    id: 'pharmacy',
    label: 'Ir a la farmacia',
    colors: 'border-[#71be52] bg-[#71be52] text-[#E8F5E9] active:border-[#E8F5E9]',
  },
  {
    id: 'home',
    label: 'Volver a casa',
    colors: 'border-[#0D47A1] bg-[#0D47A1] text-[#E3F2FD] active:border-[#E3F2FD]',
    message: 'Todavía no hay un camino guardado para volver a casa.',
  },
  {
    id: 'help',
    label: 'Pedir ayuda',
    colors: 'border-[#B71C1C] bg-[#B71C1C] text-[#FFEBEE] active:border-[#FFEBEE]',
  },
] as const

type Action = (typeof actions)[number]

function Pictogram({ kind }: { kind: Action['id'] }) {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      className="size-[86px] shrink-0"
      viewBox="0 0 72 72"
      fill="none"
      stroke="currentColor"
      strokeWidth="3.5"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {kind === 'pharmacy' && (
        <path d="M30 7h12a4 4 0 0 1 4 4v15h15a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4H46v15a4 4 0 0 1-4 4H30a4 4 0 0 1-4-4V46H11a4 4 0 0 1-4-4V30a4 4 0 0 1 4-4h15V11a4 4 0 0 1 4-4Z" />
      )}
      {kind === 'home' && (
        <>
          <path d="M5 33 33.5 8.5a4 4 0 0 1 5 0L67 33M12 27v31a5 5 0 0 0 5 5h38a5 5 0 0 0 5-5V27" />
          <path d="M28 63V45a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v18" />
        </>
      )}
      {kind === 'help' && (
        <>
          <path d="m14 7-5 3a8 8 0 0 0-4 8c3 24 26 47 50 49a8 8 0 0 0 8-4l3-5a4 4 0 0 0-1-5l-12-8a4 4 0 0 0-5 1l-5 6c-10-4-19-13-23-23l6-5a4 4 0 0 0 1-5L19 7a4 4 0 0 0-5 0Z" />
          <path d="M52 8v17m0 8h.01" />
        </>
      )}
    </svg>
  )
}

export default function App({ preview }: { preview?: Preview }) {
  const [screen, setScreen] = useState<'home' | 'route' | 'sos' | 'tutor'>(preview?.kind ?? 'home')
  const [settings, setSettings] = usePersistentState('mifarmacia:settings', initialSettings)
  const [routes, setRoutes] = usePersistentState<Record<RouteKey, RouteStep[]>>('mifarmacia:routes', { out: exampleSteps, back: [] })
  const [activeRoute, setActiveRoute] = useState<RouteKey>(preview?.kind === 'route' ? preview.route ?? 'out' : 'out')
  const { profile } = settings
  const previewDialog = preview?.kind === 'home' && preview.dialog
  const [selection, setSelection] = useState<Action | null>(previewDialog ? actions[1] : null)
  const dialog = useRef<HTMLDialogElement>(null)
  const opener = useRef<HTMLButtonElement>(null)
  const pharmacyButton = useRef<HTMLButtonElement>(null)
  const helpButton = useRef<HTMLButtonElement>(null)
  const homeButton = useRef<HTMLButtonElement>(null)
  const tutorButton = useRef<HTMLButtonElement>(null)
  const returnFocus = useRef<'route' | 'sos' | 'tutor' | null>(null)

  useLayoutEffect(() => {
    const panel = dialog.current
    if (!preview && selection && panel && !panel.open) panel.showModal()
  }, [selection, preview])

  useLayoutEffect(() => {
    if (screen === 'home' && returnFocus.current) {
      const target = returnFocus.current === 'tutor' ? tutorButton : returnFocus.current === 'sos' ? helpButton : activeRoute === 'back' ? homeButton : pharmacyButton
      returnFocus.current = null
      window.scrollTo(0, 0)
      target.current?.focus({ preventScroll: true })
    }
  }, [screen, activeRoute])

  const [storageFull, setStorageFull] = useState(false)
  useEffect(() => {
    const onError = () => setStorageFull(true)
    window.addEventListener('mifarmacia:storage-error', onError)
    return () => window.removeEventListener('mifarmacia:storage-error', onError)
  }, [])

  if (screen === 'tutor') {
    return (
      <>
      {storageFull && (
        <p role="alert" className="fixed inset-x-3 top-3 z-50 rounded-2xl bg-[#B71C1C] px-4 py-3 text-base font-semibold text-white">
          No hay espacio para guardar. Borra algún hito o reduce las fotos.
        </p>
      )}
      <TutorMode
        settings={settings}
        preview={preview?.kind === 'tutor' ? preview : undefined}
        onSettings={setSettings}
        routes={routes}
        onRoutes={setRoutes}
        onExit={() => {
          returnFocus.current = 'tutor'
          setScreen('home')
        }}
      />
      </>
    )
  }

  if (screen === 'sos') {
    return (
      <SosFlow
        phoneIcon={<Pictogram kind="help" />}
        preview={preview?.kind === 'sos' ? preview : undefined}
        contact={settings.contacts.primary.phone || settings.contacts.secondary.phone}
        name={profile.preferred}
        onExit={() => {
          returnFocus.current = 'sos'
          setScreen('home')
        }}
      />
    )
  }

  if (screen === 'route') {
    const back = activeRoute === 'back'
    return (
      <GuidedRoute
        arrivalIcon={<Pictogram kind={back ? 'home' : 'pharmacy'} />}
        destination={back ? 'home' : 'pharmacy'}
        reading={profile.reading}
        largeText={profile.textSize === 'large'}
        destinationLabel={back ? undefined : settings.pharmacies.find(({ id }) => id === settings.usual && id !== 'example')?.name}
        previewIndex={preview?.kind === 'route' ? preview.index : undefined}
        steps={preview?.kind === 'route' && back ? [exampleSteps[0]] : routes[activeRoute]}
        onExit={() => {
          returnFocus.current = 'route'
          setScreen('home')
        }}
      />
    )
  }

  return (
    <main
      aria-labelledby="greeting"
      className="mx-auto flex min-h-dvh w-full max-w-[390px] flex-col bg-white px-5 pt-[max(48px,env(safe-area-inset-top))] pb-[max(clamp(24px,6.65dvh,56px),env(safe-area-inset-bottom))] min-[460px]:my-6 min-[460px]:min-h-[min(844px,calc(100dvh-48px))] min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4]"
    >
      <header className="relative mb-6 px-1 pr-12">
        <h1 id="greeting" className={`${profile.textSize === 'large' ? 'text-[28px]' : 'text-[24px]'} leading-[1.4] font-bold break-words`}>Hola, {profile.preferred}</h1>
        <button
          ref={tutorButton}
          type="button"
          aria-label="Ajustes del modo tutor"
          onClick={() => setScreen('tutor')}
          className="absolute right-0 -top-1 grid size-11 cursor-pointer place-items-center rounded-xl text-[#52525B] hover:bg-[#F5F5F7] focus-visible:bg-[#E8F5E9] focus-visible:text-[#71be52] focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#121212]"
        >
          <svg aria-hidden="true" className="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="3" />
            <path d="M10 3h4l.65 2.5a7 7 0 0 1 1.6.93l2.5-.7 2 3.47-1.85 1.8a7 7 0 0 1 0 2l1.85 1.8-2 3.47-2.5-.7a7 7 0 0 1-1.6.93L14 21h-4l-.65-2.5a7 7 0 0 1-1.6-.93l-2.5.7-2-3.47L5.1 13a7 7 0 0 1 0-2L3.25 9.2l2-3.47 2.5.7a7 7 0 0 1 1.6-.93L10 3Z" />
          </svg>
        </button>
      </header>

      <div className="grid flex-1 auto-rows-fr gap-4">
        {actions.map((action) => (
          <button
            key={action.id}
            type="button"
            ref={action.id === 'pharmacy' ? pharmacyButton : action.id === 'help' ? helpButton : homeButton}
            aria-haspopup={(action.id === 'home' && !routes.back.length) || (action.id === 'pharmacy' && !routes.out.length) ? 'dialog' : undefined}
            onClick={(event) => {
              if ((action.id === 'pharmacy' && routes.out.length) || (action.id === 'home' && routes.back.length)) {
                setActiveRoute(action.id === 'home' ? 'back' : 'out')
                setScreen('route')
                return
              }
              if (action.id === 'help') {
                setScreen('sos')
                return
              }
              opener.current = event.currentTarget
              setSelection(action)
            }}
            className={`${action.colors} flex min-h-[160px] w-full cursor-pointer flex-col items-center justify-center gap-3 rounded-[32px] border-[1.5px] px-3 py-3 text-center focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-[#121212]`}
          >
            <Pictogram kind={action.id} />
            <span className={`${profile.reading === 'pictograms' ? 'sr-only' : ''} ${profile.textSize === 'large' ? 'text-[2rem]' : 'text-[1.75rem]'} ${profile.reading === 'uppercase' ? 'uppercase' : ''} leading-[1.4] font-semibold tracking-[0.045em]`}>
              {action.label}
            </span>
          </button>
        ))}
      </div>

      {previewDialog && <div aria-hidden="true" className="fixed inset-0 bg-[#121212]/40" />}
      <dialog
        ref={dialog}
        open={previewDialog || undefined}
        aria-labelledby="action-title"
        aria-describedby="action-message"
        onClose={() => {
          setSelection(null)
          opener.current?.focus()
        }}
        className={`${previewDialog ? 'fixed inset-0 h-fit' : ''} m-auto max-h-[calc(100dvh-32px)] w-[calc(100%-40px)] max-w-[350px] overflow-auto rounded-[28px] border border-[#DFDFE4] bg-white p-6 text-[#121212] backdrop:bg-[#121212]/40`}
      >
        <h2 id="action-title" className="text-[24px] leading-[1.4] font-bold">{selection?.label}</h2>
        <p id="action-message" className="mt-3 text-[18px] leading-[1.4]">
          {selection && 'message' in selection ? selection.message : 'Todavía no hay un camino guardado para ir a la farmacia.'}
        </p>
        <button
          type="button"
          autoFocus={!preview}
          onClick={() => dialog.current?.close()}
          className="mt-6 min-h-14 w-full cursor-pointer rounded-2xl bg-[#121212] px-4 py-3 text-[18px] font-bold text-white focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-[#121212]"
        >
          Volver al inicio
        </button>
      </dialog>
    </main>
  )
}
