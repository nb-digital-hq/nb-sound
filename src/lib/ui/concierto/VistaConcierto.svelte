<!--
  @component
  Preparar un concierto (ADR-027): quién toca, cuánto y dónde, el orden de las
  canciones y cómo va vestida la banda. Con uno en marcha, abre la sala.
-->
<script module lang="ts">
  import type { ArtistaConcierto, Cartel, Escenario, VistaConcierto } from '#lib/bindings/index.ts';

  const alAzar = () => Math.floor(Math.random() * 0xffff_ffff);

  // Lo que se estaba preparando: vive lo que la aplicación, para volver a ello.
  const guardado: {
    elegidos: ArtistaConcierto[];
    /** Lo que se pidió: minutos, o todo lo que haya. */
    pedida: number | 'todo';
    azar: number;
    escenario: Escenario | 'auto';
    publico: number;
    presenta: boolean;
    vista: VistaConcierto;
    cartel: Cartel | null;
  } = {
    elegidos: [],
    pedida: 60,
    azar: alAzar(),
    escenario: 'auto',
    publico: 1,
    presenta: true,
    vista: '2d',
    cartel: null
  };
</script>

<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { page } from '$app/state';

  import type { PreparandoConcierto } from '#lib/bindings/index.ts';
  import {
    alLlegarGuion,
    alPrepararConcierto,
    conciertoArmar,
    conciertoArtistas,
    conciertoCartel,
    conciertoDuraciones,
    conciertoEmpezar,
    conciertoListas,
    conciertoParar,
    conciertoPreparando,
    conciertoPreparar,
    conciertoSalir
  } from '#lib/core/ipc/concierto.ts';
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { locutorVoces } from '#lib/core/ipc/radio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Mando from '#lib/ui/estudio/Mando.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  import { canciones, hora, mover, quitar } from './cartelera';
  import EditorBanda from './EditorBanda.svelte';
  import { hay3D } from './motor';
  import Sala from './Sala.svelte';

  const t = textosConcierto;
  const MAX = 5;
  /** A partir de aquí se llega buscando: `cartel::MAX_ARTISTAS`. */
  const MAX_LISTA = 1_000;
  const UNA_HORA = 60;
  const ESCENARIOS = ['auto', 'club', 'teatro', 'estadio'] as const;
  const VISTAS = ['2d', '3d'] as const;
  const con3D = hay3D();

  let elegidos = $state(guardado.elegidos);
  let pedida = $state(guardado.pedida);
  let azar = guardado.azar;
  /** Lo que pueden durar quienes están elegidos, en minutos; lo último es todo. */
  let duraciones = $state.raw<number[]>([]);
  /** Lo pedido, si lo hay; si no, una hora o lo más que se pueda. */
  const minutos = $derived.by(() => {
    const todo = duraciones.at(-1) ?? 0;
    if (pedida === 'todo') return todo;
    if (duraciones.includes(pedida)) return pedida;
    return duraciones.includes(UNA_HORA) ? UNA_HORA : todo;
  });
  let escenario = $state(guardado.escenario);
  let publico = $state(guardado.publico);
  let hayVoz = $state(true);
  let presenta = $state(guardado.presenta);
  let elegida = $state(guardado.vista);
  let cartel = $state.raw<Cartel | null>(guardado.cartel);
  let busca = $state('');
  let gente = $state.raw<ArtistaConcierto[] | null>(null);
  let sinNadie = $state(false);
  let armando = $state(false);
  let fallo = $state(false);
  let abriendo = $state(false);
  let listas = $state(0);
  let preparando = $state.raw<PreparandoConcierto | null>(null);
  let vistiendo = $state<{ id: number; nombre: string; pista: number } | null>(null);
  // A la sala se entra con «Volver a la sala» (`?sala`); por la barra lateral se viene a preparar.
  let enSala = $state(page.url.searchParams.has('sala'));
  let enMarcha = $state.raw<Cartel | null>(null);

  const estado = $derived(reproductor.instantanea.concierto ?? null);
  const todas = $derived(cartel ? canciones(cartel) : []);
  const orden = (c: Cartel) => canciones(c).map((x) => x.pistaId);
  /** Lo que se enseña es lo mismo que suena. */
  const esElMismo = $derived(
    cartel !== null && enMarcha !== null && `${orden(cartel)}` === `${orden(enMarcha)}`
  );

  /** Lo que se prepara puede ser de un cartel que ya no es el que se ve. */
  const deEste = $derived(todas.some((c) => c.pistaId === preparando?.pistaId));

  $effect(() => {
    Object.assign(guardado, {
      elegidos,
      pedida,
      escenario,
      publico,
      presenta,
      vista: elegida,
      cartel
    });
  });

  const idConcierto = $derived(estado?.id ?? null);
  $effect(() => {
    // Al pasar de un concierto a otro, el cartel del anterior ya no sirve.
    enMarcha = null;
    if (idConcierto === null) return;
    void conciertoCartel()
      .then((c) => (enMarcha = c))
      .catch(() => undefined);
  });

  onMount(() => {
    void locutorVoces()
      .then((v) => (hayVoz = v.some((x) => x.instalada)))
      .catch(() => undefined);
    const bajas = [
      alPrepararConcierto((p) => (preparando = p)),
      alLlegarGuion(() => void contar())
    ];
    void conciertoPreparando()
      .then((p) => (preparando = p))
      .catch(() => undefined);
    const volver = () => (enSala = true);
    window.addEventListener('ns:sala', volver);
    return () => {
      window.removeEventListener('ns:sala', volver);
      for (const b of bajas) void b.then((f) => f());
    };
  });

  /** `?artistas=1,2`: se llega desde un artista, una playlist o una canción. */
  const pedidos = $derived(page.url.searchParams.get('artistas') ?? '');
  $effect(() => {
    const quienes = pedidos;
    untrack(() => void llegar(quienes));
  });

  async function llegar(quienes: string) {
    const ids = [...new Set(quienes.split(',').map(Number))].filter(
      (n) => Number.isInteger(n) && n > 0
    );
    const v = await conciertoArtistas('', MAX_LISTA).catch(() => []);
    sinNadie = v.length === 0;
    if (!busca) gente = v;
    // Al volver atrás a lo que ya estaba armado, no se pierden los cambios.
    const puestos = elegidos.map((a) => a.id).join(',');
    if (ids.length === 0 || (cartel && puestos === ids.join(','))) {
      await medir();
      return void contar();
    }
    elegidos = ids
      .slice(0, MAX)
      .map((id) => v.find((a) => a.id === id) ?? { id, nombre: '', canciones: 0 });
    await armar();
    // Quien no estaba en la lista toma su nombre del cartel; si no tiene canciones que
    // tocar, se cae de él.
    elegidos = elegidos.flatMap((a) => {
      const suyo = cartel?.actos.find((x) => x.artistaId === a.id);
      if (a.nombre || !suyo) return a.nombre ? [a] : [];
      return [{ ...a, nombre: suyo.artista, canciones: suyo.canciones.length }];
    });
  }

  // Solo si ya hay lista: seguir la lista la pediría otra vez con cada respuesta.
  const cargada = $derived(gente !== null);
  let turno = 0;
  $effect(() => {
    const q = busca.trim();
    if (!cargada) return;
    const mio = ++turno;
    const espera = setTimeout(async () => {
      const v = await conciertoArtistas(q, MAX_LISTA).catch(() => []);
      if (mio === turno) gente = v;
    }, 160);
    return () => clearTimeout(espera);
  });

  async function medir() {
    const ids = elegidos.map((a) => a.id);
    const d = ids.length > 0 ? await conciertoDuraciones(ids).catch(() => []) : [];
    if (`${ids}` === `${elegidos.map((a) => a.id)}`) duraciones = d;
  }

  /** Otro reparto de escenarios al azar. */
  function sortear() {
    guardado.azar = azar = alAzar();
  }

  let pedido = 0;
  async function armar() {
    const mio = ++pedido;
    fallo = false;
    if (elegidos.length === 0) {
      cartel = null;
      duraciones = [];
      armando = false;
      return;
    }
    armando = true;
    try {
      await medir();
      if (mio !== pedido) return;
      const c = await conciertoArmar(
        elegidos.map((a) => a.id),
        Math.max(1, minutos),
        escenario === 'auto' ? null : escenario,
        azar
      );
      if (mio !== pedido) return;
      cartel = c;
      void contar();
    } catch {
      if (mio === pedido) {
        cartel = null;
        fallo = true;
      }
    } finally {
      if (mio === pedido) armando = false;
    }
  }

  async function contar() {
    if (!cartel) return;
    const ids = canciones(cartel).map((c) => c.pistaId);
    listas = await conciertoListas(ids).catch(() => 0);
  }

  function alternar(a: ArtistaConcierto) {
    elegidos = elegidos.some((x) => x.id === a.id)
      ? elegidos.filter((x) => x.id !== a.id)
      : [...elegidos, a].slice(0, MAX);
    void armar();
  }

  async function empezar() {
    if (!cartel || abriendo) return;
    abriendo = true;
    try {
      await conciertoEmpezar(cartel, publico, presenta, elegida);
      enSala = true;
    } catch {
      notificar.error(t.errorEmpezar);
    } finally {
      abriendo = false;
    }
  }

  const terminar = () => void conciertoSalir().catch(() => undefined);
</script>

{#if estado && enMarcha && enSala}
  <Sala cartel={enMarcha} {estado} onminimizar={() => (enSala = false)} onterminar={terminar} />
{/if}
{#if vistiendo}
  <EditorBanda artista={vistiendo} vista={elegida} oncerrar={() => (vistiendo = null)} />
{/if}

<section class="vista">
  <header class="cabecera">
    <h1>{t.titulo}</h1>
    <p>{t.subtitulo}</p>
  </header>

  {#if estado}
    <div class="tarjeta marcha">
      <span class="redonda"><Icon nombre="escenario" tamano={22} /></span>
      <div class="datos">
        <strong>{t.enMarcha}</strong>
        <small>{enMarcha?.actos[estado.acto]?.artista} · {t.vistas[estado.vista]}</small>
      </div>
      <button type="button" class="boton" onclick={terminar}>{t.terminar}</button>
      <button type="button" class="boton relleno" onclick={() => (enSala = true)}
        >{t.volverSala}</button
      >
    </div>
  {/if}

  {#if sinNadie}
    <EstadoVacio icono="escenario" titulo={t.sinMusica} texto={t.sinMusicaDetalle} conAnadir />
  {:else}
    <div class="columnas">
      <div class="columna">
        <div class="tarjeta">
          <div class="rotulo">
            <h2>{t.quien}</h2>
            <small>{elegidos.length >= MAX ? t.lleno : t.quienAyuda(MAX)}</small>
          </div>
          {#if elegidos.length > 0}
            <ul class="elegidos">
              {#each elegidos as a (a.id)}
                <li>
                  <img draggable="false" src={urlPortada('artista', a.id, 64)} alt="" />
                  <span>{a.nombre}</span>
                  <button
                    type="button"
                    aria-label={t.quitarArtista(a.nombre)}
                    onclick={() => alternar(a)}
                  >
                    <Icon nombre="cerrar" tamano={14} />
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
          <input
            class="campo"
            type="search"
            maxlength="120"
            placeholder={t.buscar}
            aria-label={t.buscar}
            bind:value={busca}
          />
          <div class="gente">
            {#each gente ?? [] as a (a.id)}
              {@const puesto = elegidos.some((x) => x.id === a.id)}
              <button
                type="button"
                class="artista"
                class:puesto
                aria-pressed={puesto}
                disabled={!puesto && elegidos.length >= MAX}
                onclick={() => alternar(a)}
              >
                <img
                  draggable="false"
                  loading="lazy"
                  src={urlPortada('artista', a.id, 64)}
                  alt=""
                />
                <span class="datos"
                  ><strong>{a.nombre}</strong><small>{t.canciones(a.canciones)}</small></span
                >
                {#if puesto}<Icon nombre="correcto" tamano={18} />{/if}
              </button>
            {:else}
              {#if gente}<p class="nada">{t.nadie}</p>{/if}
            {/each}
          </div>
        </div>

        <div class="tarjeta">
          <div class="opcion" role="group" aria-label={t.vista}>
            <span>{t.vista}</span>
            <div class="fichas">
              {#each VISTAS as v (v)}
                <button
                  type="button"
                  class="ficha"
                  class:activa={elegida === v}
                  aria-pressed={elegida === v}
                  disabled={v === '3d' && !con3D}
                  title={v === '3d' ? t.experimentalAyuda : undefined}
                  onclick={() => (elegida = v)}>{t.vistas[v]}</button
                >
              {/each}
            </div>
            <small>{t.vistaAyuda[elegida]}</small>
            {#if estado}<small>{t.vistaFija}</small>{/if}
            {#if !con3D}<small>{t.sin3D}</small>{/if}
          </div>
          <div class="opcion" role="group" aria-label={t.duracion}>
            <span>{t.duracion}</span>
            {#if duraciones.length > 0}
              <div class="fichas">
                {#each duraciones as n, i (n)}
                  {@const todo = i === duraciones.length - 1}
                  <button
                    type="button"
                    class="ficha"
                    class:activa={minutos === n}
                    aria-pressed={minutos === n}
                    onclick={() => {
                      pedida = todo ? 'todo' : n;
                      void armar();
                    }}>{todo ? t.todo(t.minutos(n)) : t.minutos(n)}</button
                  >
                {/each}
              </div>
            {:else}
              <small>{elegidos.length > 0 ? t.midiendo : t.sinDuracion}</small>
            {/if}
          </div>
          <div class="opcion" role="group" aria-label={t.escenario}>
            <span>{t.escenario}</span>
            <div class="fichas">
              {#each ESCENARIOS as e (e)}
                <button
                  type="button"
                  class="ficha"
                  class:activa={escenario === e}
                  aria-pressed={escenario === e}
                  onclick={() => {
                    escenario = e;
                    if (e === 'auto') sortear();
                    void armar();
                  }}>{t.escenarios[e]}</button
                >
              {/each}
            </div>
            {#if escenario === 'auto'}<small>{t.azarAyuda}</small>{/if}
          </div>
          <Mando nombre={t.publico} valor={publico} inicial={1} onmover={(v) => (publico = v)} />
          <label class="interruptor">
            <span>{t.presenta}<small>{hayVoz ? t.presentaAyuda : t.sinVoz}</small></span>
            <input
              type="checkbox"
              role="switch"
              checked={presenta && hayVoz}
              disabled={!hayVoz}
              onchange={(e) => (presenta = e.currentTarget.checked)}
            />
          </label>
        </div>
      </div>

      <div class="tarjeta cartel" aria-busy={armando}>
        <div class="rotulo fila">
          <h2>{t.cartel}</h2>
          {#if cartel}
            <small
              >{t.canciones(todas.length)} · {t.minutos(
                Math.max(1, Math.round(cartel.duracionSeg / 60))
              )}</small
            >
            <button
              type="button"
              class="texto"
              disabled={armando}
              onclick={() => {
                sortear();
                void armar();
              }}
            >
              <Icon nombre="reintentar" tamano={14} />{t.otroCartel}
            </button>
          {/if}
        </div>
        {#if cartel}
          <div class="abrir">
            <div class="datos">
              <strong role="status">
                {preparando
                  ? (deEste ? t.preparando : t.preparandoOtro)(
                      Math.min(preparando.hechas + 1, preparando.total),
                      preparando.total
                    )
                  : t.listas(listas, todas.length)}
              </strong>
              {#if preparando}
                <progress max={preparando.total} value={preparando.hechas + preparando.avance}
                ></progress>
              {:else if listas < todas.length}<small
                  >{estado ? t.listasOtraVez : t.listasAyuda}</small
                >{/if}
              {#if estado}<small>{t.yaHay}</small>{/if}
            </div>
            {#if preparando}
              <button type="button" class="boton" onclick={() => void conciertoParar()}
                >{t.parar}</button
              >
            {:else if listas < todas.length}
              <button
                type="button"
                class="boton"
                onclick={() => void conciertoPreparar(todas.map((c) => c.pistaId))}
                >{t.preparar}</button
              >
            {/if}
            <button
              type="button"
              class="boton relleno"
              disabled={abriendo || armando}
              onclick={() => void empezar()}
            >
              <Icon nombre="escenario" tamano={18} />{abriendo
                ? t.abriendo
                : !estado
                  ? t.empezar
                  : esElMismo
                    ? t.empezarDeNuevo
                    : t.empezarOtro}
            </button>
          </div>
          <div class="actos">
            {#each cartel.actos as a, k (a.artistaId)}
              <section class="acto">
                <header>
                  <div class="datos">
                    <strong>{a.artista}</strong>
                    <small>
                      {t.escenarios[a.escenario]}{cartel.actos.length > 1
                        ? ` · ${a.telonero ? t.telonero : t.hora(hora(a.minuto))}`
                        : ''}
                    </small>
                  </div>
                  <button
                    type="button"
                    class="boton"
                    onclick={() =>
                      (vistiendo = {
                        id: a.artistaId,
                        nombre: a.artista,
                        pista: a.canciones[0]?.pistaId ?? 0
                      })}
                  >
                    <Icon nombre="artista" tamano={16} />{t.vestir}
                  </button>
                </header>
                <ol>
                  {#each a.canciones as c, i (`${c.pistaId}-${i}`)}
                    <li>
                      <img
                        draggable="false"
                        loading="lazy"
                        src={urlPortada('pista', c.pistaId, 64)}
                        alt=""
                      />
                      <span class="datos">
                        <strong>{c.titulo}</strong>
                        {#if t.papeles[c.papel]}<small class="momento">{t.papeles[c.papel]}</small
                          >{/if}
                      </span>
                      <small class="dura">{formatoTiempo(c.duracionSeg)}</small>
                      <span class="gestos">
                        <button
                          type="button"
                          disabled={i === 0}
                          aria-label={t.subir(c.titulo)}
                          title={t.subir(c.titulo)}
                          onclick={() => cartel && (cartel = mover(cartel, k, i, -1))}
                          ><Icon nombre="arriba" tamano={16} /></button
                        >
                        <button
                          type="button"
                          disabled={i === a.canciones.length - 1}
                          aria-label={t.bajar(c.titulo)}
                          title={t.bajar(c.titulo)}
                          onclick={() => cartel && (cartel = mover(cartel, k, i, 1))}
                          ><Icon nombre="abajo" tamano={16} /></button
                        >
                        <button
                          type="button"
                          disabled={todas.length === 1}
                          aria-label={t.quitar(c.titulo)}
                          title={t.quitar(c.titulo)}
                          onclick={() => {
                            if (cartel) cartel = quitar(cartel, k, i);
                            void contar();
                          }}><Icon nombre="cerrar" tamano={16} /></button
                        >
                      </span>
                    </li>
                  {/each}
                </ol>
              </section>
            {/each}
          </div>
        {:else}
          <p class="nada" class:error={fallo} role="status">
            {armando ? t.armando : fallo ? t.errorArmar : t.cartelVacio}
          </p>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .vista {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    width: 100%;
    max-width: 82rem;
    margin: 0 auto;
    container-type: inline-size;
  }

  .cabecera {
    text-align: center;
  }

  h1 {
    font-size: var(--ns-texto-xl);
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  p {
    margin: 0;
  }

  .cabecera p,
  small,
  .nada {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .columnas {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr);
    align-items: start;
    gap: var(--ns-espacio-4);
  }

  .columna {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-xl);
    background: var(--m3c-surface-container);
  }

  .marcha {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .marcha small {
    color: inherit;
  }

  .marcha .datos {
    flex: 1;
  }

  .redonda {
    display: grid;
    place-items: center;
    width: 3rem;
    height: 3rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rotulo.fila {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--ns-espacio-2);
  }

  .texto {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    margin-left: auto;
    padding: var(--ns-espacio-1) var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: none;
    color: var(--m3c-primary);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .elegidos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .elegidos li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    max-width: 100%;
    padding: var(--ns-espacio-1);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .elegidos span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .elegidos img {
    width: 1.75rem;
    height: 1.75rem;
  }

  img {
    flex: none;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
  }

  .elegidos button,
  .gestos button {
    display: grid;
    place-items: center;
    flex: none;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: inherit;
    cursor: pointer;
  }

  .elegidos button:hover,
  .gestos button:hover:not(:disabled) {
    background: color-mix(in srgb, currentColor 14%, transparent);
  }

  .gestos button:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .campo {
    width: 100%;
    padding: var(--ns-espacio-3) var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-lowest);
    color: inherit;
    font: inherit;
    font-size: var(--ns-texto-sm);
  }

  .gente {
    display: flex;
    flex-direction: column;
    max-height: 19rem;
    overflow-y: auto;
  }

  .artista {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-md);
    background: none;
    text-align: left;
    cursor: pointer;
  }

  .artista .datos {
    flex: 1;
  }

  .artista:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }

  .artista.puesto {
    color: var(--m3c-primary);
  }

  .artista:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .opcion {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  .fichas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .ficha,
  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .ficha:hover:not(:disabled),
  .boton:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .ficha.activa {
    border-color: var(--m3c-primary);
    background: color-mix(in srgb, var(--m3c-primary) 18%, transparent);
    color: var(--m3c-primary);
  }

  .boton.relleno,
  .boton.relleno:hover:not(:disabled) {
    border-color: transparent;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .ficha:disabled:not(.activa),
  .boton:disabled,
  .texto:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .interruptor {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
    font-size: var(--ns-texto-sm);
  }

  .interruptor span {
    display: flex;
    flex-direction: column;
  }

  .actos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    max-height: 34rem;
    overflow-y: auto;
  }

  .acto header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    margin-bottom: var(--ns-espacio-2);
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ol li {
    display: grid;
    grid-template-columns: 2.5rem minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-1) 0;
  }

  ol img {
    border-radius: var(--ns-radio-sm);
  }

  ol .datos strong {
    font-size: var(--ns-texto-sm);
  }

  .momento {
    color: var(--m3c-primary);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
  }

  .dura {
    font-variant-numeric: tabular-nums;
  }

  .gestos {
    display: flex;
  }

  .abrir {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding-bottom: var(--ns-espacio-4);
    border-bottom: 1px solid var(--m3c-outline-variant);
  }

  .abrir .datos {
    flex: 1 1 12rem;
    font-size: var(--ns-texto-sm);
  }

  .abrir .datos strong {
    white-space: normal;
  }

  progress {
    width: 100%;
    accent-color: var(--m3c-primary);
  }

  .error {
    color: var(--m3c-error);
  }

  @container (max-width: 52rem) {
    .columnas {
      grid-template-columns: minmax(0, 1fr);
    }

    .actos {
      max-height: none;
    }
  }
</style>
