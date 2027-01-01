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

El botón «Descargar gratis» apunta a la última versión publicada en GitHub (`DOWNLOAD.url` en `src/config.ts`).
Al publicar una versión nueva, actualiza `version` y `size`.

## Contenido

- `public/island-demo/`: una demostración de la isla dinámica para el navegador, con datos de ejemplo (`demo.js`).
- `public/wallpapers/`: versiones para el navegador de los fondos animados de Velvet Desktop.
- `src/content/terminos.txt`: los términos y condiciones (copia de `velvet/installer/License/Terminos_QCS.txt`).
