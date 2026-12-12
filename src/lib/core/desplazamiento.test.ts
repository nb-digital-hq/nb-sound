import { beforeEach, describe, expect, it, vi } from 'vitest';

import { guardarPosicion, MAXIMO_VISTAS, olvidarTodo, posicionGuardada } from './desplazamiento.ts';

const almacen = new Map<string, string>();
vi.stubGlobal('localStorage', {
  getItem: (k: string) => almacen.get(k) ?? null,
  setItem: (k: string, v: string) => void almacen.set(k, v),
  clear: () => almacen.clear()
});

describe('desplazamiento', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    almacen.clear();
    olvidarTodo();
  });

  it('la posicion de cada vista sobrevive a reabrir la aplicacion', () => {
    guardarPosicion('/biblioteca', 840.4);
    guardarPosicion('/playlists', 120);
    vi.advanceTimersByTime(300);
    olvidarTodo();
    expect(posicionGuardada('/biblioteca')).toBe(840);
    expect(posicionGuardada('/playlists')).toBe(120);
    expect(posicionGuardada('/otra')).toBe(0);
  });

  it('la lista esta acotada y olvida las vistas menos recientes', () => {
    for (let i = 0; i <= MAXIMO_VISTAS; i++) guardarPosicion(`/v${i}`, i + 1);
    vi.advanceTimersByTime(300);
    olvidarTodo();
    expect(posicionGuardada('/v0')).toBe(0);
    expect(posicionGuardada(`/v${MAXIMO_VISTAS}`)).toBe(MAXIMO_VISTAS + 1);
  });

  it('un valor ilegible o negativo se descarta', () => {
    localStorage.setItem('ns:desplazamiento', JSON.stringify([['/a', -5], ['/b', 'x'], 3]));
    expect(posicionGuardada('/a')).toBe(0);
    localStorage.setItem('ns:desplazamiento', '{roto');
    olvidarTodo();
    expect(posicionGuardada('/b')).toBe(0);
  });
});
