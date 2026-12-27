/**
 * Las sugerencias de «En vivo»: lo que se busca solo al entrar, sin que el
 * usuario escriba nada. Dos consultas al directorio abierto: las emisoras más
 * escuchadas del país del equipo y las del estilo que más pesa en la
 * biblioteca (la mayor de las emisoras de perfil). El directorio ordena por
 * escuchas del momento, así que cambian a lo largo del día.
 */

import type { BusquedaVivo, Emisora } from '#lib/core/ipc/radio.ts';

/** La etiqueta del directorio para cada familia de estilos de `perfiles.rs`. */
const ETIQUETAS: Record<string, string> = {
  electronica: 'electronic',
  urbano: 'hip hop',
  latina: 'latin',
  pop: 'pop',
  rock: 'rock',
  metal: 'metal',
  jazz: 'jazz',
  folk: 'folk',
  ambiental: 'ambient',
  clasica: 'classical'
};

/** El país de una etiqueta de idioma (`es-CO` → `CO`), si la lleva. */
export function paisDeIdioma(idioma: string): string | null {
  const region = idioma.split(/[-_]/)[1];
  return region && /^[a-z]{2}$/i.test(region) ? region.toUpperCase() : null;
}

/** El estilo que más canciones reúne entre las emisoras de perfil. */
export function estiloDominante(emisoras: readonly Emisora[]): string | null {
  const pesos = new Map<string, number>();
  for (const e of emisoras) {
    const g = /^perfil:(?:.*;)?g=([a-z+]+)/.exec(e.clave)?.[1];
    if (!g || g.includes('+')) continue;
    pesos.set(g, (pesos.get(g) ?? 0) + e.pistas);
  }
  let mejor: string | null = null;
  for (const [g, n] of pesos) if (mejor === null || n > (pesos.get(mejor) ?? 0)) mejor = g;
  return mejor ? (ETIQUETAS[mejor] ?? null) : null;
}

/** Las búsquedas de las sugerencias (una o dos). */
export function consultasSugeridas(emisoras: readonly Emisora[], idioma: string): BusquedaVivo[] {
  const pais = paisDeIdioma(idioma);
  const estilo = estiloDominante(emisoras);
  const v: BusquedaVivo[] = [];
  if (pais) v.push({ texto: null, pais, etiqueta: null, banda: null });
  if (estilo) v.push({ texto: null, pais: null, etiqueta: estilo, banda: null });
  // Sin país ni estilo: lo más escuchado del directorio.
  if (v.length === 0) v.push({ texto: null, pais: null, etiqueta: null, banda: null });
  return v;
}
