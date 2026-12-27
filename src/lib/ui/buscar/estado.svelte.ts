/**
 * La pestaña de Buscar y los filtros de las letras: sobreviven a seguir
 * escribiendo (cada letra cambia la dirección) y a entrar en una canción y
 * volver.
 */
import type { FiltrosVersos, Tema } from '#lib/core/ipc/versos.ts';

export const PESTANAS = [
  'todo',
  'canciones',
  'artistas',
  'albumes',
  'playlists',
  'letras',
  'temas'
] as const;
export type PestanaBuscar = (typeof PESTANAS)[number];

export const SIN_FILTROS: Readonly<FiltrosVersos> = {
  tema: null,
  idioma: null,
  decada: null,
  animo: null,
  energia: null
};

class EstadoBuscar {
  pestana = $state<PestanaBuscar>('todo');
  filtros = $state<FiltrosVersos>({ ...SIN_FILTROS });
  /** El tema abierto en la pestaña Temas. */
  tema = $state<Tema | null>(null);

  quitarFiltros() {
    this.filtros = { ...SIN_FILTROS };
  }
}

export const estadoBuscar = new EstadoBuscar();
