/**
 * Los tres recintos: cómo es su escenario, dónde va cada músico, dónde está el
 * público y qué ve la cámara. Lo de dentro lo levanta `escenario.ts`.
 */
import type { Escenario, PapelBanda } from '#lib/bindings/index.ts';

type Trio = readonly [number, number, number];

export interface Recinto {
  tipo: Escenario;
  /** Alto, ancho y fondo de la tarima; su borde está en z = 0. */
  tarima: Trio;
  pasarela: number;
  sitios: Record<PapelBanda, Trio>;
  paseo: number;
  /** La pantalla del fondo: centro y tamaño. */
  pantalla: { centro: Trio; ancho: number; alto: number };
  laterales: { centro: Trio; ancho: number; alto: number }[];
  /** Los puentes de luces: altura, z y ancho. */
  puentes: { y: number; z: number; ancho: number; focos: number }[];
  publico: { filas: number; ancho: number; desde: number; hasta: number; gente: number };
  gradas: boolean;
  lejos: number;
  niebla: number;
  pirotecnia: boolean;
}

export const RECINTOS: Record<Escenario, Recinto> = {
  club: {
    tipo: 'club',
    tarima: [0.6, 8.4, 4.8],
    pasarela: 0,
    sitios: {
      voz: [0, 0, -0.95],
      guitarra: [-2.15, 0, -1.6],
      bajo: [2.15, 0, -1.6],
      bateria: [0, 0.18, -3.6],
      teclado: [-3.1, 0, -3.05],
      coros: [2.95, 0, -3.05]
    },
    paseo: 0.9,
    pantalla: { centro: [0, 2.95, -4.62], ancho: 4.6, alto: 2.3 },
    laterales: [],
    puentes: [
      { y: 4.15, z: -0.5, ancho: 7.6, focos: 6 },
      { y: 4.75, z: -4, ancho: 7.6, focos: 5 }
    ],
    publico: { filas: 11, ancho: 9, desde: 1.3, hasta: 9.2, gente: 120 },
    gradas: false,
    lejos: 9.5,
    niebla: 0.03,
    pirotecnia: false
  },
  teatro: {
    tipo: 'teatro',
    tarima: [1.05, 14, 7.5],
    pasarela: 0,
    sitios: {
      voz: [0, 0, -1.3],
      guitarra: [-3.1, 0, -2.3],
      bajo: [3.1, 0, -2.3],
      bateria: [0, 0.55, -5],
      teclado: [-4.5, 0.3, -4.5],
      coros: [4.4, 0.3, -4.5]
    },
    paseo: 1.9,
    pantalla: { centro: [0, 4.9, -7.2], ancho: 8.6, alto: 4.2 },
    laterales: [],
    puentes: [
      { y: 7.6, z: -0.8, ancho: 13, focos: 8 },
      { y: 7.7, z: -4, ancho: 13, focos: 7 },
      { y: 7.7, z: -6.6, ancho: 13, focos: 6 }
    ],
    publico: { filas: 19, ancho: 17, desde: 2.4, hasta: 20, gente: 420 },
    gradas: false,
    lejos: 21,
    niebla: 0.014,
    pirotecnia: false
  },
  estadio: {
    tipo: 'estadio',
    tarima: [1.9, 26, 11],
    pasarela: 7.5,
    sitios: {
      voz: [0, 0, -1.6],
      guitarra: [-4.7, 0, -2.7],
      bajo: [4.7, 0, -2.7],
      bateria: [0, 1.1, -6.6],
      teclado: [-6.3, 0.6, -5.8],
      coros: [6.2, 0.6, -5.8]
    },
    paseo: 4.2,
    pantalla: { centro: [0, 8.4, -10.6], ancho: 15.5, alto: 7.6 },
    laterales: [
      { centro: [-20.2, 7.2, -2.4], ancho: 5.4, alto: 8.2 },
      { centro: [20.2, 7.2, -2.4], ancho: 5.4, alto: 8.2 }
    ],
    puentes: [
      { y: 12.8, z: -1, ancho: 24, focos: 10 },
      { y: 13.2, z: -5.5, ancho: 24, focos: 9 },
      { y: 13.4, z: -10, ancho: 24, focos: 8 }
    ],
    publico: { filas: 34, ancho: 44, desde: 3.2, hasta: 48, gente: 2100 },
    gradas: true,
    lejos: 52,
    niebla: 0.006,
    pirotecnia: true
  }
};
