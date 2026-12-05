import { Reveal, SectionTitle } from './ui'

// Real renders of Velvet Desktop widgets, each on one of its wallpapers.
const tiles = [
  { widget: 'timewords', bg: '/img/aurora.jpg', alt: 'Reloj que dice la hora con palabras, sobre el fondo Aurora boreal', cls: 'lg:col-span-2 lg:row-span-2', w: 'w-[38%]' },
  { widget: 'tategaki', bg: '/img/flow.jpg', alt: 'Reloj vertical en japonés sobre el fondo Gradiente fluido', cls: 'lg:row-span-2', w: 'w-[58%]' },
  { widget: 'musiccard', bg: '/img/pastel-city.jpg', alt: 'Widget de música sobre el fondo Ciudad pastel', cls: '', w: 'w-[80%]' },
  { widget: 'ricegauges', bg: '/img/waves.jpg', alt: 'Medidores de CPU, memoria, disco y batería sobre el fondo Olas al atardecer', cls: '', w: 'w-[84%]' },
]

export function Widgets() {
  return (
    <section id="widgets" className="mx-auto max-w-[1400px] px-5 py-24 md:px-8 md:py-32">
      <Reveal>
        <SectionTitle className="max-w-[20ch]">Widgets con personalidad, no cajas grises.</SectionTitle>
        <p className="mt-5 max-w-[56ch] text-lg leading-relaxed text-muted">
          Relojes, clima, música, sistema y tipografía. Arrástralos, gíralos y cámbiales el tamaño en tu escritorio.
        </p>
      </Reveal>
      <div className="mt-12 grid auto-rows-[280px] gap-4 md:grid-cols-2 lg:h-[620px] lg:auto-rows-auto lg:grid-cols-4 lg:grid-rows-2">
        {tiles.map((t, i) => (
          <Reveal key={t.widget} delay={i * 0.08} className={`${t.cls} h-full`}>
            <figure className="relative grid h-full place-items-center overflow-hidden rounded-[20px] ring-1 ring-line">
              <img src={t.bg} alt="" loading="lazy" className="absolute inset-0 size-full object-cover" />
              <img src={`/img/widgets/${t.widget}.png`} alt={t.alt} loading="lazy" className={`relative ${t.w} drop-shadow-2xl transition-transform duration-700 ease-[cubic-bezier(0.16,1,0.3,1)] hover:scale-[1.04]`} />
            </figure>
          </Reveal>
        ))}
      </div>
    </section>
  )
}
