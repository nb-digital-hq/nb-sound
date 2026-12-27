/**
 * Darle un aire a quien canta con lo que se sabe de su foto (`concierto/aire.rs`): de
 * la galería se elige a quien más se le parece en tez, pelo y barba, y se le acerca
 * el tono; para el 2D se le dibuja con esos mismos rasgos. No copia ninguna cara. Lo
 * que no se sabe queda neutro: a una persona de verdad nunca se le sortea la tez.
 */
import type { AireArtista, MusicoEscena, Rostro } from '#lib/bindings/index.ts';

import { GENTE, type Rasgos, rasgosDe } from './gente';
import { dibujoDeFoto, dibujoDeGaleria } from './mundo/dibujo';
import { semilla } from './propuesta';

/** Ni clara ni oscura, para cuando no hay una foto que lo diga. */
const PIEL_NEUTRA = '#c08a66';
const SIN_SABER: AireArtista = { rostro: null, cuerpo: null };

type Rgb = readonly [number, number, number];

/** De sRGB a algo donde las distancias se parecen a las que ve el ojo. */
function lab(h: string): Rgb {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = Number.parseInt(h.slice(i, i + 2), 16) / 255;
    return v > 0.04045 ? ((v + 0.055) / 1.055) ** 2.4 : v / 12.92;
  }) as [number, number, number];
  const f = (t: number) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
  const y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
  const z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
}

/** Cuánto se alejan dos colores para el ojo; `tono` pesa el matiz frente a la claridad. */
function distancia(a: string, b: string, tono: number): number {
  const [x, y] = [lab(a), lab(b)];
  return Math.hypot(x[0] - y[0], tono * (x[1] - y[1]), tono * (x[2] - y[2]));
}

/** Cuánto se aparta alguien de la galería de lo que se ve en la foto: menos es mejor. */
function lejos(p: Rasgos, r: Partial<Rostro>, cuerpo: number | null): number {
  let d = 0;
  // La piel manda: teñirla mucho no cambia unos rasgos.
  d += distancia(p.piel, r.piel ?? PIEL_NEUTRA, 0.4) * 1.1;
  if (r.largo !== null && r.largo !== undefined) d += Math.abs(p.largo - Math.min(3, r.largo)) * 14;
  // Una sombra en la foto parece barba: solo se cree si el cuerpo es de hombre. Un
  // bigote o una perilla se parecen más a una barba corta que a una poblada.
  const suya = r.barba ?? 0;
  const barba = cuerpo === 0 ? (suya > 2 ? 1 : suya) : 0;
  d += Math.abs(p.barba - barba) * 13;
  if (p.cubre) d += 30;
  if (p.gafas && r.gafas !== 2) d += 40;
  // Un pelo claro se puede oscurecer, pero uno negro no aclara bien.
  if (r.pelo) d += distancia(p.pelo, r.pelo, 1) * 0.3;
  return d;
}

/** A partir de cuánta diferencia se tiñe: por debajo, el suyo queda más natural. */
const CASI_IGUAL = 7;
const siHaceFalta = (suyo: string, quiere: string | null | undefined): string | null =>
  quiere && distancia(suyo, quiere, 0.6) > CASI_IGUAL ? quiere : null;

/** Una prenda del color de la piel parecería que va sin ropa: se queda con la suya. */
const PARECE_PIEL = 24;

/** `propuesto`, con el aire de quien canta. */
export function conAire(propuesto: MusicoEscena, aire: AireArtista | null): MusicoEscena {
  const { rostro, cuerpo } = aire ?? SIN_SABER;
  const pide = rasgosDe(propuesto.persona);
  // Sin saber su género, el de quien salió en el sorteo.
  const mujer = cuerpo === null ? pide.mujer : cuerpo > 0.5;
  const r: Partial<Rostro> = rostro ?? { largo: null };
  const estilo = pide.estilos[0];
  const nota = (p: Rasgos) =>
    lejos(p, r, cuerpo) + (estilo && p.estilos.includes(estilo) ? 0 : rostro ? 3 : 9);
  const quien = GENTE.filter((p) => p.mujer === mujer).reduce((a, b) =>
    nota(b) < nota(a) || (nota(b) === nota(a) && b.id === pide.id) ? b : a
  );
  const ropa = r.ropa && distancia(r.ropa, r.piel ?? quien.piel, 2) > PARECE_PIEL ? r.ropa : null;
  return {
    ...propuesto,
    persona: quien.id,
    piel: siHaceFalta(quien.piel, r.piel ?? PIEL_NEUTRA),
    pelo: quien.cubre ? null : siHaceFalta(quien.pelo, r.pelo),
    colorArriba: ropa,
    gafas: r.gafas === 1 && !quien.gafas ? 1 : 0,
    dibujo: dibujoDeFoto(
      propuesto.dibujo ?? dibujoDeGaleria(pide, semilla(propuesto.persona)),
      rostro,
      mujer,
      PIEL_NEUTRA
    )
  };
}
