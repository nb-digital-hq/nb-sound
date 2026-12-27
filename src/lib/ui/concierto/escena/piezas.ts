/** Geometrías y materiales que se repiten: se crean una vez y se comparten. */
import {
  BoxGeometry,
  type BufferGeometry,
  CapsuleGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  Float32BufferAttribute,
  Group,
  InstancedMesh,
  Matrix4,
  Mesh,
  MeshStandardMaterial,
  type Object3D,
  SkinnedMesh,
  SphereGeometry,
  TorusGeometry
} from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const geometrias = new Map<string, BufferGeometry>();

function una(clave: string, crear: () => BufferGeometry): BufferGeometry {
  let g = geometrias.get(clave);
  if (!g) {
    g = crear();
    geometrias.set(clave, g);
  }
  return g;
}

/** Se llama al soltar la última escena: la memoria de la tarjeta vuelve. */
export function soltarPiezas() {
  for (const g of geometrias.values()) g.dispose();
  geometrias.clear();
}

export const G = {
  esfera: () => una('esfera', () => new SphereGeometry(1, 24, 18)),
  bola: () => una('bola', () => new SphereGeometry(1, 10, 8)),
  casco: (corte: number) =>
    una(`casco${corte}`, () => new SphereGeometry(1, 24, 14, 0, Math.PI * 2, 0, corte)),
  tubo: () => una('tubo', () => new CylinderGeometry(1, 1, 1, 28)),
  cono: () => una('cono', () => new ConeGeometry(1, 1, 14)),
  caja: () => una('caja', () => new BoxGeometry(1, 1, 1)),
  tronco: (arriba: number, abajo: number) =>
    una(`tronco${arriba}/${abajo}`, () => new CylinderGeometry(arriba, abajo, 1, 30)),
  capsula: (r: number, l: number) =>
    una(`capsula${r}/${l}`, () => new CapsuleGeometry(r, l, 5, 12)),
  aro: (grosor: number) => una(`aro${grosor}`, () => new TorusGeometry(1, grosor, 8, 40))
};

export function material(color: string, opciones: { brillo?: number; metal?: number } = {}) {
  return new MeshStandardMaterial({
    color: new Color(color),
    roughness: opciones.brillo ?? 0.72,
    metalness: opciones.metal ?? 0
  });
}

type Trio = readonly [number, number, number];

export function pieza(
  geometria: BufferGeometry,
  mat: MeshStandardMaterial,
  escala: Trio | number,
  sitio: Trio = [0, 0, 0],
  giro: Trio = [0, 0, 0]
): Mesh {
  const m = new Mesh(geometria, mat);
  if (typeof escala === 'number') m.scale.setScalar(escala);
  else m.scale.set(...escala);
  m.position.set(...sitio);
  m.rotation.set(...giro);
  return m;
}

export function grupo(...hijos: Object3D[]): Group {
  const g = new Group();
  if (hijos.length > 0) g.add(...hijos);
  return g;
}

/** Suelta los materiales y las geometrías propias de un árbol. Los cuerpos son compartidos. */
export function soltarArbol(raiz: Object3D) {
  const comunes = new Set(geometrias.values());
  raiz.traverse((o) => {
    if (!(o instanceof Mesh) || o instanceof SkinnedMesh) return;
    if (!comunes.has(o.geometry)) o.geometry.dispose();
    for (const m of Array.isArray(o.material) ? o.material : [o.material]) m.dispose();
  });
}

const seFunde = (m: unknown): m is MeshStandardMaterial =>
  m instanceof MeshStandardMaterial && !m.map && !m.userData.suelta;

/** La geometría de una pieza, ya colocada y con su color en cada punto. */
function aplanar(o: Mesh, m: MeshStandardMaterial, inversa: Matrix4): BufferGeometry {
  const g = o.geometry.clone().applyMatrix4(new Matrix4().multiplyMatrices(inversa, o.matrixWorld));
  const n = g.getAttribute('position').count;
  const c = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) m.color.toArray(c, i * 3);
  g.setAttribute('color', new Float32BufferAttribute(c, 3));
  // Las extruidas no llevan índice y las demás sí: se igualan.
  return g.index ? g.toNonIndexed() : g;
}

/**
 * Junta en una sola malla por acabado todo lo que no se mueve por su cuenta: cada
 * malla es una orden a la tarjeta, y un músico tiene más de cincuenta piezas. El
 * color pasa a ir en cada punto.
 */
export function fundir(raiz: Object3D, sueltas: readonly Object3D[] = []) {
  raiz.updateMatrixWorld(true);
  const inversa = new Matrix4().copy(raiz.matrixWorld).invert();
  const aparte = new Set(sueltas);
  const montones = new Map<string, { m: MeshStandardMaterial; g: BufferGeometry[]; de: Mesh[] }>();
  const visitar = (o: Object3D) => {
    if (aparte.has(o)) return;
    if (o instanceof Mesh && !(o instanceof InstancedMesh)) {
      const m = o.material;
      if (seFunde(m)) {
        const clave = `${m.roughness}/${m.metalness}/${m.side}`;
        const g = aplanar(o, m, inversa);
        const lista = montones.get(clave) ?? { m, g: [], de: [] };
        lista.g.push(g);
        lista.de.push(o);
        montones.set(clave, lista);
      }
    }
    for (const h of o.children) visitar(h);
  };
  visitar(raiz);
  for (const { m, g, de } of montones.values()) {
    const una = mergeGeometries(g);
    for (const x of g) x.dispose();
    for (const o of de) o.removeFromParent();
    const mat = new MeshStandardMaterial({
      vertexColors: true,
      roughness: m.roughness,
      metalness: m.metalness,
      side: m.side
    });
    raiz.add(new Mesh(una, mat));
  }
}
