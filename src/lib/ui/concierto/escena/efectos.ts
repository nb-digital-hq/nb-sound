/** Humo a ras de suelo, llamaradas, chispas y confeti. Todo se mueve en la gráfica. */
import {
  AdditiveBlending,
  BufferGeometry,
  CanvasTexture,
  Color,
  Float32BufferAttribute,
  Group,
  NormalBlending,
  Points,
  ShaderMaterial,
  Sprite,
  SpriteMaterial
} from 'three';

import { MATERIAL } from '../colores';
import { type Cuadro, deFiesta } from '../cuadro';
import { semilla } from '../propuesta';
import type { Recinto } from './recintos';

function nube(): CanvasTexture {
  const c = document.createElement('canvas');
  c.width = c.height = 128;
  const x = c.getContext('2d');
  const azar = semilla('humo');
  if (x) {
    for (let i = 0; i < 26; i++) {
      const [px, py, r] = [38 + azar() * 52, 44 + azar() * 40, 14 + azar() * 24];
      const g = x.createRadialGradient(px, py, 0, px, py, r);
      g.addColorStop(0, MATERIAL.hueso);
      g.addColorStop(1, 'transparent');
      x.globalAlpha = 0.13;
      x.fillStyle = g;
      x.fillRect(0, 0, 128, 128);
    }
  }
  return new CanvasTexture(c);
}

/** Un surtidor: cada punto nace, sube y cae según su propio reloj. */
function surtidor(
  salidas: readonly (readonly [number, number, number])[],
  porSalida: number,
  clase: 'llama' | 'chispa' | 'confeti',
  semillaDe: string
) {
  const azar = semilla(semillaDe);
  const n = salidas.length * porSalida;
  const p = new Float32Array(n * 3);
  const a = new Float32Array(n * 4);
  const turno = new Float32Array(n);
  salidas.forEach((s, k) => {
    for (let i = 0; i < porSalida; i++) {
      p.set(s, (k * porSalida + i) * 3);
      // De los lados al centro: cada pareja de salidas, un pulso después.
      turno[k * porSalida + i] = Math.min(k, salidas.length - 1 - k);
      a.set([azar(), azar() * 2 - 1, azar(), azar() * 2 - 1], (k * porSalida + i) * 4);
    }
  });
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(p, 3));
  g.setAttribute('aAzar', new Float32BufferAttribute(a, 4));
  g.setAttribute('aTurno', new Float32BufferAttribute(turno, 1));
  const mueve = {
    llama: `float e = fract(uEdad * 1.9 + aAzar.x);
      p += vec3(aAzar.y * 0.22 * (0.3 + e), e * uAlto * (0.75 + 0.25 * aAzar.z), aAzar.w * 0.22 * (0.3 + e));
      vVida = (1.0 - e) * uFuerza; vTono = e; float tam = 0.95 * (1.0 - e * 0.55);`,
    chispa: `float e = fract(uEdad * 0.95 + aAzar.x);
      p += vec3(aAzar.y * 0.75 * e, uAlto * (2.2 * e - 1.9 * e * e) * (0.7 + 0.3 * aAzar.z), aAzar.w * 0.75 * e);
      vVida = (1.0 - e) * uFuerza; vTono = aAzar.z; float tam = 0.11;`,
    confeti: `float e = uEdad * (0.75 + 0.25 * aAzar.x);
      float sube = uAlto * (1.0 - exp(-e * 2.6));
      p += vec3(aAzar.y * uAlto * 1.35 * (1.0 - exp(-e * 1.6)) + 0.4 * sin(e * 2.0 + aAzar.x * 20.0),
        sube - max(0.0, e - 0.7) * (0.85 + 0.5 * aAzar.z),
        (aAzar.w * 0.5 + 0.55) * uAlto * 1.4 * (1.0 - exp(-e * 1.4)));
      vVida = uFuerza * step(0.02, p.y) * (0.45 + 0.55 * abs(sin(uEdad * 7.0 + aAzar.x * 30.0))); vTono = aAzar.z; float tam = 0.12;`
  }[clase];
  const mat = new ShaderMaterial({
    uniforms: {
      uEdad: { value: 0 },
      uPulso: { value: 0 },
      uFuerza: { value: 0 },
      uAlto: { value: 1 },
      uPunto: { value: 800 },
      uA: { value: new Color(clase === 'llama' ? MATERIAL.fuego : MATERIAL.chispa) },
      uB: { value: new Color(clase === 'confeti' ? MATERIAL.hueso : MATERIAL.fuego) }
    },
    transparent: true,
    depthWrite: false,
    blending: clase === 'confeti' ? NormalBlending : AdditiveBlending,
    vertexShader: `attribute vec4 aAzar; attribute float aTurno;
      uniform float uEdad, uFuerza, uAlto, uPunto, uPulso;
      varying float vVida, vTono;
      void main() { vec3 p = position;
        float edad = uEdad - aTurno * uPulso;
        ${mueve.replaceAll('uEdad', 'edad')}
        vVida *= step(0.0, edad);
        vec4 mv = modelViewMatrix * vec4(p, 1.0);
        gl_PointSize = clamp(uPunto * tam / -mv.z, 1.0, 90.0);
        gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `uniform vec3 uA, uB; varying float vVida, vTono;
      void main() { float d = length(gl_PointCoord - 0.5) * 2.0;
        ${
          clase === 'confeti'
            ? 'if (vVida < 0.02) discard; gl_FragColor = vec4(mix(uA, uB, step(0.55, vTono)) * vVida, min(1.0, vVida * 2.0));'
            : `float a = pow(max(0.0, 1.0 - d), ${clase === 'llama' ? '1.6' : '1.0'}) * vVida;
        gl_FragColor = vec4(mix(uA, uB, vTono) * a * ${clase === 'llama' ? '0.55' : '1.6'}, 1.0);`
        } }`
  });
  const puntos = new Points(g, mat);
  puntos.frustumCulled = false;
  puntos.visible = false;
  return {
    puntos,
    u: mat.uniforms as Record<string, { value: never }> & { [k: string]: { value: unknown } }
  };
}

const ESCALA: Record<Recinto['tipo'], number> = { club: 1, teatro: 1.8, estadio: 3.2 };

/** Cuánto humo pide el momento. */
function humareda(c: Cuadro): number {
  if (!c.toca) return c.fase === 'apertura' || c.fase === 'cambio' ? 0.55 : 0.2;
  if (c.balada) return 0.5;
  return c.momento === 'puente' || c.momento === 'intro' ? 0.6 : 0.16;
}

export class Efectos {
  readonly grupo = new Group();
  #humo: { s: Sprite; m: SpriteMaterial; x: number; k: number }[] = [];
  #densidad = 0;
  #fuego: ReturnType<typeof surtidor> | null = null;
  #chispas: ReturnType<typeof surtidor>;
  #confeti: ReturnType<typeof surtidor>;
  #edad = 99;
  #edadConfeti = 99;
  #compas = -1;
  #climax = false;
  #momento = -2;
  /** Lo que tarda cada pareja en seguir a la anterior, y lo alto que suben. */
  #pulso = 0.4;
  #talla = 1;
  #r: Recinto;
  calma = false;

  constructor(r: Recinto) {
    this.#r = r;
    const [alto, ancho, fondo] = r.tarima;
    const tex = nube();
    const cuantas = r.tipo === 'club' ? 9 : 14;
    for (let i = 0; i < cuantas; i++) {
      const m = new SpriteMaterial({ map: tex, transparent: true, opacity: 0, depthWrite: false });
      const s = new Sprite(m);
      const x = (i / (cuantas - 1) - 0.5) * ancho;
      s.position.set(x, alto + 0.35, -fondo * (0.15 + 0.7 * ((i * 0.618) % 1)));
      this.grupo.add(s);
      this.#humo.push({ s, m, x, k: i });
    }
    const borde = (n: number, z: number) =>
      Array.from({ length: n }, (_, i) => [((i + 0.5) / n - 0.5) * ancho * 0.92, alto, z] as const);
    if (r.pirotecnia) {
      this.#fuego = surtidor(borde(6, -0.5), 90, 'llama', 'fuego');
      this.grupo.add(this.#fuego.puntos);
    }
    this.#chispas = surtidor(
      borde(r.tipo === 'club' ? 2 : r.tipo === 'teatro' ? 4 : 8, -fondo * 0.82),
      130,
      'chispa',
      'chispas'
    );
    this.#confeti = surtidor(
      [-1, 1].map((s) => [s * ancho * 0.45, alto + 0.3, 0.2] as const),
      r.tipo === 'club' ? 160 : 420,
      'confeti',
      'confeti'
    );
    this.grupo.add(this.#chispas.puntos, this.#confeti.puntos);
  }

  mover(c: Cuadro, alto: number, colores: readonly [Color, Color]) {
    const escala = ESCALA[this.#r.tipo];
    const quiere = humareda(c);
    this.#densidad += (quiere - this.#densidad) * (1 - Math.exp(-c.dt * 0.6));
    for (const h of this.#humo) {
      const t = c.reloj * 0.06 + h.k * 0.37;
      h.s.position.x = h.x + Math.sin(t * 2) * escala;
      h.s.scale.setScalar(escala * (2.2 + 0.5 * Math.sin(t * 3)));
      h.m.rotation = t * 0.5;
      h.m.opacity = this.#densidad * (0.36 + 0.16 * c.bombo);
      h.m.color.copy(colores[h.k % 2] as Color).lerp(HUMO, 0.45);
    }
    this.#disparar(c);
    // Las tres parejas de llamas suben una tras otra, a pulso.
    const llama = Math.max(0, 1 - this.#edad / (1.1 + 2 * this.#pulso));
    if (this.#fuego) this.#encender(this.#fuego, this.#edad, llama, 5.5 * this.#talla, alto);
    this.#encender(
      this.#chispas,
      this.#edad,
      this.#edad < 90 ? Math.max(0, 1 - this.#edad / 3.2) : 0,
      escala * 1.7 * this.#talla,
      alto
    );
    const cae = this.#edadConfeti < 14 ? Math.min(1, (14 - this.#edadConfeti) / 3) : 0;
    this.#encender(this.#confeti, this.#edadConfeti, cae, escala * 1.9, alto);
    (this.#confeti.u.uA as { value: Color }).value.copy(colores[0]);
  }

  /** Al llegar a lo más alto: fuego, chispas y, si el concierto acaba, confeti. */
  #disparar(c: Cuadro) {
    const empieza = c.climax && !this.#climax;
    // Siempre en el primer golpe de un compás: en lo más alto, cada dos; en el
    // estribillo, al entrar y cada ocho, más bajo.
    const compas = c.compas !== this.#compas;
    const coro = c.momento === 'coro' && (this.#momento !== c.indiceMomento || c.compas % 8 === 0);
    const repite = compas && (c.climax ? c.compas % 2 === 0 : coro);
    this.#momento = c.indiceMomento;
    if (!this.calma && deFiesta(c) && (empieza || repite)) {
      this.#edad = 0;
      this.#pulso = Math.min(0.6, c.duraPulso);
      this.#talla = c.climax ? 1 : 0.6;
    }
    const final = c.fase === 'final';
    if (final && this.#edadConfeti > 30) this.#edadConfeti = 0;
    if (!final && this.#edadConfeti > 12) this.#edadConfeti = 99;
    this.#climax = c.climax;
    this.#compas = c.compas;
    this.#edad += c.dt;
    this.#edadConfeti += c.dt;
  }

  /** Cuánto alumbra el fuego ahora. */
  get llama(): number {
    return this.#fuego ? this.#talla * Math.max(0, 1 - this.#edad / 1.3) : 0;
  }

  #encender(
    s: ReturnType<typeof surtidor>,
    edad: number,
    fuerza: number,
    altura: number,
    alto: number
  ) {
    s.puntos.visible = fuerza > 0.01;
    if (!s.puntos.visible) return;
    const pon = (k: string, v: number) => {
      (s.u[k] as { value: number }).value = v;
    };
    pon('uEdad', edad);
    pon('uPulso', s === this.#confeti ? 0 : this.#pulso);
    pon('uFuerza', fuerza);
    pon('uAlto', altura);
    pon('uPunto', alto * 1.1);
  }
}

const HUMO = new Color(MATERIAL.metal);
