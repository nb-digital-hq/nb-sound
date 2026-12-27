/**
 * Levanta un recinto: el suelo y las paredes, que quedan debajo de la gente, y lo que
 * cuelga por delante. Se dibuja una vez, al montar.
 */
import type { Escenario } from '#lib/bindings/index.ts';

import { MATERIAL, MUNDO } from '../colores';
import { GENTE } from '../gente';
import { semilla } from '../propuesta';
import { dibujoDeGaleria } from './dibujo';
import { ALTO, ANCHO, Muneco, PIE, QUIETO } from './muneco';
import { BASE, BRILLO, CONTORNO, escala, HONDA, LUZ, Pixeles, ruido, SOMBRA, tinta } from './pixel';
import type { Caja, Recinto } from './recintos';
import {
  altavoces,
  arbol,
  baldosas,
  camino,
  camion,
  cortina,
  farola,
  hierba,
  ladrillos,
  monitor,
  noria,
  pata,
  puente,
  puesto,
  tablas,
  valla
} from './utileria';

/** Algo que va entre la gente: se ordena con ella por dónde pisa. */
export interface Objeto {
  dibujo: Pixeles;
  x: number;
  y: number;
  /** La línea del suelo donde se apoya. */
  pie: number;
}

export interface Decorado {
  fondo: Pixeles;
  /** Lo que cuelga por delante de todos, si hay algo. */
  delante: Pixeles | null;
  objetos: Objeto[];
  /** Puntos con luz propia: farolas, bombillas, letreros. */
  lamparas: { x: number; y: number; r: number; color: string; late: number }[];
}

const oro = escala(MUNDO.dorado);
const frente = escala(MUNDO.frente);
const hierro = escala(MUNDO.hierro);

function objeto(w: number, h: number, x: number, y: number, de: (p: Pixeles) => void): Objeto {
  const p = new Pixeles(w, h);
  de(p);
  p.contornear();
  return { dibujo: p, x, y, pie: y + h - 2 };
}

/** La tarima: suelo, canto con luces y los monitores del borde. */
function tarima(p: Pixeles, r: Recinto, color: string) {
  const [x, y, w, h] = r.tarima;
  p.caja(x - 3, y - 2, w + 6, h + r.canto + 6, frente[CONTORNO]);
  tablas(p, x, y, w, h, color);
  // Más oscura al fondo: la pantalla la deja a contraluz.
  for (let j = 0; j < 10; j++)
    for (let i = 0; i < w; i++)
      if ((i + j) % 2 === 0 && ruido(i, j) > j / 10) p.punto(x + i, y + j, frente[SOMBRA]);
  if (r.pasarela) {
    const [hasta, medio] = r.pasarela;
    const cx = x + w / 2;
    p.caja(cx - medio - 3, y + h - 2, medio * 2 + 6, hasta - y - h + r.canto + 4, frente[CONTORNO]);
    tablas(p, cx - medio, y + h - 2, medio * 2, hasta - y - h + 2, color);
    for (const k of [cx - medio, cx + medio - 1]) p.caja(k, y + h, 1, hasta - y - h, oro[LUZ]);
    canto(p, cx - medio, hasta, medio * 2, r.canto);
    canto(p, x, y + h, w / 2 - medio - 1, r.canto);
    canto(p, cx + medio + 1, y + h, w / 2 - medio - 1, r.canto);
  } else canto(p, x, y + h, w, r.canto);
}

function canto(p: Pixeles, x: number, y: number, w: number, h: number) {
  p.caja(x, y, w, h, frente[BASE]);
  p.caja(x, y, w, 1, oro[LUZ]);
  p.caja(x, y + 1, w, 2, frente[LUZ]);
  for (let i = 0; i < w; i++) {
    if (i % 24 === 0) p.caja(x + i, y + 3, 1, h - 3, frente[SOMBRA]);
    if (i % 12 === 6) p.caja(x + i, y + 7, 2, 2, escala(MUNDO.bombilla)[BASE]);
  }
  p.caja(x, y + h - 2, w, 2, frente[HONDA]);
}

function marco(p: Pixeles, [x, y, w, h]: Caja) {
  p.caja(x - 5, y - 5, w + 10, h + 10, frente[CONTORNO]);
  p.caja(x - 4, y - 4, w + 8, h + 8, hierro[SOMBRA]);
  p.caja(x - 4, y - 4, w + 8, 1, hierro[LUZ]);
  p.caja(x - 1, y - 1, w + 2, h + 2, frente[CONTORNO]);
  p.caja(x, y, w, h, tinta(MATERIAL.negro));
}

/** Los monitores que miran a la banda, en el borde. */
function monitores(r: Recinto): Objeto[] {
  const [x, y, w, h] = r.tarima;
  const n = r.pasarela ? 6 : 4;
  const v: Objeto[] = [];
  for (let i = 0; i < n; i++) {
    const cx = Math.round(x + w * ((i + 0.5) / n)) - 10;
    if (r.pasarela && Math.abs(cx + 10 - x - w / 2) < r.pasarela[1] + 12) continue;
    v.push(objeto(22, 13, cx, y + h - 14, (p) => monitor(p, 1, 1)));
  }
  return v;
}

function cartel(p: Pixeles, x: number, y: number, cual: number) {
  const a = escala(MUNDO.confeti[cual % 5] as string);
  const b = escala(MUNDO.confeti[(cual + 2) % 6] as string);
  p.caja(x, y, 20, 28, a[HONDA]);
  p.caja(x + 1, y + 1, 18, 26, a[SOMBRA]);
  if (cual % 3 === 0) p.bola(x + 9.5, y + 11, 6, 6, b[BASE]);
  else if (cual % 3 === 1)
    for (let i = 0; i < 5; i++) p.caja(x + 3 + i * 3, y + 17 - i * 2, 2, i * 2 + 2, b[LUZ]);
  else p.patron(x + 4, y + 5, ['   bb', '   b b', '   b', ' bbb', ' bbb'], { b: b[BRILLO] });
  p.caja(x + 3, y + 21, 14, 1, a[BRILLO]);
  p.caja(x + 5, y + 23, 10, 1, a[LUZ]);
}

function club(p: Pixeles, d: Decorado, r: Recinto) {
  const [tx, ty, tw] = r.tarima;
  baldosas(p, 0, 100, r.ancho, r.alto - 100);
  ladrillos(p, 0, 0, r.ancho, 104);
  p.caja(0, 100, r.ancho, 6, escala(MUNDO.zocalo)[BASE]);
  p.caja(0, 100, r.ancho, 1, escala(MUNDO.zocalo)[LUZ]);
  // Los lados del local, en penumbra.
  for (const [x, w] of [
    [0, 14],
    [r.ancho - 14, 14]
  ] as const) {
    p.caja(x, 0, w, r.alto, escala(MUNDO.pared)[SOMBRA]);
    p.caja(x ? x : w - 1, 0, 1, r.alto, escala(MUNDO.pared)[HONDA]);
  }
  for (const [i, x] of [24, 52, 80, 418, 446, 474].entries()) cartel(p, x, 30 + (i % 2) * 6, i);
  // La cortina del fondo, a los lados de la pantalla.
  cortina(p, tx, 12, 56, ty - 14, MUNDO.pared);
  cortina(p, tx + tw - 56, 12, 56, ty - 14, MUNDO.pared);
  marco(p, r.pantalla);
  tarima(p, r, MUNDO.tabla);
  // La puerta, abierta a la calle.
  p.caja(36, r.alto - 10, 48, 10, escala(MUNDO.zocalo)[HONDA]);
  p.caja(40, r.alto - 7, 40, 7, escala(MUNDO.bombilla)[SOMBRA]);
  // La barra, a la derecha, con su estantería.
  const bx = 432;
  p.caja(bx + 40, 236, 34, 150, escala(MUNDO.zocalo)[HONDA]);
  for (let e = 0; e < 5; e++) {
    p.caja(bx + 42, 262 + e * 28, 30, 2, escala(MUNDO.valla)[BASE]);
    for (let i = 0; i < 7; i++) {
      const c = escala(MATERIAL.botellas[(i + e * 2) % 5] as string);
      const alto = 8 + Math.floor(ruido(i, e) * 6);
      p.caja(bx + 43 + i * 4, 262 + e * 28 - alto, 3, alto, c[BASE]);
      p.caja(bx + 44 + i * 4, 260 + e * 28 - alto, 1, 2, c[SOMBRA]);
      p.punto(bx + 43 + i * 4, 264 + e * 28 - alto, c[BRILLO]);
    }
  }
  d.objetos.push(
    objeto(30, 164, bx, 232, (q) => {
      tablas(q, 1, 8, 24, 152, MUNDO.tablaVieja);
      q.caja(1, 1, 26, 150, escala(MUNDO.zocalo)[BASE]);
      q.caja(1, 1, 26, 2, escala(MUNDO.zocalo)[LUZ]);
      q.caja(3, 3, 3, 146, escala(MUNDO.zocalo)[LUZ]);
      for (let i = 0; i < 5; i++) {
        q.caja(9, 14 + i * 28, 6, 8, escala(MUNDO.cerveza)[BASE]);
        q.caja(9, 12 + i * 28, 6, 3, escala(MATERIAL.hueso)[LUZ]);
        q.caja(15, 16 + i * 28, 2, 4, escala(MATERIAL.hueso)[BASE]);
      }
    })
  );
  // La barra no ordena por su pie, sino por su mitad: quien sirve va detrás.
  for (let i = 0; i < 5; i++)
    d.objetos.push(
      objeto(14, 18, bx - 16, 250 + i * 28, (q) => {
        q.bola(6.5, 4, 5.6, 3, escala(MUNDO.terciopelo)[BASE]);
        q.caja(5, 7, 3, 7, hierro[SOMBRA]);
        q.caja(3, 14, 8, 2, hierro[HONDA]);
      })
    );
  altavoces(p, tx - 30, ty + 8, 4);
  altavoces(p, tx + tw + 4, ty + 8, 4);
  for (const [i, x] of [40, 470].entries())
    d.lamparas.push({ x, y: 14, r: 44, color: MUNDO.neon[i] as string, late: 3 + i });
  for (const y of [250, 306, 362])
    d.lamparas.push({ x: 474, y, r: 46, color: MUNDO.bombilla, late: 0 });
  d.lamparas.push({ x: 60, y: r.alto, r: 60, color: MUNDO.bombilla, late: 0 });
}

/** Alguien asomado a un palco: del antepecho, que está en `borde`, no pasa nada suyo. */
function asomar(p: Pixeles, x: number, y: number, cual: number, borde: number) {
  const quien = GENTE[(cual * 13 + 3) % GENTE.length] as (typeof GENTE)[number];
  const q = new Pixeles(ANCHO, ALTO);
  new Muneco(dibujoDeGaleria(quien, semilla(`palco ${cual}`))).frente(q, {
    ...QUIETO,
    gira: x < p.w / 2 ? 2 : -2
  });
  q.contornear();
  const arriba = y - PIE[1] + 14;
  p.pegar(q.recortar(0, 0, ANCHO, borde - arriba), x - PIE[0], arriba);
}

function papelPintado(p: Pixeles, w: number, h: number) {
  const pared = escala(MUNDO.pared);
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const k = ((i + (Math.floor(j / 14) % 2) * 7) % 14) - 7;
      if (Math.abs(k) + Math.abs((j % 14) - 7) === 4) p.punto(i, j, pared[BASE]);
    }
}

/** Un palco con dos personas; `s` dice de qué lado está. */
function palco(p: Pixeles, d: Decorado, s: 0 | 1, x: number, y: number) {
  const marmol = escala(MUNDO.marmol);
  cortina(p, x + 4, y - 44, 70, 40, MUNDO.terciopelo, 6);
  p.caja(x + 14, y - 30, 50, 30, escala(MUNDO.pared)[CONTORNO]);
  for (const k of [0, 1]) asomar(p, x + 28 + k * 22, y + 14, s * 4 + (y > 100 ? 2 : 0) + k, y + 3);
  p.caja(x, y, 78, 26, marmol[BASE]);
  p.caja(x, y, 78, 3, oro[LUZ]);
  p.caja(x, y + 23, 78, 3, oro[SOMBRA]);
  for (let i = 0; i < 6; i++) p.bola(x + 8 + i * 12.4, y + 13, 4, 6, marmol[i % 2 ? LUZ : SOMBRA]);
  d.lamparas.push({ x: x + (s ? 8 : 70), y: y + 8, r: 40, color: MUNDO.bombilla, late: 0 });
}

/** Lo que tapa a quien pasa por detrás: las columnas doradas, el arco y el telón. */
function embocadura({ ancho, alto, tarima: [tx, ty, tw, th], canto }: Recinto): Pixeles {
  const q = new Pixeles(ancho, alto);
  const marmol = escala(MUNDO.marmol);
  const pie = ty + th + canto;
  for (const x of [tx - 26, tx + tw + 4]) {
    q.caja(x, 0, 22, pie, marmol[BASE]);
    for (let i = 0; i < 22; i += 5) q.caja(x + i, 0, 1, pie, marmol[SOMBRA]);
    q.caja(x, 0, 2, pie, oro[LUZ]);
    q.caja(x + 20, 0, 2, pie, oro[SOMBRA]);
    q.caja(x - 3, pie - 8, 28, 8, oro[BASE]);
    q.caja(x - 3, pie - 8, 28, 1, oro[BRILLO]);
  }
  cortina(q, tx - 4, 0, 46, ty + th - 22, MUNDO.terciopelo, 4);
  cortina(q, tx + tw - 42, 0, 46, ty + th - 22, MUNDO.terciopelo, 4);
  cortina(q, tx - 4, 0, tw + 8, 20, MUNDO.terciopelo, 12);
  q.caja(tx - 26, 0, tw + 52, 5, oro[BASE]);
  q.caja(tx - 26, 5, tw + 52, 1, oro[HONDA]);
  return q;
}

/** El pasillo alfombrado y las filas de butacas. */
function platea(p: Pixeles, r: Recinto) {
  const alfombra = escala(MUNDO.alfombra);
  p.caja(296, 288, 48, r.alto - 288, alfombra[BASE]);
  for (const x of [298, 341]) p.caja(x, 288, 1, r.alto - 288, oro[LUZ]);
  for (let y = 296; y < r.alto; y += 12)
    p.patron(316, y, [' a ', 'aaa', ' a '], { a: alfombra[LUZ] });
  const [zx, zy, zw, zh] = r.publico.zona;
  const b = escala(MUNDO.butaca);
  for (let y = zy + 6; y < zy + zh + 12; y += r.publico.hueco[1])
    for (let x = zx - 4; x < zx + zw; x += 22) {
      if (x > 274 && x < 346) continue;
      p.caja(x, y - 3, 20, 11, b[HONDA]);
      p.caja(x + 1, y - 4, 18, 9, b[BASE]);
      p.caja(x + 2, y - 4, 16, 1, b[LUZ]);
      p.caja(x + 1, y + 5, 18, 1, b[SOMBRA]);
    }
}

function teatro(p: Pixeles, d: Decorado, r: Recinto) {
  const [tx, ty, tw] = r.tarima;
  p.caja(0, 0, r.ancho, r.alto, escala(MUNDO.pared)[SOMBRA]);
  papelPintado(p, r.ancho, 268);
  tablas(p, 0, 268, r.ancho, r.alto - 268, MUNDO.tablaVieja);
  p.caja(0, 262, r.ancho, 7, oro[SOMBRA]);
  p.caja(0, 262, r.ancho, 1, oro[BRILLO]);
  for (const y of [70, 160]) palco(p, d, 0, 6, y);
  for (const y of [70, 160]) palco(p, d, 1, r.ancho - 84, y);
  // El hueco del escenario, con su telón de fondo.
  p.caja(tx - 8, 0, tw + 16, ty + 4, tinta(MATERIAL.noche));
  cortina(p, tx, 0, tw, ty - 2, MUNDO.butaca);
  marco(p, r.pantalla);
  tarima(p, r, MUNDO.tabla);
  d.delante = embocadura(r);
  platea(p, r);
  for (const x of [26, r.ancho - 26])
    for (const y of [330, 410]) d.lamparas.push({ x, y, r: 48, color: MUNDO.bombilla, late: 0 });
}

const TRAMA = [0.2, 0.7, 0.9, 0.45] as const;

function cielo(p: Pixeles, w: number, alto: number) {
  const n = MUNDO.cielo.length;
  for (let j = 0; j < alto; j++) {
    const f = (j / alto) * (n - 0.01);
    const k = Math.floor(f);
    // Tramas en vez de degradado: así se pintaba el cielo con pocos colores.
    for (let i = 0; i < w; i++) {
      const pasa = f - k > (TRAMA[(i % 2) + (j % 2) * 2] as number);
      p.punto(i, j, tinta(MUNDO.cielo[Math.min(n - 1, k + (pasa ? 1 : 0))] as string));
    }
  }
  for (let i = 0; i < w * 0.22; i++) {
    const [x, y] = [Math.floor(ruido(i, 1) * w), Math.floor(ruido(i, 2) ** 1.4 * alto * 0.8)];
    p.punto(x, y, tinta(MATERIAL.estrella, 1));
    if (ruido(i, 3) > 0.92)
      for (const [a, b] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1]
      ] as const)
        p.punto(x + a, y + b, escala(MUNDO.monte)[BRILLO]);
  }
}

function montes(p: Pixeles, w: number, base: number) {
  for (const [color, alto, paso, k] of [
    [MUNDO.monte, 62, 0.013, 1],
    [MUNDO.monteCerca, 36, 0.024, 9]
  ] as const) {
    const e = escala(color);
    for (let i = 0; i < w; i++) {
      const h = Math.round(
        alto *
          (0.55 + 0.3 * Math.sin(i * paso + k) + 0.15 * Math.abs(Math.sin(i * paso * 3.1 + k))) +
          ruido(i >> 1, k) * 3
      );
      p.caja(i, base - h, 1, h, e[BASE]);
      p.caja(i, base - h, 1, 2, e[LUZ]);
      if (k === 1 && h > 48)
        p.caja(
          i,
          base - h,
          1,
          Math.round((h - 48) * (0.6 + ruido(i, 4) * 0.6)),
          escala(MUNDO.nieve)[BASE]
        );
    }
  }
}

function estadio(p: Pixeles, d: Decorado, r: Recinto) {
  const [tx, ty, tw, th] = r.tarima;
  const suelo = 172;
  cielo(p, r.ancho, suelo);
  p.bola(882, 40, 17, 17, (u, v) => escala(MUNDO.luna)[u * 0.8 + v > 0.6 ? SOMBRA : BASE]);
  for (const [x, y, q] of [
    [876, 34, 4],
    [888, 44, 3],
    [880, 50, 2]
  ] as const)
    p.bola(x, y, q, q, escala(MUNDO.luna)[SOMBRA]);
  montes(p, r.ancho, suelo);
  noria(p, 132, 104, 46);
  hierba(p, 0, suelo, r.ancho, r.alto - suelo);
  // El campo pisado y los caminos de la entrada.
  const [zx, zy, zw, zh] = r.publico.zona;
  camino(p, zx - 14, zy - 22, zw + 28, zh + 40);
  for (const [x] of r.puertas) camino(p, x - 30, zy + zh, 60, r.alto - zy - zh);
  // Bosque a los lados.
  for (let i = 0; i < 26; i++) {
    const lado = i % 2;
    const y = suelo + 14 + i * 9;
    const x = lado ? r.ancho - 18 - ((i * 37) % 60) : 14 + ((i * 41) % 60);
    if (y < zy - 34) arbol(p, x, y, i % 3 === 0);
  }
  for (const [i, y] of [380, 430, 480, 530, 580, 632].entries()) {
    arbol(p, 18, y + (i % 2) * 6, i % 2 === 0);
    arbol(p, r.ancho - 16, y + ((i + 1) % 2) * 6, i % 2 === 1);
  }
  // El armazón del escenario.
  p.caja(tx - 16, 46, tw + 32, ty - 46, tinta(MATERIAL.noche));
  for (let i = 0; i < tw + 32; i += 4) p.caja(tx - 16 + i, 46, 1, ty - 46, frente[SOMBRA]);
  for (const c of [r.pantalla, ...r.laterales]) marco(p, c);
  tarima(p, r, MUNDO.tablaVieja);
  for (const x of [tx - 24, tx + tw + 16]) pata(p, x, 30, ty + th + r.canto);
  altavoces(p, tx - 60, 150, 7, 28);
  altavoces(p, tx + tw + 32, 150, 7, 28);
  const [, medio] = r.pasarela ?? [0, 0];
  valla(p, zx, 490 - medio - 16, zy - 22);
  valla(p, 490 + medio + 16, zx + zw, zy - 22);
  const q = new Pixeles(r.ancho, r.alto);
  puente(q, tx - 24, tx + tw + 24, 28);
  puente(q, tx - 24, tx + tw + 24, 40);
  d.delante = q;
  feria(d);
  for (let a = 0; a < 12; a++) {
    const t = (a * Math.PI) / 6;
    d.lamparas.push({
      x: 132 + Math.cos(t) * 46,
      y: 104 + Math.sin(t) * 46,
      r: 9,
      color: MUNDO.neon[a % 4] as string,
      late: 1 + (a % 4)
    });
  }
}

/** Lo que rodea al público: la mesa de sonido, los puestos, el camión y las farolas. */
function feria(d: Decorado) {
  const poner = (w: number, h: number, x: number, pie: number, de: (p: Pixeles) => void) =>
    d.objetos.push(objeto(w, h, x, pie - h, de));
  poner(96, 70, 442, 566, (p) => {
    // La mesa de sonido, bajo su carpa.
    p.caja(6, 26, 3, 42, hierro[BASE]);
    p.caja(86, 26, 3, 42, hierro[BASE]);
    p.caja(10, 44, 76, 22, escala(MUNDO.mesa)[BASE]);
    p.caja(10, 44, 76, 3, escala(MUNDO.mesa)[LUZ]);
    for (let i = 0; i < 22; i++) {
      p.punto(13 + i * 3, 48 + ((i * 7) % 5), escala(MUNDO.neon[i % 4] as string)[LUZ]);
      p.caja(13 + i * 3, 56, 1, 6, escala(MUNDO.mesa)[HONDA]);
    }
    for (let j = 0; j < 22; j++) {
      const a = 4 + j * 2;
      p.caja(
        47 - Math.min(44, a),
        5 + j,
        Math.min(44, a) * 2,
        1,
        frente[j < 3 ? LUZ : j > 18 ? HONDA : BASE]
      );
    }
  });
  poner(70, 54, 70, 606, (p) => puesto(p, 6, 51, MUNDO.carpa[0]));
  poner(70, 54, 150, 612, (p) => puesto(p, 6, 51, MUNDO.carpa[2]));
  poner(70, 54, 776, 612, (p) => puesto(p, 6, 51, MUNDO.carpa[3]));
  poner(108, 48, 384, 628, (p) => camion(p, 3, 45));
  for (const [x, y] of [
    [250, 622],
    [350, 622],
    [636, 622],
    [742, 622],
    [890, 600]
  ] as const) {
    poner(14, 52, x, y, (p) => farola(p, 5, 50));
    d.lamparas.push({ x: x + 6, y: y - 46, r: 46, color: MUNDO.bombilla, late: 0 });
  }
  for (const [x, y] of [
    [104, 580],
    [184, 586],
    [810, 586],
    [430, 596]
  ] as const)
    d.lamparas.push({ x, y, r: 40, color: MUNDO.bombilla, late: 0 });
}

const LEVANTAR: Record<Escenario, (p: Pixeles, d: Decorado, r: Recinto) => void> = {
  club,
  teatro,
  estadio
};

export function levantar(r: Recinto): Decorado {
  const p = new Pixeles(r.ancho, r.alto);
  const d: Decorado = { fondo: p, delante: null, objetos: [], lamparas: [] };
  LEVANTAR[r.tipo](p, d, r);
  d.objetos.push(...monitores(r));
  return d;
}
