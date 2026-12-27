/**
 * El puente de las letras con tiempos, el Modo seguro y los ajustes del karaoke
 * (ADR-020). Lo importan la consola de Letras, la vista de reproducción y
 * Ajustes, que se cargan aparte del arranque (`check-paquete`).
 */

import type { UnlistenFn } from '@tauri-apps/api/event';
import type {
  AjustesKaraoke,
  AjustesModoSeguro,
  CategoriaSegura,
  Cobertura,
  ColaTraduccion,
  EfectoSeguro,
  EnColaLetras,
  EstadoLetras,
  EstadoModo,
  EstadoTraduccion,
  FormatoLetra,
  GrupoLetras,
  GrupoPistas,
  IdiomasDeLetra,
  LetraPreparada,
  LineaTemporizada,
  ModeloLetras,
  ModeloWhisper,
  MotoresTraduccion,
  MotorTraduccion,
  Operacion,
  PalabraTemporizada,
  PedidoTraduccion,
  Region,
  SinInstrumental,
  SinPreparar
} from '#lib/bindings/index.ts';

import { call, escuchar } from './index';

export type {
  AjustesKaraoke,
  AjustesModoSeguro,
  CategoriaSegura,
  Cobertura,
  EfectoSeguro,
  EnColaLetras,
  EstadoLetras,
  EstadoModo,
  FormatoLetra,
  GrupoLetras,
  LetraPreparada,
  LineaTemporizada,
  ModeloLetras,
  ModeloWhisper,
  Operacion,
  PalabraTemporizada,
  Region,
  SinInstrumental,
  SinPreparar
};

// --- Consola de Letras -----------------------------------------------------------

export function letrasEstado(): Promise<EstadoLetras> {
  return call<EstadoLetras>('letras_estado');
}

/** Pide preparar (o rehacer) unas pistas. Devuelve cuántas entraron en la cola. */
export function letrasPedir(pistas: number[], operacion: Operacion): Promise<number> {
  return call<number>('letras_pedir', { pistas, operacion });
}

/** Favoritas, una playlist o toda la biblioteca: lo que aún no tiene letra por palabra. */
export function letrasPedirGrupo(grupo: GrupoLetras): Promise<number> {
  return call<number>('letras_pedir_grupo', { grupo });
}

/** Quita de la cola una pista, o todo lo pendiente sin argumento. */
export function letrasCancelar(pista: number | null = null): Promise<void> {
  return call<void>('letras_cancelar', { pista });
}

export function letrasPausar(pausar: boolean): Promise<void> {
  return call<void>('letras_pausar', { pausar });
}

export function letrasReintentar(): Promise<number> {
  return call<number>('letras_reintentar');
}

export function letrasElegirModelo(modelo: ModeloWhisper): Promise<void> {
  return call<void>('letras_elegir_modelo', { modelo });
}

/** El avance de la cola y cuándo una letra queda lista. */
export function alCambiarLasLetras(cada: () => void): Promise<UnlistenFn> {
  return escuchar<null>('letras:cambio', () => cada());
}

// --- Letra preparada -------------------------------------------------------------

export function letraPreparada(pistaId: number): Promise<LetraPreparada | null> {
  return call<LetraPreparada | null>('letra_preparada', { pistaId });
}

export function letraCorregir(pistaId: number, lineas: LineaTemporizada[]): Promise<void> {
  return call<void>('letra_corregir', { pistaId, lineas });
}

/** Guarda una letra pegada y la pone a sincronizar por palabra respetando su
 * texto: con LRC se afinan sus tiempos; en texto plano se sitúa entera. */
export function letraPegar(pistaId: number, texto: string, formato: FormatoLetra): Promise<void> {
  return call<void>('letra_pegar', { pistaId, texto, formato });
}

export function letraBorrar(pistaId: number): Promise<void> {
  return call<void>('letra_borrar', { pistaId });
}

// --- Ajustes del Modo seguro y del karaoke ---------------------------------------

export function modoSeguroAjustes(): Promise<AjustesModoSeguro> {
  return call<AjustesModoSeguro>('modo_seguro_ajustes');
}

/** Devuelve lo que quedó guardado, ya validado. */
export function modoSeguroGuardar(ajustes: AjustesModoSeguro): Promise<AjustesModoSeguro> {
  return call<AjustesModoSeguro>('modo_seguro_guardar', { ajustes });
}

/** Qué palabras de cada línea se ocultan en la vista de letras (índices entre
 * las palabras separadas por espacios). */
export function modoSeguroTapadas(lineas: string[]): Promise<number[][]> {
  return call<number[][]>('modo_seguro_tapadas', { lineas });
}

export function karaokeAjustes(): Promise<AjustesKaraoke> {
  return call<AjustesKaraoke>('karaoke_ajustes');
}

export function karaokeGuardar(ajustes: AjustesKaraoke): Promise<AjustesKaraoke> {
  return call<AjustesKaraoke>('karaoke_guardar', { ajustes });
}

// --- Traducción local de letras ---------------------------------------------------

export type {
  ColaTraduccion,
  EstadoTraduccion,
  GrupoPistas,
  IdiomasDeLetra,
  MotoresTraduccion,
  MotorTraduccion,
  PedidoTraduccion
};

/** La traducción de una letra a `destino` (`null`, el de Ajustes); con `pedir`, se
 * pone en marcha si falta (y, sin letra, se la pide a Letras). */
export function letrasTraduccionAuto(
  pistaId: number,
  destino: string | null,
  pedir: boolean
): Promise<EstadoTraduccion> {
  return call<EstadoTraduccion>('letras_traduccion_auto', { pistaId, idioma: destino, pedir });
}

/** Sin idioma, la quita de la cola en todos. */
export function letrasTraduccionCancelar(pistaId: number, destino: string | null): Promise<void> {
  return call<void>('letras_traduccion_cancelar', { pistaId, idioma: destino });
}

export function traduccionMotores(): Promise<MotoresTraduccion> {
  return call<MotoresTraduccion>('traduccion_motores');
}

export function traduccionElegirMotor(motor: MotorTraduccion): Promise<void> {
  return call<void>('traduccion_elegir_motor', { motor });
}

/** `null`: el idioma de la aplicación. */
export function traduccionElegirDestino(destino: string | null): Promise<void> {
  return call<void>('traduccion_elegir_destino', { idioma: destino });
}

export function traduccionCola(): Promise<ColaTraduccion> {
  return call<ColaTraduccion>('traduccion_cola');
}

export function traduccionPedir(
  grupo: GrupoPistas,
  destino: string | null
): Promise<PedidoTraduccion> {
  return call<PedidoTraduccion>('traduccion_pedir', { grupo, idioma: destino });
}

export function traduccionVaciar(): Promise<void> {
  return call<void>('traduccion_vaciar');
}

export function traduccionPausar(pausar: boolean): Promise<void> {
  return call<void>('traduccion_pausar', { pausar });
}

export function traduccionReintentar(): Promise<number> {
  return call<number>('traduccion_reintentar');
}

/** De qué idioma viene una letra y a cuáles está traducida. */
export function traduccionIdiomas(pistaId: number): Promise<IdiomasDeLetra> {
  return call<IdiomasDeLetra>('traduccion_idiomas', { pistaId });
}

export function traduccionBorrar(pistaId: number, destino: string): Promise<void> {
  return call<void>('traduccion_borrar', { pistaId, idioma: destino });
}

/** El avance de una traducción (con su pista) o un cambio de motor (pista 0). */
export function alCambiarLaTraduccion(cada: (pista: number) => void): Promise<UnlistenFn> {
  return escuchar<number>('traduccion:cambio', (p) => cada(p));
}

/** Guarda la tarjeta PNG de un verso en Descargas; devuelve el nombre del archivo. */
export function letrasGuardarTarjeta(
  png: Uint8Array,
  datos: { titulo: string; artista: string }
): Promise<string> {
  return call<string>('letras_guardar_tarjeta', {
    png: Array.from(png),
    titulo: datos.titulo,
    artista: datos.artista
  });
}
