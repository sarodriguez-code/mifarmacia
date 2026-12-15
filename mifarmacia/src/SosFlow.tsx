import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react'

const holdDuration = 1500
const focusRing = 'focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-[#121212]'
const fullButton = `flex min-h-[88px] w-full cursor-pointer items-center justify-center gap-3 rounded-[28px] px-4 py-4 text-center text-[1.375rem] leading-[1.4] font-semibold tracking-[0.04em] uppercase ${focusRing}`

type HoldInput = { pointer: number } | { key: string }
type Screen = 'hold' | 'calm' | 'card'

function BackIcon() {
  return (
    <svg aria-hidden="true" className="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
      <path d="M20 12H4m7-7-7 7 7 7" />
    </svg>
  )
}

function CalmIcon() {
  return (
    <svg aria-hidden="true" className="size-28" viewBox="0 0 96 96" fill="none" stroke="currentColor" strokeWidth="3.5" strokeLinecap="round" strokeLinejoin="round">
      <path d="M48 58 30 40c-11-12 6-26 18-13 12-13 29 1 18 13L48 58Z" />
      <path d="M42 82v-7c0-4-2-8-5-11l-8-8a4.5 4.5 0 0 0-7 5l4 6m-4-7-7-13a4.5 4.5 0 0 0-8 4l7 17 13 14m27 0v-7c0-4 2-8 5-11l8-8a4.5 4.5 0 0 1 7 5l-4 6m4-7 7-13a4.5 4.5 0 0 1 8 4l-7 17-13 14" />
    </svg>
  )
}

function HoldControl({ phoneIcon, onActivate, initialProgress = 0 }: { phoneIcon: ReactNode; onActivate: () => void; initialProgress?: number }) {
  const [progress, setProgress] = useState(initialProgress)
  const input = useRef<HoldInput | null>(null)
  const frame = useRef(0)

  const cancel = useCallback(() => {
    if (!input.current) return
    input.current = null
    cancelAnimationFrame(frame.current)
    setProgress(0)
  }, [])

  useEffect(() => {
    const onVisibilityChange = () => {
      if (document.hidden) cancel()
    }
    window.addEventListener('blur', cancel)
    document.addEventListener('visibilitychange', onVisibilityChange)
    return () => {
      cancelAnimationFrame(frame.current)
      window.removeEventListener('blur', cancel)
      document.removeEventListener('visibilitychange', onVisibilityChange)
    }
  }, [cancel])

  function start(source: HoldInput) {
    if (input.current) return
    input.current = source
    const startTime = performance.now()
    const update = (now: number) => {
      if (!input.current) return
      const next = Math.min(100, (now - startTime) / holdDuration * 100)
      if (next >= 100) {
        input.current = null
        onActivate()
        return
      }
      setProgress(next)
      frame.current = requestAnimationFrame(update)
    }
    frame.current = requestAnimationFrame(update)
  }

  function endPointer(pointer: number) {
    if (input.current && 'pointer' in input.current && input.current.pointer === pointer) cancel()
  }

  return (
    <div className="flex flex-col items-center text-center">
      <button
        type="button"
        aria-describedby="hold-instruction"
        onPointerDown={(event) => {
          if (event.button !== 0 || !event.isPrimary || input.current) return
          event.currentTarget.setPointerCapture(event.pointerId)
          start({ pointer: event.pointerId })
        }}
        onPointerMove={(event) => {
          if (!input.current || !('pointer' in input.current) || input.current.pointer !== event.pointerId) return
          const bounds = event.currentTarget.getBoundingClientRect()
          if (event.clientX < bounds.left || event.clientX > bounds.right ||
              event.clientY < bounds.top || event.clientY > bounds.bottom) cancel()
        }}
        onPointerUp={(event) => endPointer(event.pointerId)}
        onPointerCancel={(event) => endPointer(event.pointerId)}
        onLostPointerCapture={(event) => endPointer(event.pointerId)}
        onKeyDown={(event) => {
          if (event.key !== ' ' && event.key !== 'Enter') return
          event.preventDefault()
          if (!event.repeat) start({ key: event.key })
        }}
        onKeyUp={(event) => {
          if (input.current && 'key' in input.current && input.current.key === event.key) {
            event.preventDefault()
            cancel()
          }
        }}
        onBlur={cancel}
        onContextMenu={(event) => event.preventDefault()}
        className={`flex w-full touch-none cursor-pointer flex-col items-center gap-6 rounded-[32px] px-1 py-2 select-none ${focusRing}`}
      >
        <span aria-hidden="true" className="relative grid aspect-square w-[min(100%,256px)] place-items-center">
          <svg className="absolute inset-0 size-full -rotate-90" viewBox="0 0 240 240" fill="none">
            <circle cx="120" cy="120" r="111" pathLength="100" stroke="#E8A6A6" strokeWidth="9" />
            {progress > 0 && (
              <circle cx="120" cy="120" r="111" pathLength="100" stroke="currentColor" strokeWidth="9" strokeLinecap="round" strokeDasharray={`${progress} 100`} />
            )}
          </svg>
          <span className="grid size-[74%] place-items-center rounded-full bg-white">{phoneIcon}</span>
        </span>
        <span className="text-[1.75rem] leading-[1.4] font-semibold tracking-[0.045em] uppercase">Mantén pulsado</span>
      </button>
      <p id="hold-instruction" className="mt-2 text-[1.125rem] leading-[1.4]">Mantén el botón pulsado 1,5 segundos.</p>
      <span
        role="progressbar"
        aria-label="Progreso de activación"
        aria-valuenow={Math.floor(progress / 10) * 10}
        className="sr-only"
      />
    </div>
  )
}

export default function SosFlow({ phoneIcon, onExit, contact, name = 'Ane', preview }: { phoneIcon: ReactNode; onExit: () => void; contact?: string; name?: string; preview?: { screen: Screen; progress?: number } }) {
  const [screen, setScreen] = useState<Screen>(preview?.screen ?? 'hold')
  const [showCallNotice, setShowCallNotice] = useState(false)
  const heading = useRef<HTMLHeadingElement>(null)

  useLayoutEffect(() => {
    if (preview) return
    window.scrollTo(0, 0)
    heading.current?.focus({ preventScroll: true })
  }, [screen, preview])

  const palette = {
    hold: 'bg-[#FFEBEE] text-[#B71C1C]',
    calm: 'bg-[#E3F2FD] text-[#0D47A1]',
    card: 'bg-white text-[#121212]',
  }[screen]

  const goBack = () => {
    if (screen === 'card') {
      setShowCallNotice(false)
      setScreen('calm')
    } else {
      onExit()
    }
  }

  return (
    <main
      aria-labelledby="sos-heading"
      className={`${palette} mx-auto flex min-h-dvh w-full max-w-[390px] flex-col px-5 pt-[max(16px,env(safe-area-inset-top))] pb-[max(24px,env(safe-area-inset-bottom))] min-[460px]:my-6 min-[460px]:min-h-[min(844px,calc(100dvh-48px))] min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4]`}
    >
      <header className="grid grid-cols-[44px_1fr_44px] items-center gap-2">
        <button
          type="button"
          onClick={goBack}
          aria-label={screen === 'card' ? 'Volver a la pantalla de calma' : 'Volver al inicio'}
          className={`grid size-11 cursor-pointer place-items-center rounded-2xl ${screen === 'card' ? 'bg-[#E8F5E9] text-[#71be52]' : 'bg-white'} ${focusRing}`}
        >
          <BackIcon />
        </button>
        {screen === 'hold' ? (
          <h1 id="sos-heading" ref={heading} tabIndex={-1} className={`justify-self-center rounded-sm px-1 text-center text-lg font-semibold ${focusRing}`}>Pedir ayuda</h1>
        ) : (
          <p className="text-center text-lg font-semibold">{screen === 'calm' ? 'Pedir ayuda' : 'Tarjeta de rescate'}</p>
        )}
      </header>

      {screen === 'hold' && (
        <>
          <div className="grid flex-1 content-center py-8">
            <HoldControl phoneIcon={phoneIcon} onActivate={() => setScreen('calm')} initialProgress={preview?.progress} />
          </div>
          <p className="self-center rounded-full bg-white px-4 py-2 text-center text-base font-semibold">Modo de prueba</p>
        </>
      )}

      {screen === 'calm' && (
        <>
          <div className="flex flex-1 flex-col items-center justify-center gap-6 py-8 text-center">
            <div className="grid size-[170px] max-w-full place-items-center rounded-full bg-white">
              <CalmIcon />
            </div>
            <h1 id="sos-heading" ref={heading} tabIndex={-1} className={`rounded-sm px-1 text-[1.625rem] leading-[1.4] font-semibold tracking-[0.025em] uppercase ${focusRing}`}>
              <span className="mb-2 block text-[2rem]">Tranquilo/a.</span>
              Quédate donde estás.
            </h1>
            <p className="max-w-[300px] rounded-2xl bg-white px-4 py-3 text-[1.125rem] leading-[1.4]">
              Esto es una prueba. No se ha avisado a nadie.
            </p>
          </div>
          <button type="button" onClick={() => setScreen('card')} className={`${fullButton} bg-[#0D47A1] text-[#E3F2FD] active:bg-[#093477]`}>
            Mostrar tarjeta
          </button>
        </>
      )}

      {screen === 'card' && (
        <>
          <div className="my-5 flex flex-1 flex-col justify-center gap-6 rounded-[30px] bg-[#E8F5E9] p-6">
            <h1 id="sos-heading" ref={heading} tabIndex={-1} className={`rounded-sm text-[1.75rem] leading-[1.4] font-semibold uppercase ${focusRing}`}>
              <span className="block break-words">Hola, me llamo {name}.</span>
              <span className="mt-4 block">Estoy desorientada.</span>
            </h1>
            <div>
              <p className="text-[1.5rem] leading-[1.4] font-semibold uppercase">Por favor, llama a mi familia al:</p>
              <p className="mt-2 text-[clamp(1.75rem,10vw,2.5rem)] leading-[1.4] font-bold tracking-[0.015em] break-words text-[#71be52]">{contact || '6XX XXX XXX'}</p>
              <p role="status" className="mt-1 text-base leading-[1.4]">
                {contact ? 'Número de contacto familiar.' : showCallNotice ? 'No se puede llamar. No hay un número guardado.' : 'Número de ejemplo. No está activo.'}
              </p>
            </div>
          </div>
          <button type="button" onClick={() => {
            if (contact) window.location.href = `tel:${contact.replace(/[^\d+]/g, '')}`
            else setShowCallNotice(true)
          }} className={`${fullButton} bg-[#71be52] text-[#E8F5E9] active:bg-[#124416]`}>
            <svg aria-hidden="true" className="size-7 shrink-0" viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="2.3" strokeLinecap="round" strokeLinejoin="round">
              <path d="M7 4 4.5 5.5a4 4 0 0 0-1.7 4.1c1.3 8.9 11 18.5 19.8 19.7a4 4 0 0 0 4.1-1.8l1.5-2.5a2 2 0 0 0-.7-2.7l-5-3.1a2 2 0 0 0-2.5.4l-2 2.2a19 19 0 0 1-8-8l2.2-2a2 2 0 0 0 .4-2.5l-3-5A2 2 0 0 0 7 4Z" />
            </svg>
            Llamar directamente
          </button>
        </>
      )}
    </main>
  )
}
