/** Los traductores, en el orden en que se enseñan, y el agregado que los trae. */
import type { MotorTraduccion } from '#lib/bindings/index.ts';

export const MOTORES: readonly MotorTraduccion[] = ['basico', 'amplio', 'madlad'];

export const AGREGADO_DE = {
  basico: 'traduccionBasica',
  amplio: 'traduccionAmplia',
  madlad: 'traduccionMadlad'
} as const satisfies Record<MotorTraduccion, string>;
