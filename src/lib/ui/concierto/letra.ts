/** La letra que canta la pantalla del concierto: línea y palabras según el tiempo. */
import type { Letra } from '#lib/core/ipc/index.ts';
import type { LetraPreparada } from '#lib/core/ipc/letras.ts';

import {
  inicioLinea,
  iniciosPalabras,
  type LineaTiempo,
  lineaEn,
  palabrasEn
} from '../letras/tiempos';

export interface LineaPantalla extends LineaTiempo {
  finMs: number | null;
  /** Los de `palabras`, uno a uno y sin espacios dentro. */
  textos: string[];
}

export interface VersoEnPantalla {
  textos: string[];
  /** Cuántas palabras van cantadas; con decimales, la que suena va a medias. */
  cantado: number;
  siguiente: string;
  /** Cuándo se canta, para saber de quién es. */
  desdeMs: number;
  hastaMs: number;
}

/** Cuánto sigue un verso en pantalla cuando el próximo tarda. */
const PAUSA_MS = 7000;

export function lineasDe(letra: Letra | null, preparada: LetraPreparada | null): LineaPantalla[] {
  if (preparada && preparada.lineas.length > 0) {
    const porPalabra = preparada.granularidad === 'palabra';
    return preparada.lineas
      .map((l) => {
        const trozos = l.palabras.flatMap((p) =>
          p.texto
            .split(/\s+/)
            .filter(Boolean)
            .map((texto) => ({ texto, inicioMs: p.inicioMs, finMs: p.finMs }))
        );
        return {
          inicioMs: l.inicioMs,
          finMs: l.finMs,
          palabras: porPalabra ? trozos.map(({ inicioMs, finMs }) => ({ inicioMs, finMs })) : [],
          textos: trozos.map((p) => p.texto)
        };
      })
      .filter((l) => inicioLinea(l) !== null);
  }
  return (letra?.sincronizada ?? []).map((l) => ({
    inicioMs: l.ms,
    finMs: null,
    palabras: [],
    textos: l.texto.split(/\s+/).filter(Boolean)
  }));
}

/**
 * Lo cantado de un verso. Con tiempo por palabra, el de cada una; sin él, el verso
 * avanza a lo largo de lo que dura, como en la vista de Letras.
 */
function cantadoDe(ms: number, l: LineaPantalla, inicio: number, llega: number): number {
  const fin = l.finMs ?? Math.min(llega, inicio + PAUSA_MS);
  const parte = (desde: number, hasta: number) =>
    Math.min(1, Math.max(0, (ms - desde) / Math.max(1, hasta - desde)));
  if (l.palabras.every((p) => p.inicioMs === null)) return parte(inicio, fin) * l.textos.length;
  const { hasta } = palabrasEn(ms, l);
  if (hasta < 0) return 0;
  const inicios = iniciosPalabras(l);
  const desde = inicios[hasta] ?? inicio;
  return hasta + parte(desde, l.palabras[hasta]?.finMs ?? inicios[hasta + 1] ?? fin);
}

export function versoEn(ms: number, lineas: LineaPantalla[]): VersoEnPantalla | null {
  const k = lineaEn(ms, lineas);
  const l = lineas[k];
  const proxima = lineas[k + 1];
  const siguiente = proxima?.textos.join(' ') ?? '';
  const llega = proxima
    ? (inicioLinea(proxima) ?? Number.POSITIVE_INFINITY)
    : Number.POSITIVE_INFINITY;
  if (!l || l.textos.length === 0) {
    return llega - ms < 2500 && siguiente
      ? { textos: [], cantado: 0, siguiente, desdeMs: ms, hastaMs: ms }
      : null;
  }
  const inicio = inicioLinea(l) ?? 0;
  const fin = l.palabras.at(-1)?.finMs ?? inicio + PAUSA_MS;
  if (ms > fin + 2500 && llega - ms > 2500) return null;
  return {
    textos: l.textos,
    cantado: cantadoDe(ms, l, inicio, llega),
    siguiente,
    desdeMs: inicio,
    hastaMs: Math.max(inicio + 1, Math.min(fin, llega))
  };
}
