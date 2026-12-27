import { describe, expect, it } from 'vitest';
import { Arrastre, posicionInterpolada } from './posicion.ts';

describe('posición mostrada', () => {
  it('sigue al motor: base de la instantánea más lo transcurrido', () => {
    const b = { posicionSeg: 60, duracionSeg: 200, sonando: true };
    expect(posicionInterpolada(b, 1000, 3500)).toBeCloseTo(62.5);
    expect(posicionInterpolada({ ...b, sonando: false }, 1000, 9000)).toBe(60);
    expect(posicionInterpolada(b, 1000, 1000 + 500_000)).toBe(200);
  });

  it('Letras: cambiar de modo, traducción y cerrar/abrir no deja el contador clavado', () => {
    // La secuencia que lo rompía: un arrastre empieza (input), la barra se rehace
    // al abrir o cerrar la vista y el `change` nunca llega.
    const a = new Arrastre();
    a.mover(7);
    expect(a.mostrar(64)).toBe(7);
    // Al rehacerse la barra, cambiar de vista o perder el foco, se cancela.
    a.cancelar();
    expect(a.mostrar(64)).toBe(64);
    expect(a.soltar()).toBeNull();
  });

  it('soltar busca una vez y vuelve a la posición real', () => {
    const a = new Arrastre();
    a.mover(30);
    expect(a.soltar()).toBe(30);
    expect(a.mostrar(31)).toBe(31);
    a.mover(Number.NaN);
    expect(a.mostrar(5)).toBe(5);
  });

  it('una instantánea nueva manda sobre la interpolada (resincronizar)', () => {
    const vieja = { posicionSeg: 7, duracionSeg: 200, sonando: true };
    const real = { posicionSeg: 61, duracionSeg: 200, sonando: true };
    expect(posicionInterpolada(vieja, 0, 1000)).toBe(8);
    expect(posicionInterpolada(real, 1000, 1000)).toBe(61);
  });
});
