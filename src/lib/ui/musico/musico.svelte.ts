/**
 * La canción abierta en el modo músico y cómo se practica. Vive fuera de los
 * componentes: al volver de otra vista sigue como se dejó.
 */

import type { Letra } from '#lib/bindings/index.ts';
import {
  mesaAbrir,
  mesaBuscar,
  mesaCerrar,
  mesaReceta,
  mesaTocar,
  type Proyecto,
  type Receta
} from '#lib/core/ipc/estudio.ts';
import { letraDePista, type PistaResumen } from '#lib/core/ipc/index.ts';
import type { LetraPreparada } from '#lib/core/ipc/letras.ts';
import {
  type CompasNotado,
  type CorreccionMusico,
  type EstadoMusico,
  type Hoja,
  mesaMetronomo,
  musicoCorregir,
  musicoEstado,
  musicoHoja,
  musicoParte,
  musicoPedir,
  type Parte
} from '#lib/core/ipc/musico.ts';
import { notificar } from '#lib/core/notificaciones.svelte.ts';
import { textosMusico } from '#lib/i18n/musico.ts';
import { type NombrePista, recetaVacia } from '#lib/ui/estudio/editor.svelte.ts';
import { Seguidor } from '#lib/ui/estudio/seguidor.ts';

import { compasEn } from './hoja.ts';
import { AFINACIONES, type Instrumento, type Notacion } from './teoria.ts';

export type Pestana = 'acordes' | 'partitura' | 'tablatura';
export const PARTES: readonly Parte[] = ['voz', 'armonia', 'bajo', 'bateria'];
/** La pista de la mesa en la que suena cada parte. */
export const PISTA_DE: Record<Parte, NombrePista> = {
  voz: 'voz',
  armonia: 'otros',
  bajo: 'bajo',
  bateria: 'bateria'
};

/** Los papeles de la hoja; `tema` es el fondo de la aplicación. */
export const PAPELES = ['tema', 'blanco', 'crema', 'gris', 'noche'] as const;
export type Papel = (typeof PAPELES)[number];

const CLAVE = 'ns:musico';
interface Gustos {
  instrumento: Instrumento;
  notacion: Notacion;
  metronomo: number;
  cuenta: boolean;
  porCompases: boolean;
  /** La vista sigue a la música, o se queda donde se está leyendo. */
  seguir: boolean;
  /** De qué color es la hoja: la del tema o un papel que no cambia con él. */
  papel: Papel;
}

/** El motor redondea a su bloque: al ir a un compás informa de un instante antes. */
const REDONDEO = 0.03;

function leerGustos(): Gustos {
  const base: Gustos = {
    instrumento: 'guitarra',
    notacion: 'letras',
    metronomo: 0,
    cuenta: true,
    porCompases: false,
    seguir: true,
    papel: 'crema'
  };
  try {
    return { ...base, ...(JSON.parse(localStorage.getItem(CLAVE) ?? '{}') as Partial<Gustos>) };
  } catch {
    return base;
  }
}

/** Una parte tal como se dibuja. */
interface Lectura {
  parte: Parte;
  /** Las cuerdas de la tablatura; `null` en la partitura. */
  cuerdas: readonly number[] | null;
  compases: readonly CompasNotado[];
}

class Musico {
  pista = $state.raw<PistaResumen | null>(null);
  estado = $state.raw<EstadoMusico | null>(null);
  hoja = $state.raw<Hoja | null>(null);
  letra = $state.raw<Letra | null>(null);
  preparada = $state.raw<LetraPreparada | null>(null);
  /** La parte leída y para qué se leyó: al cambiar de vista no se mezcla con la otra. */
  lectura = $state.raw<Lectura | null>(null);
  pestana = $state<Pestana>('acordes');
  parte = $state<Parte>('armonia');
  semitonos = $state(0);
  /** Traste del capotraste: cambia la postura, no lo que suena. */
  capo = $state(0);
  gustos = $state<Gustos>(leerGustos());
  fallo = $state(false);

  proyecto = $state.raw<Proyecto | null>(null);
  abriendo = $state(false);
  sonando = $state(false);
  contando = $state(0);
  /** Segundos de la canción, vaya a la velocidad que vaya. */
  posicion = $state(0);
  velocidad = $state(1);
  calladas = $state.raw<readonly NombrePista[]>([]);
  /** Compases que se repiten, los dos incluidos. */
  bucle = $state.raw<readonly [number, number] | null>(null);

  readonly compas = $derived(this.hoja ? compasEn(this.hoja, this.posicion + REDONDEO) : 0);
  readonly compases = $derived(this.lectura?.compases ?? null);
  readonly acorde = $derived(
    this.hoja?.acordes.findIndex((a) => this.posicion >= a.inicio && this.posicion < a.fin) ?? -1
  );
  /** Las cuerdas con las que se lee la tablatura, de aguda a grave. */
  readonly cuerdas = $derived.by(() => {
    const i = this.gustos.instrumento;
    if (this.parte === 'bajo') return [...AFINACIONES.bajo].reverse();
    if (i === 'ukelele') return [69, 64, 60, 67];
    return [...AFINACIONES.guitarra].reverse();
  });

  #turno = 0;
  #turnoParte = 0;
  /** Las partes ya leídas de esta canción: pasar de una a otra no espera. */
  #leidas = new Map<string, Lectura>();
  #seguidor = new Seguidor(
    () => this.velocidad,
    (seg, contando) => {
      this.posicion = Math.min(this.hoja?.duracion ?? seg, seg);
      this.contando = contando;
    },
    () => {
      this.sonando = false;
      this.contando = 0;
    }
  );

  gustar(cambio: Partial<Gustos>) {
    this.gustos = { ...this.gustos, ...cambio };
    try {
      localStorage.setItem(CLAVE, JSON.stringify(this.gustos));
    } catch {
      // Sin almacén, el gusto dura lo que la sesión.
    }
  }

  async refrescarEstado() {
    this.estado = await musicoEstado().catch(() => this.estado);
  }

  abrir(p: PistaResumen) {
    if (this.pista?.id !== p.id) {
      this.soltar();
      this.pista = p;
      this.hoja = null;
      this.lectura = null;
      this.#leidas.clear();
      this.letra = null;
      this.preparada = null;
      this.semitonos = 0;
      this.capo = 0;
      this.posicion = 0;
      this.velocidad = 1;
      this.calladas = [];
      this.bucle = null;
    }
    this.fallo = false;
    void this.pedir();
    void this.recargar();
  }

  async pedir() {
    const id = this.pista?.id;
    if (id === undefined) return;
    try {
      await musicoPedir([id], true);
      this.fallo = false;
    } catch {
      this.fallo = true;
    }
    await this.refrescarEstado();
  }

  /** Vuelve a leer lo que se sabe de la canción. */
  async recargar() {
    const id = this.pista?.id;
    if (id === undefined) return;
    const turno = ++this.#turno;
    try {
      const [hoja, letra, preparada] = await Promise.all([
        musicoHoja(id, this.semitonos),
        this.letra ?? letraDePista(id).catch(() => null),
        this.preparada ??
          // Aparte, como en Reproduciendo: así sigue siendo un trozo que no carga el arranque.
          import('#lib/core/ipc/letras.ts').then((m) => m.letraPreparada(id)).catch(() => null)
      ]);
      if (turno !== this.#turno) return;
      this.hoja = hoja;
      this.letra = letra;
      this.preparada = preparada;
      if (hoja && hoja.partes.length > 0 && !hoja.partes.includes(this.parte)) {
        this.parte = hoja.partes[0] ?? 'armonia';
      }
      this.#leidas.clear();
      this.#metronomo();
    } catch {
      if (turno === this.#turno) this.fallo = true;
    }
    if (turno !== this.#turno) return;
    await this.leerParte();
    void this.#adelantar(turno);
  }

  /** Lee la partitura y la tablatura antes de que se pidan. */
  async #adelantar(turno: number) {
    if (!this.hoja?.partes.includes(this.parte)) return;
    void import('./Partitura.svelte');
    void import('./grabado.ts').then((m) => m.cargarFuente()).catch(() => undefined);
    for (const cuerdas of [null, this.cuerdas]) {
      if (turno !== this.#turno) return;
      if (cuerdas === null || this.parte !== 'bateria') await this.#leer(this.parte, cuerdas);
    }
  }

  async #leer(parte: Parte, cuerdas: number[] | null): Promise<Lectura | null> {
    const id = this.pista?.id;
    if (id === undefined) return null;
    const clave = `${parte}/${this.semitonos}/${cuerdas?.join() ?? ''}`;
    const ya = this.#leidas.get(clave);
    if (ya) return ya;
    const turno = this.#turno;
    const compases = await musicoParte(id, parte, this.semitonos, cuerdas).catch(() => null);
    if (!compases) return null;
    const lectura = { parte, cuerdas, compases };
    if (turno === this.#turno) this.#leidas.set(clave, lectura);
    return lectura;
  }

  /** La parte que se está viendo, si se está viendo alguna. */
  async leerParte() {
    const turno = ++this.#turnoParte;
    if (this.pestana === 'acordes' || !this.hoja?.partes.includes(this.parte)) {
      this.lectura = null;
      return;
    }
    const l = await this.#leer(this.parte, this.pestana === 'tablatura' ? this.cuerdas : null);
    if (turno === this.#turnoParte) this.lectura = l;
  }

  async corregir(...cambios: readonly CorreccionMusico[]) {
    const id = this.pista?.id;
    if (id === undefined) return;
    try {
      // En orden: cada una se apoya en la anterior.
      for (const c of cambios) await musicoCorregir(id, c);
    } catch {
      notificar.error(textosMusico.errorCorregir);
    }
    await this.recargar();
  }

  transponer(semitonos: number) {
    this.semitonos = Math.max(-12, Math.min(12, semitonos));
    void this.recargar();
    this.#receta();
  }

  // --- Practicar ---

  #recetaDe(): Receta {
    const r = recetaVacia();
    const pistas = { ...r.pistas };
    for (const p of this.calladas) pistas[p] = { ...pistas[p], volumen: 0 };
    return { ...r, tempo: this.velocidad, semitonos: this.semitonos, pistas };
  }

  /** El trozo que se repite, en segundos de la canción. */
  get zona(): { desde: number; hasta: number } | null {
    const h = this.hoja;
    if (!this.bucle || !h) return null;
    const n = h.metrica.porCompas;
    const [a, b] = this.bucle;
    const desde = Math.max(0, h.pulsos[a * n] ?? 0);
    const hasta = Math.min(h.duracion, h.pulsos[(b + 1) * n] ?? h.duracion);
    return hasta > desde ? { desde, hasta } : null;
  }

  #receta() {
    const p = this.proyecto;
    if (!p) return;
    const z = this.zona;
    const v = this.velocidad;
    const repetir = z && { desde: z.desde / v, hasta: z.hasta / v };
    void mesaReceta(p.pistaId, this.#recetaDe(), repetir).catch(() => undefined);
  }

  #metronomo() {
    const [p, h] = [this.proyecto, this.hoja];
    if (!p || !h || h.pulsos.length === 0) return;
    const { metronomo, cuenta } = this.gustos;
    const n = h.metrica.porCompas;
    void mesaMetronomo(p.pistaId, h.pulsos, n, metronomo, cuenta ? n : 0).catch(() => undefined);
  }

  /** Carga el sonido la primera vez que se toca: ocupa mucha memoria. */
  async #cargar(id: number): Promise<Proyecto | null> {
    if (this.proyecto) return this.proyecto;
    this.abriendo = true;
    try {
      const proyecto = await mesaAbrir(id, this.#recetaDe());
      // Mientras se abría se fue a otra canción, o se salió de la vista.
      if (this.pista?.id !== id || !this.abriendo) return null;
      this.proyecto = proyecto;
      this.#receta();
      this.#metronomo();
      return proyecto;
    } finally {
      this.abriendo = false;
    }
  }

  /** Donde se empieza a tocar: dentro del trozo que se repite, si lo hay. */
  #salida(segundos: number): number {
    const z = this.zona;
    if (z && (this.posicion < z.desde || this.posicion >= z.hasta)) return z.desde;
    return this.posicion >= segundos - 0.2 ? 0 : this.posicion;
  }

  async tocar(si: boolean) {
    const id = this.pista?.id;
    if (id === undefined || this.abriendo) return;
    try {
      const p = si ? await this.#cargar(id) : this.proyecto;
      if (!p) return;
      if (si) this.buscar(this.#salida(p.segundos));
      await mesaTocar(p.pistaId, si);
      this.sonando = si;
      if (si) this.#seguidor.seguir(p.pistaId, this.posicion);
      else this.#parar();
    } catch {
      this.#parar();
      notificar.error(textosMusico.errorSonar);
    }
  }

  buscar(seg: number) {
    this.posicion = Math.max(0, Math.min(this.hoja?.duracion ?? seg, seg));
    this.#seguidor.saltar(this.posicion);
    const p = this.proyecto;
    if (p) void mesaBuscar(p.pistaId, this.posicion / this.velocidad).catch(() => undefined);
  }

  ir(compas: number) {
    const h = this.hoja;
    if (h) this.buscar(h.pulsos[compas * h.metrica.porCompas] ?? 0);
  }

  correr(velocidad: number) {
    this.velocidad = velocidad;
    this.#seguidor.saltar(this.posicion);
    this.#receta();
  }

  callar(p: NombrePista) {
    this.calladas = this.calladas.includes(p)
      ? this.calladas.filter((x) => x !== p)
      : [...this.calladas, p];
    this.#receta();
  }

  repetir(bucle: readonly [number, number] | null) {
    this.bucle = bucle;
    this.#receta();
    const z = this.zona;
    if (z && (this.posicion < z.desde || this.posicion >= z.hasta)) this.buscar(z.desde);
  }

  marcar(cambio: { metronomo?: number; cuenta?: boolean }) {
    this.gustar(cambio);
    this.#metronomo();
  }

  /** Suelta el sonido, que ocupa mucha memoria. */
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
    this.hoja = null;
    this.lectura = null;
    this.#leidas.clear();
    this.fallo = false;
  }

  #parar() {
    this.sonando = false;
    this.contando = 0;
    this.#seguidor.parar();
  }
}

export const musico = new Musico();
