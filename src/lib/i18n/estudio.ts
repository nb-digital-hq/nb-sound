/** Punto de entrada a los textos de Studio. Solo lo importan vistas diferidas. */
import { esEstudio } from './es-estudio';
import { registrar } from './idioma.svelte';

export type { TextosEstudio } from './es-estudio';

export const textosEstudio = registrar(esEstudio, {
  en: () => import('./en-estudio').then((m) => m.enEstudio),
  pt: () => import('./pt-estudio').then((m) => m.ptEstudio)
});
