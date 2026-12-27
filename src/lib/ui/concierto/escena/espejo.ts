/**
 * El suelo pulido del escenario: refleja a la banda, la pantalla y las luces. Se
 * pinta el escenario visto desde debajo del suelo, en pequeño, y el material lo
 * mezcla más borroso cuanto más lejos.
 */
import {
  HalfFloatType,
  LinearFilter,
  LinearMipmapLinearFilter,
  Matrix4,
  type Mesh,
  type MeshStandardMaterial,
  type Object3D,
  PerspectiveCamera,
  Plane,
  type Scene,
  Vector3,
  Vector4,
  type WebGLRenderer,
  WebGLRenderTarget
} from 'three';

const LADO = 512;
const plano = new Plane();
const corte = new Vector4();
const q = new Vector4();

export class Espejo {
  #toma = new WebGLRenderTarget(LADO, LADO / 2, {
    type: HalfFloatType,
    generateMipmaps: true,
    minFilter: LinearMipmapLinearFilter,
    magFilter: LinearFilter
  });
  #camara = new PerspectiveCamera();
  #lleva = { value: new Matrix4() };

  #suelo: Object3D | null = null;

  constructor(readonly alto: number) {}

  /** Hace que un suelo refleje. */
  poner(suelo: Mesh, cuanto: number) {
    this.#suelo = suelo;
    const m = suelo.material as MeshStandardMaterial;
    m.onBeforeCompile = (s) => {
      s.uniforms.uEspejo = { value: this.#toma.texture };
      s.uniforms.uLleva = this.#lleva;
      s.vertexShader = s.vertexShader
        .replace(
          '#include <common>',
          '#include <common>\nuniform mat4 uLleva; varying vec4 vEspejo;'
        )
        .replace(
          '#include <begin_vertex>',
          '#include <begin_vertex>\nvEspejo = uLleva * modelMatrix * vec4(position, 1.0);'
        );
      s.fragmentShader = s.fragmentShader
        .replace(
          '#include <common>',
          '#include <common>\nuniform sampler2D uEspejo; varying vec4 vEspejo;'
        )
        .replace(
          '#include <opaque_fragment>',
          `{
            vec2 e = vEspejo.xy / vEspejo.w;
            // Las juntas y las vetas rompen el reflejo, como en una tabla barnizada.
            #ifdef USE_NORMALMAP_TANGENTSPACE
              e += (normal.xy - nonPerturbedNormal.xy) * 0.05;
            #endif
            vec3 r = textureLod(uEspejo, e, 1.0).rgb * 0.45
              + textureLod(uEspejo, e + vec2(0.0, 0.006), 2.0).rgb * 0.3
              + textureLod(uEspejo, e - vec2(0.0, 0.012), 3.2).rgb * 0.25;
            float ras = pow(1.0 - clamp(dot(normalize(vViewPosition), normal), 0.0, 1.0), 2.0);
            outgoingLight += min(r, vec3(3.0)) * (0.16 + 0.75 * ras) * (1.35 - 0.8 * roughnessFactor) * ${cuanto.toFixed(2)};
          }
          #include <opaque_fragment>`
        );
    };
    m.customProgramCacheKey = () => `espejo ${cuanto}`;
  }

  /** Pinta el reflejo, sin lo que va en `otros`. */
  pintar(r: WebGLRenderer, escena: Scene, de: PerspectiveCamera, otros: readonly Object3D[]) {
    if (de.position.y <= this.alto) return;
    // El suelo lleva puesta la imagen que se está pintando: no puede salir en ella.
    const fuera = this.#suelo ? [this.#suelo, ...otros] : otros;
    const c = this.#camara;
    de.updateMatrixWorld();
    c.position.set(de.position.x, 2 * this.alto - de.position.y, de.position.z);
    c.up.set(0, -1, 0);
    const mira = new Vector3(0, 0, -1).applyQuaternion(de.quaternion).add(de.position);
    c.lookAt(mira.x, 2 * this.alto - mira.y, mira.z);
    c.projectionMatrix.copy(de.projectionMatrix);
    c.updateMatrixWorld();
    this.#lleva.value
      .set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1)
      .multiply(c.projectionMatrix)
      .multiply(c.matrixWorldInverse);
    // Lo que queda bajo el suelo no se refleja: el plano cercano va por él.
    plano.set(ARRIBA, -this.alto).applyMatrix4(c.matrixWorldInverse);
    corte.set(plano.normal.x, plano.normal.y, plano.normal.z, plano.constant);
    const p = c.projectionMatrix.elements;
    q.set(
      (Math.sign(corte.x) + (p[8] as number)) / (p[0] as number),
      (Math.sign(corte.y) + (p[9] as number)) / (p[5] as number),
      -1,
      (1 + (p[10] as number)) / (p[14] as number)
    );
    corte.multiplyScalar(2 / corte.dot(q));
    p[2] = corte.x;
    p[6] = corte.y;
    p[10] = corte.z + 1;
    p[14] = corte.w;
    c.projectionMatrixInverse.copy(c.projectionMatrix).invert();

    const estaban = fuera.map((o) => o.visible);
    for (const o of fuera) o.visible = false;
    r.setRenderTarget(this.#toma);
    r.render(escena, c);
    r.setRenderTarget(null);
    fuera.forEach((o, i) => {
      o.visible = estaban[i] as boolean;
    });
  }

  soltar() {
    this.#toma.dispose();
  }
}

const ARRIBA = new Vector3(0, 1, 0);
