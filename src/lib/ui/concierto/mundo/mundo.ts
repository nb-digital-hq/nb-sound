/**
 * El concierto en 2D: un recinto en píxeles visto desde arriba y de frente.
 *
 * Cada fotograma compone en memoria el trozo de mundo que se ve, le da su luz, lo sube
 * ampliado un número entero de veces y pone encima la pantalla gigante, en alta.
 */
import type { BandaConcierto, Escenario, MusicoEscena } from '#lib/bindings/index.ts';

import { MATERIAL } from '../colores';
import { type Cuadro, cantaEl } from '../cuadro';
import { type Formacion, TODOS } from '../formacion';
import { type Cartelera, LienzoPantalla } from '../lienzo';
import type { Motor } from '../motor';
import { Rotulo } from '../rotulo';
import { Musico } from './banda';
import { Camara } from './camara';
import { type Decorado, levantar } from './decorado';
import { Efectos } from './efectos';
import { Luces } from './luces';
import { tinta } from './pixel';
import { type Cosa, type Personal, Publico, personalDe } from './publico';
import { type Caja, RECINTOS, type Recinto } from './recintos';
import { MapaDeLuz, Vista } from './vista';

interface Montaje {
  r: Recinto;
  d: Decorado;
  /** Quienes están ahora en el escenario. */
  banda: Musico[];
  /** La banda de siempre, suba o no; el coro y las voces invitadas de esta canción. */
  fijos: Musico[];
  coro: Musico[];
  invitados: Musico[];
  publico: Publico;
  personal: Personal[];
  luces: Luces;
  efectos: Efectos;
  camara: Camara;
  pantalla: LienzoPantalla;
  objetos: Cosa[];
  colores: readonly [string, string];
}

/** Una vista con el lienzo por el que se sube. */
class Capa {
  readonly p: Vista;
  readonly #x: CanvasRenderingContext2D;

  constructor(w: number, h: number) {
    this.p = new Vista(w, h);
    const x = document.createElement('canvas').getContext('2d');
    if (!x) throw new Error('sin lienzo');
    this.#x = x;
    [x.canvas.width, x.canvas.height] = [w, h];
  }

  mide(w: number, h: number): boolean {
    return this.p.w === w && this.p.h === h;
  }

  subir(): HTMLCanvasElement {
    this.#x.putImageData(this.p.datos, 0, 0);
    return this.#x.canvas;
  }
}

/** Lado del recorte de la cara para las pantallas de los lados. */
const CARA = 33;

/** La franja del nombre, en píxeles: el doble de fina que el mundo, para que se lea. */
const ROTULO = [132, 34] as const;

/** La trama de los puntos de luz de una pantalla. */
function trama(x: CanvasRenderingContext2D, celda: number): CanvasPattern | null {
  const l = document.createElement('canvas');
  l.width = l.height = celda;
  const p = l.getContext('2d');
  if (!p) return null;
  p.fillStyle = MATERIAL.sombra;
  p.fillRect(celda - 1, 0, 1, celda);
  p.fillRect(0, celda - 1, celda, 1);
  return x.createPattern(l, 'repeat');
}

/** Un mundo de píxeles se ve igual a treinta por segundo, y el equipo lo agradece. */
const CADA_SEG = 1 / 31;
/** Con cuánto retraso medio se considera que el equipo no llega. */
const LENTO_SEG = 1 / 20;

export class Concierto2D implements Motor {
  calma = false;
  readonly #x: CanvasRenderingContext2D;
  readonly #luz = new MapaDeLuz();
  #vista = new Capa(1, 1);
  /** Lo que se ve de los haces y de la gente por delante de la pantalla gigante. */
  #haces = new Capa(1, 1);
  #delante = new Capa(1, 1);
  #cara = new Capa(CARA, CARA);
  readonly #rotulo: Rotulo;
  readonly #familia: string;
  #m: Montaje | null = null;
  #invitados: readonly MusicoEscena[] = [];
  #formacion: Formacion = TODOS;
  #sigue = 0;
  #trama: { celda: number; patron: CanvasPattern | null } = { celda: 0, patron: null };
  #lentos = 0;
  #vistos = 0;
  #clara = false;
  #debe = 0;
  #visto = 0;

  constructor(lienzo: HTMLCanvasElement) {
    const x = lienzo.getContext('2d', { alpha: false });
    if (!x) throw new Error('sin lienzo');
    this.#x = x;
    this.#familia = getComputedStyle(lienzo).fontFamily || 'sans-serif';
    this.#rotulo = new Rotulo(...ROTULO, true, this.#familia);
  }

  get camara(): Camara | null {
    return this.#m?.camara ?? null;
  }

  medir(ancho: number, alto: number) {
    const k = devicePixelRatio;
    const l = this.#x.canvas;
    const [w, h] = [Math.max(1, Math.round(ancho * k)), Math.max(1, Math.round(alto * k))];
    if (l.width !== w || l.height !== h) [l.width, l.height] = [w, h];
    this.#m?.camara.medir(this.#x.canvas.width, this.#x.canvas.height);
  }

  async montar(tipo: Escenario, banda: BandaConcierto) {
    const antes = this.#m?.camara;
    const r = RECINTOS[tipo];
    const d = levantar(r);
    const luces = new Luces(r, banda.colores);
    const camara = new Camara(r);
    camara.medir(this.#x.canvas.width, this.#x.canvas.height);
    if (antes) camara.heredar(antes);
    const puestos = new Set<string>();
    const publico = new Publico(r);
    if (this.#clara) publico.aclarar();
    this.#m = {
      r,
      d,
      invitados: [],
      coro: [],
      banda: [],
      fijos: banda.miembros
        // Uno por papel: dos baterías no caben en el mismo sitio.
        .filter((m) => !puestos.has(m.papel) && puestos.add(m.papel))
        .map((m) => new Musico(m, r, 0, r.sitios[m.papel])),
      publico,
      personal: personalDe(r),
      luces,
      efectos: new Efectos(r),
      camara,
      pantalla: new LienzoPantalla(r.pantalla[2] / r.pantalla[3]),
      objetos: d.objetos.map((o) => ({
        pie: o.pie,
        pintar: (v: Vista) => v.pon(o.dibujo, o.x, o.y)
      })),
      colores: [luces.color(0), luces.color(1)]
    };
    this.#ensayar();
    this.#repartir(false);
  }

  formar(que: Formacion) {
    this.#formacion = que;
    this.#ensayar();
    this.#componer();
  }

  /** El coro que esta canción trae en vez de instrumentos. */
  #ensayar() {
    const m = this.#m;
    if (m)
      m.coro = this.#formacion.coro.map((c) => new Musico(c.quien, m.r, 0, m.r.sitios[c.sitio]));
  }

  #componer() {
    const m = this.#m;
    if (!m) return;
    const suben = m.fijos.filter((b) => !this.#formacion.callan.includes(b.papel));
    m.banda = [...suben, ...m.coro, ...m.invitados];
    for (const b of suben) b.acompanado = m.invitados.length > 0;
  }

  invitar(quienes: readonly MusicoEscena[]) {
    if (quienes === this.#invitados) return;
    this.#invitados = quienes;
    this.#repartir(true);
  }

  /** Quien da el concierto, en el centro; quienes invita, a sus lados. */
  #repartir(entran: boolean) {
    const m = this.#m;
    if (!m) return;
    const [x, y] = m.r.sitios.voz;
    const hueco = Math.min(54, m.r.tarima[2] / 7);
    m.invitados = this.#invitados.map((que, k) => {
      const lado = k % 2 ? -1 : 1;
      const donde = [x + lado * hueco * (1 + (k >> 1)), y - 3] as const;
      const n = new Musico({ ...que, papel: 'voz' }, m.r, k + 1, donde);
      const [tx, , tw] = m.r.tarima;
      if (entran) n.entrar(lado > 0 ? tx + tw - 14 : tx + 14);
      return n;
    });
    this.#componer();
  }

  animar() {
    this.#m?.publico.animar();
  }

  /** A quien siguen el cañón, la cámara y las pantallas de los lados. */
  #protagonista(m: Montaje, c: Cuadro): Musico | undefined {
    const voces = m.banda.filter((b) => b.papel === 'voz');
    const suena = c.cantan
      ? voces.find((b) => c.cantan?.[0] === b.sitio)
      : voces.find((b) => cantaEl(c, b.sitio) > 0.05);
    if (suena) this.#sigue = suena.sitio;
    return suena ?? voces.find((b) => b.sitio === this.#sigue) ?? voces[0] ?? m.banda[0];
  }

  pintar(c: Cuadro, que: Cartelera) {
    const m = this.#m;
    if (!m) return;
    this.#debe += c.dt;
    const ahora = performance.now() / 1000;
    if (ahora - this.#visto < CADA_SEG - 0.004) return;
    this.#visto = ahora;
    c.dt = Math.min(0.1, this.#debe);
    this.#debe = 0;
    m.luces.calma = m.efectos.calma = this.calma;
    const canta = this.#protagonista(m, c);
    for (const b of m.banda) {
      b.mira = canta && b !== canta && canta.canta > 0.1 && c.compas % 4 === 3 ? canta.x : null;
      b.mover(c);
    }
    if (canta) m.luces.seguido = [canta.x, canta.y];
    m.luces.mover(c);
    m.efectos.mover(c);
    m.publico.mover(c);
    for (const p of m.personal) p.mover(c);
    m.pantalla.mover(c, que, m.colores, this.#familia);
    this.#nombrar(m, c, que, canta);
    m.camara.mover(c, canta ? [canta, ...m.banda] : m.banda, this.calma);

    const { width: W, height: H } = this.#x.canvas;
    const E = m.camara.escala;
    const [vx, vy] = m.camara.vista;
    const [ix, iy] = [Math.floor(vx), Math.floor(vy)];
    const [w, h] = [Math.ceil(W / E) + 1, Math.ceil(H / E) + 1];
    const linternas = m.publico.todos
      .filter((e) => e.luce && e.espera <= 0)
      .map((e) => [e.x + 13, e.y - e.alza - 44] as const);
    if (!this.#vista.mide(w, h)) this.#vista = new Capa(w, h);
    const v = this.#vista.p;
    [v.ox, v.oy] = [ix, iy];
    this.#mundo(m, v);
    m.luces.mapa(this.#luz, v, c, m.d, m.efectos, linternas);
    this.#luz.alumbrar(v);
    // Antes de los haces: quien está delante de la pantalla los recibe con ella.
    const tapan = this.#quienTapa(m, v);
    for (const e of m.publico.todos) e.pintarEmote(v);
    m.efectos.pintar(v, true);
    m.luces.haces(v, m.d, c, linternas);

    const [ox, oy] = [-Math.round((vx - ix) * E), -Math.round((vy - iy) * E)];
    const x = this.#x;
    x.imageSmoothingEnabled = false;
    x.drawImage(this.#vista.subir(), ox, oy, w * E, h * E);
    const lugar = ([a, b, p, q]: Caja): Caja => [
      (a - ix) * E + ox,
      (b - iy) * E + oy,
      p * E,
      q * E
    ];
    this.#pantallas(m, canta, lugar, E);
    if (tapan) x.drawImage(this.#delante.subir(), ...lugar(m.r.pantalla));
    const alto = m.r.pantalla[1] + m.r.pantalla[3];
    if (alto < iy) return;
    const f = this.#haces.p;
    f.v.fill(0xff000000);
    [f.ox, f.oy] = [m.r.pantalla[0], m.r.pantalla[1]];
    m.luces.haces(f, m.d, c, []);
    x.globalCompositeOperation = 'lighter';
    x.drawImage(this.#haces.subir(), ...lugar(m.r.pantalla));
    x.globalCompositeOperation = 'source-over';
  }

  /** El mundo sin luz: suelo, gente por orden de cercanía y lo que cuelga delante. */
  #mundo(m: Montaje, v: Vista) {
    v.fondo(m.d.fondo);
    const cosas: Cosa[] = [...m.objetos, ...m.banda, ...m.personal, ...m.publico.todos];
    const seVe = cosas.filter((k) => k.pie > v.oy - 20 && k.pie < v.oy + v.h + 100);
    seVe.sort((a, b) => a.pie - b.pie);
    for (const k of seVe) k.pintar(v);
    m.efectos.pintar(v, false);
    if (m.d.delante) v.pon(m.d.delante, 0, 0);
  }

  #pantallas(m: Montaje, canta: Musico | undefined, lugar: (c: Caja) => Caja, E: number) {
    const x = this.#x;
    x.imageSmoothingEnabled = true;
    x.imageSmoothingQuality = 'high';
    x.drawImage(m.pantalla.lienzo, ...lugar(m.r.pantalla));
    x.imageSmoothingEnabled = false;
    if (canta && m.r.laterales.length > 0) {
      const p = this.#cara.p;
      p.v.fill(tinta(m.colores[1]));
      const [cx, cy] = canta.cara;
      p.pon(canta.dibujo, 6 - cx, 7 - cy);
      const cara = this.#cara.subir();
      for (const l of m.r.laterales) x.drawImage(cara, ...lugar(l));
      this.#nombre(m, lugar);
    }
    const celda = Math.max(2, Math.round(E / 2));
    if (this.#trama.celda !== celda) this.#trama = { celda, patron: trama(x, celda) };
    if (!this.#trama.patron) return;
    x.globalAlpha = 0.3;
    x.fillStyle = this.#trama.patron;
    for (const l of [m.r.pantalla, ...m.r.laterales]) x.fillRect(...lugar(l));
    x.globalAlpha = 1;
  }

  #nombrar(m: Montaje, c: Cuadro, que: Cartelera, canta: Musico | undefined) {
    const voz = canta?.papel === 'voz' ? que.voces[canta.sitio] : undefined;
    this.#rotulo.mover(c.dt, voz?.nombre ?? '', voz?.color ?? m.colores[0]);
  }

  /** El nombre de quien canta, al pie de las pantallas de los lados. */
  #nombre(m: Montaje, lugar: (c: Caja) => Caja) {
    if (this.#rotulo.alfa <= 0) return;
    const x = this.#x;
    x.globalAlpha = this.#rotulo.alfa;
    for (const [a, b, w, h] of m.r.laterales) {
      const alto = (w * ROTULO[1]) / ROTULO[0];
      x.drawImage(this.#rotulo.lienzo, ...lugar([a, b + h - alto, w, alto]));
    }
    x.globalAlpha = 1;
  }

  /** Aparta a quien queda delante de la pantalla, ya con su luz; dice si hay alguien. */
  #quienTapa(m: Montaje, v: Vista): boolean {
    const [a, b, w, h] = m.r.pantalla;
    if (!this.#delante.mide(w, h)) {
      this.#delante = new Capa(w, h);
      this.#haces = new Capa(w, h);
    }
    const p = this.#delante.p;
    [p.ox, p.oy] = [a, b];
    const tapan = m.banda.filter(({ esquina: [x, y], dibujo: d }) => {
      return y < b + h && x < a + w && x + d.w > a;
    });
    if (tapan.length === 0) return false;
    p.limpiar();
    for (const k of tapan) p.pon(k.dibujo, ...k.esquina);
    for (let k = 0; k < p.v.length; k++)
      if (p.v[k]) p.v[k] = v.en(a + (k % w) - v.ox, b + Math.floor(k / w) - v.oy);
    return true;
  }

  /** Si el equipo no llega ni así, se queda la mitad del público. */
  vigilar(dt: number): boolean {
    if (dt > 0.25 || this.#clara) return false;
    this.#vistos += 1;
    this.#lentos += dt > LENTO_SEG ? 1 : 0;
    if (this.#vistos < 90) return false;
    if (this.#lentos > 60) {
      this.#clara = true;
      this.#m?.publico.aclarar();
    }
    this.#vistos = this.#lentos = 0;
    return false;
  }

  soltar() {
    this.#m = null;
    this.#vista = this.#haces = this.#delante = new Capa(1, 1);
  }
}
