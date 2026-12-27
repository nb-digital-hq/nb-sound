/**
 * Un músico del concierto: una persona de la galería que se mueve con movimientos
 * capturados, sujeta su instrumento y canta. Mira hacia el público (+z); su derecha
 * es -x.
 */
import { Euler, Group, type Group as Grupo, Matrix4, Mesh, Quaternion, Vector3 } from 'three';

import type { MusicoEscena } from '#lib/bindings/index.ts';

import { type Cuadro, cantaEl, cantanCoros } from '../cuadro';
import { existe } from '../gente';
import type { Paso } from './andar';
import { mascara, mezclar, Pista, postura } from './baile';
import type { Esqueleto, Lado } from './esqueleto';
import { Figura, GESTOS, type GestoCara } from './figura';
import { gafasDeSol } from './gafas';
import { type Agarre, agarre, aLaBateria, aLasCuerdas, aLasTeclas, deCuerda, pisa } from './gestos';
import {
  type Bateria,
  bajo,
  baqueta,
  bateria,
  type Cuerdas,
  correa,
  guitarra,
  LARGO_MICRO,
  microfono,
  PARCHES,
  pieDeMicro,
  teclado
} from './instrumentos';
import { fundir, soltarArbol } from './piezas';
import { cargarPersona, type Persona } from './recursos';

const v = (x = 0, y = 0, z = 0) => new Vector3(x, y, z);
const COSTADOS: readonly Lado[] = ['R', 'L'];
const signo = (l: Lado) => (l === 'R' ? -1 : 1);

/** Acerca un número a otro: `rapidez` son las veces por segundo. */
const hacia = (de: number, a: number, dt: number, rapidez: number) =>
  de + (a - de) * (1 - Math.exp(-dt * rapidez));

type Vocal = 'a' | 'e' | 'i' | 'o' | 'u';
const VOCALES: readonly Vocal[] = ['a', 'e', 'o', 'a', 'i', 'e', 'o', 'a', 'u', 'e'];

/** Cómo es la figura una vez cargada, con lo que lleva encima. */
interface Cuerpo {
  figura: Figura;
  e: Esqueleto;
  boca: Vector3;
  /** El reposo sin nada en las manos, del que sale todo lo demás. */
  pie: Pista;
  baile: Pista;
  brazos: Pista;
  brazoL: Float32Array;
  brazoR: Float32Array;
  piernas: Float32Array;
  /** El instrumento de cuerda y dónde cuelga, en reposo. */
  cuerdas: Cuerdas | null;
  colgado: Matrix4;
  bateria: Bateria | null;
  /** Lo que ocupa del pecho a la cadera: medio ancho, medio fondo y entre qué alturas. */
  talle: { ancho: number; fondo: number; alto: number; bajo: number };
  /** Dónde están los pies en reposo. */
  planta: Record<Lado, { sitio: Vector3; giro: Quaternion }>;
}

export class Personaje {
  readonly grupo = new Group();
  readonly papel: MusicoEscena['papel'];
  /** Donde está el centro de su sitio. */
  readonly sitio = v();
  /** Por dónde anda, si no se queda en su sitio. */
  paso: Paso | null = null;
  /** Entre quienes cantan, cuál es: el 0 da el concierto. */
  voz = 0;
  /** Cuando ya está su figura. */
  readonly listo: Promise<void>;

  readonly #m: MusicoEscena;
  readonly #desfase: number;
  #c: Cuerpo | null = null;
  #soltado = false;
  #giro = 0;
  /** Cuánto anda, de 0 (quieto) a 1; y si va hacia atrás. */
  #anda = 0;
  #atras = false;
  #postura: Float32Array | null = null;
  #otra: Float32Array | null = null;
  /** Lo que baila, de 0 a 1, y lo que mandan los brazos sueltos. */
  #baila = 0;
  #suelta = 0;
  #aLaBoca = 1;
  #callada = 9;
  #manos: Record<Lado, Agarre> = { R: agarre(), L: agarre() };
  #boca = { abre: 0, silaba: 0, dura: 0.2, vocal: 'a' as Vocal, n: 0 };
  #cara: Record<GestoCara, number> = Object.fromEntries(GESTOS.map((g) => [g, 0])) as Record<
    GestoCara,
    number
  >;
  #mirada = { x: 0, y: 0, cambia: 0 };

  constructor(m: MusicoEscena, indice: number) {
    this.#m = m;
    this.papel = m.papel;
    this.#desfase = (indice * 0.37) % 1;
    this.grupo.scale.setScalar(m.altura);
    this.listo = cargarPersona(existe(m.persona)).then((p) => {
      if (!this.#soltado) this.#encarnar(p);
    });
  }

  #encarnar(p: Persona) {
    const m = this.#m;
    const figura = new Figura(p, {
      piel: m.piel,
      pelo: m.pelo,
      arriba: m.colorArriba,
      abajo: m.colorAbajo
    });
    const { e } = figura;
    const pista = (k: number) => new Pista(p.sexo, (this.#desfase + k) % 1);
    const c: Cuerpo = {
      figura,
      e,
      boca: figura.boca().sub(e.enReposo('Head')),
      pie: pista(0),
      baile: pista(0.3),
      brazos: pista(0.6),
      brazoL: mascara(p.sexo, 'brazoL'),
      brazoR: mascara(p.sexo, 'brazoR'),
      piernas: mascara(p.sexo, 'piernas'),
      cuerdas: null,
      colgado: new Matrix4(),
      bateria: null,
      talle: {
        ancho: figura.ancho(e.enReposo('Pelvis').y + 0.08) + 0.035,
        fondo: figura.frente(e.enReposo('Spine').y, 0.12) + 0.04,
        alto: e.enReposo('Spine2').y,
        bajo: e.enReposo('Pelvis').y - 0.12
      },
      planta: {
        R: { sitio: v(), giro: new Quaternion() },
        L: { sitio: v(), giro: new Quaternion() }
      }
    };
    c.pie.pedir(m.papel === 'bateria' ? 'sentado' : 'reposo');
    c.baile.pedir('baila');
    c.brazos.pedir('cuenta');
    this.#postura = postura();
    this.#otra = postura();
    c.pie.en(this.#postura);
    e.posar(this.#postura);
    for (const l of COSTADOS) {
      c.planta[l].sitio.copy(e.sitio(`${l} Foot`));
      c.planta[l].giro.copy(e.giro(`${l} Foot`));
    }
    this.#instrumentar(c, m);
    if (m.gafas > 0 && !p.ficha.partes.gafas) {
      const g = gafasDeSol(e.enReposo('LEye'), figura.frente(e.enReposo('LEye').y + 0.012));
      e.colgar('Head', g);
      e.hueso('Head').add(g);
    }
    figura.grupo.traverse((o) => {
      if (o instanceof Mesh) o.castShadow = o.receiveShadow = true;
    });
    this.grupo.add(figura.grupo);
    this.#c = c;
  }

  /** Lo que se agarra con una mano, colgado de ella. */
  #enLaMano(e: Esqueleto, l: Lado, que: Grupo, por: Vector3) {
    que.position.copy(e.enReposo(`${l} Hand`)).add(e.manos[l].hueco);
    que.quaternion.setFromUnitVectors(ARRIBA, por);
    e.colgar(`${l} Hand`, que);
    e.hueso(`${l} Hand`).add(que);
  }

  #instrumentar(c: Cuerpo, m: MusicoEscena) {
    const { e, figura } = c;
    if (deCuerda(m.papel)) this.#colgarCuerdas(c, m);
    else if (m.papel === 'bateria') {
      c.bateria = bateria(m.colorDetalle);
      figura.grupo.add(c.bateria.grupo);
      for (const l of COSTADOS) {
        const palo = baqueta();
        fundir(palo);
        this.#enLaMano(e, l, palo, e.manos[l].dedos);
      }
    } else if (m.papel === 'teclado') {
      const t = teclado(m.colorDetalle);
      fundir(t);
      t.position.z = TECLADO;
      figura.grupo.add(t);
    } else if (m.papel === 'coros') {
      const boca = c.boca.clone().add(e.enReposo('Head'));
      const pie = pieDeMicro(boca.y - 0.03);
      fundir(pie);
      pie.position.set(0, 0, boca.z + 0.07);
      figura.grupo.add(pie);
    } else {
      const mic = microfono();
      fundir(mic);
      this.#enLaMano(e, 'R', mic, e.manos.R.pulgar);
    }
  }

  /** La guitarra o el bajo, pegado al cuerpo y colgado de su correa. */
  #colgarCuerdas(c: Cuerpo, m: MusicoEscena) {
    const { e, figura } = c;
    const i = m.papel === 'guitarra' ? guitarra(m.colorDetalle) : bajo(m.colorDetalle);
    fundir(i.grupo);
    const alto = e.enReposo('Spine1').y - 0.115;
    const g = i.grupo;
    g.position.set(m.papel === 'bajo' ? -0.1 : -0.075, alto, figura.frente(alto, 0.2) + 0.03);
    g.rotation.set(-0.1, -0.16, 0.3);
    g.updateMatrix();
    c.colgado.copy(g.matrix);
    c.cuerdas = i;
    // La correa: del cuerno, por el hombro izquierdo y la espalda, hasta la cadera.
    const cuerno = v(0.17, 0.15, 0.01).applyMatrix4(g.matrix);
    const cola = v(-0.2, 0.0, 0.01).applyMatrix4(g.matrix);
    const hombro = e.enReposo('L UpperArm');
    const lomo = figura.espalda(alto + 0.18);
    const pasa = [
      cuerno,
      v(hombro.x * 0.62, hombro.y - 0.13, figura.frente(hombro.y - 0.13, 0.16) + 0.012),
      v(hombro.x * 0.6, figura.techo(hombro.x * 0.6) + 0.008, hombro.z + 0.015),
      v(hombro.x * 0.45, hombro.y - 0.1, figura.espalda(hombro.y - 0.1) - 0.012),
      v(0, alto + 0.18, lomo - 0.012),
      v(-0.13, alto + 0.03, figura.espalda(alto + 0.03) * 0.72 - 0.012),
      cola
    ];
    const lados = [
      v(1, -0.2, 0),
      v(1, 0, 0),
      v(1, 0, 0),
      v(1, 0.2, 0),
      v(0.7, 0.7, 0),
      v(0.3, 0.9, -0.2),
      v(0, 1, 0)
    ];
    const cinta = correa(pasa, lados, 0.05);
    for (const que of [g, cinta]) {
      e.colgar('Spine1', que);
      e.hueso('Spine1').add(que);
    }
  }

  /** Dónde está la cara, en la escena: a donde miran la cámara y el foco. */
  cara(destino: Vector3): Vector3 {
    if (this.#c) destino.copy(this.#c.e.sitio('Head'));
    else destino.set(0, this.papel === 'bateria' ? 1.2 : 1.56, 0);
    destino.y += 0.07;
    return this.grupo.localToWorld(destino);
  }

  /** Lo coloca en su sitio sin transición. */
  colocar() {
    this.grupo.position.copy(this.sitio);
    if (this.paso) this.grupo.position.set(this.paso.x, this.sitio.y, this.paso.z);
  }

  mover(c: Cuadro) {
    const t = c.reloj + this.#desfase * 9;
    this.#andar(c, t);
    const yo = this.#c;
    if (!yo) return;
    this.#bailar(yo, c, t);
    this.#agachar(yo, c);
    this.#mirar(yo, c, t);
    this.#sujetar(yo, c, t);
    this.#expresar(yo, c, t);
  }

  #fuerza(c: Cuadro): number {
    if (!c.toca) return 0;
    if (this.papel === 'bajo') return c.bajo;
    if (this.papel === 'bateria') return c.bateria;
    if (this.papel === 'voz') return Math.max(cantaEl(c, this.voz), c.energia * 0.6);
    if (this.papel === 'coros') return c.momento === 'coro' && !c.silencio ? 1 : 0.35;
    return c.otros;
  }

  /** Quien canta recorre el escenario; el resto se queda en su sitio. */
  #andar(c: Cuadro, t: number) {
    const { grupo: g, sitio, paso } = this;
    let mira = -Math.sign(sitio.x) * 0.2;
    let anda = 0;
    if (paso) {
      paso.mover(c);
      g.position.set(paso.x, sitio.y, paso.z);
      anda = Math.min(1, Math.max(0, paso.rapidez - 0.08) / 0.35);
      const mirada = Math.sin(t * 0.23) * 0.3 - (paso.x / Math.max(1, paso.suelo.lado)) * 0.2;
      // Al andar gira el cuerpo entero hacia donde va; y al fondo se vuelve de espaldas,
      // andando hacia atrás, para no dar la suya al público.
      if (anda > 0.15) this.#atras = Math.abs(paso.rumbo) > (this.#atras ? 1.75 : 2.05);
      const rumbo = this.#atras ? paso.rumbo - Math.sign(paso.rumbo) * Math.PI : paso.rumbo;
      mira = mirada * (1 - anda) + rumbo * anda;
    } else g.position.copy(sitio);
    this.#anda = hacia(this.#anda, anda, c.dt, 6);
    this.#giro = hacia(this.#giro, mira, c.dt, 5.5);
    g.rotation.y = this.#giro;
  }

  /** Lo que hacen el cuerpo y los brazos que tiene libres. */
  #elegir(c: Cuadro): { cuerpo: string; brazos: string; baila: number; suelta: number } {
    const fuerza = this.#fuerza(c);
    const fuerte = c.momento === 'coro' || c.climax;
    if (!c.toca) return this.#sinTocar(c);
    if (this.papel === 'voz') return this.#deVoz(c, fuerte);
    if (this.papel === 'coros') {
      const cuerpo = c.balada ? 'baila' : fuerte ? 'bailaAlegre' : 'baila';
      return { cuerpo, brazos: fuerte && !c.balada ? 'palmas' : cuerpo, baila: 0.9, suelta: 1 };
    }
    // Con un instrumento encima se baila menos, y cuanto más suena, más.
    const baila = (0.3 + 0.55 * fuerza) * (c.balada ? 0.55 : 1);
    return { cuerpo: fuerte ? 'bailaAlegre' : 'baila', brazos: 'baila', baila, suelta: 0 };
  }

  #sinTocar(c: Cuadro) {
    const voz = this.papel === 'voz';
    const saluda = c.fase === 'final' || c.fase === 'entre';
    return {
      cuerpo: 'baila',
      brazos: saluda && voz ? 'saluda' : 'explica',
      baila: 0,
      suelta: voz && c.fase !== 'apertura' ? 1 : 0
    };
  }

  #deVoz(c: Cuadro, fuerte: boolean) {
    const turno = (c.indiceMomento + this.voz + 8) % 3;
    if (c.balada)
      return {
        cuerpo: 'baila',
        brazos: turno === 1 ? 'explica' : 'cuenta',
        baila: 0.25 + 0.3 * c.energia,
        suelta: 0.85
      };
    if (c.climax) return { cuerpo: 'anima', brazos: 'anima', baila: 1, suelta: 1 };
    if (fuerte) {
      const cuerpo = ['bailaAlegre', 'bailaSuelto', 'bailaFuerte'][turno] as string;
      return { cuerpo, brazos: cuerpo, baila: 0.95, suelta: 1 };
    }
    const brazos = turno === 0 ? 'baila' : 'cuenta';
    return { cuerpo: 'baila', brazos, baila: 0.5 + 0.4 * c.energia, suelta: 0.95 };
  }

  #bailar(yo: Cuerpo, c: Cuadro, t: number) {
    const [o, x] = [this.#postura, this.#otra];
    if (!o || !x) return;
    const sentado = this.papel === 'bateria';
    this.#avanzar(yo, c, sentado);
    yo.pie.en(o);
    if (!sentado && this.#baila > 0.01) {
      yo.baile.en(x);
      // Andando, las piernas andan; el baile queda para el tronco.
      if (this.#anda > 0.02) mezclar(x, o, this.#anda, yo.piernas);
      mezclar(o, x, this.#baila, null);
    }
    if (this.#suelta > 0.01) {
      yo.brazos.en(x);
      const k = this.#suelta * (1 - 0.3 * this.#anda);
      mezclar(o, x, k, yo.brazoL);
      if (this.papel !== 'voz' || this.#aLaBoca < 0.99) mezclar(o, x, k, yo.brazoR);
    }
    yo.e.posar(o);
    this.#marcar(yo, c, t);
    if (!sentado) for (const l of COSTADOS) this.#apartar(yo, l);
  }

  /** Pide el movimiento que toca y lo lleva al compás. */
  #avanzar({ pie, baile, brazos }: Cuerpo, c: Cuadro, sentado: boolean) {
    const q = this.#elegir(c);
    baile.pedir(q.cuerpo);
    brazos.pedir(q.brazos);
    const deReposo = c.toca ? 'reposo' : 'espera';
    if (!sentado) pie.pedir(this.#anda > 0.02 ? 'anda' : deReposo);
    this.#baila = hacia(this.#baila, q.baila * (1 - 0.75 * this.#anda), c.dt, 2.5);
    this.#suelta = hacia(this.#suelta, q.suelta, c.dt, 3);
    const pulso = { fase: c.pulso, dura: c.duraPulso };
    pie.avanzar(c.dt, pulso, (this.paso?.rapidez ?? 0) * (this.#atras ? -1 : 1));
    baile.avanzar(c.dt, pulso);
    brazos.avanzar(c.dt, pulso);
  }

  /**
   * Los movimientos se capturaron de cuerpos más delgados que algunos de la galería:
   * una mano que quedaría dentro de la ropa sale hasta tocarla por fuera.
   */
  #apartar({ e, talle }: Cuerpo, l: Lado) {
    const mano = e.sitio(`${l} Hand`);
    if (mano.y > talle.alto || mano.y < talle.bajo) return;
    const centro = e.sitio('Spine');
    // El puño, no la muñeca: es lo que se hundiría.
    ahora
      .copy(e.manos[l].hueco)
      .applyQuaternion(e.giro(`${l} Hand`))
      .add(mano);
    const [x, z] = [ahora.x - centro.x, ahora.z - centro.z];
    const dentro = Math.hypot(x / talle.ancho, z / talle.fondo);
    if (dentro >= 1 || dentro < 0.05) return;
    meta.copy(mano);
    meta.x += x * (1 / dentro - 1);
    meta.z += z * (1 / dentro - 1);
    const g = e.giro(`${l} Hand`).clone();
    e.llegar([`${l} UpperArm`, `${l} Forearm`, `${l} Hand`], meta, pole.set(signo(l), -0.2, -0.7));
    e.orientar(`${l} Hand`, g);
  }

  /** El golpe de cada pulso, que es lo que hace que se vea que siguen la canción. */
  #marcar({ e }: Cuerpo, c: Cuadro, t: number) {
    const golpe = c.toca ? Math.exp(-c.pulso * c.duraPulso * 7) : 0;
    const fuerza = this.#fuerza(c) * (c.balada ? 0.35 : 1);
    const canta = this.papel === 'voz' || this.papel === 'coros';
    const asiente = golpe * fuerza * (canta ? 0.05 : 0.14);
    if (this.papel === 'bateria') {
      const mece = Math.sin(((c.numeroPulso % 2) + c.pulso) * Math.PI) * 0.035 * fuerza;
      e.torcer('Spine1', giro.setFromEuler(angulos.set(0.12 + 0.03 * golpe * fuerza, mece, mece)));
      e.arrastrar(ARRIBA_DE_LA_ESPALDA);
    }
    const mece = c.toca ? Math.sin(t * 0.9) * 0.02 : 0;
    e.torcer('Head', giro.setFromEuler(angulos.set(asiente, 0, mece)));
  }

  /** Con un instrumento en las manos, los pies se quedan donde están y ceden las rodillas. */
  #agachar(yo: Cuerpo, c: Cuadro) {
    const { e, planta } = yo;
    if (this.papel === 'bateria') return this.#pisar(yo, c);
    if (this.papel === 'voz' || this.papel === 'coros') return;
    const marca = c.toca ? Math.max(0, Math.sin((c.pulso + 0.15) * Math.PI)) * 0.3 : 0;
    for (const l of COSTADOS) {
      const p = planta[l];
      e.llegar([`${l} Thigh`, `${l} Calf`, `${l} Foot`], p.sitio, pole.set(signo(l) * 0.2, 0, 1));
      // Con el pie derecho llevan el compás.
      giro.setFromAxisAngle(EJE_X, l === 'R' ? -marca * 0.35 : 0).multiply(p.giro);
      e.orientar(`${l} Foot`, giro.clone());
      e.arrastrar([`${l} Toe0`]);
    }
  }

  /** Sentado a la batería: un pie en el bombo y otro en el charles. */
  #pisar({ e, bateria: b }: Cuerpo, c: Cuadro) {
    const aprieta = pisa(c);
    for (const l of COSTADOS) {
      const [x, y, z] = l === 'R' ? PARCHES.bombo : PARCHES.charles;
      const baja =
        l === 'R' ? aprieta : c.toca ? Math.max(0, Math.sin(c.pulso * Math.PI)) * 0.3 : 0;
      meta.set(x, y + 0.075 - 0.012 * baja, z - 0.06);
      e.llegar([`${l} Thigh`, `${l} Calf`, `${l} Foot`], meta, pole.set(signo(l) * 0.35, 0.5, 1));
      giro.setFromEuler(angulos.set(-0.2 + 0.16 * baja, signo(l) * 0.12, 0));
      e.orientar(`${l} Foot`, giro.clone());
      e.arrastrar([`${l} Toe0`]);
    }
    b?.sonar(c);
  }

  /** La cabeza vuelve al público aunque el cuerpo vaya de lado, y a ratos al mástil. */
  #mirar({ e, cuerdas }: Cuerpo, c: Cuadro, t: number) {
    const alMastil = cuerdas && Math.sin(t * 0.31) > 0.45;
    const pasea = Math.sin(t * 0.37) * 0.3;
    if (alMastil) quiere.set(0.42, -0.42, 1);
    else if (this.papel === 'teclado' && Math.sin(t * 0.27) > 0.1)
      quiere.set(pasea * 0.4, -0.55, 1);
    else
      quiere.set(
        Math.sin(pasea - this.#giro),
        c.climax ? 0.16 : 0.02,
        Math.cos(pasea - this.#giro)
      );
    quiere.normalize();
    ahora.set(0, 0, 1).applyQuaternion(e.giro('Head'));
    giro.setFromUnitVectors(ahora, quiere);
    const mucho = 2 * Math.acos(Math.min(1, Math.abs(giro.w)));
    // El cuello no da más de sí.
    const k = Math.min(0.72, 0.75 / Math.max(0.01, mucho));
    const antes = this.#vuelve;
    antes.slerp(quieto.identity().slerp(giro, k), 1 - Math.exp(-c.dt * 7));
    e.torcer('Head', antes);
  }
  readonly #vuelve = new Quaternion();

  #sujetar(yo: Cuerpo, c: Cuadro, t: number) {
    const { R, L } = this.#manos;
    const { e, cuerdas } = yo;
    if (cuerdas) {
      aLasCuerdas(R, L, cuerdas, this.papel === 'bajo', c, t);
      for (const l of COSTADOS) this.#delInstrumento(yo, this.#manos[l]);
      // El codo derecho va por fuera de la caja; el izquierdo, pegado al costado.
      this.#agarrar(e, 'R', R, 1, pole.set(-1, -0.25, -0.35));
      this.#agarrar(e, 'L', L, 1, pole.set(0.55, -1, -0.1));
    } else if (this.papel === 'bateria') {
      aLaBateria(R, L, c);
      this.#agarrar(e, 'R', R, 1, pole.set(-0.8, -0.8, -0.4));
      this.#agarrar(e, 'L', L, 1, pole.set(0.8, -0.8, -0.4));
    } else if (this.papel === 'teclado') {
      aLasTeclas(R, L, TECLADO, c, t);
      this.#agarrar(e, 'R', R, 1, pole.set(-0.6, -1, -0.4));
      this.#agarrar(e, 'L', L, 1, pole.set(0.6, -1, -0.4));
    } else if (this.papel === 'voz') this.#alMicro(yo, c);
    else for (const l of COSTADOS) e.cerrar(l, 0.22);
  }

  /** Del instrumento, que cuelga del pecho, a la persona. */
  #delInstrumento({ e, colgado }: Cuerpo, a: Agarre) {
    e.pegado('Spine1', a.punto.applyMatrix4(colgado), meta);
    a.punto.copy(meta);
    for (const d of [a.dedos, a.palma])
      d.transformDirection(colgado).applyQuaternion(e.giro('Spine1'));
  }

  /** El micrófono: a la boca mientras canta y abajo cuando calla un rato. */
  #alMicro(yo: Cuerpo, c: Cuadro) {
    const { e, boca } = yo;
    const canta = cantaEl(c, this.voz) > 0.06;
    this.#callada = canta ? 0 : this.#callada + c.dt;
    const arriba = c.toca && this.#callada < 2.2;
    this.#aLaBoca = hacia(this.#aLaBoca, arriba ? 1 : 0, c.dt, 5);
    const g = e.giro('Head');
    const a = this.#manos.R;
    const eje = MIC_EJE.clone().applyQuaternion(g);
    a.dedos.copy(MIC_DEDOS).applyQuaternion(g);
    a.palma.copy(MIC_PALMA).applyQuaternion(g);
    a.punto
      .copy(boca)
      .add(DELANTE)
      .applyQuaternion(g)
      .add(e.sitio('Head'))
      .addScaledVector(eje, -LARGO_MICRO);
    a.cierra = 0.74;
    a.pulgar = 0.7;
    this.#agarrar(e, 'R', a, this.#aLaBoca, pole.set(-0.5, -1, 0.05));
    e.cerrar('L', c.climax ? 0.75 : 0.16);
  }

  /** Lleva una mano a donde agarra; `peso` la mezcla con lo que hacía. */
  #agarrar(e: Esqueleto, l: Lado, a: Agarre, peso: number, codo: Vector3) {
    const m = e.manos[l];
    const [mano, brazo] = [`${l} Hand`, `${l} UpperArm`];
    e.cerrar(l, a.cierra, a.pulgar);
    if (peso < 0.01) return;
    a.dedos.normalize();
    a.palma.addScaledVector(a.dedos, -a.palma.dot(a.dedos)).normalize();
    if (peso < 0.99) {
      const g = e.giro(mano);
      a.dedos.lerp(ahora.copy(m.dedos).applyQuaternion(g), 1 - peso).normalize();
      a.palma.lerp(ahora.copy(m.palma).applyQuaternion(g), 1 - peso).normalize();
    }
    e.girarMano(l, a.dedos, a.palma, giro);
    // De donde queda el puño a donde queda la muñeca.
    meta.copy(m.hueco).applyQuaternion(giro).negate().add(a.punto);
    if (peso < 0.99) meta.lerp(e.sitio(mano), 1 - peso);
    e.llegar([brazo, `${l} Forearm`, mano], meta, codo);
    e.ponerMano(l, a.dedos, a.palma);
  }

  /** Cuánto canta ahora. */
  #canta(c: Cuadro): number {
    if (this.papel === 'voz') return cantaEl(c, this.voz);
    return this.papel === 'coros' ? cantanCoros(c) * 0.85 : 0;
  }

  #expresar({ figura, e }: Cuerpo, c: Cuadro, t: number) {
    const q = this.#gestos(c, t);
    for (const g of GESTOS) {
      const n = hacia(this.#cara[g], q[g] ?? 0, c.dt, RAPIDEZ[g] ?? 5);
      if (Math.abs(n - this.#cara[g]) > 0.0005) figura.gesto(g, n);
      this.#cara[g] = n;
    }
    this.#ojos(e, c.dt);
  }

  /** La cara que pone ahora. */
  #gestos(c: Cuadro, t: number): Partial<Record<GestoCara, number>> {
    const canta = this.#canta(c);
    const q: Partial<Record<GestoCara, number>> = {};
    this.#pronunciar(canta, c, q);
    q.sonrie = sonrisa(canta, c);
    q.cejas = canta > 0.55 ? 0.55 : 0.08 + 0.1 * Math.sin(t * 0.7);
    // Un solo o una nota larga se tocan con la cara apretada.
    const seVacia = this.papel === 'guitarra' && c.climax;
    const siente = seVacia || (canta > 0.7 && c.balada);
    q.frunce = siente ? 0.6 : 0;
    q.entorna = seVacia ? 0.5 : canta * 0.2;
    const f = (t * 1.07) % 4.1;
    const parpadea = f < 0.17 ? Math.sin((f / 0.17) * Math.PI) : 0;
    q.cierra = Math.max(parpadea, siente ? 0.92 : 0);
    return q;
  }

  /** Una vocal por sílaba, con los labios juntos entre algunas; abre lo que suena la voz. */
  #pronunciar(canta: number, c: Cuadro, q: Partial<Record<GestoCara, number>>) {
    const b = this.#boca;
    b.abre = hacia(b.abre, canta > 0.05 ? Math.min(1, 0.25 + canta) : 0, c.dt, 16);
    b.silaba += c.dt;
    if (b.silaba > b.dura) {
      b.n += 1;
      b.silaba = 0;
      b.vocal = VOCALES[(b.n * 7 + ((b.n * b.n) % 5)) % VOCALES.length] as Vocal;
      const azar = ((b.n * 73) % 17) / 17;
      // Las notas largas se sostienen: en una balada, mucho más.
      b.dura = (c.balada ? 0.34 : 0.17) * (0.7 + azar) * (canta > 0.75 ? 1.7 : 1);
    }
    if (b.abre < 0.03) return;
    const entra = b.silaba < 0.05 && b.n % 3 > 0;
    q[entra ? (b.n % 3 === 1 ? 'p' : 'f') : b.vocal] = b.abre * (entra ? 0.6 : 1);
  }

  /** Los ojos van de una persona a otra del público, a saltos. */
  #ojos(e: Esqueleto, dt: number) {
    const m = this.#mirada;
    m.cambia -= dt;
    if (m.cambia <= 0) {
      const n = Math.sin((m.x + m.y + this.#desfase + this.#boca.n) * 91.7) * 43758.5;
      const azar = n - Math.floor(n);
      m.cambia = 0.7 + azar * 1.9;
      m.x = (azar - 0.5) * 0.4;
      m.y = (((azar * 13) % 1) - 0.6) * 0.14;
    }
    giro.setFromEuler(angulos.set(m.y, m.x, 0));
    e.flexionar('LEye', giro);
    e.flexionar('REye', giro);
  }

  soltar() {
    this.#soltado = true;
    // El instrumento y las gafas son suyos; el cuerpo es de todos.
    soltarArbol(this.grupo);
    this.#c?.figura.soltar();
    this.#c = null;
  }
}

/** Lo deprisa que cambia cada gesto: el parpadeo y las sílabas, mucho más. */
const RAPIDEZ: Partial<Record<GestoCara, number>> = {
  cierra: 26,
  a: 22,
  e: 22,
  i: 22,
  o: 22,
  u: 22,
  p: 22,
  f: 22
};

function sonrisa(canta: number, c: Cuadro): number {
  if (canta > 0.1) return 0.12;
  if (!c.toca) return 0.7;
  return c.balada ? 0.08 : 0.2 + 0.4 * c.energia;
}

/** A qué distancia de quien lo toca está el teclado. */
const TECLADO = 0.46;
const ARRIBA = v(0, 1, 0);
const EJE_X = v(1, 0, 0);
/** Lo que se mueve con la espalda. */
const ARRIBA_DE_LA_ESPALDA = [
  'Spine2',
  'Neck',
  'Head',
  ...COSTADOS.flatMap((l) => ['Clavicle', 'UpperArm', 'Forearm', 'Hand'].map((n) => `${l} ${n}`))
];

const [meta, pole, quiere, ahora] = [v(), v(), v(), v()];
const [giro, quieto] = [new Quaternion(), new Quaternion()];
const angulos = new Euler();

/** La rejilla queda justo delante de los labios. */
const DELANTE = v(-0.004, -0.022, 0.026);
/** El micrófono, de la mano a la boca; el pulgar queda arriba y la palma, dentro. */
const MIC_EJE = v(0.12, 0.7, -0.7).normalize();
const MIC_PALMA = v(1, -0.05, 0.12);
MIC_PALMA.addScaledVector(MIC_EJE, -MIC_PALMA.dot(MIC_EJE)).normalize();
const MIC_DEDOS = v().crossVectors(MIC_PALMA, MIC_EJE).normalize();
