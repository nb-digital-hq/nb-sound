/** Punto de entrada a los textos de la suite NB Digital, cargados a demanda. */
import { esSuite } from './es-suite';
import { registrar } from './idioma.svelte';

export type { TextosSuite } from './es-suite';

export const textosSuite = registrar(esSuite, {
  en: () => import('./en-suite').then((m) => m.enSuite),
  pt: () => import('./pt-suite').then((m) => m.ptSuite)
});
