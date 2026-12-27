/** Lo que toca cada quien, dibujado sobre su cuerpo o delante de él. */
import { MATERIAL } from '../colores';
import type { Partes } from './muneco';
import { BASE, BRILLO, CONTORNO, escala, HONDA, LUZ, type Pixeles, SOMBRA } from './pixel';

const E = {
  arce: escala(MATERIAL.arce),
  palo: escala(MATERIAL.palisandro),
  metal: escala(MATERIAL.metal),
  negro: escala(MATERIAL.cuero),
  laton: escala(MATERIAL.laton),
  hueso: escala(MATERIAL.hueso)
};

/** Guitarra o bajo, colgados en bandolera. */
export function cuerdas(p: Pixeles, d: Partes, color: string, bajo: boolean) {
  const e = escala(color);
  const [x, y] = d.hombros;
  const [cx, cy] = [x - 4, d.cadera - 2];
  const [fx, fy] = [x + (bajo ? 21 : 17), y + (bajo ? 0 : 3)];
  // La correa, que cruza el pecho.
  p.linea(x + 5, y, cx - 3, cy - 3, E.negro[BASE], 2);
  p.bola(cx - 2, cy + 1, bajo ? 7 : 7.4, 6, e[SOMBRA]);
  p.bola(cx - 2.6, cy + 0.4, bajo ? 6 : 6.4, 5, e[BASE]);
  p.bola(cx + 4, cy - 1.6, 4.4, bajo ? 3.6 : 4.4, e[BASE]);
  p.bola(cx - 5, cy - 1.6, 2, 1.4, e[BRILLO]);
  p.caja(cx - 3, cy - 1, 7, 3, E.hueso[SOMBRA]);
  p.caja(cx - 2, cy - 1, 1, 3, E.negro[HONDA]);
  p.caja(cx + 1, cy - 1, 1, 3, E.negro[HONDA]);
  p.linea(cx + 4, cy - 2, fx, fy, E.palo[CONTORNO], 3);
  p.linea(cx + 4, cy - 2, fx, fy, E.arce[SOMBRA], 2);
  p.linea(cx - 3, cy, fx, fy, E.hueso[LUZ]);
  p.caja(fx, fy - 2, 4, 3, E.arce[BASE]);
  p.caja(fx, fy - 3, 4, 1, E.metal[LUZ]);
}

/** Dónde cae la mano del mástil, de 0 (junto a la caja) a 1 (en la punta). */
export function enMastil(d: Partes, k: number, bajo: boolean): readonly [number, number] {
  const [x, y] = d.hombros;
  const [ax, ay] = [2, d.cadera - y - 4];
  const [bx, by] = [bajo ? 20 : 16, bajo ? 1 : 4];
  void x;
  return [ax + (bx - ax) * k, ay + (by - ay) * k];
}

export function microfono(p: Pixeles, x: number, y: number, lado: number) {
  p.linea(x, y + 1, x + lado, y - 2, E.negro[SOMBRA], 2);
  p.bola(x + lado * 1.4 + 0.5, y - 3.5, 2.2, 2.2, E.metal[BASE]);
  p.punto(Math.round(x + lado * 1.4), y - 5, E.metal[BRILLO]);
}

/** Un pie de micrófono, delante de quien hace coros. */
export function pieDeMicro(p: Pixeles, x: number, y: number, suelo: number) {
  p.caja(x, y + 3, 1, suelo - y - 3, E.metal[SOMBRA]);
  p.linea(x - 4, suelo, x, suelo - 4, E.metal[HONDA]);
  p.linea(x + 5, suelo, x, suelo - 4, E.metal[HONDA]);
  p.bola(x + 0.5, y + 1, 2.2, 2.4, E.negro[LUZ]);
}

export function teclado(p: Pixeles, d: Partes, color: string, suelo: number) {
  const e = escala(color);
  const [x] = d.hombros;
  const y = d.cadera - 1;
  p.linea(x - 12, y + 5, x + 10, suelo, E.metal[HONDA], 2);
  p.linea(x + 11, y + 5, x - 11, suelo, E.metal[SOMBRA], 2);
  p.caja(x - 19, y, 38, 7, E.negro[BASE]);
  p.caja(x - 19, y, 38, 1, E.negro[BRILLO]);
  p.caja(x - 19, y + 5, 38, 2, e[BASE]);
  p.caja(x - 17, y + 1, 34, 3, E.hueso[LUZ]);
  for (let i = 0; i < 34; i++) {
    if (i % 3 === 2) p.caja(x - 17 + i, y + 1, 1, 3, E.hueso[SOMBRA]);
    if ([0, 1, 3, 4, 5].includes(Math.floor(i / 3) % 7) && i % 3 === 2)
      p.caja(x - 17 + i, y + 1, 1, 2, E.negro[CONTORNO]);
  }
}

/** Cuánto se mueve cada pieza de la batería, de 0 a 1. */
export interface Golpes {
  bombo: number;
  caja: number;
  platos: number;
}

/** La batería, vista de frente; `x, y` es donde apoya el bombo. */
export function bateria(p: Pixeles, x: number, y: number, color: string, g: Golpes) {
  const e = escala(color);
  const tambor = (cx: number, cy: number, w: number, h: number, vibra = 0) => {
    p.caja(cx - w, cy, w * 2, h, e[BASE]);
    p.caja(cx - w, cy, 2, h, e[BRILLO]);
    p.caja(cx + w - 3, cy, 3, h, e[SOMBRA]);
    p.caja(cx - w, cy + h - 1, w * 2, 1, E.metal[SOMBRA]);
    p.bola(cx - 0.5, cy + (vibra > 0.5 ? 1 : 0), w, 2.4, E.hueso[BASE]);
    p.caja(cx - w, cy + 1, w * 2, 1, E.metal[LUZ]);
  };
  const plato = (cx: number, cy: number, w: number, lado: number) => {
    p.caja(cx, cy, 1, y - cy - 2, E.metal[SOMBRA]);
    const cae = Math.round(g.platos * 2.4) * lado;
    for (let i = -w; i <= w; i++) {
      const alza = Math.round((i / w) * cae);
      p.punto(cx + i, cy + alza, E.laton[i < -w / 3 ? BRILLO : LUZ]);
      p.punto(cx + i, cy + alza + 1, E.laton[SOMBRA]);
    }
    p.caja(cx - 1, cy - 1, 3, 1, E.laton[BRILLO]);
  };
  plato(x - 25, y - 38, 9, 1);
  plato(x + 26, y - 40, 10, -1);
  tambor(x - 22, y - 17, 7, 9, g.caja);
  tambor(x + 22, y - 18, 8, 15);
  tambor(x - 9, y - 31, 7, 8);
  tambor(x + 9, y - 31, 7, 8);
  p.caja(x - 25, y - 8, 1, 7, E.metal[SOMBRA]);
  p.caja(x - 19, y - 8, 1, 7, E.metal[SOMBRA]);
  const r = 13.4 + (g.bombo > 0.6 ? 0.8 : 0);
  p.bola(x - 0.5, y - 12, r, r, e[SOMBRA]);
  p.bola(x - 0.5, y - 12, r - 1, r - 1, e[LUZ]);
  p.bola(
    x - 0.5,
    y - 12,
    r - 2.6,
    r - 2.6,
    (u, v) => E.hueso[u + v > 0.7 ? SOMBRA : g.bombo > 0.4 ? BRILLO : LUZ]
  );
  // Una estrella en el parche.
  p.patron(
    x - 5,
    y - 17,
    [
      '    aa',
      '    aa',
      'aaaaaaaaaa',
      ' aaaaaaaa',
      '  aaaaaa',
      '  aaaaaa',
      ' aaa  aaa',
      ' aa    aa'
    ],
    { a: e[BASE] }
  );
  for (const k of [-1, 1]) p.linea(x + k * 12, y - 3, x + k * 16, y + 1, E.metal[LUZ]);
}

export function baqueta(p: Pixeles, x: number, y: number, bx: number, by: number) {
  p.linea(x, y, bx, by, E.arce[LUZ]);
  p.punto(Math.round(bx), Math.round(by), E.hueso[BRILLO]);
}
