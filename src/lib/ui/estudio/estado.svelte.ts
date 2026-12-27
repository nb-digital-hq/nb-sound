/**
 * Lo abierto en Estudio y el sonido puesto. Vive fuera de los componentes: al
 * volver de otra vista todo sigue como se dejó.
 */

import {
  type Cadena,
  type EstadoEstudio,
  type EstadoReglas,
  estudioEstado,
  estudioPoner,
  estudioProbar,
  estudioReglas,
  type Sonido
} from '#lib/core/ipc/estudio.ts';
import { type AjustesEcualizador, ecualizador, type PistaResumen } from '#lib/core/ipc/index.ts';
import { notificar } from '#lib/core/notificaciones.svelte.ts';
import { reproductor } from '#lib/core/reproductor.svelte.ts';
import { textosEstudio } from '#lib/i18n/estudio.ts';

export type Pestana = 'sonido' | 'versiones' | 'editor';

/** Un álbum o una playlist: el mismo estilo para todas sus canciones. */
export interface Lote {
  nombre: string;
  ids: readonly number[];
}

/** Sin tocar el mando este tiempo, el sonido se guarda. */
const GUARDAR_TRAS = 500;
/** Entre pruebas al arrastrar: el motor ya suaviza cada cambio. */
const ENTRE_PRUEBAS = 40;

class EstadoDeEstudio {
  pestana = $state<Pestana>('sonido');
  pista = $state<PistaResumen | null>(null);
  lote = $state.raw<Lote | null>(null);
  datos = $state<EstadoEstudio | null>(null);
  reglas = $state.raw<EstadoReglas | null>(null);
  /** El ecualizador de diez bandas: con él encendido, la mejora no se enciende. */
  eq = $state.raw<AjustesEcualizador | null>(null);
  #guardar: ReturnType<typeof setTimeout> | undefined;
  #probar: ReturnType<typeof setTimeout> | undefined;
  /** Suena el original en lugar del sonido puesto, para comparar. No se guarda. */
  comparando = $state(false);

  async cargar() {
    [this.datos, this.eq] = await Promise.all([
      estudioEstado().catch(() => this.datos),
      ecualizador().catch(() => this.eq)
    ]);
  }

  /** Solo las listas: lo que se está ajustando no se pisa con lo guardado. */
  async recargarGuardados() {
    const e = await estudioEstado().catch(() => null);
    if (!e || !this.datos) return;
    this.datos.sonidos = e.sonidos;
    this.datos.recetas = e.recetas;
  }

  async recargarReglas() {
    this.reglas = await estudioReglas().catch(() => this.reglas);
  }

  /** El que se oye: el que se puso solo o el elegido. */
  get sonido(): Sonido | null {
    return this.reglas?.automatico?.sonido ?? this.datos?.sonido ?? null;
  }

  /** Pone el ecualizador de diez bandas, salvo con la mejora encendida. */
  ecualizar(nuevo: AjustesEcualizador) {
    if (nuevo.activo && this.sonido?.encendido) {
      notificar.informacion(textosEstudio.sencillo.bloqueado);
      return;
    }
    this.eq = nuevo;
    void reproductor.orden({ tipo: 'ecualizador', ajustes: nuevo });
  }

  /** Cambia el sonido: se oye al momento y se guarda al soltar. */
  poner(cambio: Partial<Sonido>) {
    if (!this.datos) return;
    if (cambio.encendido && this.eq?.activo) {
      notificar.informacion(textosEstudio.sonido.bloqueado);
      return;
    }
    // Tocar algo es querer oírlo.
    this.comparando = false;
    if (cambio.cadena) {
      // Un sonido nuevo parte del que se oye y sustituye al que se puso solo.
      this.datos.sonido = { ...(this.sonido ?? this.datos.sonido), ...cambio };
      if (this.reglas?.automatico) this.reglas = { ...this.reglas, automatico: null };
    } else {
      this.datos.sonido = { ...this.datos.sonido, ...cambio };
      const a = this.reglas?.automatico;
      if (this.reglas && a) {
        const automatico =
          cambio.encendido === false ? null : { ...a, sonido: { ...a.sonido, ...cambio } };
        this.reglas = { ...this.reglas, automatico };
      }
    }
    this.#probar ??= setTimeout(() => {
      this.#probar = undefined;
      if (this.sonido && !this.comparando) {
        void estudioProbar($state.snapshot(this.sonido) as Sonido).catch(() => undefined);
      }
    }, ENTRE_PRUEBAS);
    clearTimeout(this.#guardar);
    this.#guardar = setTimeout(() => void this.#persistir(), GUARDAR_TRAS);
  }

  /** Mover un mando enciende Studio y deja de ser el sonido de fábrica. */
  ajustar(cambio: Partial<Cadena>) {
    if (!this.sonido) return;
    this.poner({
      cadena: { ...this.sonido.cadena, ...cambio },
      base: null,
      guardado: null,
      encendido: true
    });
  }

  /** Pasa del sonido puesto al original y al revés. */
  comparar(si: boolean) {
    if (!this.sonido || this.comparando === si) return;
    this.comparando = si;
    const s = $state.snapshot(this.sonido) as Sonido;
    void estudioProbar({ ...s, encendido: si ? false : s.encendido }).catch(() => undefined);
  }

  async #persistir() {
    if (!this.datos) return;
    // Guardar también lo pone: mientras se compara, espera.
    if (this.comparando) {
      this.#guardar = setTimeout(() => void this.#persistir(), GUARDAR_TRAS);
      return;
    }
    await estudioPoner($state.snapshot(this.datos.sonido)).catch(() =>
      notificar.error(textosEstudio.sonido.error)
    );
  }
}

export const estudio = new EstadoDeEstudio();
