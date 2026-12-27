/**
 * Los movimientos capturados de personas de verdad (`recursos/gente/movimientos.*`):
 * se leen en cualquier instante y se mezclan por partes del cuerpo.
 */
import { type ClipFicha, datos, movimiento, type Sexo } from './recursos';

const K = Math.SQRT1_2 / 16383;

export class Clip {
  readonly #giros: Uint16Array;
  readonly #cadera: Int16Array;
  readonly #huesos: number;

  constructor(
    readonly ficha: ClipFicha,
    datos: ArrayBuffer,
    huesos: number
  ) {
    this.#giros = new Uint16Array(datos, ficha.giros[0], ficha.giros[1]);
    this.#cadera = new Int16Array(datos, ficha.cadera[0], ficha.cadera[1]);
    this.#huesos = huesos;
  }

  /** El cuaternión de un hueso en un cuadro, en `o` a partir de `en`. */
  #leer(cuadro: number, h: number, o: Float32Array, en: number) {
    const i = (cuadro * this.#huesos + h) * 3;
    const [a, b, c] = [this.#giros[i] ?? 0, this.#giros[i + 1] ?? 0, this.#giros[i + 2] ?? 0];
    const falta = (a >> 15) | ((b >> 15) << 1);
    const v = [((a & 32767) - 16384) * K, ((b & 32767) - 16384) * K, (c - 16384) * K];
    let k = 0;
    let suma = 0;
    for (let j = 0; j < 4; j++) {
      if (j === falta) continue;
      const x = v[k++] as number;
      o[en + j] = x;
      suma += x * x;
    }
    o[en + falta] = Math.sqrt(Math.max(0, 1 - suma));
  }

  /**
   * La postura en `t` segundos, en bucle: cuatro números por hueso y, al final, el
   * sitio de la cadera en metros.
   */
  en(t: number, o: Float32Array) {
    const { n, dura } = this.ficha;
    const f = ((((t / dura) % 1) + 1) % 1) * n;
    const a = Math.floor(f) % n;
    const b = (a + 1) % n;
    const k = f - Math.floor(f);
    const h = this.#huesos;
    for (let i = 0; i < h; i++) {
      const e = i * 4;
      this.#leer(a, i, o, e);
      this.#leer(b, i, otro, 0);
      acercar(o, e, otro, 0, k);
    }
    for (let j = 0; j < 3; j++) {
      const [x, y] = [this.#cadera[a * 3 + j] ?? 0, this.#cadera[b * 3 + j] ?? 0];
      o[h * 4 + j] = (x + (y - x) * k) / 10000;
    }
  }
}

const otro = new Float32Array(4);

/** Lleva un cuaternión hacia otro por el camino corto. */
function acercar(o: Float32Array, i: number, d: Float32Array, j: number, k: number) {
  let punto = 0;
  for (let n = 0; n < 4; n++) punto += (o[i + n] as number) * (d[j + n] as number);
  const s = punto < 0 ? -k : k;
  let largo = 0;
  for (let n = 0; n < 4; n++) {
    const v = (o[i + n] as number) * (1 - k) + (d[j + n] as number) * s;
    o[i + n] = v;
    largo += v * v;
  }
  largo = Math.sqrt(largo) || 1;
  for (let n = 0; n < 4; n++) o[i + n] = (o[i + n] as number) / largo;
}

/** Mezcla `d` sobre `o`: cada hueso, según lo que pesa su parte del cuerpo. */
export function mezclar(
  o: Float32Array,
  d: Float32Array,
  peso: number,
  mascara: Float32Array | null
) {
  const huesos = (o.length - 3) / 4;
  for (let i = 0; i < huesos; i++) {
    const k = peso * (mascara ? (mascara[i] ?? 0) : 1);
    if (k > 0.001) acercar(o, i * 4, d, i * 4, k);
  }
  const k = peso * (mascara ? (mascara[0] ?? 0) : 1);
  for (let j = huesos * 4; j < o.length; j++)
    o[j] = (o[j] as number) * (1 - k) + (d[j] as number) * k;
}

const guardados = new Map<string, Clip>();

export function clip(sexo: Sexo, nombre: string): Clip {
  const clave = `${sexo}/${nombre}`;
  let c = guardados.get(clave);
  if (!c) {
    const m = movimiento();
    const f = m.clips[sexo][nombre];
    if (!f) throw new Error(`falta el movimiento ${clave}`);
    c = new Clip(f, m.datos, m.huesos.length);
    guardados.set(clave, c);
  }
  return c;
}

export const huesosDelBaile = (): readonly number[] => movimiento().huesos;
/** Lo que ocupa una postura. */
export const postura = () => new Float32Array(movimiento().huesos.length * 4 + 3);

/** Qué huesos mueve cada parte del cuerpo. */
export type Parte = 'brazoL' | 'brazoR' | 'piernas';
const PARTES: Record<Parte, RegExp> = {
  brazoL: /^L (Clavicle|UpperArm|Forearm|Hand)$/,
  brazoR: /^R (Clavicle|UpperArm|Forearm|Hand)$/,
  piernas: /^(Pelvis|Spine|[LR] (Thigh|Calf|Foot|Toe0))$/
};

export function mascara(sexo: Sexo, ...partes: readonly Parte[]): Float32Array {
  const nombres = datos().huesos[sexo];
  return Float32Array.from(huesosDelBaile(), (i) =>
    partes.some((p) => PARTES[p].test(nombres[i]?.n ?? '')) ? 1 : 0
  );
}

interface Sonando {
  nombre: string;
  clip: Clip;
  t: number;
  peso: number;
}

/** Lo que se tarda en pasar de un movimiento a otro. */
const PASO = 0.55;

/** Una pista de movimientos: al pedir otro, funde del que suena al nuevo. */
export class Pista {
  #van: Sonando[] = [];
  readonly #una = postura();

  constructor(
    readonly sexo: Sexo,
    /** Para que dos personas no hagan lo mismo a la vez. */
    readonly desfase: number
  ) {}

  pedir(nombre: string) {
    if (this.#van.at(-1)?.nombre === nombre) return;
    const ya = this.#van.findIndex((s) => s.nombre === nombre);
    if (ya >= 0) {
      this.#van.push(...this.#van.splice(ya, 1));
      return;
    }
    const c = clip(this.sexo, nombre);
    this.#van.push({
      nombre,
      clip: c,
      t: this.desfase * c.ficha.dura,
      peso: this.#van.length > 0 ? 0 : 1
    });
  }

  /** `rapidez` es la del paso, en metros por segundo; negativa, hacia atrás. */
  avanzar(dt: number, pulso: { fase: number; dura: number }, rapidez = 0) {
    const ultimo = this.#van.length - 1;
    this.#van = this.#van.filter((s, i) => {
      s.peso += (i === ultimo ? 1 : -1) * (dt / PASO);
      s.peso = Math.min(1, s.peso);
      s.t += dt * this.#ritmo(s, pulso, rapidez, dt);
      return s.peso > 0;
    });
  }

  #ritmo(s: Sonando, pulso: { fase: number; dura: number }, rapidez: number, dt: number): number {
    const f = s.clip.ficha;
    if (f.rapidez) return rapidez / f.rapidez;
    if (!f.compas) return 1;
    // Un tiempo del baile por cada uno, dos o medio de la canción: lo más parecido.
    const veces = 2 ** Math.round(Math.log2(pulso.dura / f.compas));
    const tiempo = f.compas * veces;
    const va = (((s.t - (f.fase ?? 0)) / tiempo) % 1) + 1;
    const atras = ((pulso.fase - va) % 1) + 1.5;
    // Corrige sin que se note: acelera o frena un poco hasta caer con el golpe.
    const falta = (atras % 1) - 0.5;
    const tira = dt > 0 ? Math.max(-0.25, Math.min(0.25, falta * 1.2)) : 0;
    return Math.max(0.55, Math.min(1.7, tiempo / pulso.dura)) * (1 + tira);
  }

  en(o: Float32Array) {
    this.#van.forEach((s, i) => {
      if (i === 0) {
        s.clip.en(s.t, o);
        return;
      }
      s.clip.en(s.t, this.#una);
      const k = s.peso * s.peso * (3 - 2 * s.peso);
      mezclar(o, this.#una, k, null);
    });
  }
}
