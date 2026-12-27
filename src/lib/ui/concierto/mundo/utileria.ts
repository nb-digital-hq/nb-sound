/** Las piezas con las que se levanta un recinto, dibujadas píxel a píxel. */
import { MATERIAL, MUNDO } from '../colores';
import {
  BASE,
  BRILLO,
  CONTORNO,
  type Escala,
  escala,
  HONDA,
  LUZ,
  mezclar,
  type Pixeles,
  ruido,
  SOMBRA,
  type Tinta
} from './pixel';
import type { Caja } from './recintos';

const E = {
  hierro: escala(MUNDO.hierro),
  altavoz: escala(MUNDO.altavoz),
  rejilla: escala(MUNDO.rejilla),
  copa: escala(MUNDO.copa),
  copaClara: escala(MUNDO.copaClara),
  tronco: escala(MUNDO.tronco),
  dorado: escala(MUNDO.dorado),
  negro: escala(MATERIAL.negro),
  blanco: escala(MATERIAL.hueso),
  bombilla: escala(MUNDO.bombilla)
};

/** Pinta un rectángulo punto a punto; donde no hay color, deja lo que había. */
function rellenar(
  p: Pixeles,
  [x, y, w, h]: Caja,
  de: (i: number, j: number) => Tinta | null | undefined
) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const c = de(i, j);
      if (c) p.punto(x + i, y + j, c);
    }
}

/** Tablas a lo largo, con sus juntas y algún nudo. */
export function tablas(p: Pixeles, x: number, y: number, w: number, h: number, color: string) {
  const e = escala(color);
  // Entre la base y la sombra: con las dos, el suelo distraería de quien toca.
  const media = mezclar(e[BASE], e[SOMBRA], 0.35);
  const junta = mezclar(e[SOMBRA], e[HONDA], 0.4);
  rellenar(p, [x, y, w, h], (i, j) => {
    const t = Math.floor(i / 13);
    const corte = Math.floor(ruido(t, 1) * 46);
    if (i % 13 === 0 || (j + corte) % 46 === 0) return junta;
    if (ruido(i >> 1, j >> 3, 3) > 0.95) return media;
    const c = ruido(t, Math.floor((j + corte) / 46), 2) > 0.6 ? media : e[BASE];
    return i % 13 === 1 ? mezclar(c, e[LUZ], 0.4) : c;
  });
}

export function ladrillos(p: Pixeles, x: number, y: number, w: number, h: number) {
  const [e, junta] = [escala(MUNDO.ladrillo), escala(MUNDO.junta)];
  const tono = (cual: number, fila: number) => {
    const r = ruido(cual, fila);
    if (r > 0.75) return SOMBRA;
    return r < 0.12 ? LUZ : BASE;
  };
  rellenar(p, [x, y, w, h], (a, b) => {
    const fila = Math.floor(b / 6);
    const corrido = a + (fila % 2) * 6;
    if (b % 6 === 5 || corrido % 12 === 11) return junta[BASE];
    const c = tono(Math.floor(corrido / 12), fila);
    return e[b % 6 === 0 ? Math.min(LUZ, c + 1) : c];
  });
}

/** Baldosas en damero. */
export function baldosas(p: Pixeles, x: number, y: number, w: number, h: number) {
  const [a, b] = [escala(MUNDO.baldosa), escala(MUNDO.baldosaClara)];
  const tono = (u: number, v: number) => {
    if (u === 0 || v === 0) return SOMBRA;
    return u === 1 || v === 1 ? LUZ : BASE;
  };
  rellenar(p, [x, y, w, h], (i, j) => {
    const e = (Math.floor(i / 20) + Math.floor(j / 16)) % 2 ? a : b;
    return e[ruido(i, j) > 0.985 ? SOMBRA : tono(i % 20, j % 16)];
  });
}

/** Una tela que cae en pliegues; `onda` recorta el borde de abajo. */
export function cortina(
  p: Pixeles,
  x: number,
  y: number,
  w: number,
  h: number,
  color: string,
  onda = 0
) {
  const e = escala(color);
  for (let i = 0; i < w; i++) {
    const f = Math.sin((i / 11) * Math.PI * 2 + Math.sin(i * 0.13) * 1.4);
    const c = f > 0.72 ? LUZ : f > 0 ? BASE : f > -0.72 ? SOMBRA : HONDA;
    const largo =
      h + Math.round(onda * Math.abs(Math.sin((i / w) * Math.PI * Math.max(1, w / 60))));
    p.caja(x + i, y, 1, largo, e[c]);
    p.caja(x + i, y + largo - 3, 1, 2, E.dorado[f > 0 ? LUZ : SOMBRA]);
  }
}

/** Un puente de luces: dos tubos y su celosía. */
export function puente(p: Pixeles, x0: number, x1: number, y: number) {
  for (let x = x0; x < x1; x++) {
    p.punto(x, y, E.hierro[LUZ]);
    p.punto(x, y + 1, E.hierro[SOMBRA]);
    p.punto(x, y + 8, E.hierro[BASE]);
    p.punto(x, y + 9, E.hierro[HONDA]);
    const k = (x - x0) % 12;
    p.punto(x, y + 2 + (k < 6 ? k : 11 - k), E.hierro[SOMBRA]);
  }
}

/** Una pata del escenario. */
export function pata(p: Pixeles, x: number, y0: number, y1: number) {
  for (let y = y0; y < y1; y++) {
    p.punto(x, y, E.hierro[LUZ]);
    p.punto(x + 8, y, E.hierro[SOMBRA]);
    const k = (y - y0) % 14;
    p.punto(x + 1 + (k < 7 ? k : 13 - k), y, E.hierro[SOMBRA]);
  }
}

export function altavoces(p: Pixeles, x: number, y: number, cuantos: number, ancho = 26) {
  for (let i = 0; i < cuantos; i++) {
    const a = y + i * 20;
    p.caja(x, a, ancho, 20, E.altavoz[CONTORNO]);
    p.caja(x + 1, a + 1, ancho - 2, 18, E.altavoz[BASE]);
    p.caja(x + 1, a + 1, ancho - 2, 1, E.altavoz[LUZ]);
    p.bola(x + ancho / 2 - 0.5, a + 11, 6.6, 6.6, E.rejilla[SOMBRA]);
    p.bola(x + ancho / 2 - 0.5, a + 11, 5.2, 5.2, E.altavoz[HONDA]);
    p.bola(x + ancho / 2 - 0.5, a + 11, 2.2, 2.2, E.rejilla[LUZ]);
    p.caja(x + 4, a + 3, ancho - 8, 1, E.rejilla[LUZ]);
  }
}

/** Un monitor de suelo, de cara a quien toca. */
export function monitor(p: Pixeles, x: number, y: number) {
  p.caja(x, y + 3, 20, 8, E.altavoz[CONTORNO]);
  for (let j = 0; j < 6; j++)
    p.caja(
      x + 1 + (j < 2 ? 2 - j : 0),
      y + 1 + j,
      18 - (j < 2 ? 4 - j * 2 : 0),
      1,
      E.altavoz[j < 2 ? LUZ : BASE]
    );
  p.caja(x + 1, y + 7, 18, 3, E.altavoz[HONDA]);
  p.caja(x + 8, y + 8, 4, 1, E.bombilla[BASE]);
}

/** La valla de delante, con su hueco para quien vigila. */
export function valla(p: Pixeles, x0: number, x1: number, y: number) {
  for (let x = x0; x < x1; x++) {
    p.punto(x, y, E.hierro[BRILLO]);
    p.punto(x, y + 1, E.hierro[BASE]);
    p.punto(x, y + 2, E.hierro[HONDA]);
    p.punto(x, y + 11, E.hierro[SOMBRA]);
    if ((x - x0) % 5 === 2) p.caja(x, y + 3, 1, 8, E.hierro[SOMBRA]);
    if ((x - x0) % 40 < 2) p.caja(x, y + 1, 1, 12, E.hierro[LUZ]);
  }
}

/** Un árbol redondo, de hojas apretadas, como los de los juegos de siempre. */
export function arbol(p: Pixeles, x: number, y: number, pino = false) {
  p.caja(x - 4, y - 9, 8, 9, E.tronco[SOMBRA]);
  p.caja(x - 3, y - 9, 3, 8, E.tronco[BASE]);
  p.caja(x - 6, y - 1, 12, 1, E.tronco[HONDA]);
  const hoja = (u: number, v: number, a: number, b: number) => {
    const luz = -u * 0.7 - v + (ruido(a >> 1, b >> 1) - 0.5) * 1.1;
    if (luz > 0.85) return E.copaClara[LUZ];
    if (luz > 0.35) return E.copaClara[BASE];
    if (luz > -0.35) return E.copa[BASE];
    return luz > -0.85 ? E.copa[SOMBRA] : E.copa[HONDA];
  };
  if (pino) {
    for (const [cy, r] of [
      [-16, 15],
      [-26, 12],
      [-35, 9],
      [-43, 5.4]
    ] as const)
      p.bola(x - 0.5, y + cy, r, 8.5, (u, v) =>
        hoja(u, v, Math.round(u * r) + x, Math.round(v * 8) + y + cy)
      );
    return;
  }
  p.bola(x - 0.5, y - 22, 17, 16, (u, v) =>
    hoja(u, v, Math.round(u * 17) + x, Math.round(v * 16) + y)
  );
}

/** Hierba con matas y alguna flor. */
export function hierba(p: Pixeles, x: number, y: number, w: number, h: number) {
  const [a, b, c] = [escala(MUNDO.hierba), escala(MUNDO.hierbaClara), escala(MUNDO.hierbaOscura)];
  rellenar(p, [x, y, w, h], (i, j) => {
    const mancha = Math.sin((x + i) * 0.05) + Math.sin((y + j) * 0.07 + (x + i) * 0.02);
    if (mancha > 1.1) return b[SOMBRA];
    return mancha < -1.3 ? c[BASE] : a[BASE];
  });
  for (let j = 2; j < h - 4; j += 6)
    for (let i = 2; i < w - 5; i += 7) {
      const r = ruido(i, j, 5);
      const [q, z] = [x + i + Math.floor(r * 5), y + j];
      if (r > 0.45) mata(p, q, z, b[BASE], c[SOMBRA]);
      else if (r < 0.025) flor(p, q, z, Math.floor(r * 160));
    }
}

function mata(p: Pixeles, x: number, y: number, clara: Tinta, oscura: Tinta) {
  p.punto(x, y + 1, oscura);
  p.punto(x + 1, y, clara);
  p.punto(x + 2, y + 1, oscura);
  p.punto(x + 1, y + 2, oscura);
}

function flor(p: Pixeles, x: number, y: number, cual: number) {
  const c = escala(MUNDO.confeti[cual % MUNDO.confeti.length] as string);
  for (const [i, j] of [
    [1, 0],
    [0, 1],
    [2, 1],
    [1, 2]
  ] as const)
    p.punto(x + i, y + j, c[LUZ]);
  p.punto(x + 1, y + 1, E.bombilla[LUZ]);
}

/** Tierra pisada, con el borde desgastado. */
export function camino(p: Pixeles, x: number, y: number, w: number, h: number) {
  const [a, b] = [escala(MUNDO.camino), escala(MUNDO.caminoOscuro)];
  rellenar(p, [x, y, w, h], (i, j) => {
    const [u, v] = [(x + i) >> 1, (y + j) >> 1];
    const orilla = Math.min(i, w - 1 - i);
    if (orilla < 3 && ruido(u, v, 6) > 0.3 + orilla * 0.25) return null;
    const r = ruido(u, v);
    if (r > 0.9) return b[BASE];
    if (r < 0.06) return a[LUZ];
    return orilla < 5 ? a[SOMBRA] : a[BASE];
  });
}

export function farola(p: Pixeles, x: number, y: number) {
  p.caja(x, y - 40, 2, 40, E.hierro[SOMBRA]);
  p.caja(x, y - 40, 1, 40, E.hierro[LUZ]);
  p.caja(x - 3, y - 2, 8, 2, E.hierro[HONDA]);
  p.caja(x - 4, y - 48, 10, 8, E.altavoz[BASE]);
  p.caja(x - 3, y - 47, 8, 6, E.bombilla[LUZ]);
  p.caja(x - 2, y - 46, 3, 3, E.bombilla[BRILLO]);
}

/** Un puesto con su toldo a rayas. */
export function puesto(p: Pixeles, x: number, y: number, color: string, w = 58) {
  const [a, b] = [escala(color), E.blanco];
  const m = escala(MUNDO.zocalo);
  p.caja(x, y - 40, w, 40, m[HONDA]);
  p.caja(x + 2, y - 26, w - 4, 10, m[CONTORNO]);
  for (let i = 0; i < w - 8; i += 7) {
    const c = escala(MATERIAL.botellas[(i / 7) % MATERIAL.botellas.length] as string);
    p.caja(x + 5 + i, y - 24, 3, 8, c[BASE]);
    p.punto(x + 5 + i, y - 23, c[BRILLO]);
  }
  tablas(p, x, y - 16, w, 16, MUNDO.valla);
  p.caja(x - 2, y - 18, w + 4, 3, m[LUZ]);
  for (let i = -4; i < w + 4; i++) {
    const e: Escala = Math.floor((i + 4) / 8) % 2 ? b : a;
    p.caja(x + i, y - 48, 1, 14, e[BASE]);
    p.punto(x + i, y - 48, e[LUZ]);
    p.caja(x + i, y - 38, 1, 4, e[SOMBRA]);
    if ((i + 4) % 8 > 1 && (i + 4) % 8 < 6) p.caja(x + i, y - 34, 1, 2, e[SOMBRA]);
  }
}

/** Un camión de comida, con su ventana encendida. */
export function camion(p: Pixeles, x: number, y: number) {
  const e = escala(MUNDO.camion);
  p.caja(x, y - 42, 84, 36, e[BASE]);
  p.caja(x, y - 42, 84, 3, e[LUZ]);
  p.caja(x, y - 14, 84, 8, E.blanco[SOMBRA]);
  p.caja(x + 84, y - 30, 16, 24, e[SOMBRA]);
  p.caja(x + 87, y - 27, 11, 10, escala(MUNDO.agua)[LUZ]);
  p.caja(x + 12, y - 34, 46, 16, E.bombilla[BASE]);
  p.caja(x + 12, y - 34, 46, 2, E.bombilla[BRILLO]);
  for (let i = 0; i < 52; i++)
    p.caja(x + 9 + i, y - 40, 1, 7, (Math.floor(i / 6) % 2 ? E.blanco : e)[LUZ]);
  p.caja(x + 9, y - 18, 52, 2, E.hierro[LUZ]);
  for (const r of [18, 82]) {
    p.bola(x + r, y - 5, 7, 7, E.negro[BASE]);
    p.bola(x + r, y - 5, 3, 3, E.hierro[BASE]);
  }
}

/** Una noria a lo lejos; sus bombillas se encienden aparte. */
export function noria(p: Pixeles, cx: number, cy: number, r: number) {
  for (let a = 0; a < 360; a += 1) {
    const t = (a * Math.PI) / 180;
    for (const k of [r, r - 5])
      p.punto(Math.round(cx + Math.cos(t) * k), Math.round(cy + Math.sin(t) * k), E.hierro[SOMBRA]);
  }
  for (let a = 0; a < 12; a++) {
    const t = (a * Math.PI) / 6;
    p.linea(
      cx,
      cy,
      Math.round(cx + Math.cos(t) * r),
      Math.round(cy + Math.sin(t) * r),
      E.hierro[HONDA]
    );
  }
  p.linea(cx, cy, cx - r * 0.6, cy + r * 1.35, E.hierro[SOMBRA], 2);
  p.linea(cx, cy, cx + r * 0.6, cy + r * 1.35, E.hierro[SOMBRA], 2);
}
