import { useEffect, useLayoutEffect, useRef, useState, type ChangeEvent } from 'react'
import { DirectionArrow, exampleSteps, type Direction, type RouteStep } from './GuidedRoute'
import { Pharmacies, SaveBack, SettingsForm, TutorTitle, tutorCard as card, tutorField as field, tutorFocus as focus, tutorPrimary as primary, tutorSecondary as secondary, type RouteKey, type Settings, type TutorPreview } from './TutorSettings'

type Page = TutorPreview['page']
type Glyph = 'back' | 'lock' | 'pharmacy' | 'profile' | 'phone' | 'radius' | 'walk' | 'camera' | 'chevron' | 'erase' | 'plus' | 'consent'
const directionNames: Record<Direction, string> = { straight: 'Recto', right: 'Derecha', left: 'Izquierda' }
const paths: Record<Glyph, string> = {
  back: 'M20 12H4m7-7-7 7 7 7',
  lock: 'M8 10V7a4 4 0 0 1 8 0v3M6 10h12a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1Zm6 5v2',
  pharmacy: 'M9 4h6v5h5v6h-5v5H9v-5H4V9h5z',
  profile: 'M20 21H4v-3a5 5 0 0 1 5-5h6a5 5 0 0 1 5 5v3ZM16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z',
  phone: 'M6 3 3 6c1 8 7 14 15 15l3-3-1-2-4-2-2 2c-3-1-5-3-6-6l2-2-2-4-2-1Z',
  radius: 'M12 3v4m0 10v4M3 12h4m10 0h4m-9 7a7 7 0 1 0 0-14 7 7 0 0 0 0 14Zm0-7h.01',
  walk: 'M4 18c7 0 4-12 12-12h4m-4-3 4 3-4 3M4 21a3 3 0 1 1 0-6 3 3 0 0 1 0 6Z',
  camera: 'M4 7h4l2-3h4l2 3h4a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1Zm8 10a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z',
  chevron: 'm9 5 7 7-7 7',
  erase: 'M9 5h12v14H9l-7-7 7-7Zm3 4 6 6m0-6-6 6',
  plus: 'M12 5v14M5 12h14',
  consent: 'M7 3h7l5 5v13H5V3h2Zm7 0v6h5m-10 6 2 2 4-4',
}

function Icon({ name, className = 'size-5' }: { name: Glyph; className?: string }) {
  return <svg aria-hidden="true" className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round"><path d={paths[name]} /></svg>
}

const menu = [
  { id: 'profile', title: 'Perfil de la persona', icon: 'profile' },
  { id: 'pharmacies', title: 'Farmacias', icon: 'pharmacy' },
  { id: 'routes', title: 'Rutas y fotos', icon: 'walk' },
  { id: 'contacts', title: 'Contactos de emergencia', icon: 'phone' },
  { id: 'safety', title: 'Seguridad', icon: 'radius' },
  { id: 'consent', title: 'Consentimientos', icon: 'consent' },
] as const

const routeNames = { out: 'Casa → Farmacia', back: 'Farmacia → Casa' } as const

function PinPad({ onUnlock, validPin }: { onUnlock: () => void; validPin: string }) {
  const [pin, setPin] = useState('')
  const [error, setError] = useState(false)

  function add(digit: string) {
    setError(false)
    setPin((value) => value.length < 4 ? value + digit : value)
  }

  function erase() {
    setError(false)
    setPin((value) => value.slice(0, -1))
  }

  return (
    <form
      className="mx-auto flex w-full max-w-[320px] flex-1 flex-col justify-center py-8"
      onSubmit={(event) => {
        event.preventDefault()
        if (pin === validPin) onUnlock()
        else {
          setError(true)
          setPin('')
        }
      }}
      onKeyDown={(event) => {
        if (/^\d$/.test(event.key)) {
          event.preventDefault()
          add(event.key)
        } else if (event.key === 'Backspace') {
          event.preventDefault()
          erase()
        }
      }}
    >
      <div className="mb-4 text-center">
        <div className="mx-auto mb-4 grid size-16 place-items-center rounded-[22px] bg-[#E8F5E9] text-[#71be52]"><Icon name="lock" className="size-8" /></div>
        <h1 id="tutor-title" tabIndex={-1} className="rounded-sm text-[2rem] leading-tight font-bold text-[#121212]">Modo tutor</h1>
        <p className="mt-2 text-base text-[#3D4D43]">Introduce el PIN de 4 dígitos.</p>
      </div>
      <div className="flex justify-center gap-3" aria-hidden="true">
        {Array.from({ length: 4 }, (_, i) => (
          <span key={i} className={`grid h-12 w-11 place-items-center rounded-xl border ${i < pin.length ? 'border-[#71be52] bg-[#E8F5E9] text-[#71be52]' : 'border-[#B6C5BB] bg-white'}`}>
            {i < pin.length ? <span className="size-2.5 rounded-full bg-current" /> : <span className="h-0.5 w-3 rounded-full bg-[#526558]" />}
          </span>
        ))}
      </div>
      <p role="status" className="sr-only">{pin.length} de 4 dígitos ingresados</p>
      <p className="mt-1.5 min-h-6 text-center text-sm font-semibold text-[#0D47A1]" role="alert">{error && 'PIN incorrecto. Inténtalo de nuevo.'}</p>
      <div className="grid grid-cols-3 gap-2" role="group" aria-label="Teclado numérico">
        {'1234567890'.split('').map((digit) => (
          <button key={digit} type="button" onClick={() => add(digit)} className={`${card} ${focus} min-h-14 cursor-pointer text-[1.5rem] font-semibold active:bg-[#E8F5E9] ${digit === '0' ? 'col-start-2' : ''}`}>
            {digit}
          </button>
        ))}
        <button type="button" onClick={erase} aria-label="Borrar último dígito" className={`${card} ${focus} grid min-h-[50px] cursor-pointer place-items-center text-[#71be52] active:bg-[#E8F5E9]`}><Icon name="erase" /></button>
      </div>
      <button type="submit" className={`${primary} mt-3`} aria-disabled={pin.length !== 4} onClick={(event) => { if (pin.length !== 4) event.preventDefault() }}>Entrar</button>
      {validPin === '1234' && <p className="mt-4 rounded-xl bg-[#E8F5E9] px-3 py-2 text-center text-sm text-[#71be52]">PIN inicial de prueba: <strong>1234</strong></p>}
    </form>
  )
}

function SettingsMenu({
  settings, onPage, notice,
}: { settings: Settings; onPage: (page: Page) => void; notice: string }) {
  const subtitles = {
    profile: `${settings.profile.preferred} · datos y accesibilidad`,
    pharmacies: settings.pharmacies.find(({ id }) => id === settings.usual)?.name ?? 'Sin farmacia habitual',
    routes: 'Trayectos de ida y vuelta · hitos',
    contacts: 'Contacto principal y secundario',
    safety: `${settings.safety.radius} m de tolerancia · PIN y avisos`,
    consent: 'Autorizaciones, firma y fecha',
  }

  return (
    <>
      <TutorTitle title="Configuración">Prepara el trayecto y la ayuda de {settings.profile.preferred}.</TutorTitle>
      {notice && <p role="status" className="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#71be52]">{notice}</p>}
      <div className={`${card} divide-y divide-[#DEE5DF]`}>
        {menu.map((item) => <MenuRow key={item.id} {...item} subtitle={subtitles[item.id]} onClick={() => onPage(item.id)} />)}
      </div>
      <p className="mt-4 rounded-xl bg-[#E3F2FD] px-3 py-2.5 text-sm text-[#0D47A1]"><strong>Modo de prueba.</strong> Los cambios se guardan solo durante esta sesión. No uses datos personales reales.</p>
    </>
  )
}

function MenuRow({ title, icon, subtitle, onClick }: { title: string; icon: Glyph; subtitle: string; onClick: () => void }) {
  return (
    <button type="button" onClick={onClick} className={`relative flex min-h-[68px] w-full cursor-pointer items-center gap-3 px-3 py-2 text-left first:rounded-t-[20px] last:rounded-b-[20px] hover:bg-[#F7FAF7] focus-visible:z-10 ${focus}`}>
      <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${['phone', 'radius', 'consent'].includes(icon) ? 'bg-[#E3F2FD] text-[#0D47A1]' : 'bg-[#E8F5E9] text-[#71be52]'}`}><Icon name={icon} /></span>
      <span className="min-w-0 flex-1">
        <span className="block text-base font-semibold">{title}</span>
        <span className="block text-sm break-words text-[#3D4D43]">{subtitle}</span>
      </span>
      <Icon name="chevron" className="size-5 shrink-0 text-[#3D4D43]" />
    </button>
  )
}

function Photo({ src, className, position = '50%' }: { src: string; className: string; position?: string }) {
  const [failed, setFailed] = useState(false)
  return failed ? (
    <span role="img" aria-label="Foto no disponible" className={`${className} grid place-items-center bg-[#E8F5E9] text-[#71be52]`}><Icon name="camera" /></span>
  ) : <img src={src} alt="" className={`${className} object-cover`} style={{ objectPosition: `${position} center` }} onError={() => setFailed(true)} />
}

function WalkRoute({ savedSteps, onSave, onBack, route, preview, allowPhotos }: {
  savedSteps: RouteStep[]; onSave: (steps: RouteStep[]) => void; onBack: () => void; route: RouteKey; preview?: TutorPreview; allowPhotos: boolean
}) {
  const [steps, setSteps] = useState(savedSteps)
  const [draft, setDraft] = useState<{ index: number | null; step: RouteStep } | null>(() => {
    if (preview?.draft === 'edit' && savedSteps[0]) return { index: 0, step: savedSteps[0] }
    if (preview?.draft === 'new') return { index: null, step: { ...exampleSteps[0], landmark: `Hito ${savedSteps.length + 1}` } }
    return null
  })
  const [showCamera, setShowCamera] = useState(Boolean(preview?.camera))
  const [reorder, setReorder] = useState(Boolean(preview?.reorder))
  const [camera, setCamera] = useState<'off' | 'pending' | 'live'>('off')
  const [notice, setNotice] = useState('')
  const video = useRef<HTMLVideoElement>(null)
  const file = useRef<HTMLInputElement>(null)
  const cameraFile = useRef<HTMLInputElement>(null)
  const draftHeading = useRef<HTMLHeadingElement>(null)
  const addButton = useRef<HTMLButtonElement>(null)
  const stream = useRef<MediaStream | null>(null)
  const mounted = useRef(false)

  useEffect(() => {
    mounted.current = true
    return () => {
      mounted.current = false
      stream.current?.getTracks().forEach((track) => track.stop())
    }
  }, [])

  const draftKey = draft ? (draft.index ?? 'new') : null
  useLayoutEffect(() => {
    if (draftKey !== null && !preview) draftHeading.current?.focus()
  }, [draftKey, preview])

  function closeDraft() {
    setDraft(null)
    requestAnimationFrame(() => addButton.current?.focus())
  }

  async function openCamera() {
    if (!allowPhotos) {
      setNotice('Autoriza las fotos en Consentimientos para usar la cámara.')
      return
    }
    setCamera('pending')
    setNotice('')
    try {
      const next = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: 'environment' } }, audio: false })
      if (!mounted.current || !video.current) {
        next.getTracks().forEach((track) => track.stop())
        return
      }
      stream.current = next
      video.current.srcObject = next
      setCamera('live')
    } catch {
      if (!mounted.current) return
      setCamera('off')
      setNotice('No se pudo abrir la cámara. Puedes elegir una imagen o usar la foto de ejemplo.')
    }
  }

  function applyPhoto(image: string, position = '50%') {
    setNotice('')
    setDraft((current) => current ? { ...current, step: { ...current.step, image, position } }
      : { index: null, step: { image, position, landmark: '', direction: 'straight', instruction: '' } })
  }

  function readPhoto(event: ChangeEvent<HTMLInputElement>) {
    const selected = event.currentTarget.files?.[0]
    event.currentTarget.value = ''
    if (!selected) return
    if (!selected.type.startsWith('image/') || selected.size > 12 * 1024 * 1024) {
      setNotice('Elige una imagen de hasta 12 MB.')
      return
    }
    const reader = new FileReader()
    reader.onload = () => { if (mounted.current && typeof reader.result === 'string') applyPhoto(reader.result) }
    reader.onerror = () => { if (mounted.current) setNotice('No se pudo leer la imagen. Prueba con otra foto.') }
    reader.readAsDataURL(selected)
  }

  function openGallery() {
    if (allowPhotos) file.current?.click()
    else setNotice('Autoriza las fotos en Consentimientos para elegir una imagen.')
  }

  function stopCamera() {
    stream.current?.getTracks().forEach((track) => track.stop())
    stream.current = null
    if (video.current) video.current.srcObject = null
    setCamera('off')
  }

  function capture() {
    if (!allowPhotos) {
      setNotice('Autoriza las fotos en Consentimientos para hacer una foto.')
      return
    }
    const view = video.current
    if (camera !== 'live' || !view?.videoWidth) {
      cameraFile.current?.click()
      return
    }
    const canvas = document.createElement('canvas')
    const ratio = Math.min(1, 1024 / Math.max(view.videoWidth, view.videoHeight))
    canvas.width = Math.round(view.videoWidth * ratio)
    canvas.height = Math.round(view.videoHeight * ratio)
    const context = canvas.getContext('2d')
    if (!context) {
      file.current?.click()
      return
    }
    context.drawImage(view, 0, 0, canvas.width, canvas.height)
    applyPhoto(canvas.toDataURL('image/jpeg', 0.85))
  }

  return (
    <>
      <TutorTitle title={showCamera ? 'Caminar la ruta' : routeNames[route]}>{showCamera ? routeNames[route] : 'Ordena los hitos como se recorren a pie.'}</TutorTitle>
      <div className="grid gap-2">
        {!showCamera && <button type="button" onClick={() => setShowCamera(true)} className={secondary}><Icon name="camera" />Caminar la ruta</button>}
        <button ref={addButton} type="button" className={primary} onClick={() => {
          setNotice('')
          setDraft({ index: null, step: { image: '', position: '50%', landmark: '', instruction: '', direction: 'straight' } })
        }}><Icon name="plus" />Añadir hito</button>
        {!draft && !showCamera && <div className="grid grid-cols-2 gap-2">
          <button type="button" className={secondary} onClick={capture}>Hacer foto</button>
          <button type="button" className={secondary} onClick={openGallery}>Subir foto de la galería</button>
        </div>}
      </div>
      {showCamera && <section aria-label="Cámara" className={`${card} mt-3 overflow-hidden`}>
        <div className="relative aspect-[16/9] bg-[#E8F5E9]">
          {camera !== 'live' && <Photo src={exampleSteps[0].image} className="absolute inset-0 size-full" />}
          <video ref={video} aria-label="Vista previa de la cámara" autoPlay muted playsInline className={`absolute inset-0 size-full object-cover ${camera !== 'live' ? 'invisible' : ''}`} />
          <span className="absolute top-2 left-2 flex max-w-[calc(100%-16px)] items-center gap-2 rounded-full bg-white px-3 py-1.5 text-sm font-bold text-[#71be52]">
            <span className="size-2 shrink-0 rounded-full bg-[#71be52]" />{camera === 'live' ? 'Cámara activa' : 'Vista de ejemplo'}
          </span>
        </div>
        <div className="grid gap-2 p-3">
          <button type="button" className={primary} onClick={capture}><Icon name="camera" />Hacer foto</button>
          {camera === 'live' ? (
            <button type="button" className={secondary} onClick={stopCamera}>Apagar cámara</button>
          ) : (
            <div className="flex flex-wrap gap-2">
              <button type="button" onClick={openCamera} disabled={camera === 'pending'} className={`${secondary} flex-1`}><Icon name="camera" className="size-4 shrink-0" />{camera === 'pending' ? 'Abriendo cámara…' : 'Activar cámara'}</button>
              <button type="button" className={`${secondary} flex-1`} onClick={() => applyPhoto(exampleSteps[0].image)}>Usar foto de ejemplo</button>
            </div>
          )}
          <button type="button" className={secondary} onClick={openGallery}>Subir foto de la galería</button>
          <button type="button" className={secondary} disabled={camera === 'pending'} onClick={() => { stopCamera(); setShowCamera(false) }}>Cerrar vista de cámara</button>
        </div>
      </section>}
      <input ref={file} className="hidden" type="file" accept="image/*" onChange={readPhoto} />
      <input ref={cameraFile} className="hidden" type="file" accept="image/*" capture="environment" onChange={readPhoto} />
      <p role="status" className={notice ? 'mt-2 rounded-xl bg-[#E3F2FD] px-3 py-2 text-sm text-[#0D47A1]' : 'sr-only'}>{notice}</p>

      {draft && (
        <form
          key={draft.index ?? 'new'}
          className={`${card} mt-4 grid gap-3 p-4`}
          onSubmit={(event) => {
            event.preventDefault()
            const landmark = draft.step.landmark.trim()
            const instruction = draft.step.instruction.trim()
            if (!landmark || !instruction) {
              setNotice('Escribe una descripción y una frase para el hito.')
              event.currentTarget.querySelector('input')?.focus()
              return
            }
            if (!draft.step.image) {
              setNotice('Añade una foto antes de guardar el hito.')
              return
            }
            const updated = { ...draft.step, landmark, instruction }
            setSteps(draft.index === null ? [...steps, updated] : steps.map((item, i) => i === draft.index ? updated : item))
            closeDraft()
            setNotice('Hito listo. Guarda la ruta para aplicar el cambio.')
          }}
        >
          <h2 ref={draftHeading} tabIndex={-1} className="text-lg font-bold">{draft.index === null ? 'Nuevo hito' : 'Editar hito'}</h2>
          {draft.step.image && <Photo key={draft.step.image} src={draft.step.image} position={draft.step.position} className="h-32 w-full rounded-xl" />}
          <div className="grid grid-cols-2 gap-2">
            <button type="button" className={secondary} onClick={capture}>Hacer foto</button>
            <button type="button" className={secondary} onClick={openGallery}>Subir foto de la galería</button>
            {!draft.step.image && <button type="button" className={`${secondary} col-span-2`} onClick={() => applyPhoto(exampleSteps[0].image)}>Usar foto de ejemplo</button>}
          </div>
          <label className="text-sm font-bold">Descripción del hito<input name="landmark" required maxLength={70} value={draft.step.landmark} onChange={(event) => setDraft({ ...draft, step: { ...draft.step, landmark: event.target.value } })} className={field} /></label>
          <label className="text-sm font-bold">Dirección<select name="direction" value={draft.step.direction} onChange={(event) => setDraft({ ...draft, step: { ...draft.step, direction: event.target.value as Direction } })} className={field}>{Object.entries(directionNames).map(([key, value]) => <option key={key} value={key}>{value}</option>)}</select></label>
          <label className="text-sm font-bold">Frase en Lectura Fácil<input name="instruction" required maxLength={85} value={draft.step.instruction} placeholder="Ej. Gira en esta esquina" onChange={(event) => setDraft({ ...draft, step: { ...draft.step, instruction: event.target.value } })} className={field} /></label>
          <button type="submit" className={primary}>Guardar hito</button>
          <div className="flex flex-wrap gap-2">
            <button type="button" className={`${secondary} flex-1`} onClick={closeDraft}>Cancelar</button>
            {draft.index !== null && <button type="button" className={`${secondary} flex-1`} onClick={() => {
              setSteps(steps.filter((_, i) => i !== draft.index))
              closeDraft()
              setNotice('Hito eliminado.')
            }}>Borrar</button>}
          </div>
        </form>
      )}

      <section aria-labelledby="landmarks" className="mt-5">
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
          <h2 id="landmarks" className="text-xl font-bold">Hitos guardados</h2>
          {steps.length > 1 && <button type="button" className={secondary} aria-pressed={reorder} onClick={() => setReorder(!reorder)}>{reorder ? 'Terminar orden' : 'Reordenar'}</button>}
        </div>
        {steps === exampleSteps && <p className="mb-2 text-sm text-[#3D4D43]">Puedes editar o quitar los hitos de ejemplo.</p>}
        {steps.length ? (
          <ol className="grid gap-2">
            {steps.map((step, index) => (
              <li key={index}>
                <button type="button" aria-label={`Editar ${step.landmark}. Dirección: ${directionNames[step.direction]}`} onClick={() => setDraft({ index, step })} className={`${card} ${focus} flex min-h-[72px] w-full cursor-pointer items-center gap-2.5 p-2 text-left`}>
                  <Photo key={step.image} src={step.image} position={step.position} className="size-12 shrink-0 rounded-[10px]" />
                  <span className="min-w-0 flex-1">
                    <span className="block text-sm leading-snug font-bold break-words">{step.landmark}</span>
                    <span className="mt-1 block text-sm text-[#3D4D43]">Hito {index + 1} · {directionNames[step.direction]}</span>
                    <span className="block text-sm break-words text-[#3D4D43]">{step.instruction}</span>
                  </span>
                  <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-[#E8F5E9] text-[#71be52]"><DirectionArrow direction={step.direction} className="size-6" /></span>
                </button>
                {reorder && <div className="mt-1 flex gap-2">
                  {([{ offset: -1, label: 'Subir' }, { offset: 1, label: 'Bajar' }]).map(({ offset, label }) => <button key={offset} type="button" disabled={index + offset < 0 || index + offset >= steps.length} className={`${secondary} flex-1 disabled:cursor-not-allowed disabled:bg-[#E4EBE6] disabled:text-[#506357]`} aria-label={`${label} ${step.landmark}`} onClick={() => {
                    const next = [...steps]
                    ;[next[index], next[index + offset]] = [next[index + offset], next[index]]
                    setSteps(next)
                    setDraft(null)
                  }}>{label}</button>)}
                </div>}
              </li>
            ))}
          </ol>
        ) : <p className={`${card} p-4 text-sm text-[#3D4D43]`}>Todavía no hay hitos. Añade una foto para empezar.</p>}
      </section>
      <SaveBack onBack={onBack} onSave={() => {
        if (draft) { setNotice('Guarda o cancela el hito abierto antes de guardar la ruta.'); return }
        onSave(steps)
      }} />
    </>
  )
}

export default function TutorMode({
  settings, onSettings, routes, onRoutes, onExit, preview,
}: {
  settings: Settings; onSettings: (settings: Settings) => void
  routes: Record<RouteKey, RouteStep[]>; onRoutes: (routes: Record<RouteKey, RouteStep[]>) => void; onExit: () => void
  preview?: TutorPreview
}) {
  const [page, setPage] = useState<Page>(preview?.page ?? 'pin')
  const [route, setRoute] = useState<RouteKey>(preview?.route ?? 'out')
  const [notice, setNotice] = useState('')
  const frame = useRef<HTMLElement>(null)

  useLayoutEffect(() => {
    if (preview) return
    window.scrollTo(0, 0)
    frame.current?.querySelector<HTMLElement>('h1')?.focus({ preventScroll: true })
  }, [page, preview])

  function goBack() {
    if (page === 'pin' || page === 'settings') onExit()
    else setPage(page === 'walk' ? 'routes' : 'settings')
  }

  function saveSettings(next: Settings) {
    onSettings(next)
    setNotice('Cambios guardados en esta sesión.')
    setPage('settings')
  }

  return (
    <main ref={frame} aria-labelledby="tutor-title" className="mx-auto flex min-h-dvh w-full max-w-[460px] flex-col bg-[#F5F5F7] px-5 pt-[max(16px,env(safe-area-inset-top))] pb-[max(24px,env(safe-area-inset-bottom))] min-[520px]:my-6 min-[520px]:min-h-[min(844px,calc(100dvh-48px))] min-[520px]:rounded-[32px] min-[520px]:border min-[520px]:border-[#DDE3DE] min-[520px]:px-6">
      <header className="mb-5 flex items-center gap-3 border-b border-[#DEE5DF] pb-3">
        <button type="button" onClick={goBack} aria-label={page === 'pin' || page === 'settings' ? 'Volver al inicio' : page === 'walk' ? 'Volver a rutas y fotos' : 'Volver a configuración'} className={`${card} ${focus} grid size-11 shrink-0 cursor-pointer place-items-center text-[#71be52]`}><Icon name="back" /></button>
        <p className="min-w-0 flex-1 text-lg font-bold text-[#71be52]">MiFarmacia</p>
        <span className="rounded-full bg-[#E8F5E9] px-3 py-1 text-xs font-bold tracking-[0.08em] text-[#71be52] uppercase">Tutor</span>
      </header>
      {page === 'pin' && <PinPad validPin={settings.safety.pin} onUnlock={() => setPage('settings')} />}
      {page === 'settings' && <SettingsMenu settings={settings} notice={notice} onPage={(next) => { setNotice(''); setPage(next) }} />}
      {(page === 'profile' || page === 'contacts' || page === 'safety' || page === 'consent') && <SettingsForm key={page} section={page} settings={settings} onSave={saveSettings} onBack={goBack} />}
      {page === 'pharmacies' && <Pharmacies settings={settings} onSave={saveSettings} onBack={goBack} showAdd={preview?.pharmacyForm} />}
      {page === 'routes' && <>
        <TutorTitle title="Rutas y fotos">Configura los hitos de ida y de vuelta por separado.</TutorTitle>
        {notice && <p role="status" className="mb-3 rounded-xl bg-[#E8F5E9] px-3 py-2 text-sm font-semibold text-[#71be52]">{notice}</p>}
        <div className={`${card} divide-y divide-[#DEE5DF]`}>
          {(['out', 'back'] as const).map((key) => <MenuRow key={key} title={routeNames[key]} icon="walk" subtitle={`${routes[key].length} ${routes[key].length === 1 ? 'hito' : 'hitos'}`} onClick={() => { setNotice(''); setRoute(key); setPage('walk') }} />)}
        </div>
        <SaveBack onBack={goBack} onSave={() => { setNotice('Rutas guardadas en esta sesión.'); setPage('settings') }} />
      </>}
      {page === 'walk' && <WalkRoute key={route} route={route} savedSteps={routes[route]} onBack={goBack} preview={preview} allowPhotos={settings.consent.photos} onSave={(steps) => {
        onRoutes({ ...routes, [route]: steps })
        setNotice('Ruta guardada en esta sesión.')
        setPage('routes')
      }} />}
    </main>
  )
}
