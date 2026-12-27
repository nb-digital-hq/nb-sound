<!--
  @component
  La barra de reproducción permanente: la pista a la izquierda, los controles y el
  progreso siempre en el centro, y a la derecha letras, karaoke, Modo seguro, cola,
  volumen y el menú ··· (con pantalla completa dentro). Cola, volumen y menú
  expanden la propia barra en lugar de abrir capas sueltas. El micrófono del karaoke y el escudo del Modo
  seguro viven aquí y no en una vista propia (ADR-007, ADR-020).
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import { goto } from '$app/navigation';
  import { escuchar, urlPortada } from '#lib/core/ipc/index.ts';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { enReproduciendo, urlVisible } from '#lib/core/rutaVisible.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';

  import { aEscalaBase, tramoReproduccion } from './anchos';
  import type { InfoModo } from './barra/info.ts';
  import { controlesDe, modoBarra, saltar } from './barra/modos.ts';
  import FormaDeOnda from './FormaDeOnda.svelte';
  import Icon from './Icon.svelte';

  const t = textos.reproductor;
  const i = $derived(reproductor.instantanea);
  const pista = $derived(reproductor.pista);
  /** Un mashup suena sin ser una pista: se controla, pero no se amplía. */
  const hayPista = $derived(i.pistaId !== null || i.mashupId != null);

  /*
   * Barras contextuales (docs/design/ui-conventions.md): la normal, la de la radio
   * propia, la de la radio en vivo, la del DJ Privado y la de los mashups. Cada una
   * enseña solo lo que el motor admite en ese modo, y lo suyo.
   */
  const modo = $derived(modoBarra(i));
  const c = $derived(controlesDe(modo));
  /** Con peticiones de la fiesta en espera, la cola se ve en cualquier modo (salvo
   * A ciegas): sonarán al acabar la canción y se pueden quitar desde ahí. */
  const verCola = $derived(c.cola || (modo !== 'ciego' && (i.colaFiesta?.length ?? 0) > 0));
  let info = $state<InfoModo | null>(null);
  const claveModo = $derived(
    modo === 'normal'
      ? 'normal'
      : `${modo}:${i.radio?.emisoraId}:${i.radio?.emision?.inicioMs}:${i.radio?.vivo}:${i.dj?.sesionId}:${i.mashupId}`
  );
  /** Sube cuando cambia algo de la radio o del DJ en otra parte: la barra se rehace. */
  let revision = $state(0);
  $effect(() => {
    if (modo === 'normal') return;
    let quitar: (() => void)[] = [];
    let vivo = true;
    const otra = () => revision++;
    void Promise.all([
      escuchar<null>('radio:cambio', otra),
      escuchar<number>('dj:cambio', otra)
    ]).then((u) => (vivo ? (quitar = u) : u.forEach((f) => f())));
    return () => {
      vivo = false;
      quitar.forEach((f) => f());
    };
  });
  $effect(() => {
    const clave = claveModo;
    void revision;
    if (clave === 'normal') {
      info = null;
      return;
    }
    let vigente = true;
    const m = modo;
    const inst = untrack(() => i);
    void import('./barra/info.ts').then(async (x) => {
      const v = await x.cargarInfo(m, inst);
      if (vigente) info = v;
    });
    return () => {
      vigente = false;
    };
  });
  const acciones = () => import('./barra/info.ts');
  const tb = textos.reproductor.barra;

  async function alternarFavorita() {
    const uuid = i.radio?.vivo;
    if (!uuid || !info) return;
    const nueva = await (
      await acciones()
    )
      .alternarFavoritaVivo(uuid, info.favorita)
      .catch(() => info?.favorita ?? false);
    if (info) info = { ...info, favorita: nueva };
  }

  /** Lo que cabe depende del ancho de la propia barra (`anchos.ts`). */
  let anchoBarra = $state(0);
  const tramo = $derived(
    tramoReproduccion(aEscalaBase(anchoBarra, aparienciaActual.actual.escala))
  );

  /** Mientras se arrastra, la barra sigue al dedo y no a la reproducción; el
   * arrastre se olvida si no termina en `change` (`core/posicion.ts`). */
  let arrastrando = $state<number | null>(null);
  const posicion = $derived(arrastrando ?? reproductor.posicion);
  const cancelarArrastre = () => (arrastrando = null);
  $effect(() => {
    void i.pistaId;
    void modo;
    void urlVisible().href;
    untrack(cancelarArrastre);
  });
  $effect(() => {
    window.addEventListener('blur', cancelarArrastre);
    document.addEventListener('visibilitychange', cancelarArrastre);
    return () => {
      window.removeEventListener('blur', cancelarArrastre);
      document.removeEventListener('visibilitychange', cancelarArrastre);
      cancelarArrastre();
    };
  });

  let portadaRota = $state(false);
  $effect(() => {
    void i.pistaId;
    portadaRota = false;
  });

  // La letra y el color de la pista que suena se piden ya: abrir Letras no
  // espera a nada ni pinta un fotograma sin ellos (`reproduciendo/precarga.ts`).
  $effect(() => {
    const id = pista?.id;
    if (id === undefined) return;
    const conPaleta = aparienciaActual.actual.colorPorPortada;
    void import('./reproduciendo/precarga.ts').then(({ precargar }) => precargar(id, conPaleta));
  });

  /*
   * Cola, volumen y el menú ··· no abren capas sueltas: la barra crece en su sitio.
   * Una sola superficie, del color y con el borde de la barra, sale de su borde
   * superior centrada en el botón que la pide y cambia de tamaño al pasar de uno a
   * otro, como las barras de escritorio que se expanden (Caelestia): no hay un
   * recuadro aparte que flote, la barra se hace más alta ahí.
   *
   * Es un popover manual y no `auto`: el automático se cierra de golpe y aquí el
   * cierre se anima (la superficie vuelve a la barra antes de desaparecer).
   */
  type Expansion = 'cola' | 'volumen' | 'menu';
  let expansion = $state<Expansion | null>(null);
  let capa: HTMLDivElement | undefined = $state();
  let barra: HTMLElement | undefined = $state();
  const botones: Partial<Record<Expansion, HTMLButtonElement>> = $state({});
  /** El tamaño medido del contenido que se muestra; la superficie lo sigue. */
  let medida = $state<{ de: Expansion | null; ancho: number; alto: number }>({
    de: null,
    ancho: 0,
    alto: 0
  });
  /**
   * Geometría de la superficie en píxeles CSS, relativa a la barra; 0 de alto es
   * "recogida". La capa ocupa fija todo el ancho de la barra y lo que hay encima;
   * dentro, la superficie (una caja con borde) se coloca y crece desde abajo, y
   * las esquinas la siguen con `transform`.
   */
  let geometria = $state({ izquierda: 0, ancho: 0, alto: 0, base: 0, barra: 0, x: 0, altoCapa: 0 });
  let radio = $state(0);
  const g = $derived(geometria);
  let conectando = $state(false);
  /** Los de la canción que sonaba al pedirlos: si cambia, el cajón no. */
  let creditosDe = $state.raw<typeof pista>(null);
  let cierre: ReturnType<typeof setTimeout> | undefined;
  const MARGEN = 8;

  /** Dónde va la superficie: centrada en el botón y sin salirse de la barra. */
  function colocar(e: Expansion, ancho: number, alto: number) {
    const boton = botones[e];
    if (!boton || !barra) return;
    const rb = barra.getBoundingClientRect();
    const r = boton.getBoundingClientRect();
    const max = Math.max(0, rb.width - MARGEN * 2);
    const a = Math.min(ancho, max);
    const centro = r.left + r.width / 2;
    const izquierda = Math.max(rb.left + MARGEN, Math.min(centro - a / 2, rb.right - MARGEN - a));
    // Un píxel por debajo del borde de la barra: lo tapa y las dos son una pieza.
    const base = window.innerHeight - rb.top - 1;
    geometria = {
      izquierda: izquierda - rb.left,
      ancho: a,
      alto,
      base,
      barra: rb.width,
      x: rb.left,
      altoCapa: Math.max(0, window.innerHeight - base)
    };
  }

  async function abrir(e: Expansion, porTeclado = false) {
    if (!capa) return;
    clearTimeout(cierre);
    expansion = e;
    // Abierta (o aún recogiéndose) solo cambia de forma; si no, sale del propio
    // botón: se coloca con su ancho y sin alto, se muestra, y al medirse lo que
    // contiene (`medir`) crece hasta su tamaño.
    if (!capa.matches(':popover-open')) {
      const r = botones[e]?.getBoundingClientRect();
      colocar(e, r?.width ?? 0, 0);
      await tick();
      if (expansion !== e || capa.matches(':popover-open')) return;
      capa.showPopover();
      // El tamaño de partida tiene que estar calculado antes del de llegada, o no
      // hay transición: un elemento que aparece no anima su primer estilo.
      void capa.offsetHeight;
      if (medida.ancho > 0 && medida.de === e) colocar(e, medida.ancho, medida.alto);
    }
    if (porTeclado) {
      await tick();
      capa.querySelector<HTMLElement>('.vista button:not(:disabled), .vista input')?.focus();
    }
  }

  function cerrar() {
    if (!expansion || !capa) return;
    const e = expansion;
    const boton = botones[e];
    colocar(e, boton?.getBoundingClientRect().width ?? 0, 0);
    expansion = null;
    const sup = capa.querySelector('.superficie') ?? capa;
    const ms = parseFloat(getComputedStyle(sup).transitionDuration) * 1000 || 0;
    clearTimeout(cierre);
    cierre = setTimeout(() => {
      if (expansion === null && capa?.matches(':popover-open')) capa.hidePopover();
    }, ms + 20);
    // El foco vuelve a quien abrió, si estaba dentro de lo que se cierra.
    if (capa.contains(document.activeElement)) boton?.focus();
  }

  function alternar(e: Expansion, ev?: MouseEvent) {
    if (expansion === e) cerrar();
    else void abrir(e, ev?.detail === 0);
  }

  /** Mide la vista que entra (no la que sale, que se desvanece encima). */
  function medir(nodo: HTMLElement, e: Expansion) {
    const ro = new ResizeObserver(() => {
      // Con la capa aún cerrada mide 0: no es un tamaño, es que no se ve.
      if (expansion !== e || nodo.offsetWidth === 0) return;
      medida = { de: e, ancho: nodo.offsetWidth, alto: nodo.offsetHeight };
      if (capa?.matches(':popover-open')) colocar(e, medida.ancho, medida.alto);
    });
    ro.observe(nodo);
    return { destroy: () => ro.disconnect() };
  }

  // Fuera de la superficie y de sus botones, o Escape, la recoge. Una ventana que
  // cambia de tamaño la recoloca.
  $effect(() => {
    if (!expansion) return;
    const fuera = (ev: PointerEvent) => {
      const destino = ev.target as Node | null;
      if (!destino || capa?.contains(destino)) return;
      if (Object.values(botones).some((b) => b?.contains(destino))) return;
      cerrar();
    };
    const tecla = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape' && !ev.defaultPrevented) cerrar();
    };
    const recolocar = () => {
      if (expansion) colocar(expansion, medida.ancho, medida.alto);
    };
    window.addEventListener('pointerdown', fuera, true);
    window.addEventListener('keydown', tecla);
    window.addEventListener('resize', recolocar);
    return () => {
      window.removeEventListener('pointerdown', fuera, true);
      window.removeEventListener('keydown', tecla);
      window.removeEventListener('resize', recolocar);
    };
  });

  // En pantalla completa, si la barra se esconde, lo que sale de ella también.
  $effect(() => {
    if (!pantalla.controlesVisibles) untrack(cerrar);
  });

  /** La rueda sobre el volumen lo sube o lo baja, abierto o no. */
  function rueda(ev: WheelEvent) {
    ev.preventDefault();
    const paso = ev.deltaY < 0 ? 0.05 : -0.05;
    void reproductor.volumen(Math.min(1, Math.max(0, i.volumen + paso)));
  }

  /** Con el foco en el altavoz, las flechas arriba y abajo hacen lo de la rueda. */
  function teclaVolumen(ev: KeyboardEvent) {
    if (ev.key !== 'ArrowUp' && ev.key !== 'ArrowDown') return;
    ev.preventDefault();
    const paso = ev.key === 'ArrowUp' ? 0.05 : -0.05;
    void reproductor.volumen(Math.min(1, Math.max(0, i.volumen + paso)));
  }

  /** Lo que cabe a cada lado de los controles: los dos lados miden lo mismo
   * para que aleatorio, reproducir, repetir y el tiempo queden en el centro. */
  let anchoExtra = $state(0);

  /** Letras y pantalla completa abren la vista de reproducción; otra vez, vuelven. */
  function abrirVista(letras: boolean) {
    if (i.ciego) return;
    const ruta = enReproduciendo();
    const tieneLetras = urlVisible().searchParams.has('letras');
    if (ruta && tieneLetras === letras) {
      history.back();
      return;
    }
    // Superficial: la vista de debajo no se desmonta (`rutaVisible`).
    void goto(letras ? '/reproduciendo?letras' : '/reproduciendo', {
      shallow: true,
      replace: ruta,
      state: {}
    });
  }

  // Los atajos de la carcasa (`atajos.ts`) piden la cola y la vista ampliada con
  // estos eventos: la barra es la dueña de las dos.
  $effect(() => {
    const cola = () => alternar('cola');
    const vista = (e: Event) => abrirVista((e as CustomEvent<{ letras: boolean }>).detail.letras);
    window.addEventListener('ns:cola', cola);
    window.addEventListener('ns:vista', vista);
    return () => {
      window.removeEventListener('ns:cola', cola);
      window.removeEventListener('ns:vista', vista);
    };
  });

  // Una canción sin instrumental o sin letra preparada no admite el modo: el
  // botón se queda en el estado elegido, apagado y sin poder cambiarlo, para que
  // no parezca que el modo se desactivó ni que se puede forzar en esta canción.
  const karaokeNoAplica = $derived(hayPista && !i.karaokeDisponible);
  const seguroNoAplica = $derived(hayPista && i.coberturaSegura === 'sinPreparar');

  // Con el Modo seguro activo, lo que suena sin filtrar se dice en el propio
  // botón (color y título), no en un aviso que tape la barra.
  const sinFiltrar = $derived(
    i.modoSeguro !== 'desactivado' &&
      (i.coberturaSegura === 'sinPreparar' || i.coberturaSegura === 'parcial')
  );
  const tituloSeguro = $derived(
    i.modoSeguro !== 'desactivado' && i.coberturaSegura
      ? `${t.modoSeguroModo[i.modoSeguro]}. ${t.cobertura[i.coberturaSegura]}`
      : t.modoSeguroModo[i.modoSeguro]
  );

  // Que la cola se haya parado porque nada era apto, o que una canción espere a
  // su letra, se avisa una vez al pasar, no en cada instantánea.
  let avisadoSinAptas = false;
  let avisadaEspera = false;
  $effect(() => {
    if (i.sinCancionesAptas && !avisadoSinAptas) notificar.informacion(t.sinCancionesAptas);
    avisadoSinAptas = i.sinCancionesAptas;
    if (i.esperandoPreparacion && !avisadaEspera) notificar.informacion(t.esperandoLetra);
    avisadaEspera = i.esperandoPreparacion;
  });

  function soltar(e: Event) {
    const valor = Number((e.currentTarget as HTMLInputElement).value);
    arrastrando = null;
    void reproductor.buscar(valor);
  }
</script>

<section
  class="reproductor"
  class:media={tramo === 'media'}
  class:estrecha={tramo === 'estrecha'}
  aria-label={t.region}
  bind:clientWidth={anchoBarra}
  bind:this={barra}
  style:--lado="{anchoExtra}px"
>
  <div class="pista">
    <button
      type="button"
      class="portada"
      disabled={!pista || i.ciego}
      onclick={() => abrirVista(false)}
      aria-label={t.expandir}
    >
      {#if i.ciego}
        <Icon nombre="aCiegas" tamano={24} />
      {:else if modo === 'mashup'}
        <!-- El mashup lleva su portada (la de la biblioteca), no la de la base. -->
        {#if info?.portadaPista != null && !portadaRota}
          <img
            draggable="false"
            src={urlPortada('pista', info.portadaPista, 160)}
            alt=""
            width="56"
            height="56"
            onerror={() => (portadaRota = true)}
          />
        {:else}
          <Icon nombre="ecualizador" tamano={24} />
        {/if}
      {:else if pista?.tienePortada && !portadaRota}
        <img
          draggable="false"
          src={urlPortada('pista', pista.id, 160)}
          alt=""
          width="56"
          height="56"
          onerror={() => (portadaRota = true)}
        />
      {:else}
        <Icon nombre="cancion" tamano={24} />
      {/if}
    </button>
    <div class="datos">
      {#if info?.etiqueta && !i.ciego}
        <span class="etiqueta-modo">{info.etiqueta}</span>
      {/if}
      {#if i.ciego}
        <span class="titulo">{t.aCiegas}</span>
        <span class="artista">{t.adivina}</span>
      {:else if modo === 'mashup'}
        <span class="titulo">{info?.titulo ?? t.mashup}</span>
        <span class="artista">{info?.detalle ?? ''}</span>
      {:else if modo === 'vivo'}
        <span class="titulo">{info?.titulo ?? tb.radioEnVivo}</span>
        <span class="artista">{i.radio?.tituloVivo ?? ''}</span>
      {:else if pista}
        <button type="button" class="titulo enlace-titulo" onclick={() => abrirVista(false)}>
          {pista.titulo}
        </button>
        {#if pista.artistaId !== null}
          <a href="/biblioteca/artista?id={pista.artistaId}" class="artista enlace">
            {pista.artista}
          </a>
        {:else}
          <span class="artista">{pista.artista}</span>
        {/if}
        {#if modo === 'radio' && (i.radio?.subtitulo || info?.despues)}
          <span class="album">
            {i.radio?.subtitulo ? tb.locutor(i.radio.subtitulo) : tb.despues(info?.despues ?? '')}
          </span>
        {:else if modo === 'dj' && i.dj}
          <span class="album">
            {i.dj.mezcla
              ? tb.mezclando(Math.round(i.dj.mezcla.progreso * 100))
              : tb.djPista(i.dj.posicion + 1, i.dj.total)}
          </span>
        {:else if pista.albumId !== null}
          <a href="/biblioteca/album?id={pista.albumId}" class="album enlace">
            {pista.album}
          </a>
        {:else}
          <span class="album">{pista.album}</span>
        {/if}
      {:else}
        <span class="titulo">{t.nadaSonando}</span>
        <span class="artista">{t.eligeAlgo}</span>
      {/if}
    </div>
  </div>

  <div class="centro">
    <div class="controles">
      {#if c.aleatorioYRepetir && tramo !== 'estrecha'}
        <button
          type="button"
          class="control conmutador"
          class:activo={i.aleatorio}
          aria-label={t.aleatorio}
          aria-pressed={i.aleatorio}
          title={t.aleatorio}
          onclick={reproductor.alternarAleatorio}
        >
          <Icon nombre="aleatorio" tamano={20} />
        </button>
      {:else if modo === 'radio'}
        <button
          type="button"
          class="control"
          aria-label={tb.alAire}
          title={tb.alAire}
          onclick={() => void acciones().then((x) => x.verAlAire())}
        >
          <Icon nombre="radio" tamano={20} />
        </button>
      {:else if modo === 'vivo'}
        <button
          type="button"
          class="control conmutador"
          class:activo={info?.favorita}
          aria-pressed={info?.favorita ?? false}
          aria-label={info?.favorita ? tb.quitarFavorita : tb.favorita}
          title={info?.favorita ? tb.quitarFavorita : tb.favorita}
          disabled={!info}
          onclick={() => void alternarFavorita()}
        >
          <Icon nombre="favorito" tamano={20} />
        </button>
      {:else if modo === 'dj' && i.dj && tramo !== 'estrecha'}
        {@const sesion = i.dj.sesionId}
        <button
          type="button"
          class="control"
          aria-label={tb.verSesion}
          title={tb.verSesion}
          onclick={() => void acciones().then((x) => x.verDj('privado', sesion))}
        >
          <Icon nombre="dj" tamano={20} />
        </button>
      {:else if modo === 'ciego'}
        <button
          type="button"
          class="control"
          aria-label={tb.verPartida}
          title={tb.verPartida}
          onclick={() => void goto('/a-ciegas')}
        >
          <Icon nombre="aCiegas" tamano={20} />
        </button>
      {:else if modo === 'mashup' && i.mashupId != null && tramo !== 'estrecha'}
        {@const id = i.mashupId}
        <button
          type="button"
          class="control"
          aria-label={tb.verMashup}
          title={tb.verMashup}
          onclick={() => void acciones().then((x) => x.verDj('mashups', id))}
        >
          <Icon nombre="dj" tamano={20} />
        </button>
      {/if}
      {#if c.saltos}
        <button
          type="button"
          class="control"
          aria-label={modo === 'dj' ? tb.volverAnterior : t.anterior}
          title={modo === 'dj' ? tb.volverAnterior : t.anterior}
          disabled={i.cola.length === 0 && !hayPista}
          onclick={reproductor.anterior}
        >
          <Icon nombre="anterior" tamano={20} />
        </button>
      {:else if modo === 'mashup'}
        <button
          type="button"
          class="control"
          aria-label={tb.atras10}
          title={tb.atras10}
          onclick={() => void reproductor.buscar(saltar(reproductor.posicion, -10, i.duracionSeg))}
        >
          <Icon nombre="atras" tamano={20} />
        </button>
      {/if}
      <button
        type="button"
        class="control principal"
        aria-label={modo === 'ciego'
          ? tb.callarFragmento
          : reproductor.sonando
            ? t.pausar
            : modo === 'radio' || modo === 'vivo'
              ? tb.volverAlDirecto
              : t.reproducir}
        title={modo === 'ciego'
          ? tb.callarFragmento
          : reproductor.sonando
            ? t.pausar
            : modo === 'radio' || modo === 'vivo'
              ? tb.volverAlDirecto
              : t.reproducir}
        disabled={i.cola.length === 0 && !hayPista && !i.radio && !i.ciego}
        onclick={reproductor.pausarReanudar}
      >
        <Icon nombre={reproductor.sonando ? 'pausa' : 'reproducir'} tamano={22} />
      </button>
      {#if c.saltos}
        <button
          type="button"
          class="control"
          aria-label={modo === 'dj' ? tb.mezclarYa : t.siguiente}
          title={modo === 'dj' ? tb.mezclarYa : t.siguiente}
          disabled={(i.cola.length === 0 && !hayPista) || (modo === 'dj' && !!i.dj?.mezcla)}
          onclick={reproductor.siguiente}
        >
          <Icon nombre="siguiente" tamano={20} />
        </button>
      {:else if modo === 'mashup'}
        <button
          type="button"
          class="control"
          aria-label={tb.adelante10}
          title={tb.adelante10}
          onclick={() => void reproductor.buscar(saltar(reproductor.posicion, 10, i.duracionSeg))}
        >
          <Icon nombre="adelante" tamano={20} />
        </button>
      {/if}
      {#if c.aleatorioYRepetir && tramo !== 'estrecha'}
        <button
          type="button"
          class="control conmutador"
          class:activo={i.repeticion !== 'ninguno'}
          aria-label={t.repeticion[i.repeticion as keyof typeof t.repeticion] ?? t.repetir}
          title={t.repeticion[i.repeticion as keyof typeof t.repeticion] ?? t.repetir}
          onclick={reproductor.rotarRepeticion}
        >
          <Icon nombre={i.repeticion === 'uno' ? 'repetirUna' : 'repetir'} tamano={20} />
        </button>
      {:else if modo === 'radio' || modo === 'vivo'}
        <button
          type="button"
          class="control"
          aria-label={tb.dejarRadio}
          title={tb.dejarRadio}
          onclick={() => void acciones().then((x) => x.dejarRadio())}
        >
          <Icon nombre="cerrar" tamano={20} />
        </button>
      {:else if modo === 'dj' && i.dj && i.pistaId !== null && tramo !== 'estrecha'}
        {@const d = i.dj}
        {@const pistaDj = i.pistaId}
        <button
          type="button"
          class="control"
          aria-label={tb.meGusta}
          title={tb.meGusta}
          onclick={() => void acciones().then((x) => x.meGustaDj(d.sesionId, d.posicion, pistaDj))}
        >
          <Icon nombre="favorito" tamano={20} />
        </button>
      {:else if modo === 'mashup' && i.mashupId != null && tramo !== 'estrecha'}
        {@const id = i.mashupId}
        <button
          type="button"
          class="control"
          aria-label={tb.aBiblioteca}
          title={tb.aBiblioteca}
          onclick={() => void acciones().then((x) => x.mashupABiblioteca(id))}
        >
          <Icon nombre="biblioteca" tamano={20} />
        </button>
      {/if}
    </div>
    {#if !c.progreso}
      <!-- Un flujo en vivo no tiene duración: se dice que es en directo y cómo va. -->
      <div class="progreso en-vivo" role="status">
        <span class="punto-vivo" class:caida={i.radio?.estadoVivo === 'caida'}></span>
        <span class="rotulo-vivo">{tb.enVivo}</span>
        <span class="estado-vivo"
          >{tb.estadosVivo[(i.radio?.estadoVivo ?? 'conectando') as keyof typeof tb.estadosVivo] ??
            ''}</span
        >
        {#if i.radio?.tituloVivo}
          {@const titulo = i.radio.tituloVivo}
          {@const emisora = info?.titulo ?? ''}
          <button
            type="button"
            class="guardar-vivo"
            aria-label={tb.guardarTitulo}
            title={tb.guardarTitulo}
            onclick={() => void acciones().then((x) => x.guardarTituloVivo(titulo, emisora))}
          >
            <Icon nombre="mas" tamano={16} />
          </button>
        {/if}
      </div>
    {:else}
      <div class="progreso">
        <span class="tiempo">{formatoTiempo(posicion)}</span>
        <div class="barra-onda">
          {#if reproductor.picos.length > 0}
            <FormaDeOnda
              picos={reproductor.picos}
              {posicion}
              duracion={i.duracionSeg}
              entradaSeg={i.dj?.entradaSeg ?? null}
              salidaSeg={i.dj?.salidaSeg ?? null}
            />
          {/if}
          <input
            type="range"
            class="deslizador"
            class:sobre-onda={reproductor.picos.length > 0}
            class:indicador={!c.buscar}
            aria-label={t.progreso}
            min="0"
            max={Math.max(i.duracionSeg, 0.001)}
            step="0.1"
            value={posicion}
            disabled={!hayPista || i.duracionSeg <= 0 || !c.buscar}
            style:--relleno={`${i.duracionSeg > 0 ? (posicion / i.duracionSeg) * 100 : 0}%`}
            oninput={(e) => (arrastrando = Number(e.currentTarget.value))}
            onchange={soltar}
            onpointercancel={cancelarArrastre}
            onblur={cancelarArrastre}
          />
        </div>
        <span class="tiempo">{formatoTiempo(i.duracionSeg)}</span>
      </div>
    {/if}
  </div>

  <div class="extra" bind:offsetWidth={anchoExtra}>
    {#if tramo === 'amplia' && c.letras}
      <button
        type="button"
        class="control conmutador"
        class:activo={enReproduciendo() && urlVisible().searchParams.has('letras')}
        aria-label={t.letras}
        title={t.letras}
        aria-pressed={enReproduciendo() && urlVisible().searchParams.has('letras')}
        disabled={!pista || i.ciego}
        onclick={() => abrirVista(true)}
      >
        <Icon nombre="letras" tamano={20} />
      </button>
    {/if}
    {#if tramo !== 'estrecha'}
      <!-- Siempre está, apagado si la canción no está preparada: si aparecía y
           desaparecía, la barra cambiaba de forma de una canción a otra. -->
      <!-- Tres estados, como la repetición: el punto lleno es "todas", el aro es
           "solo esta canción". Lo que pasa con una canción sin instrumental lo
           deciden los ajustes del karaoke, no el botón. -->
      {#if c.karaoke}
        <button
          type="button"
          class="control conmutador"
          class:activo={i.karaokeModo !== 'desactivado'}
          class:una={i.karaokeModo === 'cancion'}
          aria-label={t.karaokeModo[i.karaokeModo]}
          aria-pressed={i.karaokeModo !== 'desactivado'}
          title={karaokeNoAplica
            ? `${t.karaokeModo[i.karaokeModo]}. ${t.karaokeNoAplica}`
            : t.karaokeModo[i.karaokeModo]}
          disabled={!hayPista || karaokeNoAplica}
          onclick={reproductor.ciclarKaraoke}
        >
          <Icon nombre="microfono" tamano={20} />
        </button>
      {/if}
      {#if c.modoSeguro}
        <button
          type="button"
          class="control conmutador"
          class:activo={i.modoSeguro !== 'desactivado'}
          class:una={i.modoSeguro === 'cancion'}
          class:aviso={sinFiltrar}
          aria-label={tituloSeguro}
          aria-pressed={i.modoSeguro !== 'desactivado'}
          title={tituloSeguro}
          disabled={!hayPista || seguroNoAplica}
          onclick={reproductor.ciclarModoSeguro}
        >
          <Icon nombre="escudo" tamano={20} />
        </button>
      {/if}
    {/if}
    {#if verCola}
      <button
        type="button"
        bind:this={botones.cola}
        class="control cola conmutador"
        class:activo={expansion === 'cola'}
        aria-label={t.colaCon(i.cola.length)}
        aria-expanded={expansion === 'cola'}
        title={t.cola}
        onclick={(e) => alternar('cola', e)}
      >
        <Icon nombre="cola" tamano={20} />
        <span class="cuenta">{i.cola.length > 0 ? i.cola.length : ''}</span>
      </button>
    {/if}
    <button
      type="button"
      class="control conmutador"
      class:activo={expansion === 'volumen'}
      bind:this={botones.volumen}
      aria-label={t.volumen}
      aria-expanded={expansion === 'volumen'}
      title={t.volumen}
      onclick={(e) => alternar('volumen', e)}
      onwheel={rueda}
      onkeydown={teclaVolumen}
    >
      <Icon nombre={i.volumen > 0 ? 'volumen' : 'silencio'} tamano={20} />
    </button>
    <button
      type="button"
      bind:this={botones.menu}
      class="control conmutador"
      class:activo={expansion === 'menu'}
      aria-label={t.masOpciones}
      title={t.masOpciones}
      aria-haspopup="menu"
      aria-expanded={expansion === 'menu'}
      disabled={i.ciego}
      onclick={(e) => alternar('menu', e)}
    >
      <Icon nombre="masHorizontal" tamano={20} />
    </button>
  </div>
</section>

<!-- La barra crecida: una superficie que sale del borde de la barra. -->
<div
  class="expansion"
  class:recogida={expansion === null}
  popover="manual"
  bind:this={capa}
  style:left="{g.x}px"
  style:bottom="{g.base}px"
  style:width="{g.barra}px"
  style:height="{g.altoCapa}px"
>
  <span
    class="esquina izquierda"
    aria-hidden="true"
    bind:offsetWidth={radio}
    style:transform="translateX({g.izquierda - radio + 1}px)"
  ></span>
  <span
    class="esquina derecha"
    aria-hidden="true"
    style:transform="translateX({g.izquierda + g.ancho - 1}px)"
  ></span>
  <div
    class="superficie"
    style:left="{g.izquierda}px"
    style:width="{g.ancho}px"
    style:height="{Math.min(g.alto, g.altoCapa)}px"
  >
    {#key expansion}
      {#if expansion}
        <div
          class="vista"
          use:medir={expansion}
          in:fade={{ duration: 160, delay: 60 }}
          out:fade={{ duration: 100 }}
        >
          {#if expansion === 'cola'}
            {#await import('./PanelCola.svelte') then m}
              <m.default />
            {/await}
          {:else if expansion === 'volumen'}
            <div class="panel-volumen">
              <span class="pct-volumen">{Math.round(i.volumen * 100)}%</span>
              <div class="carril-vertical">
                <input
                  type="range"
                  class="deslizador deslizador-vertical"
                  aria-label={t.volumen}
                  aria-orientation="vertical"
                  min="0"
                  max="1"
                  step="0.01"
                  value={i.volumen}
                  style:--relleno={`${i.volumen * 100}%`}
                  oninput={(e) => reproductor.volumen(Number(e.currentTarget.value))}
                />
              </div>
              <button
                type="button"
                class="control"
                aria-label={i.volumen > 0 ? t.silenciar : t.quitarSilencio}
                title={i.volumen > 0 ? t.silenciar : t.quitarSilencio}
                onclick={reproductor.alternarSilencio}
              >
                <Icon nombre={i.volumen > 0 ? 'volumen' : 'silencio'} tamano={20} />
              </button>
            </div>
          {:else}
            {#await import('./MenuBarra.svelte') then m}
              <m.default
                oncerrar={cerrar}
                onconectar={() => (conectando = true)}
                oncreditos={() => (creditosDe = pista)}
                {tramo}
                onletras={() => abrirVista(true)}
              />
            {/await}
          {/if}
        </div>
      {/if}
    {/key}
  </div>
</div>

<!-- El diálogo de conectar se carga al abrirlo: no hace falta al arrancar. -->
{#if conectando}
  {#await import('./dispositivos/DialogoConectar.svelte') then m}
    <m.default abierto={conectando} oncerrar={() => (conectando = false)} />
  {/await}
{/if}
{#if creditosDe}
  {#await import('./creditos/CajonCreditos.svelte') then m}
    <m.default pista={creditosDe} oncerrar={() => (creditosDe = null)} />
  {/await}
{/if}

<style>
  /*
   * Los controles van siempre en el centro de la barra: los dos lados son columnas
   * iguales, y ninguna más estrecha que los extras (`--lado`, medido), así que los
   * extras no desbordan sobre "repetir" y la pista se recorta antes de empujar.
   */
  .reproductor {
    display: grid;
    grid-template-columns:
      minmax(max(var(--lado, 0px), 10rem), 1fr) minmax(0, 38rem)
      minmax(max(var(--lado, 0px), 10rem), 1fr);
    align-items: center;
    gap: var(--ns-espacio-4);
    height: var(--ns-alto-reproductor);
    padding: 0 var(--ns-espacio-4);
    background: var(--m3c-surface-container-low);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .pista {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  .portada {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 3.5rem;
    height: 3.5rem;
    padding: 0;
    border: none;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
    box-shadow: 0 2px 8px var(--m3c-shadow);
    cursor: pointer;
    transition: transform 120ms ease;
  }

  .portada:hover:not(:disabled) {
    transform: scale(1.04);
  }

  .portada:disabled {
    cursor: default;
    box-shadow: none;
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
    line-height: 1.3;
  }

  /* La línea del modo (emisora, sesión, mashup), como las etiquetas de Al aire. */
  .etiqueta-modo {
    overflow: hidden;
    color: var(--m3c-primary);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-overflow: ellipsis;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .titulo,
  .artista,
  .album {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .titulo {
    font-weight: 700;
  }

  .enlace-titulo {
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .enlace-titulo:hover {
    text-decoration: underline;
  }

  .artista {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .album {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .enlace {
    text-decoration: none;
  }

  .enlace:hover {
    color: var(--m3c-on-surface);
    text-decoration: underline;
  }

  .centro {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-width: 0;
  }

  .controles,
  .extra {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .extra {
    justify-self: end;
    width: max-content;
    justify-content: flex-end;
    gap: var(--ns-espacio-2);
  }

  .control {
    position: relative;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: 1px solid transparent;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    transition: background-color var(--ns-duracion-corta) var(--ns-curva);
  }

  .control:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .control:disabled {
    opacity: 0.38;
    cursor: default;
  }

  /*
   * Aleatorio, repetición, karaoke y los paneles: activos, el icono toma el acento
   * y lleva un punto debajo. Antes se rellenaban con el contenedor primario, que en
   * la mitad de los temas es casi el color del botón de reproducir: tres círculos
   * iguales y no se distinguía qué era un botón y qué un estado.
   */
  .conmutador.activo {
    background: color-mix(in srgb, var(--m3c-primary) 12%, transparent);
    color: var(--m3c-primary);
  }

  .conmutador.activo::after {
    content: '';
    position: absolute;
    bottom: 1px;
    left: 50%;
    width: 4px;
    height: 4px;
    border-radius: var(--ns-radio-pleno);
    background: currentColor;
    translate: -50% 0;
  }

  /* "Solo esta canción": un aro en lugar del punto. */
  .conmutador.activo.una::after {
    width: 5px;
    height: 5px;
    border: 1.5px solid currentColor;
    background: transparent;
  }

  /* Modo seguro activo y esta canción suena sin filtrar. */
  .conmutador.activo.aviso,
  .conmutador.activo.aviso:hover:not(:disabled) {
    background: color-mix(in srgb, var(--m3c-error) 12%, transparent);
    color: var(--m3c-error);
  }

  .conmutador.activo:hover:not(:disabled) {
    background: color-mix(in srgb, var(--m3c-primary) 20%, transparent);
    color: var(--m3c-primary);
  }

  .principal {
    width: 2.75rem;
    height: 2.75rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    box-shadow: 0 2px 8px var(--m3c-shadow);
  }

  .principal:hover:not(:disabled) {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    filter: brightness(1.08);
  }

  .cola {
    width: auto;
    padding: 0 var(--ns-espacio-2);
    display: flex;
    gap: var(--ns-espacio-1);
  }

  /* Ancho de cuatro cifras: la cuenta no empuja a los botones al crecer. */
  .cuenta {
    min-width: 4ch;
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    text-align: left;
  }

  .progreso {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 3rem;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
    max-width: 36rem;
  }

  /* En vivo no hay tiempo: el mismo sitio dice que es en directo y cómo va. */
  .progreso.en-vivo {
    display: flex;
    justify-content: center;
    gap: var(--ns-espacio-2);
    min-height: 1.5rem;
    font-size: var(--ns-texto-xs);
    color: var(--m3c-on-surface-variant);
  }

  .punto-vivo {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
  }

  .punto-vivo.caida {
    background: var(--m3c-error);
  }

  .rotulo-vivo {
    color: var(--m3c-primary);
    font-weight: 800;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .guardar-vivo {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .guardar-vivo:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .tiempo {
    font-size: var(--ns-texto-xs);
    color: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .barra-onda {
    position: relative;
    display: flex;
    align-items: center;
    height: 1.5rem;
  }

  .deslizador {
    appearance: none;
    width: 100%;
    height: 0.25rem;
    border-radius: var(--ns-radio-pleno);
    background: linear-gradient(
      to right,
      var(--m3c-primary) var(--relleno, 0%),
      var(--m3c-surface-container-highest) var(--relleno, 0%)
    );
    cursor: pointer;
  }

  .deslizador.sobre-onda {
    position: absolute;
    inset: 0;
    height: 100%;
    margin: 0;
    background: none;
  }

  .deslizador:disabled {
    cursor: default;
  }

  .deslizador::-webkit-slider-thumb {
    appearance: none;
    width: 0.875rem;
    height: 0.875rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-on-surface);
    border: 2px solid var(--m3c-primary);
  }

  /* Donde no se puede buscar (la radio propia es un reloj), el progreso es solo
     un indicador: sin tirador que invite a arrastrar. */
  .deslizador.indicador {
    pointer-events: none;
  }

  .deslizador.indicador::-webkit-slider-thumb {
    width: 0;
    height: 0;
    border: none;
    background: none;
  }

  /* Lo que no cabe ya está en el menú ···: aquí solo se aprieta lo que queda. */
  .reproductor.media,
  .reproductor.estrecha {
    gap: var(--ns-espacio-3);
    padding: 0 var(--ns-espacio-3);
  }

  .reproductor.estrecha {
    grid-template-columns:
      minmax(var(--lado, 7rem), 1fr) minmax(13rem, 30rem)
      minmax(var(--lado, 7rem), 1fr);
  }

  .reproductor.estrecha .portada {
    width: 3rem;
    height: 3rem;
  }

  .reproductor.media .album,
  .reproductor.estrecha .album {
    display: none;
  }

  .reproductor.estrecha .progreso {
    grid-template-columns: 2.5rem minmax(0, 1fr) 2.5rem;
    gap: var(--ns-espacio-1);
  }

  @container carcasa (max-width: 50rem) {
    .extra {
      gap: 0.25rem;
    }
  }

  /*
   * La barra crecida. La superficie tiene el fondo y el borde de la barra, sin
   * borde abajo (tapa el de la barra un píxel) y con dos esquinas cóncavas que la
   * unen a ella: se lee como la barra haciéndose más alta, no como una capa. Se
   * anima solo al abrir, cerrar o pasar de una a otra; en reposo no se mueve nada.
   */
  .expansion {
    --radio-expansion: var(--ns-radio-lg);
    --curva-expansion: cubic-bezier(0.2, 0, 0, 1);
    position: fixed;
    inset: auto;
    top: auto;
    right: auto;
    margin: 0;
    padding: 0;
    border: none;
    background: none;
    overflow: visible;
    pointer-events: none;
    contain: layout style;
  }

  /*
   * Una sola caja con su propio borde (sin el de abajo: tapa el de la barra). Se
   * anima su caja y no un recorte: con dos recortes animados a la vez, WebKitGTK
   * a veces dejaba uno sin repintar y asomaba el borde como un bloque de color.
   * Lo de dentro no depende de su tamaño (va anclado abajo y centrado), así que
   * cada paso solo mueve esta caja.
   */
  .superficie {
    position: absolute;
    bottom: 0;
    box-sizing: border-box;
    overflow: hidden;
    border: 1px solid var(--m3c-outline-variant);
    border-bottom: none;
    border-radius: var(--radio-expansion) var(--radio-expansion) 0 0;
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    pointer-events: auto;
    transition:
      left var(--ns-duracion-media) var(--curva-expansion),
      width var(--ns-duracion-media) var(--curva-expansion),
      height var(--ns-duracion-media) var(--curva-expansion);
  }

  /* Encima de la superficie: su borde lateral no puede seguir bajando por la
     curva hasta la barra (se cruzaban); la esquina lo convierte en la curva. */
  .esquina {
    position: absolute;
    z-index: 1;
    bottom: 0;
    left: 0;
    width: var(--radio-expansion);
    height: var(--radio-expansion);
    transition:
      transform var(--ns-duracion-media) var(--curva-expansion),
      opacity var(--ns-duracion-corta) var(--ns-curva);
  }

  .esquina.izquierda {
    background: radial-gradient(
      circle at 0 0,
      transparent calc(var(--radio-expansion) - 1px),
      var(--m3c-outline-variant) calc(var(--radio-expansion) - 1px),
      var(--m3c-outline-variant) var(--radio-expansion),
      var(--m3c-surface-container-low) var(--radio-expansion)
    );
  }

  .esquina.derecha {
    background: radial-gradient(
      circle at 100% 0,
      transparent calc(var(--radio-expansion) - 1px),
      var(--m3c-outline-variant) calc(var(--radio-expansion) - 1px),
      var(--m3c-outline-variant) var(--radio-expansion),
      var(--m3c-surface-container-low) var(--radio-expansion)
    );
  }

  /* Recogida, la superficie es apenas una línea: las esquinas sobrarían. */
  .expansion.recogida .esquina {
    opacity: 0;
  }

  /* Anclada abajo y centrada en la superficie (con `transform`): al crecer, el
     contenido sube desde la barra sin recolocarse. */
  .vista {
    position: absolute;
    bottom: 0;
    left: 50%;
    width: max-content;
    transform: translateX(-50%);
  }

  .panel-volumen {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-3) var(--ns-espacio-2) var(--ns-espacio-2);
  }

  .pct-volumen {
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
    min-width: 3ch;
    text-align: center;
  }

  /*
   * El deslizador vertical es el horizontal girado: los rangos verticales
   * nativos no son iguales en todos los WebKit. El carril reserva el sitio girado.
   */
  .carril-vertical {
    position: relative;
    width: 1.75rem;
    height: 8rem;
  }

  /* Centrado a mano: en una rejilla, un hijo más ancho que su pista se alinea
     al inicio y, girado, quedaba fuera del panel (recortado). */
  .deslizador-vertical {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 8rem;
    margin: 0;
    translate: -50% -50%;
    rotate: -90deg;
  }
</style>
