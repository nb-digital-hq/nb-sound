/**
 * La forma de cada emisora (sale de su clave: siempre la misma), en un trazado
 * de 24 × 24. La comparten el dial y el sintonizador.
 */
const CIRCULO = 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z';

export const FORMAS: Record<string, string> = {
  circulo: CIRCULO,
  rombo: 'M12 2 22 12 12 22 2 12z',
  hexagono: 'M12 2l8.66 5v10L12 22l-8.66-5V7z',
  onda: 'M2 12c2.5-6 5-6 7.5 0s5 6 7.5 0 3.5-4 5-2v9H2z',
  estrella: 'M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z'
};

/** El trazado de una forma; la desconocida es un círculo. */
export function trazado(forma: string): string {
  return FORMAS[forma] ?? CIRCULO;
}

/** El color de una emisora: su tono en la rueda de color del tema. */
export function colorDe(tono: number): string {
  return `var(--ns-rueda-${Math.floor(tono / 30) % 12})`;
}
