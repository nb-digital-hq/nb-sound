/**
 * «Convertir en emisora» (ADR-021): una playlist o un artista con al menos 20
 * canciones pasa a ser una emisora del dial. Con menos se dice cuántas hay.
 */

import {
  type OrigenEmisora,
  radioCancionesParaEmisora,
  radioConvertir
} from '#lib/core/ipc/radio.ts';
import { notificar } from '#lib/core/notificaciones.svelte.ts';
import { textosRadio } from '#lib/i18n/radio.ts';
import { goto } from '$app/navigation';

/** El mínimo de canciones de una emisora (el mismo que comprueba el núcleo). */
export const MINIMO_EMISORA = 20;

export async function convertirEnEmisora(origen: OrigenEmisora, id: number): Promise<void> {
  const t = textosRadio.convertir;
  try {
    const n = await radioCancionesParaEmisora(origen, id);
    if (n < MINIMO_EMISORA) {
      notificar.informacion(t.faltan(n));
      return;
    }
    const e = await radioConvertir(origen, id);
    notificar.exito(t.hecha(e.nombre));
    await goto('/radio');
  } catch {
    notificar.error(t.error);
  }
}
