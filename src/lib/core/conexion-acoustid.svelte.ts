/**
 * La conexión con AcoustID mientras se aprueba en el navegador. Va aparte de la
 * política de red, que se carga al arrancar: esto solo lo usa Privacidad. Sigue
 * esperando aunque se salga de Ajustes.
 */

import {
  cancelarConexionAcoustId,
  clavesServicios,
  conectarAcoustId,
  type EnlacePorAprobar,
  estadoConexionAcoustId
} from '#lib/core/ipc/aparte.ts';
import { privacidad } from '#lib/core/privacidad.svelte.ts';

/** Cada cuánto se pregunta si la persona ya aprobó la conexión. */
const CADA_MS = 3000;

class ConexionAcoustId {
  enlace = $state<EnlacePorAprobar | null>(null);
  /** Cómo acabó la última que no salió. */
  sinConectar = $state<'rechazado' | 'caducado' | 'error' | null>(null);
  #espera: ReturnType<typeof setTimeout> | undefined;

  async conectar(): Promise<void> {
    clearTimeout(this.#espera);
    this.sinConectar = null;
    try {
      this.enlace = await conectarAcoustId();
      this.#vigilar(this.enlace);
    } catch {
      this.sinConectar = 'error';
    }
  }

  async cancelar(): Promise<void> {
    clearTimeout(this.#espera);
    this.enlace = null;
    await cancelarConexionAcoustId().catch(() => undefined);
  }

  #vigilar(enlace: EnlacePorAprobar): void {
    this.#espera = setTimeout(async () => {
      let estado: Awaited<ReturnType<typeof estadoConexionAcoustId>>;
      try {
        estado = await estadoConexionAcoustId();
      } catch {
        // Un corte de red no acaba la conexión: AcoustID dice cuándo caduca.
        estado = 'pendiente';
      }
      if (this.enlace !== enlace) return;
      if (estado === 'pendiente') {
        this.#vigilar(enlace);
        return;
      }
      this.enlace = null;
      if (estado === 'aprobado') privacidad.claves = await clavesServicios();
      else this.sinConectar = estado;
    }, CADA_MS);
  }
}

export const conexionAcoustId = new ConexionAcoustId();
