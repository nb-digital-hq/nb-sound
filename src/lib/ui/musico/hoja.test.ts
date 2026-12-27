import { describe, expect, it } from 'vitest';

import type { Hoja } from '#lib/core/ipc/musico.ts';

import { compasEn, enTexto, rejilla, renglones, versos } from './hoja';

const RAICES = [0, 9, 5, 7];
const hoja: Hoja = {
  titulo: 'T',
  artista: 'A',
  duracion: 16,
  bpm: 120,
  pulsoClaro: true,
  metrica: { porCompas: 4, corrido: 0, tempo: 'normal' },
  metricaOida: { porCompas: 4, corrido: 0, tempo: 'normal' },
  tonalidad: { tonica: 0, menor: false },
  acordes: Array.from({ length: 8 }, (_, i) => ({
    inicio: i * 2,
    fin: i * 2 + 2,
    acorde: { raiz: RAICES[i % 4] ?? 0, tipo: 'mayor', bajo: null },
    confianza: 1,
    corregido: false
  })),
  pulsos: Array.from({ length: 33 }, (_, i) => i * 0.5),
  secciones: [{ tipo: 'verso', grupo: 0, desdeSeg: 4.1, hastaSeg: 16, energia: 1 }],
  partes: [],
  conPistas: true,
  conModelo: true,
  corregida: false
};
const letra = {
  plana: [],
  sincronizada: [
    { ms: 4200, texto: 'uno dos tres cuatro cinco seis siete ocho' },
    { ms: 8000, texto: '' },
    { ms: 12000, texto: 'fin' }
  ]
};

describe('hoja de acordes', () => {
  const filas = renglones(hoja, versos(letra, null, 16));

  it('pone los acordes en su palabra y los de los huecos aparte', () => {
    expect(filas.map((f) => [f.cantado, f.trozos.map((t) => t.acorde)])).toEqual([
      [false, [0, 1]],
      [true, [2, 3]],
      [false, [4, 5]],
      [true, [6]],
      [false, [7]]
    ]);
    expect(filas[1]?.trozos.map((t) => t.texto).join('')).toBe(letra.sincronizada[0]?.texto);
    expect(filas[1]?.seccion).toBe('verso');
  });

  it('usa el instante de cada palabra si se sabe', () => {
    const p = (texto: string, inicioMs: number | null) => ({
      texto,
      inicioMs,
      finMs: null,
      confianza: null
    });
    const v = versos(
      letra,
      {
        granularidad: 'palabra',
        lineas: [
          { inicioMs: 4000, finMs: 7000, palabras: [p('a', 4000), p('b', null), p('c', 6010)] }
        ],
        textoOrigen: 'sincronizada',
        tiemposOrigen: 'modelo',
        modelo: null,
        confianza: null,
        corregida: false,
        idioma: null
      } as never,
      16
    );
    const r = renglones(hoja, v).find((x) => x.cantado);
    expect(r?.trozos).toEqual([
      { texto: 'a b ', acorde: 2 },
      { texto: 'c', acorde: 3 }
    ]);
  });

  it('sin letra, todo son acordes; ninguno se pierde', () => {
    const r = renglones(hoja, []);
    expect(r.flatMap((x) => x.trozos.map((t) => t.acorde))).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  });

  it('cada compás sabe qué acorde lleva en cada pulso', () => {
    const c = rejilla(hoja);
    expect(c).toHaveLength(8);
    expect(c[2]).toEqual({ inicio: 4, fin: 6, pulsos: [2, 2, 2, 2] });
    expect(compasEn(hoja, 4.2)).toBe(2);
    expect(compasEn(hoja, 99)).toBe(7);
  });

  it('en texto, cada acorde queda encima de su palabra', () => {
    const t = enTexto(
      ['T'],
      filas,
      (i) => `X${i}`,
      (s) => s
    );
    const lineas = t.split('\n');
    const con = lineas.findIndex((l) => l.includes('X3'));
    expect(lineas[con]?.indexOf('X2')).toBe(0);
    const sitio = lineas[con]?.indexOf('X3') ?? -1;
    expect(lineas[con + 1]?.[sitio - 1]).toBe(' ');
    expect(t).toContain('[verso]');
    expect(t).not.toContain('\n\n\n');
  });
});
