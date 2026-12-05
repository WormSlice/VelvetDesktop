import { CursorClick } from '@phosphor-icons/react'
import { motion, useReducedMotion } from 'motion/react'
import { useEffect, useState } from 'react'
import { DownloadButton } from './ui'

const ease = [0.16, 1, 0.3, 1] as const

export function Hero() {
  const reduce = useReducedMotion()
  // Narrow screens get the island without its pods (they need room on both sides).
  const [narrow, setNarrow] = useState(false)
  useEffect(() => {
    const mq = matchMedia('(max-width: 639px)')
    const update = () => setNarrow(mq.matches)
    update()
    mq.addEventListener('change', update)
    return () => mq.removeEventListener('change', update)
  }, [])

  const enter = (delay: number) =>
    reduce ? {} : { initial: { opacity: 0, y: 22 }, animate: { opacity: 1, y: 0 }, transition: { duration: 0.8, delay, ease } }

  return (
    <section
      id="top"
      className="mx-auto grid max-w-[1400px] items-center gap-12 px-5 pt-28 pb-16 md:px-8 lg:min-h-[100dvh] lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)] lg:gap-14 lg:pt-24 lg:pb-12"
    >
      <div>
        <motion.h1
          {...enter(0.05)}
          className="font-display text-[46px] leading-[0.95] font-semibold tracking-[-0.04em] text-balance md:text-[56px] lg:text-[50px] xl:text-[60px] 2xl:text-[70px]"
        >
          Haz que Windows se sienta <span className="text-accent">tuyo.</span>
        </motion.h1>
        <motion.p {...enter(0.18)} className="mt-6 max-w-[42ch] text-lg leading-relaxed text-muted">
          Fondos animados, widgets y una isla dinámica con tus notificaciones y tu música. Gratis para probarlo todo.
        </motion.p>
        <motion.div {...enter(0.3)} className="mt-9 flex flex-wrap items-center gap-3">
          <DownloadButton />
          <a
            href="#isla"
            className="inline-flex h-13 items-center rounded-full border border-line px-6 text-[15px] font-medium transition-colors hover:bg-surface"
          >
            Cómo funciona
          </a>
        </motion.div>
      </div>

      <motion.figure
        initial={reduce ? false : { opacity: 0, y: 40, scale: 0.97 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 1.1, delay: 0.15, ease }}
      >
        <div className="lift relative aspect-[16/10] w-full overflow-hidden rounded-[20px] ring-1 ring-line">
          <img
            src="/img/pastel-city.jpg"
            alt="Escritorio con el fondo Ciudad pastel, dos widgets y la isla dinámica de Velvet Desktop"
            className="absolute inset-0 size-full object-cover"
            fetchPriority="high"
          />
          <img src="/img/widgets/textring.png" alt="" className="pointer-events-none absolute top-[26%] left-[7%] w-[19%] drop-shadow-xl" />
          {/* The app's own island page, with sample data: hover it. */}
          <iframe
            style={{ colorScheme: 'normal' }}
            key={narrow ? 'n' : 'w'}
            src={`/island-demo/index.html#auto=1&pods=${narrow ? '0' : '1'}`}
            title="Isla dinámica de Velvet Desktop (interactiva)"
            className="absolute inset-x-0 top-0 h-[80%] w-full"
            loading="eager"
          />
        </div>
        <figcaption className="mt-4 flex items-center gap-2 text-sm text-muted">
          <CursorClick className="size-4" />
          <span className="pointer-coarse:hidden">Pasa el ratón por la isla y sus cuadritos: es la misma de la app.</span>
          <span className="hidden pointer-coarse:inline">Toca la isla: es la misma de la app.</span>
        </figcaption>
      </motion.figure>
    </section>
  )
}
