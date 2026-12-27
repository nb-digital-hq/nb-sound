/** Punto de entrada a los textos del modo músico. Solo lo importan vistas diferidas. */
import { esMusico } from './es-musico';
import { registrar } from './idioma.svelte';

export type { TextosMusico } from './es-musico';

export const textosMusico = registrar(esMusico, {
  en: () => import('./en-musico').then((m) => m.enMusico),
  pt: () => import('./pt-musico').then((m) => m.ptMusico)
});
