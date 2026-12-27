/**
 * Por dónde anda quien canta: va de un punto a otro del escenario según lo que pasa
 * en la canción, sin salirse nunca de lo que se puede pisar ni cruzarse con nadie.
 */
import { type Cuadro, deFiesta } from '../cuadro';
import { semilla } from '../propuesta';
import type { Recinto } from './recintos';

/** Lo que se puede pisar del escenario. */
export interface Suelo {
  /** Hasta dónde se llega a cada lado. */
  lado: number;
  /** El borde de delante, detrás de los monitores, y el de atrás. */
  frente: number;
  fondo: number;
  pasarela: number;
}

/** Lo que se deja libre: los monitores y el filo de la tarima. */
const FRENTE = -0.75;
const MEDIA_PASARELA = 0.8;
const PUNTA = 1.2;

export function sueloDe(r: Recinto): Suelo {
  return {
    lado: Math.min(r.paseo * 1.5, r.tarima[1] / 2 - 1),
    frente: FRENTE,
    fondo: r.sitios.voz[2] - 0.35,
    pasarela: r.pasarela
  };
}

/** El punto más cercano en el que se puede estar. */
export function dentro(s: Suelo, x: number, z: number): { x: number; z: number } {
  if (s.pasarela > 0 && z > s.frente && Math.abs(x) <= PUNTA) {
    const enPunta = z > s.pasarela - PUNTA;
    const medio = enPunta ? PUNTA : MEDIA_PASARELA;
    return { x: limita(x, -medio, medio), z: Math.min(z, s.pasarela + PUNTA) };
  }
  return { x: limita(x, -s.lado, s.lado), z: limita(z, s.fondo, s.frente) };
}

const limita = (v: number, a: number, b: number) => Math.max(a, Math.min(b, v));

/** Dos personas no ocupan el mismo sitio: si se acercan, cada una cede un poco. */
export const HUECO = 0.95;
export function separar(s: Suelo, andan: readonly { x: number; z: number }[]) {
  andan.forEach((a, i) => {
    for (const b of andan.slice(i + 1)) {
      const [dx, dz] = [b.x - a.x, b.z - a.z];
      const d = Math.hypot(dx, dz) || 0.01;
      if (d >= HUECO) continue;
      const cede = (HUECO - d) / 2 / d;
      Object.assign(a, dentro(s, a.x - dx * cede, a.z - dz * cede));
      Object.assign(b, dentro(s, b.x + dx * cede, b.z + dz * cede));
    }
  });
}

export class Paso {
  x = 0;
  z = 0;
  /** Metros por segundo, y hacia dónde. */
  rapidez = 0;
  rumbo = 0;
  /** De 0 a 1 en cada par de pasos. */
  zancada = 0;
  #vx = 0;
  #vz = 0;
  #meta = { x: 0, z: 0 };
  #momento = -2;
  #compas = 0;
  #azar: () => number;

  /**
   * `calle` es su franja del escenario, de lado a lado: cada cual tiene la suya.
   * Solo quien lleva el concierto sale a la pasarela.
   */
  constructor(
    readonly suelo: Suelo,
    readonly casa: { x: number; z: number },
    readonly calle: readonly [number, number],
    readonly sale: boolean,
    nombre: string
  ) {
    this.#azar = semilla(nombre);
    this.x = this.#meta.x = casa.x;
    this.z = this.#meta.z = casa.z;
  }

  /** Aparece por un lado y entra andando. */
  entrar(x: number) {
    this.x = x;
  }

  #elegir(c: Cuadro) {
    const { casa, calle, suelo } = this;
    const fuerte = c.climax || c.momento === 'coro';
    if (!c.toca) this.#meta = { ...casa };
    else if (this.sale && suelo.pasarela > 0 && fuerte && deFiesta(c)) {
      this.#meta = { x: (this.#azar() - 0.5) * 1.6, z: suelo.pasarela + this.#azar() * 0.9 };
    } else {
      const ganas = c.balada ? 0.3 : fuerte ? 1 : 0.4 + 0.5 * c.energia;
      const x = calle[0] + (calle[1] - calle[0]) * this.#azar();
      const z = fuerte ? suelo.frente : suelo.frente + (casa.z - suelo.frente) * this.#azar();
      this.#meta = dentro(suelo, casa.x + (x - casa.x) * ganas, z);
    }
  }

  /** El siguiente punto del camino: a la pasarela se entra y se sale por el centro. */
  #hacia(): { x: number; z: number } {
    const { frente } = this.suelo;
    const boca = { x: 0, z: frente };
    const fuera = this.z > frente + 0.05;
    const va = this.#meta.z > frente + 0.05;
    if (va && !fuera && Math.abs(this.x) > MEDIA_PASARELA * 0.7) return boca;
    if (!va && fuera) return boca;
    // Por la pasarela se va recto hasta la punta.
    if (va && this.z < this.suelo.pasarela - PUNTA) return { x: 0, z: this.#meta.z };
    return this.#meta;
  }

  mover(c: Cuadro) {
    const cambia = c.indiceMomento !== this.#momento;
    const cada = c.balada ? 8 : 4;
    if (cambia || (c.compas !== this.#compas && c.compas % cada === 0) || !c.toca) this.#elegir(c);
    this.#momento = c.indiceMomento;
    this.#compas = c.compas;

    const p = this.#hacia();
    const [dx, dz] = [p.x - this.x, p.z - this.z];
    const falta = Math.hypot(dx, dz);
    const tope = c.balada ? 0.65 : 0.9 + 0.5 * c.energia;
    // Frena al llegar, sin pasarse.
    const quiere = falta < 0.06 ? 0 : Math.min(tope, falta * 1.8);
    const k = 1 - Math.exp(-c.dt * 5);
    this.#vx += ((falta > 0 ? (dx / falta) * quiere : 0) - this.#vx) * k;
    this.#vz += ((falta > 0 ? (dz / falta) * quiere : 0) - this.#vz) * k;
    const antes = { x: this.x, z: this.z };
    const [x, z] = [this.x + this.#vx * c.dt, this.z + this.#vz * c.dt];
    // Quien entra por un lado aún no está en su franja.
    const entrando = Math.abs(this.x) > this.suelo.lado;
    const q = entrando ? { x, z } : dentro(this.suelo, x, z);
    this.x = q.x;
    this.z = q.z;
    const anduvo = Math.hypot(this.x - antes.x, this.z - antes.z);
    this.rapidez = c.dt > 0 ? anduvo / c.dt : 0;
    if (this.rapidez > 0.15) this.rumbo = Math.atan2(this.#vx, this.#vz);
    // Cada par de pasos avanza algo más cuanto más deprisa se va.
    this.zancada = (this.zancada + anduvo / (0.75 + 0.35 * this.rapidez)) % 1;
  }
}
