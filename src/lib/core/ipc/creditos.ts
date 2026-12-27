/**
 * El puente de los créditos y de quién canta cada parte (ADR-028). Solo lo importan
 * módulos que se cargan aparte (`check-paquete`).
 */

import type {
  ColaVoces,
  Credito,
  CreditoAlbum,
  CreditosPista,
  GrupoPistas,
  PapelCredito,
  ParteCantada,
  PedidoVoces,
  QuienCanta
} from '#lib/bindings/index.ts';

import { call, escuchar } from './index';

export type {
  ColaVoces,
  Credito,
  CreditoAlbum,
  CreditosPista,
  GrupoPistas,
  PapelCredito,
  ParteCantada,
  PedidoVoces,
  QuienCanta
};

export function creditosPista(pista: number): Promise<CreditosPista> {
  return call<CreditosPista>('creditos_pista', { pista });
}

export function creditosAlbum(album: number): Promise<CreditoAlbum[]> {
  return call<CreditoAlbum[]>('creditos_album', { album });
}

export function creditosCorregir(pista: number, creditos: readonly Credito[]): Promise<void> {
  return call<void>('creditos_corregir', { pista, creditos });
}

/** Los busca ahora en MusicBrainz; dice si encontró algo. */
export function creditosBuscar(pista: number): Promise<boolean> {
  return call<boolean>('creditos_buscar', { pista });
}

export function quienCanta(pista: number): Promise<QuienCanta | null> {
  return call<QuienCanta | null>('quien_canta', { pista });
}

/** Lo que marca la persona. Sin personas, se olvida. */
export function quienCantaCorregir(
  pista: number,
  personas: readonly string[],
  partes: readonly ParteCantada[]
): Promise<void> {
  return call<void>('quien_canta_corregir', { pista, personas, partes });
}

/** Lo pone en la cola: separar cada canción tarda minutos y sigue aunque se cierre. */
export function quienCantaPedir(grupo: GrupoPistas): Promise<PedidoVoces> {
  return call<PedidoVoces>('quien_canta_pedir', { grupo });
}

export function quienCantaCola(): Promise<ColaVoces> {
  return call<ColaVoces>('quien_canta_cola');
}

/** Sin canción, vacía la cola. */
export function quienCantaCancelar(pista: number | null): Promise<void> {
  return call<void>('quien_canta_cancelar', { pista });
}

export function quienCantaPausar(pausar: boolean): Promise<void> {
  return call<void>('quien_canta_pausar', { pausar });
}

export function quienCantaReintentar(): Promise<number> {
  return call<number>('quien_canta_reintentar');
}

/** Una canción avanza, o ya acabó (bien, mal o corregida a mano). */
export function alCambiarQuienCanta(cada: (pista: number, acabo: boolean) => void) {
  return escuchar<[number, boolean]>('quien-canta:cambio', ([p, a]) => cada(p, a));
}
