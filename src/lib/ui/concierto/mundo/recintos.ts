/**
 * Los tres recintos vistos desde arriba y de frente, como en un juego de aventuras:
 * medidas en píxeles del mundo, con el escenario al fondo y el público delante.
 */
import type { Escenario, PapelBanda } from '#lib/bindings/index.ts';

/** `x, y, ancho, alto`. */
export type Caja = readonly [number, number, number, number];
type Punto = readonly [number, number];

export interface Recinto {
  tipo: Escenario;
  ancho: number;
  alto: number;
  pantalla: Caja;
  /** Las de los lados, con la cara de quien canta. */
  laterales: readonly Caja[];
  /** Por donde se puede pisar. */
  tarima: Caja;
  /** Lo que se ve del frente de la tarima. */
  canto: number;
  /** Hasta dónde baja la pasarela y su medio ancho. */
  pasarela: readonly [hasta: number, medio: number] | null;
  sitios: Record<PapelBanda, Punto>;
  /** Cuánto se pasea quien canta, a cada lado. */
  paseo: number;
  publico: { zona: Caja; hueco: Punto; libres: readonly Caja[] };
  focos: readonly Punto[];
  /** Por dónde entra y sale la gente. */
  puertas: readonly Punto[];
  /** La luz que hay sin luces: de sala y en plena canción. */
  penumbra: readonly [sala: number, cancion: number];
  /** Fuego, humo y fuegos artificiales. */
  pirotecnia: boolean;
}

const enFila = (n: number, x0: number, x1: number, y: number): Punto[] =>
  Array.from({ length: n }, (_, i) => [Math.round(x0 + ((x1 - x0) * i) / (n - 1)), y] as const);

export const RECINTOS: Record<Escenario, Recinto> = {
  club: {
    tipo: 'club',
    ancho: 520,
    alto: 440,
    pantalla: [176, 24, 168, 66],
    laterales: [],
    tarima: [112, 116, 296, 96],
    canto: 16,
    pasarela: null,
    sitios: {
      voz: [260, 200],
      guitarra: [192, 184],
      bajo: [328, 184],
      bateria: [260, 154],
      teclado: [150, 156],
      coros: [372, 158]
    },
    paseo: 34,
    publico: {
      zona: [30, 262, 372, 168],
      hueco: [25, 23],
      libres: []
    },
    focos: enFila(6, 130, 390, 18),
    puertas: [[60, 436]],
    penumbra: [0.86, 0.4],
    pirotecnia: false
  },
  teatro: {
    tipo: 'teatro',
    ancho: 640,
    alto: 500,
    pantalla: [214, 40, 212, 78],
    laterales: [],
    tarima: [120, 142, 400, 104],
    canto: 20,
    pasarela: null,
    sitios: {
      voz: [320, 232],
      guitarra: [232, 212],
      bajo: [408, 212],
      bateria: [320, 184],
      teclado: [180, 184],
      coros: [464, 186]
    },
    paseo: 56,
    publico: {
      zona: [64, 306, 512, 184],
      hueco: [22, 22],
      libres: [[296, 290, 48, 220]]
    },
    focos: enFila(8, 150, 490, 26),
    puertas: [[320, 496]],
    penumbra: [0.9, 0.36],
    pirotecnia: false
  },
  estadio: {
    tipo: 'estadio',
    ancho: 980,
    alto: 640,
    pantalla: [360, 70, 260, 98],
    laterales: [
      [280, 84, 66, 66],
      [634, 84, 66, 66]
    ],
    tarima: [270, 182, 440, 116],
    canto: 22,
    pasarela: [398, 24],
    sitios: {
      voz: [490, 284],
      guitarra: [390, 262],
      bajo: [590, 262],
      bateria: [490, 228],
      teclado: [326, 228],
      coros: [652, 230]
    },
    paseo: 90,
    publico: {
      zona: [96, 352, 790, 214],
      hueco: [26, 23],
      libres: [
        [444, 330, 92, 100],
        [434, 496, 112, 76]
      ]
    },
    focos: enFila(10, 290, 690, 34),
    puertas: [
      [290, 636],
      [690, 636]
    ],
    penumbra: [0.8, 0.42],
    pirotecnia: true
  }
};
