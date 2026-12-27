import { describe, expect, it, vi } from 'vitest';
import { MODOS, Resorte, seCoge, siguienteModo } from './camaras';
import { leerCuadro } from './cuadro';
import { Camara, elegirPlano, type Plano } from './escena/camara';
import { RECINTOS } from './escena/recintos';

const base = leerCuadro(
  {
    reloj: 0,
    dt: 0.016,
    t: 0,
    fase: 'cancion',
    restan: 0,
    duracion: 200,
    papel: 'cuerpo',
    caracter: 'animada',
    antes: null,
    energiaCancion: 0.5
  },
  null
);

describe('la cámara', () => {
  it('no repite plano y siempre elige uno', () => {
    let p: Plano = 'general';
    for (let i = 0; i < 200; i++) {
      const c = { ...base, climax: i % 3 === 0, balada: i % 5 === 0, toca: i % 7 !== 0 };
      const q = elegirPlano(c, p, (i * 0.37) % 1);
      expect(q).not.toBe(p);
      expect(q).toBeTruthy();
      p = q;
    }
  });

  it('en pausa también se mueve, y se coge desde donde estaba', () => {
    let ahora = 1000;
    const reloj = vi.spyOn(performance, 'now').mockImplementation(() => ahora);
    const pausa = { ...base, dt: 0 };
    const cam = new Camara(RECINTOS.estadio);
    cam.mover(base, [], false);
    const sitio = () => cam.camara.position.clone();
    const antes = sitio();
    cam.modo = 'libre';
    for (let i = 0; i < 60; i++, ahora += 16) cam.mover(pausa, [], false);
    expect(sitio().distanceTo(antes)).toBeLessThan(3);
    const quieta = sitio();
    cam.arrastrar(200, 0);
    for (let i = 0; i < 60; i++, ahora += 16) cam.mover(pausa, [], false);
    expect(sitio().distanceTo(quieta)).toBeGreaterThan(5);

    const otra = new Camara(RECINTOS.estadio);
    otra.heredar(cam);
    expect(otra.modo).toBe('libre');
    expect(otra.camara.position.distanceTo(cam.camara.position)).toBe(0);
    reloj.mockRestore();
  });

  it('la suave no salta nunca y las fijas se quedan quietas', () => {
    let ahora = 1000;
    const reloj = vi.spyOn(performance, 'now').mockImplementation(() => ahora);
    for (const r of Object.values(RECINTOS))
      for (const modo of ['suave', 'todo', 'letra'] as const) {
        const cam = new Camara(r);
        cam.modo = modo;
        cam.mover(base, [], false);
        let antes = cam.camara.position.clone();
        const inicio = antes.clone();
        for (let i = 1; i < 3600; i++) {
          ahora += 16;
          cam.mover({ ...base, compas: i >> 7, climax: i > 1800, bombo: 1 }, [], false);
          // Ni en el estadio pasa de un cuarto de metro por fotograma.
          expect(cam.camara.position.distanceTo(antes)).toBeLessThan(0.3);
          antes = cam.camara.position.clone();
        }
        if (seCoge(modo)) expect(antes.distanceTo(inicio)).toBeGreaterThan(0.1);
        else expect(antes.distanceTo(inicio)).toBeLessThan(1e-6);
      }
    reloj.mockRestore();
  });

  it('el botón recorre las seis y vuelve a la primera', () => {
    let m = MODOS[0];
    const vistas = MODOS.map(() => (m = siguienteModo(m) as typeof m));
    expect(new Set(vistas).size).toBe(6);
    expect(m).toBe(MODOS[0]);
  });

  it.each(Object.values(RECINTOS))('libre no se mete entre los focos: $tipo', (r) => {
    let ahora = 1000;
    const reloj = vi.spyOn(performance, 'now').mockImplementation(() => ahora);
    const focos = r.puentes[0]?.y ?? 0;
    const casos = [-1, -0.3, 0, 1].flatMap((d) => [-600, 0, 600].map((g) => [d, g] as const));
    for (const [cerca, giro] of casos) {
      const cam = new Camara(r);
      cam.modo = 'libre';
      cam.acercar(cerca);
      cam.arrastrar(giro, 900);
      for (let i = 0; i < 90; i++, ahora += 16) cam.mover(base, [], false);
      const { y, z } = cam.camara.position;
      // Del estadio, a cielo abierto, sí se puede salir por arriba.
      const tope = r.tipo === 'estadio' ? 100 : focos + 0.6;
      expect(y).toBeLessThan(z < 2 ? focos - 1.2 : tope);
    }
    reloj.mockRestore();
  });

  it('un resorte llega sin pasarse', () => {
    const r = new Resorte();
    for (let i = 0; i < 600; i++) expect(r.ir(10, 1, 1 / 60)).toBeLessThanOrEqual(10 + 1e-9);
    expect(r.v).toBeCloseTo(10, 4);
  });
});
