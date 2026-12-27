/**
 * El estado del reproductor en la interfaz.
 *
 * El reproductor vive en Rust (ADR-003): aquí solo hay su última instantánea, que
 * llega por evento cada vez que cambia algo, y los datos de las pistas que se
 * pintan. La posición avanza entre instantáneas con el reloj del navegador, para
 * que la barra no salte a saltos de un cuarto de segundo.
 */

import {
  type AvisoReproductor,
  alAvisarElReproductor,
  alCambiarElReproductor,
  formaDeOnda,
  type Instantanea,
  type OrdenReproductor,
  type PistaResumen,
  pistasResumen,
  reproductorEstado,
  reproductorOrden
} from '#lib/core/ipc/index.ts';

const VACIA: Instantanea = {
  estado: 'detenido',
  pistaId: null,
  posicionSeg: 0,
  duracionSeg: 0,
  indiceCola: null,
  cola: [],
  aleatorio: false,
  repeticion: 'ninguno',
  volumen: 1,
  normalizar: true,
  karaokeDisponible: false,
  karaokeActivo: false,
  karaokeModo: 'desactivado',
  modoSeguro: 'desactivado',
  coberturaSegura: null,
  esperandoPreparacion: false,
  sinCancionesAptas: false,
  dj: null,
  ciego: false
};

import { posicionInterpolada, RESINCRONIZAR_MS } from './posicion.ts';

class EstadoDelReproductor {
  /** Se sustituye entera en cada cambio, nunca se toca por dentro: sin proxy profundo (la cola puede tener miles). */
  instantanea = $state.raw<Instantanea>(VACIA);
  /** Los datos de la pista que suena. */
  pista = $state<PistaResumen | null>(null);
  /** Los picos de la forma de onda de la pista que suena. */
  picos = $state<number[]>([]);
  /** El último aviso, para mostrarlo y descartarlo. */
  aviso = $state<AvisoReproductor | null>(null);
  /** Segundos desde que llegó la instantánea, mientras suena. */
  #desde = $state(0);
  #recibida = 0;
  #reloj: ReturnType<typeof setInterval> | null = null;
  #arrancado = false;

  readonly sonando = $derived(this.instantanea.estado === 'reproduciendo');

  /** La posición interpolada, acotada a la duración. */
  readonly posicion = $derived(
    posicionInterpolada(
      { ...this.instantanea, sonando: this.sonando },
      0,
      this.sonando ? this.#desde * 1000 : 0
    )
  );

  /**
   * La posición en este instante, sin esperar al reloj de 250 ms: la letra por
   * palabra la lee en cada fotograma mientras suena. Es el mismo reloj (la
   * última instantánea del motor más lo transcurrido), no uno paralelo.
   */
  posicionAhora(): number {
    return posicionInterpolada(
      { ...this.instantanea, sonando: this.sonando },
      this.#recibida,
      performance.now()
    );
  }

  /**
   * Vuelve a pedir la posición real al motor. Se llama al abrir una vista que la
   * enseña (Letras), al volver la ventana a primer plano y cada pocos segundos
   * mientras suena: la interfaz nunca se queda con una posición propia.
   */
  async resincronizar(): Promise<void> {
    const i = await reproductorEstado().catch(() => null);
    if (i) this.#recibir(i);
  }

  /** Se llama una vez, desde la carcasa. */
  async arrancar(): Promise<void> {
    if (this.#arrancado) return;
    this.#arrancado = true;
    await alCambiarElReproductor((i) => this.#recibir(i));
    await alAvisarElReproductor((a) => {
      this.aviso = a;
    });
    const inicial = await reproductorEstado().catch(() => null);
    if (inicial) this.#recibir(inicial);
    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') void this.resincronizar();
      });
      window.addEventListener('focus', () => void this.resincronizar());
    }
  }

  #recibir(i: Instantanea): void {
    const cambioDePista = i.pistaId !== this.instantanea.pistaId;
    this.instantanea = i;
    this.#recibida = performance.now();
    this.#desde = 0;
    if (cambioDePista) void this.#cargarPista(i.pistaId);
    this.#ajustarReloj();
  }

  async #cargarPista(id: number | null): Promise<void> {
    this.picos = [];
    if (id === null) {
      this.pista = null;
      return;
    }
    const [[p], picos] = await Promise.all([
      pistasResumen([id]).catch(() => []),
      formaDeOnda(id).catch(() => [])
    ]);
    // Si mientras tanto cambió de pista, esta respuesta ya no vale.
    if (this.instantanea.pistaId === id) {
      this.pista = p ?? null;
      this.picos = picos;
    }
  }

  /** El reloj solo corre mientras suena: en reposo no se anima nada (ADR-008). */
  #ajustarReloj(): void {
    if (this.sonando && this.#reloj === null) {
      this.#reloj = setInterval(() => {
        this.#desde = (performance.now() - this.#recibida) / 1000;
        // Sin instantáneas nuevas, la interpolada podría alejarse del motor.
        if (performance.now() - this.#recibida >= RESINCRONIZAR_MS) void this.resincronizar();
      }, 250);
    } else if (!this.sonando && this.#reloj !== null) {
      clearInterval(this.#reloj);
      this.#reloj = null;
    }
  }

  orden(orden: OrdenReproductor): Promise<void> {
    return reproductorOrden(orden).catch((e: unknown) => {
      this.aviso = {
        codigo: e instanceof Error ? e.message : 'INTERNAL',
        pistaId: null
      };
    });
  }

  pausarReanudar = () => this.orden({ tipo: 'pausarReanudar' });
  siguiente = () => this.orden({ tipo: 'siguiente' });
  anterior = () => this.orden({ tipo: 'anterior' });
  buscar = (segundos: number) => this.orden({ tipo: 'buscar', segundos });
  volumen = (valor: number) => this.orden({ tipo: 'volumen', valor });

  /** El volumen de antes de silenciar, para volver a él y no al máximo. */
  #antesDeSilenciar = 1;

  alternarSilencio = () => {
    const actual = this.instantanea.volumen;
    if (actual > 0) {
      this.#antesDeSilenciar = actual;
      return this.volumen(0);
    }
    return this.volumen(this.#antesDeSilenciar);
  };
  alternarAleatorio = () => this.orden({ tipo: 'aleatorio', activo: !this.instantanea.aleatorio });

  /** Ninguno, todo y una, en ese orden. */
  rotarRepeticion = () => {
    const siguiente: Record<string, string> = { ninguno: 'todo', todo: 'uno', uno: 'ninguno' };
    return this.orden({
      tipo: 'repeticion',
      modo: siguiente[this.instantanea.repeticion] ?? 'ninguno'
    });
  };

  alternarKaraoke = () => this.orden({ tipo: 'karaoke', activo: !this.instantanea.karaokeActivo });

  /** Los botones de tres estados: desactivado, solo esta canción, persistente. */
  ciclarKaraoke = () => this.orden({ tipo: 'ciclarKaraoke' });
  ciclarModoSeguro = () => this.orden({ tipo: 'ciclarModoSeguro' });

  reproducirPistas = (ids: number[], desde = 0) =>
    this.orden({ tipo: 'reproducirPistas', ids, desde });
}

export const reproductor = new EstadoDelReproductor();

/** `m:ss`, o `h:mm:ss` a partir de una hora. */
export function formatoTiempo(segundos: number): string {
  if (!Number.isFinite(segundos) || segundos < 0) return '0:00';
  const total = Math.floor(segundos);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const ss = String(s).padStart(2, '0');
  return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${ss}` : `${m}:${ss}`;
}
