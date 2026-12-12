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
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { untrack } from 'svelte';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { urlVisible } from '#lib/core/rutaVisible.svelte.ts';
  import { type Letra, urlPortada } from '#lib/core/ipc/index.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import type { LetraPreparada } from '#lib/core/ipc/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import {
    cargarLetra,
    cargarPaleta,
    cargarPreparada,
    letraGuardada,
    paletaGuardada,
    ponerPaleta,
    preparadaGuardada
  } from './precarga.ts';

  const t = textos.reproduciendo;
  const pista = $derived(reproductor.pista);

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
    let i = -1;
    if (preparadas.length > 0) {
      for (const [k, linea] of preparadas.entries()) {
        if ((linea.inicioMs ?? Number.POSITIVE_INFINITY) <= ms) i = k;
        else break;
      }
      return i;
    }
    for (const [k, linea] of sincronizadas.entries()) {
      if (linea.ms <= ms) i = k;
      else break;
    }
    return i;
  }

  /** La palabra que suena dentro de la línea activa, o -1 entre palabras. */
  function buscarPalabra(
    ms: number,
    palabras: LetraPreparada['lineas'][number]['palabras']
  ): number {
    let j = -1;
    for (const [k, p] of palabras.entries()) {
      if (p.inicioMs === null) continue;
      if (p.inicioMs <= ms) j = k;
      else break;
    }
    const p = palabras[j];
    // Pasado su final (y antes de la siguiente) no hay palabra activa: la
    // pausa entre frases no deja una palabra encendida.
    return p && p.finMs !== null && ms > p.finMs + 150 ? -1 : j;
  }

  let indicesActivos = $state({ linea: -1, palabra: -1 });
  const activa = $derived(
    porPalabra
      ? indicesActivos.linea
      : buscarLinea(reproductor.posicion * 1000, lineasPreparadas, letra.sincronizada)
  );
  const palabraActiva = $derived(porPalabra ? indicesActivos.palabra : -1);

  $effect(() => {
    if (!porPalabra || modo !== 'letras') return;

    const { pistaId, posicionSeg } = reproductor.instantanea;
    const sonando = reproductor.sonando;
    const preparadas = lineasPreparadas;
    const sincronizadas = letra.sincronizada;
    const actualizar = (ms: number) => {
      const linea = buscarLinea(ms, preparadas, sincronizadas);
      const palabras = preparadas[linea]?.palabras;
      const palabra = palabras ? buscarPalabra(ms, palabras) : -1;
      const anteriores = untrack(() => indicesActivos);
      if (linea !== anteriores.linea || palabra !== anteriores.palabra) {
        indicesActivos = { linea, palabra };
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

  $effect(() => {
    const i = activa;
    if (i < 0 || !lista || !contenedorLetras || modo !== 'letras') return;
    const nodo = lista.children[i] as HTMLElement | undefined;
    if (!nodo) return;
    const contenedor = contenedorLetras;
    const marco = requestAnimationFrame(() => {
      const objetivo = nodo.offsetTop - contenedor.clientHeight / 2 + nodo.clientHeight / 2;
      // Evita encadenar animaciones de desplazamiento al cambiar de verso.
      contenedor.scrollTo({ top: Math.max(0, objetivo), behavior: 'instant' });
    });
    return () => cancelAnimationFrame(marco);
  });

  function volver() {
    if (typeof window !== 'undefined' && window.history.length > 1) {
      window.history.back();
    } else {
      void goto('/');
    }
  }
</script>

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

    <button
      type="button"
      class="conmutador-modo"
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
    <aside class="vista-letras" aria-label={t.letras} bind:this={contenedorLetras}>
      {#if lineasPreparadas.length > 0}
        <ol bind:this={lista} class="lista-letras">
          {#each lineasPreparadas as linea, i (`${linea.inicioMs}-${i}`)}
            {#if porPalabra}
              <li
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
                      class:dicha={i < activa || (i === activa && j < palabraActiva)}
                      title={t.irA(formatoTiempo(ms / 1000))}
                      onclick={() => reproductor.buscar(ms / 1000)}
                      >{tapada(i, j) ? puntos(p.texto) : p.texto}</button
                    >{' '}
                  {:else}
                    <span class="palabra sin-tiempo"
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
            <li>
              <button
                type="button"
                class="linea"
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
    align-items: center;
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
</style>
