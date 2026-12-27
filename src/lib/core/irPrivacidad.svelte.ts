/**
 * «Ir a privacidad»: lo que necesita un permiso de red lleva directo a Ajustes >
 * Privacidad y servicios en línea, con el ajuste concreto resaltado. La sección
 * queda como la última vista de Ajustes (`estadoAjustes`), igual que si se
 * hubiera elegido a mano.
 */

import { estadoAjustes } from '#lib/core/estadoVistas.svelte.ts';
import type { Servicio } from '#lib/core/ipc/index.ts';
import { goto } from '$app/navigation';

/** El interruptor general o el de un servicio. */
export type AjustePrivacidad = 'general' | Servicio;

/** El ajuste que la sección debe resaltar al pintarse; ella lo consume. */
export const resaltePrivacidad = $state<{ ajuste: AjustePrivacidad | null }>({ ajuste: null });

export function irAPrivacidad(ajuste: AjustePrivacidad = 'general'): Promise<void> {
  estadoAjustes.seccion = 'privacidad';
  resaltePrivacidad.ajuste = ajuste;
  return goto('/ajustes');
}
