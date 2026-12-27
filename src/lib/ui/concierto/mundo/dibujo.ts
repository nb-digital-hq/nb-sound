/**
 * De qué se dibuja a cada quien: con los rasgos de su foto, a quien canta; con los
 * de la galería y algo de suerte, a los demás.
 */
import type { Dibujo, Rostro, Tocado } from '#lib/bindings/index.ts';

import { PELOS, ROPA } from '../colores';
import type { Estilo, Rasgos } from '../gente';

const TOCADOS: Record<Tocado, number> = { gorra: 1, gorro: 2, sombrero: 3, capucha: 4, banda: 5 };

type Pelo = Pick<Rostro, 'largo' | 'volumen' | 'flequillo' | 'rizo'>;

function corto({ volumen, flequillo, rizo }: Pelo, mujer: boolean): number {
  const v = volumen ?? 1;
  if (rizo === 2) return v > 2 ? 7 : 6;
  if (mujer) return flequillo || v > 1 ? 18 : 17;
  if (flequillo === 2) return v > 1 ? 9 : 4;
  if (v > 1) return 3;
  if (flequillo === 1) return 2;
  return v === 0 ? 5 : 2;
}

function medio({ volumen, flequillo, rizo }: Pelo, mujer: boolean): number {
  const v = volumen ?? 1;
  if (rizo === 2) return v > 2 ? 7 : 10;
  if (mujer) return 15;
  return v > 1 || flequillo === 2 ? 9 : 8;
}

function largo({ flequillo, rizo }: Pelo, mujer: boolean): number {
  if (rizo === 2) return mujer ? 14 : 10;
  if (flequillo === 2) return 12;
  if (!mujer) return flequillo ? 8 : 23;
  return rizo === 1 ? 13 : 11;
}

/** El peinado que más se parece a lo que se ve en la foto. */
export function peinadoDe(r: Pelo, mujer: boolean): number {
  if (r.largo === null) return mujer ? 11 : 2;
  if (r.largo === 0) return 0;
  if (r.largo === 1) return corto(r, mujer);
  return r.largo === 2 ? medio(r, mujer) : largo(r, mujer);
}

const uno = <T>(v: readonly T[], azar: () => number): T => v[Math.floor(azar() * v.length)] as T;

/** Lo que se pone cada quien, según la música que toca. */
const PRENDAS_DE: Record<Estilo, readonly number[]> = {
  rock: [8, 0, 2, 8, 4],
  urbano: [3, 0, 2, 3, 4],
  elegante: [7, 1, 9, 1],
  libre: [0, 1, 2, 3]
};
const OSCUROS = [ROPA[0], ROPA[1], ROPA[9], '#3b2a24', '#4a4f5c'] as const;
const PELO_CORTO_H = [1, 2, 3, 4, 5, 6, 22] as const;
const PELO_DE: Record<'m' | 'h', readonly (readonly number[])[]> = {
  m: [[18], [17, 18, 16], [15, 10, 15], [11, 12, 13, 14, 16, 21]],
  h: [[0, 1, 5, 22], PELO_CORTO_H, [8, 9, 10], [23, 19, 23]]
};

function prendaDe(estilo: Estilo, mujer: boolean, azar: () => number): number {
  const suya = uno(PRENDAS_DE[estilo], azar);
  if (!mujer || azar() <= 0.5) return suya;
  return uno(estilo === 'elegante' ? [5, 9] : [6, 4, 0], azar);
}

function barbaDe(p: Rasgos, azar: () => number): number {
  if (p.barba) return p.barba;
  return !p.mujer && azar() > 0.7 ? 1 + Math.floor(azar() * 4) : 0;
}

function gafasDe(p: Rasgos, azar: () => number): number {
  if (p.gafas) return 2;
  return azar() > 0.9 ? 1 : 0;
}

function tocadoDe(p: Rasgos, azar: () => number): number {
  if (p.cubre) return 1 + Math.floor(azar() * 2);
  return azar() > 0.93 ? 1 : 0;
}

function bajoDe(mujer: boolean, azar: () => number): number {
  if (mujer && azar() > 0.6) return 2 + Math.floor(azar() * 2);
  return azar() > 0.7 ? 1 : 0;
}

/** Alguien de la galería, dibujado. Siempre igual con la misma suerte. */
export function dibujoDeGaleria(p: Rasgos, azar: () => number): Dibujo {
  const estilo = uno(p.estilos, azar) ?? 'libre';
  const prenda = prendaDe(estilo, p.mujer, azar);
  const arriba = uno(ROPA, azar);
  return {
    mujer: p.mujer,
    piel: p.piel,
    pelo: azar() > 0.88 ? uno(PELOS, azar) : p.pelo,
    peinado: uno(PELO_DE[p.mujer ? 'm' : 'h'][p.largo] ?? [2], azar),
    barba: barbaDe(p, azar),
    gafas: gafasDe(p, azar),
    tocado: tocadoDe(p, azar),
    colorTocado: uno(ROPA, azar),
    prenda,
    arriba,
    dentro: prenda === 7 || azar() > 0.4 ? ROPA[2] : ROPA[0],
    bajo: bajoDe(p.mujer, azar),
    abajo: uno(OSCUROS, azar),
    zapatos: uno([ROPA[2], ROPA[0], ROPA[3]], azar),
    labios: null,
    aretes: p.mujer && azar() > 0.5,
    cadena: estilo === 'urbano' && azar() > 0.5,
    altura: 1
  };
}

const PRENDA = { camiseta: 0, chaqueta: 2, tirantes: 4 } as const;

/** La que se ve; una lisa puede ser también la de lentejuelas que ya llevaba. */
function prendaDeFoto(suya: number, r: Rostro): number {
  if (r.tocado === 'capucha') return 3;
  if (!r.prenda) return suya;
  return PRENDA[r.prenda] || (suya === 9 ? 9 : 0);
}

/** Quien canta, con lo que se ve de verdad en su foto; lo demás, como estaba. */
export function dibujoDeFoto(
  base: Dibujo,
  r: Rostro | null,
  mujer: boolean,
  neutra: string
): Dibujo {
  if (!r) return { ...base, mujer, piel: neutra, peinado: mujer ? 11 : 2, barba: 0 };
  return {
    ...base,
    mujer,
    piel: r.piel ?? neutra,
    pelo: r.pelo ?? base.pelo,
    peinado: peinadoDe(r, mujer),
    barba: mujer ? 0 : (r.barba ?? 0),
    gafas: r.gafas,
    tocado: r.tocado ? TOCADOS[r.tocado] : 0,
    colorTocado: r.colorTocado ?? r.ropa ?? base.colorTocado,
    prenda: prendaDeFoto(base.prenda, r),
    arriba: r.ropa ?? base.arriba,
    dentro: r.ropaDentro ?? base.dentro,
    labios: mujer ? r.labios : null,
    aretes: r.aretes,
    cadena: r.cadena
  };
}
