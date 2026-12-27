/**
 * El nombre de quien canta, para las pantallas de los lados: una franja al pie, en
 * píxeles o en alta según la escena, que cambia con un fundido corto.
 */
import { MATERIAL } from './colores';

/** Quien canta desde un sitio del escenario; sin color propio, lleva el del escenario. */
export interface Voz {
  nombre: string;
  color: string | null;
}

const FUNDIDO_SEG = 0.18;
/** Hasta aquí se encoge un nombre largo antes de partirlo en dos filas. */
const MINIMO = 0.56;

/** En una fila si cabe; si no, en dos partidas por el espacio más centrado. */
export function filasDe(nombre: string): string[] {
  const medio = nombre.length / 2;
  let corte = -1;
  for (let i = nombre.indexOf(' '); i >= 0; i = nombre.indexOf(' ', i + 1))
    if (corte < 0 || Math.abs(i - medio) < Math.abs(corte - medio)) corte = i;
  return corte < 0 ? [nombre] : [nombre.slice(0, corte), nombre.slice(corte + 1)];
}

export class Rotulo {
  readonly lienzo = document.createElement('canvas');
  /** De 0 a 1: cuánto se ve. */
  alfa = 0;
  readonly #pixeles: boolean;
  readonly #familia: string;
  #puesto = '';

  constructor(ancho: number, alto: number, pixeles: boolean, familia: string) {
    [this.lienzo.width, this.lienzo.height] = [ancho, alto];
    this.#pixeles = pixeles;
    this.#familia = familia;
  }

  /** Dice si cambió el dibujo. */
  mover(dt: number, nombre: string, color: string): boolean {
    const clave = nombre && `${nombre}|${color}`;
    const paso = dt / FUNDIDO_SEG;
    if (clave === this.#puesto) {
      this.alfa = clave ? Math.min(1, this.alfa + paso) : 0;
      return false;
    }
    this.alfa -= paso;
    if (this.#puesto && this.alfa > 0) return false;
    this.alfa = 0;
    this.#puesto = clave;
    if (clave) this.#dibujar(nombre, color);
    return clave !== '';
  }

  #dibujar(nombre: string, color: string) {
    const x = this.lienzo.getContext('2d', { willReadFrequently: this.#pixeles });
    if (!x) return;
    const { width: w, height: h } = this.lienzo;
    const cabe = w * 0.92;
    const letra = (tam: number) => {
      x.font = `800 ${Math.round(tam)}px ${this.#familia}`;
    };
    const largo = (filas: string[]) => Math.max(...filas.map((f) => x.measureText(f).width));
    let filas = [nombre];
    let tam = h * 0.62;
    letra(tam);
    if (largo(filas) * MINIMO > cabe) {
      filas = filasDe(nombre);
      tam = h * (filas.length > 1 ? 0.4 : 0.62);
      letra(tam);
    }
    letra(tam * Math.min(1, cabe / largo(filas)));
    x.clearRect(0, 0, w, h);
    x.textAlign = 'center';
    x.textBaseline = 'middle';
    x.fillStyle = color;
    filas.forEach((f, i) => {
      x.fillText(f, w / 2, h * (filas.length > 1 ? 0.32 + i * 0.42 : 0.55), cabe);
    });
    if (this.#pixeles) this.#afilar(x, w, h);
    // La franja va por detrás de las letras, con un filo del color de su voz.
    x.globalCompositeOperation = 'destination-over';
    x.fillRect(0, 0, w, Math.max(1, Math.round(h * 0.05)));
    x.globalAlpha = 0.78;
    x.fillStyle = MATERIAL.sombra;
    x.fillRect(0, 0, w, h);
    x.globalAlpha = 1;
    x.globalCompositeOperation = 'source-over';
  }

  /** Sin bordes suaves: cada píxel, entero o nada. */
  #afilar(x: CanvasRenderingContext2D, w: number, h: number) {
    const d = x.getImageData(0, 0, w, h);
    for (let i = 3; i < d.data.length; i += 4) d.data[i] = (d.data[i] ?? 0) > 110 ? 255 : 0;
    x.putImageData(d, 0, 0);
  }
}
