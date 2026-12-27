<!--
  Ajustes, con patrón maestro-detalle (ADR-007).
  Navegación reactiva con panel lateral y renderizado exclusivo de la sección activa.
-->
<script lang="ts">
  import { estadoAjustes } from '#lib/core/estadoVistas.svelte.ts';
  import { salud } from '#lib/core/ipc/index.ts';
  import { hubAdministra, seguirVinculoHub, vinculoHub } from '#lib/core/vinculo-hub.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { textosHub } from '#lib/i18n/hub.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import Logo from '#lib/ui/Logo.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  const t = textos.ajustes;

  type SeccionAjustes =
    | 'biblioteca'
    | 'almacenamiento'
    | 'reproduccion'
    | 'apariencia'
    | 'hub'
    | 'atajos'
    | 'agregados'
    | 'modoSeguro'
    | 'karaoke'
    | 'voces'
    | 'permisos'
    | 'privacidad'
    | 'ia'
    | 'acerca';

  const SECCIONES: { id: SeccionAjustes; etiqueta: string; icono: NombreDeIcono }[] = [
    {
      id: 'biblioteca',
      get etiqueta() {
        return t.biblioteca;
      },
      icono: 'biblioteca'
    },
    {
      id: 'almacenamiento',
      get etiqueta() {
        return t.almacenamiento;
      },
      icono: 'almacenamiento'
    },
    {
      id: 'reproduccion',
      get etiqueta() {
        return t.reproduccion;
      },
      icono: 'ecualizador'
    },
    {
      id: 'apariencia',
      get etiqueta() {
        return t.apariencia;
      },
      icono: 'apariencia'
    },
    {
      id: 'hub',
      get etiqueta() {
        return textosHub.titulo;
      },
      icono: 'enlace'
    },
    {
      id: 'atajos',
      get etiqueta() {
        return t.atajos;
      },
      icono: 'teclado'
    },
    {
      id: 'agregados',
      get etiqueta() {
        return t.agregados;
      },
      icono: 'descargar'
    },
    {
      id: 'modoSeguro',
      get etiqueta() {
        return t.modoSeguro;
      },
      icono: 'escudo'
    },
    {
      id: 'karaoke',
      get etiqueta() {
        return t.karaoke;
      },
      icono: 'microfono'
    },
    {
      id: 'voces',
      get etiqueta() {
        return t.voces;
      },
      icono: 'volumen'
    },
    {
      id: 'permisos',
      get etiqueta() {
        return textos.permisos.titulo;
      },
      icono: 'red'
    },
    {
      id: 'privacidad',
      get etiqueta() {
        return t.privacidad;
      },
      icono: 'privacidad'
    },
    {
      id: 'ia',
      get etiqueta() {
        return t.ia;
      },
      icono: 'dj'
    },
    {
      id: 'acerca',
      get etiqueta() {
        return t.acercaDe;
      },
      icono: 'informacion'
    }
  ];

  let panel = $state<HTMLDivElement>();
  const SECCION_VALIDA = new Set<string>(SECCIONES.map((s) => s.id));
  let seccionActiva = $derived<SeccionAjustes>(
    SECCION_VALIDA.has(estadoAjustes.seccion)
      ? (estadoAjustes.seccion as SeccionAjustes)
      : 'biblioteca'
  );

  // Lo que NB Hub gestiona de esta copia se delega en él; sin NB Hub, todo sigue aquí.
  $effect(() => seguirVinculoHub());

  const version = salud()
    .then((informe) => informe.version)
    .catch(() => null);
</script>

<div class="ajustes">
  <nav class="indice" aria-label={t.secciones}>
    {#each SECCIONES as s (s.id)}
      <button
        type="button"
        class="pestana-seccion"
        class:activa={seccionActiva === s.id}
        aria-current={seccionActiva === s.id ? 'page' : undefined}
        onclick={() => {
          estadoAjustes.seccion = s.id;
          // Cada sección empieza arriba, no donde se dejó la anterior.
          panel?.scrollTo({ top: 0 });
        }}
      >
        <Icon nombre={s.icono} tamano={18} />
        <span>{s.etiqueta}</span>
      </button>
    {/each}
  </nav>

  <div class="contenido" bind:this={panel}>
    <!-- El índice ya dice dónde se está: el título solo lo leen los lectores de
         pantalla, y el contenido sube para ganar espacio. -->
    <h1 class="ns-solo-lectores">{t.titulo}</h1>

    {#if seccionActiva === 'biblioteca'}
      <section id="biblioteca" aria-labelledby="t-biblioteca">
        <h2 id="t-biblioteca">{t.biblioteca}</h2>
        {#await import('#lib/ui/ajustes/BloqueCarpeta.svelte') then m}
          <m.default />
        {/await}
      </section>
      <section id="copia">
        {#if vinculoHub.vinculada}
          {#await import('#lib/ui/hub/AvisoHub.svelte') then m}
            <m.default descripcion={textosHub.gestionadoCopia} />
          {/await}
        {:else}
          {#await import('#lib/ui/copia/BloqueCopia.svelte') then m}
            <m.default />
          {/await}
        {/if}
      </section>
    {:else if seccionActiva === 'almacenamiento'}
      {#await import('#lib/ui/ajustes/SeccionAlmacenamiento.svelte') then m}
        <m.default />
      {/await}
    {:else if seccionActiva === 'reproduccion'}
      {#await import('#lib/ui/ajustes/SeccionesEscucha.svelte') then m}
        <m.default seccion="reproduccion" />
      {/await}
    {:else if seccionActiva === 'apariencia'}
      {#await import('#lib/ui/ajustes/SeccionesEscucha.svelte') then m}
        <m.default seccion="apariencia" />
      {/await}
    {:else if seccionActiva === 'agregados' && hubAdministra()}
      <section aria-labelledby="t-agregados-hub">
        <h2 id="t-agregados-hub">{t.agregados}</h2>
        {#await import('#lib/ui/hub/AvisoHub.svelte') then m}
          <m.default descripcion={textosHub.gestionadoAgregados} />
        {/await}
      </section>
    {:else if seccionActiva === 'agregados'}
      {#await import('#lib/ui/agregados/SeccionAgregados.svelte') then m}
        <m.default />
      {/await}
      {#await import('#lib/ui/letras/SeccionTraduccion.svelte') then m}
        <m.default />
      {/await}
    {:else if seccionActiva === 'modoSeguro' || seccionActiva === 'karaoke'}
      {#await import('#lib/ui/ajustes/SeccionModos.svelte') then m}
        <m.default seccion={seccionActiva} />
      {/await}
    {:else if seccionActiva === 'voces'}
      {#await import('#lib/ui/ajustes/SeccionVoces.svelte') then m}
        <m.default />
      {/await}
    {:else if seccionActiva === 'permisos'}
      {#await import('#lib/ui/permisos/SeccionPermisos.svelte') then m}
        <m.default />
      {/await}
    {:else if seccionActiva === 'privacidad'}
      {#await import('#lib/ui/privacidad/SeccionesPrivacidad.svelte') then m}
        <m.default seccion="privacidad" />
      {/await}
    {:else if seccionActiva === 'hub'}
      {#await import('#lib/ui/hub/AccesoHub.svelte') then m}
        <m.default />
      {/await}
      {#await import('#lib/ui/hub/SeccionSuite.svelte') then m}
        <m.default />
      {/await}
    {:else if seccionActiva === 'atajos'}
      <section aria-labelledby="t-atajos">
        <h2 id="t-atajos">{t.atajos}</h2>
        <dl class="atajos">
          {#each t.listaAtajos as atajo (atajo.tecla)}
            <div>
              <dt><kbd>{atajo.tecla}</kbd></dt>
              <dd>{atajo.accion}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {:else if seccionActiva === 'ia'}
      {#await import('#lib/ui/privacidad/SeccionesPrivacidad.svelte') then m}
        <m.default seccion="ia" />
      {/await}
    {:else if seccionActiva === 'acerca'}
      <section id="acerca" aria-labelledby="t-acerca">
        <h2 id="t-acerca">{t.acercaDe}</h2>
        <div class="marca">
          <Logo />
          <div>
            <strong>{t.producto}</strong>
            {#await version then v}
              {#if v}<span>{t.version(v)}</span>{/if}
            {/await}
          </div>
        </div>
        {#if vinculoHub.gestionada}
          {#await import('#lib/ui/hub/AvisoHub.svelte') then m}
            <m.default descripcion={textosHub.gestionadoActualizaciones} />
          {/await}
        {:else}
          {#await import('#lib/ui/ajustes/BloqueActualizacion.svelte') then m}
            <m.default />
          {/await}
        {/if}
        <p>{t.licencia}</p>
        <p>{t.terceros}</p>
        <p>{t.modelos}</p>
      </section>
    {/if}
  </div>
</div>

<style>
  .atajos div {
    display: grid;
    grid-template-columns: 9rem minmax(0, 1fr);
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-2);
  }
  .atajos dd {
    margin: 0;
  }
  .marca {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-4);
  }

  .marca div {
    display: flex;
    flex-direction: column;
  }

  .marca strong {
    font-size: var(--ns-texto-xl);
  }

  .marca span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  /* Vista fijada (AppShell): cada columna se desplaza por su cuenta, así el
     índice se recorre entero aunque la sección abierta sea larga. */
  .ajustes {
    display: grid;
    grid-template-columns: 14rem minmax(0, 1fr);
    gap: var(--ns-espacio-6);
    height: 100%;
    min-height: 0;
  }

  .indice {
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    /* Cada columna se desplaza sola, sin barras a la vista. */
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding-top: var(--ns-espacio-2);
  }

  .pestana-seccion {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition:
      background-color var(--ns-duracion-corta) var(--ns-curva),
      color var(--ns-duracion-corta) var(--ns-curva);
  }

  .pestana-seccion:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .pestana-seccion.activa {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-weight: 700;
  }

  .contenido {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-5);
    max-width: 56rem;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
    padding-top: var(--ns-espacio-2);
    padding-bottom: var(--ns-espacio-6);
  }

  h1 {
    margin: 0;
    font-size: var(--ns-texto-xl);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    scroll-margin-top: var(--ns-espacio-4);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  @container carcasa (max-width: 60rem) {
    .ajustes {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto minmax(0, 1fr);
    }

    .indice {
      flex-direction: row;
      overflow-y: hidden;
      overflow-x: auto;
      padding-top: 0;
      padding-bottom: var(--ns-espacio-2);
      white-space: nowrap;
      gap: var(--ns-espacio-2);
      scrollbar-width: none;
      -webkit-overflow-scrolling: touch;
      overscroll-behavior-x: contain;
    }

    .pestana-seccion {
      flex-shrink: 0;
    }
  }
</style>
