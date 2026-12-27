/**
 * El puente de la suite NB Digital (ADR-023): módulos de NB Hub, almacén único de
 * modelos, copias cifradas y funciones entre apps. Solo lo importa Ajustes, que se
 * carga aparte (`check-paquete`).
 */

import type { EstadoSuite, Puente } from '#lib/bindings/index.ts';

import { call } from './index';

export type { EstadoSuite, Puente };

export function suiteEstado(): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_estado');
}

/** Programa (o anula) mover los agregados al almacén de la suite al reiniciar. */
export function suiteModelosMigrar(programar: boolean): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_modelos_migrar', { programar });
}

export function suitePuente(puente: Puente, activo: boolean): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_puente', { puente, activo });
}

/** Pone la Llave Soberana (con frase) o la quita (sin ella). */
export function suiteLlave(frase: string | null): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_llave', { frase });
}
