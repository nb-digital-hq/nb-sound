/**
 * De qué color va cada línea de la letra: el de quien la canta en la fiesta o el de
 * la voz que la canta en la grabación.
 */
import type { KaraokeFiesta, LineaTemporizada, QuienCanta } from '#lib/bindings/index.ts';
import type { Letra } from '#lib/core/ipc/index.ts';
import { colorDeVoz, lineasDe, quienesEntre } from '#lib/ui/creditos/lineas.ts';

export interface Cantantes {
  /** Quién es cada color; el nombre va vacío si no se sabe. */
  leyenda: { nombre: string; color: string }[];
  /** Los índices de `leyenda` que cantan cada línea. */
  lineas: number[][];
}

/** Una línea suelta no se atribuye más allá de esto si la siguiente tarda. */
const MAX_LINEA_MS = 8000;

export function deLaFiesta(k: KaraokeFiesta, lineas: number): Cantantes | null {
  if (k.cantantes.length === 0) return null;
  const todos = k.cantantes.map((_, i) => i).slice(0, 2);
  return {
    leyenda: k.cantantes.map((c) => ({
      nombre: c.alias,
      color: `var(--ns-rueda-${c.color % 12})`
    })),
    lineas: Array.from({ length: lineas }, (_, i) => {
      const lado = k.reparto[i] ?? 2;
      return lado < todos.length ? [lado] : todos;
    })
  };
}

/** `null` si no se sabe. Con una sola voz, toda la letra lleva su color. */
export function deLaCancion(
  q: QuienCanta,
  preparadas: readonly LineaTemporizada[],
  sincronizadas: Letra['sincronizada']
): Cantantes | null {
  if (q.personas.length === 0 || q.partes.length === 0) return null;
  const lineas =
    preparadas.length > 0
      ? lineasDe(preparadas, q.partes).map((l) =>
          // A mitad de línea puede haber un respiro: entonces, quien canta el resto.
          l.quienes.length > 0 ? l.quienes : quienesEntre(q.partes, l.desdeMs, l.hastaMs)
        )
      : sincronizadas.map((l, i) =>
          quienesEntre(
            q.partes,
            l.ms,
            Math.min(sincronizadas[i + 1]?.ms ?? Number.POSITIVE_INFINITY, l.ms + MAX_LINEA_MS)
          )
        );
  return {
    leyenda: q.personas.map((nombre, i) => ({ nombre, color: colorDeVoz(i) })),
    lineas
  };
}

/** El `background` de una línea: un color o, si cantan varios, su degradado. */
export function pinturaDe(c: Cantantes, i: number): string | null {
  const colores = (c.lineas[i] ?? []).flatMap((n) => c.leyenda[n]?.color ?? []);
  const [primero] = colores;
  if (primero === undefined) return null;
  return `linear-gradient(90deg, ${colores.length > 1 ? colores.join(', ') : `${primero}, ${primero}`})`;
}
