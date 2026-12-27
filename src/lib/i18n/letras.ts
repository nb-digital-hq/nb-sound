/**
 * Punto de entrada a los textos de la vista de Letras (modos, buscador, tarjeta,
 * traducción local). Solo lo importan vistas diferidas.
 */
import { esLetras } from './es-letras';
import { registrar } from './idioma.svelte';

export type { TextosLetras } from './es-letras';

export const textosLetras = registrar(esLetras, {
  en: () => import('./en-letras').then((m) => m.enLetras),
  pt: () => import('./pt-letras').then((m) => m.ptLetras)
});
