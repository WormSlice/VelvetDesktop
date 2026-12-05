import { Bell, Cards, MusicNotes, Palette, GameController } from '@phosphor-icons/react'
import { useInView } from 'motion/react'
import { useEffect, useRef, type ComponentType } from 'react'
import { SectionTitle } from './ui'

type Cmd = Record<string, unknown> & { wl: string }

// Each step of the story puts the demo island in the state it describes.
const steps: { icon: ComponentType<{ className?: string; weight?: 'duotone' }>; title: string; text: string; cmds: Cmd[] }[] = [
  {
    icon: Bell,
    title: 'Tus notificaciones, sin taparte nada.',
    text: 'Llegan a la isla, se leen de un vistazo y se van solas. Si prefieres, Windows deja de mostrar las suyas.',
    cmds: [{ wl: 'theme', theme: 'negro' }, { wl: 'close' }, { wl: 'hover', on: false }, { wl: 'notify' }],
  },
  {
    icon: MusicNotes,
    title: 'La música, siempre a mano.',
    text: 'Lo que suena en Spotify, YouTube o tu reproductor aparece en la isla. Pasa el ratón para pausar o cambiar de canción.',
    cmds: [{ wl: 'close' }, { wl: 'play', on: true }, { wl: 'hover', on: true }],
  },
  {
    icon: Cards,
    title: 'Cuadritos para lo que más usas.',
    text: 'Hasta cuatro a cada lado: un cajón con tus apps, tu lista de canciones, una foto o tus chats de WhatsApp.',
    cmds: [{ wl: 'hover', on: false }, { wl: 'open', id: 'music' }],
  },
  {
    icon: Palette,
    title: 'Once temas, o tu propio color.',
    text: 'Negro, cristal ahumado, aurora, atardecer, blanco o el color de la carátula que suena. Sus cuadritos lo siguen.',
    cmds: [{ wl: 'close' }, { wl: 'theme', theme: 'aurora' }],
  },
  {
    icon: GameController,
    title: 'También encima de tus juegos.',
    text: 'Déjala visible a pantalla completa para no perderte nada mientras juegas, o que se aparte sola. Tú eliges.',
    cmds: [{ wl: 'theme', theme: 'atardecer' }, { wl: 'joined', on: true }, { wl: 'osd' }],
  },
]

function Step({ step, onEnter }: { step: (typeof steps)[number]; onEnter: () => void }) {
  const ref = useRef<HTMLDivElement>(null)
  const inView = useInView(ref, { amount: 0.6 })
  useEffect(() => {
    if (inView) onEnter()
  }, [inView, onEnter])
  const Icon = step.icon
  return (
    <div ref={ref} className="flex min-h-[46vh] flex-col justify-center py-10 lg:min-h-[64vh]">
      <Icon weight="duotone" className="size-9 text-accent" />
      <h3 className="mt-5 font-display text-[28px] leading-[1.05] font-semibold tracking-[-0.025em] md:text-[34px]">{step.title}</h3>
      <p className="mt-4 max-w-[46ch] text-lg leading-relaxed text-muted">{step.text}</p>
    </div>
  )
}

export function IslandStory() {
  const frame = useRef<HTMLIFrameElement>(null)
  const send = (cmds: Cmd[]) => {
    const w = frame.current?.contentWindow
    if (!w) return
    cmds.forEach(c => w.postMessage(c, location.origin))
  }
  // The theme step walks through a few themes while it is on screen.
  const themeTimer = useRef<number>(0)
  const enter = (i: number) => {
    window.clearInterval(themeTimer.current)
    if (i < 4) send([{ wl: 'joined', on: false }])
    send(steps[i].cmds)
    if (i === 3) {
      const themes = ['aurora', 'atardecer', 'blanco', 'medianoche', 'cancion']
      let t = 0
      themeTimer.current = window.setInterval(() => send([{ wl: 'theme', theme: themes[++t % themes.length] }]), 1800)
    }
  }
  useEffect(() => () => window.clearInterval(themeTimer.current), [])

  return (
    <section id="isla" className="mx-auto max-w-[1400px] px-5 py-24 md:px-8 md:py-32">
      <SectionTitle className="max-w-[16ch]">Una isla dinámica para Windows, de verdad.</SectionTitle>
      <div className="mt-10 grid gap-10 lg:mt-4 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,0.75fr)] lg:gap-16">
        <div className="lg:sticky lg:top-24 lg:h-[calc(100dvh-8rem)] lg:self-start lg:pt-10">
          <div className="lift relative aspect-[16/10] w-full overflow-hidden rounded-[20px] ring-1 ring-line lg:aspect-auto lg:h-full">
            {/* One of Velvet Desktop's animated wallpapers, live, under the island. */}
            <iframe
            style={{ colorScheme: 'normal' }}
              src="/wallpapers/aurora/index.html"
              title="Fondo animado Aurora boreal"
              className="pointer-events-none absolute inset-0 size-full"
              loading="lazy"
              tabIndex={-1}
            />
            <iframe
            style={{ colorScheme: 'normal' }}
              ref={frame}
              src="/island-demo/index.html#theme=negro"
              title="Isla dinámica de Velvet Desktop (demostración)"
              className="absolute inset-x-0 top-0 h-[75%] w-full"
              loading="lazy"
            />
          </div>
        </div>
        <div>
          {steps.map((s, i) => (
            <Step key={s.title} step={s} onEnter={() => enter(i)} />
          ))}
        </div>
      </div>
    </section>
  )
}
