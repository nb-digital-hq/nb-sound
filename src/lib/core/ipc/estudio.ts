/**
 * El puente de Studio (ADR-025). Solo lo importan módulos que se cargan aparte
 * (`check-paquete`).
 */

import type {
  BandaEq,
  Cadena,
  CancionConVersiones,
  ClaseRegla,
  Correccion,
  Creando,
  EstadoEstudio,
  EstadoMesa,
  EstadoReglas,
  EstiloEstudio,
  EstiloVersion,
  Formato,
  Guardable,
  Medidores,
  ModoEspacio,
  Pedido,
  Proyecto,
  Receta,
  Sonido,
  SonidoBase,
  SonidoDeRegla,
  TipoBanda,
  TipoSala,
  Tramo,
  Version
} from '#lib/bindings/index.ts';

import { call, escuchar, type PistaResumen, pistasResumen } from './index';

export type {
  BandaEq,
  Cadena,
  CancionConVersiones,
  ClaseRegla,
  Creando,
  EstadoEstudio,
  EstadoMesa,
  EstadoReglas,
  EstiloEstudio,
  EstiloVersion,
  Formato,
  Medidores,
  ModoEspacio,
  Proyecto,
  Receta,
  Sonido,
  SonidoBase,
  SonidoDeRegla,
  TipoBanda,
  TipoSala,
  Version
};

export function estudioEstado(): Promise<EstadoEstudio> {
  return call<EstadoEstudio>('estudio_estado');
}

/** Pone un sonido y lo recuerda. */
export function estudioPoner(sonido: Sonido): Promise<void> {
  return call<void>('estudio_poner', { sonido });
}

/** Lo que se oye mientras se arrastra: no se guarda. */
export function estudioProbar(sonido: Sonido): Promise<void> {
  return call<void>('estudio_probar', { sonido });
}

export function estudioCurva(cadena: Cadena, hz: readonly number[]): Promise<number[]> {
  return call<number[]>('estudio_curva', { cadena, hz });
}

export function estudioMirar(si: boolean): Promise<void> {
  return call<void>('estudio_mirar', { si });
}

export function estudioMedidores(): Promise<Medidores> {
  return call<Medidores>('estudio_medidores');
}

export function estudioGuardar(nombre: string, que: Guardable): Promise<number> {
  return call<number>('estudio_guardar', { nombre, que });
}

export function estudioOlvidar(id: number): Promise<void> {
  return call<void>('estudio_olvidar', { id });
}

export function estudioReglas(): Promise<EstadoReglas> {
  return call<EstadoReglas>('estudio_reglas');
}

/** Sin sonido, quita la regla. */
export function estudioRegla(
  clase: ClaseRegla,
  clave: string,
  sonido: SonidoDeRegla | null
): Promise<void> {
  return call<void>('estudio_regla', { clase, clave, sonido });
}

/** Cambió la salida, el género de lo que suena o el sonido que se puso solo. */
export function alCambiarElAutomatico(hacer: () => void) {
  return escuchar<null>('estudio:automatico', hacer);
}

export function estudioCorreccion(): Promise<Correccion | null> {
  return call<Correccion | null>('estudio_correccion');
}

export function estudioEstilos(pista: number | null): Promise<EstiloEstudio[]> {
  return call<EstiloEstudio[]>('estudio_estilos', { pista });
}

export function versionesPedir(
  pistas: readonly number[],
  nombre: string,
  que: { estilo?: EstiloVersion; receta?: Receta }
): Promise<Pedido> {
  return call<Pedido>('versiones_pedir', {
    pistas,
    nombre,
    estilo: que.estilo ?? null,
    receta: que.receta ?? null
  });
}

/**
 * La canción de la que sale una pista: ella misma si no es una versión, y `null` si
 * su original ya no está. De una versión no se saca otra.
 */
export async function laOriginal(p: PistaResumen): Promise<PistaResumen | null> {
  const id = await call<number | null>('versiones_original', { pista: p.id });
  if (id === null || id === p.id) return id === null ? null : p;
  return (await pistasResumen([id]))[0] ?? null;
}

/** Las canciones que tienen versiones, de la más reciente a la más antigua. */
export function versionesCanciones(): Promise<CancionConVersiones[]> {
  return call<CancionConVersiones[]>('versiones_canciones');
}

export function versionesListar(origen: number | null = null): Promise<Version[]> {
  return call<Version[]>('versiones_listar', { origen });
}

export function versionesProgreso(): Promise<Creando | null> {
  return call<Creando | null>('versiones_progreso');
}

export function versionesQuitar(id: number): Promise<void> {
  return call<void>('versiones_quitar', { id });
}

export function versionesReintentar(id: number): Promise<void> {
  return call<void>('versiones_reintentar', { id });
}

export function alAvanzarUnaVersion(cada: (c: Creando) => void) {
  return escuchar<Creando>('versiones:progreso', cada);
}

/** Cambió la lista; con la canción si se añadió una a la biblioteca. */
export function alCambiarLasVersiones(cada: (pista: number | null) => void) {
  return escuchar<number | null>('versiones:cambio', cada);
}

/** Studio y el modo músico comparten la mesa: cerrar y abrir seguidos van en orden. */
let cerrando: Promise<unknown> = Promise.resolve();

/** Abre una canción en la mesa; la primera vez la separa en pistas. */
export async function mesaAbrir(pista: number, receta: Receta): Promise<Proyecto> {
  await cerrando;
  return call<Proyecto>('mesa_abrir', { pista, receta });
}

export function mesaCerrar(): Promise<void> {
  const cierre = call<void>('mesa_cerrar');
  cerrando = cierre.catch(() => undefined);
  return cierre;
}

export function mesaReceta(pista: number, receta: Receta, repetir: Tramo | null): Promise<void> {
  return call<void>('mesa_receta', { pista, receta, repetir });
}

export function mesaTocar(pista: number, si: boolean): Promise<void> {
  return call<void>('mesa_tocar', { pista, si });
}

export function mesaBuscar(pista: number, seg: number): Promise<void> {
  return call<void>('mesa_buscar', { pista, seg });
}

export function mesaEstado(pista: number): Promise<EstadoMesa> {
  return call<EstadoMesa>('mesa_estado', { pista });
}

/** De 0 a 1, mientras se separa la canción que se abre. */
export function alAbrirLaMesa(cada: (avance: number) => void) {
  return escuchar<number>('mesa:avance', cada);
}

/** `false` si se cerró el diálogo sin elegir dónde. */
export function estudioExportar(
  pista: number,
  nombre: string,
  receta: Receta,
  formato: Formato
): Promise<boolean> {
  return call<boolean>('estudio_exportar', { pista, nombre, receta, formato });
}

export function estudioExportarCancelar(): Promise<void> {
  return call<void>('estudio_exportar_cancelar');
}

export function alExportar(cada: (avance: number) => void) {
  return escuchar<number>('estudio:exportando', cada);
}
