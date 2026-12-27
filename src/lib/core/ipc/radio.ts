/**
 * El puente de la radio (ADR-021), del locutor (ADR-022) y de los extras del
 * reproductor que se usan desde vistas diferidas: el temporizador de sueño y
 * las secciones para el bucle del karaoke. Solo lo importan módulos que se
 * cargan aparte (`check-paquete`).
 */

import type {
  AjustesEmisora,
  BusquedaVivo,
  Emisora,
  EmisoraVivo,
  EstructuraVisible,
  IdAgregado,
  OrigenEmisora,
  Parrilla,
  RespuestaConversacion,
  Sueno,
  TituloGuardado,
  TramoSeccion,
  VozDisponible
} from '#lib/bindings/index.ts';

import { call } from './index';

export type {
  AjustesEmisora,
  BusquedaVivo,
  Emisora,
  EmisoraVivo,
  EstructuraVisible,
  OrigenEmisora,
  Parrilla,
  RespuestaConversacion,
  Sueno,
  TituloGuardado,
  TramoSeccion,
  VozDisponible
};

/** El desfase horario del equipo en minutos (positivo al este de UTC). */
function desfaseLocal(): number {
  return -new Date().getTimezoneOffset();
}

// --- Emisoras propias -----------------------------------------------------

export function radioEmisoras(): Promise<Emisora[]> {
  return call<Emisora[]>('radio_emisoras');
}

export function radioGenerar(): Promise<Emisora[]> {
  return call<Emisora[]>('radio_generar');
}

export function radioConvertir(origen: OrigenEmisora, id: number): Promise<Emisora> {
  return call<Emisora>('radio_convertir', { origen, id });
}

export function radioCancionesParaEmisora(origen: OrigenEmisora, id: number): Promise<number> {
  return call<number>('radio_canciones_para_emisora', { origen, id });
}

export function radioAjustar(id: number, ajustes: AjustesEmisora): Promise<Emisora> {
  return call<Emisora>('radio_ajustar', { id, ajustes });
}

export function radioBorrar(id: number): Promise<void> {
  return call<void>('radio_borrar', { id });
}

export function radioSintonizar(id: number): Promise<void> {
  return call<void>('radio_sintonizar', { id, desfaseMin: desfaseLocal() });
}

export function radioSalir(): Promise<void> {
  return call<void>('radio_salir');
}

export function radioParrilla(id: number, antes: number, despues: number): Promise<Parrilla> {
  return call<Parrilla>('radio_parrilla', { id, desfaseMin: desfaseLocal(), antes, despues });
}

// --- Radio en vivo ---------------------------------------------------------

export function radioVivoBuscar(busqueda: BusquedaVivo): Promise<EmisoraVivo[]> {
  return call<EmisoraVivo[]>('radio_vivo_buscar', { busqueda });
}

export function radioVivoFavoritas(): Promise<EmisoraVivo[]> {
  return call<EmisoraVivo[]>('radio_vivo_favoritas');
}

export function radioVivoFavorita(uuid: string, favorita: boolean): Promise<void> {
  return call<void>('radio_vivo_favorita', { uuid, favorita });
}

export function radioVivoSintonizar(uuid: string): Promise<void> {
  return call<void>('radio_vivo_sintonizar', { uuid });
}

export function radioGuardarTitulo(titulo: string, emisora: string): Promise<void> {
  return call<void>('radio_guardar_titulo', { titulo, emisora });
}

export function radioTitulosGuardados(): Promise<TituloGuardado[]> {
  return call<TituloGuardado[]>('radio_titulos_guardados');
}

// --- Locutor --------------------------------------------------------------

export function locutorVoces(): Promise<VozDisponible[]> {
  return call<VozDisponible[]>('locutor_voces');
}

/** Dice una frase de prueba; devuelve cuánto dura (ms). Solo suena una a la vez. */
export function locutorProbar(voz: IdAgregado): Promise<number> {
  return call<number>('locutor_probar', { voz });
}

/** La voz principal: dedicatorias, avisos y emisoras sin voz propia. */
export function locutorFijarPrincipal(voz: IdAgregado): Promise<void> {
  return call<void>('locutor_fijar_principal', { voz });
}

export function locutorInstalar(voz: IdAgregado): Promise<void> {
  return call<void>('locutor_instalar', { voz });
}

/** Quita una voz; la descarga automática no la vuelve a traer. */
export function locutorQuitar(voz: IdAgregado): Promise<void> {
  return call<void>('locutor_quitar', { voz });
}

/** Descarga las voces del idioma de la aplicación que falten (si hay permiso). */
export function locutorPreparar(): Promise<void> {
  return call<void>('locutor_preparar');
}

// --- Extras del reproductor -------------------------------------------------

export function reproductorSecciones(pistaId: number): Promise<EstructuraVisible> {
  return call<EstructuraVisible>('reproductor_secciones', { pistaId });
}

export function reproductorSueno(modo: Sueno | null): Promise<void> {
  return call<void>('reproductor_sueno', { modo });
}

// --- DJ conversacional y locutor del DJ ------------------------------------

/** Una pregunta u orden sobre la biblioteca, con lo que suena de referencia. */
export function djConversar(texto: string, sonando: number | null): Promise<RespuestaConversacion> {
  return call<RespuestaConversacion>('dj_conversar', { texto, sonando });
}
