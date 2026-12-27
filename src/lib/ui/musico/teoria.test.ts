import { describe, expect, it } from 'vitest';

import type { Acorde, TipoAcorde } from '#lib/core/ipc/musico.ts';

import {
  AFINACIONES,
  nombreAcorde,
  nombreNota,
  notasDe,
  postura,
  quintas,
  subir,
  TIPOS,
  teclas
} from './teoria';

const ac = (raiz: number, tipo: TipoAcorde = 'mayor', bajo: number | null = null): Acorde => ({
  raiz,
  tipo,
  bajo
});
const cifra = (a: Acorde, i: 'guitarra' | 'ukelele' = 'guitarra') =>
  postura(a, i)
    ?.trastes.map((t) => t ?? 'x')
    .join('');

describe('nombres', () => {
  it('escribe los acordes en las dos notaciones y con la alteración de la tonalidad', () => {
    expect(nombreAcorde(ac(9, 'menorSeptima', 7), false, 'silabas')).toBe('Lam7/Sol');
    expect(nombreAcorde(ac(10), true, 'letras')).toBe('B♭');
    expect(nombreNota(10, false, 'letras')).toBe('A♯');
    expect(quintas({ tonica: 5, menor: false })).toBe(-1);
    expect(quintas({ tonica: 4, menor: true })).toBe(1);
    expect(quintas({ tonica: 0, menor: true })).toBe(-3);
  });

  it('sube y baja sin salirse de las doce notas', () => {
    expect(subir(ac(1, 'mayor', 0), -2)).toEqual(ac(11, 'mayor', 10));
  });
});

describe('posturas', () => {
  it('da las que se aprenden primero en la guitarra', () => {
    expect(cifra(ac(0))).toBe('x32010');
    expect(cifra(ac(9, 'menor'))).toBe('x02210');
    expect(cifra(ac(4))).toBe('022100');
    expect(cifra(ac(4, 'menor'))).toBe('022000');
    expect(cifra(ac(2))).toBe('xx0232');
    expect(cifra(ac(2, 'menor'))).toBe('xx0231');
    expect(cifra(ac(9))).toBe('x02220');
    expect(cifra(ac(7))).toBe('320003');
    expect(cifra(ac(11, 'menor'))).toBe('x24432');
    expect(cifra(ac(5))).toBe('133211');
  });

  it('y en el ukelele', () => {
    expect(cifra(ac(0), 'ukelele')).toBe('0003');
    expect(cifra(ac(9, 'menor'), 'ukelele')).toBe('2000');
    expect(cifra(ac(5), 'ukelele')).toBe('2010');
    expect(cifra(ac(7), 'ukelele')).toBe('0232');
  });

  it('todo acorde tiene una postura que suena a él', () => {
    const todos = (['guitarra', 'ukelele'] as const).flatMap((i) =>
      TIPOS.flatMap((tipo) => Array.from({ length: 12 }, (_, r) => ({ i, a: ac(r, tipo) })))
    );
    for (const { i, a } of todos) {
      const trastes = postura(a, i)?.trastes ?? [];
      expect(trastes, JSON.stringify(a)).toHaveLength(AFINACIONES[i].length);
      const ajenas = trastes.filter(
        (t, k) => t !== null && !notasDe(a).includes(((AFINACIONES[i][k] ?? 0) + t) % 12)
      );
      expect(ajenas).toEqual([]);
    }
  });

  it('el piano pone el bajo debajo de todo', () => {
    expect(teclas(ac(0))).toEqual([0, 4, 7]);
    expect(teclas(ac(0, 'mayor', 7))).toEqual([7, 12, 16]);
  });
});
