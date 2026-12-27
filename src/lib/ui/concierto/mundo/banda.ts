/**
 * Quien está en el escenario: qué postura le toca en cada instante, según lo que
 * suena, y por dónde se mueve.
 */
import type { MusicoEscena, PapelBanda } from '#lib/bindings/index.ts';

import { type Cuadro, cantaEl, cantanCoros, deFiesta } from '../cuadro';
import { semilla } from '../propuesta';
import { dibujoDe } from './aspecto';
import {
  baqueta,
  bateria,
  cuerdas,
  enMastil,
  microfono,
  pieDeMicro,
  teclado
} from './instrumentos';
import { ALTO, ANCHO, Muneco, medir, PIE, type Pose, QUIETO } from './muneco';
import { Pixeles } from './pixel';
import type { Recinto } from './recintos';
import type { Vista } from './vista';

type Punto = readonly [number, number];
type Mutable<T> = { -readonly [K in keyof T]: T[K] };

const mezcla = (a: Punto, b: Punto, k: number): Punto => [
  a[0] + (b[0] - a[0]) * k,
  a[1] + (b[1] - a[1]) * k
];
const suave = (k: number) => k * k * (3 - 2 * k);

/** Cuánto suena lo que toca cada papel. */
function suena(papel: PapelBanda, c: Cuadro): number {
  if (papel === 'bajo') return c.bajo;
  if (papel === 'bateria') return c.bateria;
  return papel === 'coros' ? c.voz : c.otros;
}

export class Musico {
  x: number;
  y: number;
  /** Hacia dónde mira: alguien o algo del escenario. */
  mira: number | null = null;
  /** Dónde queda su cara dentro del dibujo. */
  cara: Punto = [0, 0];
  canta = 0;
  readonly dibujo = new Pixeles(ANCHO, ALTO);
  readonly #m: Muneco;
  readonly #azar: () => number;
  readonly #casa: Punto;
  #meta: Punto;
  #anda = 0;
  #pasos = 0;
  #plan = -1;
  #gesto = 0;
  #boca = 0;

  constructor(
    readonly quien: MusicoEscena,
    readonly r: Recinto,
    /** 0 quien da el concierto; del 1 en adelante, quienes invita. */
    readonly sitio: number,
    donde: Punto
  ) {
    [this.x, this.y] = donde;
    this.#casa = donde;
    this.#meta = donde;
    this.#m = new Muneco(dibujoDe(quien));
    this.#azar = semilla(`${quien.persona}${quien.papel}${sitio}`);
  }

  /** Comparte el frente del escenario: cada voz se queda en su franja. */
  acompanado = false;

  get papel(): PapelBanda {
    return this.quien.papel;
  }

  /** La esquina del dibujo en el mundo. */
  get esquina(): Punto {
    return [Math.round(this.x) - PIE[0], Math.round(this.y) - PIE[1]];
  }

  mover(c: Cuadro) {
    if (this.papel === 'voz') {
      this.canta = cantaEl(c, this.sitio);
      this.#pasear(c);
    } else this.canta = this.papel === 'coros' ? cantanCoros(c) : 0;
    this.#dibujar(c);
  }

  /** Toca sin moverse del sitio. */
  posar(c: Cuadro) {
    this.canta = this.papel === 'voz' || this.papel === 'coros' ? c.voz : 0;
    this.#dibujar(c);
  }

  /** Quien canta se mueve: por su franja y, en lo alto, hasta la punta de la pasarela. */
  #pasear(c: Cuadro) {
    const plan = c.toca ? (c.compas >> (c.balada ? 3 : 2)) + c.indiceMomento * 1000 : -2;
    if (plan !== this.#plan) {
      this.#plan = plan;
      this.#gesto = Math.floor(this.#azar() * 6);
      this.#meta = this.#destino(c);
    }
    const [mx, my] = this.#ruta();
    const [dx, dy] = [mx - this.x, my - this.y];
    const d = Math.hypot(dx, dy);
    const v = (c.balada ? 16 : 34) * c.dt;
    this.#anda = d > 1 ? 1 : 0;
    const k = d > v ? v / d : 1;
    this.x += dx * k;
    this.y += dy * k;
    this.#pasos += this.#anda * c.dt * (c.balada ? 1 : 1.9);
  }

  /** A la pasarela se entra y se sale por el centro. */
  #ruta(): Punto {
    const [tx, ty, tw, th] = this.r.tarima;
    const [centro, borde] = [tx + tw / 2, ty + th - 6];
    const [ahi, va] = [this.y > borde, this.#meta[1] > borde];
    if (ahi === va) return this.#meta;
    if (ahi) return [centro, borde - 2];
    return Math.abs(this.x - centro) > 4 ? [centro, borde - 2] : this.#meta;
  }

  /** Llega andando desde un lado del escenario. */
  entrar(x: number) {
    this.x = x;
  }

  get pie(): number {
    return this.y;
  }

  pintar(v: Vista) {
    v.sombra(Math.round(this.x), Math.round(this.y));
    v.pon(this.dibujo, ...this.esquina);
  }

  #destino(c: Cuadro): Punto {
    const [x, y] = this.#casa;
    if (!c.toca) return this.#casa;
    const ancho = this.acompanado || this.sitio > 0 ? 12 : this.r.paseo;
    if (
      this.sitio === 0 &&
      this.r.pasarela &&
      (c.climax || c.momento === 'coro') &&
      this.#azar() > 0.35
    )
      return [this.r.tarima[0] + this.r.tarima[2] / 2, this.r.pasarela[0] - 8 - this.#azar() * 50];
    return [x + (this.#azar() * 2 - 1) * ancho, y + (this.#azar() * 2 - 1) * 5];
  }

  #dibujar(c: Cuadro) {
    const p = this.dibujo;
    p.limpiar();
    const q = this.#pose(c);
    const color = this.quien.colorDetalle;
    const suelo = PIE[1];
    const papel = this.papel;
    if (papel === 'guitarra' || papel === 'bajo') {
      this.#m.frente(p, q, (o, d) => cuerdas(o, d, color, papel === 'bajo'));
    } else if (papel === 'teclado') {
      this.#m.frente(p, q, (o, d) => teclado(o, d, color, suelo));
    } else if (papel === 'bateria') {
      this.#baterista(p, q, c, color);
    } else {
      const d = this.#m.frente(p, q);
      if (papel === 'coros') pieDeMicro(p, d.hombros[0] + 1, d.cara[1] + 19, suelo + 2);
      else {
        const [mx, my] = q.manos[1];
        microfono(p, Math.round(d.hombros[0] + mx), Math.round(d.hombros[1] + my) - 1, -1);
      }
    }
    const d = medir(this.#m.look, q);
    this.cara = d.cara;
    p.contornear();
  }

  #baterista(p: Pixeles, q: Pose, c: Cuadro, color: string) {
    const d = this.#m.frente(p, q);
    const suelo = PIE[1] + 4;
    const g = { bombo: c.bombo, caja: c.caja, platos: Math.exp(-c.desde.platos * 5) };
    bateria(p, PIE[0], suelo, color, g);
    q.manos.forEach(([mx, my], i) => {
      const [x, y] = [d.hombros[0] + mx, d.hombros[1] + my];
      baqueta(p, x, y, x + (i ? 7 : -7), y + (this.#golpea[i] ? 5 : -7));
    });
  }
  #golpea: [boolean, boolean] = [false, false];

  #pose(c: Cuadro): Pose {
    const fuerza = suena(this.papel, c);
    const baila = c.toca
      ? Math.exp(-c.pulso * 3.2) * (0.35 + 0.65 * Math.max(fuerza, c.energia))
      : 0;
    const vaiven = Math.sin((c.numeroPulso + c.pulso) * Math.PI);
    const calma = c.balada ? 0.5 : 1;
    const q: Mutable<Pose> = {
      ...QUIETO,
      hunde: Math.round(baila * 2.4 * calma),
      ladea: c.toca ? vaiven * 1.6 * calma : Math.sin(c.reloj * 0.9 + this.sitio) * 0.5,
      cabeza: [0, c.toca && !c.balada ? Math.round(baila * 1.2) : 0],
      cierra: this.#parpadea(c)
    };
    q.gira = this.#mirada(c, vaiven);
    this.#abrir(c);
    q.boca = this.#boca;
    q.manos = this.#manos(c, q, fuerza);
    if (this.papel === 'voz') {
      q.paso = this.#anda ? this.#pasos % 1 : null;
      q.delante = [false, true];
    }
    if (!c.toca && this.papel !== 'bateria' && this.papel !== 'teclado') this.#descanso(c, q);
    return q;
  }

  #parpadea(c: Cuadro): boolean {
    const t = (c.reloj + this.sitio * 1.7 + this.quien.persona.charCodeAt(1)) % 3.7;
    // En las notas largas de una balada se cierran los ojos.
    return t < 0.13 || (c.balada && this.canta > 0.62 && c.reloj % 9 < 5);
  }

  #mirada(c: Cuadro, vaiven: number): number {
    if (this.mira !== null && this.canta < 0.12) return Math.sign(this.mira - this.x) * 2;
    const lento = Math.sin(c.reloj * 0.5 + this.sitio * 2) * 1.6;
    return c.toca ? lento + vaiven * 0.6 : lento;
  }

  #abrir(c: Cuadro) {
    const quiere =
      this.canta < 0.1
        ? 0
        : 1 + Math.min(2, Math.floor(this.canta * 3.4 + 0.3 * Math.sin(c.reloj * 23)));
    this.#boca = quiere;
  }

  #manos(c: Cuadro, q: Pose, fuerza: number): readonly [Punto, Punto] {
    const d = medir(this.#m.look, q);
    switch (this.papel) {
      case 'guitarra':
      case 'bajo': {
        const bajo = this.papel === 'bajo';
        const rasga = Math.sin(c.pulso * Math.PI * (bajo ? 2 : 4)) * (1 + 3 * fuerza);
        const traste = 0.45 + 0.35 * Math.abs(Math.sin(c.compas * 2.3 + (c.numeroPulso >> 1)));
        return [[-7, d.cadera - d.hombros[1] - 3 + rasga], enMastil(d, traste, bajo)];
      }
      case 'teclado': {
        const y = d.cadera - d.hombros[1] - 1;
        const toca = (k: number) =>
          Math.round(
            Math.max(0, Math.sin((c.numeroPulso + c.pulso) * Math.PI * 2 + k)) * 2.4 * fuerza
          );
        const lado = Math.sin(c.compas * 1.7) * 4;
        return [
          [-10 + lado, y - toca(0)],
          [9 + lado * 0.6, y - toca(2.4)]
        ];
      }
      case 'bateria':
        return this.#baquetas(c, d.cadera - d.hombros[1]);
      case 'coros':
        return this.#coros(c);
      default:
        return this.#gestos(c);
    }
  }

  /** Cada mano baja justo cuando suena lo suyo, no después. */
  #baquetas(c: Cuadro, alto: number): readonly [Punto, Punto] {
    const cae = (g: { hasta: number; desde: number }) => {
      const sube = Math.min(1, g.hasta / 0.12, g.desde / 0.1);
      return c.toca ? suave(Math.max(0, sube)) : 0.4;
    };
    const caja = cae({ hasta: c.proximo.caja, desde: c.desde.caja });
    const platos = cae({ hasta: c.proximo.platos, desde: c.desde.platos });
    this.#golpea = [caja < 0.35, platos < 0.35];
    return [
      [-15, alto - 4 - caja * 11],
      [16 - (c.climax ? 0 : 3), alto - 12 - platos * 10]
    ];
  }

  #coros(c: Cuadro): readonly [Punto, Punto] {
    if (deFiesta(c) && (c.momento === 'coro' || c.climax)) {
      const abre = 2 + 5 * Math.min(1, c.pulso * 2);
      return [
        [-abre, -14 + abre * 0.4],
        [abre, -14 + abre * 0.4]
      ];
    }
    const v = Math.sin((c.numeroPulso + c.pulso) * Math.PI) * 3;
    return [
      [-11 + v * 0.4, 9 - v],
      [11 + v * 0.4, 9 + v]
    ];
  }

  /** Quien canta: una mano lleva el micrófono y la otra cuenta la canción. */
  #gestos(c: Cuadro): readonly [Punto, Punto] {
    const micro: Punto = this.canta > 0.08 || c.toca ? [7, 2] : [11, 9];
    const late = Math.exp(-c.pulso * 4);
    const libres: Record<number, Punto> = {
      0: [-12, 14],
      1: [-15, -4 - late * 3],
      2: [-17, 4 + late * 2],
      3: [-4, 6],
      4: [-10, -18 - late * 3],
      5: [-14, 10 - late * 4]
    };
    let otra = libres[this.#gesto] as Punto;
    if (c.climax) otra = [-9, -20 - late * 4];
    else if (c.balada) otra = this.#gesto % 2 ? [-3, 6] : [-15, 3 + Math.sin(c.reloj) * 2];
    return [mezcla([-12, 14], otra, Math.min(1, 0.4 + this.canta * 2)), micro];
  }

  /** Entre canciones: saludar, aplaudir al público, dar las gracias. */
  #descanso(c: Cuadro, q: Mutable<Pose>) {
    if (c.fase === 'final' || c.fase === 'entre') {
      const v = Math.sin(c.reloj * 8 + this.sitio) * 3;
      if (this.papel === 'voz')
        q.manos = [
          [-13 + v, -17],
          [11, 8]
        ];
      else if (this.papel === 'coros')
        q.manos = [
          [-3 - Math.abs(v), -2],
          [3 + Math.abs(v), -2]
        ];
    }
    // La reverencia de la despedida.
    if (c.fase === 'final' && c.restan < 9 && c.restan > 6) q.cabeza = [0, 5];
  }
}
