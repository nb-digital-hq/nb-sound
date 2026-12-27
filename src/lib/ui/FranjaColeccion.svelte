<!--
  @component
  La franja de arriba del detalle de una colección: volver, la portada grande sobre un
  degradado de sus colores, qué es, su título y sus datos. La comparten el álbum y una
  canción con sus versiones, para que se vean igual.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import { ambiente } from '#lib/ui/ambiente.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  interface Props {
    /** La pista de la que salen los colores. */
    pistaId: number | null;
    volver: string;
    onvolver: () => void;
    /** Sin él, la colección aún se está cargando y solo está el botón de volver. */
    titulo?: string | undefined;
    tipo?: string;
    portada?: string | null;
    icono?: NombreDeIcono;
    /** El artista y sus datos, separados por puntos. */
    children?: Snippet;
  }

  let {
    pistaId,
    volver,
    onvolver,
    titulo,
    tipo = '',
    portada = null,
    icono = 'album',
    children
  }: Props = $props();
</script>

<div class="fondo">
  <header class="franja" use:ambiente={pistaId}>
    <button type="button" class="volver" onclick={onvolver} title={volver}>
      <Icon nombre="atras" tamano={18} />
      <span>{volver}</span>
    </button>
    {#if titulo !== undefined}
      <div class="cabecera">
        <div class="portada">
          {#if portada}
            <img draggable="false" src={portada} alt="" />
          {:else}
            <Icon nombre={icono} tamano={64} />
          {/if}
        </div>
        <div class="datos">
          <span class="tipo">{tipo}</span>
          <h1 class="titulo">{titulo}</h1>
          <p class="sub">{@render children?.()}</p>
        </div>
      </div>
    {/if}
  </header>
</div>

<style>
  .fondo {
    --fondo-lienzo: var(--m3c-surface-container-low);
  }

  .franja {
    /* Se resuelve en `.fondo`, fuera del ambiente: dentro, los tokens son los de la
       portada, y el degradado tiene que acabar en el color de fuera. */
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    margin: calc(-1 * var(--ns-espacio-2)) calc(-1 * var(--ns-espacio-5)) 0;
    padding: var(--ns-espacio-4) var(--ns-espacio-5) var(--ns-espacio-5);
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--m3c-primary-container) 70%, var(--fondo-lienzo)) 0%,
      var(--fondo-lienzo) 100%
    );
    color: var(--m3c-on-surface);
  }

  .volver {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: 0;
    border: none;
    background: none;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    cursor: pointer;
    transition: color var(--ns-duracion-corta) var(--ns-curva);
  }

  .volver:hover {
    color: var(--m3c-on-surface);
  }

  .cabecera {
    display: flex;
    align-items: flex-end;
    gap: var(--ns-espacio-5);
  }

  .portada {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 14rem;
    height: 14rem;
    overflow: hidden;
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    box-shadow: 0 12px 32px var(--m3c-shadow);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    min-width: 0;
  }

  .tipo {
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .titulo {
    margin: 0;
    font-size: clamp(var(--ns-texto-2xl), 4.5vw, var(--ns-texto-4xl));
    line-height: 1.02;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    /* Sitio para las colas de «g» y «p», que el recorte se llevaría. */
    margin-bottom: -0.16em;
    padding-bottom: 0.16em;
  }

  .sub {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .sub :global(.artista) {
    color: var(--m3c-on-surface);
    font-weight: 700;
    text-decoration: none;
  }

  .sub :global(a.artista:hover) {
    text-decoration: underline;
  }
</style>
