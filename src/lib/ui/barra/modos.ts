/**
 * Qué barra de reproducción toca según lo que suena (docs/design/ui-conventions.md,
 * «Barras contextuales»).
 *
 * Cada modo enseña solo lo que el motor admite en él: la radio propia es un reloj
 * (no se busca ni se salta; pausar y reanudar vuelve al directo), la radio en vivo
 * es un flujo sin duración, el DJ Privado salta mezclando y valora pistas, y un
 * mashup se busca pero no tiene anterior ni siguiente. Lo que el motor ignora o
 * lo que sacaría de ese modo (aleatorio, repetición, cola, karaoke) no se ofrece.
 */
import type { Instantanea } from '#lib/bindings/Instantanea.ts';

export type ModoBarra = 'normal' | 'radio' | 'vivo' | 'dj' | 'mashup' | 'ciego';

/** Los controles de la barra que pueden aparecer o no según el modo. */
export interface ControlesBarra {
  /** Aleatorio y repetición, a los lados del grupo central. */
  aleatorioYRepetir: boolean;
  /** Anterior y siguiente. */
  saltos: boolean;
  /** El deslizador del progreso deja buscar. */
  buscar: boolean;
  /** Hay progreso que enseñar (un flujo en vivo no tiene duración). */
  progreso: boolean;
  cola: boolean;
  karaoke: boolean;
  modoSeguro: boolean;
  letras: boolean;
}

type Base = Pick<Instantanea, 'dj' | 'ciego' | 'mashupId' | 'radio'>;

/** El modo de la barra para una instantánea. La radio y el mashup mandan sobre el DJ. */
export function modoBarra(i: Base): ModoBarra {
  // Un fragmento de A ciegas manda sobre todo: la partida no se toca desde la barra.
  if (i.ciego) return 'ciego';
  if (i.radio) return i.radio.vivo ? 'vivo' : 'radio';
  if (i.mashupId != null) return 'mashup';
  if (i.dj) return 'dj';
  return 'normal';
}

const CONTROLES: Readonly<Record<ModoBarra, ControlesBarra>> = {
  normal: {
    aleatorioYRepetir: true,
    saltos: true,
    buscar: true,
    progreso: true,
    cola: true,
    karaoke: true,
    modoSeguro: true,
    letras: true
  },
  // El motor descarta saltos y búsquedas en una emisora propia, y cualquier orden
  // de cola, karaoke o Modo seguro deja la radio: nada de eso se ofrece.
  radio: {
    aleatorioYRepetir: false,
    saltos: false,
    buscar: false,
    progreso: true,
    cola: false,
    karaoke: false,
    modoSeguro: false,
    letras: true
  },
  vivo: {
    aleatorioYRepetir: false,
    saltos: false,
    buscar: false,
    progreso: false,
    cola: false,
    karaoke: false,
    modoSeguro: false,
    letras: false
  },
  // En una sesión, siguiente mezcla ya y anterior vuelve a la previa; buscar
  // cancela la mezcla en curso. El karaoke lo maneja la mezcla.
  dj: {
    aleatorioYRepetir: false,
    saltos: true,
    buscar: true,
    progreso: true,
    cola: false,
    karaoke: false,
    modoSeguro: true,
    letras: true
  },
  // A ciegas: el motor solo admite pausar y reanudar el fragmento; saltar,
  // buscar o el karaoke se ignoran y el resto cortaría la partida.
  ciego: {
    aleatorioYRepetir: false,
    saltos: false,
    buscar: false,
    progreso: true,
    cola: false,
    karaoke: false,
    modoSeguro: false,
    letras: false
  },
  mashup: {
    aleatorioYRepetir: false,
    saltos: false,
    buscar: true,
    progreso: true,
    cola: false,
    karaoke: false,
    modoSeguro: false,
    letras: false
  }
};

export function controlesDe(modo: ModoBarra): ControlesBarra {
  return CONTROLES[modo];
}

/** Un salto de `delta` segundos dentro de `[0, duracion]`. */
export function saltar(posicion: number, delta: number, duracion: number): number {
  return Math.min(Math.max(posicion + delta, 0), Math.max(duracion, 0));
}

/** Los temporizadores de sueño que tienen sentido en cada barra: en vivo no hay
 * canciones ni estribillos; la radio propia se despide con su locutor; el DJ
 * acaba la pista (donde empieza la mezcla) o la sesión; un mashup, al acabar. */
export type OpcionSueno = 'minutos' | 'finDeCancion' | 'trasCoro' | 'finDeSesion' | 'despedida';

export function suenosDe(modo: ModoBarra): OpcionSueno[] {
  switch (modo) {
    case 'vivo':
    case 'ciego':
      return ['minutos'];
    case 'radio':
      return ['minutos', 'finDeCancion', 'despedida'];
    case 'dj':
      return ['minutos', 'finDeCancion', 'finDeSesion'];
    case 'mashup':
      return ['minutos', 'finDeCancion'];
    default:
      return ['minutos', 'finDeCancion', 'trasCoro'];
  }
}
