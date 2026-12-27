import { describe, expect, it } from 'vitest';

import type { MusicoEscena } from '#lib/bindings/index.ts';

import { conQuienesLlegan, MAX_VOCES, sitiosDe } from './bandas.ts';

describe('el sitio de cada cantante', () => {
  it('pone en el centro a quien da el concierto, aunque no cante primero', () => {
    expect(sitiosDe(['Otra', 'José'], 'jose')).toEqual([1, 0]);
  });

  it('en un grupo, el centro es de la primera voz', () => {
    expect(sitiosDe(['Ana', 'Luz', 'Eva'], 'El Grupo')).toEqual([0, 1, 2]);
  });

  it('no sube a más personas de las que caben', () => {
    const s = sitiosDe(['A', 'B', 'C', 'D', 'E', 'F'], 'A');
    expect(s.filter((x) => x !== null)).toHaveLength(MAX_VOCES);
    expect(s.slice(MAX_VOCES)).toEqual([null, null]);
  });
});

describe('cuando alguien no se puede vestir', () => {
  const m = (persona: string) => ({ persona }) as MusicoEscena;

  it('los demás suben y siguen cantando lo suyo', () => {
    const r = conQuienesLlegan(
      [m('m01'), null, m('h01')],
      [0, 1, 2, 3],
      [{ desdeMs: 0, hastaMs: 1000, quienes: [0, 1, 2, 3] }]
    );
    expect(r.invitados.map((x) => x.persona)).toEqual(['m01', 'h01']);
    expect(r.partes[0]?.quienes).toEqual([0, 1, 2]);
  });

  it('sin nadie más, canta solo quien da el concierto', () => {
    expect(conQuienesLlegan([null], [0, 1], [])).toEqual({ invitados: [], partes: [] });
  });
});
