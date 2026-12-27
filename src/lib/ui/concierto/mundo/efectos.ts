/** Lo que vuela: confeti, llamas, humo, fuegos artificiales y notas. */
import { MATERIAL, MUNDO } from '../colores';
import type { Cuadro } from '../cuadro';
import { type Tinta, tinta } from './pixel';
import type { Recinto } from './recintos';
import { aRgb, type Vista } from './vista';

type Clase = 'confeti' | 'llama' | 'humo' | 'cohete' | 'chispa';

interface Mota {
  clase: Clase;
  x: number;
  y: number;
  vx: number;
  vy: number;
  vida: number;
  dura: number;
  color: string;
}

const HUMO = aRgb(MUNDO.humo);
const tintas = new Map<string, Tinta>();
function tintaDe(color: string): Tinta {
  let t = tintas.get(color);
  if (t === undefined) {
    t = tinta(color);
    tintas.set(color, t);
  }
  return t;
}

const TOPE = 700;
/** Las que dan luz se pintan encima de la penumbra. */
const LUCE = new Set<Clase>(['llama', 'cohete', 'chispa']);

export class Efectos {
  calma = false;
  readonly #r: Recinto;
  readonly #motas: Mota[] = [];
  #momento = -99;
  #golpe = false;
  #cohete = 0;
  /** Cuánto alumbran las llamas ahora. */
  llama = 0;
  /** El último estallido, para que ilumine. */
  estallido: { x: number; y: number; color: string; fuerza: number } | null = null;

  constructor(r: Recinto) {
    this.#r = r;
  }

  #echar(m: Omit<Mota, 'vida'>) {
    if (this.#motas.length < TOPE) this.#motas.push({ ...m, vida: 0 });
  }

  mover(c: Cuadro) {
    this.#soltar(c);
    this.llama = Math.max(0, this.llama - c.dt * 2.4);
    if (this.estallido) {
      this.estallido.fuerza -= c.dt * 1.6;
      if (this.estallido.fuerza <= 0) this.estallido = null;
    }
    for (let i = this.#motas.length - 1; i >= 0; i--) {
      const m = this.#motas[i] as Mota;
      m.vida += c.dt;
      this.#volar(m, c);
      if (m.vida < m.dura) continue;
      if (m.clase === 'cohete') this.#estallar(m);
      this.#motas[i] = this.#motas[this.#motas.length - 1] as Mota;
      this.#motas.pop();
    }
  }

  #volar(m: Mota, c: Cuadro) {
    m.x += m.vx * c.dt;
    m.y += m.vy * c.dt;
    if (m.clase === 'confeti') {
      m.vy += (26 - m.vy) * Math.min(1, c.dt * 2.2);
      m.vx += Math.sin(m.vida * 5 + m.y * 0.1) * 60 * c.dt - m.vx * c.dt;
    } else if (m.clase === 'chispa') {
      m.vy += 46 * c.dt;
      m.vx -= m.vx * 1.1 * c.dt;
      m.vy -= m.vy * 0.9 * c.dt;
    }
  }

  #soltar(c: Cuadro) {
    const nuevo = c.indiceMomento !== this.#momento;
    this.#momento = c.indiceMomento;
    const grande = c.toca && (c.climax || c.momento === 'coro');
    if (c.toca && c.climax && c.dentro < 3) this.#confeti(c, 170);
    if (c.fase === 'final') this.#confeti(c, 60);
    if (nuevo && grande && !c.balada) this.#fuego();
    const golpe = c.bombo > 0.8;
    if (golpe && !this.#golpe && c.climax && !c.balada) this.#fuego();
    this.#golpe = golpe;
    if (c.toca && c.balada && Math.random() < c.dt * 9) this.#humo();
    this.#cohete -= c.dt;
    if (this.#cohete < 0 && this.#hayCohetes(c)) {
      this.#cohete = 0.5 + Math.random() * 0.9;
      this.#lanzar();
    }
  }

  /** Al final de la noche, en lo más alto y al acabar una canción que no es lenta. */
  #hayCohetes(c: Cuadro): boolean {
    if (!this.#r.pirotecnia) return false;
    return c.fase === 'final' || (c.toca && (c.climax || (c.acaba && !c.balada)));
  }

  #confeti(c: Cuadro, porSegundo: number) {
    const [x, y, w] = this.#r.tarima;
    for (let i = porSegundo * c.dt; Math.random() < i; i--)
      this.#echar({
        clase: 'confeti',
        x: x - 40 + Math.random() * (w + 80),
        y: y - 110 + Math.random() * 30,
        vx: Math.random() * 40 - 20,
        vy: 10,
        dura: 6 + Math.random() * 5,
        color: MUNDO.confeti[Math.floor(Math.random() * MUNDO.confeti.length)] as string
      });
  }

  #fuego() {
    if (!this.#r.pirotecnia || this.calma) return;
    this.llama = 1;
    const [x, y, w, h] = this.#r.tarima;
    for (const k of [0.06, 0.25, 0.75, 0.94])
      for (let i = 0; i < 26; i++)
        this.#echar({
          clase: 'llama',
          x: x + w * k + Math.random() * 8 - 4,
          y: y + h - 4,
          vx: Math.random() * 16 - 8,
          vy: -70 - Math.random() * 120,
          dura: 0.25 + Math.random() * 0.4,
          color: MATERIAL.fuego
        });
  }

  #humo() {
    const [x, y, w, h] = this.#r.tarima;
    const lado = Math.random() < 0.5 ? -1 : 1;
    this.#echar({
      clase: 'humo',
      x: lado < 0 ? x + 10 : x + w - 10,
      y: y + h * (0.3 + Math.random() * 0.7),
      vx: -lado * (10 + Math.random() * 18),
      vy: -1,
      dura: 7,
      color: MUNDO.humo
    });
  }

  #lanzar() {
    const { ancho } = this.#r;
    const lado = Math.random() < 0.5 ? 0.06 + Math.random() * 0.2 : 0.74 + Math.random() * 0.2;
    this.#echar({
      clase: 'cohete',
      x: ancho * lado,
      y: 176,
      vx: Math.random() * 12 - 6,
      vy: -120 - Math.random() * 50,
      dura: 0.8 + Math.random() * 0.25,
      color: MUNDO.confeti[Math.floor(Math.random() * 6)] as string
    });
  }

  #estallar(m: Mota) {
    this.estallido = { x: m.x, y: m.y, color: m.color, fuerza: 1 };
    const n = 54;
    for (let i = 0; i < n; i++) {
      const a = (i / n) * Math.PI * 2;
      const v = (i % 3 === 0 ? 24 : 52) + Math.random() * 6;
      this.#echar({
        clase: 'chispa',
        x: m.x,
        y: m.y,
        vx: Math.cos(a) * v,
        vy: Math.sin(a) * v,
        dura: 0.9 + Math.random() * 0.6,
        color: i % 3 === 0 ? MATERIAL.chispa : m.color
      });
    }
  }

  pintar(v: Vista, luminosas: boolean) {
    for (const m of this.#motas) if (LUCE.has(m.clase) === luminosas) this.#mota(v, m);
  }

  #mota(v: Vista, m: Mota) {
    const k = m.vida / m.dura;
    const [a, b] = [Math.round(m.x), Math.round(m.y)];
    switch (m.clase) {
      case 'confeti': {
        // Al girar enseña el canto.
        const canto = Math.sin(m.vida * 9 + m.x) > 0;
        return v.mancha(a, b, canto ? 2 : 1, canto ? 1 : 2, tintaDe(m.color));
      }
      case 'humo':
        return this.#bocanada(v, a, b, k);
      case 'llama':
        return this.#lengua(v, a, b, k);
      case 'cohete':
        return v.mancha(a, b, 1, 4, tintaDe(MATERIAL.chispa));
      default: {
        // Al apagarse, parpadea.
        const r = k < 0.5 ? 2 : 1;
        if (k < 0.75 || Math.random() > 0.5) v.mancha(a, b, r, r, tintaDe(m.color));
      }
    }
  }

  /** Blanca al salir, y cada vez más roja y más pequeña. */
  #lengua(v: Vista, a: number, b: number, k: number) {
    const r = Math.max(1, Math.round((1 - k) * 5));
    const calor = k < 0.35 ? MATERIAL.linterna : k < 0.7 ? MATERIAL.chispa : MATERIAL.fuego;
    v.mancha(a - (r >> 1), b - (r >> 1), r, r + 1, tintaDe(calor));
  }

  /** El humo aclara lo que hay debajo, más por el centro. */
  #bocanada(v: Vista, x: number, y: number, k: number) {
    const f = 0.13 * Math.sin(k * Math.PI);
    v.brillo(x, y, 16 + Math.round(k * 20), HUMO, f);
    v.brillo(x + 14, y + 4, 12 + Math.round(k * 16), HUMO, f);
  }
}
