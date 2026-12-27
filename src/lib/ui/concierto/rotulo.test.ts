import { describe, expect, it } from 'vitest';

import { filasDe } from './rotulo';

describe('el nombre de quien canta en las pantallas de los lados', () => {
  it('se parte por el espacio más centrado, sin perder nada', () => {
    expect(filasDe('Enrique Iglesias')).toEqual(['Enrique', 'Iglesias']);
    expect(filasDe('Megan Thee Stallion')).toEqual(['Megan Thee', 'Stallion']);
    expect(filasDe('Shakira')).toEqual(['Shakira']);
  });
});
