/** El cuerpo de una persona: sus mallas, cosidas a un esqueleto, y los gestos de su cara. */
import {
  BufferAttribute,
  BufferGeometry,
  Group,
  Matrix4,
  type MeshStandardMaterial,
  SkinnedMesh,
  Vector3
} from 'three';

import { Esqueleto } from './esqueleto';
import { metros, type ParteFicha, type Persona } from './recursos';
import { type MaterialesPersona, materialesDe, type Tintes } from './telas';

/** Lo que sabe hacer una cara (`scripts/gente.mjs`). */
export const GESTOS = [
  'a',
  'e',
  'i',
  'o',
  'u',
  'p',
  'f',
  'sonrie',
  'cejas',
  'frunce',
  'cierra',
  'entorna'
] as const;
export type GestoCara = (typeof GESTOS)[number];

const SIN_GIRO = new Matrix4();
/** Las mallas no cambian: dos veces la misma persona las comparte. */
const hechas = new Map<ParteFicha, BufferGeometry>();

function geometria(p: Persona, f: ParteFicha): BufferGeometry {
  const ya = hechas.get(f);
  if (ya) return ya;
  const g = new BufferGeometry();
  const b = p.datos;
  g.setAttribute('position', new BufferAttribute(metros(b, f.pos), 3));
  g.setAttribute('normal', new BufferAttribute(new Int8Array(b, ...f.nor), 4, true));
  g.setAttribute('uv', new BufferAttribute(new Uint16Array(b, ...f.uv), 2, true));
  g.setAttribute('skinIndex', new BufferAttribute(new Uint8Array(b, ...f.huesos), 4));
  g.setAttribute('skinWeight', new BufferAttribute(new Uint8Array(b, ...f.pesos), 4, true));
  g.setIndex(new BufferAttribute(new Uint16Array(b, ...f.ind), 1));
  if (f.gestos) {
    g.morphTargetsRelative = true;
    g.morphAttributes.position = GESTOS.map((n) => {
      const t = new Float32Array(f.pos[1]);
      const e = f.gestos?.[n];
      if (e) {
        const quien = new Uint16Array(b, ...e[0]);
        const cuanto = metros(b, e[1]);
        quien.forEach((i, k) => {
          t.set(cuanto.subarray(k * 3, k * 3 + 3), i * 3);
        });
      }
      return new BufferAttribute(t, 3);
    });
  }
  hechas.set(f, g);
  return g;
}

export class Figura {
  readonly grupo = new Group();
  readonly e: Esqueleto;
  readonly #caras: SkinnedMesh[] = [];
  readonly #materiales: MaterialesPersona;

  constructor(
    readonly persona: Persona,
    tintes: Tintes
  ) {
    this.e = new Esqueleto(persona.sexo);
    this.grupo.add(this.e.raiz);
    this.#materiales = materialesDe(persona, tintes);
    for (const [n, f] of Object.entries(persona.ficha.partes)) {
      const m = this.#materiales[n as keyof MaterialesPersona];
      const s = new SkinnedMesh(geometria(persona, f), m);
      s.name = n;
      s.frustumCulled = false;
      s.castShadow = n !== 'gafas';
      s.receiveShadow = true;
      this.grupo.add(s);
      // Sin esta matriz, Three.js volvería a calcular la postura de reposo.
      s.bind(this.e.skeleton, SIN_GIRO);
      if (f.gestos) this.#caras.push(s);
    }
  }

  gesto(g: GestoCara, cuanto: number) {
    const i = GESTOS.indexOf(g);
    for (const c of this.#caras) if (c.morphTargetInfluences) c.morphTargetInfluences[i] = cuanto;
  }

  /** El centro de los labios, en reposo: lo que más se mueve al decir una «p». */
  boca(): Vector3 {
    const f = this.persona.ficha.partes.cara;
    const [quien, cuanto] = f.gestos?.o ?? [];
    const c = new Vector3();
    if (!quien || !cuanto) return c.set(0, this.e.enReposo('LEye').y - 0.07, 0.1);
    const pos = metros(this.persona.datos, f.pos);
    const d = metros(this.persona.datos, cuanto);
    let total = 0;
    new Uint16Array(this.persona.datos, ...quien).forEach((i, k) => {
      const z = pos[i * 3 + 2] as number;
      // Los dientes y la lengua, no: están dentro.
      const peso = Math.hypot(d[k * 3] ?? 0, d[k * 3 + 1] ?? 0, d[k * 3 + 2] ?? 0) * Math.max(0, z);
      c.x += (pos[i * 3] as number) * peso;
      c.y += (pos[i * 3 + 1] as number) * peso;
      total += peso;
    });
    c.divideScalar(total || 1);
    c.x = 0;
    c.z = this.frente(c.y, 0.02);
    return c;
  }

  #puntos: Float32Array | null = null;
  /** Lo más lejos que llega el cuerpo hacia un lado, entre los puntos que valgan. */
  #tope(
    vale: (x: number, y: number, z: number) => boolean,
    mide: (y: number, z: number) => number
  ) {
    if (!this.#puntos) {
      const { cara, cuerpo } = this.persona.ficha.partes;
      const a = [cara, cuerpo].map((f) => metros(this.persona.datos, f.pos));
      this.#puntos = new Float32Array((a[0]?.length ?? 0) + (a[1]?.length ?? 0));
      this.#puntos.set(a[0] ?? []);
      this.#puntos.set(a[1] ?? [], a[0]?.length ?? 0);
    }
    const p = this.#puntos;
    let m = Number.NEGATIVE_INFINITY;
    for (let i = 0; i < p.length; i += 3) {
      const [x, y, z] = [p[i] as number, p[i + 1] as number, p[i + 2] as number];
      if (vale(x, y, z)) m = Math.max(m, mide(y, z));
    }
    return Number.isFinite(m) ? m : 0.1;
  }

  /** Hasta dónde llega por delante a esa altura. */
  frente(y: number, ancho = 0.05): number {
    return this.#tope(
      (x, b) => Math.abs(x) < ancho && Math.abs(b - y) < 0.03,
      (_, z) => z
    );
  }

  /** Medio ancho del tronco a esa altura, sin los brazos. */
  ancho(y: number): number {
    const p = this.persona.ficha.partes.cuerpo;
    const pos = metros(this.persona.datos, p.pos);
    let m = 0.1;
    for (let i = 0; i < pos.length; i += 3) {
      const x = Math.abs(pos[i] as number);
      if (x < 0.27 && Math.abs((pos[i + 1] as number) - y) < 0.05) m = Math.max(m, x);
    }
    return m;
  }

  espalda(y: number): number {
    return -this.#tope(
      (x, b) => Math.abs(x) < 0.12 && Math.abs(b - y) < 0.04,
      (_, z) => -z
    );
  }

  /** La altura del hombro a esa distancia del cuello. */
  techo(x: number): number {
    return this.#tope(
      (a) => Math.abs(a - x) < 0.02,
      (y) => (y < 1.55 ? y : 0)
    );
  }

  /** Las mallas y las texturas son de todos; lo suyo son los materiales y el esqueleto. */
  soltar() {
    this.e.skeleton.dispose();
    for (const m of Object.values(this.#materiales) as MeshStandardMaterial[]) m.dispose();
    this.grupo.clear();
  }
}

/** Devuelve la memoria de la tarjeta; quien siga en escena la vuelve a pedir solo. */
export function soltarMallas() {
  for (const g of hechas.values()) g.dispose();
  hechas.clear();
}
