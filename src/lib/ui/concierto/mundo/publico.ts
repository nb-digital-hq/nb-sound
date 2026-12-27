/**
 * El público: cada quien con su aspecto y su sitio. Llegan andando, saltan, dan
 * palmas, encienden la linterna en las baladas y sueltan lo que sienten.
 */
import { MATERIAL, MUNDO, ROPA } from '../colores';
import { type Cuadro, deFiesta, empuje } from '../cuadro';
import { GENTE } from '../gente';
import { semilla } from '../propuesta';
import { dibujoDeGaleria } from './dibujo';
import { EMOTES, type Emote, globo } from './emotes';
import { ALTO, ANCHO, type Look, Muneco, PIE, type Pose, QUIETO } from './muneco';
import { BASE, BRILLO, escala, HONDA, LUZ, Pixeles, tinta } from './pixel';
import type { Caja, Recinto } from './recintos';
import type { Vista } from './vista';

/** Algo que se ordena por dónde pisa. */
export interface Cosa {
  pie: number;
  pintar(v: Vista): void;
}

type Gesto =
  | 'quieto'
  | 'rebote'
  | 'arriba'
  | 'arribaB'
  | 'palmaA'
  | 'palmaB'
  | 'luz'
  | 'luzB'
  | 'cartel'
  | 'cartelB'
  | 'subeA'
  | 'subeB'
  | 'bajaA'
  | 'bajaB'
  | 'frente'
  | 'frenteB';

const POSES: Record<Gesto, Partial<Pose>> = {
  quieto: {},
  rebote: { hunde: 3 },
  arriba: {
    manos: [
      [-15, -11],
      [15, -11]
    ]
  },
  arribaB: {
    hunde: 2,
    ladea: 1,
    manos: [
      [-13, -13],
      [16, -8]
    ]
  },
  palmaA: {
    manos: [
      [-14, -6],
      [14, -6]
    ]
  },
  palmaB: {
    hunde: 1,
    manos: [
      [-11, -10],
      [11, -10]
    ]
  },
  luz: {
    ladea: -1,
    manos: [
      [-11, 17],
      [14, -12]
    ]
  },
  luzB: {
    ladea: 1,
    manos: [
      [-11, 17],
      [16, -11]
    ]
  },
  cartel: {
    manos: [
      [-13, -12],
      [13, -12]
    ]
  },
  cartelB: {
    hunde: 2,
    manos: [
      [-13, -12],
      [13, -12]
    ]
  },
  subeA: {
    paso: 0.25,
    manos: [
      [-12, 14],
      [9, 17]
    ]
  },
  subeB: {
    paso: 0.75,
    manos: [
      [-10, 17],
      [11, 14]
    ]
  },
  bajaA: {
    paso: 0.25,
    manos: [
      [-12, 14],
      [9, 17]
    ]
  },
  bajaB: {
    paso: 0.75,
    manos: [
      [-10, 17],
      [11, 14]
    ]
  },
  frente: {},
  frenteB: { hunde: 1, cabeza: [0, 1] }
};
const DE_FRENTE = new Set<Gesto>(['bajaA', 'bajaB', 'frente', 'frenteB']);
const CON_LUZ = new Set<Gesto>(['luz', 'luzB']);

/** Un dibujo sin su margen, y dónde cae respecto a los pies: así no se recorre lo vacío. */
interface Recorte {
  d: Pixeles;
  dx: number;
  dy: number;
}

function ajustar(p: Pixeles): Recorte {
  let [x0, y0, x1, y1] = [p.w, p.h, 0, 0];
  p.v.forEach((c, k) => {
    if (!c) return;
    const [x, y] = [k % p.w, Math.floor(k / p.w)];
    [x0, y0, x1, y1] = [Math.min(x0, x), Math.min(y0, y), Math.max(x1, x), Math.max(y1, y)];
  });
  return { d: p.recortar(x0, y0, x1 - x0 + 1, y1 - y0 + 1), dx: x0 - PIE[0], dy: y0 - PIE[1] };
}
/** Dibujos nuevos por fotograma: así nadie nota que se hacen. */
const POR_CUADRO = 7;
let quedan = 0;

/** Un aspecto y sus dibujos, que se hacen cuando hacen falta. */
class Traje {
  readonly #m: Muneco;
  readonly #hechos = new Map<Gesto, Recorte>();

  constructor(
    look: Look,
    readonly cual: number
  ) {
    this.#m = new Muneco(look);
  }

  ver(g: Gesto): Recorte {
    const ya = this.#hechos.get(g);
    if (ya) return ya;
    const quieto = this.#hechos.get('quieto');
    if (quieto && quedan <= 0) return quieto;
    quedan -= 1;
    const p = new Pixeles(ANCHO, ALTO);
    const q = { ...QUIETO, ...POSES[g] };
    if (DE_FRENTE.has(g)) this.#m.frente(p, q);
    else this.#m.espalda(p, q);
    if (CON_LUZ.has(g)) telefono(p, q);
    if (g === 'cartel' || g === 'cartelB') cartel(p, this.cual, g === 'cartelB' ? 2 : 0);
    p.contornear();
    const l = ajustar(p);
    this.#hechos.set(g, l);
    return l;
  }
}

function telefono(p: Pixeles, q: Pose) {
  const [x, y] = [
    PIE[0] + Math.round(q.ladea) + q.manos[1][0] - 2,
    PIE[1] - 29 + q.manos[1][1] - 6
  ];
  p.caja(x, y, 4, 6, escala(MATERIAL.metalOscuro)[BASE]);
  p.caja(x + 1, y + 1, 2, 2, tinta(MATERIAL.linterna));
}

const DIBUJOS_CARTEL = [
  [' aa aa ', 'aaaaaaa', 'aaaaaaa', ' aaaaa ', '  aaa  ', '   a   '],
  ['   a   ', '   a   ', 'aaaaaaa', ' aaaaa ', ' aa aa ', 'a     a'],
  ['   aaaa', '   a  a', '   a  a', ' aaa aa', ' aa aaa', '    aa ']
] as const;

function cartel(p: Pixeles, cual: number, baja: number) {
  const fondo = escala(MUNDO.confeti[cual % MUNDO.confeti.length] as string);
  const [x, y] = [PIE[0] - 14, 4 + baja];
  p.caja(x, y, 28, 17, fondo[BASE]);
  p.caja(x, y, 28, 1, fondo[LUZ]);
  p.caja(x, y + 16, 28, 1, fondo[HONDA]);
  const e = escala(cual % 2 ? MATERIAL.negro : MATERIAL.hueso);
  p.patron(x + 11, y + 5, DIBUJOS_CARTEL[cual % 3] as readonly string[], {
    a: e[cual % 2 ? BASE : BRILLO]
  });
  for (const k of [4, 21]) p.caja(x + k, y + 8, 3, 1, e[BASE]);
}

const dentro = (x: number, y: number, [a, b, w, h]: Caja) =>
  x >= a && x < a + w && y >= b && y < b + h;

/** Los asientos del teatro, o los sitios de pie, con algo de desorden. */
export function sitiosDe(r: Recinto, azar: () => number): (readonly [number, number])[] {
  const { zona, hueco, libres } = r.publico;
  const [x0, y0, w, h] = zona;
  const v: (readonly [number, number])[] = [];
  const sentados = r.tipo === 'teatro';
  for (let y = y0 + 6, fila = 0; y < y0 + h; y += hueco[1], fila++) {
    for (let x = x0 + (sentados ? 6 : (fila % 2) * (hueco[0] / 2)); x < x0 + w; x += hueco[0]) {
      const s = sentados
        ? ([x, y + 9] as const)
        : ([Math.round(x + azar() * 8 - 4), Math.round(y + azar() * 8 - 4)] as const);
      if (!libres.some((l) => dentro(s[0], s[1], l))) v.push(s);
    }
  }
  return v;
}

class Espectador implements Cosa {
  x: number;
  y: number;
  gesto: Gesto = 'quieto';
  alza = 0;
  /** Lo que tarda en llegar; cuando ya está, 0. */
  espera = 0;
  emote: { que: Emote; edad: number } | null = null;
  readonly ganas: number;
  readonly desfase: number;
  readonly lleva: 'cartel' | null;
  #pasos = 0;

  constructor(
    readonly traje: Traje,
    readonly casa: readonly [number, number],
    azar: () => number,
    readonly sentado: boolean
  ) {
    [this.x, this.y] = casa;
    this.ganas = azar();
    this.desfase = azar();
    this.lleva = azar() > 0.965 ? 'cartel' : null;
  }

  get pie(): number {
    return this.y;
  }

  get luce(): boolean {
    return CON_LUZ.has(this.gesto);
  }

  /** Anda hacia un sitio; dice si ya está. */
  andar(x: number, y: number, dt: number): boolean {
    const [dx, dy] = [x - this.x, y - this.y];
    const d = Math.hypot(dx, dy);
    const v = (70 + this.ganas * 45) * dt;
    if (d <= v) {
      [this.x, this.y] = [x, y];
      return true;
    }
    this.x += (dx / d) * v;
    this.y += (dy / d) * v;
    this.#pasos += dt * 5;
    const par = this.#pasos % 1 < 0.5;
    if (dy > 0) this.gesto = par ? 'bajaA' : 'bajaB';
    else this.gesto = par ? 'subeA' : 'subeB';
    this.alza = par ? 1 : 0;
    return false;
  }

  pintar(v: Vista) {
    if (this.espera > 0) return;
    const [a, b] = [Math.round(this.x), Math.round(this.y)];
    const hunde = this.sentado && this.y === this.casa[1] ? 12 - Math.min(12, this.alza * 4) : 0;
    if (!this.sentado) v.sombra(a, b);
    const l = this.traje.ver(this.gesto);
    v.pon(l.d, a + l.dx, b + l.dy + (hunde || -this.alza), l.d.h - hunde);
    if (this.sentado && this.y === this.casa[1]) v.pon(butaca(), a - 11, b - 13);
  }

  pintarEmote(v: Vista) {
    const e = this.emote;
    if (!e || this.espera > 0) return;
    const sube = Math.min(1, e.edad * 7);
    const bote = Math.round(Math.sin(e.edad * 6) * 1.2);
    v.pon(globo(e.que), Math.round(this.x) - 9, Math.round(this.y - 78 - sube * 6) + bote);
  }
}

let asiento: Pixeles | null = null;
/** El respaldo que tapa a quien se sienta. */
function butaca(): Pixeles {
  if (!asiento) {
    const p = new Pixeles(22, 14);
    const b = escala(MUNDO.butaca);
    p.caja(1, 2, 20, 11, b[HONDA]);
    p.caja(2, 1, 18, 9, b[BASE]);
    p.caja(3, 1, 16, 1, b[LUZ]);
    p.contornear();
    asiento = p;
  }
  return asiento;
}

const GENTIO: Record<Recinto['tipo'], number> = { club: 90, teatro: 170, estadio: 260 };

export class Publico {
  readonly todos: Espectador[] = [];
  readonly #azar: () => number;
  readonly #trajes: Traje[];
  #empezado = false;
  #proximo = 0;
  #contento = 0;
  /** La canción se escucha en silencio. */
  #callado = false;

  constructor(readonly r: Recinto) {
    this.#azar = semilla(`publico ${r.tipo}`);
    const azar = this.#azar;
    this.#trajes = Array.from({ length: 34 }, (_, i) => {
      const quien = GENTE[(i * 7) % GENTE.length] as (typeof GENTE)[number];
      return new Traje(dibujoDeGaleria(quien, semilla(`espectador ${i}`)), i);
    });
    const sitios = sitiosDe(r, azar);
    const cabe = Math.min(1, GENTIO[r.tipo] / sitios.length) * 0.94;
    for (const s of sitios) {
      if (azar() > cabe) continue;
      const t = this.#trajes[Math.floor(azar() * this.#trajes.length)] as Traje;
      this.todos.push(new Espectador(t, s, azar, r.tipo === 'teatro'));
    }
  }

  /** Alguien de la fiesta reaccionó: salta el público entero. */
  animar() {
    // En una canción que se escucha callados, lo sienten, pero no saltan.
    if (!this.#callado) this.#contento = 2.4;
    for (let i = 0; i < 9; i++) this.#sentir('corazon');
  }

  /** Menos gente, para un equipo que no llega. */
  aclarar() {
    for (let i = this.todos.length - 1; i >= 0; i -= 2) this.todos.splice(i, 1);
  }

  mover(c: Cuadro) {
    quedan = POR_CUADRO;
    if (!this.#empezado) this.#llegar(c);
    this.#contento = Math.max(0, this.#contento - c.dt);
    const manos = empuje(c, 0.62, 0.2) * (0.5 + 0.5 * c.energia);
    this.#callado = c.silencio;
    for (const e of this.todos) {
      if (e.espera > 0) e.espera -= c.dt;
      else if (this.#seVa(e, c)) continue;
      else if (e.andar(e.casa[0], e.casa[1], c.dt)) this.#sentirse(e, c, manos);
      if (e.emote) {
        e.emote.edad += c.dt;
        if (e.emote.edad > 1.9) e.emote = null;
      }
    }
    if (!c.silencio) this.#expresar(c);
  }

  /** De vez en cuando, a alguien se le nota lo que siente. */
  #expresar(c: Cuadro) {
    this.#proximo -= c.dt * (c.toca ? 0.4 + c.energia : 0.9);
    if (this.#proximo > 0) return;
    this.#proximo = 0.25 + this.#azar() * 0.7;
    this.#sentir(this.#que(c));
  }

  /** Si se abren puertas ahora, la mitad ya está dentro y el resto va llegando. */
  #llegar(c: Cuadro) {
    this.#empezado = true;
    if (c.fase !== 'apertura' || c.restan < 3) return;
    for (const e of this.todos) {
      if (e.ganas > 0.5) continue;
      const puerta = this.r.puertas[Math.floor(e.desfase * this.r.puertas.length)] ?? [0, 0];
      e.x = puerta[0] + (e.ganas - 0.25) * 30;
      e.y = this.r.alto + 4;
      e.espera = e.ganas * 2 * (c.restan - 3);
    }
  }

  #seVa(e: Espectador, c: Cuadro): boolean {
    if (c.fase !== 'final' || c.restan > 4 || e.ganas > 0.4) return false;
    const puerta = this.r.puertas[Math.floor(e.desfase * this.r.puertas.length)] ?? [0, 0];
    e.andar(puerta[0], this.r.alto + 90, c.dt);
    return true;
  }

  #sentirse(e: Espectador, c: Cuadro, manos: number) {
    e.alza = 0;
    if (this.#contento > 0 && e.ganas > 0.3) return this.#saltar(e, c.reloj * 2.4, 'arriba');
    if (!c.toca) return this.#sinCancion(e, c);
    if (c.silencio) return this.#escuchar(e, c);
    if (c.balada) {
      const mece = Math.sin((c.numeroPulso + c.pulso) * Math.PI * 0.5 + e.desfase) > 0;
      this.#linterna(e, e.ganas > 0.55, mece);
    } else if (e.lleva === 'cartel') e.gesto = c.pulso < 0.5 ? 'cartelB' : 'cartel';
    else if (e.ganas < manos) this.#saltar(e, c.pulso + e.desfase * 0.16, 'arriba');
    else if (c.momento === 'puente' && e.ganas > 0.5) this.#palmas(e, c);
    else e.gesto = c.pulso + e.desfase * 0.2 < 0.4 ? 'rebote' : 'quieto';
  }

  /** Quietos y mirando; de pie, alguna luz en alto que se mece despacio. */
  #escuchar(e: Espectador, c: Cuadro) {
    const mece = Math.sin(c.reloj * 0.7 + e.desfase * 2) > 0;
    this.#linterna(e, !e.sentado && e.ganas > 0.86, mece);
  }

  #linterna(e: Espectador, enciende: boolean, mece: boolean) {
    if (!enciende) e.gesto = 'quieto';
    else e.gesto = mece ? 'luz' : 'luzB';
  }

  #saltar(e: Espectador, fase: number, g: 'arriba') {
    const f = fase % 1;
    e.alza = Math.round(Math.max(0, Math.sin(f * Math.PI)) * (2 + e.ganas * 4));
    e.gesto = f < 0.55 ? g : 'arribaB';
  }

  #palmas(e: Espectador, c: Cuadro) {
    e.gesto = c.pulso + e.desfase * 0.1 < 0.35 ? 'palmaB' : 'palmaA';
  }

  #sinCancion(e: Espectador, c: Cuadro) {
    const v = (c.reloj * (2.6 + e.desfase * 1.4) + e.desfase * 5) % 1;
    const antes = v < 0.5;
    const palmas: Gesto = antes ? 'palmaA' : 'palmaB';
    if (c.fase === 'entre' || c.fase === 'final') {
      if (e.ganas > 0.8 && !c.ovacion) this.#saltar(e, v, 'arriba');
      else e.gesto = palmas;
      return;
    }
    if (c.fase !== 'bis') return this.#esperar(e, c, antes);
    if (e.ganas > 0.45) this.#linterna(e, true, antes);
    else e.gesto = palmas;
  }

  #esperar(e: Espectador, c: Cuadro, antes: boolean) {
    if (!this.#charla(e, c)) e.gesto = 'quieto';
    else e.gesto = antes ? 'frente' : 'frenteB';
  }

  /** Algunos charlan vueltos hacia atrás. */
  #charla(e: Espectador, c: Cuadro): boolean {
    return !e.sentado && e.ganas < 0.35 && Math.sin(c.reloj * 0.35 + e.desfase * 40) > 0.6;
  }

  #que(c: Cuadro): Emote {
    if (c.balada && c.toca) return this.#azar() > 0.4 ? 'corazon' : 'lagrima';
    if (c.fase === 'bis') return 'exclama';
    if (deFiesta(c)) return EMOTES[Math.floor(this.#azar() * 4)] ?? 'nota';
    return this.#azar() > 0.5 ? 'corazon' : 'risa';
  }

  #sentir(que: Emote) {
    const e = this.todos[Math.floor(this.#azar() * this.todos.length)];
    if (e && !e.emote && e.espera <= 0) e.emote = { que, edad: 0 };
  }
}

/** Quien trabaja en el concierto: seguridad, técnicos y quien sirve en la barra. */
export class Personal implements Cosa {
  readonly #t: Traje;
  #g: Gesto = 'frente';

  constructor(
    readonly x: number,
    readonly pie: number,
    look: Partial<Look>,
    readonly cual: number,
    readonly mira: 'frente' | 'quieto'
  ) {
    const quien = GENTE[(cual * 11 + 20) % GENTE.length] as (typeof GENTE)[number];
    this.#t = new Traje({ ...dibujoDeGaleria(quien, semilla(`personal ${cual}`)), ...look }, cual);
  }

  mover(c: Cuadro) {
    const respira = (c.reloj * 0.6 + this.cual * 0.3) % 1 < 0.5;
    if (this.mira === 'quieto') this.#g = respira ? 'quieto' : 'rebote';
    else this.#g = respira ? 'frente' : 'frenteB';
  }

  pintar(v: Vista) {
    v.sombra(this.x, this.pie);
    const l = this.#t.ver(this.#g);
    v.pon(l.d, this.x + l.dx, this.pie + l.dy);
  }
}

export function personalDe(r: Recinto): Personal[] {
  const guardia: Partial<Look> = {
    prenda: 0,
    arriba: MUNDO.chaleco,
    abajo: ROPA[0],
    bajo: 0,
    tocado: 1,
    colorTocado: ROPA[0],
    gafas: 0,
    mujer: false,
    peinado: 2
  };
  const tecnico: Partial<Look> = { prenda: 0, arriba: ROPA[0], abajo: ROPA[1], bajo: 0, tocado: 0 };
  if (r.tipo === 'club')
    return [new Personal(468, 318, { prenda: 1, arriba: ROPA[2], tocado: 0 }, 1, 'frente')];
  if (r.tipo === 'teatro')
    return [48, r.ancho - 48].map(
      (x, i) => new Personal(x, 300, { ...tecnico, prenda: 7, dentro: ROPA[2] }, i + 2, 'frente')
    );
  return [
    ...[190, 330, 640, 790].map((x, i) => new Personal(x, 328, guardia, i, 'frente')),
    ...[476, 506].map((x, i) => new Personal(x, 552, tecnico, i + 5, 'quieto'))
  ];
}
