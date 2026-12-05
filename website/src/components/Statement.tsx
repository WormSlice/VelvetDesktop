import { motion, useReducedMotion, useScroll, useTransform } from 'motion/react'
import { useRef } from 'react'

// Performance, said plainly: the wallpaper gives way to whatever you are doing.
export function Statement() {
  const ref = useRef<HTMLElement>(null)
  const reduce = useReducedMotion()
  const { scrollYProgress } = useScroll({ target: ref, offset: ['start end', 'center center'] })
  // The second line settles into place as the section reaches the middle of the screen.
  const x = useTransform(scrollYProgress, [0, 1], reduce ? [0, 0] : [80, 0])
  const opacity = useTransform(scrollYProgress, [0, 1], reduce ? [1, 1] : [0.25, 1])

  return (
    <section ref={ref} className="mx-auto max-w-[1400px] overflow-hidden px-5 py-28 md:px-8 md:py-40">
      <p className="font-display text-[40px] leading-[1] font-semibold tracking-[-0.04em] md:text-7xl xl:text-[88px]">
        Cuando juegas, tu fondo se pausa.
      </p>
      <motion.p
        style={{ x, opacity }}
        className="mt-2 font-display text-[40px] leading-[1] font-semibold tracking-[-0.04em] text-muted md:text-7xl xl:text-[88px]"
      >
        Cuando vuelves, sigue.
      </motion.p>
      <div className="mt-14 grid max-w-4xl gap-8 text-muted sm:grid-cols-3">
        <p className="leading-relaxed">
          <span className="block font-semibold text-ink">Apps a pantalla completa</span>
          Juegos y vídeos tienen la prioridad.
        </p>
        <p className="leading-relaxed">
          <span className="block font-semibold text-ink">Con batería</span>
          En el portátil se queda quieto para durar más.
        </p>
        <p className="leading-relaxed">
          <span className="block font-semibold text-ink">A tu manera</span>
          Reglas por app: pausar, ignorar o cerrar.
        </p>
      </div>
    </section>
  )
}
