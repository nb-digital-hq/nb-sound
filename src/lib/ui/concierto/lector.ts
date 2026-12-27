/**
 * Lee el guion de una canción en un instante: qué suena, qué golpe acaba de caer
 * y en qué momento va. De aquí salen los gestos de la banda, las luces y el
 * público; la escena no calcula nada del audio.
 */
import type { Guion, Momento } from '#lib/bindings/index.ts';

/** Valores por segundo de cada envolvente (`concierto/guion.rs`). */
const POR_SEG = 20;

export type Envolvente = 'voz' | 'bajo' | 'otros' | 'bateria' | 'energia';
export type Golpe = 'bombo' | 'caja' | 'platos';

/** El último índice con `v[i] <= t`, o -1. */
export function anterior(v: readonly number[], t: number): number {
  let a = 0;
  let b = v.length;
  while (a < b) {
    const m = (a + b) >> 1;
    if ((v[m] as number) <= t) a = m + 1;
    else b = m;
  }
  return a - 1;
}

export interface Pulso {
  /** De 0 (el golpe) a 1 (el siguiente). */
  fase: number;
  numero: number;
  /** Segundos. */
  dura: number;
}

export class Lector {
  constructor(readonly guion: Guion) {}

  valor(que: Envolvente, t: number): number {
    const s = this.guion[que];
    const x = Math.max(0, t * POR_SEG - 0.5);
    const i = Math.floor(x);
    if (i >= s.length) return 0;
    const a = (s.charCodeAt(i) - 48) / 63;
    const b = i + 1 < s.length ? (s.charCodeAt(i + 1) - 48) / 63 : a;
    return a + (b - a) * (x - i);
  }

  /** Segundos desde el último golpe y hasta el próximo. */
  golpe(que: Golpe, t: number): { desde: number; hasta: number } {
    const v = this.guion[que];
    const i = anterior(v, t);
    return {
      desde: i >= 0 ? t - (v[i] as number) : Number.POSITIVE_INFINITY,
      hasta: i + 1 < v.length ? (v[i + 1] as number) - t : Number.POSITIVE_INFINITY
    };
  }

  pulso(t: number): Pulso {
    const v = this.guion.pulsos;
    const i = anterior(v, t);
    const a = v[i];
    const b = v[i + 1];
    if (a !== undefined && b !== undefined && b - a < 2) {
      return { fase: (t - a) / (b - a), numero: i, dura: b - a };
    }
    return pulsoLibre(t, this.guion.bpm);
  }

  compas(t: number): number {
    return anterior(this.guion.compases, t);
  }

  momento(t: number): { momento: Momento; indice: number } | null {
    const i = this.guion.momentos.findIndex((m) => t >= m.desde && t < m.hasta);
    const m = this.guion.momentos[i];
    return m ? { momento: m, indice: i } : null;
  }
}

/** Un pulso inventado, para cuando la canción no marca ninguno. */
export function pulsoLibre(t: number, bpm: number | null): Pulso {
  const dura = 60 / (bpm ?? 100);
  const n = Math.floor(t / dura);
  return { fase: t / dura - n, numero: n, dura };
}
