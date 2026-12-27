/** La banda de un artista: la que se guardó o la propuesta de siempre. */
import type {
  AireArtista,
  BandaConcierto,
  MusicoEscena,
  ParteCantada
} from '#lib/bindings/index.ts';
import { conciertoAire, conciertoArtistas, conciertoBanda } from '#lib/core/ipc/concierto.ts';
import { creditosPista, quienCanta } from '#lib/core/ipc/creditos.ts';
import { ambienteDePista } from '#lib/core/ipc/index.ts';

import { conAire } from './aire';
import { bandaPropuesta, coloresDe } from './propuesta';

/** Lo más que se espera por sus fotos, solo la primera vez; si tardan, estarán para la próxima. */
const ESPERA_MS = 12_000;

function aireDe(nombre: string): Promise<AireArtista | null> {
  const tarde = new Promise<null>((r) => setTimeout(() => r(null), ESPERA_MS));
  return Promise.race([conciertoAire(nombre).catch(() => null), tarde]);
}

/**
 * Con los colores de su portada y, si alguna foto lo deja ver, un aire a quien canta.
 * `conocido` es falso para una voz sin nombre: no hay a quién buscar.
 */
export async function propuestaDe(
  nombre: string,
  pista: number,
  conocido = true
): Promise<BandaConcierto> {
  const [a, aire] = await Promise.all([
    ambienteDePista(pista).catch(() => ({ h: 0.6, s: 0.6, l: 0.5 })),
    conocido ? aireDe(nombre) : null
  ]);
  const b = bandaPropuesta(nombre, null, coloresDe(a.h * 360, a.s * 100));
  return {
    ...b,
    miembros: b.miembros.map((m) => (m.papel === 'voz' ? conAire(m, aire) : m))
  };
}

export async function bandaDe(
  artista: number,
  nombre: string,
  pista: number
): Promise<BandaConcierto> {
  const guardada = await conciertoBanda(artista).catch(() => null);
  return guardada ?? propuestaDe(nombre, pista);
}

/** Voces a la vez en el escenario, contando a quien da el concierto. */
export const MAX_VOCES = 4;

/** Quiénes cantan una canción además de quien da el concierto, y cuándo. */
export interface Reparto {
  invitados: MusicoEscena[];
  /** `quienes` son sitios: 0 es quien da el concierto, y del 1 en adelante, invitados. */
  partes: ParteCantada[];
  /**
   * Lo que se sabe de quién canta, con todas las personas y no solo las que caben en
   * el escenario; `null` si no se sabe.
   */
  sabido: { personas: string[]; partes: ParteCantada[]; enSitio: number[] } | null;
}

export const NADIE: Reparto = { invitados: [], partes: [], sabido: null };

const llano = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().trim();

/** Qué sitio ocupa cada persona: quien da el concierto, el 0. */
export function sitiosDe(personas: readonly string[], titular: string): (number | null)[] {
  const suyo = llano(titular);
  let yo = personas.findIndex((p) => llano(p) === suyo);
  // En un grupo, los créditos nombran a sus voces y no al grupo.
  if (yo < 0) yo = 0;
  let n = 0;
  return personas.map((_, i) => {
    if (i === yo) return 0;
    n += 1;
    return n < MAX_VOCES ? n : null;
  });
}

async function vestir(
  nombre: string,
  conocido: boolean,
  titular: number,
  pista: number
): Promise<MusicoEscena | null> {
  // Si también está en la biblioteca, sale como en sus propios conciertos.
  const suyos = conocido ? await conciertoArtistas(nombre, 20).catch(() => []) : [];
  const a = suyos.find((x) => llano(x.nombre) === llano(nombre) && x.id !== titular);
  const b = a ? await bandaDe(a.id, a.nombre, pista) : await propuestaDe(nombre, pista, conocido);
  return b.miembros.find((m) => m.papel === 'voz') ?? null;
}

export async function repartoDe(pista: number, artista: number, titular: string): Promise<Reparto> {
  const q = await quienCanta(pista).catch(() => null);
  const anonimas = new Set<string>();
  let personas =
    q?.personas.map((p, i) => {
      if (p) return p;
      const clave = `${pista}/${i}`;
      anonimas.add(clave);
      return clave;
    }) ?? [];
  if (personas.length === 0) {
    const c = (await creditosPista(pista).catch(() => null))?.creditos ?? [];
    const voces = c.filter((x) => x.papel === 'voz');
    const quienes = voces.length > 1 ? voces : c.filter((x) => x.papel === 'interprete');
    personas = [...new Set(quienes.map((x) => x.nombre))];
  }
  const sabe = (enSitio: number[]) => q && { personas: q.personas, partes: q.partes, enSitio };
  if (personas.length < 2) return { ...NADIE, sabido: sabe([0]) };
  const sitios = sitiosDe(personas, titular);
  const vestidos = await Promise.all(
    personas.flatMap((p, i) => (sitios[i] ? [vestir(p, !anonimas.has(p), artista, pista)] : []))
  );
  // Quién quedó en cada sitio, ya sin quienes no se pudieron vestir.
  const suben = personas.flatMap((_, i) => (sitios[i] ? [i] : []));
  const enSitio = [sitios.indexOf(0), ...suben.filter((_, k) => vestidos[k])];
  return { ...conQuienesLlegan(vestidos, sitios, q?.partes ?? []), sabido: sabe(enSitio) };
}

/** Si alguien no se pudo vestir, los demás suben igual y se corren un sitio. */
export function conQuienesLlegan(
  vestidos: readonly (MusicoEscena | null)[],
  sitios: readonly (number | null)[],
  partes: readonly ParteCantada[]
): Pick<Reparto, 'invitados' | 'partes'> {
  const invitados = vestidos.filter((v) => v !== null);
  if (invitados.length === 0) return { invitados: [], partes: [] };
  // `vestidos[k]` es quien ocupaba el sitio `k + 1`.
  let n = 0;
  const nuevo = [0, ...vestidos.map((v) => (v ? ++n : null))];
  return {
    invitados,
    partes: partes.map((p) => ({
      ...p,
      quienes: p.quienes.flatMap((i) => nuevo[sitios[i] ?? -1] ?? [])
    }))
  };
}
