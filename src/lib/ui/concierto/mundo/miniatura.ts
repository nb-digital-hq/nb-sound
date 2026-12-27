/** Recortes de una persona en píxeles, para elegir cómo va. */
import type { Dibujo } from '#lib/bindings/index.ts';

import { ALTO, ANCHO, Muneco, PIE, QUIETO } from './muneco';
import { Pixeles } from './pixel';
import type { Caja } from './recintos';

export type Parte = 'cabeza' | 'torso' | 'piernas' | 'entero';

/** Qué trozo se enseña, contando desde los pies. */
const TROZOS: Record<Parte, Caja> = {
  cabeza: [-20, -66, 40, 42],
  torso: [-16, -32, 32, 24],
  piernas: [-14, -20, 28, 22],
  entero: [-20, -66, 40, 68]
};

export function miniatura(l: HTMLCanvasElement, look: Dibujo, parte: Parte) {
  const [x, y, w, h] = TROZOS[parte];
  const p = new Pixeles(ANCHO, ALTO);
  new Muneco({ ...look, altura: 1 }).frente(p, QUIETO);
  p.contornear();
  [l.width, l.height] = [w, h];
  // Un píxel dibujado ocupa uno y medio de la ventana: se ve sin ocupar media pantalla.
  [l.style.width, l.style.height] = [`${w * 1.5}px`, `${h * 1.5}px`];
  l.getContext('2d')?.putImageData(p.recortar(PIE[0] + x, PIE[1] + y, w, h).datos, 0, 0);
}
