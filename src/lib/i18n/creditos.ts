/** Punto de entrada a los textos de los créditos. Solo lo importan vistas diferidas. */
import { esCreditos } from './es-creditos';
import { registrar } from './idioma.svelte';

export type { TextosCreditos } from './es-creditos';

export const textosCreditos = registrar(esCreditos, {
  en: () => import('./en-creditos').then((m) => m.enCreditos),
  pt: () => import('./pt-creditos').then((m) => m.ptCreditos)
});
