import { describe, expect, it } from 'vitest';

import { necesitaRomanizar, romanizar } from './romanizar';

describe('romanizar', () => {
  it('pasa el cirílico y conserva la mayúscula', () => {
    expect(romanizar('Привет, мир')).toBe('Privet, mir');
  });

  it('pasa el griego', () => {
    expect(romanizar('καλημέρα')).toBe('kalimera');
  });

  it('pasa el kana con sílabas compuestas y consonante doble', () => {
    expect(romanizar('きょう')).toBe('kyou');
    expect(romanizar('ちょっと')).toBe('chotto');
    expect(romanizar('カラオケ')).toBe('karaoke');
  });

  it('descompone el hangul', () => {
    expect(romanizar('한국')).toBe('hanguk');
  });

  it('deja como está lo que no sabe pasar', () => {
    expect(romanizar('Hola 漢字')).toBe('Hola 漢字');
    expect(necesitaRomanizar('Hola')).toBe(false);
    expect(necesitaRomanizar('Привет')).toBe(true);
  });
});
