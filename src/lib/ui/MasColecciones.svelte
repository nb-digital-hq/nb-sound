<!--
  @component
  Al pie del detalle de una colección, otras parecidas: más álbumes del artista o más
  canciones con versiones.
-->
<script lang="ts">
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  interface Props {
    titulo: string;
    icono?: NombreDeIcono;
    otras: readonly {
      clave: string | number;
      href: string;
      titulo: string;
      dato: string;
      portada: string | null;
    }[];
  }

  let { titulo, icono = 'album', otras }: Props = $props();
  const id = $props.id();
</script>

<section class="mas" aria-labelledby={id}>
  <h2 {id}>{titulo}</h2>
  <div class="rejilla">
    {#each otras as o (o.clave)}
      <a class="tarjeta" href={o.href}>
        <div class="portada">
          {#if o.portada}
            <img draggable="false" src={o.portada} alt="" />
          {:else}
            <Icon nombre={icono} tamano={32} />
          {/if}
        </div>
        <strong class="titulo" title={o.titulo}>{o.titulo}</strong>
        <span class="dato">{o.dato}</span>
      </a>
    {/each}
  </div>
</section>

<style>
  .mas {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    margin-top: var(--ns-espacio-6);
    padding-top: var(--ns-espacio-5);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .mas h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
    gap: var(--ns-espacio-3);
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-2);
    border-radius: var(--ns-radio-md);
    text-decoration: none;
    color: var(--m3c-on-surface);
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .tarjeta:hover {
    background: var(--m3c-surface-container-high);
  }

  .portada {
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: var(--ns-radio-sm);
    overflow: hidden;
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .titulo {
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .dato {
    font-size: var(--ns-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
</style>
