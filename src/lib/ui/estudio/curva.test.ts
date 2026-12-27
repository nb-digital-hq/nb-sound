import { describe, expect, it } from 'vitest';

import { DB_MAX, dbDe, hzDe, PUNTOS, textoDb, textoHz, trazo, xDe, yDe } from './curva';

describe('la gráfica del ecualizador', () => {
  it('va y vuelve entre frecuencia y posición', () => {
    for (const hz of [20, 100, 1000, 12_345, 20_000]) expect(hzDe(xDe(hz))).toBeCloseTo(hz, 3);
    expect(xDe(1)).toBe(0);
    expect(hzDe(2)).toBeCloseTo(20_000);
  });

  it('va y vuelve entre decibelios y altura, sin salirse', () => {
    for (const db of [-18, -3.5, 0, 6, 18]) expect(dbDe(yDe(db))).toBeCloseTo(db);
    expect(yDe(99)).toBe(0);
    expect(dbDe(5)).toBe(-DB_MAX);
  });

  it('dibuja una curva plana en el centro', () => {
    expect(trazo([0, 0, 0], 100, 40)).toBe('M0.0 20.0L50.0 20.0L100.0 20.0');
    expect(PUNTOS).toHaveLength(240);
  });

  it('escribe las cifras como se leen', () => {
    expect([textoHz(62.4), textoHz(2500), textoHz(12_000)]).toEqual([
      '62 Hz',
      '2.50 kHz',
      '12.0 kHz'
    ]);
    expect([textoDb(3), textoDb(-1.25), textoDb(0)]).toEqual(['+3.0 dB', '-1.3 dB', '0.0 dB']);
  });
});
