/** Punto de entrada a los textos del concierto. Solo lo importan vistas diferidas. */
import { esConcierto } from './es-concierto';
import { registrar } from './idioma.svelte';

export type { TextosConcierto } from './es-concierto';

export const textosConcierto = registrar(esConcierto, {
  en: () => import('./en-concierto').then((m) => m.enConcierto),
  pt: () => import('./pt-concierto').then((m) => m.ptConcierto)
});
