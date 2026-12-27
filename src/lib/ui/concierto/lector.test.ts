import { describe, expect, it } from 'vitest';
import type { Guion } from '#lib/bindings/index.ts';
import { anterior, Lector } from './lector';

const guion: Guion = {
  version: 2,
  conPistas: true,
  suenan: { bateria: true, bajo: true, otros: true },
  duracion: 4,
  bpm: 120,
  pulsos: [0.5, 1, 1.5, 2],
  compases: [0.5, 2.5],
  momentos: [
    { desde: 0.5, hasta: 2.5, tipo: 'verso', energia: 0.4, climax: false },
    { desde: 2.5, hasta: 4, tipo: 'coro', energia: 1, climax: true }
  ],
  bombo: [0.5, 1.5],
  caja: [1, 2],
  platos: [],
  voz: '0'.repeat(20) + 'o'.repeat(20),
  bajo: '',
  otros: '',
  bateria: '',
  energia: ''
};

describe('el lector del guion', () => {
  const l = new Lector(guion);

  it('encuentra lo último que pasó', () => {
    expect(anterior([1, 2, 3], 0.5)).toBe(-1);
    expect(anterior([1, 2, 3], 2)).toBe(1);
    expect(anterior([], 2)).toBe(-1);
  });

  it('lee la envolvente sin escalones y calla fuera de ella', () => {
    expect(l.valor('voz', 0.5)).toBe(0);
    expect(l.valor('voz', 1.5)).toBe(1);
    expect(l.valor('voz', 1)).toBeCloseTo(0.5, 1);
    expect(l.valor('voz', 99)).toBe(0);
    expect(l.valor('bajo', 1)).toBe(0);
  });

  it('sabe cuánto hace de un golpe y cuánto falta', () => {
    expect(l.golpe('caja', 1.25)).toEqual({ desde: 0.25, hasta: 0.75 });
    expect(l.golpe('platos', 1).desde).toBe(Number.POSITIVE_INFINITY);
  });

  it('lleva el pulso, y lo inventa donde no hay', () => {
    expect(l.pulso(1.25)).toEqual({ fase: 0.5, numero: 1, dura: 0.5 });
    expect(l.pulso(3.25).dura).toBe(0.5);
    expect(l.momento(3)?.momento.climax).toBe(true);
    expect(l.momento(0)).toBeNull();
  });
});
