/** De frecuencias y decibelios a la gráfica del ecualizador, y al revés. */

export const HZ_MIN = 20;
export const HZ_MAX = 20_000;
/** Lo que se ve; una banda puede llegar a 24. */
export const DB_MAX = 18;

const OCTAVAS = Math.log(HZ_MAX / HZ_MIN);

const acotar = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));

/** 0 a 1, de izquierda a derecha, en octavas: como se oye. */
export function xDe(hz: number): number {
  return Math.log(acotar(hz, HZ_MIN, HZ_MAX) / HZ_MIN) / OCTAVAS;
}

export function hzDe(x: number): number {
  return HZ_MIN * Math.exp(acotar(x, 0, 1) * OCTAVAS);
}

/** 0 arriba, 1 abajo. */
export function yDe(db: number): number {
  return 0.5 - acotar(db, -DB_MAX, DB_MAX) / (2 * DB_MAX);
}

export function dbDe(y: number): number {
  return (0.5 - acotar(y, 0, 1)) * 2 * DB_MAX;
}

/** Las frecuencias en que se dibuja la curva. */
export const PUNTOS: readonly number[] = Array.from({ length: 240 }, (_, i) => hzDe(i / 239));

export function trazo(db: readonly number[], ancho: number, alto: number): string {
  return db
    .map((d, i) => {
      const x = (i / Math.max(1, db.length - 1)) * ancho;
      return `${i === 0 ? 'M' : 'L'}${x.toFixed(1)} ${(yDe(d) * alto).toFixed(1)}`;
    })
    .join('');
}

export function textoHz(hz: number): string {
  return hz >= 1000 ? `${(hz / 1000).toFixed(hz >= 10_000 ? 1 : 2)} kHz` : `${Math.round(hz)} Hz`;
}

export function textoDb(db: number): string {
  return `${db > 0 ? '+' : ''}${db.toFixed(1)} dB`;
}
