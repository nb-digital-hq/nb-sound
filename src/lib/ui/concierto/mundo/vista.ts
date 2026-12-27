/**
 * El trozo de mundo que se ve, compuesto en memoria y subido de una vez. Con cientos
 * de personas en pantalla, pedirle al lienzo cada dibujo por separado no llega a tiempo.
 */
import { Pixeles, type Tinta } from './pixel';

export type Rgb = readonly [number, number, number];
export const aRgb = (hex: string): Rgb => {
  const n = Number.parseInt(hex.slice(1, 7), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
};

/** Un píxel del mundo; las coordenadas son las del recinto, no las de la ventana. */
export class Vista extends Pixeles {
  ox = 0;
  oy = 0;

  /** Copia un fondo opaco. */
  fondo(o: Pixeles) {
    const [x0, x1] = [Math.max(0, -this.ox), Math.min(this.w, o.w - this.ox)];
    for (let y = 0; y < this.h; y++) {
      const j = y + this.oy;
      if (j < 0 || j >= o.h || x1 <= x0) continue;
      const de = j * o.w + this.ox;
      this.v.set(o.v.subarray(de + x0, de + x1), y * this.w + x0);
    }
  }

  /** Pone un dibujo con huecos; `alto` lo recorta por abajo. */
  pon(o: Pixeles, x: number, y: number, alto = o.h) {
    const [px, py] = [x - this.ox, y - this.oy];
    const [a, b] = [Math.max(0, -px), Math.min(o.w, this.w - px)];
    const fin = Math.min(alto, this.h - py);
    const [de, a_] = [o.v, this.v];
    for (let j = Math.max(0, -py); j < fin; j++) {
      const [k, q] = [j * o.w, (py + j) * this.w + px];
      for (let i = a; i < b; i++) {
        const c = de[k + i] as number;
        if (c) a_[q + i] = c;
      }
    }
  }

  /** Una caja en coordenadas del mundo. */
  mancha(x: number, y: number, w: number, h: number, c: Tinta) {
    this.caja(x - this.ox, y - this.oy, w, h, c);
  }

  /** La sombra de quien pisa: deja el suelo a cinco octavos. */
  sombra(x: number, y: number, rx = 13, ry = 3) {
    for (let j = -ry; j <= ry; j++) {
      const f = y + j - this.oy;
      if (f < 0 || f >= this.h) continue;
      const m = Math.round(rx * Math.sqrt(1 - (j / (ry + 0.5)) ** 2));
      const [a, b] = [Math.max(0, x - m - this.ox), Math.min(this.w, x + m - this.ox)];
      for (let k = f * this.w + a; k < f * this.w + b; k++) {
        const c = this.v[k] as number;
        this.v[k] = (((c >>> 1) & 0x7f7f7f) + ((c >>> 3) & 0x1f1f1f)) | 0xff000000;
      }
    }
  }

  /** Suma luz, sin pasar del blanco. */
  suma(k: number, r: number, g: number, b: number) {
    const c = this.v[k] as number;
    this.v[k] =
      0xff000000 |
      (Math.min(255, ((c >> 16) & 255) + b) << 16) |
      (Math.min(255, ((c >> 8) & 255) + g) << 8) |
      Math.min(255, (c & 255) + r);
  }

  /** Un resplandor redondo. */
  brillo(x: number, y: number, r: number, [cr, cg, cb]: Rgb, fuerza: number) {
    const [px, py] = [Math.round(x) - this.ox, Math.round(y) - this.oy];
    for (let j = Math.max(-r, -py); j <= Math.min(r, this.h - 1 - py); j++) {
      for (let i = Math.max(-r, -px); i <= Math.min(r, this.w - 1 - px); i++) {
        const d = 1 - (i * i + j * j) / (r * r);
        if (d <= 0) continue;
        const f = d * d * fuerza;
        this.suma((py + j) * this.w + px + i, cr * f, cg * f, cb * f);
      }
    }
  }

  /** Un haz, de un foco a donde cae; se va perdiendo por el camino. */
  haz(
    [x0, y0]: readonly [number, number],
    x1: number,
    y1: number,
    w: number,
    [r, g, b]: Rgb,
    f: number
  ) {
    const largo = y1 - y0;
    if (largo < 1) return;
    const fin = Math.min(this.h, Math.round(y1) - this.oy);
    for (let y = Math.max(0, y0 - this.oy); y < fin; y++) {
      const k = (y + this.oy - y0) / largo;
      const c = x0 + (x1 - x0) * k - this.ox;
      const m = 1.5 + (w - 1.5) * k;
      const a = f * (k < 0.5 ? 0.5 - 0.62 * k : 0.19 - 0.36 * (k - 0.5));
      if (a <= 0.004) continue;
      const [i0, i1] = [Math.max(0, Math.round(c - m)), Math.min(this.w, Math.round(c + m))];
      const [er, eg, eb] = [r * a, g * a, b * a];
      for (let i = i0; i < i1; i++) this.suma(y * this.w + i, er, eg, eb);
    }
  }
}

/** Píxeles por celda del mapa de luz: entre celda y celda se reparte. */
const CELDA = 4;

/** Cuánta luz llega a cada sitio, en una rejilla gruesa. */
export class MapaDeLuz {
  #w = 0;
  #h = 0;
  #v = new Float32Array(0);
  #fila = new Float32Array(0);
  #ox = 0;
  #oy = 0;

  empezar(v: Vista, [r, g, b]: Rgb) {
    this.#w = Math.ceil(v.w / CELDA) + 2;
    this.#h = Math.ceil(v.h / CELDA) + 2;
    [this.#ox, this.#oy] = [v.ox, v.oy];
    const n = this.#w * this.#h * 3;
    if (this.#v.length !== n) {
      this.#v = new Float32Array(n);
      this.#fila = new Float32Array(this.#w * 3);
    }
    for (let i = 0; i < n; i += 3) {
      this.#v[i] = r / 255;
      this.#v[i + 1] = g / 255;
      this.#v[i + 2] = b / 255;
    }
  }

  halo([r, g, b]: Rgb, x: number, y: number, rx: number, ry: number, alfa: number) {
    if (alfa <= 0.01) return;
    const [cx, cy] = [(x - this.#ox) / CELDA, (y - this.#oy) / CELDA];
    const [a, c] = [rx / CELDA, ry / CELDA];
    const [er, eg, eb] = [(r / 255) * alfa, (g / 255) * alfa, (b / 255) * alfa];
    const [i0, i1] = [Math.max(0, Math.ceil(cx - a)), Math.min(this.#w - 1, Math.floor(cx + a))];
    const j1 = Math.min(this.#h - 1, Math.floor(cy + c));
    for (let j = Math.max(0, Math.ceil(cy - c)); j <= j1; j++) {
      const v = ((j - cy) / c) ** 2;
      for (let i = i0; i <= i1; i++) {
        const d = 1 - v - ((i - cx) / a) ** 2;
        if (d <= 0) continue;
        const f = d * d;
        const k = (j * this.#w + i) * 3;
        this.#v[k] = (this.#v[k] as number) + er * f;
        this.#v[k + 1] = (this.#v[k + 1] as number) + eg * f;
        this.#v[k + 2] = (this.#v[k + 2] as number) + eb * f;
      }
    }
  }

  /** Alumbra el dibujo: lo que recibe poco se oscurece; lo que recibe mucho, se quema algo. */
  alumbrar(p: Vista) {
    const [m, fila, ancho] = [this.#v, this.#fila, this.#w * 3];
    for (let y = 0; y < p.h; y++) {
      const j = Math.floor(y / CELDA);
      const fy = (y % CELDA) / CELDA;
      const [a, b] = [j * ancho, (j + 1) * ancho];
      // En 1/256: así lo de dentro del bucle son enteros.
      for (let i = 0; i < ancho; i++) {
        const l = (m[a + i] as number) * (1 - fy) + (m[b + i] as number) * fy;
        fila[i] = Math.min(1.22, l) * 256;
      }
      this.#alumbrarFila(p, y * p.w, fila);
    }
  }

  // Aquí se va casi todo el tiempo: enteros de 1/65536 y nada que reservar.
  #alumbrarFila(p: Vista, desde: number, fila: Float32Array) {
    const v = p.v;
    const w = p.w;
    let i = 0;
    for (let x = 0; x < w; x += CELDA) {
      let r = ((fila[i] as number) * 256) | 0;
      let g = ((fila[i + 1] as number) * 256) | 0;
      let b = ((fila[i + 2] as number) * 256) | 0;
      const dr = (((fila[i + 3] as number) * 256 - r) / CELDA) | 0;
      const dg = (((fila[i + 4] as number) * 256 - g) / CELDA) | 0;
      const db = (((fila[i + 5] as number) * 256 - b) / CELDA) | 0;
      i += 3;
      const fin = desde + Math.min(x + CELDA, w);
      for (let k = desde + x; k < fin; k++) {
        const c = v[k] as number;
        let cr = ((c & 255) * r) >> 16;
        let cg = (((c >> 8) & 255) * g) >> 16;
        let cb = (((c >> 16) & 255) * b) >> 16;
        if (cr > 255) cr = 255;
        if (cg > 255) cg = 255;
        if (cb > 255) cb = 255;
        v[k] = 0xff000000 | (cb << 16) | (cg << 8) | cr;
        r += dr;
        g += dg;
        b += db;
      }
    }
  }
}
