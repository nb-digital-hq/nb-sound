/**
 * A dónde van las manos que sujetan algo. Lo demás —bailar, gesticular, saludar— son
 * movimientos capturados (`baile.ts`): aquí solo se dice dónde agarra cada mano, en
 * los ejes de lo que toca.
 */
import { Vector3 } from 'three';

import type { PapelBanda } from '#lib/bindings/index.ts';

import type { Cuadro } from '../cuadro';
import { BAQUETA, type Cuerdas, PARCHES, TECLAS } from './instrumentos';

/** Una mano que agarra: dónde queda el puño y hacia dónde van los dedos y la palma. */
export interface Agarre {
  punto: Vector3;
  dedos: Vector3;
  palma: Vector3;
  cierra: number;
  pulgar: number;
}

export const agarre = (): Agarre => ({
  punto: new Vector3(),
  dedos: new Vector3(0, 0, 1),
  palma: new Vector3(0, -1, 0),
  cierra: 0.2,
  pulgar: 0.2
});

export const deCuerda = (p: PapelBanda): boolean => p === 'guitarra' || p === 'bajo';

const suave = (x: number) => x * x * (3 - 2 * x);

/** Los acordes por los que pasa la mano izquierda: cambia con el compás. */
const TRASTES = [5, 7, 3, 8, 5, 10, 7, 2];

/** Rasguea en corcheas; el bajo pulsa cada tiempo. */
export function aLasCuerdas(
  der: Agarre,
  izq: Agarre,
  i: Cuerdas,
  esBajo: boolean,
  c: Cuadro,
  t: number
) {
  const f = c.toca ? (esBajo ? c.bajo : c.otros) : 0;
  const n = c.numeroPulso + c.pulso;
  const golpe = f > 0.08 ? Math.sin(n * (esBajo ? 1 : 2) * Math.PI * 2) : 0;
  const amplio = esBajo ? 0.011 : 0.02 + 0.03 * f;
  der.punto.set(i.pulsa + 0.004 * golpe, 0.012 + amplio * golpe, i.alto + 0.026);
  der.dedos.set(0.82, -0.42 + 0.22 * golpe, -0.12);
  der.palma.set(-0.12, -0.3, -0.95);
  der.cierra = esBajo ? 0.42 : 0.62;
  der.pulgar = 0.5;
  // Cambia de sitio cada dos tiempos, deslizándose, y vibra en las notas largas.
  const paso = Math.floor(n / 2) + (esBajo ? 3 : 0);
  const [a, b] = [paso - 1, paso].map((k) => TRASTES[((k % 8) + 8) % 8] as number) as [
    number,
    number
  ];
  const llega = suave(Math.min(1, ((n / 2) % 1) * 5));
  const x = i.traste(a + (b - a) * llega) + 0.012;
  const vibra = f > 0.5 && llega === 1 ? Math.sin(t * 34) * 0.0014 : 0;
  izq.punto.set(x + vibra, 0.004, i.alto - 0.024);
  izq.dedos.set(-0.32, 0.86, 0.4);
  izq.palma.set(-0.28, 0.32, -0.9);
  izq.cierra = 0.6 + 0.05 * Math.sin(n * Math.PI);
  izq.pulgar = 0.12;
}

/** La baqueta sube y llega abajo justo cuando suena. */
function baqueta(a: Agarre, donde: readonly [number, number, number], alza: number, gira: number) {
  const sube = -0.16 + 1.05 * alza;
  a.dedos.set(gira, sube, 1).normalize();
  a.palma.set(0, -1, sube);
  // El puño sale de la punta: así el golpe cae siempre en el parche.
  a.punto.set(...donde).addScaledVector(a.dedos, -BAQUETA);
  a.punto.y += 0.012 + 0.1 * alza;
  a.cierra = 0.86;
  a.pulgar = 0.6;
}

export function aLaBateria(der: Agarre, izq: Agarre, c: Cuadro) {
  if (!c.toca) {
    baqueta(der, PARCHES.ride, 0.16, -0.12);
    baqueta(izq, PARCHES.caja, 0.2, -0.3);
    der.punto.y -= 0.12;
    return;
  }
  const alza = (que: 'caja' | 'platos') =>
    suave(Math.max(0, Math.min(1, c.desde[que] / 0.11, c.proximo[que] / 0.13)));
  const fuerte = c.climax || c.momento === 'coro';
  baqueta(der, PARCHES.ride, alza('platos') * (fuerte ? 0.75 : 0.42), -0.12);
  baqueta(izq, PARCHES.caja, alza('caja') * (fuerte ? 0.95 : 0.7), -0.3);
}

/** Cuánto pisa el pie del bombo, de 0 a 1. */
export const pisa = (c: Cuadro): number =>
  c.toca ? 1 - Math.min(1, c.desde.bombo / 0.09, c.proximo.bombo / 0.11) : 0;

/** `z` es dónde está el teclado. */
export function aLasTeclas(der: Agarre, izq: Agarre, z: number, c: Cuadro, t: number) {
  const f = c.toca ? Math.max(0.15, c.otros) : 0;
  const n = c.numeroPulso + c.pulso;
  const nota = (k: number) => Math.max(0, Math.sin((n * 2 + k) * Math.PI)) * f;
  const paso = Math.floor(n / 4);
  const llega = suave(Math.min(1, ((n / 4) % 1) * 7));
  const donde = (k: number) =>
    (Math.sin((paso - 1) * 2.3 + k) * (1 - llega) + Math.sin(paso * 2.3 + k) * llega) * 0.11;
  [der, izq].forEach((a, i) => {
    const s = i === 0 ? -1 : 1;
    const x = s * 0.21 + donde(i * 2) + 0.012 * Math.sin(t * 2.1 + i);
    a.punto.set(x, TECLAS + 0.052 + 0.02 * nota(i), z - 0.12);
    a.dedos.set(s * -0.16, -0.3 + 0.24 * nota(i), 1);
    a.palma.set(0, -1, -0.3);
    a.cierra = 0.3 - 0.1 * nota(i);
    a.pulgar = 0.1;
  });
}
