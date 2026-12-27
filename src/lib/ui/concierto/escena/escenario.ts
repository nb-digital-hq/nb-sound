/** Levanta cada recinto: la tarima con su equipo y todo lo que la rodea. */
import {
  BackSide,
  BufferGeometry,
  CatmullRomCurve3,
  Color,
  CylinderGeometry,
  Float32BufferAttribute,
  Group,
  InstancedMesh,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  type MeshStandardMaterial,
  PlaneGeometry,
  Points,
  PointsMaterial,
  SphereGeometry,
  TorusGeometry,
  TubeGeometry,
  Vector3
} from 'three';

import { MATERIAL } from '../colores';
import { semilla } from '../propuesta';
import {
  alfombra,
  amplificador,
  amplificadorDeBajo,
  baul,
  cable,
  celosia,
  cortina,
  graves,
  hilera,
  monitor,
  puente
} from './equipo';
import { bloque } from './instrumentos';
import { fundir, G, material, pieza } from './piezas';
import type { Recinto } from './recintos';
import { type Superficie, superficie } from './superficies';

type Medidas = readonly [number, number];
type Trio = readonly [number, number, number];

/** Un plano con foto, tumbado o de pie. */
function losa(
  cual: Superficie,
  medidas: Medidas,
  tinte: string,
  sitio: Trio,
  giro: Trio,
  opciones?: { relieve?: number; brillo?: number }
): Mesh {
  const m = new Mesh(new PlaneGeometry(...medidas), superficie(cual, medidas, tinte, opciones));
  m.position.set(...sitio);
  m.rotation.set(...giro);
  m.receiveShadow = true;
  return m;
}
const TUMBADO: Trio = [-Math.PI / 2, 0, 0];

const luz = (color: string, fuerza = 1) =>
  new MeshBasicMaterial({ color: new Color(color).multiplyScalar(fuerza) });

/** Lo que hay sobre la tarima de cada recinto. */
const PISO: Record<Recinto['tipo'], { de: Superficie; tinte: string; brillo: number }> = {
  club: { de: 'tablas-negras', tinte: MATERIAL.hueso, brillo: 0.85 },
  teatro: { de: 'tablas', tinte: MATERIAL.barniz, brillo: 0.75 },
  estadio: { de: 'tablas-negras', tinte: MATERIAL.metal, brillo: 0.7 }
};

/** Las tarimas de atrás, cada una con su faldón y su filo de luz. */
function practicables(g: Group, r: Recinto, filo: MeshBasicMaterial) {
  const alto = r.tarima[0];
  for (const [papel, [x, y, z]] of Object.entries(r.sitios)) {
    const bateria = papel === 'bateria';
    const [w, d] = bateria ? [2.9, 2.5] : [2.2, 1.9];
    const cz = z + (bateria ? 0.45 : 0.25);
    if (bateria) {
      const a = alfombra(2.3, 1.9);
      a.position.set(x, alto + y + 0.006, cz);
      g.add(a);
    }
    if (y <= 0) continue;
    const { de, tinte, brillo } = PISO[r.tipo];
    g.add(losa(de, [w, d], tinte, [x, alto + y + 0.001, cz], TUMBADO, { brillo }));
    g.add(bloque(material(MATERIAL.negro), [w - 0.02, y, d - 0.02], [x, alto + y / 2, cz]));
    // El canto de aluminio y, debajo, la tira de luz.
    const canto = material(MATERIAL.metal, { brillo: 0.35, metal: 0.9 });
    g.add(bloque(canto, [w, 0.05, 0.03], [x, alto + y - 0.026, cz + d / 2]));
    for (const s of [-1, 1])
      g.add(bloque(canto, [0.03, 0.05, d], [x + (s * w) / 2, alto + y - 0.026, cz]));
    const t = new Mesh(G.caja(), filo);
    t.scale.set(w - 0.08, 0.018, 0.012);
    t.position.set(x, alto + y - 0.068, cz + d / 2 + 0.004);
    g.add(t);
  }
}

function pasarela(g: Group, r: Recinto, negro: MeshStandardMaterial, filo: MeshBasicMaterial) {
  const alto = r.tarima[0];
  const largo = r.pasarela;
  const punta = 1.9;
  g.add(pieza(G.caja(), negro, [2.4, alto - 0.02, largo], [0, alto / 2 - 0.01, largo / 2]));
  g.add(losa('losetas', [2.4, largo], MATERIAL.metal, [0, alto, largo / 2], TUMBADO));
  g.add(pieza(G.tubo(), negro, [punta, alto - 0.01, punta], [0, alto / 2, largo]));
  g.add(
    pieza(
      G.tubo(),
      material(MATERIAL.cemento, { brillo: 0.5 }),
      [punta, 0.012, punta],
      [0, alto + 0.002, largo]
    )
  );
  const aro = new Mesh(new TorusGeometry(punta + 0.005, 0.02, 6, 60), filo);
  aro.rotation.x = Math.PI / 2;
  aro.position.set(0, alto - 0.05, largo);
  g.add(aro);
  for (const s of [-1, 1]) {
    const t = new Mesh(G.caja(), filo);
    t.scale.set(0.03, 0.04, largo - punta * 0.8);
    t.position.set(s * 1.205, alto - 0.05, (largo - punta * 0.8) / 2);
    g.add(t);
  }
}

/** Cuántos amplificadores lleva cada uno en cada sala. */
const AMPLIFICADORES = { club: 1, teatro: 2, estadio: 3 } as const;

function amplificar(g: Group, r: Recinto, de: 'guitarra' | 'bajo') {
  const [alto] = r.tarima;
  const [x, , z] = r.sitios[de];
  const s = Math.sign(x);
  const az = z - (r.tipo === 'club' ? 0.92 : 1.25);
  for (let i = 0; i < AMPLIFICADORES[r.tipo]; i++) {
    const a = de === 'guitarra' ? amplificador() : amplificadorDeBajo();
    a.position.set(x + s * (0.42 + i * 0.84), alto, az);
    a.rotation.y = -s * 0.12;
    g.add(a);
  }
  g.add(cable([x + s * 0.15, alto, z - 0.1], [x + s * 0.42, alto, az + 0.24], de));
  g.add(cable([x * 0.4, alto, z - 0.6], [x + s * 0.2, alto, az + 0.3], `${de} 2`));
}

/** Monitores, amplificadores y sus cables. */
function equipo(g: Group, r: Recinto) {
  const [alto, ancho] = r.tarima;
  const lejos = r.tipo === 'club' ? 0.27 : 0.22;
  for (const u of [-lejos, 0, lejos]) {
    // En medio va la salida a la pasarela.
    if (r.pasarela > 0 && u === 0) continue;
    const m = monitor();
    m.position.set(u * ancho, alto, -0.36);
    m.rotation.y = -u * 0.9;
    g.add(m);
  }
  for (const p of ['guitarra', 'bajo'] as const) amplificar(g, r, p);
  const [bx, by, bz] = r.sitios.bateria;
  g.add(cable([bx - 1.4, alto, bz + 1.2 + by], [-ancho * 0.34, alto, bz + 1.9], 'bombo'));
  // Lo que siempre hay a los pies de quien canta.
  const botella = material(MATERIAL.metalOscuro, { brillo: 0.3, metal: 0.6 });
  for (const x of [-0.9, 1.25]) {
    if (r.tipo === 'club' && x < 0) continue;
    g.add(pieza(G.tubo(), botella, [0.032, 0.19, 0.032], [x, alto + 0.095, bz + 1.95]));
    g.add(pieza(G.tubo(), botella, [0.014, 0.03, 0.014], [x, alto + 0.2, bz + 1.95]));
  }
}

function marco(g: Group, p: { centro: Trio; ancho: number; alto: number }) {
  const [x, y, z] = p.centro;
  const m = material(MATERIAL.negro, { brillo: 0.6 });
  g.add(bloque(m, [p.ancho + 0.16, p.alto + 0.16, 0.14], [x, y, z - 0.1], [0, 0, 0], 0.02));
}

export function levantar(r: Recinto, colores: readonly string[]): Group {
  const g = new Group();
  const [alto, ancho, fondo] = r.tarima;
  const negro = material(MATERIAL.negro, { brillo: 0.8 });
  const { de, tinte, brillo } = PISO[r.tipo];
  const suelo = losa(de, [ancho, fondo], tinte, [0, alto, -fondo / 2], TUMBADO, {
    brillo,
    relieve: 0.8
  });
  suelo.name = 'suelo';
  // El faldón de delante y el canto de la tarima.
  const faldon = cortina(ancho, alto - 0.05, Math.round(ancho * 3.2), MATERIAL.cuero, {
    hondo: 0.03
  });
  faldon.position.set(0, (alto - 0.05) / 2, 0);
  const canto = material(MATERIAL.metalOscuro, { brillo: 0.4, metal: 0.8 });
  g.add(suelo, faldon, bloque(canto, [ancho, 0.07, 0.06], [0, alto - 0.036, 0.02]));
  const filo = luz(colores[0] ?? MATERIAL.foco);
  const tira = new Mesh(G.caja(), filo);
  tira.scale.set(ancho - 0.05, 0.022, 0.012);
  tira.position.set(0, alto - 0.036, 0.055);
  tira.name = 'filo';
  g.add(tira);
  practicables(g, r, filo);
  if (r.pasarela > 0) pasarela(g, r, negro, filo);
  equipo(g, r);
  for (const p of r.puentes) g.add(puente(p.ancho, p.y, p.z));
  marco(g, r.pantalla);
  for (const l of r.laterales) marco(g, l);

  if (r.tipo === 'club') club(g, r, colores);
  else if (r.tipo === 'teatro') teatro(g, r);
  else estadio(g, r, filo);
  fundir(g);
  return g;
}

/** Un tubo de neón que pasa por esos puntos. */
function neon(puntos: readonly Medidas[], sitio: Trio, color: string): Mesh {
  const curva = new CatmullRomCurve3(puntos.map(([x, y]) => new Vector3(x, y, 0)));
  const m = new Mesh(new TubeGeometry(curva, puntos.length * 8, 0.014, 6), luz(color, 2.4));
  m.position.set(...sitio);
  return m;
}

/** Una onda de sonido, que es lo que cuelga de la pared del club. */
const ONDA: readonly Medidas[] = Array.from({ length: 41 }, (_, i) => {
  const u = i / 40 - 0.5;
  const alto = Math.exp(-((u * 3.6) ** 2)) * 0.36;
  return [u * 1.5, alto * Math.sin(i * 1.571)] as const;
});

/** La barra del fondo: botellas a contraluz. */
function barra(g: Group, z: number) {
  const madera = material(MATERIAL.madera, { brillo: 0.45 });
  g.add(bloque(madera, [7, 1.1, 0.6], [0, 0.55, z - 1.3]));
  g.add(bloque(material(MATERIAL.negro, { brillo: 0.2 }), [7.2, 0.05, 0.75], [0, 1.12, z - 1.3]));
  const vidrio = MATERIAL.botellas.map((c) => material(c, { brillo: 0.15 }));
  const azar = semilla('barra');
  for (const y of [1.5, 2]) {
    const fondo = new Mesh(new PlaneGeometry(6.2, 0.42), luz(MATERIAL.fuego, 0.55));
    fondo.position.set(0, y + 0.24, z - 0.12);
    fondo.rotation.y = Math.PI;
    g.add(fondo, bloque(madera, [6.4, 0.03, 0.26], [0, y, z - 0.25]));
    for (let i = 0; i < 44; i++) {
      const m = vidrio[Math.floor(azar() * vidrio.length)] as MeshStandardMaterial;
      const [h, x] = [0.18 + azar() * 0.1, -3 + i * 0.139 + azar() * 0.04];
      g.add(pieza(G.tronco(0.8, 1), m, [0.034, h, 0.034], [x, y + h / 2 + 0.015, z - 0.25]));
      g.add(pieza(G.tubo(), m, [0.012, 0.09, 0.012], [x, y + h + 0.05, z - 0.25]));
    }
  }
}

function club(g: Group, r: Recinto, colores: readonly string[]) {
  const [, ancho, fondo] = r.tarima;
  const atras = -fondo - 0.05;
  g.add(losa('cemento', [13, 20], MATERIAL.metal, [0, 0, 4.4], TUMBADO, { brillo: 0.6 }));
  g.add(losa('ladrillo', [13, 5.4], MATERIAL.hueso, [0, 2.7, atras], [0, 0, 0]));
  for (const s of [-1, 1]) {
    g.add(
      losa('ladrillo', [19.2, 5.4], MATERIAL.hueso, [s * 6.4, 2.7, 4.5], [0, -s * (Math.PI / 2), 0])
    );
    g.add(hilera(0.36, 3, [s * (ancho / 2 + 0.75), 3.75, 0.35], 1.4));
    g.add(graves(1, 2, [s * (ancho / 2 + 0.85), 0, 0.3]));
    g.add(neon(ONDA, [s * 3.25, 3, atras + 0.06], colores[s > 0 ? 1 : 0] ?? MATERIAL.pantalla));
    // Mesas altas junto a la pared, con su vela, y un aplique encima.
    for (const z of [3.4, 6.6, 9.8]) {
      const tapa = material(MATERIAL.maderaClara, { brillo: 0.4 });
      const pie = material(MATERIAL.metalOscuro, { brillo: 0.4, metal: 0.8 });
      g.add(pieza(G.tubo(), tapa, [0.32, 0.035, 0.32], [s * 5.7, 1.05, z]));
      g.add(pieza(G.tubo(), pie, [0.03, 1.05, 0.03], [s * 5.7, 0.52, z]));
      g.add(pieza(G.tubo(), pie, [0.24, 0.02, 0.24], [s * 5.7, 0.01, z]));
      const vela = new Mesh(G.bola(), luz(MATERIAL.fuego, 1.6));
      vela.scale.set(0.028, 0.045, 0.028);
      vela.position.set(s * 5.7, 1.12, z);
      const bombilla = new Mesh(G.bola(), luz(MATERIAL.linterna, 1.5));
      bombilla.scale.setScalar(0.05);
      bombilla.position.set(s * 6.22, 2.35, z);
      g.add(vela, bombilla);
      g.add(pieza(G.tronco(0.35, 1), pie, [0.13, 0.13, 0.13], [s * 6.22, 2.44, z]));
    }
    // Las tuberías del techo.
    const tubo = material(MATERIAL.metal, { brillo: 0.4, metal: 0.8 });
    g.add(pieza(G.tubo(), tubo, [0.17, 18, 0.17], [s * 3.9, 4.95, 5], [Math.PI / 2, 0, 0]));
    g.add(pieza(G.tubo(), tubo, [0.05, 18, 0.05], [s * 4.5, 5.05, 5], [Math.PI / 2, 0, 0]));
  }
  g.add(pieza(G.caja(), material(MATERIAL.negro), [13, 0.2, 20], [0, 5.42, 4.4]));
  for (let z = -3; z < 14; z += 2.2)
    g.add(bloque(material(MATERIAL.madera), [13, 0.26, 0.2], [0, 5.2, z]));
  g.add(losa('ladrillo', [13, 5.4], MATERIAL.hueso, [0, 2.7, 14], [0, Math.PI, 0]));
  barra(g, 14);
  g.add(baul([0.9, 0.5, 0.55], [-ancho / 2 + 0.5, r.tarima[0], -fondo + 0.4], 0.1));
}

/** Un palco con su frente curvo, su barandilla dorada y sus luces. */
function palco(g: Group, s: number, y: number, z: number, muro: MeshStandardMaterial) {
  const oro = material(MATERIAL.dorado, { brillo: 0.32, metal: 0.75 });
  const frente = new CylinderGeometry(1.75, 1.6, 1, 28, 1, true);
  g.add(pieza(frente, material(MATERIAL.barniz, { brillo: 0.6 }), 1, [s * 11.9, y, z]));
  for (const [dy, radio] of [
    [0.52, 1.8],
    [0.36, 1.77],
    [-0.48, 1.66]
  ] as const)
    g.add(pieza(G.aro(dy === 0.52 ? 0.035 : 0.018), oro, radio, [s * 11.9, y + dy, z], TUMBADO));
  g.add(pieza(G.tubo(), muro, [1.6, 0.06, 1.6], [s * 11.9, y - 0.5, z]));
  for (const dz of [-0.9, 0, 0.9]) {
    const l = new Mesh(G.bola(), luz(MATERIAL.linterna, 1.8));
    l.scale.setScalar(0.06);
    l.position.set(s * (11.9 - Math.sqrt(1.86 ** 2 - dz * dz)), y - 0.02, z + dz);
    g.add(l);
  }
  // La cortinilla del fondo.
  const c = cortina(2.4, 2.4, 8, MATERIAL.telon, { hondo: 0.05 });
  c.position.set(s * 12.05, y + 1.5, z);
  c.rotation.y = -s * (Math.PI / 2);
  g.add(c);
}

function teatro(g: Group, r: Recinto) {
  const [alto, ancho, fondo] = r.tarima;
  g.add(losa('cemento', [25, 34], MATERIAL.telon, [0, 0, 14], TUMBADO));
  const oro = material(MATERIAL.dorado, { brillo: 0.32, metal: 0.75 });
  const muro = material(MATERIAL.madera, { brillo: 0.7 });
  const boca = ancho / 2 + 0.5;
  for (const s of [-1, 1]) {
    // El telón, recogido a su lado con su alzapaño.
    const t = cortina(3.9, 9.2, 13, MATERIAL.telon, { recoge: 0.3, hacia: -s, hondo: 0.15 });
    t.position.set(s * (boca - 1.95), alto + 4.5, -0.42);
    g.add(t);
    const lazo = pieza(G.aro(0.09), oro, [0.5, 0.36, 0.5], [s * (boca - 0.56), alto + 2.68, -0.42]);
    lazo.rotation.set(Math.PI / 2 - 0.25, 0, 0);
    g.add(lazo);
    // Las patas de tela negra que tapan los costados del escenario.
    for (const z of [-2.7, -4.7, -6.4]) {
      const pata = cortina(2.2, 9, 9, MATERIAL.cuero, { hondo: 0.09 });
      pata.position.set(s * (boca - 0.4), alto + 4.4, z);
      g.add(pata);
    }
    // La embocadura: pilastra con su basa, sus molduras y su capitel.
    const px = s * (boca + 0.55);
    g.add(bloque(muro, [6, 13, 0.5], [s * (boca + 4), 6.4, -0.1]));
    g.add(bloque(material(MATERIAL.barniz, { brillo: 0.5 }), [0.8, 9.2, 0.5], [px, 4.9, 0.16]));
    for (const dx of [-0.36, 0.36])
      g.add(bloque(oro, [0.07, 9, 0.08], [px + dx, 4.9, 0.44], [0, 0, 0], 0.03));
    for (let y = 1.2; y < 9; y += 0.62)
      g.add(pieza(G.bola(), oro, [0.13, 0.2, 0.06], [px, y, 0.42]));
    g.add(bloque(oro, [1, 0.32, 0.68], [px, 0.5, 0.2], [0, 0, 0], 0.05));
    g.add(bloque(oro, [1.02, 0.24, 0.7], [px, 9.35, 0.2], [0, 0, 0], 0.08));
    g.add(bloque(oro, [0.9, 0.12, 0.62], [px, 9.12, 0.2], [0, 0, 0], 0.05));
    g.add(hilera(0.32, 8, [s * (boca + 1.9), 8.6, 0.95], 3.6));
    g.add(graves(2, 1, [s * (boca + 1.7), 0, 0.9]));
    g.add(bloque(muro, [0.6, 14, 40], [s * 12.7, 6.8, 18]));
    for (let k = 0; k < 5; k++) for (const y of [4.4, 7.9]) palco(g, s, y, 3.6 + k * 4.1, muro);
  }
  // El bambalinón: tela con ondas y su fleco dorado.
  const caida = cortina(ancho + 1, 1.7, 26, MATERIAL.telon, { hondo: 0.12 });
  caida.position.set(0, 9.1, -0.2);
  g.add(caida, bloque(oro, [ancho + 1, 0.12, 0.3], [0, 8.24, -0.2], [0, 0, 0], 0.04));
  g.add(bloque(muro, [ancho + 13, 4, 0.5], [0, 11.6, -0.1]));
  g.add(bloque(oro, [ancho + 2.3, 0.34, 0.6], [0, 9.68, 0.24], [0, 0, 0], 0.1));
  g.add(bloque(oro, [ancho + 2.3, 0.1, 0.5], [0, 10.1, 0.2], [0, 0, 0], 0.03));
  // El florón del centro.
  g.add(pieza(G.esfera(), oro, [0.95, 0.62, 0.2], [0, 10, 0.34]));
  g.add(pieza(G.aro(0.12), oro, [1.15, 0.8, 0.9], [0, 10, 0.34]));
  const telonFondo = cortina(ancho + 4, 12, 44, MATERIAL.cuero, { hondo: 0.08 });
  telonFondo.position.set(0, 6, -fondo - 0.1);
  g.add(telonFondo);
  g.add(bloque(muro, [26, 0.5, 42], [0, 13.6, 20]));
  arana(g, oro);
  // El anfiteatro del fondo, con su antepecho y sus luces.
  g.add(bloque(muro, [25, 0.5, 9], [0, 5.6, 25.5]));
  g.add(bloque(material(MATERIAL.barniz, { brillo: 0.6 }), [25, 1.05, 0.25], [0, 6, 21]));
  for (const y of [5.5, 6.55]) g.add(bloque(oro, [25, 0.09, 0.36], [0, y, 21], [0, 0, 0], 0.03));
  bombillas(
    g,
    Array.from({ length: 21 }, (_, i) => [-11.5 + i * 1.15, 6, 20.84] as const),
    0.06
  );
  g.add(bloque(muro, [26, 14, 0.4], [0, 6.8, 30]));
}

/** Muchas bombillas iguales, de una sola vez. */
function bombillas(g: Group, sitios: readonly Trio[], radio: number, fuerza = 1.8) {
  const m = new InstancedMesh(G.bola(), luz(MATERIAL.linterna, fuerza), sitios.length);
  const t = new Matrix4();
  sitios.forEach(([x, y, z], i) => {
    m.setMatrixAt(i, t.makeScale(radio, radio, radio).setPosition(x, y, z));
  });
  m.frustumCulled = false;
  g.add(m);
}

/** La gran lámpara de araña de la sala. */
function arana(g: Group, oro: MeshStandardMaterial) {
  const [y, z] = [11, 11];
  const luces: Trio[] = [];
  for (const [radio, dy, n] of [
    [1.7, 0, 20],
    [1.15, 0.55, 14],
    [0.6, 1, 8]
  ] as const) {
    g.add(pieza(G.aro(0.025), oro, radio, [0, y + dy, z], TUMBADO));
    for (let i = 0; i < n; i++) {
      const a = (i / n) * Math.PI * 2;
      luces.push([Math.cos(a) * radio, y + dy + 0.1, z + Math.sin(a) * radio]);
    }
  }
  g.add(pieza(G.tubo(), oro, [0.04, 2.6, 0.04], [0, y + 1.3, z]));
  bombillas(g, luces, 0.055, 2.2);
}

/** Una torre de celosía, de pie. */
function torre(g: Group, alto: number, x: number, z: number, m: MeshStandardMaterial) {
  const t = celosia(alto, 0.34, m);
  t.rotation.z = Math.PI / 2;
  t.position.set(x, alto / 2, z);
  g.add(t);
}

function cielo(g: Group) {
  const noche = new Mesh(
    new SphereGeometry(160, 24, 16),
    new MeshBasicMaterial({ color: MATERIAL.noche, side: BackSide, fog: false })
  );
  const azar = semilla('cielo');
  const p: number[] = [];
  for (let i = 0; i < 700; i++) {
    const a = azar() * Math.PI * 2;
    const h = 0.16 + azar() * 0.84;
    const c = Math.sqrt(1 - h * h);
    p.push(Math.cos(a) * c * 150, h * 150, Math.sin(a) * c * 150);
  }
  const geo = new BufferGeometry();
  geo.setAttribute('position', new Float32BufferAttribute(p, 3));
  const estrellas = new Points(
    geo,
    new PointsMaterial({ color: MATERIAL.estrella, size: 1.5, sizeAttenuation: false, fog: false })
  );
  g.add(noche, estrellas);
}

/** Las gradas: escalones de verdad, con sus pasillos, y arriba los focos del campo. */
function gradas(g: Group) {
  const filas = 26;
  const m = material(MATERIAL.cemento, { brillo: 0.95 });
  const p: number[] = [];
  const [de, a, n] = [-Math.PI * 0.68, Math.PI * 0.68, 72];
  const punto = (r: number, y: number, t: number) => {
    const ang = de + ((a - de) * t) / n;
    return [Math.sin(ang) * r, y, 2 + Math.cos(ang) * r * 0.92] as const;
  };
  const cara = (r0: number, y0: number, r1: number, y1: number) => {
    for (let t = 0; t < n; t++) {
      const [q, w, e, k] = [
        punto(r0, y0, t),
        punto(r1, y1, t),
        punto(r1, y1, t + 1),
        punto(r0, y0, t + 1)
      ];
      p.push(...q, ...w, ...e, ...q, ...e, ...k);
    }
  };
  cara(61, 0, 61, 3.6);
  for (let f = 0; f < filas; f++) {
    const [r, y] = [61 + f * 1.35, 3.6 + f * 0.95];
    cara(r, y, r + 1.35, y);
    cara(r + 1.35, y, r + 1.35, y + 0.95);
  }
  const geo = new BufferGeometry();
  geo.setAttribute('position', new Float32BufferAttribute(p, 3));
  geo.setAttribute('uv', new Float32BufferAttribute(new Float32Array((p.length / 3) * 2), 2));
  geo.computeVertexNormals();
  m.side = BackSide;
  const malla = new Mesh(geo, m);
  m.userData.suelta = true;
  g.add(malla);
  const focos: Trio[] = [];
  for (let i = 0; i < 6; i++) {
    const [x, , z] = punto(97, 0, (i + 0.5) * 12);
    for (let k = 0; k < 24; k++)
      focos.push([x + ((k % 6) - 2.5) * 1.1, 34 + Math.floor(k / 6) * 1.1, z]);
  }
  bombillas(g, focos, 0.34, 1.1);
}

function estadio(g: Group, r: Recinto, filo: MeshBasicMaterial) {
  const [, ancho, fondo] = r.tarima;
  const metal = material(MATERIAL.metal, { brillo: 0.42, metal: 0.85 });
  const negro = material(MATERIAL.negro, { brillo: 0.8 });
  g.add(losa('losetas', [130, 120], MATERIAL.metal, [0, 0, 40], TUMBADO));
  for (const s of [-1, 1]) {
    for (const z of [0.4, -fondo]) torre(g, 15.4, s * (ancho / 2 - 0.2), z, metal);
    // Las columnas de luz de la embocadura.
    for (const dx of [0.62, 0.92]) {
      const t = new Mesh(G.caja(), filo);
      t.scale.set(0.07, 13.4, 0.05);
      t.position.set(s * (ancho / 2 - 0.2 - dx), 8.6, 0.42);
      g.add(t);
    }
    g.add(hilera(0.42, 13, [s * (ancho / 2 + 1.5), 13.6, 1.2], 1.6));
    g.add(hilera(0.36, 9, [s * (ancho / 2 + 3.4), 12.8, 0.4], 2.4));
    g.add(graves(4, 3, [s * (ancho / 2 + 2.3), 0, 1.3]));
    // Las torres de las pantallas laterales.
    for (const dx of [-2.9, 2.9]) torre(g, 12.6, s * 20.2 + dx, -2.9, metal);
    for (const [k, z] of [
      [0, -7.6],
      [1, -9]
    ] as const)
      g.add(baul([1.2, 0.7, 0.7], [s * (ancho / 2 - 1.2 - k * 1.4), r.tarima[0], z], k * 0.3));
  }
  g.add(bloque(negro, [ancho + 1.6, 0.3, fondo + 2], [0, 15.7, -fondo / 2]));
  for (const z of [0.4, -fondo]) {
    const viga = celosia(ancho + 1, 0.34, metal);
    viga.position.set(0, 15.2, z);
    g.add(viga);
  }
  const fondoNegro = cortina(ancho, 14, 60, MATERIAL.cuero, { hondo: 0.1 });
  fondoNegro.position.set(0, 8.4, -fondo - 0.2);
  g.add(fondoNegro);
  valla(g, ancho + 14, r.publico.desde - 0.9, r.pasarela, metal);
  // La torre de sonido, en medio de la pista.
  g.add(bloque(negro, [5, 0.2, 4], [0, 2.4, 39]));
  for (const x of [-2.4, 2.4]) for (const z of [37.1, 40.9]) torre(g, 6, x, z, metal);
  g.add(bloque(negro, [5.6, 0.25, 4.6], [0, 6.1, 39]));
  g.add(bloque(negro, [3.4, 1, 0.8], [0, 3, 38]));
  const mesa = new Mesh(new PlaneGeometry(3.2, 0.36), luz(MATERIAL.pantalla, 0.7));
  mesa.position.set(0, 3.7, 38.2);
  g.add(mesa);
  gradas(g);
  cielo(g);
}

/** La valla de delante: barrotes y su escalón, abierta donde sale la pasarela. */
function valla(g: Group, ancho: number, z: number, hay: number, m: MeshStandardMaterial) {
  const hueco = hay > 0 ? 2.4 : 0;
  const n = Math.round(ancho / 0.12);
  const barras = new InstancedMesh(G.tubo(), m, n);
  const t = new Matrix4();
  let k = 0;
  for (let i = 0; i < n; i++) {
    const x = (i / (n - 1) - 0.5) * ancho;
    if (Math.abs(x) < hueco) continue;
    barras.setMatrixAt(k++, t.makeScale(0.009, 1.05, 0.009).setPosition(x, 0.55, z));
  }
  barras.count = k;
  g.add(barras);
  const largo = ancho / 2 - hueco;
  for (const s of [-1, 1])
    for (const [y, gordo] of [
      [1.1, 0.03],
      [0.1, 0.025]
    ] as const)
      g.add(
        pieza(
          G.tubo(),
          m,
          [gordo, largo, gordo],
          [s * (hueco + largo / 2), y, z],
          [0, 0, Math.PI / 2]
        )
      );
}
