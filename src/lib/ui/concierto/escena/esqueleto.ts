/**
 * El esqueleto de una persona: toma la postura de un movimiento capturado y, encima,
 * lleva las manos y los pies a donde haga falta. Mira hacia +z y su derecha es -x.
 * Los giros que se piden aquí se cuentan siempre desde la postura de reposo.
 */
import { Bone, Matrix4, Quaternion, Skeleton, Vector3 } from 'three';

import { huesosDelBaile } from './baile';
import { datos, type HuesoFicha, type Sexo } from './recursos';

export type Lado = 'R' | 'L';

const v = (x = 0, y = 0, z = 0) => new Vector3(x, y, z);

const m4 = new Matrix4();
const [ex, ey, ez] = [v(), v(), v()];
/** El giro que lleva los ejes a mirar por `dir`, con `lado` hacia ese lado. */
export function mirar(dir: Vector3, lado: Vector3, q: Quaternion): Quaternion {
  ey.copy(dir).normalize();
  ez.copy(lado).addScaledVector(ey, -lado.dot(ey));
  if (ez.lengthSq() < 1e-8) ez.set(ey.z, ey.x, ey.y).addScaledVector(ey, -ez.dot(ey));
  ez.normalize();
  ex.crossVectors(ey, ez);
  return q.setFromRotationMatrix(m4.makeBasis(ex, ey, ez));
}

const [q1, q2, q3] = [new Quaternion(), new Quaternion(), new Quaternion()];
const [dir, lado, codo, fin, hasta] = [v(), v(), v(), v(), v()];

/** Una mano en reposo: hacia dónde van los dedos, la palma y el pulgar. */
interface Mano {
  dedos: Vector3;
  palma: Vector3;
  pulgar: Vector3;
  /** El centro del puño, desde la muñeca. */
  hueco: Vector3;
}

export class Esqueleto {
  readonly #fichas: readonly HuesoFicha[];
  readonly #indices: Map<string, number>;
  readonly huesos: Bone[];
  readonly raiz: Bone;
  readonly skeleton: Skeleton;
  readonly manos: Record<Lado, Mano>;
  readonly reposo: Vector3[];
  /** El giro de cada hueso en reposo, y su inverso. */
  readonly #r: Quaternion[];
  readonly #ri: Quaternion[];
  /** Dónde está cada uno visto desde su padre. */
  readonly #desde: Vector3[];
  /** Giro (desde el reposo) y sitio de cada hueso respecto a la persona. */
  readonly #g: Quaternion[];
  readonly #p: Vector3[];
  readonly #bailan = huesosDelBaile();

  constructor(sexo: Sexo) {
    const f = datos().huesos[sexo];
    this.#fichas = f;
    this.#indices = new Map(f.map((h, i) => [h.n, i]));
    this.reposo = f.map((h) => v(...h.sitio));
    this.#r = f.map((h) => new Quaternion(...h.giro).normalize());
    this.#ri = this.#r.map((q) => q.clone().invert());
    this.#desde = f.map((h, i) => {
      const p = (this.reposo[i] as Vector3).clone();
      if (h.padre < 0) return p;
      return p
        .sub(this.reposo[h.padre] as Vector3)
        .applyQuaternion(this.#ri[h.padre] as Quaternion);
    });
    this.#g = f.map(() => new Quaternion());
    this.#p = this.reposo.map((p) => p.clone());
    this.huesos = f.map((h) => {
      const b = new Bone();
      b.name = h.n;
      return b;
    });
    f.forEach((h, i) => {
      const b = this.huesos[i] as Bone;
      b.position.copy(this.#desde[i] as Vector3);
      if (h.padre >= 0) this.huesos[h.padre]?.add(b);
    });
    this.raiz = this.huesos[0] as Bone;
    const uno = v(1, 1, 1);
    this.skeleton = new Skeleton(
      this.huesos,
      f.map((_, i) =>
        new Matrix4().compose(this.reposo[i] as Vector3, this.#r[i] as Quaternion, uno).invert()
      )
    );
    this.manos = { R: this.#mano('R'), L: this.#mano('L') };
    for (let i = 0; i < f.length; i++) this.#girar(i, new Quaternion());
  }

  indice(nombre: string): number {
    const i = this.#indices.get(nombre);
    if (i === undefined) throw new Error(`no hay hueso ${nombre}`);
    return i;
  }

  hueso(nombre: string): Bone {
    return this.huesos[this.indice(nombre)] as Bone;
  }

  enReposo(nombre: string): Vector3 {
    return this.reposo[this.indice(nombre)] as Vector3;
  }

  /** Dónde está ahora un hueso, respecto a la persona. */
  sitio(nombre: string): Vector3 {
    return this.#p[this.indice(nombre)] as Vector3;
  }

  /** Cuánto ha girado desde el reposo, respecto a la persona. */
  giro(nombre: string): Quaternion {
    return this.#g[this.indice(nombre)] as Quaternion;
  }

  /** Lleva a la postura actual un punto que en reposo estaba en `p`, pegado a `nombre`. */
  pegado(nombre: string, p: Vector3, destino: Vector3): Vector3 {
    return destino
      .copy(p)
      .sub(this.enReposo(nombre))
      .applyQuaternion(this.giro(nombre))
      .add(this.sitio(nombre));
  }

  /** Cuelga algo de un hueso, en el sitio y con el giro que se le dé en reposo. */
  colgar(nombre: string, que: { position: Vector3; quaternion: Quaternion }) {
    const i = this.indice(nombre);
    const inv = this.#ri[i] as Quaternion;
    que.position.sub(this.reposo[i] as Vector3).applyQuaternion(inv);
    que.quaternion.premultiply(inv);
  }

  #mano(l: Lado): Mano {
    const p = (n: string) => this.enReposo(`${l} ${n}`);
    const dedos = p('Finger2').clone().sub(p('Hand')).normalize();
    // Del índice al meñique: la palma queda a un lado o a otro según la mano.
    const cruza = p('Finger4').clone().sub(p('Finger1'));
    const palma = v().crossVectors(dedos, cruza).normalize();
    if (l === 'L') palma.negate();
    const pulgar = cruza.negate();
    pulgar.addScaledVector(dedos, -pulgar.dot(dedos));
    pulgar.addScaledVector(palma, -pulgar.dot(palma)).normalize();
    const hueco = p('Finger2').clone().sub(p('Hand')).multiplyScalar(0.98);
    hueco.addScaledVector(palma, 0.032);
    return { dedos, palma, pulgar, hueco };
  }

  /** Recalcula dónde queda un hueso a partir de su padre. */
  #sentar(i: number) {
    const padre = this.#fichas[i]?.padre ?? -1;
    const b = this.huesos[i] as Bone;
    const p = this.#p[i] as Vector3;
    if (padre < 0) {
      p.copy(b.position);
      return;
    }
    q3.copy(this.#g[padre] as Quaternion).multiply(this.#r[padre] as Quaternion);
    p.copy(this.#desde[i] as Vector3)
      .applyQuaternion(q3)
      .add(this.#p[padre] as Vector3);
  }

  /** Deja un hueso girado así desde el reposo, respecto a la persona. */
  #girar(i: number, q: Quaternion) {
    this.#sentar(i);
    const b = this.huesos[i] as Bone;
    const padre = this.#fichas[i]?.padre ?? -1;
    (this.#g[i] as Quaternion).copy(q);
    b.quaternion.copy(q).multiply(this.#r[i] as Quaternion);
    if (padre >= 0)
      b.quaternion.premultiply(
        q3
          .copy(this.#g[padre] as Quaternion)
          .multiply(this.#r[padre] as Quaternion)
          .invert()
      );
  }

  orientar(nombre: string, q: Quaternion) {
    this.#girar(this.indice(nombre), q);
  }

  /** Suma un giro (en los ejes de la persona) a un hueso ya colocado. */
  torcer(nombre: string, q: Quaternion) {
    const i = this.indice(nombre);
    this.#girar(i, q2.copy(q).multiply(this.#g[i] as Quaternion));
  }

  /** Vuelve a colocar lo que cuelga de un hueso que se ha tocado a mano. */
  arrastrar(nombres: readonly string[]) {
    for (const n of nombres) {
      const i = this.indice(n);
      const b = this.huesos[i] as Bone;
      const padre = this.#fichas[i]?.padre ?? -1;
      this.#sentar(i);
      (this.#g[i] as Quaternion)
        .copy(this.#g[padre] as Quaternion)
        .multiply(this.#r[padre] as Quaternion)
        .multiply(b.quaternion)
        .multiply(this.#ri[i] as Quaternion);
    }
  }

  /** Toma una postura de `baile.ts`. */
  posar(o: Float32Array) {
    const n = this.#bailan.length;
    this.raiz.position.set(o[n * 4] ?? 0, o[n * 4 + 1] ?? 0, o[n * 4 + 2] ?? 0);
    this.#bailan.forEach((i, k) => {
      const b = this.huesos[i] as Bone;
      b.quaternion.fromArray(o, k * 4);
      const padre = this.#fichas[i]?.padre ?? -1;
      this.#sentar(i);
      const g = this.#g[i] as Quaternion;
      if (padre < 0) g.copy(b.quaternion);
      else
        g.copy(this.#g[padre] as Quaternion)
          .multiply(this.#r[padre] as Quaternion)
          .multiply(b.quaternion);
      g.multiply(this.#ri[i] as Quaternion);
    });
  }

  /** Gira un tramo para que apunte por `hacia`, doblando hacia `dobla`. */
  #tramo(nombre: string, sigue: string, hacia: Vector3, dobla: Vector3, enReposo: Vector3) {
    dir.copy(this.enReposo(sigue)).sub(this.enReposo(nombre));
    mirar(dir, enReposo, q1).invert();
    this.orientar(nombre, mirar(hacia, dobla, q2).multiply(q1).clone());
  }

  /**
   * Lleva la punta de un brazo o una pierna a `destino`, con el codo o la rodilla
   * hacia `dobla`. Si no llega, se estira hacia allí sin despegarse.
   */
  llegar(partes: readonly [string, string, string], destino: Vector3, dobla: Vector3) {
    const [a, b, c] = partes;
    const reposo = a.endsWith('UpperArm') ? ATRAS : ADELANTE;
    this.#sentar(this.indice(a));
    const origen = this.sitio(a);
    const l1 = this.enReposo(a).distanceTo(this.enReposo(b));
    const l2 = this.enReposo(b).distanceTo(this.enReposo(c));
    fin.subVectors(destino, origen);
    const d = Math.min(Math.max(fin.length(), Math.abs(l1 - l2) + 0.02), (l1 + l2) * 0.995);
    fin.normalize();
    const x = (d * d + l1 * l1 - l2 * l2) / (2 * d);
    const h = Math.sqrt(Math.max(0, l1 * l1 - x * x));
    lado.copy(dobla).addScaledVector(fin, -dobla.dot(fin));
    if (lado.lengthSq() < 1e-6) lado.copy(reposo);
    lado.normalize();
    codo.copy(fin).multiplyScalar(x).addScaledVector(lado, h);
    hasta.copy(fin).multiplyScalar(d).sub(codo);
    this.#tramo(a, b, codo, lado, reposo);
    this.#tramo(b, c, hasta, lado, reposo);
    this.#sentar(this.indice(c));
  }

  /**
   * Orienta una mano: `dedos` y `palma` dicen hacia dónde. Parte del giro la hace
   * el antebrazo, como en un brazo de verdad; si no, la muñeca se estrangula.
   */
  ponerMano(l: Lado, dedos: Vector3, palma: Vector3) {
    const m = this.manos[l];
    mirar(m.dedos, m.palma, q1).invert();
    const mano = mirar(dedos, palma, q2).multiply(q1).clone();
    const nombre = `${l} Forearm`;
    const suelto = this.giro(nombre).clone().invert().multiply(mano);
    dir
      .copy(this.enReposo(`${l} Hand`))
      .sub(this.enReposo(nombre))
      .normalize();
    const s = suelto.x * dir.x + suelto.y * dir.y + suelto.z * dir.z;
    const torsion = q1.set(dir.x * s, dir.y * s, dir.z * s, suelto.w);
    if (torsion.lengthSq() < 1e-6) torsion.identity();
    torsion.normalize();
    if (torsion.w < 0) torsion.set(-torsion.x, -torsion.y, -torsion.z, -torsion.w);
    const medio = new Quaternion().slerp(torsion, 0.6);
    this.orientar(nombre, this.giro(nombre).clone().multiply(medio));
    this.orientar(`${l} Hand`, mano);
  }

  /** El giro con el que una mano mira hacia ahí. */
  girarMano(l: Lado, dedos: Vector3, palma: Vector3, q: Quaternion): Quaternion {
    const m = this.manos[l];
    mirar(m.dedos, m.palma, q1).invert();
    return mirar(dedos, palma, q).multiply(q1);
  }

  /** Dobla un hueso desde su reposo, sin contar lo que gire su padre. */
  flexionar(nombre: string, q: Quaternion) {
    const i = this.indice(nombre);
    const padre = this.#fichas[i]?.padre ?? 0;
    (this.huesos[i] as Bone).quaternion
      .copy(q)
      .multiply(this.#r[i] as Quaternion)
      .premultiply(this.#ri[padre] as Quaternion);
  }

  /** Cierra los dedos, de 0 (estirados) a 1 (puño). */
  cerrar(l: Lado, cuanto: number, pulgar = cuanto) {
    const m = this.manos[l];
    const eje = ex.crossVectors(m.dedos, m.palma).normalize().clone();
    const doblar = (nombre: string, alrededor: Vector3, k: number) =>
      this.flexionar(`${l} ${nombre}`, q2.setFromAxisAngle(alrededor, k));
    for (let d = 1; d <= 4; d++) {
      // El índice se cierra algo menos que el meñique.
      const k = cuanto * (0.9 + d * 0.035);
      doblar(`Finger${d}`, eje, k * 1.2);
      doblar(`Finger${d}1`, eje, k * 1.55);
      doblar(`Finger${d}2`, eje, k * 0.85);
    }
    const cruza = ez.crossVectors(m.palma, m.pulgar).normalize().clone();
    doblar('Finger0', cruza, -pulgar * 0.35);
    doblar('Finger01', eje, pulgar * 0.5);
    doblar('Finger02', eje, pulgar * 0.7);
  }
}

const ADELANTE = v(0, 0, 1);
const ATRAS = v(0, 0, -1);
