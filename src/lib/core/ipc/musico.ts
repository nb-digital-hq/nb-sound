/**
 * El puente del modo músico (ADR-026). Solo lo importan módulos que se cargan
 * aparte (`check-paquete`).
 */

import type {
  Acorde,
  AcordeEnTiempo,
  ArchivoMusico,
  CompasNotado,
  CorreccionMusico,
  EstadoMusico,
  Evento,
  Figura,
  Hoja,
  LecturaTempo,
  Metrica,
  Parte,
  PreparandoMusico,
  TipoAcorde,
  Tonalidad
} from '#lib/bindings/index.ts';

import { call, escuchar } from './index';

export type {
  Acorde,
  AcordeEnTiempo,
  ArchivoMusico,
  CompasNotado,
  CorreccionMusico,
  EstadoMusico,
  Evento,
  Figura,
  Hoja,
  LecturaTempo,
  Metrica,
  Parte,
  PreparandoMusico,
  TipoAcorde,
  Tonalidad
};

export function musicoEstado(): Promise<EstadoMusico> {
  return call<EstadoMusico>('musico_estado');
}

/** Prepara canciones. Con `urgente`, la abierta pasa delante. */
export function musicoPedir(pistas: readonly number[], urgente = false): Promise<number> {
  return call<number>('musico_pedir', { pistas, urgente });
}

export function musicoCancelar(): Promise<void> {
  return call<void>('musico_cancelar');
}

/** `null` si aún no se ha preparado. */
export function musicoHoja(pista: number, semitonos: number): Promise<Hoja | null> {
  return call<Hoja | null>('musico_hoja', { pista, semitonos });
}

/** Con `cuerdas` (de la más aguda a la más grave), también dónde se toca. */
export function musicoParte(
  pista: number,
  parte: Parte,
  semitonos: number,
  cuerdas: readonly number[] | null
): Promise<CompasNotado[]> {
  return call<CompasNotado[]>('musico_parte', { pista, parte, semitonos, cuerdas });
}

export function musicoCorregir(pista: number, correccion: CorreccionMusico): Promise<void> {
  return call<void>('musico_corregir', { pista, correccion });
}

/** `false` si se cerró el diálogo sin elegir dónde. */
export function musicoExportar(
  pista: number,
  archivo: ArchivoMusico,
  partes: readonly Parte[],
  semitonos: number
): Promise<boolean> {
  return call<boolean>('musico_exportar', { pista, archivo, partes, semitonos });
}

export function musicoExportarTexto(pista: number, texto: string): Promise<boolean> {
  return call<boolean>('musico_exportar_texto', { pista, texto });
}

/** Cada página, un JPEG en base 64. */
export function musicoExportarPdf(pista: number, paginas: readonly string[]): Promise<boolean> {
  return call<boolean>('musico_exportar_pdf', { pista, paginas });
}

export function alPrepararMusico(cada: (p: PreparandoMusico) => void) {
  return escuchar<PreparandoMusico>('musico:progreso', cada);
}

/** Cambió lo que se sabe de una canción, o la cola. */
export function alCambiarMusico(cada: (pista: number | null) => void) {
  return escuchar<number | null>('musico:cambio', cada);
}

/** El metrónomo de la mesa: los pulsos, en segundos de la canción. */
export function mesaMetronomo(
  pista: number,
  pulsos: readonly number[],
  compas: number,
  volumen: number,
  cuenta: number
): Promise<void> {
  return call<void>('mesa_metronomo', { pista, pulsos, compas, volumen, cuenta });
}
