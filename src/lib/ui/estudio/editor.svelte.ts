/**
 * La canción abierta en el editor. La edición vive aquí y sobrevive a salir de la
 * vista; el sonido, que ocupa mucha memoria, se suelta y se vuelve a cargar.
 */

import {
  type Cadena,
  mesaAbrir,
  mesaBuscar,
  mesaCerrar,
  mesaReceta,
  mesaTocar,
  type Proyecto,
  type Receta
} from '#lib/core/ipc/estudio.ts';
import type { PistaResumen } from '#lib/core/ipc/index.ts';
import { type EstructuraVisible, reproductorSecciones } from '#lib/core/ipc/radio.ts';

import { aReceta, duracion, entera, Historial, inicioDe, type Tramo } from './edicion.ts';
import { Seguidor } from './seguidor.ts';

export const PISTAS = ['voz', 'bateria', 'bajo', 'otros'] as const;
export type NombrePista = (typeof PISTAS)[number];
/** El orden en que llegan las ondas. */
export const ORDEN_ONDAS: readonly NombrePista[] = ['bateria', 'bajo', 'otros', 'voz'];

export function cadenaVacia(): Cadena {
  return {
    entradaDb: 0,
    bandas: [],
    graves: 0,
    claridad: 0,
    pegada: 0,
    anchura: 1,
    espacio: 'apagado',
    espacioCantidad: 1,
    giroVpm: 6,
    sala: 'intima',
    ambiente: 0,
    cinta: 0,
    vaiven: 0,
    crujido: 0,
    soplo: 0,
    grano: 0,
    salidaDb: 0
  };
}

export function recetaVacia(): Receta {
  const pista = () => ({ volumen: 1, paneo: 0, cadena: null });
  return {
    velocidad: 1,
    tempo: 1,
    semitonos: 0,
    conservarVoz: true,
    pistas: { voz: pista(), bateria: pista(), bajo: pista(), otros: pista() },
    tramos: [],
    fundidoEntrada: 0,
    fundidoSalida: 0,
    publico: 0,
    cadena: cadenaVacia()
  };
}

/** Todo lo que deshace «deshacer». */
interface Edicion {
  receta: Receta;
  tramos: Tramo[];
  calladas: NombrePista[];
  solas: NombrePista[];
}

const nueva = (): Edicion => ({ receta: recetaVacia(), tramos: [], calladas: [], solas: [] });

class Editor {
  pista = $state.raw<PistaResumen | null>(null);
  proyecto = $state.raw<Proyecto | null>(null);
  estructura = $state.raw<EstructuraVisible | null>(null);
  edicion = $state.raw<Edicion>(nueva());
  elegido = $state<number | null>(null);
  bucle = $state(false);
  avance = $state(0);
  abriendo = $state(false);
  fallo = $state(false);
  sonando = $state(false);
  /** Suenan las mismas partes sin mezcla ni efectos, para comparar. */
  sinEfectos = $state(false);
  /** Segundos de la edición, antes de cambiar velocidad y tempo. */
  posicion = $state(0);
  puedeDeshacer = $state(false);
  puedeRehacer = $state(false);
  #historial = new Historial<Edicion>();
  #turno = 0;
  #seguidor = new Seguidor(
    () => this.paso,
    (seg) => (this.posicion = Math.min(this.total, seg)),
    () => (this.sonando = false)
  );
  #enviando = false;
  #pendiente = false;

  readonly paso = $derived(this.edicion.receta.velocidad * this.edicion.receta.tempo);
  readonly total = $derived(duracion(this.edicion.tramos));

  /** La receta tal como se oye, se guarda y se exporta. */
  get receta(): Receta {
    const { receta, tramos, calladas, solas } = this.edicion;
    const pistas = { ...receta.pistas };
    for (const p of PISTAS) {
      const suena = !calladas.includes(p) && (solas.length === 0 || solas.includes(p));
      if (!suena) pistas[p] = { ...pistas[p], volumen: 0 };
    }
    return { ...receta, pistas, tramos: aReceta(tramos, this.proyecto?.segundos ?? 0) };
  }

  /** Abre una canción; con receta, parte de ella (editar una versión). */
  async abrir(p: PistaResumen, receta?: Receta) {
    const misma = this.pista?.id === p.id && !receta;
    const turno = ++this.#turno;
    this.#parar();
    this.pista = p;
    this.proyecto = null;
    this.abriendo = true;
    this.fallo = false;
    this.avance = 0;
    if (!misma) {
      this.#historial = new Historial();
      this.edicion = { ...nueva(), receta: receta ?? recetaVacia(), tramos: receta?.tramos ?? [] };
      this.posicion = 0;
      this.elegido = null;
      this.sinEfectos = false;
      this.estructura = null;
      this.#marcas();
    }
    void reproductorSecciones(p.id)
      .then((e) => {
        if (turno === this.#turno) this.estructura = e;
      })
      .catch(() => undefined);
    try {
      const proyecto = await mesaAbrir(p.id, recetaVacia());
      if (turno !== this.#turno) return;
      this.proyecto = proyecto;
      if (this.edicion.tramos.length === 0) {
        this.edicion = { ...this.edicion, tramos: entera(proyecto.segundos) };
      }
      this.#enviar();
      if (this.posicion > 0) this.buscar(this.posicion);
    } catch {
      if (turno === this.#turno) this.fallo = true;
    } finally {
      if (turno === this.#turno) this.abriendo = false;
    }
  }

  /** Suelta el sonido; la edición se queda para cuando se vuelva. */
  soltar() {
    this.#turno++;
    this.#parar();
    this.proyecto = null;
    this.abriendo = false;
    void mesaCerrar().catch(() => undefined);
  }

  cerrar() {
    this.soltar();
    this.pista = null;
    this.edicion = nueva();
    this.#historial = new Historial();
    this.posicion = 0;
    this.elegido = null;
    this.fallo = false;
    this.#marcas();
  }

  /** Cambia la edición; con clave, lo seguido es un solo paso al deshacer. */
  cambiar(cambio: Partial<Edicion>, clave = '') {
    this.#historial.anotar(this.edicion, clave);
    this.edicion = { ...this.edicion, ...cambio };
    this.#tras();
  }

  ajustar(cambio: Partial<Receta>, clave = '') {
    this.cambiar({ receta: { ...this.edicion.receta, ...cambio } }, clave);
  }

  /** El siguiente cambio de un mando será otro paso. */
  soltarMando() {
    this.#historial.soltar();
  }

  deshacer() {
    const e = this.#historial.deshacer(this.edicion);
    if (!e) return;
    this.edicion = e;
    this.#tras();
  }

  rehacer() {
    const e = this.#historial.rehacer(this.edicion);
    if (!e) return;
    this.edicion = e;
    this.#tras();
  }

  elegir(i: number | null) {
    this.elegido = i;
    if (this.bucle) this.#enviar();
  }

  repetir(si: boolean) {
    this.bucle = si;
    this.#enviar();
    if (si && this.elegido !== null) this.buscar(inicioDe(this.edicion.tramos, this.elegido));
  }

  async tocar(si: boolean) {
    const p = this.proyecto;
    if (!p) return;
    try {
      await mesaTocar(p.pistaId, si);
      this.sonando = si;
      if (si) this.#seguidor.seguir(p.pistaId, this.posicion);
      else this.#parar();
    } catch {
      this.#parar();
    }
  }

  buscar(seg: number) {
    const p = this.proyecto;
    this.posicion = Math.max(0, Math.min(this.total, seg));
    this.#seguidor.saltar(this.posicion);
    if (p) void mesaBuscar(p.pistaId, this.posicion / this.paso).catch(() => undefined);
  }

  #marcas() {
    this.puedeDeshacer = this.#historial.puedeDeshacer;
    this.puedeRehacer = this.#historial.puedeRehacer;
  }

  #tras() {
    this.#marcas();
    if (this.elegido !== null && this.elegido >= this.edicion.tramos.length) this.elegido = null;
    if (this.posicion > this.total) this.buscar(0);
    this.#enviar();
  }

  // Un envío cada vez, y siempre el último: arrastrar no hace cola.
  #enviar() {
    if (this.#enviando) {
      this.#pendiente = true;
      return;
    }
    const p = this.proyecto;
    if (!p) return;
    this.#enviando = true;
    void mesaReceta(p.pistaId, this.#audible(), this.#zona())
      .catch(() => undefined)
      .finally(() => {
        this.#enviando = false;
        if (!this.#pendiente) return;
        this.#pendiente = false;
        this.#enviar();
      });
  }

  /** Lo que se oye: al comparar, los mismos cortes y el mismo tempo, y nada más. */
  #audible(): Receta {
    if (!this.sinEfectos) return this.receta;
    const { tramos, velocidad, tempo } = this.receta;
    return { ...recetaVacia(), tramos, velocidad, tempo };
  }

  comparar(si: boolean) {
    this.sinEfectos = si;
    this.#enviar();
  }

  /** Salta al principio de otra parte; hacia atrás, primero al de la que suena. */
  saltarParte(d: 1 | -1) {
    const { tramos } = this.edicion;
    const inicios = tramos.map((_, i) => inicioDe(tramos, i));
    const ahora = this.posicion;
    const a =
      d > 0 ? inicios.find((s) => s > ahora + 0.05) : inicios.findLast((s) => s < ahora - 1.5);
    this.buscar(a ?? (d > 0 ? this.total : 0));
  }

  /** La parte que se repite al escuchar, en segundos que suenan. */
  #zona(): Tramo | null {
    const t = this.elegido === null ? undefined : this.edicion.tramos[this.elegido];
    if (!this.bucle || !t || this.elegido === null) return null;
    const a = inicioDe(this.edicion.tramos, this.elegido);
    return { desde: a / this.paso, hasta: (a + t.hasta - t.desde) / this.paso };
  }

  #parar() {
    this.sonando = false;
    this.#seguidor.parar();
  }
}

export const editor = new Editor();
