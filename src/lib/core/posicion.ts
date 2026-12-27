/**
 * La posición que se enseña de lo que suena. Hay una sola fuente: la última
 * instantánea del motor más lo transcurrido desde que llegó. Nada la pone a
 * mano: un arrastre del progreso solo la tapa mientras dura, y se suelta pase lo
 * que pase (soltar, cancelar el puntero, perder el foco, cambiar de vista o de
 * pista). Antes un arrastre que no recibía `change` (la barra se rehacía al
 * abrir o cerrar Letras) dejaba el contador clavado en un valor viejo.
 */

export interface BasePosicion {
  posicionSeg: number;
  duracionSeg: number;
  sonando: boolean;
}

/** La posición del motor en `ahoraMs`, acotada a la duración. */
export function posicionInterpolada(b: BasePosicion, recibidaMs: number, ahoraMs: number): number {
  const desde = b.sonando ? Math.max(0, ahoraMs - recibidaMs) / 1000 : 0;
  return Math.min(Math.max(0, b.posicionSeg + desde), b.duracionSeg || Number.POSITIVE_INFINITY);
}

/** Cada cuánto, mientras suena, se vuelve a pedir la posición real al motor. */
export const RESINCRONIZAR_MS = 3000;

/** Un arrastre del progreso: tapa la posición solo mientras dura. */
export class Arrastre {
  valor: number | null = null;

  mover(v: number): void {
    this.valor = Number.isFinite(v) ? v : null;
  }

  /** Lo suelta y devuelve a dónde buscar (o `null` si no había arrastre). */
  soltar(): number | null {
    const v = this.valor;
    this.valor = null;
    return v;
  }

  /** Lo olvida sin buscar: el puntero se canceló, se perdió el foco o la vista cambió. */
  cancelar(): void {
    this.valor = null;
  }

  mostrar(real: number): number {
    return this.valor ?? real;
  }
}
