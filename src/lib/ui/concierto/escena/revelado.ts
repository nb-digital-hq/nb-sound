/**
 * El revelado de cada fotograma, como en el cine: lo que brilla mucho derrama luz
 * alrededor, los tonos se comprimen sin quemarse y las esquinas oscurecen un poco.
 */
import {
  AdditiveBlending,
  type Camera,
  HalfFloatType,
  LinearFilter,
  NoBlending,
  type Scene,
  ShaderMaterial,
  Vector2,
  type WebGLRenderer,
  WebGLRenderTarget
} from 'three';
import { FullScreenQuad } from 'three/addons/postprocessing/Pass.js';

const VERTICE = /* glsl */ `
varying vec2 vUv;
void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

/** Reduce a la mitad con cuatro muestras; la primera vez, solo lo que brilla. */
const BAJAR = /* glsl */ `
uniform sampler2D uDe; uniform vec2 uPaso; uniform float uCorte;
varying vec2 vUv;
void main() {
  vec3 s = vec3(0.0);
  for (int i = 0; i < 4; i++) {
    vec2 d = vec2(i < 2 ? -1.0 : 1.0, i % 2 == 0 ? -1.0 : 1.0);
    vec3 c = texture2D(uDe, vUv + d * uPaso).rgb;
    // Un punto imposible (NaN) se esparciría por toda la imagen.
    c = c.r + c.g + c.b >= 0.0 ? min(c, vec3(12.0)) : vec3(0.0);
    float l = max(c.r, max(c.g, c.b));
    s += uCorte > 0.0 ? c * smoothstep(uCorte, uCorte * 2.2, l) : c;
  }
  gl_FragColor = vec4(s * 0.25, 1.0);
}`;
const SUBIR = /* glsl */ `
uniform sampler2D uDe; uniform vec2 uPaso; uniform float uCuanto;
varying vec2 vUv;
void main() {
  vec3 s = texture2D(uDe, vUv).rgb * 4.0;
  for (int i = 0; i < 4; i++) {
    vec2 d = vec2(i < 2 ? -1.0 : 1.0, i % 2 == 0 ? -1.0 : 1.0);
    s += texture2D(uDe, vUv + d * uPaso).rgb * 2.0;
  }
  gl_FragColor = vec4(s / 12.0 * uCuanto, 1.0);
}`;
const FINAL = /* glsl */ `
uniform sampler2D uImagen, uBrillo; uniform float uDerrame, uExposicion, uReloj;
varying vec2 vUv;
// La curva de cine de Narkowicz.
vec3 curva(vec3 x) { return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0); }
void main() {
  vec3 c = texture2D(uImagen, vUv).rgb + texture2D(uBrillo, vUv).rgb * uDerrame;
  vec2 d = vUv - 0.5;
  c *= uExposicion * (1.0 - 0.55 * dot(d, d));
  c = curva(c);
  // Un poco más de color en los medios y sombras que tiran a azul.
  float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
  c = mix(vec3(l), c, 1.08) + vec3(0.0, 0.0015, 0.006) * (1.0 - l);
  c = pow(max(c, 0.0), vec3(1.0 / 2.2));
  // Grano finísimo: quita las bandas de los degradados oscuros.
  float g = fract(sin(dot(gl_FragCoord.xy + fract(uReloj) * 61.0, vec2(12.9898, 78.233))) * 43758.5453);
  gl_FragColor = vec4(c + (g - 0.5) / 160.0, 1.0);
}`;

const NIVELES = 5;

function pase(fragmentShader: string, uniforms: ShaderMaterial['uniforms'], suma = false) {
  return new FullScreenQuad(
    new ShaderMaterial({
      uniforms,
      vertexShader: VERTICE,
      fragmentShader,
      depthTest: false,
      depthWrite: false,
      toneMapped: false,
      blending: suma ? AdditiveBlending : NoBlending
    })
  );
}

export class Revelado {
  #imagen: WebGLRenderTarget;
  #niveles: WebGLRenderTarget[];
  #bajar = pase(BAJAR, {
    uDe: { value: null },
    uPaso: { value: new Vector2() },
    uCorte: { value: 0 }
  });
  #subir = pase(
    SUBIR,
    { uDe: { value: null }, uPaso: { value: new Vector2() }, uCuanto: { value: 1 } },
    true
  );
  #final = pase(FINAL, {
    uImagen: { value: null },
    uBrillo: { value: null },
    uDerrame: { value: 0.55 },
    uExposicion: { value: 1.15 },
    uReloj: { value: 0 }
  });

  constructor(muestras: number) {
    const o = { type: HalfFloatType, minFilter: LinearFilter, magFilter: LinearFilter };
    this.#imagen = new WebGLRenderTarget(1, 1, { ...o, samples: muestras });
    this.#niveles = Array.from(
      { length: NIVELES },
      () => new WebGLRenderTarget(1, 1, { ...o, depthBuffer: false })
    );
  }

  medir(ancho: number, alto: number) {
    this.#imagen.setSize(ancho, alto);
    this.#niveles.forEach((n, i) => {
      const k = 2 ** (i + 1);
      n.setSize(Math.max(1, Math.round(ancho / k)), Math.max(1, Math.round(alto / k)));
    });
  }

  #pasar(r: WebGLRenderer, q: FullScreenQuad, de: WebGLRenderTarget, a: WebGLRenderTarget) {
    const u = (q.material as ShaderMaterial).uniforms;
    if (u.uDe) u.uDe.value = de.texture;
    (u.uPaso?.value as Vector2 | undefined)?.set(0.75 / de.width, 0.75 / de.height);
    r.setRenderTarget(a);
    q.render(r);
  }

  pintar(r: WebGLRenderer, escena: Scene, camara: Camera, reloj: number) {
    r.setRenderTarget(this.#imagen);
    r.render(escena, camara);
    const limpia = r.autoClear;
    r.autoClear = false;
    const corte = (this.#bajar.material as ShaderMaterial).uniforms.uCorte;
    let de = this.#imagen;
    this.#niveles.forEach((n, i) => {
      if (corte) corte.value = i === 0 ? 0.85 : 0;
      this.#pasar(r, this.#bajar, de, n);
      de = n;
    });
    for (let i = NIVELES - 1; i > 0; i--)
      this.#pasar(
        r,
        this.#subir,
        this.#niveles[i] as WebGLRenderTarget,
        this.#niveles[i - 1] as WebGLRenderTarget
      );
    const u = (this.#final.material as ShaderMaterial).uniforms;
    if (u.uImagen) u.uImagen.value = this.#imagen.texture;
    if (u.uBrillo) u.uBrillo.value = this.#niveles[0]?.texture;
    if (u.uReloj) u.uReloj.value = reloj;
    r.setRenderTarget(null);
    this.#final.render(r);
    r.autoClear = limpia;
  }

  soltar() {
    for (const t of [this.#imagen, ...this.#niveles]) t.dispose();
    for (const q of [this.#bajar, this.#subir, this.#final]) {
      (q.material as ShaderMaterial).dispose();
      q.dispose();
    }
  }
}
