/**
 * Las cuentas del sintonizador: la banda de FM, sus marcas, en qué emisora cae
 * una frecuencia y el ángulo de la perilla. Sin estado ni DOM.
 */

/** La banda que se ve: las emisoras van de 88,1 a 107,9 en décimas impares. */
export const MINIMO = 87.5;
export const MAXIMO = 108.5;
/** El paso de las flechas y de la rueda del ratón: un salto de la rejilla de FM. */
export const PASO = 0.1;
/**
 * La recepción, como en la FM de verdad (canales de 200 kHz, la señal hasta
 * ±75 kHz del centro): limpia a ±0,025 MHz (la tolerancia de un receptor), con
 * estática creciente hasta el borde del canal y nada desde ±0,1 MHz.
 */
export const LIMPIA = 0.025;
/** Hasta dónde se oye una emisora (entre estática) a cada lado de su frecuencia. */
export const ALCANCE = 0.1;
/** Quieta a ±0,05 MHz de una emisora (la tolerancia del receptor), la aguja cae
 * en su centro: afinar no exige centésimas. */
export const IMAN = 0.05;
/** Lo que avanza la aguja por cada vuelta completa de la perilla: como un
 * sintonizador de verdad (2 a 10 MHz por vuelta), en su punto fino; la perilla
 * gira sin tope y el dial se afina de forma continua. */
export const MHZ_POR_VUELTA = 2;

/** Una frecuencia dentro de la banda, en centésimas: la sintonía es continua. */
export function ajustar(mhz: number): number {
  const f = Math.round(Math.min(MAXIMO, Math.max(MINIMO, mhz)) * 100) / 100;
  return Object.is(f, -0) ? 0 : f;
}

/** Una distancia en milésimas de MHz (kHz) enteras. */
function khz(mhz: number): number {
  return Math.round(Math.abs(mhz) * 1000);
}

/** Si la aguja está dentro de la tolerancia del receptor: ahí cae en el centro. */
export function enTolerancia(dial: number, mhz: number): boolean {
  return khz(dial - mhz) <= khz(IMAN);
}

/** Dónde cae una frecuencia en la escala, de 0 a 1. */
export function fraccion(mhz: number): number {
  return (ajustar(mhz) - MINIMO) / (MAXIMO - MINIMO);
}

/** La emisora que se oye en una frecuencia, si hay alguna. */
export function enSenal<T extends { dial: number }>(
  emisoras: T[],
  mhz: number,
  alcance = ALCANCE
): T | null {
  let mejor: T | null = null;
  // En milésimas, para que los bordes no dependan del redondeo. El borde no
  // cuenta: a 0,1 MHz justos (la décima vecina) ya no se oye.
  let distancia = khz(alcance);
  for (const e of emisoras) {
    const d = khz(e.dial - mhz);
    if (d < distancia) {
      mejor = e;
      distancia = d;
    }
  }
  return mejor;
}

/** La emisora siguiente (`+1`) o anterior (`-1`) en la banda desde una frecuencia. */
export function vecina<T extends { dial: number }>(
  emisoras: T[],
  mhz: number,
  sentido: 1 | -1
): T | null {
  const orden = [...emisoras].sort((a, b) => a.dial - b.dial);
  if (sentido > 0) return orden.find((e) => e.dial > mhz + ALCANCE) ?? null;
  return orden.reverse().find((e) => e.dial < mhz - ALCANCE) ?? null;
}

export interface Marca {
  mhz: number;
  /** Cada megahercio es mayor; los cuartos, menores. */
  mayor: boolean;
  /** Los pares llevan el número. */
  etiqueta: string | null;
}

/** Las marcas de la escala, cada 0,25 MHz. */
export function marcas(): Marca[] {
  const lista: Marca[] = [];
  for (let c = Math.ceil(MINIMO * 4); c <= Math.floor(MAXIMO * 4); c++) {
    const mhz = c / 4;
    const entero = Number.isInteger(mhz);
    lista.push({ mhz, mayor: entero, etiqueta: entero && mhz % 2 === 0 ? String(mhz) : null });
  }
  return lista;
}

/** El giro de la perilla para una frecuencia, en grados y sin tope. */
export function giro(mhz: number): number {
  return ((mhz - MINIMO) * 360) / MHZ_POR_VUELTA;
}

/** Lo que avanza la frecuencia al girar la perilla `grados`. */
export function avance(grados: number): number {
  return (grados / 360) * MHZ_POR_VUELTA;
}

/**
 * La señal en una frecuencia, de 0 (solo estática) a 1 (limpia): la de la
 * emisora más cercana, que se aclara al acercarse con una curva suave.
 */
export function senal(emisoras: { dial: number }[], mhz: number): number {
  let d = Number.POSITIVE_INFINITY;
  for (const e of emisoras) d = Math.min(d, khz(e.dial - mhz) / 1000);
  if (d <= LIMPIA) return 1;
  if (d >= ALCANCE) return 0;
  const x = 1 - (d - LIMPIA) / (ALCANCE - LIMPIA);
  return x * x * (3 - 2 * x);
}
