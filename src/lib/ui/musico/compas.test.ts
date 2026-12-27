import { describe, expect, it } from 'vitest';

import { alargar, alternar, rango, suenaEn } from './compas';

const e = (paso: number, dura: number, ...tonos: number[]) => ({
  paso,
  dura,
  tonos,
  ligado: false
});

describe('corregir un compás', () => {
  it('una nota nueva corta la que sonaba y no pisa la siguiente', () => {
    const r = alternar([e(0, 24, 60), e(24, 24, 62)], 12, 64, 48, 48);
    expect(r).toEqual([e(0, 12, 60), e(12, 12, 64), e(24, 24, 62)]);
    expect(suenaEn(r, 20)).toBe(1);
  });

  it('en el mismo ataque suma o quita, y sin notas desaparece', () => {
    const dos = alternar([e(0, 24, 64)], 0, 60, 12, 48);
    expect(dos).toEqual([e(0, 24, 60, 64)]);
    expect(alternar(alternar(dos, 0, 60, 12, 48), 0, 64, 12, 48)).toEqual([]);
  });

  it('se alarga hasta donde cabe', () => {
    const v = [e(0, 12, 60), e(24, 12, 62)];
    expect(alargar(v, 0, 24, 48)[0]?.dura).toBe(24);
    expect(alargar(v, 1, 48, 48)[1]?.dura).toBe(24);
    expect(alargar(v, 0, -12, 48)[0]?.dura).toBe(12);
  });

  it('enseña al menos una octava alrededor', () => {
    expect(rango([e(0, 12, 60)], 50)).toEqual({ bajo: 53, alto: 67 });
    expect(rango([], 50)).toEqual({ bajo: 43, alto: 57 });
  });
});
