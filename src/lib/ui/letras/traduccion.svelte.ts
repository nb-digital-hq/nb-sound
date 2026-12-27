/**
 * La traducción local de la letra que se está mirando: la pide al abrir el modo
 * bilingüe y la sigue (cola, progreso, descarga del traductor, letra que Letras
 * acaba de sacar del audio) hasta tenerla. Quien la usa crea otra al cambiar de
 * canción o de idioma.
 */
import { agregadoInstalar, alCambiarLosAgregados } from '#lib/core/ipc/aparte.ts';
import {
  alCambiarLasLetras,
  alCambiarLaTraduccion,
  type EstadoTraduccion,
  letrasTraduccionAuto
} from '#lib/core/ipc/letras.ts';

export class TraduccionLetra {
  estado = $state<EstadoTraduccion | null>(null);
  fallo = $state(false);
  #pista: number;
  #destino: string | null;
  #vigente = true;
  #quitar: Promise<() => void>[] = [];
  #pendiente: ReturnType<typeof setTimeout> | undefined;
  /** Se pide al abrir y cuando cambia con qué o qué traducir: seguir el avance no
   * vuelve a meter en la cola la que se quitó en la consola. */
  #pedir = true;

  /** `destino`: `null`, el idioma de Ajustes. */
  constructor(pista: number, destino: string | null) {
    this.#pista = pista;
    this.#destino = destino;
    void this.refrescar();
    this.#quitar.push(
      alCambiarLaTraduccion((p) => {
        if (p === this.#pista || p === 0) this.#programar(p === 0);
      }),
      alCambiarLosAgregados(() => this.#programar(true)),
      alCambiarLasLetras(() => this.#programar(true))
    );
  }

  /** Los avisos de progreso llegan seguidos: se agrupan en uno por fotograma largo. */
  #programar(pedir: boolean) {
    this.#pedir ||= pedir;
    if (this.#pendiente !== undefined) return;
    this.#pendiente = setTimeout(() => {
      this.#pendiente = undefined;
      void this.refrescar();
    }, 120);
  }

  async refrescar() {
    const pedir = this.#pedir;
    this.#pedir = false;
    try {
      const e = await letrasTraduccionAuto(this.#pista, this.#destino, pedir);
      if (this.#vigente) {
        this.estado = e;
        this.fallo = false;
      }
    } catch {
      if (this.#vigente) this.fallo = true;
    }
  }

  /** Descargar el traductor básico: el gesto da el permiso de descargar agregados. */
  async descargar() {
    try {
      await agregadoInstalar('traduccionBasica');
    } catch {
      this.fallo = true;
    }
    await this.refrescar();
  }

  /** La segunda línea traducida de un verso, o vacía. */
  linea(i: number): string {
    const e = this.estado;
    return e?.estado === 'lista' ? (e.lineas[i] ?? '') : '';
  }

  destruir() {
    this.#vigente = false;
    clearTimeout(this.#pendiente);
    for (const q of this.#quitar) void q.then((f) => f());
  }
}
