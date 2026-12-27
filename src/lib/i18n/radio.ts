/**
 * Punto de entrada a los textos de la radio y de los extras de la 1.1. Solo
 * lo importan vistas diferidas.
 */
import { esRadio } from './es-radio';
import { registrar } from './idioma.svelte';

export type { TextosRadio } from './es-radio';

export const textosRadio = registrar(esRadio, {
  en: () => import('./en-radio').then((m) => m.enRadio),
  pt: () => import('./pt-radio').then((m) => m.ptRadio)
});
