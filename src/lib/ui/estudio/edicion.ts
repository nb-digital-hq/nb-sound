/**
 * La estructura de una canción en el editor: una lista de trozos en el orden en
 * que suenan. Funciones puras; los segundos de la edición son los de antes de
 * cambiar la velocidad y el tempo.
 */

import type { Tramo } from '#lib/bindings/index.ts';

export type { Tramo };

/** Un trozo más corto que esto no se puede dejar: no se podría ni tocar. */
export const MINIMO = 0.2;
/** Los mismos que admite el motor. */
export const MAX_TRAMOS = 200;

const largo = (t: Tramo) => t.hasta - t.desde;

export function entera(segundos: number): Tramo[] {
  return [{ desde: 0, hasta: segundos }];
}

export function duracion(tramos: readonly Tramo[]): number {
  return tramos.reduce((s, t) => s + largo(t), 0);
}

/** Los trozos sin tocar equivalen a la canción entera: la receta los deja vacíos. */
export function aReceta(tramos: readonly Tramo[], segundos: number): Tramo[] {
  const seguidos = tramos.every((t, i) => {
    const antes = i === 0 ? 0 : (tramos[i - 1]?.hasta ?? 0);
    return Math.abs(t.desde - antes) < 1e-3;
  });
  const completa = Math.abs((tramos.at(-1)?.hasta ?? 0) - segundos) < 0.05;
  return seguidos && completa ? [] : tramos.map((t) => ({ ...t }));
}

/** El trozo que suena en un segundo de la edición y dónde empieza. */
export function trozoEn(tramos: readonly Tramo[], seg: number): { i: number; inicio: number } {
  let inicio = 0;
  for (const [i, t] of tramos.entries()) {
    if (seg < inicio + largo(t) || i === tramos.length - 1) return { i, inicio };
    inicio += largo(t);
  }
  return { i: 0, inicio: 0 };
}

export function inicioDe(tramos: readonly Tramo[], i: number): number {
  return duracion(tramos.slice(0, i));
}

/** Parte en dos el trozo que suena en ese segundo; igual si no cabe el corte. */
export function cortar(tramos: readonly Tramo[], seg: number): Tramo[] {
  const { i, inicio } = trozoEn(tramos, seg);
  const t = tramos[i];
  if (!t || tramos.length >= MAX_TRAMOS) return [...tramos];
  const corte = t.desde + seg - inicio;
  if (corte - t.desde < MINIMO || t.hasta - corte < MINIMO) return [...tramos];
  return [
    ...tramos.slice(0, i),
    { desde: t.desde, hasta: corte },
    { desde: corte, hasta: t.hasta },
    ...tramos.slice(i + 1)
  ];
}

/** Quita un trozo; el último que queda no se puede quitar. */
export function quitar(tramos: readonly Tramo[], i: number): Tramo[] {
  return tramos.length <= 1 ? [...tramos] : tramos.filter((_, k) => k !== i);
}

export function repetir(tramos: readonly Tramo[], i: number): Tramo[] {
  const t = tramos[i];
  if (!t || tramos.length >= MAX_TRAMOS) return [...tramos];
  return [...tramos.slice(0, i + 1), { ...t }, ...tramos.slice(i + 1)];
}

export function mover(tramos: readonly Tramo[], desde: number, hasta: number): Tramo[] {
  const y = [...tramos];
  const [t] = y.splice(desde, 1);
  if (!t) return [...tramos];
  y.splice(Math.max(0, Math.min(y.length, hasta)), 0, t);
  return y;
}

/** Corta por las secciones de la canción, sin huecos entre ellas. */
export function porSecciones(
  secciones: readonly { desdeSeg: number; hastaSeg: number }[],
  segundos: number
): Tramo[] {
  const cortes = secciones
    .map((s) => s.desdeSeg)
    .filter((s) => s > MINIMO && s < segundos - MINIMO)
    .sort((a, b) => a - b);
  const y: Tramo[] = [];
  let antes = 0;
  for (const c of cortes) {
    if (c - antes < MINIMO) continue;
    y.push({ desde: antes, hasta: c });
    antes = c;
  }
  y.push({ desde: antes, hasta: segundos });
  return y;
}

interface Seccion {
  grupo: number;
  desdeSeg: number;
  hastaSeg: number;
}

/** Qué secciones se quedan: de cada grupo, siempre la primera vez que suena. */
function lasQueQuedan(orden: readonly Seccion[], segundos: number, objetivo: number): boolean[] {
  const deja = orden.map(() => true);
  let queda = segundos;
  for (let i = orden.length - 2; i > 0 && queda > objetivo; i--) {
    const s = orden[i];
    if (!s || !orden.some((x, k) => k < i && x.grupo === s.grupo)) continue;
    deja[i] = false;
    queda -= s.hastaSeg - s.desdeSeg;
  }
  return deja;
}

/**
 * Una versión corta: quita las secciones repetidas del final hacia el principio,
 * dejando siempre la primera vez de cada una, el principio y el final, hasta
 * bajar del objetivo.
 */
export function corta(
  secciones: readonly Seccion[],
  segundos: number,
  objetivo: number
): Tramo[] | null {
  if (secciones.length < 3 || segundos <= objetivo) return null;
  const orden = [...secciones].sort((a, b) => a.desdeSeg - b.desdeSeg);
  const deja = lasQueQuedan(orden, segundos, objetivo);
  if (deja.every(Boolean)) return null;
  const y: Tramo[] = [];
  for (const [i, s] of orden.entries()) {
    if (!deja[i]) continue;
    const desde = i === 0 ? 0 : s.desdeSeg;
    const hasta = orden[i + 1]?.desdeSeg ?? segundos;
    const ultimo = y.at(-1);
    if (ultimo && Math.abs(ultimo.hasta - desde) < 1e-3) ultimo.hasta = hasta;
    else y.push({ desde, hasta });
  }
  return y;
}

/** El pulso más cercano, si lo hay; así un corte cae a compás. */
export function alPulso(seg: number, bpm: number | null, primero: number | null): number {
  if (!bpm || primero === null) return seg;
  const paso = 60 / bpm;
  return Math.max(0, primero + Math.round((seg - primero) / paso) * paso);
}

/** Lo mismo en un segundo de la edición, aunque la canción esté cortada y movida. */
export function alPulsoEn(
  tramos: readonly Tramo[],
  seg: number,
  bpm: number | null,
  primero: number | null
): number {
  const { i, inicio } = trozoEn(tramos, seg);
  const t = tramos[i];
  if (!t) return seg;
  const corte = alPulso(t.desde + seg - inicio, bpm, primero);
  return corte > t.desde && corte < t.hasta ? inicio + corte - t.desde : seg;
}

/** Lo de antes y lo de después de cada cambio, sin límite de pasos. */
export class Historial<T> {
  #antes: T[] = [];
  #despues: T[] = [];
  #ultima = '';

  /**
   * Guarda cómo estaba antes de un cambio. Los cambios seguidos con la misma
   * clave (arrastrar un mando) son un solo paso.
   */
  anotar(estado: T, clave = '') {
    this.#despues = [];
    if (clave && clave === this.#ultima) return;
    this.#ultima = clave;
    this.#antes.push(estado);
  }

  /** Lo siguiente es otro paso, aunque sea el mismo mando. */
  soltar() {
    this.#ultima = '';
  }

  deshacer(actual: T): T | null {
    this.soltar();
    const e = this.#antes.pop();
    if (e === undefined) return null;
    this.#despues.push(actual);
    return e;
  }

  rehacer(actual: T): T | null {
    this.soltar();
    const e = this.#despues.pop();
    if (e === undefined) return null;
    this.#antes.push(actual);
    return e;
  }

  get puedeDeshacer() {
    return this.#antes.length > 0;
  }

  get puedeRehacer() {
    return this.#despues.length > 0;
  }
}
