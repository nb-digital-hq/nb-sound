/**
 * El puente de la búsqueda por letra (ADR-024). Solo lo importan módulos que se
 * cargan aparte (`check-paquete`).
 */

import type {
  CancionPorLetra,
  Emisora,
  EstadoVersos,
  FiltrosVersos,
  Intencion,
  NivelEnergia,
  PistaResumen,
  ResultadoVersos,
  Tema,
  TemaResumen,
  VersoHallado
} from '#lib/bindings/index.ts';

import { call, escuchar } from './index';

export type {
  CancionPorLetra,
  EstadoVersos,
  FiltrosVersos,
  Intencion,
  NivelEnergia,
  ResultadoVersos,
  Tema,
  TemaResumen,
  VersoHallado
};

export function versosEstado(): Promise<EstadoVersos> {
  return call<EstadoVersos>('versos_estado');
}

export function versosBuscar(consulta: string, filtros: FiltrosVersos): Promise<ResultadoVersos> {
  return call<ResultadoVersos>('versos_buscar', { consulta, filtros });
}

export function versosTemas(): Promise<TemaResumen[]> {
  return call<TemaResumen[]>('versos_temas');
}

export function versosDeTema(tema: Tema, filtros: FiltrosVersos): Promise<PistaResumen[]> {
  return call<PistaResumen[]>('versos_de_tema', { tema, filtros });
}

export function versosEmisora(tema: Tema, nombre: string): Promise<Emisora> {
  return call<Emisora>('versos_emisora', { tema, nombre });
}

/** El índice avanzó o cambió. */
export function alCambiarLosVersos(cada: () => void) {
  return escuchar<null>('versos:cambio', () => cada());
}
