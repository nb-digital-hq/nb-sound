/**
 * El público: cientos o miles de personas de la galería, con su ropa y sus propios
 * movimientos. Cada postura se guarda una vez en una textura y es la tarjeta gráfica
 * la que mueve a cada cual: el procesador solo dice qué está haciendo la gente.
 */
import {
  AdditiveBlending,
  BufferAttribute,
  BufferGeometry,
  Color,
  DataTexture,
  Float32BufferAttribute,
  FloatType,
  Group,
  InstancedBufferAttribute,
  InstancedMesh,
  Matrix4,
  MeshBasicMaterial,
  NearestFilter,
  Points,
  Quaternion,
  RGBAFormat,
  ShaderMaterial,
  type Texture,
  Vector2,
  Vector3,
  Vector4
} from 'three';

import { MATERIAL, ROPA } from '../colores';
import { type Cuadro, deFiesta, empuje } from '../cuadro';
import { semilla } from '../propuesta';
import { clip, postura } from './baile';
import { Esqueleto } from './esqueleto';
import type { Recinto } from './recintos';
import {
  datos,
  datosPublico,
  type EspectadorFicha,
  type LejanaFicha,
  metros,
  type Sexo,
  texturaPublico
} from './recursos';

/** Lo que hace cada cual, en el orden en que se guarda. */
const ACTOS = ['reposo', 'baila', 'bailaAlegre', 'anima', 'palmas', 'graba'] as const;
/** Cuadros que se guardan de cada uno: con el fundido entre dos, basta. */
const CUADROS = 72;
const SEXOS: readonly Sexo[] = ['m', 'h'];

/**
 * Las posturas, en una textura: una fila por cuadro y tres puntos por hueso, que son
 * las tres filas de su matriz. Se calculan una vez, al abrir la primera sala.
 */
let posturas: { textura: DataTexture; ancho: number; alto: number } | null = null;
/** Dónde está la mano derecha en cada postura: ahí va la luz. */
const huesoMano = () => {
  const h = datos().huesos.h;
  return datos().lejanos.findIndex((i) => h[i]?.n === 'R Hand');
};

function calcular() {
  if (posturas) return posturas;
  const { lejanos, huesos } = datos();
  const ancho = lejanos.length * 3;
  const alto = SEXOS.length * ACTOS.length * CUADROS;
  const v = new Float32Array(ancho * alto * 4);
  const [m, uno] = [new Matrix4(), new Vector3(1, 1, 1)];
  const o = postura();
  const p = new Vector3();
  const q = new Quaternion();
  SEXOS.forEach((sexo, s) => {
    const e = new Esqueleto(sexo);
    const nombres = lejanos.map((i) => huesos[sexo][i]?.n ?? '');
    ACTOS.forEach((acto, a) => {
      const c = clip(sexo, acto);
      for (let f = 0; f < CUADROS; f++) {
        c.en((f / CUADROS) * tramoDe(acto, c.ficha.dura), o);
        e.posar(o);
        const fila = (s * ACTOS.length + a) * CUADROS + f;
        nombres.forEach((n, k) => {
          // De la postura de reposo a esta: girar alrededor de su sitio y llevarlo.
          q.copy(e.giro(n));
          p.copy(e.enReposo(n)).applyQuaternion(q).negate().add(e.sitio(n));
          const t = m.compose(p, q, uno).elements;
          for (let r = 0; r < 3; r++)
            v.set(
              [t[r], t[4 + r], t[8 + r], t[12 + r]] as number[],
              (fila * ancho + k * 3 + r) * 4
            );
        });
      }
    });
  });
  const textura = new DataTexture(v, ancho, alto, RGBAFormat, FloatType);
  textura.minFilter = textura.magFilter = NearestFilter;
  textura.needsUpdate = true;
  posturas = { textura, ancho, alto };
  return posturas;
}

/** Los bailes largos se recortan: 72 cuadros no dan para veinte segundos. */
const MAXIMO = 8;
const tramoDe = (acto: (typeof ACTOS)[number], dura: number): number => {
  const compas = clip('h', acto).ficha.compas;
  if (dura <= MAXIMO || !compas) return Math.min(dura, MAXIMO);
  return Math.round(MAXIMO / compas) * compas;
};

/**
 * Lo que hace cada persona, igual para su cuerpo y para la luz que lleva en la mano:
 * por eso la linterna va siempre donde va el brazo. Mide en metros, desde sus pies y
 * mirando a +z.
 */
const MOVER = /* glsl */ `
attribute vec4 aAzar; // fase, altura, ganas, linterna
attribute float aSexo;
uniform highp sampler2D uPosturas;
uniform vec2 uMira, uTalla; // a quién miran; ancho y alto de la textura
uniform float uReloj, uPulso, uSalto, uMece, uLinternas;
// De cada acto: por dónde va (en cuadros) y cuántos lo hacen.
uniform vec4 uVa[2]; uniform vec4 uCuantos[2];
const float CUADROS = ${CUADROS}.0;
float cual(vec4 v[2], int i) { return i < 4 ? v[0][i] : v[1][i - 4]; }
float conLuz(vec4 a) { return smoothstep(0.0, 0.12, uLinternas - 1.0 + a.x) * a.w; }
mat4 hueso(float fila, float k) {
  int x = int(k + 0.5) * 3, y = int(fila + 0.5);
  vec4 a = texelFetch(uPosturas, ivec2(x, y), 0), b = texelFetch(uPosturas, ivec2(x + 1, y), 0),
    c = texelFetch(uPosturas, ivec2(x + 2, y), 0);
  return mat4(a.x, b.x, c.x, 0.0, a.y, b.y, c.y, 0.0, a.z, b.z, c.z, 0.0, a.w, b.w, c.w, 1.0);
}
mat4 pose(int acto, float k, vec4 a) {
  // Cada cual va a su aire, pero todos caen con el golpe: se desfasan tiempos enteros.
  float f = mod(cual(uVa, acto) + floor(a.x * 9.0) * CUADROS / 9.0 + (a.z - 0.6) * 0.7, CUADROS);
  float base = (aSexo * ${ACTOS.length}.0 + float(acto)) * CUADROS;
  float g = floor(f);
  return hueso(base + g, k) * (1.0 - fract(f)) + hueso(base + mod(g + 1.0, CUADROS), k) * fract(f);
}
// Qué hace esta persona: los actos se reparten entre la gente según sus ganas.
void actos(vec4 a, out int uno, out int otro, out float cuanto) {
  float suerte = fract(a.x * 7.13 + a.z * 3.7);
  float suma = 0.0;
  uno = 0; otro = 0; cuanto = 0.0;
  for (int i = 1; i < ${ACTOS.length}; i++) {
    float n = cual(uCuantos, i);
    // Al borde de su tramo, a medias entre dos: así nadie cambia de golpe.
    if (suerte < suma + n) { otro = i; cuanto = smoothstep(0.0, 0.08, suma + n - suerte); return; }
    suma += n;
  }
}
mat4 movida(float k, vec4 a) {
  int uno, otro; float cuanto;
  actos(a, uno, otro, cuanto);
  float luz = conLuz(a);
  if (luz > 0.01) { uno = otro == 0 ? 0 : otro; otro = 5; cuanto = luz; }
  mat4 m = pose(uno, k, a);
  return cuanto > 0.001 ? m * (1.0 - cuanto) + pose(otro, k, a) * cuanto : m;
}
float salto(vec4 a) {
  float f = fract(uPulso + a.x * 0.1);
  return uSalto * step(0.35, a.z) * a.z * 0.2 * max(0.0, sin(f * 3.14159));
}
float rumbo(vec3 sitio, vec4 a) {
  vec2 hacia = uMira - sitio.xz;
  return atan(hacia.x, hacia.y) + (a.x - 0.5) * 0.35;
}
// De su medida al recinto: se mece, salta y se gira hacia quien canta.
vec3 colocar(vec3 p, vec3 sitio, vec4 a) {
  p *= a.y;
  p.x += uMece * 0.09 * sin(uReloj * 1.3 + sitio.x * 0.12) * p.y;
  p.y += salto(a);
  float g = rumbo(sitio, a);
  return vec3(cos(g) * p.x + sin(g) * p.z, p.y, -sin(g) * p.x + cos(g) * p.z) + sitio;
}`;

/** Hasta qué distancia se usa cada malla, de más a menos detalle. */
const HASTA = [9, 24, Number.POSITIVE_INFINITY];

function mallaGente(b: ArrayBuffer, m: LejanaFicha, celda: Vector4): BufferGeometry {
  const g = new BufferGeometry();
  g.setAttribute('position', new BufferAttribute(metros(b, m.pos), 3));
  g.setAttribute('normal', new BufferAttribute(new Int8Array(b, ...m.nor), 4, true));
  g.setAttribute('aHuesos', new BufferAttribute(new Uint8Array(b, ...m.huesos), 2));
  g.setAttribute('aPesos', new BufferAttribute(new Uint8Array(b, ...m.pesos), 2, true));
  const uv = new Uint16Array(b, ...m.uv);
  const suyo = new Float32Array(uv.length);
  for (let i = 0; i < uv.length; i += 2) {
    suyo[i] = celda.x + ((uv[i] as number) / 65535) * celda.z;
    suyo[i + 1] = celda.y + ((uv[i + 1] as number) / 65535) * celda.w;
  }
  g.setAttribute('uv', new BufferAttribute(suyo, 2));
  g.setIndex(new BufferAttribute(new Uint16Array(b, ...m.ind), 1));
  return g;
}

interface Sitio {
  x: number;
  y: number;
  z: number;
}

function sitios(r: Recinto, cuantos: number): Sitio[] {
  const azar = semilla(r.tipo);
  const { filas, ancho, desde, hasta } = r.publico;
  const v: Sitio[] = [];
  const porFila = Math.ceil(cuantos / filas);
  for (let f = 0; f < filas; f++) {
    const z = desde + ((hasta - desde) * f) / (filas - 1);
    for (let i = 0; i < porFila; i++) {
      const x = ((i + (f % 2) * 0.5 + 0.25) / porFila - 0.5) * ancho + (azar() - 0.5) * 0.3;
      if (r.pasarela > 0 && Math.abs(x) < 2.6 && z < r.pasarela + 2.8) continue;
      if (r.gradas && Math.abs(x) < 3.6 && z > 35.5 && z < 42.5) continue;
      v.push({ x, y: 0, z: z + (azar() - 0.5) * 0.35 });
    }
  }
  return v;
}

/** Las gradas del estadio: tan lejos que basta con un punto por persona. */
function gradas(): Sitio[] {
  const azar = semilla('gradas');
  const v: Sitio[] = [];
  for (let f = 0; f < 26; f++) {
    const radio = 62 + f * 1.35;
    const y = 4 + f * 0.95;
    for (let i = 0; i < 250; i++) {
      const a = (i / 249 - 0.5) * Math.PI * 1.32 + (azar() - 0.5) * 0.008;
      if (azar() < 0.06) continue;
      v.push({ x: Math.sin(a) * radio, y: y + azar() * 0.2, z: 2 + Math.cos(a) * radio * 0.92 });
    }
  }
  return v;
}

interface Espectador {
  sitio: Sitio;
  /** Fase, altura, ganas y linterna. */
  a: number[];
  /** El color de su ropa y cuánto tiñe. */
  ropa: number[];
}

const m4 = new Matrix4();
/** Escribe a una persona en el puesto `i` de una malla. */
const cabe = (m: InstancedMesh | undefined): number => m?.instanceMatrix.count ?? 0;

/** Manda a la tarjeta solo lo que se usa. */
function subir(a: InstancedBufferAttribute, cuantos: number) {
  a.clearUpdateRanges();
  if (cuantos === 0) return;
  a.addUpdateRange(0, cuantos * a.itemSize);
  a.needsUpdate = true;
}

function sentar(malla: InstancedMesh, i: number, p: Espectador) {
  // El giro lo pone la gráfica, hacia quien canta en cada momento.
  malla.setMatrixAt(i, m4.makeTranslation(p.sitio.x, p.sitio.y, p.sitio.z));
  const g = malla.geometry;
  (g.getAttribute('aAzar') as InstancedBufferAttribute).array.set(p.a, i * 4);
  (g.getAttribute('aRopa') as InstancedBufferAttribute).array.set(p.ropa, i * 4);
}

export class Publico {
  #grupos: { suyos: Espectador[]; mallas: InstancedMesh[] }[] = [];
  #desde = new Vector3(1e6, 0, 0);
  readonly grupo = new Group();
  #u = {
    uPosturas: { value: null as Texture | null },
    uTalla: { value: new Vector2(1, 1) },
    uVa: { value: [new Vector4(), new Vector4()] },
    uCuantos: { value: [new Vector4(), new Vector4()] },
    uReloj: { value: 0 },
    uPulso: { value: 0 },
    uSalto: { value: 0 },
    uMece: { value: 0 },
    uLinternas: { value: 0 },
    uDestello: { value: 0 },
    uColorA: { value: new Color(MATERIAL.linterna) },
    uColorB: { value: new Color(MATERIAL.linterna) },
    uLuz: { value: 0 },
    uPunto: { value: 1 },
    uMira: { value: new Vector2(0, -2) }
  };
  /** A quién miran. */
  readonly mira = new Vector3(0, 0, -2);
  #empuje = 0;
  #sentados = false;
  #va = ACTOS.map(() => 0);
  #mapa: Texture | null = null;
  #soltado = false;

  constructor(r: Recinto, detalle: number) {
    const { textura, ancho, alto } = calcular();
    this.#u.uPosturas.value = textura;
    this.#u.uTalla.value.set(ancho, alto);
    const mat = this.#material();
    void texturaPublico().then((t) => {
      if (!t || this.#soltado) return;
      this.#mapa = t;
      mat.map = t;
      mat.needsUpdate = true;
      mat.visible = true;
    });
    this.#sentados = r.tipo === 'teatro';
    const gente = this.#gente(sitios(r, Math.round(r.publico.gente * detalle)), r);
    const { publico, rejilla } = datos();
    publico.forEach((ficha, k) => {
      this.#agrupar(
        ficha,
        gente.filter((_, i) => i % publico.length === k),
        this.#celda(k, rejilla),
        mat
      );
    });
    this.grupo.add(this.#linternas(gente, publico, false));
    if (r.gradas) {
      const azar = semilla('gradas luz');
      const lejos = gradas().map(
        (sitio): Espectador => ({
          sitio,
          a: [azar(), 1, azar(), azar() > 0.35 ? 1 : 0],
          ropa: []
        })
      );
      this.grupo.add(this.#linternas(lejos, publico, true));
    }
  }

  #celda(k: number, [columnas, filas]: readonly [number, number]): Vector4 {
    return new Vector4(
      (k % columnas) / columnas,
      Math.floor(k / columnas) / filas,
      1 / columnas,
      1 / filas
    );
  }

  #gente(donde: Sitio[], r: Recinto): Espectador[] {
    const azar = semilla(`${r.tipo} gente`);
    const c = new Color();
    return donde.map((sitio) => {
      const tela = c.set(ROPA[Math.floor(azar() * ROPA.length)] as string).toArray();
      return {
        sitio,
        a: [azar(), 0.94 + azar() * 0.12, 0.25 + azar() * 0.75, azar() > 0.45 ? 1 : 0],
        // Una de cada tres va con su ropa tal cual.
        ropa: [...tela, azar() > 0.33 ? 1 : 0]
      };
    });
  }

  #agrupar(ficha: EspectadorFicha, suyos: Espectador[], celda: Vector4, mat: MeshBasicMaterial) {
    const malla = (m: LejanaFicha, k: number) => {
      const geo = mallaGente(datosPublico(), m, celda);
      // De cerca caben pocos: si se llena, el siguiente pasa a la malla de menos detalle.
      const parte = k < ficha.mallas.length - 1 ? 0.5 : 1;
      const n = Math.max(1, Math.ceil(suyos.length * parte));
      for (const k of ['aAzar', 'aRopa'])
        geo.setAttribute(k, new InstancedBufferAttribute(new Float32Array(n * 4), 4));
      const fijo = (nombre: string, valor: number) =>
        geo.setAttribute(nombre, new InstancedBufferAttribute(new Float32Array(n).fill(valor), 1));
      fijo('aSexo', SEXOS.indexOf(ficha.sexo));
      fijo('aTela', ficha.telas);
      const una = new InstancedMesh(geo, mat, n);
      una.frustumCulled = false;
      this.grupo.add(una);
      return una;
    };
    this.#grupos.push({ suyos, mallas: ficha.mallas.map(malla) });
  }

  #material(): MeshBasicMaterial {
    const mat = new MeshBasicMaterial();
    // Hasta que llega la textura no se dibuja nada: mejor nadie que maniquíes.
    mat.visible = false;
    mat.onBeforeCompile = (s) => {
      Object.assign(s.uniforms, this.#u);
      s.vertexShader = s.vertexShader
        .replace(
          '#include <common>',
          `#include <common>
          attribute vec4 aRopa; attribute vec2 aHuesos, aPesos; attribute float aTela; ${MOVER}
          varying vec4 vRopa; varying float vTela, vEspalda, vCielo, vFilo;`
        )
        .replace(
          '#include <begin_vertex>',
          `vRopa = aRopa; vTela = aTela;
          vec3 sitio = instanceMatrix[3].xyz;
          mat4 m = movida(aHuesos.x, aAzar) * aPesos.x;
          if (aPesos.y > 0.0) m += movida(aHuesos.y, aAzar) * aPesos.y;
          vec3 transformed = colocar((m * vec4(position, 1.0)).xyz, sitio, aAzar) - sitio;
          // Quien queda pegado a la cámara se aparta.
          vec2 junto = sitio.xz - cameraPosition.xz;
          transformed *= step(2.2, dot(junto, junto));
          vec3 haciaLuz = normalize(vec3(uMira.x - sitio.x, 2.6, uMira.y - sitio.z));
          float giro = rumbo(sitio, aAzar);
          vec3 n = normalize(mat3(m) * normal.xyz);
          n = vec3(cos(giro) * n.x + sin(giro) * n.z, n.y, -sin(giro) * n.x + cos(giro) * n.z);
          vec3 ojo = normalize(cameraPosition - sitio - transformed);
          // La poca luz que cae del techo, la que llega del escenario y el filo a contraluz.
          vCielo = 0.03 + 0.075 * max(0.0, n.y) + 0.02 * max(0.0, n.z);
          vEspalda = pow(max(0.0, dot(n, haciaLuz)), 1.3) + 0.35 * max(0.0, n.y);
          vFilo = pow(1.0 - max(0.0, dot(n, ojo)), 3.0) * max(0.0, dot(n, haciaLuz) + 0.45);`
        );
      s.fragmentShader = s.fragmentShader
        .replace(
          '#include <common>',
          '#include <common>\nuniform vec3 uColorA, uColorB; uniform float uLuz; varying vec4 vRopa; varying float vTela, vEspalda, vCielo, vFilo;'
        )
        .replace(
          '#include <map_fragment>',
          `#ifdef USE_MAP
          {
            vec4 t = texture2D(map, vMapUv);
            float zona = clamp((1.0 - t.a) / 0.9, 0.0, 1.0) * vRopa.a * step(0.0001, vTela);
            float k = clamp(dot(t.rgb, vec3(0.2126, 0.7152, 0.0722)) / max(vTela, 0.0001), 0.0, 3.0);
            diffuseColor.rgb = mix(t.rgb, min(vRopa.rgb * pow(k, 0.85), vec3(0.8)), zona);
          }
          #endif`
        )
        .replace(
          '#include <opaque_fragment>',
          `vec3 escena = mix(uColorA, uColorB, 0.35);
          outgoingLight = diffuseColor.rgb * vCielo + (diffuseColor.rgb * 1.15 + 0.02) * escena * vEspalda * uLuz * 1.7
            + escena * vFilo * (0.05 + uLuz * 0.55);
          #include <opaque_fragment>`
        );
    };
    return mat;
  }

  /** Los puntos de luz; en las gradas son también la gente. */
  #linternas(gente: Espectador[], fichas: readonly EspectadorFicha[], lejos: boolean): Points {
    const g = new BufferGeometry();
    const junta = (n: number, de: (p: Espectador, i: number) => readonly number[]) =>
      new Float32BufferAttribute(
        gente.flatMap((p, i) => [...de(p, i)]),
        n
      );
    g.setAttribute(
      'position',
      junta(3, ({ sitio: s }) => [s.x, s.y, s.z])
    );
    g.setAttribute(
      'aAzar',
      junta(4, (p) => p.a)
    );
    g.setAttribute(
      'aSexo',
      junta(1, (_, i) => [SEXOS.indexOf(fichas[i % fichas.length]?.sexo ?? 'h')])
    );
    // Lo que se levanta es el teléfono, un poco más allá de la mano.
    const e = new Esqueleto('h');
    const mano = e.enReposo('R Hand').clone().add(e.manos.R.hueco);
    const en = `vec3(${mano.x.toFixed(4)}, ${mano.y.toFixed(4)}, ${mano.z.toFixed(4)})`;
    const mat = new ShaderMaterial({
      uniforms: this.#u,
      transparent: true,
      depthWrite: false,
      blending: AdditiveBlending,
      vertexShader: `${MOVER}
        uniform float uDestello, uPunto;
        varying float vLuz; varying float vCual;
        void main() {
          // La luz, en la mano que la levanta.
          vec3 p = ${
            lejos
              ? 'position + vec3((uMece * 0.32 + 0.03) * sin(uReloj * 1.3 + position.x * 0.12), 1.2 + salto(aAzar), 0.0)'
              : `colocar((movida(${huesoMano()}.0, aAzar) * vec4(${en}, 1.0)).xyz, position, aAzar)`
          };
          float suya = conLuz(aAzar);
          float chispa = uDestello * step(0.955, fract(aAzar.x * 91.7 + floor(uReloj * 11.0) * 0.37 * (aAzar.z + 0.2)));
          vLuz = suya * (0.75 + 0.25 * sin(uReloj * 2.0 + aAzar.x * 40.0)) + chispa ${lejos ? '+ 0.13 * (0.4 + 0.6 * aAzar.z)' : ''};
          vCual = step(0.5, fract(aAzar.x * 7.3));
          vec4 mv = modelViewMatrix * vec4(p, 1.0);
          gl_PointSize = vLuz > 0.01 ? clamp(uPunto * ${lejos ? '230.0' : '190.0'} / -mv.z, 2.0, 24.0) : 0.0;
          gl_Position = vLuz > 0.01 ? projectionMatrix * mv : vec4(2.0, 2.0, 2.0, 1.0);
        }`,
      fragmentShader: `uniform vec3 uColorA, uColorB; varying float vLuz; varying float vCual;
        void main() {
          float d = length(gl_PointCoord - 0.5) * 2.0;
          float a = pow(max(0.0, 1.0 - d), 2.0) + 0.7 * smoothstep(0.3, 0.1, d);
          gl_FragColor = vec4(mix(uColorA, uColorB, vCual) * a * vLuz, 1.0);
        }`
    });
    const puntos = new Points(g, mat);
    puntos.frustumCulled = false;
    return puntos;
  }

  /** Reparte a la gente entre las mallas de más y de menos detalle, según la cámara. */
  repartir(ojo: Vector3) {
    if (ojo.distanceToSquared(this.#desde) < 1) return;
    this.#desde.copy(ojo);
    for (const { suyos, mallas } of this.#grupos) {
      const van = mallas.map(() => 0);
      for (const p of suyos) {
        const d = Math.hypot(p.sitio.x - ojo.x, p.sitio.y - ojo.y, p.sitio.z - ojo.z);
        let k = HASTA.findIndex((h) => d < h);
        while (mallas[k + 1] && (van[k] ?? 0) >= cabe(mallas[k])) k++;
        const [malla, n] = [mallas[k], van[k] ?? 0];
        if (!malla || n >= cabe(malla)) continue;
        sentar(malla, n, p);
        van[k] = n + 1;
      }
      mallas.forEach((malla, k) => {
        malla.count = van[k] as number;
        malla.visible = malla.count > 0;
        subir(malla.instanceMatrix, malla.count);
        for (const a of ['aAzar', 'aRopa'])
          subir(malla.geometry.getAttribute(a) as InstancedBufferAttribute, malla.count);
      });
    }
  }

  /** Alguien de la fiesta reaccionó: el público lo nota. */
  animar() {
    this.#empuje = 1;
  }

  /** Qué parte del público hace cada cosa; lo que falta hasta 1, está quieto. */
  #reparto(c: Cuadro, fuerte: number): Record<Exclude<(typeof ACTOS)[number], 'reposo'>, number> {
    const nada = { baila: 0, bailaAlegre: 0, anima: 0, palmas: 0, graba: 0 };
    // Lo que se escucha callados se escucha quietos; y se aplaude, sin gritar.
    if (c.silencio) return nada;
    if (c.ovacion) return { ...nada, palmas: 0.92 };
    const mas = this.#empuje * 0.3;
    if (APLAUDEN.includes(c.fase) || (c.toca && c.acaba))
      return { ...nada, palmas: 0.62, anima: 0.26 + mas };
    if (!c.toca) return { ...nada, anima: 0.12 + mas, graba: 0.08, palmas: 0.1 };
    if (!deFiesta(c)) return { ...nada, baila: 0.35, graba: 0.06 };
    if (c.momento === 'puente') return { ...nada, palmas: 0.55, baila: 0.3 };
    return {
      baila: 0.34,
      bailaAlegre: 0.18 * fuerte + 0.08,
      anima: Math.min(0.62, 0.62 * fuerte ** 1.6 + mas),
      palmas: 0.05,
      graba: 0.06
    };
  }

  /** Por dónde va cada acto, al compás de la canción. */
  #compasar(c: Cuadro) {
    ACTOS.forEach((acto, i) => {
      const f = clip('h', acto).ficha;
      const tramo = tramoDe(acto, f.dura);
      let ritmo = 1;
      if (f.compas && c.toca) {
        const veces = 2 ** Math.round(Math.log2(c.duraPulso / f.compas));
        ritmo = Math.max(0.6, Math.min(1.6, (f.compas * veces) / c.duraPulso));
      }
      const va = ((this.#va[i] as number) + (c.dt * ritmo * CUADROS) / tramo) % CUADROS;
      this.#va[i] = va;
      this.#u.uVa.value[i >> 2]?.setComponent(i % 4, va);
    });
  }

  /** Cuánto se mecen y qué parte levanta una luz. */
  #enAlto(c: Cuadro): readonly [mece: number, luces: number] {
    if (c.silencio) return [0.25, this.#sentados ? 0 : 0.14];
    if (c.toca && c.balada) return [1, 0.92];
    return [0, c.fase === 'bis' ? 0.6 : 0.03];
  }

  mover(c: Cuadro, alto: number, colores: readonly [Color, Color]) {
    this.#empuje = Math.max(0, this.#empuje - c.dt * 0.45);
    const u = this.#u;
    const suave = (que: { value: number }, a: number, v = 2.2) => {
      que.value += (a - que.value) * (1 - Math.exp(-c.dt * v));
    };
    const fuerte = empuje(c, 0.75, c.momento === 'puente' ? 0.15 : 0.32);
    const fiesta = deFiesta(c);
    // Giran la cabeza con calma, no de golpe, cuando cambia quien canta.
    const k = 1 - Math.exp(-c.dt * 2.5);
    u.uMira.value.x += (this.mira.x - u.uMira.value.x) * k;
    u.uMira.value.y += (this.mira.z - u.uMira.value.y) * k;
    u.uReloj.value = c.reloj;
    u.uPulso.value = c.pulso;
    u.uPunto.value = alto / 800;
    this.#compasar(c);
    const reparto = this.#reparto(c, fuerte);
    ACTOS.forEach((acto, i) => {
      if (acto === 'reposo') return;
      const v = u.uCuantos.value[i >> 2];
      const va = v?.getComponent(i % 4) ?? 0;
      v?.setComponent(i % 4, va + (reparto[acto] - va) * (1 - Math.exp(-c.dt * 1.6)));
    });
    const salta = fiesta ? Math.max(0, fuerte - 0.4) * 1.5 * (0.35 + 0.65 * c.energia) : 0;
    suave(u.uSalto, salta + (c.silencio ? 0 : this.#empuje * (fiesta ? 0.5 : 0.3)));
    suave(u.uLuz, c.toca ? 0.1 + 0.42 * c.energia * fuerte * (0.5 + 0.5 * c.bombo) : 0.12, 9);
    const [mece, luces] = this.#enAlto(c);
    suave(u.uMece, mece);
    suave(u.uLinternas, luces, 0.7);
    suave(u.uDestello, destellos(c));
    // En las baladas, linternas blancas; en lo demás, pulseras del color del concierto.
    const [a, b] = colores;
    const blanco = c.balada || !c.toca;
    const tinte = 1 - Math.exp(-c.dt * 3);
    u.uColorA.value.lerp(blanco ? LINTERNA : a, tinte);
    u.uColorB.value.lerp(blanco ? LINTERNA : b, tinte);
  }

  soltar() {
    this.#soltado = true;
    this.#mapa?.dispose();
  }
}

/** Suelta de la tarjeta lo que comparten todas las salas. */
export function soltarPosturas() {
  posturas?.textura.dispose();
  posturas = null;
}

const LINTERNA = new Color(MATERIAL.linterna);
const APLAUDEN: readonly Cuadro['fase'][] = ['entre', 'final', 'bis'];

/** Las cámaras de los teléfonos: al empezar, al acabar y en lo más alto. */
function destellos(c: Cuadro): number {
  if (c.silencio) return 0;
  if (c.fase === 'apertura' || c.fase === 'final') return 0.8;
  return c.climax ? 0.7 : 0.14;
}
