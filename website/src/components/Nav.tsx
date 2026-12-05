import { DownloadButton } from './ui'

const links = [
  { href: '#isla', label: 'Isla dinámica' },
  { href: '#fondos', label: 'Fondos' },
  { href: '#widgets', label: 'Widgets' },
  { href: '#mods', label: 'Mods' },
  { href: '#preguntas', label: 'Preguntas' },
]

export function Nav() {
  return (
    <header className="fixed inset-x-0 top-0 z-40 border-b border-line bg-bg/75 backdrop-blur-xl">
      <nav className="mx-auto flex h-16 max-w-[1400px] items-center gap-8 px-5 md:px-8" aria-label="Principal">
        <a href="#top" className="flex items-center gap-2.5" aria-label="Velvet Desktop, inicio">
          <img src="/logo.png" alt="" className="size-8" width={32} height={32} />
          <span className="font-display text-[19px] font-semibold tracking-[-0.02em]">Velvet Desktop</span>
        </a>
        <ul className="hidden items-center gap-7 text-sm text-muted lg:flex">
          {links.map(l => (
            <li key={l.href}>
              <a href={l.href} className="transition-colors hover:text-ink">
                {l.label}
              </a>
            </li>
          ))}
        </ul>
        <div className="ml-auto">
          <DownloadButton compact />
        </div>
      </nav>
    </header>
  )
}
