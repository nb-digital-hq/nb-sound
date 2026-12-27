import { describe, expect, it } from 'vitest';
import type { KaraokeFiesta, QuienCanta } from '#lib/bindings/index.ts';

import { deLaCancion, deLaFiesta, pinturaDe } from './cantantes';

const q: QuienCanta = {
  personas: ['Ana', ''],
  partes: [
    { desdeMs: 0, hastaMs: 4000, quienes: [0] },
    { desdeMs: 4000, hastaMs: 9000, quienes: [1] },
    { desdeMs: 9000, hastaMs: 12_000, quienes: [0, 1] }
  ],
  origen: 'voz',
  confianza: 1
};
const lineas = [
  { ms: 200, texto: 'uno' },
  { ms: 3800, texto: 'dos' },
  { ms: 9100, texto: 'las dos' },
  { ms: 40_000, texto: 'nadie' }
];

describe('de quién es cada línea', () => {
  it('es de quien canta la mayor parte, o de nadie', () => {
    const c = deLaCancion(q, [], lineas);
    expect(c?.lineas).toEqual([[0], [1], [0, 1], []]);
    expect(c && pinturaDe(c, 3)).toBeNull();
    expect(c && pinturaDe(c, 0)).toContain(c?.leyenda[0]?.color);
    expect(c && pinturaDe(c, 2)).toContain(`${c?.leyenda[0]?.color}, ${c?.leyenda[1]?.color}`);
  });

  it('con una sola voz toda la letra es suya, y sin nadie no hay nada que pintar', () => {
    const sola = {
      ...q,
      personas: ['Ana'],
      partes: [{ desdeMs: 0, hastaMs: 60_000, quienes: [0] }]
    };
    expect(deLaCancion(sola, [], lineas)?.lineas).toEqual([[0], [0], [0], [0]]);
    expect(deLaCancion({ ...q, personas: [] }, [], lineas)).toBeNull();
  });

  it('en la fiesta manda el reparto, y sin él cantan los dos', () => {
    const k = {
      pistaId: 1,
      cantantes: [
        { alias: 'A', color: 3 },
        { alias: 'B', color: 5 }
      ],
      reparto: [1, 0, 2]
    } as unknown as KaraokeFiesta;
    expect(deLaFiesta(k, 4)?.lineas).toEqual([[1], [0], [0, 1], [0, 1]]);
    expect(deLaFiesta({ ...k, cantantes: [] }, 4)).toBeNull();
  });
});
