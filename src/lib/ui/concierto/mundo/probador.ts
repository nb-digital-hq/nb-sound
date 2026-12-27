/** Un músico solo, en píxeles, para verlo tocar mientras se viste. */
import type { MusicoEscena } from '#lib/bindings/index.ts';

import { cuadroDePrueba } from '../cuadro';
import { dibujoDe } from './aspecto';
import { Musico } from './banda';
import { ALTO, ANCHO, Muneco, QUIETO } from './muneco';
import { RECINTOS } from './recintos';
import { aRgb, type Rgb, Vista } from './vista';

const LADO_W = 110;
const LADO_H = 104;

export class Probador2D {
  readonly #x: CanvasRenderingContext2D;
  readonly #p = new Vista(LADO_W, LADO_H);
  #musico: Musico | null = null;
  #quien: MusicoEscena | null = null;
  #luz: Rgb = [0, 0, 0];
  /** El color de detrás: la luz se suma, y sobre un hueco dejaría un cerco negro. */
  #fondo = 0;
  #t = 0;
  espalda = false;

  constructor(lienzo: HTMLCanvasElement) {
    [lienzo.width, lienzo.height] = [LADO_W, LADO_H];
    const x = lienzo.getContext('2d');
    if (!x) throw new Error('sin lienzo');
    this.#x = x;
  }

  vestir(m: MusicoEscena, luz: string) {
    this.#quien = m;
    this.#fondo = this.#detras();
    this.#luz = aRgb(luz);
    this.#musico = new Musico(m, RECINTOS.club, 0, [LADO_W / 2, LADO_H - 10]);
  }

  #detras(): number {
    const { canvas } = this.#x;
    this.#x.fillStyle = getComputedStyle(canvas.parentElement ?? canvas).backgroundColor;
    this.#x.fillRect(0, 0, 1, 1);
    return new Uint32Array(this.#x.getImageData(0, 0, 1, 1).data.buffer)[0] ?? 0;
  }

  pintar(dt: number, quieto: boolean) {
    const [m, quien, p] = [this.#musico, this.#quien, this.#p];
    if (!m || !quien) return;
    this.#t += quieto ? 0 : dt;
    p.v.fill(this.#fondo);
    p.haz([LADO_W / 2, 0], LADO_W / 2, LADO_H - 8, 40, this.#luz, 0.9);
    p.brillo(LADO_W / 2, LADO_H - 10, 44, this.#luz, 0.35);
    p.sombra(LADO_W / 2, LADO_H - 10, 20, 4);
    if (this.espalda) {
      const o = new Vista(ANCHO, ALTO);
      new Muneco(dibujoDe(quien)).espalda(o, QUIETO);
      o.contornear();
      p.pon(o, ...m.esquina);
    } else {
      m.posar(cuadroDePrueba(this.#t, dt, quieto));
      p.pon(m.dibujo, ...m.esquina);
    }
    this.#x.putImageData(p.datos, 0, 0);
  }
}
