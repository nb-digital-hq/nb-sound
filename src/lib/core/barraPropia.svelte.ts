/**
 * La barra que una vista pone en el sitio de la de reproducción mientras hace falta:
 * la del editor de Estudio y la de práctica del Modo músico, con una canción abierta.
 * La vista la pone y la quita; la carcasa solo la pinta.
 */
import type { Component } from 'svelte';

export interface BarraPropia {
  componente: Component;
  /** El espacio, cuando el foco no está en nada que lo use. */
  pausar: () => void;
}

class SitioDeLaBarra {
  puesta = $state.raw<BarraPropia | null>(null);
}

export const sitioDeLaBarra = new SitioDeLaBarra();
