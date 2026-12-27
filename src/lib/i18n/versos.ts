/**
 * Punto de entrada a los textos de la búsqueda por letra y por temas. Solo lo
 * importan vistas diferidas.
 */
import { esVersos } from './es-versos';
import { registrar } from './idioma.svelte';

export type { TextosVersos } from './es-versos';

export const textosVersos = registrar(esVersos, {
  en: () => import('./en-versos').then((m) => m.enVersos),
  pt: () => import('./pt-versos').then((m) => m.ptVersos)
});
