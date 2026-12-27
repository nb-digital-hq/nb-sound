import { Color } from 'three';
import { describe, expect, it } from 'vitest';

import type { MusicoEscena, Rostro } from '#lib/bindings/index.ts';

import { conAire } from './aire';
import { rasgosDe } from './gente';
import { bandaPropuesta, coloresDe } from './propuesta';

const voces = Array.from({ length: 80 }, (_, i) => {
  const voz = bandaPropuesta(`Artista ${i}`, null, coloresDe(i * 4, 50)).miembros[0];
  if (!voz) throw new Error('sin voz');
  return voz;
});
const rostro = (r: Partial<Rostro>): Rostro => ({
  piel: null,
  pelo: null,
  ropa: null,
  ropaDentro: null,
  labios: null,
  colorTocado: null,
  largo: null,
  volumen: null,
  flequillo: null,
  rizo: null,
  barba: null,
  gafas: 0,
  tocado: null,
  prenda: null,
  aretes: false,
  cadena: false,
  ...r
});
/** Lo clara que se ve su piel, con su tinte si lo lleva. */
const luz = (m: MusicoEscena) => {
  const c = new Color(m.piel ?? rasgosDe(m.persona).piel);
  return 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
};

describe('el aire de quien canta', () => {
  it('sin una foto clara, la tez es la neutra y nunca una sorteada', () => {
    for (const aire of [null, { rostro: null, cuerpo: 1 }, { rostro: rostro({}), cuerpo: null }]) {
      const v = voces.map((x) => luz(conAire(x, aire)));
      expect(Math.max(...v) - Math.min(...v)).toBeLessThan(0.07);
    }
  });

  it('una tez clara no sale oscura, ni al revés', () => {
    for (const cuerpo of [0, 1])
      for (const v of voces.slice(0, 20)) {
        const con = (piel: string) => conAire(v, { rostro: rostro({ piel }), cuerpo });
        for (const clara of ['#ecc8aa', '#f3d9cb', '#e2b49a'])
          expect(luz(con(clara))).toBeGreaterThan(0.35);
        for (const oscura of ['#6b4030', '#4a2c1e', '#7a4a34'])
          expect(luz(con(oscura))).toBeLessThan(0.16);
      }
  });

  it('elige a quien se le parece en el pelo y la barba', () => {
    const r = rostro({ piel: '#ecc8aa', pelo: '#3a2516', largo: 1, barba: 2 });
    for (const v of voces) {
      const el = rasgosDe(conAire(v, { rostro: r, cuerpo: 0 }).persona);
      expect(el).toMatchObject({ mujer: false, barba: 2 });
      const ella = conAire(v, { rostro: rostro({ largo: 3, pelo: '#e0c080' }), cuerpo: 1 });
      // Rubia de media melena antes que morena de melena entera: lo oscuro no aclara bien.
      expect(rasgosDe(ella.persona).mujer).toBe(true);
      expect(rasgosDe(ella.persona).largo).toBeGreaterThanOrEqual(2);
      expect(ella.pelo).toBe('#e0c080');
    }
  });

  it('una sombra en la foto no le pone barba a una mujer, ni a quien no se sabe', () => {
    const r = rostro({ piel: '#ecc8aa', barba: 2 });
    for (const v of voces)
      for (const cuerpo of [1, null])
        expect(rasgosDe(conAire(v, { rostro: r, cuerpo }).persona).barba).toBe(0);
  });

  it('el género que declara su ficha manda', () => {
    for (const v of voces) {
      expect(rasgosDe(conAire(v, { rostro: null, cuerpo: 0 }).persona).mujer).toBe(false);
      expect(rasgosDe(conAire(v, { rostro: null, cuerpo: 1 }).persona).mujer).toBe(true);
    }
  });

  it('las gafas de sol de la foto van puestas, una sola vez', () => {
    for (const v of voces) {
      const m = conAire(v, { rostro: rostro({ gafas: 1 }), cuerpo: 1 });
      expect(m.gafas === 1).toBe(!rasgosDe(m.persona).gafas);
    }
  });

  it('una prenda del color de la piel no se copia: parecería ir sin ropa', () => {
    for (const v of voces) {
      const con = (ropa: string) =>
        conAire(v, { rostro: rostro({ piel: '#eeb191', ropa }), cuerpo: 1 }).colorArriba;
      expect(con('#d59c79')).toBeNull();
      expect(con('#2a4d8f')).toBe('#2a4d8f');
    }
  });

  it('en 2D se dibuja lo que se ve en la foto', () => {
    const r = rostro({
      piel: '#8a5a3c',
      pelo: '#241a16',
      ropa: '#2a4d8f',
      largo: 1,
      barba: 4,
      gafas: 2,
      tocado: 'gorra',
      colorTocado: '#c0303a',
      prenda: 'chaqueta',
      ropaDentro: '#ffffff',
      cadena: true
    });
    for (const v of voces.slice(0, 20))
      expect(conAire(v, { rostro: r, cuerpo: 0 }).dibujo).toMatchObject({
        mujer: false,
        piel: '#8a5a3c',
        pelo: '#241a16',
        barba: 4,
        gafas: 2,
        tocado: 1,
        colorTocado: '#c0303a',
        prenda: 2,
        arriba: '#2a4d8f',
        dentro: '#ffffff',
        cadena: true
      });
  });

  it('en 2D, sin foto, la tez es siempre la misma', () => {
    const pieles = new Set(voces.map((v) => conAire(v, null).dibujo?.piel));
    expect(pieles.size).toBe(1);
  });
});
