/**
 * El locutor del DJ Privado (1.1): una frase al empezar una sesión y otra al
 * terminar, si se activa y hay una voz instalada. Mira la instantánea del
 * reproductor: la primera pista de una sesión la presenta; a los últimos
 * segundos de la última, la cierra. Cada sesión, una vez de cada.
 */
import { djLocutor } from '#lib/core/ipc/index.ts';
import { reproductor } from '#lib/core/reproductor.svelte.ts';

const CLAVE = 'nb-sound.dj.locutor';
/** Cuántos segundos antes del final de la última pista se despide. */
const CIERRE_SEG = 14;

function leer(): boolean {
  try {
    return localStorage.getItem(CLAVE) === '1';
  } catch {
    return false;
  }
}

let activo = $state(leer());
let presentada: number | null = null;
let cerrada: number | null = null;

export const locutorDj = {
  get activo(): boolean {
    return activo;
  },
  fijar(valor: boolean): void {
    activo = valor;
    try {
      localStorage.setItem(CLAVE, valor ? '1' : '0');
    } catch {
      // Sin almacenamiento local, dura lo que la ventana.
    }
  },
  /** Se llama con cada instantánea (desde la vista del DJ, mientras existe). */
  vigilar(): void {
    if (!activo) return;
    const i = reproductor.instantanea;
    const dj = i.dj;
    if (!dj || i.estado !== 'reproduciendo') return;
    if (dj.posicion === 0 && presentada !== dj.sesionId && i.posicionSeg < 8) {
      presentada = dj.sesionId;
      void djLocutor(dj.sesionId, false).catch(() => undefined);
    }
    if (
      dj.posicion === dj.total - 1 &&
      cerrada !== dj.sesionId &&
      i.duracionSeg > 0 &&
      i.duracionSeg - i.posicionSeg <= CIERRE_SEG
    ) {
      cerrada = dj.sesionId;
      void djLocutor(dj.sesionId, true).catch(() => undefined);
    }
  }
};
