/** El concierto entero en 3D: junta recinto, banda, luces, público y pantalla. */
import {
  CanvasTexture,
  Color,
  FogExp2,
  Mesh,
  MeshBasicMaterial,
  PCFShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  PointLight,
  Scene,
  SRGBColorSpace,
  Vector2,
  Vector3,
  WebGLRenderer,
  WebGLRenderTarget
} from 'three';

import type { BandaConcierto, Escenario, MusicoEscena, PapelBanda } from '#lib/bindings/index.ts';

import { MATERIAL } from '../colores';
import { type Cuadro, cantaEl } from '../cuadro';
import { type Formacion, TODOS } from '../formacion';
import type { Cartelera } from '../lienzo';
import type { Motor } from '../motor';
import { Rotulo } from '../rotulo';
import { Paso, separar, sueloDe } from './andar';
import { Camara } from './camara';
import { Efectos } from './efectos';
import { entorno } from './entorno';
import { levantar } from './escenario';
import { Espejo } from './espejo';
import { soltarMallas } from './figura';
import { Luces } from './luces';
import { PantallaGigante } from './pantalla';
import { Personaje } from './personaje';
import { soltarArbol, soltarPiezas } from './piezas';
import { Publico, soltarPosturas } from './publico';
import { RECINTOS, type Recinto } from './recintos';
import { soltarPersonas } from './recursos';
import { Revelado } from './revelado';

export { cargarCuerpos } from './recursos';

/** De más a menos: resolución, gente, pantallas laterales, reflejos y sombras. */
const CALIDADES = [
  { pixeles: 1.5, gente: 1, laterales: true, espejo: true, sombras: true, muestras: 4 },
  { pixeles: 1, gente: 1, laterales: true, espejo: true, sombras: true, muestras: 2 },
  { pixeles: 0.85, gente: 0.6, laterales: true, espejo: false, sombras: true, muestras: 2 },
  { pixeles: 0.6, gente: 0.35, laterales: false, espejo: false, sombras: false, muestras: 0 }
] as const;

interface Montaje {
  r: Recinto;
  escena: Scene;
  /** Quienes están ahora en el escenario. */
  banda: Personaje[];
  /** La banda de siempre, suba o no; el coro y las voces invitadas de esta canción. */
  fijos: Personaje[];
  coro: Personaje[];
  invitados: Personaje[];
  luces: Luces;
  publico: Publico;
  pantalla: PantallaGigante;
  efectos: Efectos;
  camara: Camara;
  fuego: PointLight;
  laterales: Mesh[];
  /** El nombre de quien canta, al pie de cada pantalla de los lados. */
  nombre: { rotulo: Rotulo; textura: CanvasTexture; material: MeshBasicMaterial } | null;
  espejo: Espejo | null;
  brillos: ReturnType<typeof entorno>;
  colores: [Color, Color];
}

/** Hasta dónde se encoge la imagen antes de quitar cosas. */
const MINIMA = 0.7;
/** Lo que se deja pasar tras montar antes de juzgar el ritmo. */
const GRACIA_SEG = 3;
const cara = new Vector3();

const todos = (m: Montaje): Personaje[] => [...m.fijos, ...m.coro, ...m.invitados];

function quitar(m: Montaje, quienes: readonly Personaje[]) {
  for (const b of quienes) {
    m.escena.remove(b.grupo);
    b.soltar();
  }
}
const medida = new Vector2();

export class Concierto3D implements Motor {
  #render: WebGLRenderer;
  #m: Montaje | null = null;
  #cerca = new PerspectiveCamera(30, 5.4 / 8.2, 0.1, 80);
  #toma: WebGLRenderTarget | null = null;
  #revelado: Revelado;
  #ancho = 1;
  #alto = 1;
  #calidad: number;
  #lentos = 0;
  #sueltos = 0;
  /** Cuánto se encoge la imagen por dentro para no perder el ritmo. */
  #escala = 1;
  #holgados = 0;
  #n = 0;
  #gracia = GRACIA_SEG;
  #familia: string;
  #invitados: readonly MusicoEscena[] = [];
  #formacion: Formacion = TODOS;
  #sigue = 0;
  calma = false;

  constructor(lienzo: HTMLCanvasElement, calidad = 1) {
    this.#calidad = calidad;
    this.#render = new WebGLRenderer({
      canvas: lienzo,
      antialias: false,
      powerPreference: 'high-performance'
    });
    this.#render.outputColorSpace = SRGBColorSpace;
    this.#render.shadowMap.type = PCFShadowMap;
    this.#render.shadowMap.autoUpdate = false;
    this.#render.info.autoReset = false;
    this.#revelado = new Revelado((CALIDADES[calidad] ?? CALIDADES[1]).muestras);
    this.#familia = getComputedStyle(lienzo).fontFamily || 'sans-serif';
  }

  get calidad() {
    return this.#calidad;
  }

  get camara(): Camara | null {
    return this.#m?.camara ?? null;
  }

  medir(ancho: number, alto: number) {
    this.#ancho = Math.max(1, ancho);
    this.#alto = Math.max(1, alto);
    const c = CALIDADES[this.#calidad] ?? CALIDADES[1];
    this.#render.setPixelRatio(Math.min(c.pixeles, devicePixelRatio * c.pixeles));
    this.#render.setSize(this.#ancho, this.#alto, false);
    const { x, y } = this.#render.getDrawingBufferSize(medida);
    this.#revelado.medir(Math.round(x * this.#escala), Math.round(y * this.#escala));
  }

  /** Hasta que la banda está vestida y las luces compiladas no hay nada que enseñar. */
  async montar(tipo: Escenario, banda: BandaConcierto) {
    this.#levantar(tipo, banda);
    const m = this.#m;
    if (!m) return;
    await Promise.all(todos(m).map((b) => b.listo.catch(() => undefined)));
    if (this.#m !== m) return;
    await this.#render.compileAsync(m.escena, m.camara.camara).catch(() => undefined);
    // Lo que tarda en cargar no dice nada de lo que el equipo puede.
    this.#lentos = this.#sueltos = 0;
    this.#gracia = GRACIA_SEG;
  }

  #levantar(tipo: Escenario, banda: BandaConcierto) {
    const antes = this.#m?.camara;
    this.#quitar();
    const r = RECINTOS[tipo];
    const c = CALIDADES[this.#calidad] ?? CALIDADES[1];
    const escena = new Scene();
    escena.background = new Color(MATERIAL.sombra);
    escena.fog = new FogExp2(MATERIAL.sombra, r.niebla);
    const escenario = levantar(r, banda.colores);
    this.#render.shadowMap.enabled = c.sombras;
    const luces = new Luces(r, banda.colores);
    luces.llevar(escenario);
    const puestos = new Set<PapelBanda>();
    const gente = banda.miembros
      // Uno por papel: dos baterías no caben en el mismo sitio.
      .filter((m) => !puestos.has(m.papel) && puestos.add(m.papel))
      .map((m, i) => {
        const n = new Personaje(m, i);
        const [x, y, z] = r.sitios[m.papel];
        n.sitio.set(x, r.tarima[0] + y, z);
        n.colocar();
        escena.add(n.grupo);
        return n;
      });
    const publico = new Publico(r, c.gente);
    const pantalla = new PantallaGigante(r, [luces.color(0), luces.color(1)]);
    const efectos = new Efectos(r);
    const fuego = new PointLight(MATERIAL.fuego, 0, 0, 1.2);
    fuego.position.set(0, r.tarima[0] + 3, 0.5);
    escena.add(escenario, luces.grupo, publico.grupo, pantalla.grupo, efectos.grupo);
    // Una luz apagada también cuesta: solo va donde hay fuego.
    if (r.pirotecnia) escena.add(fuego);
    const camara = new Camara(r);
    if (antes) camara.heredar(antes);
    const laterales = r.laterales.map((l) => {
      const m = new Mesh(
        new PlaneGeometry(l.ancho, l.alto),
        new MeshBasicMaterial({ color: MATERIAL.sombra, fog: false })
      );
      m.position.set(...l.centro);
      escena.add(m);
      return m;
    });
    let nombre: Montaje['nombre'] = null;
    if (laterales.length > 0) {
      nombre = this.#rotular(laterales);
      // Sin la toma de cerca, que cuesta, quedan del color del concierto.
      for (const m of laterales)
        (m.material as MeshBasicMaterial).color.copy(luces.color(1)).multiplyScalar(0.06);
    }
    if (laterales.length > 0 && c.laterales) {
      this.#toma = new WebGLRenderTarget(256, 389, { samples: 2 });
      for (const m of laterales) {
        const mat = m.material as MeshBasicMaterial;
        mat.map = this.#toma.texture;
        mat.color.setScalar(1);
      }
    }
    const brillos = entorno(
      this.#render,
      [0, 1, 2].map((i) => luces.color(i))
    );
    escena.environment = brillos.textura;
    escena.environmentIntensity = 0.32;
    const espejo = c.espejo ? new Espejo(r.tarima[0]) : null;
    const suelo = escenario.getObjectByName('suelo');
    if (espejo && suelo instanceof Mesh) espejo.poner(suelo, r.tipo === 'club' ? 0.7 : 1);
    // Lo que no se mueve no recalcula su sitio en cada fotograma.
    escenario.updateMatrixWorld(true);
    escenario.traverse((o) => {
      o.matrixAutoUpdate = o.matrixWorldAutoUpdate = false;
    });
    this.#m = {
      espejo,
      brillos,
      r,
      escena,
      banda: [],
      fijos: gente,
      coro: [],
      invitados: [],
      luces,
      publico,
      pantalla,
      efectos,
      camara,
      fuego,
      laterales,
      nombre,
      colores: [luces.color(0), luces.color(1)]
    };
    this.#lentos = this.#sueltos = 0;
    this.#ensayar();
    this.#repartir(true);
  }

  formar(que: Formacion) {
    this.#formacion = que;
    this.#ensayar();
    this.#componer();
  }

  /** El coro que esta canción trae en vez de instrumentos. */
  #ensayar() {
    const m = this.#m;
    if (!m) return;
    quitar(m, m.coro);
    m.coro = this.#formacion.coro.map(({ sitio, quien }, k) => {
      const n = new Personaje(quien, 20 + k);
      const [x, y, z] = m.r.sitios[sitio];
      n.sitio.set(x, m.r.tarima[0] + y, z);
      n.colocar();
      m.escena.add(n.grupo);
      return n;
    });
  }

  #componer() {
    const m = this.#m;
    if (!m) return;
    for (const b of m.fijos) b.grupo.visible = !this.#formacion.callan.includes(b.papel);
    m.banda = todos(m).filter((b) => b.grupo.visible);
  }

  /** Una franja en cada pantalla de los lados; se oculta con ella al grabar la toma. */
  #rotular(laterales: readonly Mesh[]): NonNullable<Montaje['nombre']> {
    const rotulo = new Rotulo(768, 200, false, this.#familia);
    const textura = new CanvasTexture(rotulo.lienzo);
    textura.colorSpace = SRGBColorSpace;
    const material = new MeshBasicMaterial({
      map: textura,
      transparent: true,
      opacity: 0,
      fog: false,
      toneMapped: false,
      depthWrite: false
    });
    for (const l of laterales) {
      const { width: w, height: h } = (l.geometry as PlaneGeometry).parameters;
      const alto = (w * rotulo.lienzo.height) / rotulo.lienzo.width;
      const m = new Mesh(new PlaneGeometry(w, alto), material);
      m.position.set(0, (alto - h) / 2, 0.06);
      l.add(m);
    }
    return { rotulo, textura, material };
  }

  /** Quienes cantan esta canción además de quien da el concierto. */
  invitar(quienes: readonly MusicoEscena[]) {
    if (quienes === this.#invitados) return;
    this.#invitados = quienes;
    this.#repartir(false);
  }

  /** Cada voz, a su franja del escenario; quien llega entra por un lado. */
  #repartir(yaEstan: boolean) {
    const m = this.#m;
    if (!m) return;
    const { r } = m;
    quitar(m, m.invitados);
    const suelo = sueloDe(r);
    const [, , z] = r.sitios.voz;
    const titular = m.fijos.find((b) => b.papel === 'voz');
    const total = this.#invitados.length + 1;
    const calle = (suelo.lado * 2) / total;
    // El titular en el centro, y los demás a un lado y a otro.
    const puestos = Array.from({ length: total }, (_, i) => -suelo.lado + calle * (i + 0.5)).sort(
      (a, b) => Math.abs(a) - Math.abs(b)
    );
    const colocar = (n: Personaje, i: number) => {
      const x = puestos[i] ?? 0;
      const antes = n.paso;
      const hueco = total > 1 ? Math.max(0.1, calle / 2 - 0.35) : calle / 2;
      n.paso = new Paso(suelo, { x, z }, [x - hueco, x + hueco], i === 0, `${r.tipo} voz ${i}`);
      if (antes) Object.assign(n.paso, { x: antes.x, z: antes.z });
    };
    if (titular) colocar(titular, 0);
    m.invitados = this.#invitados.map((que, k) => {
      const i = k + 1;
      const n = new Personaje({ ...que, papel: 'voz' }, 10 + i);
      n.voz = i;
      n.sitio.set(puestos[i] ?? 0, r.tarima[0], z);
      colocar(n, i);
      const lado = Math.sign(puestos[i] ?? 0) || 1;
      if (!yaEstan) n.paso?.entrar(lado * (r.tarima[1] / 2 - 0.4));
      n.colocar();
      m.escena.add(n.grupo);
      return n;
    });
    this.#componer();
  }

  /** Alguien de la fiesta reaccionó. */
  animar() {
    this.#m?.publico.animar();
  }

  pintar(c: Cuadro, que: Cartelera) {
    const m = this.#m;
    if (!m) return;
    m.luces.calma = m.efectos.calma = this.calma;
    separar(
      sueloDe(m.r),
      m.banda.map((b) => b.paso).filter((p) => p !== null)
    );
    for (const b of m.banda) b.mover(c);
    const canta = this.#protagonista(m, c);
    if (canta) {
      m.luces.seguido.copy(canta.cara(cara));
      m.publico.mira.copy(cara);
    }
    m.luces.mover(c);
    m.publico.mover(c, this.#alto, m.colores);
    m.efectos.mover(c, this.#alto, m.colores);
    m.fuego.intensity = 36 * m.efectos.llama;
    m.pantalla.mover(c, que, this.#familia);
    this.#nombrar(m, c, que, canta);
    const cam = m.camara.camara;
    cam.aspect = this.#ancho / this.#alto;
    m.camara.mover(c, canta ? [canta, ...m.banda] : m.banda, this.calma);
    // Sombras, reflejo y pantallas laterales se turnan: ninguno hace falta en cada fotograma.
    const turno = this.#n++ % 4;
    this.#render.info.reset();
    this.#render.shadowMap.needsUpdate = turno % 2 === 0;
    if (this.#toma && canta && turno === 1) this.#lateral(m, canta);
    m.publico.repartir(cam.position);
    if (turno === 3 || turno === 1)
      m.espejo?.pintar(this.#render, m.escena, cam, [m.publico.grupo, m.efectos.grupo]);
    this.#revelado.pintar(this.#render, m.escena, cam, c.reloj);
  }

  #nombrar(m: Montaje, c: Cuadro, que: Cartelera, canta: Personaje | undefined) {
    const n = m.nombre;
    if (!n) return;
    const voz = canta?.papel === 'voz' ? que.voces[canta.voz] : undefined;
    const color = voz?.color ?? m.colores[0].getStyle();
    if (n.rotulo.mover(c.dt, voz?.nombre ?? '', color)) n.textura.needsUpdate = true;
    n.material.opacity = n.rotulo.alfa;
    n.material.visible = n.rotulo.alfa > 0;
  }

  /** A quien siguen el foco, la cámara y el público: quien canta ahora. */
  #protagonista(m: Montaje, c: Cuadro): Personaje | undefined {
    const voces = m.banda.filter((b) => b.papel === 'voz');
    // Mientras nadie toma el relevo, sigue quien cantaba.
    const suena = c.cantan
      ? voces.find((b) => c.cantan?.[0] === b.voz)
      : voces.find((b) => cantaEl(c, b.voz) > 0.05);
    if (suena) this.#sigue = suena.voz;
    return suena ?? voces.find((b) => b.voz === this.#sigue) ?? voces[0] ?? m.banda[0];
  }

  /** Lo que se ve en las pantallas de los lados: quien canta, de cerca. */
  #lateral(m: Montaje, canta: Personaje) {
    canta.cara(cara);
    this.#cerca.position.set(cara.x + 0.5, cara.y - 0.05, cara.z + 3.1);
    this.#cerca.lookAt(cara.x, cara.y - 0.28, cara.z);
    for (const l of m.laterales) l.visible = false;
    m.publico.grupo.visible = false;
    this.#render.setRenderTarget(this.#toma);
    this.#render.render(m.escena, this.#cerca);
    this.#render.setRenderTarget(null);
    m.publico.grupo.visible = true;
    for (const l of m.laterales) l.visible = true;
  }

  /**
   * Cuida el ritmo: si el equipo no llega, primero encoge la imagen por dentro y solo
   * después baja la calidad. Devuelve si hay que volver a montar (cambian la gente o
   * los reflejos), para que quien llama lo haga donde no se note.
   */
  vigilar(dt: number): boolean {
    if (dt > 0.25) return false; // La ventana estuvo quieta: no cuenta.
    this.#gracia -= dt;
    if (this.#gracia > 0) return false;
    this.#lentos += dt > 1 / 34 ? 1 : 0;
    this.#sueltos += 1;
    if (this.#sueltos < 45) return false;
    const lentos = this.#lentos / this.#sueltos;
    this.#lentos = this.#sueltos = 0;
    if (lentos < 0.08) {
      // Con holgura durante un rato, recupera nitidez poco a poco.
      if (++this.#holgados >= 5 && this.#escala < 1) this.#encoger(this.#escala + 0.06);
      return false;
    }
    this.#holgados = 0;
    if (lentos < 0.4) return false;
    if (this.#escala > MINIMA) {
      this.#encoger(this.#escala - 0.1);
      return false;
    }
    return this.#bajar();
  }

  #encoger(escala: number) {
    this.#escala = Math.min(1, Math.max(MINIMA, escala));
    this.#holgados = 0;
    this.medir(this.#ancho, this.#alto);
  }

  #bajar(): boolean {
    if (this.#calidad >= CALIDADES.length - 1) return false;
    const antes = CALIDADES[this.#calidad];
    this.#calidad += 1;
    const ahora = CALIDADES[this.#calidad] ?? CALIDADES[1];
    if (antes?.muestras !== ahora.muestras) {
      this.#revelado.soltar();
      this.#revelado = new Revelado(ahora.muestras);
    }
    this.#encoger(0.9);
    return antes?.gente !== ahora.gente || antes.espejo !== ahora.espejo;
  }

  get datos() {
    const { calls, triangles } = this.#render.info.render;
    return {
      calls,
      triangles,
      calidad: this.#calidad,
      escala: this.#escala,
      plano: this.#m?.camara.plano ?? null
    };
  }

  #quitar() {
    const m = this.#m;
    if (!m) return;
    quitar(m, todos(m));
    m.publico.soltar();
    m.espejo?.soltar();
    m.brillos.soltar();
    soltarArbol(m.escena);
    m.pantalla.soltar();
    m.nombre?.textura.dispose();
    this.#toma?.dispose();
    this.#toma = null;
    this.#m = null;
  }

  soltar() {
    this.#quitar();
    soltarPiezas();
    soltarPosturas();
    soltarPersonas();
    soltarMallas();
    this.#revelado.soltar();
    this.#render.dispose();
    this.#render.forceContextLoss();
  }
}
