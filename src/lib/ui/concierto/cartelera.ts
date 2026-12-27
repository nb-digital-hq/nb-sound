/** Editar el cartel antes de empezar: quitar y mover canciones, y sus horarios. */
import type { Acto, CancionConcierto, Cartel } from '#lib/bindings/index.ts';

/** Los mismos tiempos que el runtime, que los vuelve a cuadrar al empezar. */
const ENTRE_SEG = 8;
const CAMBIO_SEG = 25;

export function canciones(c: Cartel): CancionConcierto[] {
  return c.actos.flatMap((a) => a.canciones);
}

export function cuadrar(actos: readonly Acto[]): Cartel {
  let t = 0;
  const v = actos
    .filter((a) => a.canciones.length > 0)
    .map((a, i) => {
      if (i > 0) t += CAMBIO_SEG;
      const acto = { ...a, minuto: Math.floor(t / 60) };
      t += a.canciones.reduce((s, x) => s + x.duracionSeg + ENTRE_SEG, 0);
      return acto;
    });
  return { actos: v, duracionSeg: t };
}

/** Papeles según el sitio: abre la primera, y el bis solo va al final. */
function repasar(v: CancionConcierto[]): CancionConcierto[] {
  return v.map((x, i) => ({
    ...x,
    papel:
      i === 0
        ? 'apertura'
        : x.papel === 'apertura' ||
            ((x.papel === 'bis' || x.papel === 'cierre') &&
              v.slice(i + 1).some((y) => y.papel !== 'bis'))
          ? 'cuerpo'
          : x.papel
  }));
}

export function quitar(c: Cartel, acto: number, i: number): Cartel {
  return cuadrar(
    c.actos.map((a, k) =>
      k === acto ? { ...a, canciones: repasar(a.canciones.filter((_, j) => j !== i)) } : a
    )
  );
}

export function mover(c: Cartel, acto: number, i: number, hacia: -1 | 1): Cartel {
  return cuadrar(
    c.actos.map((a, k) => {
      const v = [...a.canciones];
      const [x, y] = [v[i], v[i + hacia]];
      if (k !== acto || !x || !y) return a;
      v[i] = y;
      v[i + hacia] = x;
      return { ...a, canciones: repasar(v) };
    })
  );
}

/** Minutos como `h:mm`. */
export function hora(minuto: number): string {
  return `${Math.floor(minuto / 60)}:${String(minuto % 60).padStart(2, '0')}`;
}
