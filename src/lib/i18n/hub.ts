/** Punto de entrada a los textos del acceso de NB Hub, cargados a demanda. */
import { esHub } from './es-hub';
import { registrar } from './idioma.svelte';

export type { TextosHub } from './es-hub';

export const textosHub = registrar(esHub, {
  en: () => import('./en-hub').then((m) => m.enHub),
  pt: () => import('./pt-hub').then((m) => m.ptHub)
});
