/** Lo que la sala le pide a una escena, en 2D o en 3D. */
import type { BandaConcierto, Escenario, MusicoEscena } from '#lib/bindings/index.ts';

import type { ModoCamara } from './camaras';
import type { Cuadro } from './cuadro';
import type { Formacion } from './formacion';
import type { Cartelera } from './lienzo';

export interface Motor {
  /** Sin destellos, láseres ni cortes rápidos. */
  calma: boolean;
  /** La cámara que se puede mover; `null` si esta escena no tiene. */
  readonly camara: {
    modo: ModoCamara;
    /** Con el puntero, en píxeles de la ventana. */
    arrastrar(px: number, py: number): void;
    /** Con las flechas, un paso: a la derecha y abajo, en positivo. */
    empujar(x: number, y: number): void;
    acercar(d: number): void;
  } | null;
  medir(ancho: number, alto: number): void;
  /** Levanta el escenario; termina cuando ya se puede enseñar. */
  montar(tipo: Escenario, banda: BandaConcierto): Promise<void>;
  /** Quienes cantan esta canción además de quien da el concierto. */
  invitar(quienes: readonly MusicoEscena[]): void;
  /** Quiénes de la banda suben en esta canción. */
  formar(que: Formacion): void;
  pintar(c: Cuadro, que: Cartelera): void;
  /** Alguien de la fiesta reaccionó. */
  animar(): void;
  /** Baja la calidad si no llega; dice si conviene volver a montar. */
  vigilar(dt: number): boolean;
  soltar(): void;
}

/** Si el equipo puede con la escena en 3D. */
export function hay3D(): boolean {
  try {
    return document.createElement('canvas').getContext('webgl2') !== null;
  } catch {
    return false;
  }
}

/** Quien prefiere menos movimiento no ve destellos ni cortes seguidos. */
export function prefiereCalma(): boolean {
  return (
    document.documentElement.dataset.movimiento === 'reducido' ||
    matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}
