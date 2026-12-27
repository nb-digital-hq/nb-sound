import { describe, expect, it } from 'vitest';
import {
  ALCANCE,
  ajustar,
  avance,
  enSenal,
  enTolerancia,
  fraccion,
  giro,
  LIMPIA,
  MAXIMO,
  MHZ_POR_VUELTA,
  MINIMO,
  marcas,
  senal,
  vecina
} from './sintonia.ts';

const emisoras = [{ dial: 98.5 }, { dial: 88.1 }, { dial: 101.3 }];

describe('sintonizador', () => {
  it('ajusta en centésimas dentro de la banda: la sintonía es continua', () => {
    expect(ajustar(98.463)).toBe(98.46);
    expect(ajustar(80)).toBe(MINIMO);
    expect(ajustar(200)).toBe(MAXIMO);
  });

  it('una emisora se oye solo dentro de su canal, no en la décima vecina', () => {
    expect(enSenal(emisoras, 98.5)?.dial).toBe(98.5);
    expect(enSenal(emisoras, 98.55)?.dial).toBe(98.5);
    expect(enSenal(emisoras, 98.6)).toBeNull();
    expect(enSenal(emisoras, 98.4)).toBeNull();
    expect(enSenal([], 98.5)).toBeNull();
  });

  it('la aguja cae en el centro solo dentro de la tolerancia del receptor', () => {
    expect(enTolerancia(98.5, 98.45)).toBe(true);
    expect(enTolerancia(98.5, 98.55)).toBe(true);
    expect(enTolerancia(98.5, 98.44)).toBe(false);
  });

  it('salta a la emisora vecina en cada sentido', () => {
    expect(vecina(emisoras, 98.5, 1)?.dial).toBe(101.3);
    expect(vecina(emisoras, 98.5, -1)?.dial).toBe(88.1);
    expect(vecina(emisoras, 95, 1)?.dial).toBe(98.5);
    expect(vecina(emisoras, 101.3, 1)).toBeNull();
    expect(vecina(emisoras, 88.1, -1)).toBeNull();
  });

  it('la escala lleva números en los pares, de 88 a 108', () => {
    const conNumero = marcas()
      .filter((m) => m.etiqueta)
      .map((m) => m.etiqueta);
    expect(conNumero[0]).toBe('88');
    expect(conNumero.at(-1)).toBe('108');
    expect(marcas().every((m) => m.mhz >= MINIMO && m.mhz <= MAXIMO)).toBe(true);
  });

  it('la perilla da vueltas completas y cada vuelta avanza poco', () => {
    expect(giro(MINIMO)).toBe(0);
    expect(giro(MINIMO + MHZ_POR_VUELTA)).toBe(360);
    expect(avance(360)).toBe(MHZ_POR_VUELTA);
    // Todo el canal audible (±0,1 MHz) son 36° de perilla.
    expect(giro(MINIMO + 2 * ALCANCE)).toBeCloseTo(36);
    expect(fraccion(98)).toBeCloseTo(0.5);
  });

  it('la señal es limpia en el centro, con estática hasta el borde del canal y nada fuera', () => {
    expect(senal(emisoras, 98.5)).toBe(1);
    expect(senal(emisoras, 98.5 + LIMPIA)).toBe(1);
    expect(senal(emisoras, 98.6)).toBe(0);
    expect(senal(emisoras, 95)).toBe(0);
    expect(senal([], 98.5)).toBe(0);
    const borde = senal(emisoras, 98.58);
    const medio = senal(emisoras, 98.55);
    expect(medio).toBeGreaterThan(borde);
    expect(medio).toBeLessThan(1);
    expect(borde).toBeGreaterThan(0);
  });
});
