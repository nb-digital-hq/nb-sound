/** Un músico solo, girando despacio, para vestirlo. */
import {
  ACESFilmicToneMapping,
  Color,
  DirectionalLight,
  HemisphereLight,
  Mesh,
  MeshStandardMaterial,
  PCFShadowMap,
  PerspectiveCamera,
  Scene,
  SRGBColorSpace,
  WebGLRenderer
} from 'three';

import type { MusicoEscena } from '#lib/bindings/index.ts';

import { MATERIAL } from '../colores';
import { cuadroDePrueba } from '../cuadro';
import { entorno } from './entorno';
import { soltarMallas } from './figura';
import { Personaje } from './personaje';
import { G, soltarArbol, soltarPiezas } from './piezas';
import { soltarPersonas } from './recursos';

export { cargarCuerpos } from './recursos';

/** Los reflejos del estudio donde se prueba: cálido por un lado y frío por el otro. */
const ESTUDIO = [MATERIAL.foco, MATERIAL.estrella, MATERIAL.estrella];

export class Probador {
  #render: WebGLRenderer;
  #escena = new Scene();
  #camara = new PerspectiveCamera(30, 1, 0.1, 30);
  #personaje: Personaje | null = null;
  /** Quien se está cargando: hasta que llega, se sigue viendo al anterior. */
  #llega: Personaje | null = null;
  #reflejos: ReturnType<typeof entorno>;
  #suelo: Mesh;
  #t = 0;
  giro = 0;
  #pendiente: { m: MusicoEscena; luz: string } | null = null;

  constructor(lienzo: HTMLCanvasElement) {
    this.#render = new WebGLRenderer({ canvas: lienzo, antialias: true, alpha: true });
    this.#render.outputColorSpace = SRGBColorSpace;
    this.#render.toneMapping = ACESFilmicToneMapping;
    this.#render.shadowMap.enabled = true;
    this.#render.shadowMap.type = PCFShadowMap;
    this.#suelo = new Mesh(
      G.tubo(),
      new MeshStandardMaterial({ color: MATERIAL.metalOscuro, roughness: 0.5 })
    );
    this.#suelo.scale.set(0.95, 0.06, 0.95);
    this.#suelo.position.y = -0.03;
    this.#suelo.receiveShadow = true;
    const luz = new DirectionalLight(MATERIAL.foco, 2.6);
    luz.position.set(-2, 3.5, 4);
    luz.castShadow = true;
    luz.shadow.mapSize.set(1024, 1024);
    luz.shadow.bias = -0.0006;
    luz.shadow.normalBias = 0.012;
    Object.assign(luz.shadow.camera, { left: -1.5, right: 1.5, top: 1.6, bottom: -1.6 });
    const contra = new DirectionalLight(MATERIAL.estrella, 1.6);
    contra.position.set(3, 2.5, -3);
    this.#escena.add(
      this.#suelo,
      luz,
      contra,
      new HemisphereLight(MATERIAL.estrella, MATERIAL.metalOscuro, 1.3)
    );
    this.#reflejos = entorno(
      this.#render,
      ESTUDIO.map((c) => new Color(c))
    );
    this.#escena.environment = this.#reflejos.textura;
    this.#escena.environmentIntensity = 0.45;
    this.#camara.position.set(0, 1.4, 4.3);
    this.#camara.lookAt(0, 0.98, 0);
  }

  medir(ancho: number, alto: number) {
    this.#render.setPixelRatio(Math.min(2, devicePixelRatio));
    this.#render.setSize(Math.max(1, ancho), Math.max(1, alto), false);
    this.#camara.aspect = Math.max(1, ancho) / Math.max(1, alto);
    this.#camara.updateProjectionMatrix();
  }

  /** Al arrastrar un mando llegan muchos cambios: se viste una vez por fotograma. */
  vestir(m: MusicoEscena, luz: string) {
    this.#pendiente = { m, luz };
  }

  #cambiarse({ m, luz }: { m: MusicoEscena; luz: string }) {
    this.#llega?.soltar();
    const nuevo = new Personaje(m, 0);
    this.#llega = nuevo;
    (this.#suelo.material as MeshStandardMaterial).color = new Color(luz).multiplyScalar(0.12);
    void nuevo.listo
      .then(() => {
        if (this.#llega !== nuevo) return;
        this.#llega = null;
        this.#sacar();
        this.#personaje = nuevo;
        this.#escena.add(nuevo.grupo);
        // La batería se ve mejor un poco más lejos.
        this.#camara.position.z = m.papel === 'bateria' ? 5.4 : 4.3;
        // Al recorrer la galería no se quedan todos en la tarjeta.
        soltarPersonas(new Set([m.persona]));
      })
      .catch(() => undefined);
  }

  #sacar() {
    this.#personaje?.grupo.removeFromParent();
    this.#personaje?.soltar();
    this.#personaje = null;
  }

  /** Un fotograma. Con `quieto` posa sin bailar. */
  pintar(dt: number, quieto: boolean) {
    if (this.#pendiente) this.#cambiarse(this.#pendiente);
    this.#pendiente = null;
    this.#t += quieto ? 0 : dt;
    const t = this.#t;
    const c = cuadroDePrueba(t, dt, quieto);
    this.#personaje?.mover(c);
    if (this.#personaje)
      this.#personaje.grupo.rotation.y = this.giro + (quieto ? 0 : Math.sin(t * 0.4) * 0.35);
    this.#render.render(this.#escena, this.#camara);
  }

  soltar() {
    this.#llega?.soltar();
    this.#llega = null;
    this.#sacar();
    soltarArbol(this.#escena);
    this.#reflejos.soltar();
    soltarPersonas();
    soltarMallas();
    soltarPiezas();
    this.#render.dispose();
    this.#render.forceContextLoss();
  }
}
