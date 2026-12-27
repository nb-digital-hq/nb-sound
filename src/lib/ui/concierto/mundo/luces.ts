/**
 * Las luces: cuánta llega a cada sitio y los haces de los focos, que se suman encima.
 * Todo en la misma rejilla de píxeles.
 */
import { MATERIAL, MUNDO } from '../colores';
import { type Cuadro, deFiesta, empuje } from '../cuadro';
import type { Decorado } from './decorado';
import type { Efectos } from './efectos';
import type { Recinto } from './recintos';
import { aRgb, type MapaDeLuz, type Rgb, type Vista } from './vista';

const colores = new Map<string, Rgb>();
function rgb(hex: string): Rgb {
  let c = colores.get(hex);
  if (!c) {
    c = aRgb(hex);
    colores.set(hex, c);
  }
  return c;
}

interface Foco {
  desde: readonly [number, number];
  /** Dónde cae y con cuánta fuerza. */
  x: number;
  y: number;
  color: string;
  fuerza: number;
}

export class Luces {
  calma = false;
  /** A quién sigue el cañón. */
  seguido: readonly [number, number] = [0, 0];
  /** 0 a oscuras, 1 con las luces de la sala. */
  #sala = 1;
  readonly #r: Recinto;
  readonly #focos: Foco[];
  readonly #colores: readonly string[];
  #destello = 0;

  constructor(r: Recinto, colores: readonly string[]) {
    this.#r = r;
    this.#colores = colores;
    this.#focos = r.focos.map((desde, i) => ({
      desde,
      x: desde[0],
      y: r.tarima[1] + r.tarima[3] / 2,
      color: this.color(i),
      fuerza: 0
    }));
  }

  color(i: number): string {
    return this.#colores[i % Math.max(1, this.#colores.length)] ?? MUNDO.neon[0];
  }

  mover(c: Cuadro) {
    const quiere = c.toca || c.fase === 'bis' ? 0 : c.fase === 'entre' ? 0.35 : 1;
    this.#sala += (quiere - this.#sala) * (1 - Math.exp(-c.dt * 2));
    const golpe = c.climax && !c.balada && !this.calma && c.caja > 0.86;
    this.#destello = golpe ? 1 : this.#destello * Math.exp(-c.dt * 11);
    this.#focos.forEach((f, i) => {
      this.#apuntar(f, i, c);
    });
  }

  #apuntar(f: Foco, i: number, c: Cuadro) {
    const [x, y, w, h] = this.#r.tarima;
    const n = this.#focos.length;
    const u = i / (n - 1);
    const t = c.reloj * (c.balada ? 0.25 : 0.7);
    const alPublico = deFiesta(c) && (c.climax || c.momento === 'coro') && i % 2 === 1;
    const barrido = Math.sin(t + i * (c.momento === 'puente' ? 0 : 0.9));
    const tx = x + w * u + barrido * w * (c.toca ? 0.16 : 0.04);
    const ty = alPublico
      ? y + h + 90 + 50 * Math.sin(t * 1.3 + i)
      : y + h * (0.55 + 0.25 * Math.cos(t * 0.8 + i * 1.7));
    const k = 1 - Math.exp(-c.dt * 5);
    f.x += (tx - f.x) * k;
    f.y += (ty - f.y) * k;
    const turno = c.balada ? 0 : c.numeroPulso >> (c.momento === 'coro' ? 0 : 2);
    f.color = this.color((i + turno) % 2 === 0 ? 0 : 1 + (i % 4 === 3 ? 1 : 0));
    const golpe = c.balada ? 0.6 : 0.45 + 0.55 * c.bombo;
    const debe = c.toca ? empuje(c, 0.85, 0.55) * golpe : 0.12;
    f.fuerza += (debe - f.fuerza) * (1 - Math.exp(-c.dt * (debe > f.fuerza ? 26 : 7)));
  }

  /** Cuánta luz hay en cada sitio. */
  mapa(
    m: MapaDeLuz,
    v: Vista,
    c: Cuadro,
    d: Decorado,
    e: Efectos,
    linternas: readonly (readonly [number, number])[]
  ) {
    const r = this.#r;
    const [sala, cancion] = r.penumbra;
    const casa = rgb(MUNDO.luzCasa);
    const fondo = rgb(r.tipo === 'estadio' ? MUNDO.noche : MUNDO.sala);
    const base = (i: 0 | 1 | 2) =>
      casa[i] * sala * this.#sala + fondo[i] * cancion * 2.4 * (1 - this.#sala);
    m.empezar(v, [base(0), base(1), base(2)]);
    const [tx, ty, tw, th] = r.tarima;
    const [px, py, pw, ph] = r.pantalla;
    const [a, b, foco] = [rgb(this.color(0)), rgb(this.color(1)), rgb(MATERIAL.foco)];
    const apaga = 1 - this.#sala * 0.7;
    // El baño del escenario y el resplandor de la pantalla.
    const lado = (0.24 + 0.34 * c.energia) * apaga;
    m.halo(foco, tx + tw / 2, ty + th * 0.5, tw * 0.75, th * 1.4, 0.5 * apaga);
    m.halo(a, tx + tw * 0.18, ty + th / 2, tw * 0.5, th * 1.4, lado);
    m.halo(b, tx + tw * 0.82, ty + th / 2, tw * 0.5, th * 1.4, lado);
    m.halo(a, px + pw / 2, py + ph, pw, ph * 2.6, (0.24 + 0.2 * c.bombo) * apaga);
    for (const f of this.#focos) m.halo(rgb(f.color), f.x, f.y, 66, 38, f.fuerza * 0.75);
    const [sx, sy] = this.seguido;
    m.halo(foco, sx, sy - 24, 50, 58, c.toca ? 0.85 : 0.35);
    for (const l of d.lamparas)
      m.halo(rgb(l.color), l.x, l.y, l.r, l.r, 0.4 + 0.5 * late(l.late, c));
    const luz = rgb(MATERIAL.linterna);
    for (const [x, y] of linternas) m.halo(luz, x, y, 15, 15, 0.7);
    m.halo(rgb(MATERIAL.fuego), tx + tw / 2, ty + th, tw * 0.8, 190, e.llama * 0.8);
    const k = e.estallido;
    if (k) m.halo(rgb(k.color), k.x, k.y, 240, 240, k.fuerza * 0.8);
    m.halo(foco, tx + tw / 2, ty + th, tw, th * 2.4, this.#destello * 0.6);
  }

  /** Lo que luce por sí mismo: focos, haces, bombillas y teléfonos. */
  haces(v: Vista, d: Decorado, c: Cuadro, linternas: readonly (readonly [number, number])[]) {
    const luz = rgb(MATERIAL.linterna);
    for (const f of this.#focos) {
      const color = rgb(f.color);
      if (f.fuerza > 0.03) v.haz(f.desde, f.x, f.y, 24, color, f.fuerza * 0.85);
      v.brillo(...f.desde, 9, color, Math.min(1, 0.35 + f.fuerza));
      v.brillo(...f.desde, 3, luz, 0.9);
    }
    for (const l of d.lamparas)
      if (l.late > 0) v.brillo(l.x, l.y, 6, rgb(l.color), 0.25 + 0.75 * late(l.late, c));
    for (const [x, y] of linternas) v.brillo(x, y, 6, luz, 0.8);
  }
}

/** Cuánto luce una bombilla que parpadea; las fijas, siempre igual. */
const late = (n: number, c: Cuadro): number =>
  n ? 0.5 + 0.5 * Math.sin(c.reloj * 2 + n * 1.7) : 1;
