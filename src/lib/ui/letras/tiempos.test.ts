import { describe, expect, it } from 'vitest';
import { lineaEn, palabrasEn } from './tiempos.ts';

const linea = (inicio: number | null, ...p: [number | null, number | null][]) => ({
  inicioMs: inicio,
  palabras: p.map(([a, b]) => ({ inicioMs: a, finMs: b }))
});

describe('tiempos de la letra por palabra', () => {
  it('la primera palabra se pinta aunque empiece antes que la línea', () => {
    const l = linea(1000, [940, 1200], [1250, 1500]);
    expect(lineaEn(950, [l])).toBe(0);
    expect(palabrasEn(950, l)).toEqual({ hasta: 0, sonando: 0 });
  });

  it('la primera palabra se pinta exactamente en su inicio', () => {
    const l = linea(1000, [1000, 1200], [1300, 1500]);
    expect(palabrasEn(1000, l).hasta).toBe(0);
    expect(palabrasEn(999, l).hasta).toBe(-1);
  });

  it('en la pausa tras la primera palabra sigue pintada (no vuelve a -1)', () => {
    const l = linea(1000, [1000, 1100], [2000, 2300]);
    expect(palabrasEn(1600, l)).toEqual({ hasta: 0, sonando: -1 });
  });

  it('una primera palabra sin tiempo empieza con la línea', () => {
    const l = linea(1000, [null, null], [1400, 1600]);
    expect(palabrasEn(1000, l).hasta).toBe(0);
    expect(palabrasEn(1500, l).hasta).toBe(1);
  });

  it('cada palabra, la primera incluida, se pinta a su tiempo', () => {
    const l = linea(500, [500, 700], [800, 900], [1000, 1200]);
    const pintadas = [500, 800, 1000].map((ms) => palabrasEn(ms, l).hasta);
    expect(pintadas).toEqual([0, 1, 2]);
  });
});
