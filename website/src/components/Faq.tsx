import { Plus } from '@phosphor-icons/react'
import { AnimatePresence, motion, useReducedMotion } from 'motion/react'
import { useState } from 'react'
import { SectionTitle } from './ui'

const faqs = [
  {
    q: '¿Velvet Desktop es gratis?',
    a: 'Sí. Ahora mismo puedes usar todas sus funciones sin pagar. Más adelante habrá planes de pago con extras, y la versión gratuita seguirá existiendo.',
  },
  {
    q: 'Windows dice que protegió mi PC. ¿Es seguro?',
    a: 'Velvet Desktop es nuevo y SmartScreen todavía no lo reconoce. Si aparece «Windows protegió tu PC», pulsa «Más información» y luego «Ejecutar de todas formas».',
  },
  {
    q: '¿Le quita rendimiento a mis juegos?',
    a: 'Los fondos se pausan solos cuando una app ocupa la pantalla completa o cuando el portátil va con batería. Cada función se puede apagar por separado.',
  },
  {
    q: '¿Qué necesito para instalarlo?',
    a: 'Windows 10 (versión 1903 o posterior) u 11, de 64 bits. El instalador trae todo lo necesario: son dos programas de unos pocos megas, sin nada más que instalar.',
  },
  {
    q: '¿Envía mis datos a algún sitio?',
    a: 'No. Tus ajustes, notificaciones y música se quedan en tu equipo. No hay publicidad ni telemetría. Solo se conecta para lo que tú usas, como el tiempo o buscar una versión nueva.',
  },
  {
    q: '¿Puedo ver el código?',
    a: 'Sí, está en github.com/WormSlice/VelvetDesktop. Puedes leerlo, descargarlo y hacer tu propio fork gratis, pero no venderlo ni usarlo en otros productos. Todos los derechos reservados.',
  },
  {
    q: '¿Cómo lo desinstalo?',
    a: 'Desde Configuración de Windows, en Aplicaciones. Te preguntará si quieres borrar también tus fondos, widgets y ajustes.',
  },
]

function Item({ q, a }: { q: string; a: string }) {
  const [open, setOpen] = useState(false)
  const reduce = useReducedMotion()
  return (
    <div className="border-b border-line">
      <button
        type="button"
        onClick={() => setOpen(o => !o)}
        aria-expanded={open}
        className="flex w-full items-center justify-between gap-6 py-6 text-left text-lg font-medium"
      >
        {q}
        <Plus className={`size-5 shrink-0 text-muted transition-transform duration-300 ${open ? 'rotate-45' : ''}`} />
      </button>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            initial={reduce ? false : { height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={reduce ? undefined : { height: 0, opacity: 0 }}
            transition={{ duration: 0.35, ease: [0.16, 1, 0.3, 1] }}
            className="overflow-hidden"
          >
            <p className="max-w-[60ch] pb-6 leading-relaxed text-muted">{a}</p>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  )
}

export function Faq() {
  return (
    <section id="preguntas" className="mx-auto grid max-w-[1400px] gap-10 px-5 py-24 md:px-8 md:py-32 lg:grid-cols-[minmax(0,0.8fr)_minmax(0,1.2fr)] lg:gap-20">
      <SectionTitle className="max-w-[12ch]">Lo que suelen preguntar.</SectionTitle>
      <div className="border-t border-line">
        {faqs.map(f => (
          <Item key={f.q} {...f} />
        ))}
      </div>
    </section>
  )
}
