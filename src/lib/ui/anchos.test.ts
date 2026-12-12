import { describe, expect, it } from 'vitest';

import {
  ANCHO_MINIMO,
  aEscalaBase,
  BARRA_REPRODUCCION,
  clasificarAncho,
  tramoReproduccion
} from './anchos';

describe('clases de ancho', () => {
  it('cada umbral pertenece a la clase que empieza en él', () => {
    expect(clasificarAncho(ANCHO_MINIMO.medio - 1)).toBe('compacto');
    expect(clasificarAncho(ANCHO_MINIMO.medio)).toBe('medio');
    expect(clasificarAncho(ANCHO_MINIMO.amplio - 1)).toBe('medio');
    expect(clasificarAncho(ANCHO_MINIMO.amplio)).toBe('amplio');
  });

  it('un ancho imposible no rompe la carcasa', () => {
    expect(clasificarAncho(Number.NaN)).toBe('compacto');
    expect(clasificarAncho(-20)).toBe('compacto');
  });
});

describe('tramos de la barra de reproducción', () => {
  it('cada umbral pertenece al tramo que empieza en él', () => {
    expect(tramoReproduccion(BARRA_REPRODUCCION.media - 1)).toBe('estrecha');
    expect(tramoReproduccion(BARRA_REPRODUCCION.media)).toBe('media');
    expect(tramoReproduccion(BARRA_REPRODUCCION.amplia - 1)).toBe('media');
    expect(tramoReproduccion(BARRA_REPRODUCCION.amplia)).toBe('amplia');
  });

  it('la ventana más estrecha que se permite cae en el tramo estrecho', () => {
    // 720 px de ventana menos el riel de la barra lateral.
    expect(tramoReproduccion(720 - 80)).toBe('estrecha');
  });

  it('sin medir todavía no se esconde nada', () => {
    expect(tramoReproduccion(0)).toBe('amplia');
    expect(tramoReproduccion(Number.NaN)).toBe('amplia');
  });
});

describe('aEscalaBase', () => {
  it('a 150 % una ventana de 1280 px ya no cabe como amplia', () => {
    expect(clasificarAncho(aEscalaBase(1280, 150))).toBe('medio');
    expect(tramoReproduccion(aEscalaBase(980, 150))).toBe('estrecha');
  });

  it('a 100 % no cambia nada y una escala inválida se ignora', () => {
    expect(aEscalaBase(1280, 100)).toBe(1280);
    expect(aEscalaBase(1280, 0)).toBe(1280);
    expect(aEscalaBase(1280, Number.NaN)).toBe(1280);
  });
});
