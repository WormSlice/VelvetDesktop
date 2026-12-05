import { AppWindow, Coffee, FolderOpen, PushPin, Sparkle, SquaresFour } from '@phosphor-icons/react'
import type { ComponentType } from 'react'
import { Reveal, SectionTitle } from './ui'

const mods: { icon: ComponentType<{ className?: string; weight?: 'duotone' }>; name: string; text: string }[] = [
  { icon: SquaresFour, name: 'Barra de tareas como dock', text: 'Centrada, flotante y con tus apps fijadas, con efecto cristal.' },
  { icon: AppWindow, name: 'Menú de inicio propio', text: 'Tus apps en una cuadrícula limpia, con búsqueda al instante.' },
  { icon: Sparkle, name: 'Asistente de IA flotante', text: 'Un botón que abre ChatGPT, Claude, Gemini, Copilot o Perplexity a su lado.' },
  { icon: FolderOpen, name: 'Explorador translúcido', text: 'Pestañas y barra de direcciones del Explorador con acrílico o Mica.' },
  { icon: PushPin, name: 'Siempre visible', text: 'Win+Ctrl+T fija la ventana activa por encima de todas las demás.' },
  { icon: Coffee, name: 'Mantener encendido', text: 'El PC no se suspende durante descargas largas, presentaciones o música.' },
]

export function Mods() {
  return (
    <section id="mods" className="mx-auto max-w-[1400px] px-5 py-24 md:px-8 md:py-32">
      <Reveal>
        <SectionTitle className="max-w-[18ch]">Lo que a Windows le faltaba, en un interruptor.</SectionTitle>
      </Reveal>
      <ul className="mt-14 grid gap-x-12 gap-y-10 md:grid-cols-2 xl:grid-cols-3">
        {mods.map((m, i) => (
          <Reveal key={m.name} delay={(i % 3) * 0.06}>
            <li className="flex gap-4">
              <span className="grid size-12 shrink-0 place-items-center rounded-2xl bg-surface ring-1 ring-line">
                <m.icon weight="duotone" className="size-6 text-accent" />
              </span>
              <div>
                <h3 className="font-semibold">{m.name}</h3>
                <p className="mt-1 leading-relaxed text-muted">{m.text}</p>
              </div>
            </li>
          </Reveal>
        ))}
      </ul>

      {/* Customization layers: the whole desktop at once. */}
      <Reveal className="mt-20">
        <div className="relative overflow-hidden rounded-[20px] ring-1 ring-line">
          <img src="/img/line-art.jpg" alt="" loading="lazy" className="absolute inset-0 size-full object-cover" />
          <div className="absolute inset-0 bg-gradient-to-r from-bg via-bg/85 to-bg/10" />
          <div className="relative max-w-xl px-7 py-14 md:px-12 md:py-20">
            <h3 className="font-display text-3xl leading-[1.05] font-semibold tracking-[-0.025em] md:text-4xl">
              Cambia todo el escritorio de una vez.
            </h3>
            <p className="mt-4 text-lg leading-relaxed text-muted">
              Las capas de personalización ajustan barra superior, dock, menú y fondo juntos. Elige GlassOS o Velvet Desktop y vuelve atrás cuando quieras.
            </p>
          </div>
        </div>
      </Reveal>
    </section>
  )
}
