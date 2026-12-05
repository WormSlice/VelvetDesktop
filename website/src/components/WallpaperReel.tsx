import { ArrowLeft, ArrowRight, Play } from '@phosphor-icons/react'
import { AnimatePresence, motion, useReducedMotion } from 'motion/react'
import { useRef, useState } from 'react'
import { Reveal, SectionTitle } from './ui'

// Velvet Desktop's own animated wallpapers (the same HTML files the app ships).
const wallpapers = [
  { id: 'aurora', title: 'Aurora boreal', kind: 'Animado' },
  { id: 'koi-pond', title: 'Estanque koi', kind: 'Interactivo' },
  { id: 'waves', title: 'Olas al atardecer', kind: 'Animado' },
  { id: 'sakura-night', title: 'Sakura nocturno', kind: 'Animado' },
  { id: 'pixel-quest', title: 'Aventura pixel', kind: 'Animado' },
  { id: 'neon-arcade', title: 'Neón arcade', kind: 'Animado' },
  { id: 'summer-sky', title: 'Cielo de verano', kind: 'Animado' },
  { id: 'constellation', title: 'Constelación', kind: 'Interactivo' },
  { id: 'vinyl', title: 'Vinilo', kind: 'Animado' },
  { id: 'flow', title: 'Gradiente fluido', kind: 'Animado' },
  { id: 'bokeh', title: 'Burbujas de cristal', kind: 'Animado' },
]

function Card({ w }: { w: (typeof wallpapers)[number] }) {
  const [live, setLive] = useState(false)
  const reduce = useReducedMotion()
  return (
    <li className="w-[78vw] shrink-0 snap-start sm:w-[420px]">
      <button
        type="button"
        className="group block w-full text-left"
        onPointerEnter={e => e.pointerType === 'mouse' && setLive(true)}
        onPointerLeave={e => e.pointerType === 'mouse' && setLive(false)}
        onFocus={() => setLive(true)}
        onBlur={() => setLive(false)}
        onClick={() => setLive(v => !v)}
        aria-label={`${w.title}: ${live ? 'detener la vista previa' : 'ver en movimiento'}`}
      >
        <div className="relative aspect-video overflow-hidden rounded-[20px] bg-surface-2 ring-1 ring-line">
          <img
            src={`/wallpapers/${w.id}/thumbnail.jpg`}
            alt=""
            loading="lazy"
            className="absolute inset-0 size-full object-cover transition-transform duration-700 ease-[cubic-bezier(0.16,1,0.3,1)] group-hover:scale-[1.03]"
          />
          {/* The wallpaper itself, running, while it has the pointer or focus. */}
          <AnimatePresence>
            {live && (
              <motion.iframe
                style={{ colorScheme: 'normal' }}
                key="live"
                src={`/wallpapers/${w.id}/index.html`}
                title={`${w.title} en movimiento`}
                tabIndex={-1}
                className="pointer-events-none absolute inset-0 size-full"
                initial={reduce ? false : { opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.5, delay: 0.15 }}
              />
            )}
          </AnimatePresence>
          {!live && (
            <span className="absolute right-3 bottom-3 grid size-10 place-items-center rounded-full bg-bg/80 text-ink backdrop-blur transition-transform duration-300 group-hover:scale-110">
              <Play weight="fill" className="size-4" />
            </span>
          )}
        </div>
        <div className="mt-3 flex items-baseline justify-between gap-3 px-1">
          <span className="font-medium">{w.title}</span>
          <span className="text-sm text-muted">{w.kind}</span>
        </div>
      </button>
    </li>
  )
}

export function WallpaperReel() {
  const track = useRef<HTMLUListElement>(null)
  const scroll = (dir: number) => track.current?.scrollBy({ left: dir * 440, behavior: 'smooth' })
  return (
    <section id="fondos" className="py-24 md:py-32">
      <div className="mx-auto flex max-w-[1400px] items-end justify-between gap-6 px-5 md:px-8">
        <Reveal>
          <SectionTitle className="max-w-[18ch]">Fondos que se mueven. Y se detienen cuando juegas.</SectionTitle>
          <p className="mt-5 max-w-[52ch] text-lg leading-relaxed text-muted">
            Vídeos, webs, GIF e imágenes, más una colección propia. <span className="pointer-coarse:hidden">Pasa el ratón por uno para verlo en marcha.</span>
            <span className="hidden pointer-coarse:inline">Toca uno para verlo en marcha.</span>
          </p>
        </Reveal>
        <div className="hidden shrink-0 gap-2 md:flex">
          <button type="button" onClick={() => scroll(-1)} aria-label="Fondos anteriores" className="grid size-12 place-items-center rounded-full border border-line transition-colors hover:bg-surface active:scale-95">
            <ArrowLeft className="size-5" />
          </button>
          <button type="button" onClick={() => scroll(1)} aria-label="Más fondos" className="grid size-12 place-items-center rounded-full border border-line transition-colors hover:bg-surface active:scale-95">
            <ArrowRight className="size-5" />
          </button>
        </div>
      </div>
      <ul
        ref={track}
        className="reel mt-12 flex snap-x snap-mandatory gap-5 overflow-x-auto scroll-px-5 px-5 md:scroll-px-8 md:px-8 xl:scroll-px-[max(2rem,calc((100vw-1400px)/2+2rem))] xl:px-[max(2rem,calc((100vw-1400px)/2+2rem))]"
      >
        {wallpapers.map(w => (
          <Card key={w.id} w={w} />
        ))}
      </ul>
    </section>
  )
}
