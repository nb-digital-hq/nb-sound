/** Lo que siente el público, en un globo sobre la cabeza. */
import { MATERIAL, MUNDO } from '../colores';
import { BASE, BRILLO, escala, HONDA, LUZ, Pixeles, SOMBRA } from './pixel';

export const EMOTES = ['nota', 'corazon', 'exclama', 'risa', 'lagrima'] as const;
export type Emote = (typeof EMOTES)[number];

const TRAZOS: Record<Emote, readonly string[]> = {
  nota: ['   aaaa', '   abba', '   a  a', '   a  a', ' aaa aa', 'aaaaaaa', ' a   a '],
  corazon: [' aa aa ', 'abaaaaa', 'aaaaaaa', 'aaaaaaa', ' aaaaa ', '  aaa  ', '   a   '],
  exclama: ['  aaa  ', '  aba  ', '  aba  ', '  aaa  ', '   a   ', '       ', '  aaa  '],
  risa: [' aaaaa ', 'aaaaaaa', 'acacaca', 'aaaaaaa', 'accccca', 'aaccca ', ' aaaaa '],
  lagrima: ['   a   ', '  aaa  ', '  aba  ', ' abaaa ', ' aaaaa ', ' aaaaa ', '  aaa  ']
};
const COLOR: Record<Emote, string> = {
  nota: MUNDO.nota,
  corazon: MUNDO.corazon,
  exclama: MUNDO.chaleco,
  risa: MUNDO.confeti[1],
  lagrima: MUNDO.agua
};

const hechos = new Map<Emote, Pixeles>();

/** Mide 19 × 18, con su pico hacia abajo. */
export function globo(e: Emote): Pixeles {
  const ya = hechos.get(e);
  if (ya) return ya;
  const p = new Pixeles(19, 18);
  const b = escala(MATERIAL.hueso);
  p.caja(3, 1, 13, 13, b[LUZ]);
  p.caja(1, 3, 17, 9, b[LUZ]);
  p.caja(2, 2, 15, 11, b[LUZ]);
  p.caja(3, 13, 13, 1, b[SOMBRA]);
  p.caja(8, 14, 3, 1, b[LUZ]);
  p.punto(9, 15, b[LUZ]);
  const t = escala(COLOR[e]);
  p.patron(6, 4, TRAZOS[e], { a: t[BASE], b: t[BRILLO], c: t[HONDA] });
  p.contornear();
  hechos.set(e, p);
  return p;
}
