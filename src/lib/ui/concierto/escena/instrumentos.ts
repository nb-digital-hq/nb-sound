/**
 * Los instrumentos, a su tamaño real y en metros. Los de cuerda tienen el mástil hacia
 * +x y las cuerdas hacia +z; los demás se colocan delante de quien los toca.
 */
import {
  CatmullRomCurve3,
  CylinderGeometry,
  DoubleSide,
  ExtrudeGeometry,
  type Group,
  LatheGeometry,
  type Mesh,
  type MeshStandardMaterial,
  Shape,
  TubeGeometry,
  Vector2,
  Vector3
} from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';

import { MATERIAL } from '../colores';
import type { Cuadro } from '../cuadro';
import { fundir, G, grupo, material, pieza } from './piezas';

type Punto = readonly [number, number];
type Trio = readonly [number, number, number];

const laca = (c: string) => material(c, { brillo: 0.16, metal: 0.05 });
const negro = () => material(MATERIAL.negro, { brillo: 0.42 });
const mate = () => material(MATERIAL.negro, { brillo: 0.78 });
const cromo = () => material(MATERIAL.metal, { brillo: 0.16, metal: 1 });
const acero = () => material(MATERIAL.metalOscuro, { brillo: 0.38, metal: 0.8 });

/** Una caja con los cantos matados: ninguna de verdad los tiene vivos. */
export function bloque(
  m: MeshStandardMaterial,
  [w, h, d]: Trio,
  sitio: Trio,
  giro: Trio = [0, 0, 0],
  canto = 0.008
): Mesh {
  const r = Math.min(canto, w / 2.1, h / 2.1, d / 2.1);
  return pieza(new RoundedBoxGeometry(w, h, d, 2, r), m, 1, sitio, giro);
}

/** Un contorno suave que pasa por esos puntos. */
function contorno(puntos: readonly Punto[]): Shape {
  const s = new Shape();
  const n = puntos.length;
  const p = (i: number) => puntos[(i + n) % n] as Punto;
  s.moveTo(p(0)[0], p(0)[1]);
  for (let i = 0; i < n; i++) {
    const [a, b, c, d] = [p(i - 1), p(i), p(i + 1), p(i + 2)];
    s.bezierCurveTo(
      b[0] + (c[0] - a[0]) / 6,
      b[1] + (c[1] - a[1]) / 6,
      c[0] - (d[0] - b[0]) / 6,
      c[1] - (d[1] - b[1]) / 6,
      c[0],
      c[1]
    );
  }
  return s;
}

const lamina = (s: Shape, grosor: number, canto: number) =>
  new ExtrudeGeometry(s, {
    depth: grosor,
    bevelEnabled: canto > 0,
    bevelSize: canto,
    bevelThickness: canto,
    bevelSegments: 4,
    curveSegments: 10
  });

const CUERPO: readonly Punto[] = [
  [-0.2, 0.0],
  [-0.193, 0.085],
  [-0.145, 0.142],
  [-0.075, 0.142],
  [-0.005, 0.112],
  [0.065, 0.122],
  [0.13, 0.152],
  [0.192, 0.158],
  [0.198, 0.132],
  [0.15, 0.092],
  [0.128, 0.04],
  [0.13, -0.036],
  [0.152, -0.072],
  [0.168, -0.112],
  [0.135, -0.13],
  [0.075, -0.112],
  [0.015, -0.108],
  [-0.05, -0.138],
  [-0.125, -0.152],
  [-0.182, -0.1]
];
const GOLPEADOR: readonly Punto[] = [
  [-0.075, -0.045],
  [-0.07, 0.03],
  [-0.01, 0.058],
  [0.075, 0.072],
  [0.128, 0.085],
  [0.122, 0.035],
  [0.122, -0.035],
  [0.138, -0.078],
  [0.1, -0.092],
  [0.03, -0.082],
  [-0.045, -0.108],
  [-0.105, -0.102]
];

interface DeCuerda {
  cuerdas: number;
  /** Del puente a la cejuela. */
  tiro: number;
  /** Cuánto mayor es el cuerpo. */
  talla: number;
  pastillas: readonly number[];
}

/** Un instrumento de cuerda y dónde se toca. */
export interface Cuerdas {
  grupo: Group;
  /** Sobre qué `x` del mástil está cada traste, del 1 en adelante. */
  traste(n: number): number;
  /** Dónde pulsa la mano derecha. */
  pulsa: number;
  /** A qué distancia de la tapa están las cuerdas. */
  alto: number;
}

interface DeMastil {
  ancho: number;
  z: number;
  plata: MeshStandardMaterial;
}

/** Los trastes y sus puntos de nácar. */
function trastear(
  g: Group,
  o: DeMastil & { traste: (n: number) => number; talon: number; nacar: MeshStandardMaterial }
) {
  const { traste, talon, ancho, z, plata, nacar } = o;
  for (let n = 1; n <= 21; n++) {
    const x = traste(n);
    if (x < talon + 0.01) break;
    g.add(pieza(G.caja(), plata, [0.0018, ancho, 0.0016], [x, 0, z + 0.0095]));
    if ([3, 5, 7, 9, 12, 15, 17].includes(n)) {
      const en = (x + traste(n - 1)) / 2;
      const puntos = n === 12 ? [-0.012, 0.012] : [0];
      for (const y of puntos)
        g.add(
          pieza(G.tubo(), nacar, [0.0032, 0.001, 0.0032], [en, y, z + 0.0092], [Math.PI / 2, 0, 0])
        );
    }
  }
}

/** La pala, con sus clavijas. */
function clavijero(
  g: Group,
  o: DeMastil & { cejuela: number; arce: MeshStandardMaterial; cuerdas: number }
) {
  const { cejuela, ancho, z, plata, arce } = o;
  const pala: readonly Punto[] = [
    [0, -ancho / 2],
    [0, ancho / 2],
    [0.035, ancho * 0.72],
    [0.165, ancho * 0.8],
    [0.19, ancho * 0.45],
    [0.175, -ancho * 0.05],
    [0.12, -ancho * 0.55],
    [0.05, -ancho * 0.62]
  ];
  g.add(
    pieza(
      lamina(contorno(pala), 0.012, 0.0015),
      arce,
      1,
      [cejuela + 0.002, 0, z - 0.012],
      [0, 0.1, 0]
    )
  );
  for (let i = 0; i < o.cuerdas; i++) {
    const x = cejuela + 0.04 + i * (0.128 / o.cuerdas);
    const y = ancho * 0.52;
    const zz = z - 0.004 - (x - cejuela) * 0.1;
    g.add(
      pieza(
        G.tubo(),
        plata,
        [0.0045, 0.014, 0.0045],
        [x, y - 0.006, zz + 0.006],
        [Math.PI / 2, 0, 0]
      ),
      pieza(G.tubo(), plata, [0.0032, 0.024, 0.0032], [x, y + 0.016, zz - 0.006]),
      bloque(plata, [0.014, 0.017, 0.007], [x, y + 0.033, zz - 0.006], [0, 0, 0], 0.003)
    );
  }
}

function deCuerda(color: string, o: DeCuerda): Cuerdas {
  const [cuerpo, plata, tinta] = [laca(color), cromo(), negro()];
  const arce = material(MATERIAL.arce, { brillo: 0.34 });
  const palo = material(MATERIAL.palisandro, { brillo: 0.55 });
  const nacar = material(MATERIAL.hueso, { brillo: 0.25 });
  const k = o.talla;
  const puente = -0.1 * k;
  const cejuela = puente + o.tiro;
  const talon = 0.1 * k;
  const g = grupo(
    pieza(lamina(contorno(CUERPO), 0.028 / k, 0.009), cuerpo, k, [0, 0, 0]),
    pieza(lamina(contorno(GOLPEADOR), 0.0015, 0.0008), nacar, k, [0, 0, 0.039 * k])
  );
  const z = 0.043 * k;
  const media = (o.cuerdas - 1) / 2;
  const separa = o.cuerdas > 4 ? 0.0104 : 0.0185;
  // Mástil: el dorso redondo de arce y el diapasón de palisandro, con sus trastes.
  const largo = cejuela - talon;
  const ancho = separa * (o.cuerdas - 1) + 0.011;
  const medio = talon + largo / 2;
  g.add(
    pieza(
      new CylinderGeometry(1, 1, 1, 20, 1, false, Math.PI / 2, Math.PI),
      arce,
      [ancho / 2, largo, 0.021],
      [medio, 0, z + 0.004],
      [0, 0, Math.PI / 2]
    ),
    bloque(palo, [largo, ancho, 0.006], [medio, 0, z + 0.006], [0, 0, 0], 0.002),
    bloque(nacar, [0.004, ancho, 0.009], [cejuela, 0, z + 0.008], [0, 0, 0], 0.001)
  );
  const traste = (n: number) => cejuela - o.tiro * (1 - 2 ** (-n / 12));
  trastear(g, { traste, talon, ancho, z, plata, nacar });
  clavijero(g, { cejuela, ancho, z, plata, arce, cuerdas: o.cuerdas });
  // Pastillas, puente, mandos y cuerdas.
  for (const p of o.pastillas) {
    g.add(bloque(tinta, [0.02, ancho + 0.024, 0.01], [p * k, 0, z + 0.001], [0, 0, 0], 0.006));
    for (let i = 0; i < o.cuerdas; i++)
      g.add(
        pieza(
          G.tubo(),
          plata,
          [0.0026, 0.002, 0.0026],
          [p * k, (i - media) * separa, z + 0.0068],
          [Math.PI / 2, 0, 0]
        )
      );
  }
  g.add(
    bloque(plata, [0.036, ancho + 0.022, 0.006], [puente - 0.004, 0, z + 0.002], [0, 0, 0], 0.002)
  );
  for (let i = 0; i < o.cuerdas; i++) {
    const y = (i - media) * separa;
    g.add(bloque(plata, [0.02, separa * 0.8, 0.006], [puente, y, z + 0.007], [0, 0, 0], 0.0015));
    const grosor = o.cuerdas > 4 ? 0.0005 + i * 0.00012 : 0.0011 + i * 0.0003;
    g.add(
      pieza(
        new CylinderGeometry(1, 1, 1, 5),
        plata,
        [grosor, cejuela - puente, grosor],
        [(cejuela + puente) / 2, y, z + 0.0125],
        [0, 0, Math.PI / 2]
      )
    );
  }
  for (const [x, y] of [
    [-0.055, -0.062],
    [-0.082, -0.085],
    [-0.11, -0.105]
  ] as const)
    g.add(
      pieza(
        G.tronco(0.8, 1),
        nacar,
        [0.0105, 0.013, 0.0105],
        [x * k, y * k, z + 0.006],
        [Math.PI / 2, 0, 0]
      )
    );
  return { grupo: g, traste, pulsa: 0.02 * k, alto: z + 0.0125 };
}

export const guitarra = (color: string): Cuerdas =>
  deCuerda(color, { cuerdas: 6, tiro: 0.648, talla: 1, pastillas: [-0.05, 0.02, 0.088] });
export const bajo = (color: string): Cuerdas =>
  deCuerda(color, { cuerdas: 4, tiro: 0.864, talla: 1.14, pastillas: [-0.04, 0.035] });

/** Una banda que pasa por esos puntos, con `ancho` hacia los lados que se digan. */
export function correa(puntos: readonly Vector3[], lados: readonly Vector3[], ancho: number): Mesh {
  const curva = new CatmullRomCurve3([...puntos]);
  const canto = new CatmullRomCurve3([...lados]);
  // Se levanta como un tubo plano: cada sección mira a donde dice su lado.
  const n = 40;
  const g = new TubeGeometry(curva, n, 1, 4, false);
  const pos = g.getAttribute('position');
  const [c, l, t, f] = [new Vector3(), new Vector3(), new Vector3(), new Vector3()];
  for (let i = 0; i <= n; i++) {
    curva.getPointAt(i / n, c);
    canto.getPointAt(i / n, l);
    curva.getTangentAt(i / n, t);
    l.addScaledVector(t, -l.dot(t)).normalize();
    f.crossVectors(t, l);
    for (let j = 0; j <= 4; j++) {
      const [a, b] = [
        [0.5, 0.5],
        [-0.5, 0.5],
        [-0.5, -0.5],
        [0.5, -0.5],
        [0.5, 0.5]
      ][j] as [number, number];
      pos.setXYZ(
        i * 5 + j,
        c.x + l.x * a * ancho + f.x * b * 0.004,
        c.y + l.y * a * ancho + f.y * b * 0.004,
        c.z + l.z * a * ancho + f.z * b * 0.004
      );
    }
  }
  g.computeVertexNormals();
  return pieza(g, material(MATERIAL.cuero, { brillo: 0.7 }), 1);
}

const torno = (perfil: readonly Punto[], lados = 28) =>
  new LatheGeometry(
    perfil.map(([r, y]) => new Vector2(r, y)),
    lados
  );

/** De mano, inalámbrico: el mango hacia abajo y la rejilla arriba, con su centro en el puño. */
export function microfono(): Group {
  const g = grupo(
    pieza(
      torno([
        [0, -0.125],
        [0.0145, -0.123],
        [0.0165, -0.118],
        [0.0165, -0.06],
        [0.0175, 0.02],
        [0.0215, 0.062],
        [0.0245, 0.072],
        [0, 0.072]
      ]),
      negro(),
      1
    ),
    pieza(G.aro(0.08), cromo(), 0.0252, [0, 0.076, 0], [Math.PI / 2, 0, 0]),
    pieza(
      torno([
        [0.0215, 0.074],
        [0.0255, 0.088],
        [0.0262, 0.1],
        [0.0242, 0.114],
        [0.0175, 0.125],
        [0, 0.1285]
      ]),
      material(MATERIAL.metalOscuro, { brillo: 0.5, metal: 0.75 }),
      1
    ),
    pieza(G.aro(0.05), acero(), 0.0266, [0, 0.096, 0], [Math.PI / 2, 0, 0]),
    pieza(G.aro(0.1), acero(), 0.0168, [0, -0.07, 0], [Math.PI / 2, 0, 0])
  );
  return g;
}

/** Hasta dónde llega el micrófono desde el centro del puño. */
export const LARGO_MICRO = 0.118;

/** Un pie de micro con la rejilla a `alto` metros, justo encima del origen. */
export function pieDeMicro(alto: number): Group {
  const m = acero();
  const mic = microfono();
  mic.rotation.set(-0.95, 0, 0);
  mic.position.set(0, alto - 0.07, 0.1);
  return grupo(
    pieza(
      torno([
        [0, 0.028],
        [0.03, 0.026],
        [0.12, 0.014],
        [0.13, 0.006],
        [0.13, 0]
      ]),
      negro(),
      1,
      [0, 0, 0.13]
    ),
    pieza(G.tubo(), m, [0.011, 0.9, 0.011], [0, 0.46, 0.13]),
    pieza(G.tubo(), cromo(), [0.0075, alto - 0.95, 0.0075], [0, 0.88 + (alto - 0.95) / 2, 0.13]),
    pieza(G.tubo(), negro(), [0.016, 0.06, 0.016], [0, 0.9, 0.13]),
    pieza(G.tubo(), negro(), [0.0195, 0.045, 0.0195], [0, alto - 0.1, 0.145], [0.62, 0, 0]),
    mic
  );
}

/** Las teclas quedan a `TECLAS` metros del suelo, y su borde hacia quien toca en z = -0,15. */
export const TECLAS = 0.985;

export function teclado(color: string): Group {
  const [tapa, hueso, m] = [mate(), material(MATERIAL.hueso, { brillo: 0.22 }), acero()];
  const tinta = material(MATERIAL.negro, { brillo: 0.3 });
  const luz = material(MATERIAL.pantalla, { brillo: 0.3 });
  luz.emissive.set(MATERIAL.pantalla);
  luz.emissiveIntensity = 0.7;
  const blancas = 43;
  const w = 0.0235;
  const g = grupo(
    bloque(tapa, [1.16, 0.075, 0.33], [0, TECLAS - 0.055, 0.02], [0, 0, 0], 0.014),
    bloque(tapa, [1.16, 0.034, 0.17], [0, TECLAS + 0.008, 0.1], [0.05, 0, 0], 0.01),
    // Los costados, del color de la banda.
    bloque(laca(color), [0.026, 0.1, 0.335], [-0.588, TECLAS - 0.045, 0.02], [0, 0, 0], 0.01),
    bloque(laca(color), [0.026, 0.1, 0.335], [0.588, TECLAS - 0.045, 0.02], [0, 0, 0], 0.01)
  );
  const x0 = -((blancas - 1) / 2) * w;
  for (let i = 0; i < blancas; i++) {
    g.add(
      bloque(
        hueso,
        [w - 0.0013, 0.017, 0.142],
        [x0 + i * w, TECLAS - 0.009, -0.075],
        [0, 0, 0],
        0.002
      )
    );
    if ([2, 6].includes(i % 7) || i === blancas - 1) continue;
    g.add(
      bloque(
        tinta,
        [0.0115, 0.02, 0.09],
        [x0 + (i + 0.5) * w, TECLAS + 0.004, -0.046],
        [0, 0, 0],
        0.003
      )
    );
  }
  g.add(pieza(G.caja(), luz, [0.13, 0.002, 0.045], [0, TECLAS + 0.0275, 0.1], [0.05, 0, 0]));
  for (let i = 0; i < 8; i++)
    g.add(
      pieza(
        G.tronco(0.85, 1),
        tinta,
        [0.009, 0.018, 0.009],
        [-0.46 + i * 0.042, TECLAS + 0.034, 0.11]
      ),
      pieza(
        G.caja(),
        i % 3 ? tinta : luz,
        [0.022, 0.005, 0.012],
        [0.16 + i * 0.042, TECLAS + 0.0285, 0.085]
      )
    );
  // El soporte en equis, doble, con sus tacos de goma.
  for (const z of [-0.075, 0.075])
    for (const s of [-1, 1])
      g.add(bloque(m, [0.032, 1.16, 0.022], [0, 0.45, z + s * 0.012], [0, 0, s * 0.72], 0.006));
  for (const s of [-1, 1]) {
    g.add(bloque(m, [0.03, 0.03, 0.36], [s * 0.385, 0.016, 0], [0, 0, 0], 0.008));
    g.add(bloque(tinta, [0.05, 0.02, 0.36], [s * 0.375, TECLAS - 0.1, 0.01], [0, 0, 0], 0.008));
  }
  return g;
}

export interface Bateria {
  grupo: Group;
  sonar(c: Cuadro): void;
}

/** Dónde están los parches y los platos que se golpean, desde el centro del asiento. */
export const PARCHES = {
  caja: [0.1, 0.665, 0.44],
  ride: [-0.38, 0.965, 0.42],
  bombo: [-0.12, 0.07, 0.5],
  charles: [0.34, 0.05, 0.42]
} as const satisfies Record<string, Trio>;

/** El vuelo de un plato: la campana, el arco y el filo, que cae un poco. */
const plato = () =>
  torno(
    [
      [0, 0.032],
      [0.09, 0.03],
      [0.15, 0.018],
      [0.2, 0.0135],
      [0.55, 0.004],
      [0.9, -0.0085],
      [1, -0.013],
      [0.985, -0.016],
      [0.5, 0.0005],
      [0.17, 0.012],
      [0, 0.022]
    ],
    56
  );

export function bateria(color: string): Bateria {
  const [casco, plata, m] = [laca(color), cromo(), acero()];
  const parche = material(MATERIAL.hueso, { brillo: 0.55 });
  const laton = material(MATERIAL.laton, { brillo: 0.24, metal: 1 });
  laton.side = DoubleSide;
  const g = grupo();
  const tambor = (r: number, alto: number, sitio: Trio, giro: Trio, tensores: number) => {
    const t = grupo(
      pieza(new CylinderGeometry(1, 1, 1, 48, 1, true), casco, [r, alto, r]),
      pieza(G.tubo(), parche, [r * 0.985, 0.004, r * 0.985], [0, alto / 2 + 0.002, 0]),
      pieza(G.tubo(), parche, [r * 0.985, 0.004, r * 0.985], [0, -alto / 2 - 0.002, 0])
    );
    for (const s of [-1, 1]) {
      t.add(
        pieza(
          new CylinderGeometry(1, 1, 1, 48, 1, true),
          plata,
          [r * 1.045, 0.016, r * 1.045],
          [0, s * (alto / 2 + 0.002), 0]
        )
      );
      t.add(
        pieza(G.aro(0.022), plata, r * 1.045, [0, s * (alto / 2 + 0.011), 0], [Math.PI / 2, 0, 0])
      );
    }
    for (let i = 0; i < tensores; i++) {
      const a = ((i + 0.5) / tensores) * Math.PI * 2;
      const [x, z] = [Math.cos(a), Math.sin(a)];
      t.add(pieza(G.tubo(), plata, [0.003, alto + 0.03, 0.003], [x * r * 1.06, 0, z * r * 1.06]));
      t.add(
        bloque(
          plata,
          [0.016, Math.min(0.06, alto * 0.4), 0.018],
          [x * r * 1.03, 0, z * r * 1.03],
          [0, -a, 0],
          0.005
        )
      );
    }
    t.position.set(...sitio);
    t.rotation.set(...giro);
    g.add(t);
    return t;
  };
  /** Un pie de tres patas hasta `alto`, y desde ahí un brazo hasta donde va el plato. */
  const soporte = (x: number, z: number, alto: number, hasta?: Trio) => {
    g.add(pieza(G.tubo(), m, [0.0125, alto * 0.62, 0.0125], [x, alto * 0.31 + 0.06, z]));
    g.add(pieza(G.tubo(), plata, [0.0085, alto * 0.45, 0.0085], [x, alto * 0.775, z]));
    g.add(pieza(G.tubo(), m, [0.018, 0.035, 0.018], [x, alto * 0.64, z]));
    for (let i = 0; i < 3; i++) {
      const a = (i / 3) * Math.PI * 2 + x * 3;
      const [de, en] = [
        new Vector3(x, 0.24, z),
        new Vector3(x + Math.cos(a) * 0.25, 0.012, z + Math.sin(a) * 0.25)
      ];
      g.add(tendido(m, de, en, 0.007));
      g.add(pieza(G.bola(), negro(), 0.016, [en.x, 0.014, en.z]));
    }
    if (hasta) g.add(tendido(plata, new Vector3(x, alto, z), new Vector3(...hasta), 0.0075));
  };
  const platillo = (r: number, sitio: Trio, giro: Trio) => {
    const p = grupo(
      pieza(plato(), laton, [r, 1.25, r]),
      pieza(G.tubo(), negro(), [0.014, 0.02, 0.014], [0, 0.05, 0]),
      pieza(G.tubo(), plata, [0.005, 0.07, 0.005], [0, 0.045, 0])
    );
    p.position.set(...sitio);
    p.rotation.set(...giro);
    g.add(p);
    return p;
  };

  // El bombo, tumbado y con sus patas.
  const bombo = tambor(0.28, 0.42, [-0.12, 0.3, 0.95], [Math.PI / 2, 0, 0], 10);
  bombo.add(
    pieza(G.tubo(), negro(), [0.27, 0.003, 0.27], [0, 0.216, 0]),
    pieza(G.aro(0.04), casco, 0.285, [0, 0.218, 0], [Math.PI / 2, 0, 0]),
    pieza(G.aro(0.05), plata, 0.055, [0.14, 0.219, 0.12], [Math.PI / 2, 0, 0]),
    pieza(G.aro(0.02), casco, 0.17, [0, 0.219, 0], [Math.PI / 2, 0, 0])
  );
  for (const s of [-1, 1])
    g.add(
      tendido(
        plata,
        new Vector3(-0.12 + s * 0.26, 0.26, 1.08),
        new Vector3(-0.12 + s * 0.37, 0.01, 1.2),
        0.0075
      )
    );
  const caja = tambor(0.178, 0.14, [0.1, 0.59, 0.44], [-0.05, 0, 0.03], 8);
  tambor(0.152, 0.2, [-0.29, 0.8, 0.84], [-0.42, 0, -0.1], 6);
  tambor(0.165, 0.21, [0.05, 0.8, 0.85], [-0.42, 0, 0.1], 6);
  tambor(0.205, 0.38, [-0.53, 0.42, 0.34], [0, 0, 0], 8);
  g.add(tendido(plata, new Vector3(-0.12, 0.56, 0.95), new Vector3(-0.12, 0.8, 0.93), 0.012));
  for (const s of [-1, 1])
    g.add(
      tendido(plata, new Vector3(-0.12, 0.79, 0.93), new Vector3(-0.12 + s * 0.1, 0.8, 0.9), 0.009)
    );
  for (let i = 0; i < 3; i++) {
    const a = (i / 3) * Math.PI * 2 + 0.4;
    const [x, z] = [-0.53 + Math.cos(a) * 0.222, 0.34 + Math.sin(a) * 0.222];
    g.add(pieza(G.tubo(), plata, [0.0065, 0.5, 0.0065], [x, 0.255, z]));
  }
  soporte(0.1, 0.44, 0.5);
  soporte(0.5, 0.42, 0.86);
  soporte(-0.72, 0.82, 0.86, [-0.44, 0.925, 0.56]);
  soporte(0.52, 0.98, 1.12, [0.42, 1.3, 0.9]);
  soporte(-0.62, 1.12, 1.12, [-0.5, 1.34, 1.02]);
  platillo(0.178, [0.5, 0.875, 0.42], [Math.PI, 0, 0]);
  const charles = platillo(0.178, [0.5, 0.9, 0.42], [0, 0, 0]);
  const ride = platillo(0.27, [-0.44, 0.93, 0.56], [-0.2, 0, -0.14]);
  const crash = platillo(0.225, [0.42, 1.31, 0.9], [-0.3, 0, 0.12]);
  const otro = platillo(0.24, [-0.5, 1.35, 1.02], [-0.3, 0, -0.12]);
  // Los pedales y el asiento.
  for (const [x, z] of [
    [-0.12, 0.52],
    [0.5, 0.42]
  ] as const)
    g.add(
      bloque(m, [0.09, 0.012, 0.27], [x === 0.5 ? 0.36 : x, 0.045, z], [-0.2, 0, 0], 0.005),
      bloque(m, [0.1, 0.014, 0.3], [x === 0.5 ? 0.36 : x, 0.01, z], [0, 0, 0], 0.005)
    );
  g.add(
    pieza(
      torno([
        [0, 0.045],
        [0.13, 0.045],
        [0.165, 0.03],
        [0.17, 0],
        [0.155, -0.035],
        [0, -0.04]
      ]),
      material(MATERIAL.cuero, { brillo: 0.5 }),
      1,
      [0, 0.46, -0.03]
    )
  );
  soporte(0, -0.03, 0.42);
  fundir(g, [bombo, caja, charles, ride, crash, otro]);
  for (const p of [bombo, caja, charles, ride, crash, otro]) fundir(p);
  return {
    grupo: g,
    sonar(c) {
      bombo.scale.setScalar(1 + 0.012 * c.bombo);
      caja.position.y = 0.59 - 0.005 * c.caja;
      const tiembla = Math.exp(-c.desde.platos * 5);
      const onda = Math.sin(c.reloj * 38) * 0.07 * tiembla;
      const fuerte = c.climax || c.momento === 'coro';
      ride.rotation.x = -0.2 + onda;
      charles.position.y = 0.9 + 0.012 * tiembla;
      crash.rotation.x = -0.3 + (fuerte ? 1.6 : 0) * onda;
      otro.rotation.x = -0.3 + (fuerte ? -1.3 : 0) * onda;
    }
  };
}

/** La baqueta: se agarra por el origen y su punta queda a `BAQUETA` metros hacia +y. */
export const BAQUETA = 0.29;
export function baqueta(): Group {
  const m = material(MATERIAL.arce, { brillo: 0.4 });
  return grupo(
    pieza(new CylinderGeometry(0.0042, 0.0074, 0.36, 10), m, 1, [0, 0.095, 0]),
    pieza(G.bola(), m, [0.0058, 0.0095, 0.0058], [0, BAQUETA - 0.006, 0])
  );
}

const Y = new Vector3(0, 1, 0);
/** Un tubo de un punto a otro. */
function tendido(m: MeshStandardMaterial, a: Vector3, b: Vector3, radio: number): Mesh {
  const t = pieza(new CylinderGeometry(1, 1, 1, 12), m, 1);
  const d = b.clone().sub(a);
  t.position.copy(a).add(b).multiplyScalar(0.5);
  t.quaternion.setFromUnitVectors(Y, d.clone().normalize());
  t.scale.set(radio, d.length(), radio);
  return t;
}
