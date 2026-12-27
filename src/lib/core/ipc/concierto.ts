/**
 * El puente del concierto virtual (ADR-027). Solo lo importan módulos que se
 * cargan aparte (`check-paquete`).
 */
import type {
  AireArtista,
  ArtistaConcierto,
  BandaConcierto,
  Cartel,
  Escenario,
  Guion,
  LucesConcierto,
  PreparandoConcierto,
  VistaConcierto
} from '#lib/bindings/index.ts';

import { call, escuchar } from './index';

/** Los artistas con canciones para tocar, de más a menos. */
export function conciertoArtistas(busca: string, limite: number): Promise<ArtistaConcierto[]> {
  return call<ArtistaConcierto[]>('concierto_artistas', { busca, limite });
}

/** Cuánto puede durar un concierto suyo, en minutos y de menos a más; lo último es todo. */
export function conciertoDuraciones(artistas: readonly number[]): Promise<number[]> {
  return call<number[]>('concierto_duraciones', { artistas });
}

/** Arma el cartel: con un artista es un concierto; con más, un festival. */
export function conciertoArmar(
  artistas: readonly number[],
  minutos: number,
  escenario: Escenario | null,
  /** De qué salen los escenarios al azar. */
  semilla: number
): Promise<Cartel> {
  return call<Cartel>('concierto_armar', { artistas, minutos, escenario, semilla });
}

export function conciertoEmpezar(
  cartel: Cartel,
  publico: number,
  presenta: boolean,
  vista: VistaConcierto
): Promise<void> {
  return call<void>('concierto_empezar', { cartel, publico, presenta, vista });
}

/** El cartel del concierto en marcha. */
export function conciertoCartel(): Promise<Cartel | null> {
  return call<Cartel | null>('concierto_cartel');
}

/** El guion de una canción, si ya está. */
export function conciertoGuion(pista: number): Promise<Guion | null> {
  return call<Guion | null>('concierto_guion', { pista });
}

export function conciertoIr(indice: number): Promise<void> {
  return call<void>('concierto_ir', { indice });
}

export function conciertoPublico(volumen: number): Promise<void> {
  return call<void>('concierto_publico', { volumen });
}

export function conciertoSalir(): Promise<void> {
  return call<void>('concierto_salir');
}

/** Cuántas de estas canciones tienen ya su guion completo. */
export function conciertoListas(pistas: readonly number[]): Promise<number> {
  return call<number>('concierto_listas', { pistas });
}

export function conciertoPreparar(pistas: readonly number[]): Promise<void> {
  return call<void>('concierto_preparar', { pistas });
}

export function conciertoParar(): Promise<void> {
  return call<void>('concierto_parar');
}

export function conciertoPreparando(): Promise<PreparandoConcierto | null> {
  return call<PreparandoConcierto | null>('concierto_preparando');
}

/** La banda que se guardó para un artista; `null`, la propuesta. */
export function conciertoBanda(artista: number): Promise<BandaConcierto | null> {
  return call<BandaConcierto | null>('concierto_banda', { artista });
}

/** Los rasgos de quien canta para su personaje, esté o no en la biblioteca. */
export function conciertoAire(nombre: string): Promise<AireArtista> {
  return call<AireArtista>('concierto_aire', { nombre });
}

export function conciertoGuardarBanda(
  artista: number,
  banda: BandaConcierto | null
): Promise<void> {
  return call<void>('concierto_guardar_banda', { artista, banda });
}

/** Lo que hacen los móviles de la fiesta; `null` las apaga. */
export function conciertoLuces(luces: LucesConcierto | null): Promise<void> {
  return call<void>('concierto_luces', { luces });
}

export function alPrepararConcierto(cada: (p: PreparandoConcierto | null) => void) {
  return escuchar<PreparandoConcierto | null>('concierto:progreso', cada);
}

/** Llegó el guion de una pista, o uno mejor. */
export function alLlegarGuion(cada: (pista: number) => void) {
  return escuchar<number>('concierto:guion', cada);
}
