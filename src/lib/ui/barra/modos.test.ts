import { describe, expect, it } from 'vitest';
import { controlesDe, modoBarra, saltar, suenosDe } from './modos.ts';

const radio = (vivo: string | null) => ({
  emisoraId: vivo ? null : 1,
  vivo,
  estadoVivo: vivo ? 'sonando' : null,
  tituloVivo: null,
  emision: null,
  subtitulo: null
});
const dj = { sesionId: 3, posicion: 0, total: 4, entradaSeg: 0, salidaSeg: null, mezcla: null };

describe('modoBarra', () => {
  it('sin nada especial es la barra normal', () => {
    expect(modoBarra({ dj: null, ciego: false })).toBe('normal');
  });

  it('distingue la emisora propia de la radio en vivo', () => {
    expect(modoBarra({ dj: null, ciego: false, radio: radio(null) })).toBe('radio');
    expect(modoBarra({ dj: null, ciego: false, radio: radio('uuid') })).toBe('vivo');
  });

  it('reconoce el DJ Privado y los mashups; la radio manda', () => {
    expect(modoBarra({ dj, ciego: false })).toBe('dj');
    expect(modoBarra({ dj: null, ciego: false, mashupId: 7 })).toBe('mashup');
    expect(modoBarra({ dj, ciego: false, radio: radio(null) })).toBe('radio');
  });
});

describe('A ciegas', () => {
  it('un fragmento manda sobre cualquier otro modo', () => {
    expect(modoBarra({ dj, ciego: true, radio: radio(null) })).toBe('ciego');
    expect(modoBarra({ dj: null, ciego: true })).toBe('ciego');
  });

  it('solo pausa y enseña el progreso: nada que corte la partida', () => {
    const c = controlesDe('ciego');
    expect(c.saltos || c.buscar || c.cola || c.karaoke || c.letras).toBe(false);
    expect(c.aleatorioYRepetir || c.modoSeguro).toBe(false);
    expect(c.progreso).toBe(true);
    expect(suenosDe('ciego')).toEqual(['minutos']);
  });
});

describe('controlesDe', () => {
  it('la radio no ofrece lo que el motor descarta o la haría dejar', () => {
    for (const m of ['radio', 'vivo'] as const) {
      const c = controlesDe(m);
      expect(c.saltos || c.buscar || c.cola || c.aleatorioYRepetir || c.karaoke).toBe(false);
    }
    expect(controlesDe('vivo').progreso).toBe(false);
    expect(controlesDe('radio').progreso).toBe(true);
  });

  it('el DJ salta y busca pero no tiene cola ni aleatorio', () => {
    const c = controlesDe('dj');
    expect([c.saltos, c.buscar, c.cola, c.aleatorioYRepetir]).toEqual([true, true, false, false]);
  });

  it('un mashup se busca pero no tiene anterior ni siguiente', () => {
    const c = controlesDe('mashup');
    expect([c.buscar, c.saltos]).toEqual([true, false]);
  });

  it('la barra normal lo tiene todo', () => {
    expect(Object.values(controlesDe('normal')).every(Boolean)).toBe(true);
  });
});

describe('saltar', () => {
  it('no se sale de la pista', () => {
    expect(saltar(5, -10, 100)).toBe(0);
    expect(saltar(95, 10, 100)).toBe(100);
    expect(saltar(50, 10, 100)).toBe(60);
  });
});

describe('temporizador de sueño por barra', () => {
  it('cada barra ofrece solo lo que tiene sentido', () => {
    expect(suenosDe('vivo')).toEqual(['minutos']);
    expect(suenosDe('radio')).toContain('despedida');
    expect(suenosDe('radio')).not.toContain('trasCoro');
    expect(suenosDe('dj')).toEqual(['minutos', 'finDeCancion', 'finDeSesion']);
    expect(suenosDe('mashup')).not.toContain('trasCoro');
    expect(suenosDe('normal')).toEqual(['minutos', 'finDeCancion', 'trasCoro']);
  });
});
