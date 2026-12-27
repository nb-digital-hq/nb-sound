import { describe, expect, it } from 'vitest';

import { claseDe, dibujo } from './sinPortada';

describe('lo que no tiene portada', () => {
  it('se reconoce en cada sistema y no toca otras imágenes', () => {
    expect(claseDe('portada://localhost/pista/7/64')).toBe('pista');
    expect(claseDe('http://portada.localhost/artista/7/64')).toBe('artista');
    expect(claseDe('portada://localhost/perfil?v=2')).toBeNull();
    expect(claseDe('tauri://localhost/NB_Sound.svg')).toBeNull();
  });

  it('lleva el icono de lo que es', () => {
    expect(dibujo('album', 'red')).not.toBe(dibujo('pista', 'red'));
    expect(decodeURIComponent(dibujo('album', 'red'))).toContain('stroke="red"');
  });
});
