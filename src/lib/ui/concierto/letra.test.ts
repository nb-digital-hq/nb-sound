import { describe, expect, it } from 'vitest';
import type { LetraPreparada } from '#lib/core/ipc/letras.ts';

import { type LineaPantalla, lineasDe, versoEn } from './letra';

const lineas: LineaPantalla[] = [
  {
    inicioMs: 1000,
    finMs: null,
    palabras: [
      { inicioMs: 1000, finMs: 1400 },
      { inicioMs: 1500, finMs: 2000 }
    ],
    textos: ['hola', 'mundo']
  },
  { inicioMs: 20000, finMs: null, palabras: [], textos: ['otra', 'vez'] }
];

describe('la letra en la pantalla', () => {
  it('avanza palabra por palabra y anuncia la que sigue', () => {
    expect(versoEn(1100, lineas)).toMatchObject({
      textos: ['hola', 'mundo'],
      cantado: 0.25,
      siguiente: 'otra vez'
    });
    expect(versoEn(1450, lineas)?.cantado).toBe(1);
    expect(versoEn(1750, lineas)?.cantado).toBe(1.5);
    expect(versoEn(2100, lineas)?.cantado).toBe(2);
  });

  it('se retira en un interludio y vuelve antes del verso', () => {
    expect(versoEn(9000, lineas)).toBeNull();
    expect(versoEn(100, lineas)?.textos).toEqual([]);
    expect(versoEn(18500, lineas)?.siguiente).toBe('otra vez');
  });

  it('sin tiempo por palabra se pinta a lo largo del verso', () => {
    expect(versoEn(20000, lineas)?.cantado).toBe(0);
    expect(versoEn(23500, lineas)?.cantado).toBe(1);
    expect(versoEn(27000, lineas)?.cantado).toBe(2);
    expect(versoEn(100, [])).toBeNull();
  });

  it('una letra por líneas no usa el tiempo de sus palabras', () => {
    const palabra = (texto: string) => ({ texto, inicioMs: null, finMs: null, confianza: null });
    const preparada = {
      granularidad: 'linea',
      lineas: [
        { inicioMs: 0, finMs: 4000, palabras: [palabra('la la'), palabra(''), palabra('sol')] }
      ]
    } as unknown as LetraPreparada;
    const [l] = lineasDe(null, preparada);
    expect(l?.textos).toEqual(['la', 'la', 'sol']);
    expect(versoEn(2000, l ? [l] : [])?.cantado).toBe(1.5);
  });
});
