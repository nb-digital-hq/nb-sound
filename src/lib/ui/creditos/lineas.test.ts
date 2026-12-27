import { describe, expect, it } from 'vitest';

import type { LineaTemporizada } from '#lib/bindings/index.ts';

import { lineasDe, partesDe } from './lineas';

const linea = (a: number, b: number, texto: string): LineaTemporizada => ({
  inicioMs: a,
  finMs: b,
  palabras: [{ texto, inicioMs: null, finMs: null, confianza: null }]
});

describe('quién canta cada línea', () => {
  const letra = [linea(0, 1000, 'a'), linea(1000, 2000, 'b'), linea(4000, 5000, 'c')];

  it('reparte las partes entre las líneas y las vuelve a juntar', () => {
    const partes = [
      { desdeMs: 0, hastaMs: 2000, quienes: [0] },
      { desdeMs: 4000, hastaMs: 5000, quienes: [1, 0] }
    ];
    const l = lineasDe(letra, partes);
    expect(l.map((x) => x.quienes)).toEqual([[0], [0], [1, 0]]);
    expect(partesDe(l)).toEqual(partes);
  });

  it('una línea de nadie corta la parte y no se guarda', () => {
    const l = lineasDe(letra, [{ desdeMs: 0, hastaMs: 9000, quienes: [0] }]);
    const media = l[1];
    if (media) media.quienes = [];
    expect(partesDe(l).map((p) => p.desdeMs)).toEqual([0, 4000]);
  });

  it('sin letra a tiempo se enseñan las partes', () => {
    expect(lineasDe([], [{ desdeMs: 5, hastaMs: 9, quienes: [0] }])).toHaveLength(1);
  });
});
