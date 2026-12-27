/**
 * Los recursos del concierto: personas y movimientos (`scripts/gente.mjs` y
 * `scripts/empaquetar-movimientos.mjs`). El índice se carga una vez, al abrir la
 * primera sala; cada persona, solo cuando sale a escena.
 */
import { LinearSRGBColorSpace, SRGBColorSpace, type Texture, TextureLoader } from 'three';

import fichas from '../recursos/gente/gente.json?url';
import movimientos from '../recursos/gente/movimientos.bin?url';
import clips from '../recursos/gente/movimientos.json?url';
import publicoBin from '../recursos/gente/publico.bin?url';

/** Dónde empieza un vector dentro de un archivo y cuántos valores tiene. */
export type Tramo = [number, number];
export type Sexo = 'm' | 'h';

export interface HuesoFicha {
  n: string;
  padre: number;
  /** En reposo, respecto a los pies. */
  sitio: [number, number, number];
  giro: [number, number, number, number];
}

export type ParteNombre = 'cara' | 'cuerpo' | 'pelo' | 'gafas';

export interface ParteFicha {
  pos: Tramo;
  nor: Tramo;
  uv: Tramo;
  ind: Tramo;
  huesos: Tramo;
  pesos: Tramo;
  /** Por gesto: qué puntos se mueven y cuánto. */
  gestos?: Record<string, [Tramo, Tramo]>;
}

export interface PersonaFicha {
  /** Lo que lleva en la cabeza no es pelo: no se tiñe. */
  gorro?: boolean;
  /** Sus colores de origen, en lineal: para teñir se compara con ellos. */
  piel: [number, number, number];
  pelo: [number, number, number];
  /** La luz media de la prenda de arriba y de la de abajo; 0 si no se puede teñir. */
  telas: [number, number];
  partes: Partial<Record<ParteNombre, ParteFicha>> & { cara: ParteFicha; cuerpo: ParteFicha };
}

export type LejanaFicha = Omit<ParteFicha, 'gestos'>;

export interface EspectadorFicha {
  sexo: Sexo;
  telas: number;
  /** De más a menos detalle. */
  mallas: LejanaFicha[];
}

interface Indice {
  escala: number;
  huesos: Record<Sexo, HuesoFicha[]>;
  /** Los huesos que mueven a quien se ve de lejos. */
  lejanos: number[];
  gente: Record<string, PersonaFicha>;
  publico: EspectadorFicha[];
  rejilla: [number, number];
}

export interface ClipFicha {
  dura: number;
  /** Cuántos cuadros tiene. */
  n: number;
  giros: Tramo;
  cadera: Tramo;
  /** Segundos de cada tiempo del baile. */
  compas?: number;
  /** En qué segundo de cada tiempo cae el golpe. */
  fase?: number;
  /** Metros por segundo a los que hay que ir para que los pies no patinen. */
  rapidez?: number;
}

interface Movimientos {
  huesos: number[];
  clips: Record<Sexo, Record<string, ClipFicha>>;
}

const imagenes = import.meta.glob<string>('../recursos/gente/*.webp', {
  eager: true,
  query: '?url',
  import: 'default'
});
const mallas = import.meta.glob<string>('../recursos/gente/*.bin', {
  eager: true,
  query: '?url',
  import: 'default'
});

let indice: Indice | null = null;
let baile: (Movimientos & { datos: ArrayBuffer }) | null = null;
let gentio: ArrayBuffer | null = null;
let cargando: Promise<void> | null = null;

const bajar = async (url: string) => {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`falta ${url}`);
  return r;
};
const bajarDatos = (url: string) => bajar(url).then((r) => r.arrayBuffer());

/** Hay que esperarla antes de levantar una sala. */
export function cargarCuerpos(): Promise<void> {
  cargando ??= Promise.all([
    bajar(fichas).then((r) => r.json() as Promise<Indice>),
    bajar(clips).then((r) => r.json() as Promise<Movimientos>),
    bajarDatos(movimientos),
    bajarDatos(publicoBin)
  ])
    .then(([i, m, d, p]) => {
      indice = i;
      baile = { ...m, datos: d };
      gentio = p;
    })
    .catch((e: unknown) => {
      cargando = null;
      throw e;
    });
  return cargando;
}

function falta(): never {
  throw new Error('los recursos del concierto no están cargados');
}

export const datos = (): Indice => indice ?? falta();
export const movimiento = () => baile ?? falta();
export const datosPublico = (): ArrayBuffer => gentio ?? falta();

/** Una persona lista para salir: su malla y sus texturas, ya descifradas. */
export interface Persona {
  id: string;
  sexo: Sexo;
  ficha: PersonaFicha;
  datos: ArrayBuffer;
  texturas: Map<string, Texture>;
}

const personas = new Map<string, Promise<Persona>>();

function textura(nombre: string, deColor: boolean): Promise<Texture | null> {
  const url = imagenes[`../recursos/gente/${nombre}.webp`];
  if (!url) return Promise.resolve(null);
  return new TextureLoader().loadAsync(url).then(async (t) => {
    // Descifrarla ahora evita el tirón del primer fotograma en que aparece.
    await (t.image as HTMLImageElement).decode?.().catch(() => undefined);
    t.colorSpace = deColor ? SRGBColorSpace : LinearSRGBColorSpace;
    t.flipY = false;
    t.anisotropy = 4;
    return t;
  });
}

const DE_PERSONA = [
  ['cara', true],
  ['cuerpo', true],
  ['pelo', true],
  ['cara-relieve', false],
  ['cuerpo-relieve', false],
  ['cara-zonas', false],
  ['cuerpo-zonas', false]
] as const;

export function cargarPersona(id: string): Promise<Persona> {
  let p = personas.get(id);
  if (!p) {
    p = Promise.all([
      bajarDatos(mallas[`../recursos/gente/${id}.bin`] ?? ''),
      ...DE_PERSONA.map(([n, color]) => textura(`${id}-${n}`, color))
    ]).then(([d, ...t]) => ({
      id,
      sexo: id.startsWith('m') ? 'm' : 'h',
      ficha: datos().gente[id] ?? falta(),
      datos: d,
      texturas: new Map(
        t.flatMap((x, i) => (x ? [[DE_PERSONA[i]?.[0] ?? '', x] as [string, Texture]] : []))
      )
    }));
    p.catch(() => personas.delete(id));
    personas.set(id, p);
  }
  return p;
}

export const texturaPublico = () => textura('publico', true);

/** Suelta de la tarjeta a quienes ya no están; volver a salir los carga otra vez. */
export function soltarPersonas(salvo: ReadonlySet<string> = new Set()) {
  for (const [id, p] of personas) {
    if (salvo.has(id)) continue;
    personas.delete(id);
    // Si no llegó a cargarse, no hay nada que soltar.
    void p
      .then(({ texturas }) => {
        for (const t of texturas.values()) t.dispose();
      })
      .catch(() => undefined);
  }
}

/** Las medidas guardadas como enteros, en metros. */
export function metros(b: ArrayBuffer, [de, n]: Tramo, escala = datos().escala): Float32Array {
  return Float32Array.from(new Int16Array(b, de, n), (x) => x / escala);
}
