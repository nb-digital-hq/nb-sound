import { describe, expect, it } from 'vitest';
import type { Caracter, FaseConcierto, Guion } from '#lib/bindings/index.ts';
import { cantanCoros, leerCuadro } from './cuadro';
import { Lector } from './lector';

const guion = {
  suenan: { bateria: false, bajo: false, otros: false },
  pulsos: [0, 1, 2, 3],
  compases: [0],
  momentos: [{ desde: 0, hasta: 60, tipo: 'verso', energia: 1, climax: true }],
  bombo: [],
  caja: [],
  platos: [],
  voz: 'o'.repeat(1200),
  bajo: '',
  otros: '',
  bateria: '',
  energia: 'o'.repeat(1200)
} as unknown as Guion;

const en = (caracter: Caracter, fase: FaseConcierto = 'cancion', antes: Caracter | null = null) =>
  leerCuadro(
    {
      reloj: 0,
      dt: 0.016,
      t: 58,
      fase,
      restan: 4,
      duracion: 60,
      papel: 'cuerpo',
      caracter,
      antes,
      energiaCancion: 0.5
    },
    new Lector(guion)
  );

describe('cómo se recibe una canción', () => {
  it('la solemne se escucha en silencio hasta el final', () => {
    const c = en('solemne');
    expect(c).toMatchObject({ silencio: true, balada: true, climax: false, acaba: false });
    expect(en('intima')).toMatchObject({ silencio: false, balada: true, climax: true });
    expect(en('explosiva')).toMatchObject({ silencio: false, balada: false, acaba: true });
  });

  it('se aplaude después, sin gritos', () => {
    expect(en('animada', 'entre', 'solemne').ovacion).toBe(true);
    expect(en('solemne', 'entre', 'animada')).toMatchObject({ ovacion: false, silencio: false });
  });

  it('si solo hay voces, los coros cantan siempre', () => {
    expect(cantanCoros(en('solemne'))).toBeGreaterThan(0.9);
  });
});
