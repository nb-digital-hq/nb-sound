/**
 * Lo que NB Hub administra de esta copia de NB Sound, para que Ajustes delegue en
 * NB Hub en vez de ofrecer dos mandos para lo mismo.
 *
 * - `gestionada`: NB Hub instaló esta copia y la actualiza (ADR-015).
 * - `vinculada`: NB Hub tiene una autorización recordada y vigente (ADR-017).
 *
 * Sin NB Hub, los dos valen `false` y Ajustes funciona de forma autónoma. Ante un
 * fallo al consultar, también: nunca se esconde un control por una duda.
 */
import { alCambiarEnlaceHub, estadoEnlaceHub } from './ipc/hub.ts';

export const vinculoHub = $state({ gestionada: false, vinculada: false });

/** Lo que NB Hub hace por NB Sound solo cuando la instala y además la tiene vinculada. */
export function hubAdministra(): boolean {
  return vinculoHub.gestionada && vinculoHub.vinculada;
}

/** Sigue los cambios del enlace mientras la vista que lo pide está abierta. */
export function seguirVinculoHub(): () => void {
  let activo = true;
  let revision = 0;
  let soltar: (() => void) | undefined;
  const cargar = async () => {
    const actual = ++revision;
    try {
      const e = await estadoEnlaceHub();
      if (!activo || actual !== revision) return;
      vinculoHub.gestionada = e.gestionada;
      vinculoHub.vinculada = e.vinculada;
    } catch {
      if (!activo || actual !== revision) return;
      vinculoHub.gestionada = false;
      vinculoHub.vinculada = false;
    }
  };
  void alCambiarEnlaceHub(() => void cargar())
    .then((s) => {
      if (activo) soltar = s;
      else s();
    })
    .catch(() => {});
  void cargar();
  return () => {
    activo = false;
    soltar?.();
  };
}
