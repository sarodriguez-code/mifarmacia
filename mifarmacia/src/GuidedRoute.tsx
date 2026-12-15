import { useLayoutEffect, useRef, useState, type ReactNode } from 'react'

export type Direction = 'straight' | 'right' | 'left'
export type RouteStep = { image: string; landmark: string; position: string; instruction: string; direction: Direction }

export const exampleSteps: RouteStep[] = [
  {
    image: `${import.meta.env.BASE_URL}hito-panaderia.webp`,
    landmark: 'Panadería con un toldo rojo',
    position: '50%',
    instruction: 'Camina recto hasta la panadería',
    direction: 'straight',
  },
  {
    image: `${import.meta.env.BASE_URL}hito-derecha.webp`,
    landmark: 'Esquina con una fachada clara y contraventanas verdes',
    position: '64%',
    instruction: 'Gira en esta esquina',
    direction: 'right',
  },
  {
    image: `${import.meta.env.BASE_URL}hito-izquierda.webp`,
    landmark: 'Esquina con una fachada de azulejos azules',
    position: '32%',
    instruction: 'Gira en esta esquina',
    direction: 'left',
  },
]

const focusRing = 'focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-[#121212]'
const primaryButton = `min-h-[84px] w-full cursor-pointer rounded-[28px] bg-[#71be52] px-4 py-4 text-[1.375rem] leading-[1.4] font-semibold tracking-[0.045em] text-[#E8F5E9] uppercase active:bg-[#124416] ${focusRing}`

export function DirectionArrow({ direction, className = 'mx-auto size-[clamp(72px,11dvh,92px)] text-[#71be52]' }: { direction: Direction; className?: string }) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      viewBox="0 0 96 96"
      fill="none"
      stroke="currentColor"
      strokeWidth="9"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {direction === 'straight' ? (
        <path d="M48 80V16M26 38l22-22 22 22" />
      ) : (
        <path
          d="M24 79V56c0-14 11-25 25-25h27M59 14l17 17-17 17"
          transform={direction === 'left' ? 'translate(96 0) scale(-1 1)' : undefined}
        />
      )}
    </svg>
  )
}

function Confetti() {
  return (
    <svg aria-hidden="true" className="pointer-events-none absolute inset-0 size-full" viewBox="0 0 350 334" fill="none">
      <g strokeWidth="6" strokeLinecap="round">
        <path stroke="#569461" d="m44 78 9 15m245 138 11 11M93 281l-9 12m171-247-8 15" />
        <path stroke="#6493C6" d="m298 103-12 11M57 222l-13 6m166 68 5 13m-97-266 5 14" />
        <path stroke="#D49D39" d="m33 143 10 4m261 23 14-5M164 36l8 11m77 235 10 9" />
      </g>
      <g fill="#569461">
        <circle cx="66" cy="170" r="4" />
        <circle cx="268" cy="254" r="5" />
      </g>
      <g fill="#6493C6">
        <circle cx="278" cy="70" r="4" />
        <circle cx="130" cy="266" r="5" />
      </g>
      <g fill="#D49D39">
        <circle cx="79" cy="110" r="4" />
        <circle cx="279" cy="197" r="4" />
      </g>
    </svg>
  )
}

export default function GuidedRoute({
  arrivalIcon,
  onExit,
  steps = exampleSteps,
  previewIndex,
  destination = 'pharmacy',
  destinationLabel,
  reading = 'uppercase',
  largeText = false,
}: {
  arrivalIcon: ReactNode
  onExit: () => void
  steps?: RouteStep[]
  previewIndex?: number
  destination?: 'home' | 'pharmacy'
  destinationLabel?: string
  reading?: 'pictograms' | 'uppercase' | 'autonomous'
  largeText?: boolean
}) {
  const [index, setIndex] = useState(previewIndex ?? 0)
  const [failedImages, setFailedImages] = useState<string[]>([])
  const heading = useRef<HTMLHeadingElement>(null)
  const step = steps[index]
  const isHome = destination === 'home'

  useLayoutEffect(() => {
    if (previewIndex !== undefined) return
    window.scrollTo(0, 0)
    heading.current?.focus({ preventScroll: true })
  }, [index, previewIndex])

  return (
    <main
      aria-labelledby="route-instruction"
      className="mx-auto flex min-h-(--route-height) w-full max-w-[390px] flex-col bg-white px-5 pt-[max(12px,env(safe-area-inset-top))] pb-[max(20px,env(safe-area-inset-bottom))] [--route-height:100dvh] min-[460px]:my-6 min-[460px]:rounded-[36px] min-[460px]:outline min-[460px]:outline-[#DFDFE4] min-[460px]:[--route-height:min(844px,calc(100dvh-48px))]"
    >
      <header className="mb-2 grid grid-cols-[44px_minmax(0,1fr)_44px] items-center gap-2">
        <button
          type="button"
          onClick={onExit}
          aria-label="Salir al inicio"
          className={`grid size-11 cursor-pointer place-items-center rounded-2xl bg-[#E8F5E9] text-[#71be52] active:bg-[#CBE7CD] ${focusRing}`}
        >
          <svg aria-hidden="true" className="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
            <path d="M20 12H4m7-7-7 7 7 7" />
          </svg>
        </button>
        <p className="justify-self-center text-center text-[1rem] leading-[1.4] font-semibold break-words text-[#71be52]">{steps === exampleSteps ? 'Ruta de ejemplo' : 'Ruta de práctica'}{destinationLabel && <span className="block text-sm">{destinationLabel}</span>}</p>
      </header>

      {step ? (
        <>
          <div className="h-[clamp(200px,calc(var(--route-height)*0.57),490px)] shrink-0 overflow-hidden rounded-[30px] bg-[#E8F5E9]">
            {failedImages.includes(step.image) ? (
              <div className="grid h-full place-content-center gap-2 px-6 text-center text-[1.125rem] text-[#71be52]">
                <p className="font-semibold">No se pudo cargar la foto.</p>
                <p>{step.landmark}</p>
              </div>
            ) : (
              <img
                key={step.image}
                src={step.image}
                alt={step.landmark}
                className="size-full object-cover"
                style={{ objectPosition: `${step.position} center` }}
                onError={() => setFailedImages((images) => [...images, step.image])}
              />
            )}
          </div>
          <div className="mt-2 mb-4 flex flex-1 flex-col items-center justify-center gap-1 text-center">
            <DirectionArrow direction={step.direction} />
            <h1 id="route-instruction" ref={heading} tabIndex={-1} className={`w-fit rounded-sm px-1 ${largeText ? 'text-[1.625rem]' : 'text-[1.375rem]'} ${reading === 'pictograms' ? 'sr-only' : ''} ${reading === 'uppercase' ? 'uppercase' : ''} leading-[1.4] font-semibold tracking-[0.025em] ${focusRing}`}>
              {step.instruction}
              {step.direction !== 'straight' && (
                <span className="sr-only">{step.direction === 'right' ? ', a la derecha' : ', a la izquierda'}</span>
              )}
            </h1>
          </div>
          <button type="button" onClick={() => setIndex(index + 1)} className={primaryButton}>
            Ya estoy aquí
          </button>
        </>
      ) : (
        <>
          <div className={`flex flex-1 flex-col items-center justify-center pb-8 text-center ${isHome ? 'text-[#0D47A1]' : 'text-[#71be52]'}`}>
            <div className="relative grid aspect-[350/334] w-full place-items-center">
              <Confetti />
              <div className={`grid size-[154px] place-items-center rounded-full ${isHome ? 'bg-[#E3F2FD]' : 'bg-[#E8F5E9]'}`}>
                {arrivalIcon}
              </div>
            </div>
            <h1 id="route-instruction" ref={heading} tabIndex={-1} className={`w-fit rounded-sm px-2 text-[1.5rem] leading-[1.4] font-semibold tracking-[0.025em] uppercase ${focusRing}`}>
              <span className="mb-2 block text-[2rem] font-bold">¡Muy bien!</span>
              {isHome ? 'Has llegado a casa' : 'Has llegado a la farmacia'}
            </h1>
          </div>
          <button type="button" onClick={onExit} className={primaryButton}>
            Volver al inicio
          </button>
        </>
      )}
    </main>
  )
}
