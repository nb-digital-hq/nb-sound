<!--
  @component
  Estudio (ADR-025): cómo suena la música y las versiones que se crean de ella.
  Lo abierto vive en `estado`: al volver de otra vista sigue como se dejó.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { bibliotecaPistas, pistasResumen, playlistPistas } from '#lib/core/ipc/index.ts';
  import { laOriginal } from '#lib/core/ipc/estudio.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';

  import EditorEstudio from './EditorEstudio.svelte';
  import { estudio, type Pestana } from './estado.svelte.ts';
  import SonidoEstudio from './SonidoEstudio.svelte';
  import VersionesDeCancion from './VersionesDeCancion.svelte';
  import VersionesEstudio from './VersionesEstudio.svelte';

  const t = textosEstudio;
  const PESTANAS: readonly Pestana[] = ['sonido', 'versiones', 'editor'];

  $effect(() => {
    void estudio.cargar();
  });

  /** La canción cuyas versiones están abiertas; en negativo, una versión suelta. */
  const abierta = $derived(Number(page.url.searchParams.get('cancion')) || null);
  /** Con una canción abierta se ve solo ella, como un álbum en la Biblioteca. */
  const cancion = $derived(estudio.pestana === 'versiones' ? abierta : null);

  /** Las que admite un pedido. */
  const MAX_LOTE = 500;

  // Desde el menú de una canción, un álbum o una playlist se llega con ellos ya
  // elegidos.
  async function elegir(parametros: Pick<URLSearchParams, 'get'>) {
    const numero = (clave: string) => {
      const n = Number(parametros.get(clave));
      return Number.isInteger(n) && n > 0 ? n : null;
    };
    const [pista, album, playlist] = [numero('pista'), numero('album'), numero('playlist')];
    if (pista) {
      const [p] = await pistasResumen([pista]);
      const original = p && (await laOriginal(p));
      if (!original) return;
      estudio.pista = original;
      estudio.lote = null;
    } else if (album || playlist) {
      const { pistas } = playlist
        ? await playlistPistas(playlist, 0, MAX_LOTE)
        : await bibliotecaPistas(
            {
              texto: null,
              favoritas: false,
              sinVerificar: false,
              sinVersiones: true,
              albumId: album,
              artistaId: null,
              orden: 'albumAsc'
            },
            0,
            MAX_LOTE
          );
      if (pistas.length === 0) return;
      const nombre = parametros.get('nombre') ?? pistas[0]?.album ?? '';
      estudio.lote = { nombre, ids: pistas.map((p) => p.id) };
    } else {
      const parte = PESTANAS.find((p) => p === parametros.get('parte'));
      if (parte) estudio.pestana = parte;
      return;
    }
    estudio.pestana = 'versiones';
  }

  $effect(() => {
    void elegir(page.url.searchParams).catch(() => undefined);
  });
</script>

<section class="vista">
  {#if !cancion}
    <header>
      <h1>{t.titulo}</h1>
      <p>{t.subtitulo}</p>
    </header>
    <div class="pestanas" role="tablist" aria-label={t.secciones}>
      {#each PESTANAS as p (p)}
        <button
          type="button"
          role="tab"
          class="pestana"
          class:activa={estudio.pestana === p}
          aria-selected={estudio.pestana === p}
          onclick={() => {
            estudio.pestana = p;
            if (abierta) void goto(`/estudio?parte=${p}`);
          }}
        >
          {t.pestanas[p]}
        </button>
      {/each}
    </div>
  {/if}
  {#if estudio.pestana === 'sonido'}
    <SonidoEstudio />
  {:else if estudio.pestana === 'versiones'}
    {#if cancion}
      <VersionesDeCancion id={cancion} />
    {:else}
      <VersionesEstudio />
    {/if}
  {:else}
    <EditorEstudio />
  {/if}
</section>

<style>
  .vista {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--ns-texto-xl);
  }

  p {
    margin-top: var(--ns-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .pestanas {
    display: flex;
    align-self: flex-start;
    gap: var(--ns-espacio-1);
    padding: 2px;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .pestana {
    min-width: 6rem;
    height: 2.125rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    cursor: pointer;
  }

  .pestana:hover:not(.activa) {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .pestana.activa {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
    font-weight: 700;
    box-shadow: 0 1px 3px var(--m3c-shadow);
  }
</style>
