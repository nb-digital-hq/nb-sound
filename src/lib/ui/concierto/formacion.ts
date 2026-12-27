/**
 * Quiénes suben al escenario en una canción: sin batería no hay baterista, y si solo
 * hay voces, en el sitio de los instrumentos se pone un coro.
 */
import type {
  BandaConcierto,
  Caracter,
  Guion,
  MusicoEscena,
  PapelBanda
} from '#lib/bindings/index.ts';

import { ROPA } from './colores';
import { musicoAlAzar, semilla } from './propuesta';

export interface Formacion {
  /** Los que esta vez no suben. */
  callan: readonly PapelBanda[];
  /** Quienes cantan en su lugar, cada persona en el sitio de uno de los que callan. */
  coro: readonly { sitio: PapelBanda; quien: MusicoEscena }[];
}

export const TODOS: Formacion = { callan: [], coro: [] };

/** Nada suena más que las voces. */
export const soloVoces = (g: Guion | undefined): boolean =>
  g !== undefined && !(g.suenan.bateria || g.suenan.bajo || g.suenan.otros);

export function formacionDe(
  g: Guion | null,
  caracter: Caracter,
  banda: BandaConcierto,
  nombre: string
): Formacion {
  if (!g) return TODOS;
  const { bateria, bajo, otros } = g.suenan;
  const callan: PapelBanda[] = [];
  if (!bateria) callan.push('bateria');
  // Lo que se oye callado y sin batería es un piano y poco más, mientras no se sepa mejor.
  const recogida = caracter === 'solemne' && !bateria && !g.conPistas;
  if (!bajo || recogida) callan.push('bajo');
  if (!otros || recogida) callan.push('guitarra');
  if (!otros) callan.push('teclado');
  if (!soloVoces(g)) return { callan, coro: [] };
  const conCoros = banda.miembros.some((m) => m.papel === 'coros');
  const sitios: PapelBanda[] = conCoros ? callan : [...callan, 'coros'];
  const azar = semilla(`coro ${nombre}`);
  const ya = banda.miembros.map((m) => m.persona);
  return {
    callan,
    coro: sitios.map((sitio) => {
      const m = musicoAlAzar('coros', azar, ROPA[2], 'bolero', ya);
      ya.push(m.persona);
      // Un coro va de uniforme, en las dos vistas.
      const negro = ROPA[0];
      const dibujo = m.dibujo && { ...m.dibujo, arriba: negro, abajo: negro, gafas: 0, tocado: 0 };
      return {
        sitio,
        quien: { ...m, colorArriba: negro, colorAbajo: negro, gafas: 0, dibujo }
      };
    })
  };
}

/** Si cambia quién está en el escenario. */
export const igual = (a: Formacion, b: Formacion): boolean =>
  a.callan.join() === b.callan.join() &&
  a.coro.map((c) => c.quien.persona).join() === b.coro.map((c) => c.quien.persona).join();
