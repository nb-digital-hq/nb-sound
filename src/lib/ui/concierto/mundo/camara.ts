/**
 * La cámara del concierto en 2D. Amplía siempre un número entero de veces, para que
 * cada píxel siga siendo un cuadrado, y nunca enseña lo que hay fuera del recinto.
 */
import type { PapelBanda } from '#lib/bindings/index.ts';

import { type ModoCamara, PASEO_SEG, Reloj, Resorte } from '../camaras';
import type { Cuadro } from '../cuadro';
import { semilla } from '../propuesta';
import type { Recinto } from './recintos';

export type Plano = 'general' | 'publico' | 'voz' | Exclude<PapelBanda, 'voz' | 'coros'>;

const DE_CERCA: readonly Plano[] = ['guitarra', 'bajo', 'bateria', 'teclado'];
const PASEO: readonly Plano[] = ['general', 'voz', 'publico'];

/** Lo que la cámara necesita saber de quien está en escena. */
export interface EnEscena {
  papel: PapelBanda;
  x: number;
  y: number;
}

function planosPara(c: Cuadro): readonly Plano[] {
  if (c.fase === 'apertura') return ['publico', 'general'];
  if (!c.toca) return ['general', 'publico', 'voz'];
  if (c.climax) return ['general', 'publico', 'general', 'voz'];
  if (c.balada) return ['voz', 'general', 'voz', 'publico', 'teclado'];
  if (c.momento === 'coro') return ['general', 'voz', 'publico', 'guitarra', 'bateria'];
  if (c.voz > 0.25) return ['voz', 'general', 'voz', ...DE_CERCA];
  return [...DE_CERCA, 'general'];
}

/** El próximo plano: nunca el mismo, y según lo que pasa en la canción. */
export function elegirPlano(c: Cuadro, anterior: Plano, azar: number): Plano {
  const v = planosPara(c).filter((p) => p !== anterior);
  return v[Math.min(v.length - 1, Math.floor(azar * v.length))] ?? 'general';
}

/** Cuántas veces se amplía como poco para que el recinto llene la ventana. */
export const escalaMinima = (r: Recinto, w: number, h: number): number =>
  Math.max(1, Math.ceil(Math.max(w / r.ancho, h / r.alto) - 1e-6));

function dura(c: Cuadro, calma: boolean): number {
  if (calma) return 18;
  if (c.balada) return 11;
  return c.climax ? 5 : 7;
}

const acotar = (v: number, a: number, b: number) => Math.min(Math.max(a, b), Math.max(a, v));

export class Camara {
  plano: Plano = 'publico';
  escala = 2;
  /** El centro de lo que se ve, en píxeles del mundo. */
  readonly #x = new Resorte();
  readonly #y = new Resorte();
  readonly #reloj = new Reloj();
  #modo: ModoCamara = 'suave';
  /** Si ya se ha colocado alguna vez. */
  #puesta = false;
  #cambia = true;
  readonly #r: Recinto;
  readonly #azar = semilla('camara 2D');
  #w = 1;
  #h = 1;
  #min = 1;
  #desde = 0;
  #momento = -2;
  #compas = 0;
  #fase = '';
  #lado = 1;
  #corte = true;
  #suma = 0;

  constructor(r: Recinto) {
    this.#r = r;
    this.#x.poner(r.ancho / 2);
    this.#y.poner(r.alto / 2);
  }

  get modo(): ModoCamara {
    return this.#modo;
  }

  set modo(m: ModoCamara) {
    this.#cambia ||= m !== this.#modo;
    this.#modo = m;
  }

  medir(w: number, h: number) {
    [this.#w, this.#h] = [w, h];
    this.#min = escalaMinima(this.#r, w, h);
    this.escala = Math.max(this.#min, Math.min(this.escala, this.#min * 3));
    this.#corte = true;
    this.#encajar();
  }

  /** Al volver a montar la misma escena, sigue donde estaba. */
  heredar(otra: Camara) {
    this.#modo = otra.#modo;
    if (otra.#r !== this.#r) return;
    this.escala = acotar(otra.escala, this.#min, this.#min * 3 + 1);
    this.#poner(otra.#x.v, otra.#y.v);
    this.#puesta = otra.#puesta;
    this.#corte = false;
  }

  /** Lo que se ve: esquina y tamaño, en píxeles del mundo. */
  get vista(): readonly [number, number, number, number] {
    const [w, h] = [this.#w / this.escala, this.#h / this.escala];
    return [this.#x.v - w / 2, this.#y.v - h / 2, w, h];
  }

  /** El mundo sigue al puntero. */
  arrastrar(px: number, py: number) {
    const k = devicePixelRatio / this.escala;
    this.#poner(this.#x.v - px * k, this.#y.v - py * k);
  }

  empujar(x: number, y: number) {
    const k = 1 / this.escala / 12;
    this.#poner(this.#x.v + x * this.#w * k, this.#y.v + y * this.#h * k);
  }

  /** La rueda suma hasta que toca un paso entero. */
  acercar(d: number) {
    this.#suma -= d;
    if (Math.abs(this.#suma) < 0.05) return;
    const paso = Math.sign(this.#suma);
    this.#suma = 0;
    this.escala = acotar(this.escala + paso, this.#min, this.#min * 3 + 1);
    this.#encajar();
  }

  /** Lo más cerca de un punto que se puede poner el centro sin enseñar lo de fuera. */
  #dentro(x: number, y: number): readonly [number, number] {
    const [mw, mh] = [this.#w / this.escala / 2, this.#h / this.escala / 2];
    return [acotar(x, mw, this.#r.ancho - mw), acotar(y, mh, this.#r.alto - mh)];
  }

  #poner(x: number, y: number) {
    const [a, b] = this.#dentro(x, y);
    this.#x.poner(a);
    this.#y.poner(b);
  }

  #encajar() {
    this.#poner(this.#x.v, this.#y.v);
  }

  /** Si toca otro plano. La suave cambia menos, y nunca a mitad de compás. */
  #toca(c: Cuadro, calma: boolean): boolean {
    if (this.#cambia || c.fase !== this.#fase) return true;
    const suave = this.#modo === 'suave';
    if (!suave && c.indiceMomento !== this.#momento && this.#desde > 3) return true;
    const minimo = suave ? PASEO_SEG : dura(c, calma);
    return this.#desde > minimo && (!c.toca || c.compas !== this.#compas);
  }

  mover(c: Cuadro, banda: readonly EnEscena[], calma: boolean) {
    const dt = this.#reloj.paso();
    // Libre se queda donde la dejen; la primera vez, ante todo el escenario.
    if (this.#modo === 'libre' && this.#puesta) return;
    this.#puesta = true;
    const [x, y, e, tiempo] = this.#meta(c, banda, calma);
    if (e !== this.escala) {
      this.escala = e;
      this.#encajar();
    }
    const [a, b] = this.#dentro(x, y);
    this.#x.ir(a, this.#corte ? 0 : tiempo, dt);
    this.#y.ir(b, this.#corte ? 0 : tiempo, dt);
    this.#corte = false;
    // De camino podría asomarse un instante, si la ventana cambió.
    if (tiempo > 0) [this.#x.v, this.#y.v] = this.#dentro(this.#x.v, this.#y.v);
  }

  /** A dónde va la cámara, con qué aumento y cuánto tarda; cero es un corte. */
  #meta(
    c: Cuadro,
    banda: readonly EnEscena[],
    calma: boolean
  ): readonly [number, number, number, number] {
    if (this.#modo === 'suave' || this.#modo === 'cine') {
      const corta = this.#elegir(c, banda, calma);
      const [x, y, e] = this.#encuadrar(banda);
      // Acercarse va a saltos enteros: la suave no se acerca, solo pasea.
      if (this.#modo === 'suave') return [x, y, this.#min, 3];
      return [x, y, e, corta ? 0 : 0.9];
    }
    if (this.#modo === 'letra') {
      const [x, y, w, h] = this.#r.pantalla;
      const cabe = Math.floor(Math.min(this.#w / (w + 8), this.#h / (h + 8)));
      return [x + w / 2, y + h / 2, acotar(cabe, this.#min, this.#min * 3 + 1), 0.6];
    }
    this.plano = this.#modo === 'artista' ? 'voz' : 'general';
    this.#desde = 6;
    const [x, y, e] = this.#encuadrar(banda);
    // De cerca de verdad: el doble que el plano general, y algo más.
    return [x, y, this.#modo === 'artista' ? Math.max(e, this.#min * 2 + 1) : e, 0.6];
  }

  /** Cambia de plano si toca, y dice si lo ha hecho. */
  #elegir(c: Cuadro, banda: readonly EnEscena[], calma: boolean): boolean {
    this.#desde += c.dt;
    const toca = this.#toca(c, calma);
    if (toca) {
      const azar = this.#azar();
      const otros = PASEO.filter((p) => p !== this.plano);
      const p =
        this.#modo === 'suave'
          ? (otros[Math.floor(azar * otros.length)] ?? 'general')
          : elegirPlano(c, this.plano, azar);
      const falta = DE_CERCA.includes(p) && !banda.some((m) => m.papel === p);
      this.plano = falta ? 'general' : p;
      this.#lado = this.#azar() > 0.5 ? 1 : -1;
      this.#desde = 0;
      this.#cambia = false;
      this.#momento = c.indiceMomento;
      this.#fase = c.fase;
    }
    this.#compas = c.compas;
    return toca;
  }

  #encuadrar(banda: readonly EnEscena[]): readonly [number, number, number] {
    const { tarima, pantalla, alto } = this.#r;
    const [tx, ty, tw, th] = tarima;
    const centro = tx + tw / 2;
    const t = Math.min(1, this.#desde / 12);
    const s = this.#lado;
    const min = this.#min;
    if (this.plano === 'general') {
      // Que la pantalla quede siempre dentro, aunque la ventana sea baja.
      const media = this.#h / min / 2;
      const y = Math.min(ty + th * 0.7, pantalla[1] - 14 + media);
      return [centro + s * (1 - t * 2) * tw * 0.05, y, min];
    }
    if (this.plano === 'publico')
      return [centro + s * (1 - t) * tw * 0.3, alto - (this.#h / min) * (0.42 + t * 0.16), min];
    const quien =
      banda.find((m) => m.papel === this.plano) ?? banda.find((m) => m.papel === 'voz') ?? banda[0];
    if (!quien) return [centro, ty + th / 2, min + 1];
    const cerca = min + Math.max(1, Math.round(min * (this.plano === 'voz' ? 0.7 : 0.5)));
    return [quien.x + s * (1 - t * 2) * 12, quien.y - 34, cerca];
  }
}
