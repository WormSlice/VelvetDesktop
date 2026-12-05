export function Footer() {
  return (
    <footer className="border-t border-line">
      <div className="mx-auto flex max-w-[1400px] flex-col gap-8 px-5 py-12 md:flex-row md:items-center md:justify-between md:px-8">
        <div className="flex items-center gap-3">
          <img src="/logo.png" alt="" className="size-9" width={36} height={36} />
          <div>
            <p className="font-display text-lg font-semibold tracking-[-0.02em]">Velvet Desktop</p>
            <p className="text-sm text-muted">Un producto de Quark Cloud Studios</p>
          </div>
        </div>
        <ul className="flex flex-wrap gap-x-7 gap-y-3 text-sm text-muted">
          <li>
            <a href="/terminos.html" className="transition-colors hover:text-ink">Términos y condiciones</a>
          </li>
          <li>
            <a href="https://www.gnu.org/licenses/gpl-3.0.html" className="transition-colors hover:text-ink" rel="noopener">Licencia GPLv3</a>
          </li>
          <li>
            <a href="https://github.com/rocksdanister/lively" className="transition-colors hover:text-ink" rel="noopener">Basado en Lively Wallpaper</a>
          </li>
        </ul>
        <p className="text-sm text-muted">© 2026 Quark Cloud Studios</p>
      </div>
    </footer>
  )
}
