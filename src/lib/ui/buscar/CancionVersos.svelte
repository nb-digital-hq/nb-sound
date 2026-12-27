<!--
  @component
  Una canción encontrada por su letra: su portada y sus datos, y los versos que
  coinciden. Pulsar la canción la reproduce; pulsar un verso, desde ese verso.
-->
<script lang="ts">
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import type { CancionPorLetra, VersoHallado } from '#lib/core/ipc/versos.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosVersos } from '#lib/i18n/versos.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    cancion: CancionPorLetra;
    onreproducir: () => Promise<unknown>;
  }

  let { cancion, onreproducir }: Props = $props();
  const t = textosVersos;
  const p = $derived(cancion.pista);
  const suena = $derived(reproductor.instantanea.pistaId === p.id);

  async function desde(v: VersoHallado) {
    if (!suena) await onreproducir();
    // Un respiro antes del verso: caer justo en la primera sílaba la corta.
    if (v.inicioMs !== null) await reproductor.buscar(Math.max(0, v.inicioMs / 1000 - 0.4));
  }
</script>

{#snippet trozos(lista: VersoHallado['trozos'])}
  {#each lista as z, i (i)}{#if z.coincide}<mark>{z.texto}</mark>{:else}{z.texto}{/if}{/each}
{/snippet}

<article class="cancion" class:suena>
  <button type="button" class="cabecera" title={t.reproducir} onclick={() => void onreproducir()}>
    <span class="portada">
      {#if p.tienePortada}<img
          draggable="false"
          src={urlPortada('pista', p.id, 128)}
          alt=""
          loading="lazy"
          decoding="async"
        />{:else}<Icon nombre="cancion" tamano={24} />{/if}
    </span>
    <span class="datos">
      <strong>{p.titulo}</strong>
      <span>{p.artista}</span>
    </span>
  </button>
  <ul class="versos">
    {#each cancion.versos as v, i (i)}
      <li>
        {#if v.inicioMs !== null}
          {@const hora = formatoTiempo(v.inicioMs / 1000)}
          <button
            type="button"
            class="verso"
            title={t.desdeElVerso(hora)}
            onclick={() => void desde(v)}
          >
            <span class="texto">
              {@render trozos(v.trozos)}
              {#if v.traduccion.length > 0}<small>{@render trozos(v.traduccion)}</small>{/if}
            </span>
            <span class="hora">{hora}</span>
          </button>
        {:else}
          <span class="verso quieto">
            <span class="texto">
              {@render trozos(v.trozos)}
              {#if v.traduccion.length > 0}<small>{@render trozos(v.traduccion)}</small>{/if}
            </span>
          </span>
        {/if}
      </li>
    {/each}
  </ul>
  {#if cancion.temas.length > 0}
    <p class="temas">{cancion.temas.map((x) => t.temas.nombres[x]).join(' · ')}</p>
  {/if}
</article>

<style>
  .cancion {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-3);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
  }

  .cabecera {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .portada {
    display: grid;
    flex: none;
    place-items: center;
    width: 3rem;
    height: 3rem;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong,
  .datos span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .datos strong {
    font-size: var(--ns-texto-md);
  }

  .cabecera:hover strong,
  .suena .datos strong {
    color: var(--m3c-primary);
  }

  .datos span,
  .temas {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .versos {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .verso {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    width: 100%;
    padding: var(--ns-espacio-1) var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-md);
    line-height: 1.45;
    text-align: left;
  }

  button.verso {
    cursor: pointer;
  }

  button.verso:hover {
    background: var(--m3c-surface-container-highest);
  }

  .texto {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .texto small {
    display: block;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  mark {
    background: transparent;
    color: var(--m3c-primary);
    font-weight: 700;
  }

  .hora {
    flex: none;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .temas {
    margin: 0;
    padding: 0 var(--ns-espacio-2);
    font-size: var(--ns-texto-xs);
  }
</style>
