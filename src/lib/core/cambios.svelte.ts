/**
 * Cuándo cambió la biblioteca: contadores que suben cada vez que algo la cambia
 * (borrar, editar, importar, una playlist, la carpeta). Las vistas los leen en el
 * efecto que pide sus datos y se refrescan solas, sin recargar ni reiniciar: antes
 * una canción borrada seguía en Inicio, en el álbum y en Tu música hasta volver a
 * abrir la vista.
 *
 * Hay dos alcances. `biblioteca` sube con lo que cambia canciones, álbumes o
 * artistas; `playlists`, con lo que solo cambia playlists. Añadir una canción a
 * una playlist no cambia ninguna fila de Buscar, la Biblioteca, un álbum ni un
 * artista: con un único contador todas esas vistas volvían a pedir sus datos y
 * Buscar desmontaba sus resultados, parpadeaba y perdía el desplazamiento.
 *
 * La favorita no cuenta: se ve al momento en todas partes por `acciones.svelte.ts`,
 * y refrescar cada lista por un corazón movería las listas bajo el ratón.
 */
class Cambios {
  biblioteca = $state(0);
  playlists = $state(0);

  /** Cualquiera de los dos: para las vistas que enseñan las dos cosas. */
  get version(): number {
    return this.biblioteca + this.playlists;
  }

  /** `soloPlaylists`: el cambio solo toca playlists, no canciones. */
  avisar(soloPlaylists = false) {
    if (soloPlaylists) this.playlists += 1;
    else this.biblioteca += 1;
  }
}

export const cambios = new Cambios();

/** Los comandos del puente que cambian la biblioteca o sus playlists. */
export const COMANDOS_QUE_CAMBIAN: ReadonlySet<string> = new Set([
  'borrar_pista',
  'purgar_duplicados',
  'buscar_duplicados',
  'editar_pista',
  'editar_album',
  'completar_datos',
  'por_revisar_importar',
  'por_revisar_descartar',
  'carpeta_musica_aplicar',
  'crear_playlist',
  'renombrar_playlist',
  'borrar_playlist',
  'duplicar_playlist',
  'vaciar_playlist',
  'agregar_a_playlist',
  'quitar_de_playlist',
  'mover_en_playlist',
  'anclar_playlist',
  'crear_playlist_inteligente',
  'editar_playlist_inteligente',
  'regenerar_playlists_automaticas',
  'dj_guardar',
  'dj_renombrar',
  'mashup_a_biblioteca',
  'mashup_renombrar',
  'perfil_cambiar_foto'
]);
