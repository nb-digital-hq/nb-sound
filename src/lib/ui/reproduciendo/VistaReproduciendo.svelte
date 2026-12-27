<!--
  La reproducción expandida: la portada grande, título, artista y álbum con sus fichas,
  sobre un fondo dinámico del color de la portada.

  Ofrece dos modos limpios a pantalla completa:
  - Modo Portada: Arte del álbum protagónico con iluminación ambiental y metadatos.
  - Modo Letras: Letras inmersivas centradas vertical y horizontalmente que abarcan
    toda la vista, sincronizadas al milisegundo y desplazables.

  Con una letra preparada por palabra (ADR-020), la unidad es la palabra: se
  resalta la que suena y pulsarla lleva a su momento; la línea no es un botón.
  Una palabra sin tiempo propio se ve, pero no se pulsa: no se inventa adónde
  llevaría. El reloj es el del reproductor, leído en cada fotograma solo mientras
  suena y se ve la letra.

  En Letras, la cabecera lleva el buscador de versos, la tarjeta del verso y el
  modo de ver la letra (a la izquierda de "Ver portada"); se esconden solos a los
  pocos segundos sin mover el ratón. Con la tarjeta abierta la letra deja de
  seguir la canción: se eligen los versos tocándolos y el panel de al lado
  enseña la tarjeta y sus opciones.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { untrack } from 'svelte';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { urlVisible } from '#lib/core/rutaVisible.svelte.ts';
  import { lineaEn, palabrasEn } from '#lib/ui/letras/tiempos.ts';
  import { centrador } from '#lib/ui/letras/centrar.ts';
  import type { KaraokeFiesta } from '#lib/bindings/KaraokeFiesta.ts';
  import type { QuienCanta } from '#lib/bindings/QuienCanta.ts';
  import { agregadosEstado, alCambiarFiesta, fiestaKaraoke } from '#lib/core/ipc/aparte.ts';
  import { type Letra, urlPortada } from '#lib/core/ipc/index.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import type { LetraPreparada } from '#lib/core/ipc/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { type EstructuraVisible, reproductorSecciones } from '#lib/core/ipc/radio.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import BuscadorVerso from '#lib/ui/letras/BuscadorVerso.svelte';
  import LetrasModos, { type LineaVista, type ModoLetra } from '#lib/ui/letras/LetrasModos.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import {
    cargarLetra,
    cargarPaleta,
    cargarPreparada,
    letraGuardada,
    paletaGuardada,
    ponerPaleta,
    preparadaGuardada
  } from './precarga.ts';

  const t = textosAparte.reproduciendo;
  const tl = textosLetras;
  const pista = $derived(reproductor.pista);
  /** Con uno en marcha, el botón lleva a la sala y no a preparar otro. */
  const conConcierto = $derived((reproductor.instantanea.concierto ?? null) !== null);

  let modo = $state<'portada' | 'letras'>('portada');
  let vista: HTMLElement | undefined = $state();
  let letraCargada = $state<{ id: number; letra: Letra } | null>(null);
  const letraActual = $derived(letraCargada?.id === pista?.id ? letraCargada : null);
  const letra = $derived(letraActual?.letra ?? { sincronizada: [], plana: [] });
  let preparadaCargada = $state<{ id: number; letra: LetraPreparada | null } | null>(null);
  const preparadaActual = $derived(preparadaCargada?.id === pista?.id ? preparadaCargada : null);
  const preparada = $derived(preparadaActual?.letra ?? null);
  /** Las líneas preparadas que tienen tiempo, en el orden de la canción. */
  const lineasPreparadas = $derived(
    preparada ? preparada.lineas.filter((l) => l.inicioMs !== null) : []
  );
  const porPalabra = $derived(preparada?.granularidad === 'palabra');

  // Con el Modo seguro activo y "Ocultar también en la letra", lo que se tapa al
  // oído tampoco se lee. Las reglas son las del runtime: la vista solo recibe
  // qué palabras de cada línea ocultar.
  let ocultarEnLetras = $state(false);
  let tapadas = $state<number[][]>([]);
  const seguroActivo = $derived(reproductor.instantanea.modoSeguro !== 'desactivado');
  const lineasVisibles = $derived.by((): string[] => {
    if (lineasPreparadas.length > 0)
      return lineasPreparadas.map((l) => l.palabras.map((p) => p.texto).join(' '));
    if (letra.sincronizada.length > 0) return letra.sincronizada.map((l) => l.texto);
    return letra.plana;
  });
  // --- Karaoke del Modo fiesta: quién canta cada línea, con su color ---------
  let karaokeFiesta = $state<KaraokeFiesta | null>(null);
  $effect(() => {
    const id = pista?.id;
    if (id === undefined) return;
    let vigente = true;
    let soltar: (() => void) | undefined;
    const cargar = async () => {
      const k = await fiestaKaraoke().catch(() => null);
      if (vigente) karaokeFiesta = k?.pistaId === id ? k : null;
    };
    void cargar();
    void alCambiarFiesta(() => void cargar()).then((u) => {
      if (vigente) soltar = u;
      else u();
    });
    return () => {
      vigente = false;
      soltar?.();
    };
  });
  // --- Quién canta cada línea en la grabación, si se sabe ---------------------
  // En un trozo aparte: esta vista es del arranque y esto no.
  let quien = $state.raw<typeof import('./voces.ts') | null>(null);
  $effect(() => {
    void import('./voces.ts').then((m) => {
      quien = m;
      m.voces.seguir();
    });
  });
  let sabido = $state<{ id: number; q: QuienCanta | null } | null>(null);
  $effect(() => {
    const id = pista?.id;
    if (id === undefined || !quien) return;
    void quien.voces.cambios.get(id);
    let vigente = true;
    void quien
      .quienCanta(id)
      .catch(() => null)
      .then((q) => {
        if (vigente) sabido = { id, q };
      });
    return () => (vigente = false);
  });
  const deLasVoces = $derived(
    quien && sabido?.q && sabido.id === pista?.id
      ? quien.deLaCancion(sabido.q, lineasPreparadas, letra.sincronizada)
      : null
  );
  const CLAVE_VOCES = 'nb-sound.letras.voces';
  const leerVoces = () => {
    try {
      return localStorage.getItem(CLAVE_VOCES) !== 'no';
    } catch {
      return true;
    }
  };
  let conVoces = $state(leerVoces());
  /** Se tocó «Voces» en una canción de la que aún no se sabe: se ofrece averiguarlo. */
  let preguntaVoces = $state<number | null>(null);
  const ofreceVoces = $derived(!deLasVoces && preguntaVoces === pista?.id);
  const avanceVoces = $derived(pista ? quien?.voces.avanceDe(pista.id) : undefined);
  function guardarVoces(si: boolean) {
    conVoces = si;
    try {
      localStorage.setItem(CLAVE_VOCES, si ? 'si' : 'no');
    } catch {
      // Sin almacenamiento local, dura lo que la ventana.
    }
  }
  function alternarVoces() {
    if (deLasVoces) guardarVoces(!conVoces);
    else preguntaVoces = ofreceVoces ? null : (pista?.id ?? null);
  }
  /** Lo que respondió el motor al pedirlo: una sola voz, o falta algo por instalar. */
  let respuestaVoces = $state<{ id: number; texto: string } | null>(null);
  async function averiguarVoces() {
    if (!pista || !quien) return;
    const { id, titulo } = pista;
    guardarVoces(true);
    try {
      const listos = (await agregadosEstado()).filter((a) => a.instalado).map((a) => a.id);
      if (!listos.includes('karaoke') || !listos.includes('voces')) {
        respuestaVoces = { id, texto: tl.voces.falta };
        return;
      }
      const p = await quien.voces.pedir({ tipo: 'pista', id }, titulo);
      if (p.deUnaVoz > 0) respuestaVoces = { id, texto: tl.voces.una };
    } catch {
      respuestaVoces = { id, texto: tl.voces.falta };
    }
  }

  /** De quién es cada línea: en el karaoke de la fiesta, lo que se repartió. */
  const cantantes = $derived.by(() => {
    const k = karaokeFiesta;
    const deFiesta = k && quien ? quien.deLaFiesta(k, lineasVisibles.length) : null;
    return deFiesta ?? (conVoces ? deLasVoces : null);
  });
  const pintura = (i: number) => (cantantes && quien ? quien.pinturaDe(cantantes, i) : null);

  // Al abrir la vista (y al cambiar entre Letras y la portada) la posición se
  // vuelve a pedir al motor: nunca se arrastra una base vieja.
  $effect(() => {
    void urlVisible().href;
    void reproductor.resincronizar();
  });
  $effect(() => {
    void seguroActivo;
    void import('#lib/core/ipc/letras.ts').then(({ modoSeguroAjustes }) =>
      modoSeguroAjustes()
        .then((a) => (ocultarEnLetras = a.ocultarEnLetras))
        .catch(() => undefined)
    );
  });
  $effect(() => {
    const lineas = lineasVisibles;
    if (!seguroActivo || !ocultarEnLetras || lineas.length === 0) {
      tapadas = [];
      return;
    }
    let vigente = true;
    void import('#lib/core/ipc/letras.ts').then(({ modoSeguroTapadas }) =>
      modoSeguroTapadas(lineas)
        .then((t) => {
          if (vigente) tapadas = t;
        })
        .catch(() => undefined)
    );
    return () => {
      vigente = false;
    };
  });
  const tapada = (linea: number, palabra: number) => tapadas[linea]?.includes(palabra) ?? false;
  const puntos = (texto: string) => '\u2022'.repeat(Math.min(Array.from(texto).length, 12));
  /** Una línea de texto con sus palabras tapadas en puntos. */
  const censurada = (texto: string, linea: number) =>
    (tapadas[linea]?.length ?? 0) === 0
      ? texto
      : texto
          .split(/\s+/)
          .filter((w) => w.length > 0)
          .map((w, j) => (tapada(linea, j) ? puntos(w) : w))
          .join(' ');
  let rota = $state(false);

  // --- Modos de letra (1.1) -------------------------------------------------
  const CLAVE_MODO = 'nb-sound.letras.modo';
  const leerModo = (): ModoLetra | 'actual' => {
    try {
      return (localStorage.getItem(CLAVE_MODO) as ModoLetra | 'actual' | null) ?? 'actual';
    } catch {
      return 'actual';
    }
  };
  let modoLetra = $state<ModoLetra | 'actual'>(leerModo());
  function cambiarModoLetra(m: ModoLetra | 'actual') {
    modoLetra = m;
    try {
      localStorage.setItem(CLAVE_MODO, m);
    } catch {
      // Sin almacenamiento local, dura lo que la ventana.
    }
  }
  const MODOS: (ModoLetra | 'actual')[] = [
    'actual',
    'enfasis',
    'soloLinea',
    'progresivo',
    'dobleLinea',
    'escenario',
    'teleprompter',
    'bilingue',
    'pulso',
    'sinLetra'
  ];
  /** El idioma elegido en el menú de «Bilingüe», solo para esa canción. */
  let bilingueA = $state<{ id: number; destino: string } | null>(null);
  const opcionesModo = $derived(
    MODOS.map((m) => ({ valor: m, etiqueta: tl.modos[m], mas: m === 'bilingue' }))
  );

  // --- Tarjeta del verso ------------------------------------------------------
  let tarjetaAbierta = $state(false);
  let elegidos = $state<number[]>([]);
  function alternarTarjeta() {
    tarjetaAbierta = !tarjetaAbierta;
    elegidos = [];
  }
  function elegir(i: number) {
    elegidos = elegidos.includes(i)
      ? elegidos.filter((x) => x !== i)
      : [...elegidos, i].sort((a, b) => a - b);
  }
  // Otra canción u otra vista: la tarjeta se cierra.
  $effect(() => {
    void pista?.id;
    void modo;
    tarjetaAbierta = false;
    elegidos = [];
  });

  // --- Las herramientas se esconden solas -------------------------------------
  // A los 3 s sin mover el ratón, salvo mientras se busca, se hace la tarjeta o
  // el puntero está encima de ellas. Solo cuenta el movimiento real: WebKit
  // también emite `mousemove` cuando la letra se desplaza debajo del puntero.
  let herramientasVisibles = $state(true);
  let buscando = $state(false);
  let sobreCabecera = $state(false);
  let ocultar: ReturnType<typeof setTimeout> | undefined;
  let ultimo = { x: -1, y: -1 };
  const fijas = $derived(buscando || tarjetaAbierta || sobreCabecera);
  function despertarHerramientas() {
    herramientasVisibles = true;
    clearTimeout(ocultar);
    if (fijas) return;
    ocultar = setTimeout(() => (herramientasVisibles = false), 3000);
  }
  function alMover(e: MouseEvent) {
    if (e.screenX === ultimo.x && e.screenY === ultimo.y) return;
    ultimo = { x: e.screenX, y: e.screenY };
    despertarHerramientas();
  }
  $effect(() => {
    void fijas;
    const v = vista;
    if (modo !== 'letras' || !v) return;
    despertarHerramientas();
    // El teclado también las despierta: al entrar el foco (`onfocusin`).
    v.addEventListener('mousemove', alMover, { passive: true });
    return () => {
      v.removeEventListener('mousemove', alMover);
      clearTimeout(ocultar);
    };
  });

  /** Las líneas con tiempo, en una sola forma, con lo tapado ya en puntos. */
  const lineasVista = $derived.by((): LineaVista[] => {
    if (lineasPreparadas.length > 0)
      return lineasPreparadas.map((l, i) => ({
        inicioMs: l.inicioMs,
        finMs: l.finMs,
        palabras: l.palabras.map((p, j) => ({
          texto: tapada(i, j) ? puntos(p.texto) : p.texto,
          inicioMs: porPalabra ? p.inicioMs : null,
          finMs: porPalabra ? p.finMs : null
        }))
      }));
    return letra.sincronizada.map((l, i) => ({
      inicioMs: l.ms,
      finMs: letra.sincronizada[i + 1]?.ms ?? null,
      palabras: censurada(l.texto, i)
        .split(/\s+/)
        .filter((w) => w.length > 0)
        .map((w) => ({ texto: w, inicioMs: null, finMs: null }))
    }));
  });
  let estructura = $state<EstructuraVisible | null>(null);
  $effect(() => {
    const id = pista?.id;
    estructura = null;
    if (id === undefined) return;
    void reproductorSecciones(id)
      .then((e) => {
        if (reproductor.pista?.id === id) estructura = e;
      })
      .catch(() => undefined);
  });

  // Sincronizar el modo inicial o navegación con ?letras
  $effect(() => {
    modo = urlVisible().searchParams.has('letras') ? 'letras' : 'portada';
  });

  function alternarModo() {
    const nuevoModo = modo === 'portada' ? 'letras' : 'portada';
    modo = nuevoModo;
    void goto(nuevoModo === 'letras' ? '/reproduciendo?letras' : '/reproduciendo', {
      shallow: true,
      replace: true,
      state: {}
    });
  }

  $effect(() => {
    const id = pista?.id;
    rota = false;
    if (id === undefined || !vista) return;
    const destino = vista;
    let vigente = true;
    // Lo precargado se pinta ya, en el primer fotograma; después se pide de nuevo
    // por si la letra se acaba de preparar o editar.
    const guardada = letraGuardada(id);
    letraCargada = guardada ? { id, letra: guardada } : null;
    const preparadaPrevia = preparadaGuardada(id);
    preparadaCargada = preparadaPrevia === undefined ? null : { id, letra: preparadaPrevia };
    const vigenteYMisma = () => vigente && reproductor.pista?.id === id;
    void cargarLetra(id)
      .then((l) => {
        if (vigenteYMisma()) letraCargada = { id, letra: l };
      })
      .catch(() => undefined);
    void cargarPreparada(id)
      .then((p) => {
        if (vigenteYMisma()) preparadaCargada = { id, letra: p };
      })
      .catch(() => undefined);
    const cancelar = () => {
      vigente = false;
    };
    if (!aparienciaActual.actual.colorPorPortada) return cancelar;
    // Sin paleta guardada se conserva la anterior hasta tener la nueva: nunca se
    // vuelve un instante a los colores del tema.
    const paleta = paletaGuardada(id);
    if (paleta) ponerPaleta(destino, paleta);
    void cargarPaleta(id)
      .then((p) => {
        if (vigente) ponerPaleta(destino, p);
      })
      .catch(() => undefined);
    return cancelar;
  });

  /** La línea que suena: la última cuyo momento ya pasó. */
  function buscarLinea(
    ms: number,
    preparadas: LetraPreparada['lineas'],
    sincronizadas: Letra['sincronizada']
  ): number {
    if (preparadas.length > 0) return lineaEn(ms, preparadas);
    let i = -1;
    for (const [k, linea] of sincronizadas.entries()) {
      if (linea.ms <= ms) i = k;
      else break;
    }
    return i;
  }

  /** La línea activa, la palabra que suena (o -1 en una pausa) y hasta cuál van
   * cantadas (`letras/tiempos.ts`). */
  let indicesActivos = $state({ linea: -1, palabra: -1, hasta: -1 });
  const activa = $derived(
    porPalabra
      ? indicesActivos.linea
      : buscarLinea(reproductor.posicion * 1000, lineasPreparadas, letra.sincronizada)
  );
  const palabraActiva = $derived(porPalabra ? indicesActivos.palabra : -1);
  const cantadasHasta = $derived(porPalabra ? indicesActivos.hasta : -1);

  $effect(() => {
    if (!porPalabra || modo !== 'letras') return;

    const { pistaId, posicionSeg } = reproductor.instantanea;
    const sonando = reproductor.sonando;
    const preparadas = lineasPreparadas;
    const sincronizadas = letra.sincronizada;
    const actualizar = (ms: number) => {
      const linea = buscarLinea(ms, preparadas, sincronizadas);
      const l = preparadas[linea];
      const { hasta, sonando: palabra } = l ? palabrasEn(ms, l) : { hasta: -1, sonando: -1 };
      const anteriores = untrack(() => indicesActivos);
      if (
        linea !== anteriores.linea ||
        palabra !== anteriores.palabra ||
        hasta !== anteriores.hasta
      ) {
        indicesActivos = { linea, palabra, hasta };
      }
    };

    if (pistaId === null || !sonando) {
      actualizar(posicionSeg * 1000);
      return;
    }

    // El reloj de 250 ms se queda corto para las palabras. Se muestrea en cada
    // fotograma y solo se publica un cambio cuando varía el resaltado.
    actualizar(untrack(() => reproductor.posicionAhora() * 1000));
    const paso = () => {
      actualizar(reproductor.posicionAhora() * 1000);
      marco = requestAnimationFrame(paso);
    };
    let marco = requestAnimationFrame(paso);
    return () => cancelAnimationFrame(marco);
  });

  let contenedorLetras: HTMLElement | undefined = $state();
  let lista: HTMLOListElement | undefined = $state();

  // La línea activa, centrada (`letras/centrar.ts`).
  let seguidor: ReturnType<typeof centrador> | undefined = $state();
  $effect(() => {
    if (!lista || !contenedorLetras || modo !== 'letras') return;
    const c = centrador(contenedorLetras, lista);
    seguidor = c;
    return () => {
      c.soltar();
      seguidor = undefined;
    };
  });
  $effect(() => {
    seguidor?.ir(activa);
  });

  function volver() {
    if (typeof window !== 'undefined' && window.history.length > 1) {
      window.history.back();
    } else {
      void goto('/');
    }
  }
</script>

{#snippet leyenda()}
  {#if cantantes}
    <!-- Quién canta: el nombre y el color de cada voz. -->
    <ul class="leyenda-fiesta" aria-label={t.cantan}>
      {#each cantantes.leyenda as c, n (n)}
        <li style:--canta={c.color}>
          <span class="punto-cantante" aria-hidden="true"></span>{c.nombre || tl.voces.voz(n + 1)}
        </li>
      {/each}
      {#if karaokeFiesta && cantantes.leyenda.length === 2}
        <li style:--canta={`linear-gradient(90deg, ${cantantes.leyenda.map((c) => c.color)})`}>
          <span class="punto-cantante" aria-hidden="true"></span>{t.losDos}
        </li>
      {/if}
    </ul>
  {/if}
{/snippet}

<section class="vista" class:modo-letras={modo === 'letras'} bind:this={vista}>
  <header class="cabecera-vista" class:oculta={pantalla.completa && !pantalla.controlesVisibles}>
    <button type="button" class="volver" onclick={volver} title={t.volver}>
      <Icon nombre="atras" tamano={18} />
      <span>{t.volver}</span>
    </button>

    {#if pista}
      <div class="pista-compacta" aria-hidden="true">
        <span class="titulo-compacto">{pista.titulo}</span>
        <span>·</span>
        <span>{pista.artista}</span>
        {#if reproductor.instantanea.karaokeActivo}
          <span class="karaoke"><Icon nombre="microfono" tamano={14} />{t.karaoke}</span>
        {/if}
      </div>
    {/if}

    {#if modo === 'letras' && pista && lineasVista.length > 0}
      <div
        class="herramientas"
        class:escondidas={!herramientasVisibles}
        role="group"
        aria-label={tl.controles}
        onmouseenter={() => (sobreCabecera = true)}
        onmouseleave={() => (sobreCabecera = false)}
        onfocusin={despertarHerramientas}
      >
        <BuscadorVerso lineas={lineasVista} onactivo={(a) => (buscando = a)} />
        {#if !karaokeFiesta?.cantantes.length}
          {@const puestas = deLasVoces !== null && conVoces}
          <button
            type="button"
            class="conmutador-modo"
            class:activo={puestas}
            aria-pressed={puestas}
            title={puestas ? tl.voces.quitar : tl.voces.poner}
            onclick={alternarVoces}
          >
            <Icon nombre="voces" tamano={18} />
            <span>{tl.voces.boton}</span>
          </button>
        {/if}
        <button
          type="button"
          class="conmutador-modo"
          class:activo={tarjetaAbierta}
          aria-pressed={tarjetaAbierta}
          title={tl.tarjeta.abrir}
          onclick={alternarTarjeta}
        >
          <Icon nombre="exportar" tamano={18} />
          <span>{tl.tarjeta.abrir}</span>
        </button>
        <MenuSelector
          opciones={opcionesModo}
          valor={modoLetra}
          onchange={(m) => {
            // Tocar «Bilingüe» sin elegir idioma: el de Ajustes.
            bilingueA = null;
            cambiarModoLetra(m);
          }}
          ariaLabel={tl.modo}
          icono="letras"
          controlado
        >
          {#snippet lateral(cerrar: () => void)}
            {#await import('#lib/ui/letras/IdiomasBilingue.svelte') then m}
              <m.default
                pistaId={pista.id}
                puesto={modoLetra === 'bilingue' && bilingueA?.id === pista.id
                  ? bilingueA.destino
                  : null}
                onelegir={(destino) => {
                  bilingueA = { id: pista.id, destino };
                  cambiarModoLetra('bilingue');
                  cerrar();
                }}
              />
            {/await}
          {/snippet}
        </MenuSelector>
      </div>
    {/if}

    {#if pista}
      <button
        type="button"
        class="conmutador-modo acceso"
        onclick={() => void goto(`/musico?pista=${pista.id}`)}
        title={textos.biblioteca.verAcordes}
      >
        <Icon nombre="partitura" tamano={18} />
        <span>{textos.nav.musico}</span>
      </button>
      {#if pista.artistaId !== null}
        <button
          type="button"
          class="conmutador-modo acceso"
          onclick={() =>
            void goto(conConcierto ? '/concierto?sala' : `/concierto?artistas=${pista.artistaId}`)}
          title={conConcierto ? textos.nav.concierto : textos.biblioteca.verEnConcierto}
        >
          <Icon nombre="escenario" tamano={18} />
          <span>{textos.nav.concierto}</span>
        </button>
      {/if}
    {/if}
    <button
      type="button"
      class="conmutador-modo acceso"
      onclick={alternarModo}
      aria-label={modo === 'letras' ? t.verPortada : t.verLetras}
      title={modo === 'letras' ? t.verPortada : t.verLetras}
    >
      <Icon nombre={modo === 'letras' ? 'album' : 'letras'} tamano={18} />
      <span>{modo === 'letras' ? t.verPortada : t.verLetras}</span>
    </button>
  </header>

  {#if !pista}
    <div class="vacio-contenedor">
      <Icon nombre="cancion" tamano={48} />
      <p class="vacio">{t.nadaSonando}</p>
    </div>
  {:else if modo === 'portada'}
    <div class="vista-portada">
      <button
        type="button"
        class="portada-contenedor"
        onclick={alternarModo}
        title={t.verLetras}
        aria-label={t.verLetras}
      >
        <div class="portada">
          {#if pista.tienePortada && !rota}
            <img
              draggable="false"
              src={urlPortada('pista', pista.id, 640)}
              alt=""
              onerror={() => (rota = true)}
            />
          {:else}
            <Icon nombre="cancion" tamano={96} />
          {/if}
        </div>
      </button>

      <div class="datos">
        <h1>{pista.titulo}</h1>
        <button
          type="button"
          class="artista"
          disabled={pista.artistaId === null}
          onclick={() => goto(`/biblioteca/artista?id=${pista.artistaId}`)}
        >
          {pista.artista}
        </button>
        {#if pista.album}
          <span class="album">{pista.album}</span>
        {/if}
        <div class="fichas">
          {#if pista.album}<span class="ficha">{t.album(pista.album)}</span>{/if}
          {#if pista.anio}<span class="ficha">{t.anio(pista.anio)}</span>{/if}
          <span class="ficha">{t.duracion(formatoTiempo(pista.duracionSeg))}</span>
        </div>
      </div>
    </div>
  {:else}
    <div class="contenedor-letras" class:con-tarjeta={tarjetaAbierta}>
      {#if ofreceVoces && !tarjetaAbierta}
        <div class="aviso-voces" role="status">
          {#if respuestaVoces?.id === pista.id}
            <span>{respuestaVoces.texto}</span>
          {:else if avanceVoces === undefined}
            <span>{tl.voces.sinSaber}</span>
            <button type="button" class="conmutador-modo" onclick={() => void averiguarVoces()}>
              {tl.voces.averiguar}
            </button>
          {:else}
            <span>
              {avanceVoces === null
                ? tl.voces.enCola
                : tl.voces.escuchando(Math.round(avanceVoces * 100))}
            </span>
          {/if}
        </div>
      {/if}
      {#if !tarjetaAbierta && lineasVista.length > 0}{@render leyenda()}{/if}
      {#if tarjetaAbierta && lineasVista.length > 0}
        <!-- La letra quieta: cada verso se elige o se quita de la tarjeta. -->
        <div class="eleccion" aria-label={tl.tarjeta.ayuda}>
          <ol class="lista-letras">
            {#each lineasVista as l, i (i)}
              <li>
                <button
                  type="button"
                  class="linea eligible"
                  class:elegida={elegidos.includes(i)}
                  aria-pressed={elegidos.includes(i)}
                  onclick={() => elegir(i)}
                >
                  {l.palabras.map((p) => p.texto).join(' ')}
                </button>
              </li>
            {/each}
          </ol>
        </div>
        {#await import('#lib/ui/letras/TarjetaVerso.svelte') then m}
          <m.default lineas={lineasVista} {elegidos} oncerrar={alternarTarjeta} />
        {/await}
      {:else if modoLetra !== 'actual' && lineasVista.length > 0}
        <div class="vista-modos" aria-label={t.letras}>
          <LetrasModos
            pintura={cantantes ? pintura : undefined}
            destino={bilingueA?.id === pista.id ? bilingueA.destino : null}
            lineas={lineasVista}
            {porPalabra}
            modo={modoLetra}
            pistaId={pista.id}
            {estructura}
          />
        </div>
      {:else}
        <aside class="vista-letras" aria-label={t.letras} bind:this={contenedorLetras}>
          {#if lineasPreparadas.length > 0}
            <ol bind:this={lista} class="lista-letras">
              {#each lineasPreparadas as linea, i (`${linea.inicioMs}-${i}`)}
                {@const canta = pintura(i)}
                {#if porPalabra}
                  <li
                    class:con-cantante={canta !== null}
                    style:--canta={canta}
                    class="linea por-palabra"
                    class:activa={i === activa}
                    class:pasada={i < activa}
                    aria-current={i === activa ? 'true' : undefined}
                  >
                    {#each linea.palabras as p, j (j)}
                      {#if p.inicioMs !== null}
                        {@const ms = p.inicioMs}
                        <button
                          type="button"
                          class="palabra"
                          class:sonando={i === activa && j === palabraActiva}
                          class:dicha={i < activa ||
                            (i === activa && j <= cantadasHasta && j !== palabraActiva)}
                          title={t.irA(formatoTiempo(ms / 1000))}
                          onclick={() => reproductor.buscar(ms / 1000)}
                          >{tapada(i, j) ? puntos(p.texto) : p.texto}</button
                        >{' '}
                      {:else}
                        <!-- Sin tiempo propio va con la anterior (o con la línea):
                             también se pinta, aunque no se pueda pulsar. -->
                        <span
                          class="palabra sin-tiempo"
                          class:sonando={i === activa && j === palabraActiva}
                          class:dicha={i < activa ||
                            (i === activa && j <= cantadasHasta && j !== palabraActiva)}
                          >{tapada(i, j) ? puntos(p.texto) : p.texto}</span
                        >{' '}
                      {/if}
                    {/each}
                  </li>
                {:else}
                  {@const ms = linea.inicioMs ?? 0}
                  <li>
                    <button
                      type="button"
                      class:con-cantante={canta !== null}
                      style:--canta={canta}
                      class="linea"
                      class:activa={i === activa}
                      class:pasada={i < activa}
                      aria-current={i === activa ? 'true' : undefined}
                      title={t.irA(formatoTiempo(ms / 1000))}
                      onclick={() => reproductor.buscar(ms / 1000)}
                    >
                      {censurada(linea.palabras.map((p) => p.texto).join(' '), i)}
                    </button>
                  </li>
                {/if}
              {/each}
            </ol>
          {:else if letra.sincronizada.length > 0}
            <ol bind:this={lista} class="lista-letras">
              {#each letra.sincronizada as linea, i (`${linea.ms}-${i}`)}
                {@const canta = pintura(i)}
                <li>
                  <button
                    type="button"
                    class="linea"
                    class:con-cantante={canta !== null}
                    style:--canta={canta}
                    class:activa={i === activa}
                    class:pasada={i < activa}
                    aria-current={i === activa ? 'true' : undefined}
                    title={t.irA(formatoTiempo(linea.ms / 1000))}
                    onclick={() => reproductor.buscar(linea.ms / 1000)}
                  >
                    {censurada(linea.texto, i)}
                  </button>
                </li>
              {/each}
            </ol>
          {:else if letra.plana.length > 0}
            <div class="plana">
              {#each letra.plana as linea, i (i)}<p>{censurada(linea, i)}</p>{/each}
            </div>
          {:else if letraActual && preparadaActual}
            <div class="vacio-contenedor">
              <Icon nombre="letras" tamano={40} />
              <p class="vacio">{t.sinLetra}</p>
            </div>
          {/if}
        </aside>
      {/if}
    </div>
  {/if}
</section>

<style>
  .vista {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    gap: var(--ns-espacio-4);
    height: 100%;
    max-height: 100%;
    box-sizing: border-box;
    overflow: hidden;
    padding: var(--ns-espacio-4) var(--ns-espacio-6);
    background-color: var(--m3c-surface);
    background-image: radial-gradient(
      circle at 50% 25%,
      var(--fondo-ambiental-letra, var(--m3c-primary-container)),
      var(--m3c-surface) 80%
    );
    color: var(--m3c-on-surface);
  }

  .vista.modo-letras {
    --fondo-ambiental-letra: color-mix(
      in srgb,
      var(--m3c-primary-container) 35%,
      var(--m3c-surface)
    );
  }

  /* En karaoke la voz no suena: la cabecera lo dice, que la letra es para cantarla. */
  .karaoke {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    margin-left: var(--ns-espacio-2);
    padding: 0 var(--ns-espacio-2);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
  }

  .cabecera-vista {
    container: cabecera / inline-size;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
    z-index: 2;
  }

  :global(.carcasa.inmersiva) .cabecera-vista {
    transition:
      opacity 300ms var(--ns-curva),
      transform 300ms var(--ns-curva);
  }

  .cabecera-vista.oculta {
    opacity: 0;
    transform: translateY(-100%);
    pointer-events: none;
  }

  .pista-compacta {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    border: 1px solid var(--m3c-outline-variant);
  }

  .titulo-compacto {
    color: var(--m3c-on-surface);
    font-weight: 700;
  }

  .conmutador-modo {
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    white-space: nowrap;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    cursor: pointer;
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .conmutador-modo:hover {
    background: var(--m3c-surface-container-high);
  }

  .conmutador-modo.activo {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  /* Las herramientas de la letra, a la izquierda de "Ver portada". Se apagan sin
     moverse de su sitio: la cabecera no salta al volver. */
  .herramientas {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-width: 0;
    margin-left: auto;
    transition: opacity var(--ns-duracion-media) var(--ns-curva);
  }

  .herramientas.escondidas {
    opacity: 0;
    pointer-events: none;
  }

  /* Con la letra puesta son muchos botones. Primero cede el título, que ya está en
     la barra de abajo; después los nombres, que siguen en la ayuda de cada botón. */
  @container cabecera (max-width: 78rem) {
    .modo-letras .pista-compacta {
      display: none;
    }
  }

  @container cabecera (max-width: 64rem) {
    .modo-letras .acceso span {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }

  @container cabecera (max-width: 52rem) {
    .modo-letras .herramientas .conmutador-modo span,
    .modo-letras .volver span {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }

  .volver {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    cursor: pointer;
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .volver:hover {
    background: var(--m3c-surface-container-high);
  }

  .vista-portada {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-5);
    text-align: center;
    max-width: 48rem;
    margin: 0 auto;
    width: 100%;
    min-height: 0;
  }

  .portada-contenedor {
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    border-radius: var(--ns-radio-lg);
  }

  .portada-contenedor:hover .portada {
    transform: scale(1.02);
  }

  .portada {
    display: grid;
    place-items: center;
    width: min(44vh, 26rem);
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
    border: 1px solid var(--m3c-outline-variant);
    box-shadow: 0 var(--ns-espacio-4) var(--ns-espacio-6) var(--m3c-shadow);
    transition:
      transform var(--ns-duracion-media) var(--ns-curva),
      box-shadow var(--ns-duracion-media) var(--ns-curva);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-width: 0;
  }

  h1 {
    margin: 0;
    font-size: clamp(var(--ns-texto-xl), 4vw, var(--ns-texto-2xl));
    line-height: 1.1;
  }

  .artista {
    padding: 0;
    border: none;
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-lg);
    font-weight: 700;
    cursor: pointer;
  }

  .album {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-md);
  }

  .fichas {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--ns-espacio-2);
    margin-top: var(--ns-espacio-2);
  }

  .ficha {
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
  }

  .contenedor-letras {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    min-height: 0;
    height: 100%;
  }

  .contenedor-letras > .vista-letras {
    flex: 1;
  }

  .contenedor-letras.con-tarjeta {
    flex-direction: row;
    align-items: stretch;
    gap: var(--ns-espacio-4);
  }

  .eleccion {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: var(--ns-espacio-6) 0;
    scrollbar-width: none;
  }

  .linea.eligible {
    color: var(--m3c-on-surface-variant);
    border: 1px solid transparent;
  }

  .linea.eligible:hover {
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
  }

  .linea.elegida,
  .linea.elegida:hover {
    border-color: var(--m3c-primary);
    background: color-mix(in srgb, var(--m3c-primary) 14%, transparent);
    color: var(--m3c-on-surface);
  }

  .vista-modos {
    flex: 1;
    min-height: 0;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .vista-modos > :global(.modos) {
    flex: 1;
    min-height: 0;
  }

  /* Vista de letras centradas */
  .vista-letras {
    position: relative;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 35vh 0;
    width: 100%;
    /* La letra se desplaza sola y con la rueda: una barra aquí solo estorba. */
    scrollbar-width: none;
  }

  .vista-letras::-webkit-scrollbar {
    display: none;
  }

  .lista-letras {
    margin: 0 auto;
    padding: 0;
    list-style: none;
    max-width: 52rem;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .lista-letras li {
    width: 100%;
    display: flex;
    justify-content: center;
  }

  .linea {
    display: inline-block;
    max-width: 48rem;
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border: none;
    background: none;
    color: color-mix(in srgb, var(--m3c-on-surface-variant) 40%, var(--m3c-surface));
    font: inherit;
    font-size: var(--ns-texto-xl);
    font-weight: 600;
    text-align: center;
    cursor: pointer;
    border-radius: var(--ns-radio-md);
    transition: color var(--ns-duracion-media) var(--ns-curva);
  }

  .linea:not(.activa):hover {
    color: color-mix(in srgb, var(--m3c-on-surface-variant) 65%, var(--m3c-surface));
  }

  .linea.activa {
    color: var(--m3c-on-surface);
  }

  /* Por palabra la línea no es un botón: es un párrafo de palabras pulsables. */
  .lista-letras li.por-palabra {
    display: block;
    width: auto;
    cursor: default;
  }

  .palabra {
    display: inline;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-sm);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: color var(--ns-duracion-corta) var(--ns-curva);
  }

  .palabra:hover {
    text-decoration: underline;
    text-underline-offset: 0.2em;
  }

  .palabra:focus-visible {
    outline: 2px solid var(--m3c-primary);
  }

  .activa .palabra.dicha {
    color: var(--m3c-on-surface);
  }

  .activa .palabra:not(.dicha):not(.sonando) {
    color: var(--m3c-on-surface-variant);
  }

  .palabra.sonando {
    color: var(--m3c-primary);
  }

  .palabra.sin-tiempo {
    cursor: default;
  }

  .palabra.sin-tiempo:hover {
    text-decoration: none;
  }

  .plana {
    max-width: 48rem;
    margin: 0 auto;
    text-align: center;
    padding: var(--ns-espacio-6) 0;
  }

  .plana p {
    margin: 0 0 var(--ns-espacio-3);
    font-size: var(--ns-texto-lg);
    line-height: 1.6;
  }

  .vacio-contenedor {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-3);
    margin: auto;
    color: var(--m3c-on-surface-variant);
    text-align: center;
  }

  .vacio {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-md);
  }

  /* Karaoke del Modo fiesta: la leyenda de quién canta y cada línea en su color. */
  .leyenda-fiesta {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--ns-espacio-2) var(--ns-espacio-4);
    flex: none;
    margin: 0 0 var(--ns-espacio-3);
    padding: 0;
    list-style: none;
    font-size: var(--ns-texto-sm);
    font-weight: 700;
  }

  .leyenda-fiesta li {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .punto-cantante {
    width: 0.75rem;
    height: 0.75rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--canta);
  }

  .aviso-voces {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .con-cantante.activa:not(.por-palabra),
  .con-cantante .palabra.dicha,
  .con-cantante .palabra.sonando,
  .con-cantante.pasada:not(.por-palabra) {
    background: var(--canta);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
</style>
