/**
 * Una canción, un álbum o un artista sin imagen llevan su icono, y no el de imagen
 * rota del navegador. Se vigila la ventana entera: así vale en cada lista, y también
 * en las que vengan.
 */
import { ICONOS } from './iconos';

const DE = { pista: 'cancion', album: 'album', artista: 'artista' } as const;
type Clase = keyof typeof DE;

/** De qué es una portada (`portada://localhost/pista/7/64`); `null` si no lo es. */
export function claseDe(url: string): Clase | null {
  const m = /^(?:portada:\/\/|http:\/\/portada\.)localhost\/(pista|album|artista)\//.exec(url);
  return (m?.[1] as Clase | undefined) ?? null;
}

/** El icono en el centro, con aire alrededor, para el recuadro de una portada. */
export function dibujo(clase: Clase, color: string): string {
  return `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-15 -15 54 54" width="640" height="640" fill="none" stroke="${color}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${ICONOS[DE[clase]]}</svg>`
  )}`;
}

function poner(img: HTMLImageElement, clase: Clase) {
  img.dataset.sinPortada = clase;
  const css = getComputedStyle(document.documentElement);
  img.src = dibujo(clase, css.getPropertyValue('--m3c-on-surface-variant').trim());
}

function tapar(img: HTMLImageElement) {
  const clase = claseDe(img.src);
  if (clase) poner(img, clase);
}

let vigilando = false;

export function vigilarPortadas() {
  if (vigilando) return;
  vigilando = true;
  // Los fallos de carga no suben por el documento, pero sí se ven al bajar.
  addEventListener('error', (e) => e.target instanceof HTMLImageElement && tapar(e.target), true);
  // Las que fallaron antes de empezar a mirar se vuelven a pedir, y ya se ven fallar.
  for (const img of document.images)
    if (img.complete && img.naturalWidth === 0 && claseDe(img.src)) img.src = String(img.src);
  // El icono lleva el color del tema: al cambiarlo, se rehace.
  new MutationObserver(() => {
    for (const img of document.querySelectorAll<HTMLImageElement>('img[data-sin-portada]'))
      if (img.src.startsWith('data:')) poner(img, img.dataset.sinPortada as Clase);
  }).observe(document.documentElement, { attributes: true });
}
