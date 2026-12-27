/** Lo que hay en cualquier escenario además de la banda: amplificadores, altavoces, cables. */
import {
  CanvasTexture,
  CatmullRomCurve3,
  Color,
  DoubleSide,
  ExtrudeGeometry,
  Float32BufferAttribute,
  type Group,
  InstancedMesh,
  LatheGeometry,
  Matrix4,
  Mesh,
  MeshStandardMaterial,
  PlaneGeometry,
  Quaternion,
  Shape,
  SRGBColorSpace,
  TubeGeometry,
  Vector2,
  Vector3
} from 'three';

import { MATERIAL } from '../colores';
import { semilla } from '../propuesta';
import { bloque } from './instrumentos';
import { G, grupo, material, pieza } from './piezas';

type Trio = readonly [number, number, number];

const vinilo = () => material(MATERIAL.cuero, { brillo: 0.66 });
const acero = () => material(MATERIAL.metalOscuro, { brillo: 0.42, metal: 0.75 });
const plata = () => material(MATERIAL.metal, { brillo: 0.3, metal: 0.9 });

/** Un dibujo pequeño hecho a mano para una pieza. */
function dibujo(
  ancho: number,
  alto: number,
  pintar: (x: CanvasRenderingContext2D) => void
): CanvasTexture {
  const c = document.createElement('canvas');
  c.width = ancho;
  c.height = alto;
  const x = c.getContext('2d');
  if (x) pintar(x);
  const t = new CanvasTexture(c);
  t.colorSpace = SRGBColorSpace;
  t.anisotropy = 4;
  return t;
}

const conDibujo = (t: CanvasTexture, brillo = 0.9) => {
  const m = new MeshStandardMaterial({ map: t, roughness: brillo });
  m.addEventListener('dispose', () => t.dispose());
  return m;
};

/** La tela de un altavoz, con los conos que se adivinan detrás y su vivo claro. */
function tela(columnas: number, filas: number): MeshStandardMaterial {
  return conDibujo(
    dibujo(256, Math.round((256 * filas) / columnas), (x) => {
      const { width: w, height: h } = x.canvas;
      x.fillStyle = MATERIAL.rejilla;
      x.fillRect(0, 0, w, h);
      const lado = w / columnas;
      for (let i = 0; i < columnas * filas; i++) {
        const [cx, cy] = [((i % columnas) + 0.5) * lado, (Math.floor(i / columnas) + 0.5) * lado];
        const g = x.createRadialGradient(cx, cy, lado * 0.06, cx, cy, lado * 0.46);
        g.addColorStop(0, MATERIAL.rejilla);
        g.addColorStop(0.25, MATERIAL.negro);
        g.addColorStop(0.9, MATERIAL.negro);
        g.addColorStop(1, MATERIAL.rejilla);
        x.globalAlpha = 0.55;
        x.fillStyle = g;
        x.beginPath();
        x.arc(cx, cy, lado * 0.46, 0, Math.PI * 2);
        x.fill();
      }
      // La trama de la tela.
      x.fillStyle = MATERIAL.vivo;
      x.globalAlpha = 0.1;
      for (let i = 0; i < w; i += 4) x.fillRect(i, 0, 1, h);
      for (let i = 0; i < h; i += 4) x.fillRect(0, i, w, 1);
      x.globalAlpha = 0.85;
      x.lineWidth = 4;
      x.strokeStyle = MATERIAL.vivo;
      x.strokeRect(5, 5, w - 10, h - 10);
    })
  );
}

/** El frontal de un cabezal: panel claro con sus mandos y el piloto encendido. */
function cabezal(g: Group, ancho: number, y: number, piloto: string) {
  g.add(bloque(vinilo(), [ancho, 0.25, 0.27], [0, y + 0.125, 0], [0, 0, 0], 0.02));
  g.add(bloque(material(MATERIAL.rejilla), [ancho - 0.07, 0.1, 0.01], [0, y + 0.165, 0.134]));
  g.add(
    bloque(
      material(MATERIAL.vivo, { brillo: 0.35, metal: 0.6 }),
      [ancho - 0.07, 0.065, 0.012],
      [0, y + 0.07, 0.134]
    )
  );
  const mando = material(MATERIAL.negro, { brillo: 0.4 });
  for (let i = 0; i < 8; i++)
    g.add(
      pieza(
        G.tubo(),
        mando,
        [0.013, 0.02, 0.013],
        [-ancho * 0.36 + i * ancho * 0.082, y + 0.07, 0.148],
        [Math.PI / 2, 0, 0]
      )
    );
  const luz = material(piloto, { brillo: 0.4 });
  luz.emissive = new Color(piloto);
  luz.emissiveIntensity = 3;
  luz.userData.suelta = true;
  g.add(pieza(G.bola(), luz, 0.011, [ancho * 0.4, y + 0.07, 0.145]));
  // El asa de arriba.
  g.add(bloque(mando, [0.2, 0.016, 0.03], [0, y + 0.262, 0], [0, 0, 0], 0.007));
}

const CANTO = 0.03;
function cantoneras(g: Group, [w, h, d]: Trio, y: number) {
  const m = plata();
  for (const x of [-1, 1])
    for (const a of [0, 1])
      g.add(
        bloque(
          m,
          [CANTO, CANTO, CANTO],
          [
            x * (w / 2 - CANTO / 2 + 0.003),
            y + CANTO / 2 + a * (h - CANTO),
            d / 2 - CANTO / 2 + 0.003
          ]
        )
      );
}

/** Una pantalla de cuatro conos con su cabezal, para la guitarra. */
export function amplificador(): Group {
  const g = grupo();
  const [w, h, d] = [0.76, 0.74, 0.36];
  g.add(bloque(vinilo(), [w, h, d], [0, h / 2 + 0.03, 0], [0, 0, 0], 0.02));
  cantoneras(g, [w, h, d], 0.03);
  const frente = new Mesh(new PlaneGeometry(w - 0.06, h - 0.06), tela(2, 2));
  frente.position.set(0, h / 2 + 0.03, d / 2 + 0.002);
  g.add(frente);
  cabezal(g, 0.72, h + 0.035, MATERIAL.fuego);
  return g;
}

/** Un cono de altavoz a la vista. */
function cono(radio: number): Group {
  const perfil = [
    [0, 0.2],
    [0.24, 0.17],
    [0.3, 0.02],
    [0.78, 0.26],
    [0.86, 0.34],
    [0.94, 0.27],
    [1, 0.27],
    [1.02, 0.18]
  ].map(([r, y]) => new Vector2((r as number) * radio, ((y as number) - 0.27) * radio));
  const m = material(MATERIAL.cono, { brillo: 0.6 });
  m.side = DoubleSide;
  const g = grupo(new Mesh(new LatheGeometry(perfil, 24), m));
  g.rotation.x = Math.PI / 2;
  return grupo(g);
}

/** La torre de ocho conos del bajo. */
export function amplificadorDeBajo(): Group {
  const g = grupo();
  const [w, h, d] = [0.66, 1.18, 0.4];
  g.add(bloque(vinilo(), [w, h, d], [0, h / 2 + 0.03, 0], [0, 0, 0], 0.02));
  cantoneras(g, [w, h, d], 0.03);
  const aro = plata();
  for (let i = 0; i < 8; i++) {
    const c = cono(0.127);
    const [x, y] = [((i % 2) - 0.5) * 0.29, 0.18 + Math.floor(i / 2) * 0.28];
    c.position.set(x, y, d / 2 + 0.012);
    g.add(c, pieza(G.aro(0.05), aro, 0.131, [x, y, d / 2 + 0.006]));
  }
  cabezal(g, 0.62, h + 0.035, MATERIAL.pantalla);
  return g;
}

/** Un monitor de suelo: la cuña por la que se oye la banda. */
export function monitor(): Group {
  const g = grupo();
  const perfil = new Shape();
  // De perfil: apoyado, con la cara mirando hacia arriba y atrás.
  perfil.moveTo(-0.21, 0);
  perfil.lineTo(0.2, 0);
  perfil.lineTo(0.22, 0.12);
  perfil.lineTo(0.06, 0.36);
  perfil.lineTo(-0.02, 0.36);
  perfil.closePath();
  const largo = 0.62;
  const geo = new ExtrudeGeometry(perfil, {
    depth: largo,
    bevelEnabled: true,
    bevelSize: 0.008,
    bevelThickness: 0.008,
    bevelSegments: 2
  });
  geo.translate(0, 0, -largo / 2);
  // La cara va hacia quien canta: hacia atrás (-z).
  const caja = new Mesh(geo, vinilo());
  caja.rotation.y = -Math.PI / 2;
  g.add(caja);
  const a = Math.atan2(0.36, 0.19);
  const cara = new Mesh(new PlaneGeometry(largo - 0.05, 0.37), tela(3, 2));
  cara.position.set(0, 0.185, -0.129);
  cara.rotation.set(-(Math.PI / 2 - a), Math.PI, 0, 'YXZ');
  cara.position.addScaledVector(new Vector3(0, Math.cos(a), -Math.sin(a)), 0.012);
  g.add(cara);
  return g;
}

/** Una caja de las que cuelgan, vista de frente: rejilla, guía de agudos y herrajes. */
function caja(alto: number): Group {
  const g = grupo();
  const w = alto * 2.75;
  g.add(bloque(vinilo(), [w, alto * 0.96, alto * 1.45], [0, 0, 0], [0, 0, 0], alto * 0.04));
  const malla = material(MATERIAL.rejilla, { brillo: 0.5, metal: 0.55 });
  for (const s of [-1, 1])
    g.add(
      bloque(
        malla,
        [w * 0.36, alto * 0.82, 0.03],
        [s * w * 0.29, 0, alto * 0.72],
        [0, s * 0.12, 0],
        0.006
      )
    );
  const guia = material(MATERIAL.negro, { brillo: 0.35 });
  g.add(bloque(guia, [w * 0.15, alto * 0.84, 0.02], [0, 0, alto * 0.7]));
  for (const s of [-1, 1])
    g.add(
      bloque(acero(), [0.02, alto * 0.7, alto * 0.24], [s * w * 0.503, 0, alto * 0.5]),
      bloque(acero(), [0.02, alto * 0.7, alto * 0.24], [s * w * 0.503, 0, -alto * 0.5])
    );
  return g;
}

/** Una hilera colgada, que se curva hacia el público como las de verdad. */
export function hilera(alto: number, cuantas: number, [x, y, z]: Trio, cuelga: number): Group {
  const g = grupo();
  let [py, pz, a] = [0, 0, -0.03];
  for (let i = 0; i < cuantas; i++) {
    a += 0.012 + 0.09 * (i / cuantas) ** 2;
    const c = caja(alto);
    c.position.set(0, py - (alto / 2) * Math.cos(a), pz - (alto / 2) * Math.sin(a));
    c.rotation.x = a;
    g.add(c);
    py -= alto * Math.cos(a) * 1.01;
    pz -= alto * Math.sin(a) * 1.01;
  }
  // El bastidor del que cuelga y sus cadenas.
  g.add(bloque(acero(), [alto * 2.3, 0.07, alto * 1.5], [0, 0.06, 0]));
  if (cuelga > 0)
    for (const s of [-1, 1])
      g.add(pieza(G.tubo(), acero(), [0.014, cuelga, 0.014], [s * alto * 0.8, cuelga / 2, 0]));
  g.position.set(x, y, z);
  return g;
}

/** Los graves, apilados en el suelo. */
export function graves(columnas: number, filas: number, sitio: Trio): Group {
  const g = grupo();
  const [w, h, d] = [1.1, 0.56, 0.8];
  const malla = material(MATERIAL.rejilla, { brillo: 0.5, metal: 0.55 });
  for (let i = 0; i < columnas * filas; i++) {
    const [x, y] = [
      ((i % columnas) - (columnas - 1) / 2) * (w + 0.02),
      h / 2 + Math.floor(i / columnas) * (h + 0.015)
    ];
    g.add(
      bloque(vinilo(), [w, h, d], [x, y, 0], [0, 0, 0], 0.015),
      bloque(malla, [w - 0.07, h - 0.07, 0.02], [x, y, d / 2 + 0.004])
    );
  }
  g.position.set(...sitio);
  return g;
}

/** Un puente de luces: cuatro largueros y la celosía de sus cuatro caras. */
export function puente(ancho: number, y: number, z: number): Group {
  const m = material(MATERIAL.metal, { brillo: 0.42, metal: 0.85 });
  const g = grupo(celosia(ancho, 0.17, m));
  g.position.set(0, y, z);
  return g;
}

const Y = new Vector3(0, 1, 0);
/** Un tramo de celosía a lo largo de x. */
export function celosia(largo: number, lado: number, m: MeshStandardMaterial): Group {
  const g = grupo();
  for (const dy of [-lado, lado])
    for (const dz of [-lado, lado])
      g.add(pieza(G.tubo(), m, [0.025, largo, 0.025], [0, dy, dz], [0, 0, Math.PI / 2]));
  const n = Math.round(largo / (lado * 2.6));
  const paso = largo / n;
  const barras = new InstancedMesh(G.tubo(), m, n * 4);
  const [mat, q, a, b] = [new Matrix4(), new Quaternion(), new Vector3(), new Vector3()];
  for (let i = 0; i < n * 4; i++) {
    const cara = i % 4;
    const k = Math.floor(i / 4);
    const [x0, x1] = [-largo / 2 + k * paso, -largo / 2 + (k + 1) * paso];
    const s = k % 2 ? 1 : -1;
    const [u, w] = [s * lado, cara % 2 ? lado : -lado];
    if (cara < 2) {
      a.set(x0, u, w);
      b.set(x1, -u, w);
    } else {
      a.set(x0, w, u);
      b.set(x1, w, -u);
    }
    const largoBarra = a.distanceTo(b);
    q.setFromUnitVectors(Y, b.clone().sub(a).normalize());
    barras.setMatrixAt(
      i,
      mat.compose(a.add(b).multiplyScalar(0.5), q, new Vector3(0.011, largoBarra, 0.011))
    );
  }
  g.add(barras);
  return g;
}

/** Los cables de cada instrumento, tirados por el suelo como siempre. */
export function cable(de: Trio, a: Trio, nombre: string): Mesh {
  const azar = semilla(nombre);
  const puntos = Array.from({ length: 9 }, (_, i) => {
    const u = i / 8;
    const suelto = Math.sin(u * Math.PI) * 0.34;
    return new Vector3(
      de[0] + (a[0] - de[0]) * u + (azar() - 0.5) * suelto * 2,
      de[1] + (a[1] - de[1]) * u + 0.008,
      de[2] + (a[2] - de[2]) * u + (azar() - 0.5) * suelto * 2
    );
  });
  return new Mesh(
    new TubeGeometry(new CatmullRomCurve3(puntos), 60, 0.0065, 5),
    material(MATERIAL.negro, { brillo: 0.5 })
  );
}

type DeRombo = [cx: number, cy: number, r: number, color: string];

/** Un rombo de bordes dentados, como los tejidos. */
function pintarRombo(x: CanvasRenderingContext2D, ...[cx, cy, r, color]: DeRombo) {
  x.fillStyle = color;
  x.beginPath();
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * Math.PI * 2;
    const q = r * (i % 2 ? 0.72 : 1) * (1 / (Math.abs(Math.cos(a)) + Math.abs(Math.sin(a))));
    x.lineTo(cx + Math.cos(a) * q, cy + Math.sin(a) * q);
  }
  x.fill();
}

/** Pisada y con polvo. */
function ensuciar(x: CanvasRenderingContext2D) {
  const { width: w, height: h } = x.canvas;
  const azar = semilla('alfombra');
  for (let i = 0; i < 2600; i++) {
    x.globalAlpha = 0.08;
    x.fillStyle = azar() > 0.5 ? MATERIAL.negro : MATERIAL.hueso;
    x.fillRect(azar() * w, azar() * h, 1 + azar() * 7, 1);
  }
}

/** La alfombra de la batería: sin ella, el bombo se va andando. */
export function alfombra(ancho: number, fondo: number): Mesh {
  const t = dibujo(512, Math.round((512 * fondo) / ancho), (x) => {
    const { width: w, height: h } = x.canvas;
    const marco = (d: number, c: string) => {
      x.fillStyle = c;
      x.fillRect(d, d, w - d * 2, h - d * 2);
    };
    marco(0, MATERIAL.vivo);
    marco(7, MATERIAL.alfombraAzul);
    marco(52, MATERIAL.vivo);
    marco(56, MATERIAL.alfombra);
    const rombo = (...de: DeRombo) => pintarRombo(x, ...de);
    // La cenefa y los rombos del campo, como en las de siempre.
    for (let i = 0; i < 24; i++) {
      const u = 30 + (i * (w - 60)) / 23;
      const v = 30 + (i * (h - 60)) / 23;
      for (const [px, py] of [
        [u, 30],
        [u, h - 30],
        [30, v],
        [w - 30, v]
      ] as const) {
        rombo(px, py, 11, i % 2 ? MATERIAL.vivo : MATERIAL.alfombra);
        rombo(px, py, 5, MATERIAL.alfombraAzul);
      }
    }
    for (let i = 0; i < 5; i++)
      for (let k = 0; k < 4; k++) {
        const [px, py] = [w * (0.18 + i * 0.16), h * (0.22 + k * 0.187)];
        rombo(px, py, 34, MATERIAL.alfombraAzul);
        rombo(px, py, 24, MATERIAL.vivo);
        rombo(px, py, 16, MATERIAL.alfombra);
      }
    ensuciar(x);
  });
  const m = new Mesh(new PlaneGeometry(ancho, fondo), conDibujo(t, 1));
  m.rotation.x = -Math.PI / 2;
  m.receiveShadow = true;
  return m;
}

/**
 * Una tela colgada con sus pliegues. `recoge` la ata a un lado a esa altura (de 0 a
 * 1), y `ondas` son sus pliegues; en el fondo de cada uno llega menos luz.
 */
export function cortina(
  ancho: number,
  alto: number,
  ondas: number,
  color: string,
  { recoge = 0, hacia = 1, hondo = 0.13 }: { recoge?: number; hacia?: number; hondo?: number } = {}
): Mesh {
  const [nx, ny] = [ondas * 10, recoge > 0 ? 26 : 8];
  const g = new PlaneGeometry(ancho, alto, nx, ny);
  const p = g.getAttribute('position');
  const c = new Float32Array(p.count * 3);
  const azar = semilla(`cortina ${ondas}`);
  const irregular = Array.from({ length: ondas + 2 }, () => azar());
  for (let i = 0; i < p.count; i++) {
    const u = p.getX(i) / ancho + 0.5;
    const v = p.getY(i) / alto + 0.5;
    const k = Math.floor(u * ondas);
    const mas = irregular[k] ?? 0.5;
    const f = Math.sin(u * ondas * Math.PI * 2 + Math.sin(v * 2.2 + mas * 5) * 0.5);
    // Cuánto queda de su ancho a esa altura: atada, se estrecha.
    // Por debajo del lazo ya no vuelve a abrirse: cae recta.
    const junto =
      recoge > 0
        ? v > recoge
          ? 1 - 0.74 * Math.exp(-(((v - recoge) / 0.36) ** 2))
          : 0.26 + 0.12 * (1 - v / recoge) ** 0.7
        : 1;
    const x = hacia > 0 ? -ancho / 2 + u * ancho * junto : ancho / 2 - (1 - u) * ancho * junto;
    const cae = 1 + (1 - v) * 0.35;
    p.setXYZ(i, x, p.getY(i), f * hondo * (0.75 + 0.5 * mas) * cae * (0.6 + 0.4 * junto));
    const luz = 0.22 + 0.78 * ((f + 1) / 2) ** 0.8;
    c.set([luz, luz, luz], i * 3);
  }
  g.setAttribute('color', new Float32BufferAttribute(c, 3));
  g.computeVertexNormals();
  const m = new MeshStandardMaterial({
    color: new Color(color),
    roughness: 0.82,
    vertexColors: true,
    side: DoubleSide
  });
  m.userData.suelta = true;
  return new Mesh(g, m);
}

/** Un baúl de los que lleva la gira, con sus cantos de metal. */
export function baul([w, h, d]: Trio, sitio: Trio, giro = 0): Group {
  const g = grupo(
    bloque(material(MATERIAL.rejilla, { brillo: 0.55 }), [w, h, d], [0, h / 2 + 0.1, 0])
  );
  const m = plata();
  for (const x of [-1, 1])
    for (const z of [-1, 1]) {
      g.add(bloque(m, [0.03, h + 0.01, 0.03], [(x * w) / 2, h / 2 + 0.1, (z * d) / 2]));
      g.add(pieza(G.bola(), acero(), 0.05, [x * (w / 2 - 0.08), 0.05, z * (d / 2 - 0.08)]));
    }
  for (const y of [0.1, h * 0.72, h + 0.1])
    for (const z of [-1, 1]) g.add(bloque(m, [w, 0.025, 0.025], [0, y, (z * d) / 2]));
  g.position.set(...sitio);
  g.rotation.y = giro;
  return g;
}
