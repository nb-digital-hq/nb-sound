/**
 * Corregir un compás: los ataques en una rejilla de pasos. Los tiempos van en
 * partes de pulso, doce por pulso, como en `musico/partitura.rs`.
 */

import type { Evento } from '#lib/core/ipc/musico.ts';

export const PULSO = 12;

const orden = (e: readonly Evento[]) => [...e].sort((a, b) => a.paso - b.paso);

/** El ataque que suena en un paso. */
export const suenaEn = (e: readonly Evento[], paso: number) =>
  e.findIndex((x) => paso >= x.paso && paso < x.paso + x.dura);

/** Pone o quita una nota. En un hueco empieza un ataque nuevo de `dura`. */
export function alternar(
  eventos: readonly Evento[],
  paso: number,
  tono: number,
  dura: number,
  total: number
): Evento[] {
  const i = eventos.findIndex((e) => e.paso === paso);
  const mismo = eventos[i];
  if (mismo) {
    const tonos = mismo.tonos.includes(tono)
      ? mismo.tonos.filter((t) => t !== tono)
      : [...mismo.tonos, tono].sort((a, b) => a - b);
    return tonos.length
      ? eventos.map((e, k) => (k === i ? { ...e, tonos } : e))
      : eventos.filter((_, k) => k !== i);
  }
  const siguiente = orden(eventos).find((e) => e.paso > paso)?.paso ?? total;
  // Lo que sonaba se corta donde entra lo nuevo.
  const cortados = eventos.map((e) =>
    e.paso < paso && e.paso + e.dura > paso ? { ...e, dura: paso - e.paso, ligado: false } : e
  );
  return orden([
    ...cortados,
    { paso, dura: Math.min(dura, siguiente - paso), tonos: [tono], ligado: false }
  ]);
}

/** Alarga o acorta un ataque sin pisar al siguiente ni salirse del compás. */
export function alargar(
  eventos: readonly Evento[],
  i: number,
  cambio: number,
  total: number
): Evento[] {
  const e = eventos[i];
  if (!e) return [...eventos];
  const tope = orden(eventos).find((x) => x.paso > e.paso)?.paso ?? total;
  const minimo = Math.min(Math.abs(cambio), e.dura);
  const dura = Math.max(minimo, Math.min(tope - e.paso, e.dura + cambio));
  const ligado = e.ligado && e.paso + dura === total;
  return eventos.map((x, k) => (k === i ? { ...e, dura, ligado } : x));
}

/** Las notas que se enseñan: las del compás con aire alrededor. */
export function rango(eventos: readonly Evento[], centro: number): { bajo: number; alto: number } {
  const t = eventos.flatMap((e) => e.tonos);
  const min = t.length ? Math.min(...t) : centro;
  const max = t.length ? Math.max(...t) : centro;
  const falta = Math.max(0, 14 - (max - min));
  return {
    bajo: Math.max(12, min - Math.ceil(falta / 2)),
    alto: Math.min(120, max + (falta >> 1))
  };
}
