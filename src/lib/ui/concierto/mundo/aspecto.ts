/** Cómo se dibuja a un músico. */
import type { Dibujo, MusicoEscena } from '#lib/bindings/index.ts';

import { rasgosDe } from '../gente';
import { semilla } from '../propuesta';
import { dibujoDeGaleria } from './dibujo';

/** El suyo o, si su banda se guardó antes de que lo hubiera, uno que siempre es el mismo. */
export const dibujoDe = (m: MusicoEscena): Dibujo =>
  m.dibujo ?? dibujoDeGaleria(rasgosDe(m.persona), semilla(`${m.persona}${m.papel}`));
