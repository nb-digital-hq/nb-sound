import { describe, expect, it } from 'vitest';
import type { Emisora } from '#lib/core/ipc/radio.ts';
import { consultasSugeridas, estiloDominante, paisDeIdioma } from './sugerencias.ts';

const emisora = (clave: string, pistas: number): Emisora =>
  ({ clave, pistas }) as unknown as Emisora;

describe('sugerencias de En vivo', () => {
  it('saca el país de la etiqueta de idioma', () => {
    expect(paisDeIdioma('es-CO')).toBe('CO');
    expect(paisDeIdioma('pt_br')).toBe('BR');
    expect(paisDeIdioma('es')).toBeNull();
    expect(paisDeIdioma('es-419')).toBeNull();
  });

  it('elige el estilo con más canciones entre las emisoras de perfil', () => {
    const e = [
      emisora('perfil:g=urbano;l=es', 120),
      emisora('perfil:g=electronica;l=en', 100),
      emisora('perfil:g=electronica;l=es;e=2020-2029', 90),
      emisora('perfil:g=folk+jazz', 400),
      emisora('favoritas', 900)
    ];
    expect(estiloDominante(e)).toBe('electronic');
    expect(estiloDominante([emisora('playlist:3', 50)])).toBeNull();
  });

  it('busca por país y por estilo, o lo más escuchado si no hay ninguno', () => {
    expect(consultasSugeridas([emisora('perfil:g=latina', 80)], 'es-MX')).toEqual([
      { texto: null, pais: 'MX', etiqueta: null, banda: null },
      { texto: null, pais: null, etiqueta: 'latin', banda: null }
    ]);
    expect(consultasSugeridas([], 'en')).toEqual([
      { texto: null, pais: null, etiqueta: null, banda: null }
    ]);
  });
});
