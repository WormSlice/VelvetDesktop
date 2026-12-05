import { Faq } from './components/Faq'
import { Footer } from './components/Footer'
import { Free } from './components/Free'
import { Hero } from './components/Hero'
import { IslandStory } from './components/IslandStory'
import { Mods } from './components/Mods'
import { Nav } from './components/Nav'
import { Statement } from './components/Statement'
import { WallpaperReel } from './components/WallpaperReel'
import { Widgets } from './components/Widgets'

export default function App() {
  return (
    <>
      <Nav />
      <main>
        <Hero />
        <IslandStory />
        <WallpaperReel />
        <Widgets />
        <Statement />
        <Mods />
        <Free />
        <Faq />
      </main>
      <Footer />
    </>
  )
}
