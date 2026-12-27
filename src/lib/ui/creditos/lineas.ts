/** De las partes cantadas a cada línea de la letra, y de vuelta. */
import type { LineaTemporizada, ParteCantada } from '#lib/bindings/index.ts';

export interface LineaCantada {
  desdeMs: number;
  hastaMs: number;
  texto: string;
  quienes: number[];
}

/** Los de la rueda, en un orden en que los primeros se distinguen de un vistazo. */
const RUEDA = [7, 1, 4, 11, 2, 9, 0, 6, 3, 10, 5, 8];

/** El color de una voz: el mismo en su cajón y en la letra. */
export const colorDeVoz = (i: number) => `var(--ns-rueda-${RUEDA[i % RUEDA.length]})`;

/** Quiénes cantan la mayor parte de un tramo; nadie si no se sabe. */
export function quienesEntre(
  partes: readonly ParteCantada[],
  desdeMs: number,
  hastaMs: number
): number[] {
  let mejor = 0;
  let quienes: number[] = [];
  for (const p of partes) {
    const juntos = Math.min(hastaMs, p.hastaMs) - Math.max(desdeMs, p.desdeMs);
    if (juntos > mejor) {
      mejor = juntos;
      quienes = p.quienes;
    }
  }
  return quienes;
}

/** Quién canta en un momento; nadie si no se sabe. */
export function quienesEn(partes: readonly ParteCantada[], ms: number): number[] {
  return partes.find((p) => ms >= p.desdeMs && ms < p.hastaMs)?.quienes ?? [];
}

/** Las líneas con letra a tiempo; sin ella, las propias partes. */
export function lineasDe(
  letra: readonly LineaTemporizada[],
  partes: readonly ParteCantada[]
): LineaCantada[] {
  const con = letra.flatMap((l) => {
    if (l.inicioMs === null) return [];
    const fin = l.palabras.findLast((p) => p.finMs !== null)?.finMs ?? l.finMs ?? l.inicioMs + 1;
    const hastaMs = Math.max(fin, l.inicioMs + 1);
    return [
      {
        desdeMs: l.inicioMs,
        hastaMs,
        texto: l.palabras.map((p) => p.texto).join(' '),
        quienes: quienesEn(partes, (l.inicioMs + hastaMs) / 2)
      }
    ];
  });
  return con.length > 0 ? con : partes.map((p) => ({ ...p, texto: '', quienes: [...p.quienes] }));
}

/** Las seguidas de las mismas personas van juntas; las de nadie no se guardan. */
export function partesDe(lineas: readonly LineaCantada[]): ParteCantada[] {
  const partes: ParteCantada[] = [];
  let seguida = false;
  for (const { desdeMs, hastaMs, quienes } of lineas) {
    const p = partes.at(-1);
    if (quienes.length === 0) seguida = false;
    else if (p && seguida && p.quienes.join() === quienes.join()) p.hastaMs = hastaMs;
    else {
      partes.push({ desdeMs, hastaMs, quienes: [...quienes] });
      seguida = true;
    }
  }
  return partes;
}
