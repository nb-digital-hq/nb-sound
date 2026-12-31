<!--
  @component
  La barra lateral, con la disposición inspirada en Material 3 y NB Books:
  el logo arriba, los destinos agrupados bajo sus rótulos como contenedores en
  forma de píldora (ADR-008), y al pie, Por revisar (si hay pendientes) y Ajustes.
  La jerarquía visual se apoya en capas y superficies, sin bordes toscos.

  En ventanas estrechas se queda en riel: solo iconos, con la etiqueta como nombre
  accesible y en el `title`.
-->
<script lang="ts">
  import { page } from '$app/state';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import {
    AJUSTES,
    estaActivo,
    POR_REVISAR,
    SECCIONES,
    type Destino
  } from '#lib/core/navegacion.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';

  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  interface Props {
    /** Archivos que esperan en Por revisar. */
    pendientes?: number;
    /** La ventana es estrecha: la barra va en riel aunque el usuario la quiera entera. */
    estrecha?: boolean;
  }

  let { pendientes = 0, estrecha = false }: Props = $props();

  const esCompacta = $derived(estrecha || aparienciaActual.barraLateralCompacta);
  const pie = $derived<Destino[]>(pendientes > 0 ? [POR_REVISAR, AJUSTES] : [AJUSTES]);
</script>

{#snippet enlace(destino: Destino)}
  {@const activo = estaActivo(destino, page.url.pathname)}
  <li>
    <a
      href={destino.ruta}
      class="destino"
      class:activo
      aria-current={activo ? 'page' : undefined}
      title={esCompacta ? destino.etiqueta : undefined}
    >
      <span class="icono"><Icon nombre={destino.icono} tamano={20} /></span>
      <span class="etiqueta">{destino.etiqueta}</span>
      {#if destino.id === 'por-revisar'}
        <span class="contador" aria-label={textos.nav.pendientes(pendientes)}>{pendientes}</span>
      {/if}
    </a>
  </li>
{/snippet}

<nav class="lateral" aria-label={textos.nav.principal}>
  <div class="marca" aria-label={textos.app.nombre}>
    <Logo />
  </div>

  {#each SECCIONES as seccion (seccion.etiqueta)}
    <section class="seccion">
      <h2 class="rotulo">{seccion.etiqueta}</h2>
      <ul>
        {#each seccion.destinos as destino (destino.id)}
          {@render enlace(destino)}
        {/each}
      </ul>
    </section>
  {/each}

  <div class="pie">
    <ul>
      {#each pie as destino (destino.id)}
        {@render enlace(destino)}
      {/each}
    </ul>

    <div class="pie-colapso">
      {#if !estrecha}
        <button
          type="button"
          class="boton-colapso"
          onclick={() => aparienciaActual.alternarBarraLateral()}
          title={esCompacta ? textos.nav.expandirLateral : undefined}
          aria-label={esCompacta ? textos.nav.expandirLateral : textos.nav.colapsarLateral}
        >
          <span class="icono">
            <Icon nombre={esCompacta ? 'derecha' : 'izquierda'} tamano={20} />
          </span>
          <span class="etiqueta">
            {esCompacta ? textos.nav.expandirLateral : textos.nav.colapsarLateral}
          </span>
        </button>
      {/if}
      <button
        type="button"
        class="boton-colapso boton-pantalla"
        onclick={() => void pantalla.alternar()}
        title={pantalla.completa
          ? textos.reproductor.salirPantallaCompleta
          : textos.reproductor.pantallaCompleta}
        aria-label={pantalla.completa
          ? textos.reproductor.salirPantallaCompleta
          : textos.reproductor.pantallaCompleta}
        aria-pressed={pantalla.completa}
      >
        <span class="icono">
          <Icon
            nombre={pantalla.completa ? 'salirPantallaCompleta' : 'pantallaCompleta'}
            tamano={20}
          />
        </span>
      </button>
    </div>
  </div>
</nav>

<style>
  .lateral {
    display: flex;
    flex-direction: column;
    /* Todo a la vista en cualquier ventana: lo que se aprieta sale de la altura de la
       propia barra, así que vale también con la interfaz ampliada. */
    gap: clamp(var(--ns-espacio-1), 1.6cqh, var(--ns-espacio-4));
    height: 100%;
    padding: clamp(var(--ns-espacio-2), 1.6cqh, var(--ns-espacio-4)) var(--ns-espacio-3) 0;
    background: var(--m3c-surface);
    overflow-y: auto;
  }

  .marca {
    display: grid;
    place-items: center;
    padding-bottom: clamp(0rem, 0.8cqh, var(--ns-espacio-2));

    --logo-tamano: clamp(2.25rem, 8cqh, 4.5rem);
  }

  .rotulo {
    margin: 0 0 clamp(0rem, 0.5cqh, var(--ns-espacio-2));
    padding: 0 var(--ns-espacio-4);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: clamp(0rem, 0.4cqh, var(--ns-espacio-1));
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pie {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .marca,
  .seccion,
  .pie,
  .pie-colapso {
    flex-shrink: 0;
  }

  .destino {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    width: 100%;
    min-height: clamp(1.75rem, 4.4cqh, 2.75rem);
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    color: var(--m3c-on-surface-variant);
    text-decoration: none;
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .destino:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  /* El destino activo en píldora tonal suave Material 3, reservando --m3c-primary para CTAs. */
  .destino.activo {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .icono {
    display: grid;
    place-items: center;
    color: var(--m3c-on-surface-variant);
    flex-shrink: 0;
  }

  .activo .icono {
    color: var(--m3c-on-secondary-container);
  }

  .etiqueta {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .contador {
    min-width: 1.5rem;
    padding: 0 var(--ns-espacio-2);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-error);
    color: var(--m3c-on-error);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    line-height: 1.5rem;
    text-align: center;
  }

  /*
   * El pie mide lo mismo que la barra de reproducción y su raya está a la misma
   * altura que el borde de ella: la ventana se lee como un solo marco.
   */
  .pie-colapso {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    height: var(--ns-alto-reproductor);
    margin: 0 calc(-1 * var(--ns-espacio-3));
    padding: 0 var(--ns-espacio-3);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .boton-colapso {
    display: flex;
    flex: 1;
    min-width: 0;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    background: transparent;
    border: none;
    border-radius: var(--ns-radio-pleno);
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .boton-pantalla {
    flex: 0 0 auto;
    justify-content: center;
    width: 2.75rem;
    padding: 0;
  }

  .boton-colapso:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  /* En riel: la carcasa no es amplia (ver anchos.ts) o está en modo compacto manual. */
  :global(.carcasa:not([data-ancho='amplio'])),
  :global(.carcasa.compacta) {
    .lateral {
      align-items: center;
      padding-inline: var(--ns-espacio-2);
    }

    .marca {
      --logo-tamano: 2.75rem;
    }

    .rotulo,
    .etiqueta {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    .destino,
    .boton-colapso {
      position: relative;
      justify-content: center;
      width: 2.75rem;
      min-height: clamp(1.75rem, 4.4cqh, 2.75rem);
      padding: 0;
      border-radius: var(--ns-radio-pleno);
      margin: 0 auto;
    }

    .pie-colapso {
      width: auto;
      height: auto;
      flex-direction: column;
      justify-content: center;
      padding: var(--ns-espacio-2) var(--ns-espacio-2);
    }

    .contador {
      position: absolute;
      top: 0.125rem;
      right: 0.125rem;
      min-width: 1.125rem;
      line-height: 1.125rem;
      padding: 0 var(--ns-espacio-1);
    }
  }

  /* Muy baja: los rótulos ceden su sitio, pero siguen para los lectores de pantalla. */
  @container lateral (max-height: 40rem) {
    .rotulo {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
</style>
