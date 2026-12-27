import { describe, expect, it, vi } from 'vitest';

import { MODOS } from '../camaras';
import { cuadroDePrueba } from '../cuadro';
import { GENTE } from '../gente';
import { semilla } from '../propuesta';
import { Camara, elegirPlano, escalaMinima } from './camara';
import { dibujoDeGaleria, peinadoDe } from './dibujo';
import { ALTO, ANCHO, Muneco, PRENDAS, QUIETO } from './muneco';
import { PEINADOS } from './peinados';
import { Pixeles } from './pixel';
import { sitiosDe } from './publico';
import { RECINTOS } from './recintos';

const TODOS = Object.values(RECINTOS);
const VENTANAS = [
  [800, 600],
  [1280, 720],
  [1920, 1080],
  [2560, 1440],
  [1000, 1400]
] as const;

describe('la cámara en 2D', () => {
  const casos = TODOS.flatMap((r) => VENTANAS.map(([w, h]) => ({ r, tipo: r.tipo, w, h })));

  it.each(casos)('en $tipo a $w × $h nunca enseña lo de fuera, con un aumento entero', (caso) => {
    vi.stubGlobal('devicePixelRatio', 1);
    const { r, w, h } = caso;
    const cam = new Camara(r);
    cam.medir(w, h);
    const dentro = () => {
      const [x, y, vw, vh] = cam.vista;
      expect(Number.isInteger(cam.escala)).toBe(true);
      expect(Math.min(x, y)).toBeGreaterThanOrEqual(-1e-6);
      expect(x + vw).toBeLessThanOrEqual(r.ancho + 1e-6);
      expect(y + vh).toBeLessThanOrEqual(r.alto + 1e-6);
    };
    const banda = Object.entries(r.sitios).map(([papel, [x, y]]) => ({
      papel: papel as keyof typeof r.sitios,
      x,
      y
    }));
    const reloj = vi.spyOn(performance, 'now');
    for (const modo of MODOS) {
      cam.modo = modo;
      for (let t = 0; t < 60; t += 0.25) {
        reloj.mockReturnValue(1000 + t * 1000);
        cam.mover(cuadroDePrueba(t, 0.25, false), banda, false);
        dentro();
      }
    }
    reloj.mockRestore();
    cam.modo = 'libre';
    cam.arrastrar(9000, -9000);
    dentro();
    for (let i = 0; i < 20; i++) cam.acercar(-1);
    cam.empujar(50, 50);
    dentro();
    for (let i = 0; i < 40; i++) cam.acercar(1);
    expect(cam.escala).toBe(escalaMinima(r, w, h));
    dentro();
    vi.unstubAllGlobals();
  });

  it('al volver a montar la escena, la cámara sigue donde la dejaron', () => {
    vi.stubGlobal('devicePixelRatio', 1);
    const antes = new Camara(RECINTOS.estadio);
    antes.medir(1280, 720);
    antes.modo = 'libre';
    antes.acercar(-1);
    antes.arrastrar(-90, 40);
    const otra = new Camara(RECINTOS.estadio);
    otra.medir(1280, 720);
    otra.heredar(antes);
    expect(otra.modo).toBe('libre');
    expect(otra.vista).toEqual(antes.vista);
    vi.unstubAllGlobals();
  });

  it('en la de la letra cabe la pantalla entera', () => {
    vi.stubGlobal('devicePixelRatio', 1);
    for (const { r, w, h } of casos) {
      const cam = new Camara(r);
      cam.medir(w, h);
      cam.modo = 'letra';
      cam.mover(cuadroDePrueba(1, 0, false), [], false);
      const [x, y, vw, vh] = cam.vista;
      const [px, py, pw, ph] = r.pantalla;
      // En una ventana muy alta y estrecha, el recinto manda.
      if (vw >= pw) {
        expect(x).toBeLessThanOrEqual(px);
        expect(x + vw).toBeGreaterThanOrEqual(px + pw);
      }
      expect(y).toBeLessThanOrEqual(py);
      expect(y + vh).toBeGreaterThanOrEqual(py + ph);
    }
    vi.unstubAllGlobals();
  });

  it('no repite el plano', () => {
    const c = cuadroDePrueba(1, 0.03, false);
    for (const antes of ['general', 'voz', 'publico'] as const)
      for (let a = 0; a < 1; a += 0.1) expect(elegirPlano(c, antes, a)).not.toBe(antes);
  });
});

describe('los recintos', () => {
  it('cada quien toca encima de la tarima, y el público no la pisa', () => {
    for (const r of TODOS) {
      const [x, y, w, h] = r.tarima;
      for (const [sx, sy] of Object.values(r.sitios)) {
        expect(sx).toBeGreaterThan(x);
        expect(sx).toBeLessThan(x + w);
        expect(sy).toBeGreaterThan(y);
        expect(sy).toBeLessThanOrEqual(y + h);
      }
      const gente = sitiosDe(r, semilla(r.tipo));
      expect(gente.length).toBeGreaterThan(40);
      for (const [, gy] of gente) expect(gy).toBeGreaterThan(y + h);
    }
  });
});

describe('los dibujos', () => {
  it('la misma suerte da siempre a la misma persona', () => {
    for (const p of GENTE)
      expect(dibujoDeGaleria(p, semilla(p.id))).toEqual(dibujoDeGaleria(p, semilla(p.id)));
  });

  it('cualquier foto da un peinado que existe', () => {
    const cada = [null, 0, 1, 2, 3];
    const fotos = [...cada, 4].flatMap((largo) =>
      cada.flatMap((volumen) =>
        cada.flatMap((flequillo) => cada.map((rizo) => ({ largo, volumen, flequillo, rizo })))
      )
    );
    for (const foto of fotos)
      for (const mujer of [true, false])
        expect(PEINADOS[peinadoDe(foto, mujer)], JSON.stringify(foto)).toBeDefined();
  });

  it('cada peinado y cada prenda se distinguen de los demás', () => {
    vi.stubGlobal(
      'ImageData',
      class {
        readonly data: Uint8ClampedArray;
        constructor(w: number, h: number) {
          this.data = new Uint8ClampedArray(w * h * 4);
        }
      }
    );
    const p = GENTE[0];
    if (!p) throw new Error('sin galería');
    const base = { ...dibujoDeGaleria(p, semilla('x')), tocado: 0, gafas: 0 };
    const huella = (cambio: object) => {
      const o = new Pixeles(ANCHO, ALTO);
      new Muneco({ ...base, ...cambio }).frente(o, QUIETO);
      return o.datos.data.join();
    };
    expect(new Set(PEINADOS.map((_, peinado) => huella({ peinado }))).size).toBe(PEINADOS.length);
    expect(new Set(PRENDAS.map((_, prenda) => huella({ prenda }))).size).toBe(PRENDAS.length);
    vi.unstubAllGlobals();
  });
});
