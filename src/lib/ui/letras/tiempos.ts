/**
 * Cuándo empieza una línea y qué palabras van cantadas: lo comparten la vista
 * clásica de Letras y sus modos. Reglas, para que se pinten todas las palabras,
 * la primera incluida:
 *
 * - Una línea empieza en lo que llegue antes: su marca o la de su primera palabra
 *   (el alineado por palabra a veces la adelanta unos milisegundos, y la primera
 *   palabra sonaba con la línea aún apagada).
 * - Una palabra sin tiempo empieza con la anterior (o con la línea).
 * - "Cantadas" son las que ya empezaron; "sonando" es la última si no acabó. En
 *   la pausa tras una palabra no hay ninguna sonando, pero las cantadas siguen
 *   pintadas (antes el índice volvía a -1 y la primera se despintaba).
 */

export interface PalabraTiempo {
  inicioMs: number | null;
  finMs: number | null;
}

export interface LineaTiempo {
  inicioMs: number | null;
  palabras: PalabraTiempo[];
}

/** Margen tras el final de una palabra en que aún cuenta como sonando. */
const COLA_MS = 150;

export function inicioLinea(l: LineaTiempo): number | null {
  const primera = l.palabras.find((p) => p.inicioMs !== null)?.inicioMs ?? null;
  if (l.inicioMs === null) return primera;
  return primera === null ? l.inicioMs : Math.min(l.inicioMs, primera);
}

/** La línea que suena en `ms` (la última que ya empezó), o -1. */
export function lineaEn(ms: number, lineas: LineaTiempo[]): number {
  let k = -1;
  for (const [i, l] of lineas.entries()) {
    const inicio = inicioLinea(l);
    if (inicio !== null && inicio <= ms) k = i;
  }
  return k;
}

/** Inicio efectivo de cada palabra: sin tiempo, el de la anterior o el de la línea. */
export function iniciosPalabras(l: LineaTiempo): number[] {
  let previo = inicioLinea(l) ?? 0;
  return l.palabras.map((p) => {
    if (p.inicioMs !== null) previo = p.inicioMs;
    return previo;
  });
}

/** Las palabras cantadas (hasta qué índice, -1 ninguna) y la que suena (o -1). */
export function palabrasEn(ms: number, l: LineaTiempo): { hasta: number; sonando: number } {
  const inicios = iniciosPalabras(l);
  let hasta = -1;
  for (const [k, inicio] of inicios.entries()) {
    if (inicio <= ms) hasta = k;
    else break;
  }
  const p = l.palabras[hasta];
  const sonando = p && p.finMs !== null && ms > p.finMs + COLA_MS ? -1 : hasta;
  return { hasta, sonando };
}
