/**
 * La cola de «¿Quién canta?», viva fuera de su cajón: averiguarlo tarda minutos y
 * sigue aunque se cierre. Avisa solo de las canciones pedidas una a una.
 */
import { SvelteMap } from 'svelte/reactivity';

import {
  alCambiarQuienCanta,
  type ColaVoces,
  type GrupoPistas,
  type PedidoVoces,
  quienCanta,
  quienCantaCola,
  quienCantaPedir
} from '#lib/core/ipc/creditos.ts';
import { notificar } from '#lib/core/notificaciones.svelte.ts';
import { textosCreditos } from '#lib/i18n/creditos.ts';

const t = textosCreditos;

class Voces {
  estado = $state.raw<ColaVoces | null>(null);
  /** Cuántas veces ha cambiado lo que se sabe de cada canción. */
  readonly cambios = new SvelteMap<number, number>();
  /** Las pedidas una a una, con su título. */
  readonly #pedidas = new Map<number, string>();
  /** Las que se están viendo: a quien ya lo ve no se le avisa. */
  readonly #mirando = new Set<number>();
  #escucha: Promise<unknown> | undefined;
  #pendiente: ReturnType<typeof setTimeout> | undefined;

  /** Desde aquí se sigue la cola; llamarlo otra vez solo la vuelve a leer. */
  seguir(): void {
    this.#escucha ??= alCambiarQuienCanta((pista, acabo) => {
      if (acabo) {
        this.cambios.set(pista, (this.cambios.get(pista) ?? 0) + 1);
        void this.#avisar(pista);
      }
      this.#programar();
    });
    void this.refrescar();
  }

  mirar(id: number): () => void {
    this.#mirando.add(id);
    return () => this.#mirando.delete(id);
  }

  /** De 0 a 1 si se está averiguando, `null` si espera y `undefined` si no. */
  avanceDe(id: number): number | null | undefined {
    const e = this.estado;
    if (e?.ahora?.pista === id) return e.ahora.avance;
    return e?.cola.cola.some((c) => c.pista === id) ? null : undefined;
  }

  /** Lanza `NsError` si no se pudo. */
  async pedir(grupo: GrupoPistas, titulo = ''): Promise<PedidoVoces> {
    this.seguir();
    if (grupo.tipo === 'pista') this.#pedidas.set(grupo.id, titulo);
    const p = await quienCantaPedir(grupo);
    await this.refrescar();
    return p;
  }

  async refrescar(): Promise<void> {
    this.estado = await quienCantaCola().catch(() => this.estado);
  }

  #programar() {
    this.#pendiente ??= setTimeout(() => {
      this.#pendiente = undefined;
      void this.refrescar();
    }, 200);
  }

  async #avisar(pista: number) {
    const titulo = this.#pedidas.get(pista);
    // Pausar o quitar también la suelta: solo se avisa si ya no está en la cola.
    await this.refrescar();
    if (titulo === undefined || this.avanceDe(pista) !== undefined) return;
    this.#pedidas.delete(pista);
    if (this.#mirando.has(pista)) return;
    if (await quienCanta(pista).catch(() => null))
      notificar.exito(t.averiguado(titulo), t.averiguadoAyuda);
    else notificar.informacion(t.noAveriguado(titulo));
  }
}

export const voces = new Voces();
