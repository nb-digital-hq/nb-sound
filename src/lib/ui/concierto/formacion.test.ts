import { describe, expect, it } from 'vitest';
import type { Guion, Suenan } from '#lib/bindings/index.ts';
import { formacionDe, igual, TODOS } from './formacion';
import { bandaPropuesta } from './propuesta';

const guion = (suenan: Suenan, conPistas = false) => ({ suenan, conPistas }) as Guion;
const banda = bandaPropuesta('Alguien', null, ['#ff0000', '#00ff00', '#0000ff']);
const de = (s: Suenan, caracter: 'solemne' | 'animada' = 'animada', pistas = false) =>
  formacionDe(guion(s, pistas), caracter, banda, 'Alguien');

describe('quiénes suben al escenario', () => {
  it('con todo sonando, o sin saberlo, suben todos', () => {
    expect(de({ bateria: true, bajo: true, otros: true })).toEqual(TODOS);
    expect(formacionDe(null, 'solemne', banda, 'Alguien')).toBe(TODOS);
  });

  it('sin batería no hay baterista', () => {
    const f = de({ bateria: false, bajo: true, otros: true });
    expect(f).toEqual({ callan: ['bateria'], coro: [] });
    expect(igual(f, TODOS)).toBe(false);
  });

  it('una canción callada se queda con el teclado, hasta que las pistas digan más', () => {
    const s = { bateria: false, bajo: true, otros: true };
    expect(de(s, 'solemne').callan).toEqual(['bateria', 'bajo', 'guitarra']);
    expect(de(s, 'solemne', true).callan).toEqual(['bateria']);
  });

  it('si solo hay voces, un coro ocupa el sitio de los instrumentos', () => {
    const f = de({ bateria: false, bajo: false, otros: false }, 'solemne');
    expect(f.callan).toEqual(['bateria', 'bajo', 'guitarra', 'teclado']);
    const conCoros = banda.miembros.some((m) => m.papel === 'coros');
    expect(f.coro).toHaveLength(conCoros ? 4 : 5);
    const personas = [...banda.miembros, ...f.coro.map((c) => c.quien)].map((m) => m.persona);
    expect(new Set(personas).size).toBe(personas.length);
    expect(f.coro.every((c) => c.quien.papel === 'coros')).toBe(true);
    // El mismo artista trae siempre el mismo coro.
    expect(de({ bateria: false, bajo: false, otros: false }, 'solemne')).toEqual(f);
  });
});
