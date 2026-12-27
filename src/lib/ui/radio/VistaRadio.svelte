<!--
  @component
  Radio (ADR-021): las emisoras propias en un dial horizontal, la vista «Al
  aire» (solo mientras suena una emisora) y la radio del mundo en vivo
  (opcional, con su permiso de red): a un lado sugerencias buscadas al momento y
  al otro lo guardado. Las voces del locutor viven en Ajustes › Voces. Se carga
  aparte del arranque.
-->
<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import {
    type Emisora,
    type EmisoraVivo,
    locutorVoces,
    radioBorrar,
    radioEmisoras,
    radioGenerar,
    radioSalir,
    radioSintonizar,
    radioTitulosGuardados,
    radioVivoBuscar,
    radioVivoFavorita,
    radioVivoFavoritas,
    radioVivoSintonizar,
    type TituloGuardado,
    type VozDisponible
  } from '#lib/core/ipc/radio.ts';
  import { escuchar } from '#lib/core/ipc/index.ts';
  import { estadoRadio, type VistaEmisoras } from '#lib/core/estadoVistas.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { privacidad } from '#lib/core/privacidad.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import BotonPrivacidad from '#lib/ui/privacidad/BotonPrivacidad.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Spinner from '#lib/ui/Spinner.svelte';
  import AjustesDeEmisora from './AjustesDeEmisora.svelte';
  import AlAire from './AlAire.svelte';
  import DialEmisoras from './DialEmisoras.svelte';
  import { barrido } from './estatica.ts';
  import SintonizadorEmisoras from './SintonizadorEmisoras.svelte';
  import { consultasSugeridas } from './sugerencias.ts';

  const t = textosRadio;
  type Pestana = 'emisoras' | 'alAire' | 'vivo';
  const VISTAS: { id: VistaEmisoras; icono: 'lista' | 'perilla' }[] = [
    { id: 'lista', icono: 'lista' },
    { id: 'sintonizador', icono: 'perilla' }
  ];

  let pestana = $state<Pestana>('emisoras');
  let emisoras = $state<Emisora[]>([]);
  let cargando = $state(true);
  let generando = $state(false);
  let editando = $state<Emisora | null>(null);
  let borrando = $state<Emisora | null>(null);
  let voces = $state<VozDisponible[]>([]);

  const radio = $derived(reproductor.instantanea.radio ?? null);
  const sintonizada = $derived(radio?.emisoraId ?? null);
  // «Al aire» solo existe mientras suena una emisora (propia o en vivo).
  const pestanas = $derived<Pestana[]>(
    radio ? ['emisoras', 'alAire', 'vivo'] : ['emisoras', 'vivo']
  );

  $effect(() => {
    if (!radio && pestana === 'alAire') pestana = 'emisoras';
  });

  // La barra de la radio abre «Al aire» con `?pestana=alAire`. Se mira al montar (la vista
  // se carga aparte y puede llegar tras la navegación) y en cada navegación, nunca en un
  // `$effect`: cada actualización de la radio devolvería a «Al aire» a quien eligió otra.
  function abrirPedida(url?: { searchParams: Pick<URLSearchParams, 'get'> } | null) {
    if (radio && url?.searchParams.get('pestana') === 'alAire') pestana = 'alAire';
  }
  afterNavigate(({ to, type }) => {
    if (type !== 'popstate') abrirPedida(to?.url);
  });

  async function cargar() {
    emisoras = await radioEmisoras().catch(() => []);
    cargando = false;
  }

  onMount(() => {
    abrirPedida(page.url);
    void cargar();
    void privacidad.refrescar().catch(() => undefined);
    // Lo que cambie en la radio (desde la barra, otra vista o el teléfono) se
    // ve al momento, sin cambiar de vista.
    let quitar: (() => void)[] = [];
    let vivo = true;
    void Promise.all([
      escuchar<null>('radio:cambio', () => {
        void cargar();
        void cargarGuardadas();
      }),
      // Las emisoras automáticas se rehacen con la biblioteca.
      escuchar<null>('biblioteca:cambio', () => void cargar())
    ]).then((u) => (vivo ? (quitar = u) : u.forEach((f) => f())));
    return () => {
      vivo = false;
      quitar.forEach((f) => f());
    };
  });

  async function generar() {
    generando = true;
    try {
      emisoras = await radioGenerar();
    } catch {
      notificar.error(t.emisoras.error);
    } finally {
      generando = false;
    }
  }

  async function sintonizar(e: Emisora) {
    barrido();
    try {
      await radioSintonizar(e.id);
    } catch {
      notificar.error(t.emisoras.error);
    }
  }

  /** El sintonizador ya suena a estática continua: sin barrido al cambiar. */
  async function sintonizarSinBarrido(e: Emisora) {
    try {
      await radioSintonizar(e.id);
    } catch {
      notificar.error(t.emisoras.error);
    }
  }

  async function abrirAjustes(e: Emisora) {
    voces = await locutorVoces().catch(() => []);
    editando = e;
  }

  async function borrar() {
    const e = borrando;
    borrando = null;
    if (!e) return;
    if (sintonizada === e.id) await radioSalir().catch(() => undefined);
    await radioBorrar(e.id).catch(() => notificar.error(t.emisoras.error));
    await cargar();
  }

  // --- En vivo ------------------------------------------------------------
  const conRed = $derived(
    privacidad.politica.general &&
      privacidad.activo('radioBrowser') &&
      privacidad.activo('radioEnVivo')
  );
  let texto = $state('');
  let pais = $state('');
  let banda = $state<'todas' | 'am' | 'fm'>('todas');
  let resultados = $state<EmisoraVivo[]>([]);
  let sugerencias = $state<EmisoraVivo[]>([]);
  let favoritas = $state<EmisoraVivo[]>([]);
  let titulos = $state<TituloGuardado[]>([]);
  let buscando = $state(false);
  let buscado = $state(false);
  let sugiriendo = $state(false);
  let sugeridas = false;

  async function cargarGuardadas() {
    if (!conRed) return;
    favoritas = await radioVivoFavoritas().catch(() => []);
    titulos = await radioTitulosGuardados().catch(() => []);
    // Los corazones de las listas siguen a las favoritas, las cambie quien las cambie.
    const fav = new Set(favoritas.map((f) => f.uuid));
    const marcar = (r: EmisoraVivo) =>
      r.favorita === fav.has(r.uuid) ? r : { ...r, favorita: fav.has(r.uuid) };
    resultados = resultados.map(marcar);
    sugerencias = sugerencias.map(marcar);
  }

  /** Las sugerencias se buscan al entrar, una vez por visita a la vista. */
  async function sugerir() {
    sugiriendo = true;
    try {
      const listas = await Promise.all(
        consultasSugeridas(emisoras, navigator.language).map((b) =>
          radioVivoBuscar(b).catch(() => [] as EmisoraVivo[])
        )
      );
      const vistas = new Set<string>();
      sugerencias = listas
        .flat()
        .filter((e) => !vistas.has(e.uuid) && vistas.add(e.uuid))
        .slice(0, 30);
    } finally {
      sugiriendo = false;
    }
  }

  async function buscarVivo(ev?: SubmitEvent) {
    ev?.preventDefault();
    if (!texto.trim() && !pais.trim() && banda === 'todas') {
      buscado = false;
      return;
    }
    buscando = true;
    try {
      resultados = await radioVivoBuscar({
        texto: texto.trim() || null,
        pais: pais.trim().toUpperCase() || null,
        etiqueta: null,
        banda: banda === 'todas' ? null : banda
      });
      buscado = true;
    } catch {
      notificar.error(t.vivo.errorBusqueda);
    } finally {
      buscando = false;
    }
  }

  function volverASugerencias() {
    texto = '';
    pais = '';
    banda = 'todas';
    buscado = false;
  }

  async function escucharVivo(e: EmisoraVivo) {
    barrido();
    try {
      await radioVivoSintonizar(e.uuid);
      // La barra de la radio en vivo enseña su nombre sin otra consulta.
      void import('#lib/ui/barra/info.ts').then((m) =>
        m.recordarVivo(e.uuid, e.nombre, e.favorita)
      );
    } catch {
      notificar.error(t.vivo.error);
    }
  }

  async function alternarFavorita(e: EmisoraVivo) {
    await radioVivoFavorita(e.uuid, !e.favorita).catch(() => undefined);
    const cambiar = (r: EmisoraVivo) => (r.uuid === e.uuid ? { ...r, favorita: !e.favorita } : r);
    resultados = resultados.map(cambiar);
    sugerencias = sugerencias.map(cambiar);
    await cargarGuardadas();
  }

  $effect(() => {
    if (pestana !== 'vivo' || !conRed) return;
    void cargarGuardadas();
    if (!sugeridas) {
      sugeridas = true;
      void sugerir();
    }
  });
</script>

<section class="vista" aria-labelledby="titulo-radio">
  <header class="cabecera">
    <div>
      <h1 id="titulo-radio">{t.titulo}</h1>
      <p class="subtitulo">{t.subtitulo}</p>
    </div>
    {#if radio}
      <button type="button" class="boton tonal" onclick={() => void radioSalir()}>
        <Icon nombre="cerrar" tamano={16} />{t.emisoras.salir}
      </button>
    {/if}
  </header>

  <div class="barra-pestanas">
    <div class="pestanas" role="tablist" aria-label={t.titulo}>
      {#each pestanas as p (p)}
        <button
          type="button"
          role="tab"
          aria-selected={pestana === p}
          class:activa={pestana === p}
          onclick={() => (pestana = p)}>{t.pestanas[p]}</button
        >
      {/each}
    </div>
    {#if pestana === 'emisoras' && emisoras.length > 0}
      <div class="mandos">
        {#if estadoRadio.vista === 'sintonizador'}
          <div class="estatica" role="radiogroup" aria-label={t.emisoras.estatica}>
            <span class="etiqueta-estatica" aria-hidden="true">{t.emisoras.estatica}</span>
            {#each [true, false] as valor (valor)}
              <button
                type="button"
                role="radio"
                aria-checked={estadoRadio.estatica === valor}
                class:activa={estadoRadio.estatica === valor}
                onclick={() => (estadoRadio.estatica = valor)}
                >{valor ? t.emisoras.si : t.emisoras.no}</button
              >
            {/each}
          </div>
          <button
            type="button"
            class="boton tonal"
            aria-pressed={estadoRadio.parado}
            onclick={() => (estadoRadio.parado = !estadoRadio.parado)}
          >
            <Icon nombre={estadoRadio.parado ? 'reproducir' : 'pausa'} tamano={16} />
            {estadoRadio.parado ? t.emisoras.continuar : t.emisoras.parar}
          </button>
        {/if}
        <div class="vistas" role="radiogroup" aria-label={t.emisoras.vistas}>
          {#each VISTAS as v (v.id)}
            <button
              type="button"
              role="radio"
              aria-checked={estadoRadio.vista === v.id}
              class:activa={estadoRadio.vista === v.id}
              onclick={() => (estadoRadio.vista = v.id)}
            >
              <Icon nombre={v.icono} tamano={16} />
              {v.id === 'lista' ? t.emisoras.vistaLista : t.emisoras.vistaSintonizador}
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>

  {#if pestana === 'emisoras'}
    {#if cargando}
      <p class="ayuda">{t.emisoras.generando}</p>
    {:else if emisoras.length === 0}
      <EstadoVacio icono="radio" titulo={t.emisoras.vacio} />
      <button type="button" class="boton centrado" disabled={generando} onclick={generar}>
        {generando ? t.emisoras.generando : t.emisoras.generar}
      </button>
    {:else if estadoRadio.vista === 'sintonizador'}
      <SintonizadorEmisoras
        {emisoras}
        {sintonizada}
        onsintonizar={(e) => void sintonizarSinBarrido(e)}
      />
    {:else}
      <DialEmisoras {emisoras} {sintonizada} onsintonizar={sintonizar} />
      <ul class="lista">
        {#each emisoras as e (e.id)}
          <li class:sonando={sintonizada === e.id}>
            <span class="marca" style:--color={`var(--ns-rueda-${Math.floor(e.tono / 30) % 12})`}
            ></span>
            <div class="texto">
              <strong>{e.nombre}</strong>
              <span
                >{t.emisoras.dial(e.dial.toFixed(1))} · {t.emisoras.canciones(e.pistas)} · {e.automatica
                  ? t.emisoras.automatica
                  : t.emisoras.tuya}</span
              >
            </div>
            <button
              type="button"
              class="boton"
              disabled={sintonizada === e.id}
              onclick={() => void sintonizar(e)}
              >{sintonizada === e.id ? t.emisoras.sintonizada : t.emisoras.sintonizar}</button
            >
            <button
              type="button"
              class="icono"
              title={t.emisoras.ajustes}
              aria-label={t.emisoras.ajustes}
              onclick={() => void abrirAjustes(e)}><Icon nombre="ajustes" tamano={18} /></button
            >
            <button
              type="button"
              class="icono"
              title={t.emisoras.borrar}
              aria-label={t.emisoras.borrar}
              onclick={() => (borrando = e)}><Icon nombre="borrar" tamano={18} /></button
            >
          </li>
        {/each}
      </ul>
      <div class="pie">
        <button type="button" class="boton tonal" disabled={generando} onclick={generar}>
          <Icon nombre="reintentar" tamano={16} />
          {generando ? t.emisoras.generando : t.emisoras.regenerar}
        </button>
      </div>
    {/if}
  {:else if pestana === 'alAire'}
    <AlAire {emisoras} />
  {:else}
    {#if !conRed}
      <div class="tarjeta">
        <p>{t.vivo.permiso}</p>
        <BotonPrivacidad
          ajuste={privacidad.politica.general && !privacidad.activo('radioBrowser')
            ? 'radioBrowser'
            : 'radioEnVivo'}
        />
      </div>
    {:else}
      <form class="busqueda" onsubmit={buscarVivo}>
        <input
          type="search"
          bind:value={texto}
          placeholder={t.vivo.buscar}
          aria-label={t.vivo.buscar}
        />
        <input
          class="pais"
          maxlength="2"
          bind:value={pais}
          placeholder={t.vivo.pais}
          aria-label={t.vivo.pais}
        />
        <div class="bandas" role="radiogroup" aria-label={t.vivo.bandas.todas}>
          {#each ['todas', 'am', 'fm'] as const as b (b)}
            <button
              type="button"
              role="radio"
              aria-checked={banda === b}
              class:activa={banda === b}
              onclick={() => (banda = b)}>{t.vivo.bandas[b]}</button
            >
          {/each}
        </div>
        <button
          type="submit"
          class="boton"
          disabled={buscando}
          aria-label={t.vivo.buscar}
          title={t.vivo.buscar}><Icon nombre="buscar" tamano={16} /></button
        >
      </form>
      {#if radio?.vivo}
        <p class="estado-vivo">
          {t.vivo.estados[(radio.estadoVivo ?? 'conectando') as 'conectando']}{radio.tituloVivo
            ? ` · ${radio.tituloVivo}`
            : ''}
        </p>
      {/if}
      {#snippet filaVivo(e: EmisoraVivo)}
        <li class:sonando={radio?.vivo === e.uuid}>
          <!-- Sin banda (solo web) se deja el hueco: los nombres quedan alineados. -->
          <span class="banda" class:vacia={e.banda === 'web'} aria-hidden={e.banda === 'web'}
            >{e.banda === 'web' ? '' : e.banda.toUpperCase()}</span
          >
          <div class="texto">
            <strong>{e.nombre}</strong>
            <span
              >{[
                e.frecuencia ? `${e.frecuencia}` : '',
                e.pais,
                e.etiquetas.split(',').slice(0, 3).join(', '),
                e.bitrate ? t.vivo.kbps(e.bitrate) : ''
              ]
                .filter((x) => x)
                .join(' · ')}</span
            >
          </div>
          <button type="button" class="boton" onclick={() => void escucharVivo(e)}
            >{t.vivo.sintonizar}</button
          >
          <button
            type="button"
            class="icono"
            class:activo={e.favorita}
            aria-pressed={e.favorita}
            title={e.favorita ? t.vivo.quitarFavorita : t.vivo.favorita}
            aria-label={e.favorita ? t.vivo.quitarFavorita : t.vivo.favorita}
            onclick={() => void alternarFavorita(e)}><Icon nombre="favorito" tamano={18} /></button
          >
        </li>
      {/snippet}
      <div class="dos-lados">
        <div class="lado">
          {#if buscado || buscando}
            <div class="titulo-lado">
              <h2>{t.vivo.resultados}</h2>
              <button type="button" class="enlace" onclick={volverASugerencias}
                >{t.vivo.volverASugerencias}</button
              >
            </div>
            {#if buscando}
              <p class="ayuda cargando"><Spinner tamano={16} />{t.vivo.buscando}</p>
            {:else if resultados.length === 0}
              <p class="ayuda">{t.vivo.sinResultados}</p>
            {:else}
              <ul class="lista">
                {#each resultados as e (e.uuid)}{@render filaVivo(e)}{/each}
              </ul>
            {/if}
          {:else}
            <div class="titulo-lado">
              <h2>{t.vivo.sugerencias}</h2>
              <button
                type="button"
                class="icono"
                disabled={sugiriendo}
                title={t.vivo.sugerencias}
                aria-label={t.vivo.sugerencias}
                onclick={() => void sugerir()}><Icon nombre="reintentar" tamano={18} /></button
              >
            </div>
            <p class="ayuda">{t.vivo.sugerenciasAyuda}</p>
            {#if sugiriendo}
              <p class="ayuda cargando"><Spinner tamano={16} />{t.vivo.buscando}</p>
            {:else if sugerencias.length === 0}
              <p class="ayuda">{t.vivo.sinSugerencias}</p>
            {:else}
              <ul class="lista">
                {#each sugerencias as e (e.uuid)}{@render filaVivo(e)}{/each}
              </ul>
            {/if}
          {/if}
        </div>
        <div class="lado">
          <h2>{t.vivo.guardadas}</h2>
          <h3>{t.vivo.favoritas}</h3>
          {#if favoritas.length === 0}
            <p class="ayuda">{t.vivo.sinFavoritas}</p>
          {:else}
            <ul class="lista">
              {#each favoritas as e (e.uuid)}{@render filaVivo(e)}{/each}
            </ul>
          {/if}
          <h3>{t.vivo.titulos}</h3>
          {#if titulos.length === 0}
            <p class="ayuda">{t.vivo.sinTitulos}</p>
          {:else}
            <ul class="lista">
              {#each titulos as g (g.id)}
                <li>
                  <div class="texto"><strong>{g.titulo}</strong><span>{g.emisora}</span></div>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</section>

{#if editando}
  <AjustesDeEmisora
    emisora={editando}
    {voces}
    oncerrar={() => (editando = null)}
    onguardada={(e) => {
      emisoras = emisoras.map((x) => (x.id === e.id ? e : x));
      editando = null;
      if (sintonizada === e.id) void radioSintonizar(e.id);
    }}
  />
{/if}

<DialogoConfirmar
  abierto={borrando !== null}
  titulo={t.emisoras.borrar}
  mensaje={borrando ? t.emisoras.confirmarBorrar(borrando.nombre) : ''}
  destructivo
  onconfirmar={() => void borrar()}
  oncerrar={() => (borrando = null)}
/>

<style>
  /* Como el resto de vistas: ocupa el contenido entero desde la izquierda, con el
     margen que ya pone la carcasa (sin un ancho máximo centrado ni relleno propio). */
  .vista {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    width: 100%;
    box-sizing: border-box;
    container-type: inline-size;
  }

  .cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }

  h1 {
    margin: 0;
    font-size: var(--ns-texto-xl);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  h3 {
    margin: var(--ns-espacio-2) 0 0;
    font-size: var(--ns-texto-md);
    color: var(--m3c-on-surface-variant);
  }

  .subtitulo,
  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .cargando {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .pestanas,
  .barra-pestanas {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    flex-wrap: wrap;
  }

  .mandos {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    flex-wrap: wrap;
  }

  /* «Sonido de estática»: Sí / No en la misma píldora que el selector. */
  .estatica {
    display: inline-flex;
    align-items: center;
    padding: 0.2rem 0.2rem 0.2rem 0.9rem;
    gap: 0.2rem;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .etiqueta-estatica {
    margin-right: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    color: var(--m3c-on-surface-variant);
  }

  /* El selector de cómo se ven las emisoras: una píldora partida, como la de
     densidad de la biblioteca, con icono y nombre. */
  .vistas {
    display: inline-flex;
    padding: 0.2rem;
    gap: 0.2rem;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .estatica button,
  .vistas button {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: 0.4rem 0.9rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--ns-duracion-corta) ease,
      color var(--ns-duracion-corta) ease;
  }

  .estatica button:hover,
  .vistas button:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .estatica button.activa,
  .vistas button.activa {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .bandas {
    display: flex;
    gap: var(--ns-espacio-2);
    flex-wrap: wrap;
  }

  .pestanas button,
  .bandas button {
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-1) var(--ns-espacio-4);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .pestanas button.activa,
  .bandas button.activa {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    border-color: var(--m3c-primary);
  }

  .lista {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }

  .lista li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
  }

  .lista li.sonando {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .texto {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .texto strong,
  .texto span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .texto span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .marca {
    width: var(--ns-espacio-4);
    height: var(--ns-espacio-4);
    border-radius: var(--ns-radio-pleno);
    background: var(--color);
    flex: none;
  }

  .banda {
    min-width: 3rem;
    text-align: center;
    font-size: var(--ns-texto-xs);
    font-weight: 800;
    padding: var(--ns-espacio-1);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-high);
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .boton.centrado {
    align-self: center;
  }

  .boton.tonal {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .boton:disabled {
    opacity: 0.6;
    cursor: default;
  }

  .icono {
    display: inline-grid;
    place-items: center;
    border: none;
    background: none;
    color: var(--m3c-on-surface-variant);
    padding: var(--ns-espacio-1);
    border-radius: var(--ns-radio-pleno);
    cursor: pointer;
  }

  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }

  .icono:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .icono.activo {
    color: var(--m3c-primary);
  }

  .enlace {
    border: none;
    background: none;
    padding: 0;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .enlace:hover {
    text-decoration: underline;
  }

  .pie {
    display: flex;
    justify-content: flex-start;
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
    border: 1px solid var(--m3c-outline-variant);
  }

  .tarjeta p {
    margin: 0;
  }

  .busqueda {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
    align-items: center;
  }

  .busqueda input {
    flex: 1;
    min-width: 12rem;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-lowest);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .banda.vacia {
    visibility: hidden;
  }

  .busqueda input.pais {
    flex: 0 0 10rem;
    min-width: 0;
  }

  .estado-vivo {
    margin: 0;
    font-weight: 700;
    color: var(--m3c-primary);
  }

  .dos-lados {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--ns-espacio-5);
    align-items: start;
  }

  .lado {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    min-width: 0;
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-low);
    border: 1px solid var(--m3c-outline-variant);
  }

  .titulo-lado {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
  }

  @container (max-width: 52rem) {
    .dos-lados {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
