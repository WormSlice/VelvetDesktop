import { ArrowDown, WindowsLogo } from '@phosphor-icons/react'
import { motion, useReducedMotion } from 'motion/react'
import type { ReactNode } from 'react'
import { DOWNLOAD } from '../config'

/** The one download call to action of the page (same label everywhere). */
export function DownloadButton({ compact = false }: { compact?: boolean }) {
  return (
    <a
      href={DOWNLOAD.url}
      download
      className={`group inline-flex shrink-0 items-center gap-2.5 rounded-full bg-accent font-semibold whitespace-nowrap text-on-accent transition-[transform,box-shadow] duration-300 ease-[cubic-bezier(0.16,1,0.3,1)] hover:shadow-[0_10px_30px_-10px_var(--accent)] active:scale-[0.97] ${
        compact ? 'h-10 px-4 text-sm' : 'h-13 px-6 text-[15px]'
      }`}
    >
      <WindowsLogo weight="fill" className={compact ? 'size-4' : 'size-5'} />
      Descargar gratis
      <ArrowDown
        weight="bold"
        className={`${compact ? 'size-3.5' : 'size-4'} transition-transform duration-300 ease-[cubic-bezier(0.16,1,0.3,1)] group-hover:translate-y-0.5`}
      />
    </a>
  )
}

/** Fades content up as it scrolls into view (instant with reduced motion). */
export function Reveal({ children, delay = 0, className = '' }: { children: ReactNode; delay?: number; className?: string }) {
  const reduce = useReducedMotion()
  return (
    <motion.div
      className={className}
      initial={reduce ? false : { opacity: 0, y: 28 }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, amount: 0.25 }}
      transition={{ duration: 0.7, delay, ease: [0.16, 1, 0.3, 1] }}
    >
      {children}
    </motion.div>
  )
}

export function SectionTitle({ children, className = '' }: { children: ReactNode; className?: string }) {
  return (
    <h2 className={`font-display text-[34px] leading-[1.02] font-semibold tracking-[-0.03em] text-balance md:text-5xl ${className}`}>
      {children}
    </h2>
  )
}
