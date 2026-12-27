/**
 * La banda que se propone para un artista: siempre la misma para el mismo, con
 * los colores de su portada. Son personas inventadas, nunca un retrato: la foto del
 * artista solo sirve para elegir a quien más se le da un aire (`aire.ts`).
 */
import type { BandaConcierto, MusicoEscena, PapelBanda } from '#lib/bindings/index.ts';

import { ROPA } from './colores';
import { type Estilo, GENTE, type Rasgos } from './gente';
import { dibujoDeGaleria } from './mundo/dibujo';

export const PAPELES: readonly PapelBanda[] = [
  'voz',
  'guitarra',
  'bajo',
  'bateria',
  'teclado',
  'coros'
];

export function semilla(texto: string): () => number {
  let h = 2166136261;
  for (let i = 0; i < texto.length; i++) h = Math.imul(h ^ texto.charCodeAt(i), 16777619);
  return () => {
    h = Math.imul(h ^ (h >>> 15), 2246822507);
    h = Math.imul(h ^ (h >>> 13), 3266489909);
    h ^= h >>> 16;
    return (h >>> 0) / 4294967296;
  };
}

function hex(h: number, s: number, l: number): string {
  const a = s * Math.min(l, 1 - l);
  const c = (n: number) => {
    const k = (n + h / 30) % 12;
    const v = l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return Math.round(v * 255)
      .toString(16)
      .padStart(2, '0');
  };
  return `#${c(0)}${c(8)}${c(4)}`;
}

/** Tres colores de luz a partir del de la portada: vivos aunque ella sea gris. */
export function coloresDe(tono: number, saturacion: number): string[] {
  const s = Math.max(0.62, Math.min(0.95, saturacion / 100 + 0.25));
  return [hex(tono, s, 0.55), hex((tono + 42) % 360, s, 0.58), hex((tono + 190) % 360, s, 0.6)];
}

/** Lo que conviene a cada tipo de música. */
export function estiloDe(genero: string | null): Estilo {
  const g = (genero ?? '').toLowerCase();
  if (/rock|metal|punk|grunge|indie|alternativ/.test(g)) return 'rock';
  if (/hip|rap|trap|reggaet|urban|r&b/.test(g)) return 'urbano';
  if (/salsa|bolero|jazz|cl[aá]s|bachat|merengue|soul|ballad|balada|vallenat/.test(g))
    return 'elegante';
  return 'libre';
}

/** De la galería, a quienes les pega esa música; si son pocos, cualquiera. */
export function paraEse(estilo: Estilo, entre: readonly Rasgos[] = GENTE): readonly Rasgos[] {
  if (estilo === 'libre') return entre;
  const v = entre.filter((p) => p.estilos.includes(estilo));
  return v.length > 3 ? v : entre;
}

/** `ya` son quienes ya están en la banda: nadie sale dos veces. */
export function musicoAlAzar(
  papel: PapelBanda,
  azar: () => number,
  color: string,
  genero: string | null = null,
  ya: readonly string[] = []
): MusicoEscena {
  const libres = GENTE.filter((p) => !ya.includes(p.id));
  const de = paraEse(estiloDe(genero), libres);
  const persona = de[Math.floor(azar() * de.length)] as Rasgos;
  // Casi todos salen con su ropa, que está pensada para ellos; alguno, de otro color.
  const cambia = azar() > 0.6;
  const ropa = ROPA[Math.floor(azar() * ROPA.length)] ?? null;
  return {
    papel,
    persona: persona.id,
    piel: null,
    pelo: null,
    colorArriba: cambia ? ropa : null,
    colorAbajo: null,
    colorDetalle: color,
    gafas: azar() > 0.86 && !persona.gafas ? 1 : 0,
    altura: Math.round((0.96 + azar() * 0.08) * 100) / 100,
    dibujo: dibujoDeGaleria(persona, azar)
  };
}

export function bandaPropuesta(
  artista: string,
  genero: string | null,
  colores: readonly string[]
): BandaConcierto {
  const azar = semilla(artista);
  const conCoros = azar() > 0.35;
  const ya: string[] = [];
  return {
    miembros: PAPELES.filter((p) => p !== 'coros' || conCoros).map((p, i) => {
      const m = musicoAlAzar(p, azar, colores[i % 3] ?? ROPA[3], genero, ya);
      ya.push(m.persona);
      return m;
    }),
    colores: [...colores].slice(0, 3)
  };
}
