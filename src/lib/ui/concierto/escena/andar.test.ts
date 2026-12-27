import { describe, expect, it } from 'vitest';

import { type Cuadro, leerCuadro } from '../cuadro';
import { dentro, HUECO, Paso, separar, sueloDe } from './andar';
import { RECINTOS } from './recintos';

function cuadro(i: number, dt: number): Cuadro {
  const t = i * dt;
  const c = leerCuadro(
    {
      reloj: t,
      dt,
      t,
      fase: 'cancion',
      restan: 0,
      duracion: 999,
      papel: 'cuerpo',
      caracter: 'animada',
      antes: null,
      energiaCancion: 1
    },
    null
  );
  // Estribillos y estrofas de ocho segundos.
  c.indiceMomento = Math.floor(t / 8);
  c.momento = c.indiceMomento % 2 ? 'coro' : 'verso';
  c.climax = c.indiceMomento % 4 === 3;
  return c;
}

/** Se puede pisar: la tarima, o la pasarela y su punta. */
const pisa = (r: (typeof RECINTOS)['club'], x: number, z: number) =>
  z <= 0
    ? Math.abs(x) <= r.tarima[1] / 2 && z >= -r.tarima[2]
    : r.pasarela > 0 &&
      (Math.hypot(x, z - r.pasarela) <= 1.9 || (Math.abs(x) <= 1.2 && z <= r.pasarela));

describe('por dónde anda quien canta', () => {
  it.each(Object.values(RECINTOS))('no se sale nunca: $tipo', (r) => {
    const [x, , z] = r.sitios.voz;
    const s = sueloDe(r);
    const p = new Paso(s, { x, z }, [-s.lado, s.lado], true, 'prueba');
    let lejos = Number.NEGATIVE_INFINITY;
    for (let i = 0; i < 60 * 180; i++) {
      p.mover(cuadro(i, 1 / 60));
      expect(pisa(r, p.x, p.z), `${p.x} ${p.z}`).toBe(true);
      expect(p.rapidez).toBeLessThan(2.2);
      lejos = Math.max(lejos, p.z);
    }
    if (r.pasarela > 0) expect(lejos).toBeGreaterThan(r.pasarela - 1);
    else expect(lejos).toBeLessThan(0);
  });

  it('cada cual en su franja, y quien acompaña no sale a la pasarela', () => {
    const s = sueloDe(RECINTOS.estadio);
    const p = new Paso(s, { x: 2.8, z: -1.6 }, [1.6, 4], false, 'otra');
    for (let i = 0; i < 60 * 120; i++) {
      p.mover(cuadro(i, 1 / 60));
      expect(p.x).toBeGreaterThan(1.4);
      expect(p.z).toBeLessThan(0);
    }
  });

  it('un punto de fuera se lleva al borde', () => {
    const s = sueloDe(RECINTOS.club);
    expect(dentro(s, 99, 99)).toEqual({ x: s.lado, z: s.frente });
  });
});

describe('quienes cantan juntos', () => {
  it('no se atraviesan ni se empujan fuera del escenario', () => {
    const s = sueloDe(RECINTOS.club);
    const dos = [
      { x: 0.1, z: -1.2 },
      { x: 0.3, z: -1.2 }
    ];
    separar(s, dos);
    const [a, b] = dos as [{ x: number; z: number }, { x: number; z: number }];
    expect(Math.hypot(a.x - b.x, a.z - b.z)).toBeCloseTo(HUECO, 3);
    const borde = [
      { x: s.lado, z: -1.2 },
      { x: s.lado - 0.2, z: -1.2 }
    ];
    for (let i = 0; i < 5; i++) separar(s, borde);
    for (const p of borde) expect(dentro(s, p.x, p.z)).toEqual(p);
  });
});
