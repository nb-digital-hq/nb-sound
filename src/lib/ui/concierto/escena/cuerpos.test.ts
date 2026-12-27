import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { Vector3 } from 'three';
import { beforeAll, describe, expect, it, vi } from 'vitest';

import { GENTE } from '../gente';
import { clip, postura } from './baile';
import { Esqueleto } from './esqueleto';
import { GESTOS } from './figura';
import { cargarCuerpos, datos, metros, movimiento, type Sexo } from './recursos';

const CARPETA = join(import.meta.dirname, '../recursos/gente');
/** En estos se salta de verdad. */
const SALTAN = new Set(['anima', 'bailaAlegre', 'bailaFuerte']);
const SEXOS: readonly Sexo[] = ['m', 'h'];

beforeAll(async () => {
  vi.stubGlobal(
    'fetch',
    async (u: string) => new Response(readFileSync(join(CARPETA, u.split(/[\\/]/).pop() ?? '')))
  );
  await cargarCuerpos();
});

const posar = (e: Esqueleto, sexo: Sexo, nombre: string, t: number) => {
  const o = postura();
  clip(sexo, nombre).en(t, o);
  e.posar(o);
};

describe('las personas de la galería', () => {
  it('la lista y los archivos son los mismos', () => {
    expect(GENTE.map((p) => p.id).sort()).toEqual(Object.keys(datos().gente).sort());
    for (const p of GENTE) {
      expect(Boolean(datos().gente[p.id]?.gorro), p.id).toBe(p.cubre);
      for (const que of ['cara', 'cuerpo', 'cara-zonas', 'cuerpo-zonas'])
        expect(existsSync(join(CARPETA, `${p.id}-${que}.webp`)), `${p.id} ${que}`).toBe(true);
    }
  });

  it('todas saben cantar y parpadear, y miden lo que mide una persona', () => {
    for (const { id } of GENTE) {
      const f = datos().gente[id];
      const b = readFileSync(join(CARPETA, `${id}.bin`));
      const bytes = b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
      if (!f) throw new Error(id);
      for (const g of GESTOS) expect(f.partes.cara.gestos?.[g], `${id} ${g}`).toBeDefined();
      const alto = Math.max(
        ...metros(bytes, f.partes.cara.pos).filter((_, i) => i % 3 === 1),
        ...metros(bytes, f.partes.cuerpo.pos).filter((_, i) => i % 3 === 1)
      );
      expect(alto, id).toBeGreaterThan(1.55);
      expect(alto, id).toBeLessThan(2.05);
    }
  });
});

describe('los movimientos', () => {
  const todos = () =>
    SEXOS.flatMap((sexo) =>
      Object.keys(movimiento().clips[sexo]).map((nombre) => ({
        sexo,
        nombre,
        e: new Esqueleto(sexo)
      }))
    );

  it('cada uno se repite sin saltos', () => {
    for (const { sexo, nombre, e } of todos()) {
      posar(e, sexo, nombre, clip(sexo, nombre).ficha.dura - 0.001);
      const antes = e.sitio('R Hand').clone();
      posar(e, sexo, nombre, 0);
      expect(antes.distanceTo(e.sitio('R Hand')), `${sexo} ${nombre}`).toBeLessThan(0.05);
    }
  });

  it('los pies van por el suelo', () => {
    for (const { sexo, nombre, e } of todos().filter((x) => x.nombre !== 'sentado'))
      for (let t = 0; t < clip(sexo, nombre).ficha.dura; t += 0.31) {
        posar(e, sexo, nombre, t);
        const pie = Math.min(e.sitio('L Toe0').y, e.sitio('R Toe0').y);
        expect(pie, `${sexo} ${nombre} ${t}`).toBeGreaterThan(-0.07);
        expect(pie, `${sexo} ${nombre} ${t}`).toBeLessThan(SALTAN.has(nombre) ? 0.5 : 0.16);
      }
  });
});

describe('las manos', () => {
  it('llegan a donde se les pide si está a su alcance', () => {
    for (const sexo of SEXOS) {
      const e = new Esqueleto(sexo);
      posar(e, sexo, 'reposo', 0);
      for (const [x, y, z] of [
        [0.1, 1.2, 0.3],
        [0.35, 1.5, 0.2],
        [0.25, 1.1, 0.3]
      ] as const) {
        const meta = new Vector3(x, y, z);
        e.llegar(['L UpperArm', 'L Forearm', 'L Hand'], meta, new Vector3(0.6, -0.4, -0.5));
        expect(e.sitio('L Hand').distanceTo(meta), `${sexo} ${x} ${y}`).toBeLessThan(0.01);
      }
    }
  });
});
