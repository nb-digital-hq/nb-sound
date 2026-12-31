<!--
  @component
  La carcasa, con la disposición de capas inspirada en Material 3 y NB Books:
  la barra lateral y la barra superior sobre la superficie de la ventana, el contenido
  en un lienzo redondeado de contenedor suave, y la barra de reproducción permanente.

  El reproductor es permanente y el contenido es lo único que se desplaza; el
  cromo que queda encima del contenido es opaco, sin desenfoques (ADR-008).
-->
<script lang="ts">
  import { recordarDesplazamiento } from '#lib/core/desplazamiento-diferido.ts';
  import { onMount, type Snippet } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';

  import { accionDeTecla, esCampoDeTexto } from '#lib/core/atajos.ts';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { sitioDeLaBarra } from '#lib/core/barraPropia.svelte.ts';
  import {
    abrirMinirreproductor,
    escuchar,
    sorprendeme,
    ubicacionMusica,
    type UbicacionMusica
  } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { importacion } from '#lib/core/importacion.svelte.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { permisos } from '#lib/core/permisos.svelte.ts';
  import { telefonos } from '#lib/core/movil.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { enReproduciendo as estaEnReproduciendo } from '#lib/core/rutaVisible.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';

  import { aEscalaBase, clasificarAncho } from './anchos';
  import BarraReproduccion from './BarraReproduccion.svelte';
  import BarraSuperior from './BarraSuperior.svelte';
  import NavLateral from './NavLateral.svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  let ancho = $state(0);
  /** Solo si la música cambió de sitio: entonces se pregunta o se avisa. */
  let ubicacion = $state<UbicacionMusica | null>(null);
  const clase = $derived(clasificarAncho(aEscalaBase(ancho, aparienciaActual.actual.escala)));
  const enReproduciendo = $derived(estaEnReproduciendo());
  // Abierta sobre otra vista, que queda montada debajo (ver `rutaVisible`); la
  // ruta propia /reproduciendo solo se usa si se entra directamente.
  const superpuesta = $derived(enReproduciendo && page.route.id !== '/reproduciendo');
  // Al volver a la ventana con la reproducción abierta no se oculta la vista un
  // fotograma para que WebKit rehaga sus capas: ese repintado se veía como un
  // parpadeo de la letra cada vez que se volvía a ella.

  // La reproducción ampliada es de la biblioteca: con ella abierta manda su barra.
  const propia = $derived(enReproduciendo ? null : sitioDeLaBarra.puesta);

  // Las vistas fijadas desplazan sus columnas por separado: Ajustes, para que el
  // índice de secciones no comparta desplazamiento con la sección abierta.
  const vistaFijada = $derived(
    page.url.pathname === '/playlists' || page.url.pathname === '/ajustes'
  );

  // Dónde se dejó cada vista que desplaza la carcasa; las fijadas desplazan sus
  // propias columnas y las recuerdan ellas.
  const claveDesplazamiento = $derived(
    vistaFijada ? null : (page.url.pathname || '/') + page.url.search
  );

  // Se abre donde se dejó: la ruta va al almacenamiento del webview al navegar.
  const ULTIMA_RUTA = 'ns:ultima-ruta';
  // Se lee al crear la carcasa, antes de que el efecto de abajo guarde la de ahora.
  const rutaGuardada = (() => {
    try {
      return localStorage.getItem(ULTIMA_RUTA);
    } catch {
      return null;
    }
  })();

  // En la aplicación instalada la primera URL es `tauri://localhost`, sin barra:
  // su `pathname` llega vacío y no "/". Se trataba como otra ruta: no se volvía a
  // la pantalla guardada y se guardaba una vacía.
  const enInicio = (ruta: string) => ruta === '' || ruta === '/';

  // El locutor del DJ Privado (1.1) presenta y cierra las sesiones: se mira en
  // cada instantánea con una sesión sonando, y su módulo solo se carga entonces.
  $effect(() => {
    const i = reproductor.instantanea;
    if (!i.dj) return;
    void i.posicionSeg;
    void import('#lib/core/locutorDj.svelte.ts').then((m) => m.locutorDj.vigilar());
  });

  $effect(() => {
    const ruta = (page.url.pathname || '/') + page.url.search;
    try {
      localStorage.setItem(ULTIMA_RUTA, ruta);
    } catch {
      // Sin almacenamiento se abre en Inicio, como siempre.
    }
  });

  onMount(() => {
    if (rutaGuardada && !enInicio(rutaGuardada) && enInicio(page.url.pathname)) {
      void goto(rutaGuardada, { replace: true });
    }
    void reproductor.arrancar();
    void pantalla.sincronizar();
    // NB Hub abre una vista desde su tablero o Spotlight NB (ADR-023).
    void escuchar<string>('suite:abrir', (ruta) => {
      const pista = /^pista\/(\d+)$/.exec(ruta);
      if (pista) void reproductor.orden({ tipo: 'reproducirPista', id: Number(pista[1]) });
      else if (ruta === 'radio') void goto('/radio');
    });
    // Si el teléfono arranca solo y el cortafuegos lo bloquea, se dice al abrir:
    // quien nunca entra en Dispositivos no lo vería, y parecería roto.
    void telefonos.arrancar().then(async () => {
      if (!telefonos.estado.activo) return;
      const red = await permisos.comprobar();
      if (red?.telefono === 'bloqueado') {
        notificar.error(textos.permisos.bloqueadoTitulo, textos.permisos.avisoAlAbrir);
      }
    });
    void importacion.arrancar();
    void ubicacionMusica()
      .then((u) => {
        if (u.perdida || u.recuperadaDe) ubicacion = u;
      })
      .catch(() => {});
  });

  function alPulsar(e: KeyboardEvent) {
    const accion = accionDeTecla({
      key: e.key,
      ctrlKey: e.ctrlKey,
      metaKey: e.metaKey,
      altKey: e.altKey,
      escribiendo: esCampoDeTexto(document.activeElement)
    });
    if (!accion) return;
    // Un botón con el foco ya responde al espacio: no se toca dos veces.
    if (accion === 'pausarReanudar' && document.activeElement instanceof HTMLButtonElement) return;
    // Con un diálogo o un menú abierto, Escape es suyo.
    if (accion === 'salir' && document.querySelector('dialog[open], [popover]:popover-open'))
      return;
    e.preventDefault();
    const i = reproductor.instantanea;
    const r = reproductor;
    const acciones: Record<typeof accion, () => unknown> = {
      pausarReanudar: propia ? propia.pausar : r.pausarReanudar,
      retroceder: () => r.buscar(Math.max(0, r.posicion - 10)),
      avanzar: () => r.buscar(r.posicion + 10),
      anterior: r.anterior,
      siguiente: r.siguiente,
      aleatorio: r.alternarAleatorio,
      repeticion: r.rotarRepeticion,
      karaoke: () => i.karaokeDisponible && r.alternarKaraoke(),
      subirVolumen: () => r.volumen(Math.min(1, i.volumen + 0.05)),
      bajarVolumen: () => r.volumen(Math.max(0, i.volumen - 0.05)),
      letras: () => window.dispatchEvent(new CustomEvent('ns:vista', { detail: { letras: true } })),
      ampliada: () =>
        window.dispatchEvent(new CustomEvent('ns:vista', { detail: { letras: false } })),
      cola: () => window.dispatchEvent(new CustomEvent('ns:cola')),
      mini: abrirMinirreproductor,
      pantallaCompleta: () => pantalla.alternar(),
      // Primero se sale de la pantalla completa; después, de la reproducción ampliada.
      salir: () => {
        if (pantalla.completa) return pantalla.alternar();
        if (enReproduciendo) history.back();
      },
      sorprendeme: async () => {
        const p = await sorprendeme().catch(() => null);
        if (p) notificar.informacion(textos.inicio.sorprendeme(p.titulo, p.artista));
      }
    };
    void acciones[accion]();
  }

  let temporizadorOcultar: ReturnType<typeof setTimeout> | undefined;

  let ultimoPuntero = { x: -1, y: -1 };

  /**
   * En pantalla completa, la reproducción esconde sus controles a los 3,5 s quieta.
   * Solo cuenta el ratón que se mueve de verdad: WebKit también emite `mousemove`
   * cuando lo que hay debajo se desplaza (la letra que avanza sola), y entonces
   * los controles no se escondían nunca.
   */
  function alMoverRaton(e: MouseEvent) {
    if (e.screenX === ultimoPuntero.x && e.screenY === ultimoPuntero.y) return;
    ultimoPuntero = { x: e.screenX, y: e.screenY };
    pantalla.controlesVisibles = true;
    if (!enReproduciendo || !pantalla.completa) return;
    clearTimeout(temporizadorOcultar);
    temporizadorOcultar = setTimeout(() => {
      pantalla.controlesVisibles = false;
    }, 3500);
  }

  $effect(() => {
    if (!enReproduciendo || !pantalla.completa) {
      clearTimeout(temporizadorOcultar);
      pantalla.controlesVisibles = true;
    }
  });
</script>

<svelte:window
  onkeydown={alPulsar}
  onmousemove={alMoverRaton}
  onresize={() => void pantalla.sincronizar()}
/>

<div
  class="carcasa"
  class:compacta={aparienciaActual.barraLateralCompacta}
  class:en-reproduciendo={enReproduciendo}
  class:inmersiva={enReproduciendo && pantalla.completa}
  class:ocultar-controles={enReproduciendo && pantalla.completa && !pantalla.controlesVisibles}
  data-ancho={clase}
  bind:clientWidth={ancho}
>
  <div
    class="lateral"
    class:oculta={enReproduciendo}
    class:suspendida={superpuesta}
    inert={enReproduciendo}
  >
    <NavLateral pendientes={importacion.pendientes} estrecha={clase !== 'amplio'} />
  </div>
  <div
    class="superior"
    class:oculta={enReproduciendo}
    class:suspendida={superpuesta}
    inert={enReproduciendo}
  >
    <BarraSuperior />
  </div>
  <div
    class="lienzo"
    class:en-reproduciendo={enReproduciendo && !superpuesta}
    class:suspendida={superpuesta}
  >
    <main
      class="contenido"
      class:en-reproduciendo={enReproduciendo && !superpuesta}
      class:vista-fijada={vistaFijada}
      class:tapada={superpuesta}
      inert={superpuesta}
      use:recordarDesplazamiento={claveDesplazamiento}
    >
      {@render children()}
    </main>
  </div>
  {#if superpuesta}
    <div class="contenido en-reproduciendo superpuesta">
      {#await import('./reproduciendo/VistaReproduciendo.svelte') then m}
        <m.default />
      {/await}
    </div>
  {/if}
  <!-- La de siempre sigue montada debajo: vuelve tal como estaba. -->
  <div class="reproductor" class:tapado={propia} inert={propia !== null}><BarraReproduccion /></div>
  {#if propia}<div class="reproductor"><propia.componente /></div>{/if}
</div>
{#if importacion.arrastrando}
  {#await import('./importacion/CapaArrastre.svelte') then m}
    <m.default />
  {/await}
{/if}
{#if importacion.progreso.activa || importacion.resumen}
  {#await import('./importacion/TarjetaImportacion.svelte') then m}
    <m.default />
  {/await}
{/if}
{#await import('./CapaGlobal.svelte') then m}
  <m.default />
{/await}
{#if ubicacion}
  {#await import('./ajustes/AvisoMusicaPerdida.svelte') then m}
    <m.default {ubicacion} />
  {/await}
{/if}

<style>
  .carcasa {
    position: relative;
    container: carcasa / inline-size;
    display: grid;
    grid-template-columns: var(--ns-ancho-lateral) minmax(0, 1fr);
    grid-template-rows: var(--ns-alto-superior) minmax(0, 1fr) var(--ns-alto-reproductor);
    grid-template-areas:
      'lateral superior'
      'lateral contenido'
      'lateral reproductor';
    height: 100vh;
    background: var(--m3c-surface);
  }

  .lateral {
    grid-area: lateral;
    /* La barra se mide a sí misma: con poca altura aprieta los destinos. */
    container: lateral / size;
    min-height: 0;
  }

  .superior {
    grid-area: superior;
  }

  /*
   * El lienzo del contenido: como en NB Books (ADR-012 / ADR-008), la jerarquía
   * visual la dan las capas y no los bordes toscos. El contenido flota en una
   * tarjeta redondeada de contenedor suave (surface-container-low) sobre la superficie
   * de la ventana.
   */
  .lienzo {
    position: relative;
    grid-area: contenido;
    min-height: 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--m3c-surface-container-low);
    border-radius: var(--ns-radio-xl);
    margin: 0 var(--ns-espacio-4) var(--ns-espacio-2) 0;
    overflow: hidden;
    position: relative;
  }

  .lienzo.en-reproduciendo {
    grid-area: 1 / 1 / 3 / -1;
    margin: 0;
    border-radius: 0;
    background: var(--m3c-surface);
  }

  .contenido {
    flex: 1 1 auto;
    min-height: 0;
    min-width: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: var(--ns-espacio-2) var(--ns-espacio-5) var(--ns-espacio-6);
  }

  /* Conserva la geometría y el estado de la vista de debajo. */
  .contenido.tapada,
  .lateral.oculta,
  .superior.oculta {
    visibility: hidden;
    pointer-events: none;
  }

  .suspendida {
    content-visibility: hidden;
  }

  .superpuesta {
    grid-area: 1 / 1 / 3 / -1;
    position: absolute;
    inset: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    background: var(--m3c-surface);
  }

  .contenido.en-reproduciendo {
    padding: 0;
    overflow: hidden;
  }

  .contenido.vista-fijada {
    overflow: hidden;
    padding: var(--ns-espacio-3) var(--ns-espacio-4) var(--ns-espacio-3) var(--ns-espacio-5);
  }

  .reproductor {
    grid-area: reproductor;
    min-width: 0;
  }

  .reproductor.tapado {
    visibility: hidden;
  }

  .carcasa.ocultar-controles .reproductor {
    transform: translateY(100%);
    opacity: 0;
    pointer-events: none;
  }

  /*
   * En pantalla completa la reproducción ocupa toda la altura y la barra flota
   * encima: al esconderse no deja una franja vacía abajo, y el contenido no se
   * recoloca cada vez que aparece.
   */
  .carcasa.en-reproduciendo .reproductor {
    grid-column: 1 / -1;
  }

  .carcasa.inmersiva .lienzo.en-reproduciendo,
  .carcasa.inmersiva .superpuesta {
    grid-row-end: -1;
  }

  .carcasa.inmersiva .reproductor {
    position: relative;
    z-index: 3;
    transition:
      transform 300ms var(--ns-curva),
      opacity 300ms var(--ns-curva);
  }

  .carcasa:not([data-ancho='amplio']),
  .carcasa.compacta {
    grid-template-columns: var(--ns-ancho-riel) minmax(0, 1fr);
  }
</style>
