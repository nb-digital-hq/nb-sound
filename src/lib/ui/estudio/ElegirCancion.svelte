<!--
  @component
  Elegir una canción de la biblioteca: buscarla o usar la que suena.
-->
<script lang="ts">
  import { bibliotecaPistas, type PistaResumen, urlPortada } from '#lib/core/ipc/index.ts';
  import { laOriginal } from '#lib/core/ipc/estudio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    onelegir: (p: PistaResumen) => void;
    /** Para crear versiones: de una versión no se saca otra. */
    soloOriginales?: boolean;
  }

  let { onelegir, soloOriginales = false }: Props = $props();

  const t = textosEstudio.versiones;
  const RESULTADOS = 8;
  let texto = $state('');
  let halladas = $state<PistaResumen[] | null>(null);

  async function elegir(p: PistaResumen) {
    const original = soloOriginales ? await laOriginal(p).catch(() => p) : p;
    if (original) onelegir(original);
    else notificar.informacion(t.sinOriginal);
  }

  $effect(() => {
    const q = texto.trim();
    if (!q) {
      halladas = null;
      return;
    }
    const espera = setTimeout(() => {
      void bibliotecaPistas(
        {
          texto: q,
          favoritas: false,
          sinVerificar: false,
          sinVersiones: soloOriginales,
          albumId: null,
          artistaId: null,
          orden: 'relevancia'
        },
        0,
        RESULTADOS
      )
        .then((r) => {
          if (texto.trim() === q) halladas = r.pistas;
        })
        .catch(() => undefined);
    }, 180);
    return () => clearTimeout(espera);
  });
</script>

<div class="buscador">
  <label class="caja">
    <Icon nombre="buscar" tamano={18} />
    <input type="search" bind:value={texto} placeholder={t.buscar} aria-label={t.buscar} />
  </label>
  {#if reproductor.pista}
    {@const actual = reproductor.pista}
    <button type="button" class="boton" onclick={() => void elegir(actual)}>{t.usarActual}</button>
  {/if}
</div>
{#if halladas}
  {#if halladas.length === 0}
    <p>{t.nada}</p>
  {:else}
    <ul>
      {#each halladas as p (p.id)}
        <li>
          <button type="button" class="hallada" onclick={() => void elegir(p)}>
            <img src={urlPortada('pista', p.id, 96)} alt="" width="40" height="40" />
            <span class="datos"><strong>{p.titulo}</strong><small>{p.artista}</small></span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
{/if}

<style>
  p,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .buscador,
  .hallada {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .caja {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .caja:focus-within {
    outline: 2px solid var(--m3c-primary);
  }

  /* La caja entera ya marca el foco. */
  .caja input:focus-visible {
    outline-color: transparent;
  }

  .caja input {
    flex: 1 1 auto;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .boton {
    flex-shrink: 0;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .hallada {
    width: 100%;
    padding: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .boton:hover,
  .hallada:hover {
    background: var(--m3c-surface-container-high);
  }

  img {
    flex-shrink: 0;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong,
  .datos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
