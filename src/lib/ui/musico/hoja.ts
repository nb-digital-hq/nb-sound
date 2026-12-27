/**
 * La hoja de acordes: cada acorde sobre la palabra en la que entra. Donde no se
 * canta, los acordes van solos.
 */

import type { Letra } from '#lib/bindings/index.ts';
import type { LetraPreparada } from '#lib/core/ipc/letras.ts';
import type { AcordeEnTiempo, Hoja } from '#lib/core/ipc/musico.ts';

/** Una línea cantada, con el instante de cada palabra si se sabe. */
export interface Verso {
  inicio: number;
  fin: number;
  palabras: { texto: string; inicio: number }[];
}

/** Un trozo de línea y el acorde que entra con él (su lugar en la hoja). */
export interface Trozo {
  texto: string;
  acorde: number | null;
}

export interface Renglon {
  inicio: number;
  fin: number;
  /** La sección que empieza aquí (`coro`…). */
  seccion: string | null;
  cantado: boolean;
  trozos: Trozo[];
}

/** Lo que tarda en cantarse una línea de la que solo se sabe cuándo empieza. */
const MIN_LINEA = 2;
const POR_LETRA = 0.09;
/** Un acorde que entra justo antes de una línea es suyo. */
const ANTICIPO = 0.6;

export function versos(
  letra: Letra | null,
  preparada: LetraPreparada | null,
  duracion: number
): Verso[] {
  const conTiempo = (preparada?.lineas ?? []).filter((l) => l.inicioMs !== null);
  if (preparada?.granularidad === 'palabra' && conTiempo.length > 0) {
    return conTiempo.map((l) => {
      const inicio = (l.inicioMs ?? 0) / 1000;
      let antes = inicio;
      const palabras = l.palabras.map((p) => {
        antes = Math.max(antes, (p.inicioMs ?? antes * 1000) / 1000);
        return { texto: p.texto, inicio: antes };
      });
      const fin = Math.max(antes + 0.2, (l.finMs ?? 0) / 1000);
      return { inicio, fin, palabras };
    });
  }
  const lineas = letra?.sincronizada ?? [];
  return lineas.flatMap((l, i) => {
    const texto = l.texto.trim();
    if (!texto) return [];
    const inicio = l.ms / 1000;
    const siguiente = (lineas[i + 1]?.ms ?? duracion * 1000) / 1000;
    const fin = Math.min(siguiente, inicio + Math.max(MIN_LINEA, texto.length * POR_LETRA));
    let antes = 0;
    const palabras = texto.split(/\s+/).map((p) => {
      const en = inicio + ((fin - inicio) * antes) / texto.length;
      antes += p.length + 1;
      return { texto: p, inicio: en };
    });
    return [{ inicio, fin, palabras }];
  });
}

const conAcorde = (a: AcordeEnTiempo) => a.acorde !== null;

/** Parte una línea en trozos: cada acorde, en la palabra más cercana que quede libre. */
function repartirEn(l: Verso, h: Hoja, suyos: readonly number[]): Trozo[] {
  const lugar = new Map<number, number>();
  const finales: Trozo[] = [];
  let libre = 0;
  for (const x of suyos) {
    const t = h.acordes[x]?.inicio ?? 0;
    const lejos = l.palabras.slice(libre).map((p) => Math.abs(p.inicio - t));
    if (lejos.length === 0) {
      finales.push({ texto: '', acorde: x });
      continue;
    }
    const mejor = libre + lejos.indexOf(Math.min(...lejos));
    lugar.set(mejor, x);
    libre = mejor + 1;
  }
  const trozos: Trozo[] = [];
  l.palabras.forEach((p, n) => {
    const acorde = lugar.get(n) ?? null;
    const texto = n + 1 < l.palabras.length ? `${p.texto} ` : p.texto;
    const ultimo = trozos.at(-1);
    if (acorde === null && ultimo) ultimo.texto += texto;
    else trozos.push({ texto, acorde });
  });
  return [...trozos, ...finales];
}

/** Arma los renglones de la canción entera. */
export function renglones(h: Hoja, v: readonly Verso[]): Renglon[] {
  const salida: Renglon[] = [];
  const sueltos = (de: number, a: number, indices: number[]) => {
    const suenan = indices.filter((i) => {
      const x = h.acordes[i];
      return x && conAcorde(x);
    });
    if (suenan.length === 0) return;
    // Un renglón de solo acordes no pasa de ocho.
    for (let k = 0; k < suenan.length; k += 8) {
      const parte = suenan.slice(k, k + 8);
      const inicio = k === 0 ? de : (h.acordes[parte[0] ?? 0]?.inicio ?? de);
      const sigue = suenan[k + 8];
      salida.push({
        inicio,
        fin: sigue === undefined ? a : (h.acordes[sigue]?.inicio ?? a),
        seccion: null,
        cantado: false,
        trozos: parte.map((i) => ({ texto: '', acorde: i }))
      });
    }
  };

  let k = 0;
  let desde = 0;
  const hasta = (t: number) => {
    const van: number[] = [];
    while (k < h.acordes.length && (h.acordes[k]?.inicio ?? Infinity) < t) van.push(k++);
    return van;
  };
  v.forEach((l, i) => {
    sueltos(desde, l.inicio, hasta(l.inicio - ANTICIPO));
    const siguiente = v[i + 1]?.inicio ?? Infinity;
    const suyos = hasta(Math.min(l.fin, siguiente - ANTICIPO)).filter((x) => {
      const a = h.acordes[x];
      return a && conAcorde(a);
    });
    const trozos = repartirEn(l, h, suyos);
    const fin = Math.min(l.fin, siguiente);
    salida.push({ inicio: l.inicio, fin, seccion: null, cantado: true, trozos });
    desde = fin;
  });
  sueltos(desde, h.duracion, hasta(Infinity));

  // Cada sección se anuncia en el renglón más cercano a donde empieza.
  for (const s of h.secciones) {
    let mejor: Renglon | null = null;
    for (const r of salida) {
      const d = Math.abs(r.inicio - s.desdeSeg);
      if (!mejor || d < Math.abs(mejor.inicio - s.desdeSeg)) mejor = r;
    }
    if (mejor && mejor.seccion === null) mejor.seccion = s.tipo;
  }
  return salida;
}

/** El acorde que suena en cada pulso de cada compás (su lugar en la hoja). */
export function rejilla(h: Hoja): { inicio: number; fin: number; pulsos: (number | null)[] }[] {
  const n = h.metrica.porCompas;
  const salida = [];
  let k = 0;
  for (let c = 0; (c + 1) * n < h.pulsos.length; c++) {
    const pulsos: (number | null)[] = [];
    for (let i = 0; i < n; i++) {
      const [t = 0, sig = 0] = [h.pulsos[c * n + i], h.pulsos[c * n + i + 1]];
      const medio = (t + sig) / 2;
      while (k < h.acordes.length && (h.acordes[k]?.fin ?? Infinity) <= medio) k++;
      const a = h.acordes[k];
      pulsos.push(a && a.inicio <= medio && conAcorde(a) ? k : null);
    }
    salida.push({ inicio: h.pulsos[c * n] ?? 0, fin: h.pulsos[(c + 1) * n] ?? 0, pulsos });
  }
  return salida;
}

/** El compás en el que cae un instante. */
export function compasEn(h: Hoja, seg: number): number {
  let [a, b] = [0, h.pulsos.length - 1];
  while (a < b) {
    const m = (a + b + 1) >> 1;
    if ((h.pulsos[m] ?? 0) <= seg) a = m;
    else b = m - 1;
  }
  const ultimo = Math.max(0, Math.floor((h.pulsos.length - 1) / h.metrica.porCompas) - 1);
  return Math.min(ultimo, Math.floor(a / h.metrica.porCompas));
}

function dosLineas(r: Renglon, nombre: (acorde: number) => string) {
  let [arriba, abajo] = ['', ''];
  for (const t of r.trozos) {
    if (t.acorde !== null) {
      // Dos acordes no se tocan: si hace falta, la letra se separa.
      if (arriba && arriba.length >= abajo.length) abajo = abajo.padEnd(arriba.length + 1);
      arriba = arriba.padEnd(abajo.length) + nombre(t.acorde);
    }
    abajo += t.texto;
  }
  return { arriba: arriba.trimEnd(), abajo: abajo.trimEnd() };
}

/** La hoja en texto, con los acordes encima de su sílaba. */
export function enTexto(
  cabecera: readonly string[],
  filas: readonly Renglon[],
  nombre: (acorde: number) => string,
  seccion: (tipo: string) => string
): string {
  const lineas = [...cabecera, ''];
  for (const r of filas) {
    if (r.seccion) lineas.push('', `[${seccion(r.seccion)}]`);
    const { arriba, abajo } = dosLineas(r, nombre);
    if (arriba) lineas.push(arriba);
    if (r.cantado) lineas.push(abajo);
  }
  return `${lineas.join('\n').replace(/\n{3,}/g, '\n\n')}\n`;
}
