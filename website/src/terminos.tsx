import { ArrowLeft } from '@phosphor-icons/react'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { Footer } from './components/Footer'
import terms from './content/terminos.txt?raw'
import './index.css'

// The same terms the installer shows (src/installer/License/Terminos_QCS.txt), laid out for reading.
function Terms() {
  const lines = terms.split(/\r?\n/).filter(l => l.trim() !== '')
  const [title, meta, ...body] = lines
  return (
    <>
      <header className="border-b border-line">
        <div className="mx-auto flex h-16 max-w-3xl items-center px-5">
          <a href="/" className="flex items-center gap-2 text-sm text-muted transition-colors hover:text-ink">
            <ArrowLeft className="size-4" /> Volver a Velvet Desktop
          </a>
        </div>
      </header>
      <main className="mx-auto max-w-3xl px-5 py-16">
        <h1 className="font-display text-4xl leading-[1.05] font-semibold tracking-[-0.03em] md:text-5xl">{title}</h1>
        <p className="mt-3 text-muted">{meta}</p>
        <div className="mt-10 space-y-4 leading-relaxed">
          {body.map((l, i) =>
            /^\d+\. [A-ZÁÉÍÓÚÑ]/.test(l) ? (
              <h2 key={i} className="pt-6 font-display text-xl font-semibold tracking-[-0.01em]">
                {l}
              </h2>
            ) : (
              <p key={i} className="text-muted">
                {l}
              </p>
            ),
          )}
        </div>
      </main>
      <Footer />
    </>
  )
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Terms />
  </StrictMode>,
)
