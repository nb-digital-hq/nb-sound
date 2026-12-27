import { describe, expect, it } from 'vitest';
import type { MusicoEscena } from '#lib/bindings/index.ts';
import { GENTE } from './gente';
import { bandaPropuesta, coloresDe, musicoAlAzar, semilla } from './propuesta';

const COLOR = /^#[0-9a-f]{6}$/;

function vale(m: MusicoEscena) {
  expect(GENTE.some((p) => p.id === m.persona)).toBe(true);
  for (const c of [m.piel, m.pelo, m.colorArriba, m.colorAbajo])
    if (c !== null) expect(c).toMatch(COLOR);
  expect(m.colorDetalle).toMatch(COLOR);
  expect(m.gafas).toBeLessThanOrEqual(1);
  expect(m.altura).toBeGreaterThanOrEqual(0.9);
  expect(m.altura).toBeLessThanOrEqual(1.1);
}

describe('la banda propuesta', () => {
  it('es la misma para el mismo artista y otra para otro', () => {
    const c = coloresDe(340, 40);
    expect(bandaPropuesta('Uno', 'Rock', c)).toEqual(bandaPropuesta('Uno', 'Rock', c));
    expect(bandaPropuesta('Uno', 'Rock', c)).not.toEqual(bandaPropuesta('Dos', 'Rock', c));
  });

  it('vale para el runtime, y nadie sale dos veces', () => {
    for (let i = 0; i < 300; i++) {
      const b = bandaPropuesta(`Artista ${i}`, i % 2 ? 'Salsa' : null, coloresDe(i, i % 100));
      expect(b.colores).toHaveLength(3);
      expect(b.miembros.length).toBeGreaterThanOrEqual(5);
      expect(b.miembros[0]?.papel).toBe('voz');
      expect(new Set(b.miembros.map((m) => m.persona)).size).toBe(b.miembros.length);
      for (const c of b.colores) expect(c).toMatch(COLOR);
      for (const m of b.miembros) vale(m);
    }
  });

  it('con el tiempo sale toda la galería', () => {
    const azar = semilla('todas');
    const v = new Set(
      Array.from({ length: 2000 }, () => musicoAlAzar('voz', azar, '#112233').persona)
    );
    expect(v.size).toBe(GENTE.length);
  });

  it('el azar reparte', () => {
    const a = semilla('x');
    const v = Array.from({ length: 1000 }, a);
    expect(Math.min(...v)).toBeLessThan(0.05);
    expect(Math.max(...v)).toBeGreaterThan(0.95);
  });
});
