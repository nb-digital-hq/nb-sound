/**
 * Las luces: focos que se mueven con la música, láseres en los momentos fuertes y
 * un destello con el bombo. Los haces son conos pintados; solo unos pocos focos
 * iluminan de verdad, para que un portátil vaya suelto.
 */
import {
  AdditiveBlending,
  AmbientLight,
  Color,
  ConeGeometry,
  DoubleSide,
  Group,
  HemisphereLight,
  Mesh,
  MeshBasicMaterial,
  type Object3D,
  PointLight,
  ShaderMaterial,
  SpotLight,
  Vector3
} from 'three';

import { MATERIAL } from '../colores';
import { type Cuadro, deFiesta, empuje } from '../cuadro';
import { bloque } from './instrumentos';
import { fundir, G, grupo, material, pieza } from './piezas';
import type { Recinto } from './recintos';
import { CONTORNO } from './telas';

const VERTICE = /* glsl */ `
varying float vLargo; varying vec3 vNormal2; varying vec3 vVista;
void main() {
  vLargo = -position.y;
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  vNormal2 = normalize(normalMatrix * normal);
  vVista = normalize(-mv.xyz);
  gl_Position = projectionMatrix * mv;
}`;
const FRAGMENTO = /* glsl */ `
uniform vec3 uColor; uniform float uFuerza;
varying float vLargo; varying vec3 vNormal2; varying vec3 vVista;
void main() {
  float borde = pow(abs(dot(vNormal2, vVista)), 2.2);
  float cae = pow(1.0 - clamp(vLargo, 0.0, 1.0), 1.6);
  gl_FragColor = vec4(uColor * uFuerza * borde * cae, 1.0);
}`;

function haz(): ShaderMaterial {
  return new ShaderMaterial({
    uniforms: { uColor: { value: new Color() }, uFuerza: { value: 0 } },
    vertexShader: VERTICE,
    fragmentShader: FRAGMENTO,
    transparent: true,
    blending: AdditiveBlending,
    depthWrite: false,
    side: DoubleSide,
    // De dos caras y transparente, Three lo pintaría dos veces.
    forceSinglePass: true
  });
}

interface Movil {
  cabeza: Object3D;
  haz: ShaderMaterial;
  lente: MeshBasicMaterial;
  fila: number;
  /** De -1 a 1, su sitio en el puente. */
  u: number;
  mira: Vector3;
}

/** Cómo están las luces en este fotograma. */
interface Ritmo {
  fuerte: number;
  vida: number;
  golpe: number;
  /** Cuenta los cambios de color. */
  cambio: number;
  /** Uno de los cuatro movimientos de los focos. */
  figura: number;
  t: number;
}

/** Cuánta luz hay, de 0 a 1. */
function vida(c: Cuadro): number {
  if (!c.toca) return c.fase === 'final' ? 0.5 : 0.1;
  return c.balada ? 0.4 : 0.35 + 0.65 * c.energia;
}

const ABAJO = new Vector3(0, -1, 0);
const ARRIBA = new Vector3(0, 1, 0);
const v = new Vector3();
const color = new Color();

export class Luces {
  readonly grupo = new Group();
  #moviles: Movil[] = [];
  #laseres: { malla: Mesh; mat: MeshBasicMaterial; u: number }[] = [];
  #frente: SpotLight;
  /** Lo que hay del foco al centro del escenario. */
  #tiro: number;
  #lados: SpotLight[] = [];
  #contra: PointLight;
  #ambiente: AmbientLight;
  #cielo: HemisphereLight;
  #colores: Color[] = [];
  #r: Recinto;
  /** Quien canta, para seguirle. */
  readonly seguido = new Vector3();
  /** Sin destellos: lo pide el sistema o la persona. */
  calma = false;

  constructor(r: Recinto, colores: readonly string[]) {
    this.#r = r;
    this.pintar(colores);
    const [alto, ancho, fondo] = r.tarima;
    const geo = new ConeGeometry(1, 1, 20, 1, true);
    geo.translate(0, -0.5, 0);
    const carcasa = material(MATERIAL.negro, { brillo: 0.4 });
    const aluminio = material(MATERIAL.metal, { brillo: 0.3, metal: 0.9 });
    const soportes = grupo();
    r.puentes.forEach((p, fila) => {
      for (let i = 0; i < p.focos; i++) {
        const u = p.focos > 1 ? (i / (p.focos - 1)) * 2 - 1 : 0;
        const m = haz();
        const cono = new Mesh(geo, m);
        const largo = p.y * 1.5;
        cono.scale.set(largo * 0.085, largo, largo * 0.085);
        cono.position.y = -0.18;
        cono.frustumCulled = false;
        const lente = new MeshBasicMaterial();
        const cristal = new Mesh(G.bola(), lente);
        cristal.scale.set(0.105, 0.035, 0.105);
        cristal.position.y = -0.19;
        const cuerpo = grupo(
          pieza(G.tronco(0.86, 1), carcasa, [0.13, 0.2, 0.13], [0, -0.09, 0]),
          pieza(G.esfera(), carcasa, [0.125, 0.15, 0.125], [0, 0.02, 0]),
          pieza(G.aro(0.09), aluminio, 0.122, [0, -0.19, 0], [Math.PI / 2, 0, 0])
        );
        fundir(cuerpo);
        const cabeza = grupo(cono, cristal, cuerpo);
        cabeza.position.set((u * p.ancho) / 2.15, p.y - 0.62, p.z);
        this.grupo.add(cabeza);
        // La base cuelga del puente y sus dos brazos sujetan la cabeza.
        const [x, y, z] = cabeza.position.toArray();
        soportes.add(
          bloque(carcasa, [0.3, 0.12, 0.2], [x, y + 0.35, z], [0, 0, 0], 0.02),
          bloque(carcasa, [0.045, 0.36, 0.09], [x - 0.16, y + 0.12, z], [0, 0, 0], 0.015),
          bloque(carcasa, [0.045, 0.36, 0.09], [x + 0.16, y + 0.12, z], [0, 0, 0], 0.015)
        );
        this.#moviles.push({ cabeza, haz: m, lente, fila, u, mira: new Vector3(0, -1, 0) });
      }
    });
    fundir(soportes);
    this.grupo.add(soportes);
    for (let i = 0; i < (r.tipo === 'club' ? 6 : 12); i++) {
      const mat = new MeshBasicMaterial({
        transparent: true,
        blending: AdditiveBlending,
        depthWrite: false,
        fog: false
      });
      const malla = new Mesh(G.tubo(), mat);
      malla.visible = false;
      this.grupo.add(malla);
      this.#laseres.push({ malla, mat, u: i });
    }
    const foco = (x: number, y: number, z: number, fuerza: number, angulo: number) => {
      const s = new SpotLight(MATERIAL.foco, fuerza, 0, angulo, 0.55, 1.4);
      s.position.set(x, y, z);
      s.target.position.set(0, alto + 1, -fondo * 0.4);
      this.grupo.add(s, s.target);
      return s;
    };
    const lejos = r.lejos * 0.42;
    this.#frente = foco(0, alto + lejos * 0.8, lejos, 0, 0.16);
    this.#tiro = this.#frente.position.distanceTo(this.#frente.target.position);
    this.#lados = [-1, 1].map((s) =>
      foco(s * ancho * 0.6, alto + lejos * 0.75, lejos * 0.7, 0, 0.75)
    );
    // Una sola luz da sombra, para toda la banda.
    const [sombra] = this.#lados;
    if (sombra) {
      sombra.castShadow = true;
      sombra.shadow.mapSize.set(2048, 2048);
      sombra.shadow.camera.near = lejos * 0.4;
      sombra.shadow.camera.far = lejos * 2.4 + fondo;
      sombra.shadow.bias = -0.0004;
      sombra.shadow.normalBias = 0.02;
      sombra.shadow.radius = 3;
    }
    this.#contra = new PointLight(MATERIAL.foco, 0, 0, 1.3);
    this.#contra.position.set(0, alto + 3.4, -fondo + 0.8);
    this.#ambiente = new AmbientLight(MATERIAL.foco, 0.2);
    this.#cielo = new HemisphereLight(MATERIAL.estrella, MATERIAL.negro, 0.3);
    this.grupo.add(this.#contra, this.#ambiente, this.#cielo);
  }

  pintar(colores: readonly string[]) {
    this.#colores = [0, 1, 2].map((i) => new Color(colores[i] ?? MATERIAL.foco));
  }

  color(i: number): Color {
    return this.#colores[((i % 3) + 3) % 3] as Color;
  }

  mover(c: Cuadro) {
    const cambio = c.indiceMomento + (c.momento === 'coro' ? c.compas >> 1 : 0);
    const r: Ritmo = {
      fuerte: empuje(c, 0.8, 0.42),
      vida: vida(c),
      golpe: this.calma ? 0.3 : c.bombo,
      cambio,
      figura: c.toca ? Math.abs(cambio * 7 + 3) % 4 : 0,
      t: c.reloj * (c.balada ? 0.35 : 0.5 + 0.6 * c.energia)
    };
    for (const m of this.#moviles) this.#mover(m, c, r);
    this.#laser(c, r);
    this.#fijas(c, r);
  }

  /** Deja en `v` el punto del recinto al que mira un foco móvil. */
  #apuntar(m: Movil, { figura, t }: Ritmo) {
    const { tarima, lejos } = this.#r;
    const [alto, ancho, fondo] = tarima;
    const fase = m.u * 1.6 + m.fila;
    if (figura === 0) return v.set(m.u * ancho * 0.35, alto, -fondo * 0.35);
    if (figura === 1) {
      return v.set(
        m.u * ancho * 0.7 + Math.sin(t + fase) * ancho * 0.3,
        0,
        lejos * (0.25 + 0.2 * Math.sin(t * 0.7 + fase))
      );
    }
    if (figura === 2) {
      const lado = m.fila % 2 ? -1 : 1;
      return v.set(-m.u * ancho * 0.8 + Math.sin(t) * 2 * lado, 0, lejos * 0.3);
    }
    return v.set(
      Math.sin(t * 1.3 + fase * 2) * ancho * 0.6,
      m.cabeza.position.y * 0.7,
      lejos * 0.6 * (0.6 + 0.4 * Math.cos(t + fase))
    );
  }

  #mover(m: Movil, c: Cuadro, r: Ritmo) {
    this.#apuntar(m, r).sub(m.cabeza.position).normalize();
    m.mira.lerp(v, 1 - Math.exp(-c.dt * 5)).normalize();
    m.cabeza.quaternion.setFromUnitVectors(ABAJO, m.mira);
    const leToca = (c.numeroPulso + Math.round((m.u + 1) * 4) + m.fila) % 3 === 0;
    const turno = leToca ? 1 : 0.45;
    const f = r.vida * r.fuerte * (0.45 + 0.55 * r.golpe) * (deFiesta(c) ? turno : 0.8);
    const tinte = this.color(m.fila + r.cambio + (r.figura === 2 && m.u > 0 ? 1 : 0));
    (m.haz.uniforms.uColor as { value: Color }).value.copy(tinte);
    (m.haz.uniforms.uFuerza as { value: number }).value =
      f * (this.#r.tipo === 'club' ? 0.6 : 0.85);
    m.lente.color.copy(tinte).multiplyScalar(0.25 + 1.6 * f);
  }

  /** Láseres: solo en lo más alto de la canción. */
  #laser(c: Cuadro, { golpe }: Ritmo) {
    const { tarima, lejos } = this.#r;
    const [alto, ancho, fondo] = tarima;
    const hay = deFiesta(c) && !this.calma && c.climax;
    const mitad = this.#laseres.length / 2;
    for (const l of this.#laseres) {
      l.malla.visible = hay;
      if (!hay) continue;
      const s = l.u < mitad ? -1 : 1;
      const k = l.u % mitad;
      const largo = lejos * 1.1;
      const abre = Math.sin(c.reloj * 1.4 + k * 0.28) * 0.35;
      v.set(
        -s * (0.05 + k * 0.16) + abre * 0.5,
        0.24 + k * 0.05 + 0.08 * Math.sin(c.reloj * 2.1 + k * 0.5),
        1
      ).normalize();
      l.malla.quaternion.setFromUnitVectors(ARRIBA, v);
      l.malla.scale.set(0.009, largo, 0.009);
      l.malla.position
        .set(s * ancho * 0.42, alto + 2.2, -fondo * 0.7)
        .addScaledVector(v, largo / 2);
      l.mat.color.copy(this.color(k)).multiplyScalar(0.55 + 0.7 * golpe);
    }
  }

  /** El foco que sigue a quien canta, los de los lados, el contraluz y el ambiente. */
  #fijas(c: Cuadro, { vida, fuerte, golpe, cambio }: Ritmo) {
    const escala = r2(this.#r);
    const sigue = c.toca || c.fase === 'final' || c.fase === 'entre';
    this.#frente.target.position.lerp(this.seguido, 1 - Math.exp(-c.dt * 4));
    // Por la pasarela se acerca al foco: se baja para que la cara no se queme.
    const cerca =
      (this.#frente.position.distanceTo(this.#frente.target.position) / this.#tiro) ** 2;
    this.#frente.intensity = escala * Math.min(1, cerca) * (sigue ? (c.balada ? 18 : 10) : 1.2);
    this.#lados.forEach((s, i) => {
      s.color.copy(color.copy(this.color(i + cambio)).lerp(FOCO, 0.6));
      // La primera es la que da sombra: manda sobre la otra.
      s.intensity =
        escala * (i === 0 ? 1.35 : 0.55) * (11 + 16 * vida * fuerte * (0.7 + 0.3 * golpe));
    });
    const late = vida * (0.4 + 0.6 * golpe);
    this.#contra.color.copy(this.color(1 + cambio));
    this.#contra.intensity = escala * (0.8 + 5.5 * late);
    // El filo de luz de los personajes, del color que toca.
    CONTORNO.value.copy(this.color(1 + cambio)).multiplyScalar(0.5 + 1.5 * late);
    this.#ambiente.intensity = 0.1 + 0.16 * vida;
    this.#cielo.intensity = 0.4 + 0.3 * vida;
    this.#filo?.color.copy(this.color(cambio)).multiplyScalar(0.35 + 0.9 * late);
  }

  #filo: MeshBasicMaterial | null = null;
  /** La tira de luz del borde del escenario va con las demás. */
  llevar(escenario: Object3D) {
    const m = escenario.getObjectByName('filo');
    if (m instanceof Mesh && m.material instanceof MeshBasicMaterial) this.#filo = m.material;
  }
}

const FOCO = new Color(MATERIAL.foco);

/** Los focos están más lejos en un recinto mayor: suben para alumbrar igual. */
function r2(r: Recinto): number {
  return (r.lejos * 0.42) ** 1.4 / 7;
}
