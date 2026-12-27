/**
 * Nombres de notas y acordes, y cómo se ponen en cada instrumento. Todo se
 * calcula: no hay láminas de acordes guardadas.
 */

import type { Acorde, TipoAcorde, Tonalidad } from '#lib/core/ipc/musico.ts';

/** `do, re, mi` o `C, D, E`. */
export type Notacion = 'silabas' | 'letras';

const NOTAS = {
  silabas: ['Do', 'Re', 'Mi', 'Fa', 'Sol', 'La', 'Si'],
  letras: ['C', 'D', 'E', 'F', 'G', 'A', 'B']
} as const;
const SOSTENIDOS = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
const BEMOLES = [0, 1, 1, 2, 2, 3, 4, 4, 5, 5, 6, 6];
const NATURAL = [true, false, true, false, true, true, false, true, false, true, false, true];

/** Quintas de la armadura: positivas, sostenidos; negativas, bemoles. */
export function quintas(t: Tonalidad): number {
  const mayor = (t.tonica + (t.menor ? 3 : 0)) % 12;
  const q = (mayor * 7) % 12;
  return q > 6 ? q - 12 : q;
}

export const conBemoles = (t: Tonalidad) => quintas(t) < 0;

export function nombreNota(clase: number, bemoles: boolean, notacion: Notacion): string {
  const c = ((clase % 12) + 12) % 12;
  const letra = NOTAS[notacion][(bemoles ? BEMOLES : SOSTENIDOS)[c] ?? 0] ?? '';
  return NATURAL[c] ? letra : letra + (bemoles ? '♭' : '♯');
}

export const TIPOS: readonly TipoAcorde[] = [
  'mayor',
  'menor',
  'septima',
  'mayorSeptima',
  'menorSeptima',
  'sus2',
  'sus4',
  'disminuido',
  'semidisminuido',
  'disminuidoSeptima',
  'aumentado'
];

const SUFIJOS: Record<TipoAcorde, string> = {
  mayor: '',
  menor: 'm',
  septima: '7',
  mayorSeptima: 'maj7',
  menorSeptima: 'm7',
  sus2: 'sus2',
  sus4: 'sus4',
  disminuido: 'dim',
  semidisminuido: 'm7♭5',
  disminuidoSeptima: 'dim7',
  aumentado: 'aug'
};

/** Semitonos desde la raíz. La quinta justa va la última si se puede soltar. */
const INTERVALOS: Record<TipoAcorde, readonly number[]> = {
  mayor: [0, 4, 7],
  menor: [0, 3, 7],
  septima: [0, 4, 7, 10],
  mayorSeptima: [0, 4, 7, 11],
  menorSeptima: [0, 3, 7, 10],
  sus2: [0, 2, 7],
  sus4: [0, 5, 7],
  disminuido: [0, 3, 6],
  semidisminuido: [0, 3, 6, 10],
  disminuidoSeptima: [0, 3, 6, 9],
  aumentado: [0, 4, 8]
};

export function nombreAcorde(a: Acorde, bemoles: boolean, notacion: Notacion): string {
  const bajo = a.bajo === null ? '' : `/${nombreNota(a.bajo, bemoles, notacion)}`;
  return nombreNota(a.raiz, bemoles, notacion) + SUFIJOS[a.tipo] + bajo;
}

export function subir(a: Acorde, semitonos: number): Acorde {
  const m = (n: number) => (((n + semitonos) % 12) + 12) % 12;
  return { ...a, raiz: m(a.raiz), bajo: a.bajo === null ? null : m(a.bajo) };
}

export const iguales = (a: Acorde | null, b: Acorde | null) =>
  a === b ||
  (a !== null && b !== null && a.raiz === b.raiz && a.tipo === b.tipo && a.bajo === b.bajo);

/** Las clases de nota de un acorde, con la raíz primero. */
export const notasDe = (a: Acorde) => INTERVALOS[a.tipo].map((i) => (a.raiz + i) % 12);

export type Instrumento = 'guitarra' | 'ukelele' | 'bajo' | 'piano';

/** De la cuerda más grave a la más aguda, como se dibujan. */
export const AFINACIONES: Record<Exclude<Instrumento, 'piano'>, readonly number[]> = {
  guitarra: [40, 45, 50, 55, 59, 64],
  ukelele: [67, 60, 64, 69],
  bajo: [28, 33, 38, 43]
};

/** Una postura: el traste de cada cuerda (0 al aire, `null` no suena). */
export interface Postura {
  trastes: readonly (number | null)[];
  /** El primer traste que se dibuja. */
  desde: number;
  /** Traste con cejilla, y las cuerdas que cubre. */
  cejilla: { traste: number; de: number; a: number } | null;
}

const ALCANCE = 3;
const ULTIMO = 11;

function dedos(t: readonly (number | null)[]): { usa: number; cejilla: Postura['cejilla'] } {
  const pisadas = t.flatMap((v, i) => (v ? [{ v, i }] : []));
  if (pisadas.length === 0) return { usa: 0, cejilla: null };
  const min = Math.min(...pisadas.map((p) => p.v));
  const enMin = pisadas.filter((p) => p.v === min).map((p) => p.i);
  const [de, a] = [enMin[0] ?? 0, enMin.at(-1) ?? 0];
  // Una cejilla vale si por debajo no queda ninguna cuerda al aire.
  const cabe = enMin.length > 1 && t.slice(de).every((v) => v !== 0);
  if (!cabe) return { usa: pisadas.length, cejilla: null };
  return {
    usa: pisadas.length - enMin.length + 1,
    cejilla: { traste: min, de, a: Math.max(a, t.length - 1) }
  };
}

const guardadas = new Map<string, Postura | null>();

/** La postura más cómoda de un acorde; `null` si no hay ninguna. */
export function postura(a: Acorde, instrumento: 'guitarra' | 'ukelele'): Postura | null {
  const clave = `${instrumento}-${a.raiz}-${a.tipo}-${a.bajo ?? ''}`;
  const ya = guardadas.get(clave);
  if (ya !== undefined) return ya;
  const p = buscarPostura(a, instrumento);
  guardadas.set(clave, p);
  return p;
}

type Trastes = readonly (number | null)[];

/** Lo que cuesta poner una postura; `null` si no vale para ese acorde. */
function coste(t: Trastes, a: Acorde, cuerdas: readonly number[], guitarra: boolean) {
  const suenan = t.flatMap((v, i) => (v === null ? [] : [{ v, i, midi: (cuerdas[i] ?? 0) + v }]));
  const [primera, ultima] = [suenan[0], suenan.at(-1)];
  if (!primera || !ultima || suenan.length < (guitarra ? 4 : cuerdas.length)) return null;
  // Sin cuerdas mudas en medio: no se pueden rasguear.
  if (suenan.length !== ultima.i - primera.i + 1) return null;
  const clases = new Set(suenan.map((s) => s.midi % 12));
  const faltan = INTERVALOS[a.tipo].filter((n) => !clases.has((a.raiz + n) % 12));
  // La quinta justa se puede soltar; lo demás es lo que le da su nombre.
  if (faltan.some((n) => n !== 7)) return null;
  if (guitarra && primera.midi % 12 !== (a.bajo ?? a.raiz)) return null;
  const { usa, cejilla } = dedos(t);
  if (usa > 4) return null;
  const pisados = suenan.filter((s) => s.v > 0).map((s) => s.v);
  const [min, max] = pisados.length ? [Math.min(...pisados), Math.max(...pisados)] : [0, 0];
  const alAire = suenan.length - pisados.length;
  return (
    min * 1.6 +
    (max - min) * 0.9 +
    usa * 0.5 +
    (cejilla ? 1.5 : 0) +
    (t.length - suenan.length) * 1.1 +
    // Callar una aguda cuesta más que callar una grave.
    (t.length - 1 - ultima.i) * 1.5 +
    faltan.length * 2.5 +
    // Pisar lejos dejando cuerdas al aire en medio no es cómodo.
    (max > 3 && alAire > 0 ? 4 : 0) -
    alAire * 0.4
  );
}

function buscarPostura(a: Acorde, instrumento: 'guitarra' | 'ukelele'): Postura | null {
  const cuerdas = AFINACIONES[instrumento];
  const guitarra = instrumento === 'guitarra';
  const suyas = [...notasDe(a), a.bajo ?? a.raiz];
  let mejor: Trastes | null = null;
  let menos = Infinity;

  const probar = (desde: number, t: (number | null)[]) => {
    const aire = cuerdas[t.length];
    if (aire === undefined) {
      const c = coste(t, a, cuerdas, guitarra);
      if (c !== null && c < menos) [menos, mejor] = [c, [...t]];
      return;
    }
    const sitios = [0, ...Array.from({ length: ALCANCE + 1 }, (_, k) => desde + k)];
    const valen: (number | null)[] = sitios.filter((v) => suyas.includes((aire + v) % 12));
    for (const v of guitarra ? [null, ...valen] : valen) probar(desde, [...t, v]);
  };
  for (let desde = 1; desde <= ULTIMO - ALCANCE; desde++) probar(desde, []);

  const trastes = mejor as Trastes | null;
  if (!trastes) return null;
  const pisados = trastes.filter((v): v is number => Boolean(v));
  return {
    trastes,
    desde: Math.max(0, ...pisados) <= 4 ? 1 : Math.min(...pisados),
    cejilla: dedos(trastes).cejilla
  };
}

/** Las teclas de un acorde en dos octavas desde do: el bajo y, encima, el resto. */
export function teclas(a: Acorde): number[] {
  const bajo = a.bajo ?? a.raiz;
  const arriba = notasDe(a)
    .filter((n) => n !== bajo)
    .map((n) => (n > bajo ? n : n + 12));
  return [bajo, ...arriba].sort((x, y) => x - y);
}
