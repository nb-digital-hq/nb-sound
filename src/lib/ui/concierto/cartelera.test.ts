import { describe, expect, it } from 'vitest';
import type { CancionConcierto, Cartel, PapelCancion } from '#lib/bindings/index.ts';
import { canciones, cuadrar, hora, mover, quitar } from './cartelera';

const x = (pistaId: number, papel: PapelCancion): CancionConcierto => ({
  pistaId,
  titulo: `T${pistaId}`,
  duracionSeg: 200,
  papel,
  energia: 0.5,
  caracter: 'animada'
});
const cartel: Cartel = cuadrar([
  {
    artistaId: 1,
    artista: 'Uno',
    telonero: true,
    escenario: 'club',
    minuto: 0,
    canciones: [x(1, 'apertura'), x(2, 'cuerpo'), x(3, 'cierre'), x(4, 'bis')]
  },
  {
    artistaId: 2,
    artista: 'Dos',
    telonero: false,
    escenario: 'estadio',
    minuto: 0,
    canciones: [x(5, 'apertura')]
  }
]);
const papeles = (c: Cartel) => c.actos[0]?.canciones.map((y) => y.papel);

describe('el cartel', () => {
  it('cuadra los horarios', () => {
    expect(cartel.actos[1]?.minuto).toBe(Math.floor((832 + 25) / 60));
    expect(cartel.duracionSeg).toBe(832 + 25 + 208);
    expect(hora(75)).toBe('1:15');
  });

  it('al mover, abre la primera y el bis sigue siendo lo último', () => {
    const c = mover(cartel, 0, 0, 1);
    expect(canciones(c).map((y) => y.pistaId)).toEqual([2, 1, 3, 4, 5]);
    expect(papeles(c)).toEqual(['apertura', 'cuerpo', 'cierre', 'bis']);
    expect(papeles(mover(cartel, 0, 3, -1))).toEqual(['apertura', 'cuerpo', 'cuerpo', 'cierre']);
    expect(mover(cartel, 0, 0, -1)).toEqual(cartel);
  });

  it('sin canciones, el acto se cae del cartel', () => {
    expect(quitar(cartel, 1, 0).actos).toHaveLength(1);
  });
});
