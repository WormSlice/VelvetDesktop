# Sitio web de Velvet Desktop

Página de presentación de Velvet Desktop (Quark Cloud Studios). Vite + React + Tailwind CSS v4 + Motion.

## Desarrollo

```
npm install
npm run dev
```

## Publicar

```
npm run build
```

Sube la carpeta `dist/` a cualquier hosting estático (Cloudflare Pages, Netlify, Vercel, GitHub Pages...).

### El instalador

El botón «Descargar gratis» apunta a `DOWNLOAD.url` en `src/config.ts`
(por defecto `/downloads/VelvetDesktop_Setup_1.0.30_x64.exe`, servido desde `public/downloads/`).
Esa carpeta no se sube a git: copia ahí el instalador antes de compilar, o pon en `DOWNLOAD.url`
la dirección donde lo alojes (por ejemplo, una release de GitHub). Al publicar una versión nueva,
actualiza también `version` y `size`.

## Contenido

- `public/island-demo/`: la isla dinámica de la app (`island.js` / `island.css`, copiados de
  `src/Lively/Lively/Assets/island`) con datos de ejemplo (`demo.js`). Si cambia la isla de la app, vuelve a copiarlos.
- `public/wallpapers/`: fondos animados propios de Velvet Desktop, los mismos HTML que incluye la app.
- `src/content/terminos.txt`: los términos y condiciones (copia de `src/installer/License/Terminos_QCS.txt`).
