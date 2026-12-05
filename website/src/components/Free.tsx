import { motion, useReducedMotion } from 'motion/react'
import { DOWNLOAD } from '../config'
import { DownloadButton, Reveal } from './ui'

const specs = [
  { k: 'Sistema', v: 'Windows 10 (1903 o posterior) u 11, 64 bits' },
  { k: 'Versión', v: DOWNLOAD.version },
  { k: 'Descarga', v: DOWNLOAD.size },
  { k: 'Privacidad', v: 'Sin publicidad ni telemetría' },
]

export function Free() {
  const reduce = useReducedMotion()
  return (
    <section id="descargar" className="relative overflow-hidden py-24 md:py-32">
      <div className="mx-auto max-w-[1400px] px-5 md:px-8">
        <Reveal>
          <p className="font-display text-[96px] leading-[0.9] font-semibold tracking-[-0.05em] text-accent md:text-[180px]">Gratis.</p>
          <p className="mt-8 max-w-[58ch] text-xl leading-relaxed">
            Ahora mismo tienes Velvet Desktop completo, sin pagar nada, para que lo pruebes a fondo. Más adelante llegarán planes de pago con extras, y la versión gratuita seguirá estando.
          </p>
          <div className="mt-10">
            <DownloadButton />
          </div>
        </Reveal>
        <dl className="mt-16 grid gap-6 border-t border-line pt-8 sm:grid-cols-2 lg:grid-cols-4">
          {specs.map(s => (
            <div key={s.k}>
              <dt className="text-sm text-muted">{s.k}</dt>
              <dd className="mt-1 font-medium">{s.v}</dd>
            </div>
          ))}
        </dl>
      </div>
      {/* The app itself, rising from the bottom of the section. */}
      <motion.div
        initial={reduce ? false : { y: 80, opacity: 0 }}
        whileInView={{ y: 0, opacity: 1 }}
        viewport={{ once: true, amount: 0.2 }}
        transition={{ duration: 1, ease: [0.16, 1, 0.3, 1] }}
        className="mx-auto mt-20 max-w-5xl px-5 md:px-8"
      >
        <img
          src="/img/app-island.png"
          alt="La app de Velvet Desktop, en la sección Isla dinámica"
          loading="lazy"
          className="lift w-full rounded-[20px] ring-1 ring-line"
        />
      </motion.div>
    </section>
  )
}
