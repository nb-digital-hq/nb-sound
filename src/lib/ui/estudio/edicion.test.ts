import { describe, expect, it } from 'vitest';

import {
  alPulso,
  alPulsoEn,
  aReceta,
  corta,
  cortar,
  duracion,
  entera,
  Historial,
  mover,
  porSecciones,
  quitar,
  repetir,
  trozoEn
} from './edicion';

const seccion = (grupo: number, desdeSeg: number, hastaSeg: number) => ({
  tipo: 'verso',
  grupo,
  desdeSeg,
  hastaSeg
});

describe('la estructura en el editor', () => {
  it('corta donde suena, también en un trozo repetido', () => {
    let t = cortar(entera(100), 40);
    expect(t).toEqual([
      { desde: 0, hasta: 40 },
      { desde: 40, hasta: 100 }
    ]);
    t = repetir(t, 0);
    expect(duracion(t)).toBe(140);
    // El segundo 50 de la edición es el 10 de la canción, en la repetición.
    expect(cortar(t, 50)[1]).toEqual({ desde: 0, hasta: 10 });
    expect(trozoEn(t, 50)).toEqual({ i: 1, inicio: 40 });
  });

  it('no deja trozos inaudibles ni una canción vacía', () => {
    expect(cortar(entera(100), 0.05)).toEqual(entera(100));
    expect(quitar(entera(100), 0)).toEqual(entera(100));
  });

  it('mueve un trozo y lo devuelve a su sitio', () => {
    const t = cortar(cortar(entera(90), 30), 60);
    const m = mover(t, 0, 2);
    expect(m.map((x) => x.desde)).toEqual([30, 60, 0]);
    expect(mover(m, 2, 0)).toEqual(t);
  });

  it('cortar sin mover nada sigue siendo la canción entera', () => {
    const t = cortar(entera(90), 30);
    expect(aReceta(t, 90)).toEqual([]);
    expect(aReceta(mover(t, 0, 1), 90)).toHaveLength(2);
    expect(aReceta(quitar(t, 1), 90)).toEqual([{ desde: 0, hasta: 30 }]);
  });

  it('corta por secciones sin dejar huecos', () => {
    const t = porSecciones([seccion(0, 0.1, 10), seccion(1, 12, 30), seccion(0, 30, 49)], 50);
    expect(t).toEqual([
      { desde: 0, hasta: 12 },
      { desde: 12, hasta: 30 },
      { desde: 30, hasta: 50 }
    ]);
  });

  it('la versión corta quita repeticiones y conserva principio, final y una de cada', () => {
    const s = [
      seccion(0, 0, 10),
      seccion(1, 10, 40),
      seccion(2, 40, 70),
      seccion(1, 70, 100),
      seccion(2, 100, 130),
      seccion(3, 130, 140)
    ];
    const t = corta(s, 140, 90);
    expect(t).toEqual([
      { desde: 0, hasta: 70 },
      { desde: 130, hasta: 140 }
    ]);
    expect(corta(s, 140, 200)).toBeNull();
    expect(corta(s.slice(0, 3), 70, 30)).toBeNull();
  });

  it('un corte puede caer a compás', () => {
    expect(alPulso(10.2, 120, 0)).toBe(10);
    expect(alPulso(10.2, null, 0)).toBe(10.2);
  });
});

describe('deshacer y rehacer', () => {
  it('arrastrar un mando es un solo paso', () => {
    const h = new Historial<number>();
    h.anotar(0, 'volumen');
    h.anotar(1, 'volumen');
    h.anotar(2, 'volumen');
    expect(h.deshacer(3)).toBe(0);
    expect(h.puedeDeshacer).toBe(false);
    expect(h.rehacer(0)).toBe(3);
    h.anotar(3, 'volumen');
    expect(h.puedeRehacer).toBe(false);
    expect(h.deshacer(4)).toBe(3);
    expect(h.deshacer(3)).toBe(0);
    expect(h.deshacer(0)).toBeNull();
  });

  it('el corte a compás sigue el pulso de la canción aunque esté movida', () => {
    const tramos = [
      { desde: 20, hasta: 24 },
      { desde: 10.2, hasta: 18 }
    ];
    expect(alPulsoEn(tramos, 5, 60, 0)).toBeCloseTo(4.8);
    expect(alPulsoEn(tramos, 5, null, null)).toBe(5);
    // Un pulso fuera del trozo no vale.
    expect(alPulsoEn(tramos, 4.1, 60, 0)).toBeCloseTo(4.1);
  });
});
