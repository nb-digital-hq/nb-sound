/** Las cámaras del concierto, iguales en 2D y en 3D, y cómo se mueven. */

/** El orden en que las recorre el botón. */
export const MODOS = ['suave', 'cine', 'artista', 'todo', 'letra', 'libre'] as const;
export type ModoCamara = (typeof MODOS)[number];

/** Arrastrar una de las que van solas la deja libre; las fijas no se mueven. */
export const seCoge = (m: ModoCamara): boolean => m === 'suave' || m === 'cine' || m === 'libre';

export const siguienteModo = (m: ModoCamara): ModoCamara =>
  MODOS[(MODOS.indexOf(m) + 1) % MODOS.length] ?? 'suave';

/** Lo que dura como poco cada parada de la cámara suave, en segundos. */
export const PASEO_SEG = 13;

/** Un valor que va hacia otro sin saltos ni rebotes: arranca y frena despacio. */
export class Resorte {
  v = 0;
  #vel = 0;

  poner(v: number) {
    this.v = v;
    this.#vel = 0;
  }

  /** `tiempo`, en segundos, es más o menos lo que tarda; con cero, salta. */
  ir(meta: number, tiempo: number, dt: number): number {
    if (tiempo <= 0) this.poner(meta);
    else {
      const w = 2 / tiempo;
      const x = w * dt;
      const freno = 1 / (1 + x + 0.48 * x * x + 0.235 * x * x * x);
      const falta = this.v - meta;
      const paso = (this.#vel + w * falta) * dt;
      this.#vel = (this.#vel - w * paso) * freno;
      this.v = meta + (falta + paso) * freno;
    }
    return this.v;
  }
}

/** El tiempo real entre fotogramas: en pausa la canción no avanza, pero la cámara sí. */
export class Reloj {
  #visto = 0;

  paso(): number {
    const ahora = performance.now();
    const dt = Math.min(0.1, Math.max(0, (ahora - this.#visto) / 1000));
    this.#visto = ahora;
    return dt;
  }
}
