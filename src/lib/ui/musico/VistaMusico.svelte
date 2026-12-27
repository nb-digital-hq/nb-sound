<!--
  @component
  Modo músico (ADR-026): los acordes, la partitura y la tablatura de una canción,
  y la práctica con ella. Lo abierto vive en `musico`: al volver de otra vista
  sigue como se dejó.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import { page } from '$app/state';
  import { sitioDeLaBarra } from '#lib/core/barraPropia.svelte.ts';
  import {
    bibliotecaPistas,
    type IdAgregado,
    pistasResumen,
    playlistPistas,
    urlPortada
  } from '#lib/core/ipc/index.ts';
  import {
    alCambiarMusico,
    alPrepararMusico,
    musicoCancelar,
    musicoPedir
  } from '#lib/core/ipc/musico.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import OfertaAgregado from '#lib/ui/agregados/OfertaAgregado.svelte';
  import ElegirCancion from '#lib/ui/estudio/ElegirCancion.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import AjustarLectura from './AjustarLectura.svelte';
  import BarraPractica from './BarraPractica.svelte';
  import ExportarMusico from './ExportarMusico.svelte';
  import HojaAcordes from './HojaAcordes.svelte';
  import { musico, PAPELES, PARTES, type Pestana } from './musico.svelte.ts';
  import type { Instrumento } from './teoria.ts';

  const t = textosMusico;
  const PESTANAS: readonly Pestana[] = ['acordes', 'partitura', 'tablatura'];
  const INSTRUMENTOS: readonly Instrumento[] = ['guitarra', 'ukelele', 'piano'];
  const TRASTES = Array.from({ length: 10 }, (_, i) => i);
  /** Las que admite un pedido. */
  const MAX_LOTE = 500;

  let ajustando = $state(false);
  let oferta = $state<IdAgregado | null>(null);

  const hoja = $derived(musico.hoja);
  const estado = $derived(musico.estado);
  const suya = $derived(
    estado?.preparando?.pistaId === musico.pista?.id ? estado?.preparando : null
  );
  /** Aún se puede saber más de ella. */
  const incompleta = $derived(
    Boolean(estado) &&
      (!hoja ||
        (estado?.separador === true && !hoja.conPistas) ||
        (estado?.modelo === true && !hoja.conModelo))
  );
  const falta = $derived<IdAgregado | null>(
    !estado ? null : !estado.separador ? 'karaoke' : !estado.modelo ? 'notas' : null
  );

  $effect(() => {
    void musico.refrescarEstado();
    const quitar = [
      alPrepararMusico((p) => {
        if (musico.estado) musico.estado = { ...musico.estado, preparando: p };
      }),
      alCambiarMusico((id) => {
        void musico.refrescarEstado();
        if (id !== null && id === musico.pista?.id) void musico.recargar();
      })
    ];
    // Solo al entrar: abrir cambia lo mismo que mira.
    untrack(() => {
      if (musico.pista) musico.abrir(musico.pista);
    });
    return () => {
      for (const q of quitar) void q.then((f) => f());
      musico.soltar();
    };
  });

  // Desde el menú de una canción se llega con ella; desde un álbum o una playlist,
  // con todas para prepararlas.
  async function llegar(parametros: Pick<URLSearchParams, 'get'>) {
    const numero = (clave: string) => {
      const n = Number(parametros.get(clave));
      return Number.isInteger(n) && n > 0 ? n : null;
    };
    const [pista, album, playlist] = [numero('pista'), numero('album'), numero('playlist')];
    if (pista) {
      const [p] = await pistasResumen([pista]);
      if (p) musico.abrir(p);
    } else if (album || playlist) {
      const { pistas } = playlist
        ? await playlistPistas(playlist, 0, MAX_LOTE)
        : await bibliotecaPistas(
            {
              texto: null,
              favoritas: false,
              sinVerificar: false,
              albumId: album,
              artistaId: null,
              orden: 'albumAsc'
            },
            0,
            MAX_LOTE
          );
      if (pistas.length === 0) return;
      const n = await musicoPedir(pistas.map((p) => p.id));
      notificar.informacion(n > 0 ? t.lote.pedido(n) : t.lote.listo);
    }
  }

  $effect(() => {
    void llegar(page.url.searchParams).catch(() => undefined);
  });

  // Con una hoja abierta, la barra de abajo es la de practicar: suena lo que se lee.
  const conHoja = $derived(hoja !== null);
  $effect(() => {
    if (!conHoja) return;
    sitioDeLaBarra.puesta = {
      componente: BarraPractica,
      pausar: () => void musico.tocar(!musico.sonando)
    };
    return () => (sitioDeLaBarra.puesta = null);
  });

  function ver(p: Pestana) {
    musico.pestana = p;
    void musico.leerParte();
  }
</script>

<section class="vista">
  <header>
    <h1>{t.titulo}</h1>
    {#if !musico.pista}<p>{t.subtitulo}</p>{/if}
  </header>

  {#if estado && estado.enCola > (suya ? 1 : 0)}
    <div class="aviso" role="status">
      <span>{t.lote.cola(estado.enCola)}</span>
      <button
        type="button"
        class="chip"
        onclick={() => void musicoCancelar().catch(() => undefined)}>{t.lote.parar}</button
      >
    </div>
  {/if}

  {#if !musico.pista}
    <p>{t.elegir}</p>
    <ElegirCancion onelegir={(p) => musico.abrir(p)} />
  {:else}
    {@const pista = musico.pista}
    <div class="cancion">
      <img src={urlPortada('pista', pista.id, 96)} alt="" width="48" height="48" />
      <span class="datos"><strong>{pista.titulo}</strong><small>{pista.artista}</small></span>
      <button type="button" class="chip" onclick={() => musico.cerrar()}>{t.otra}</button>
    </div>

    {#if musico.fallo || (incompleta && estado && !suya && estado.enCola === 0 && estado.fallidas > 0)}
      <div class="aviso" role="alert">
        <span>{t.fallo}</span>
        <button type="button" class="chip" onclick={() => void musico.pedir()}>
          {t.reintentar}
        </button>
      </div>
    {:else if incompleta && estado && (suya || estado.enCola > 0)}
      <div class="preparando" role="status">
        <span>
          {suya ? t.fases[suya.fase] : t.enEspera}
          {#if hoja}· {hoja.partes.length > 0 ? t.borrador : t.partesPronto}{/if}
        </span>
        <progress max="1" value={suya?.avance ?? 0}></progress>
      </div>
    {/if}

    {#if hoja}
      <div class="barra">
        <div class="pestanas" role="tablist" aria-label={t.secciones}>
          {#each PESTANAS as p (p)}
            <button
              type="button"
              role="tab"
              class="pestana"
              class:activa={musico.pestana === p}
              aria-selected={musico.pestana === p}
              onclick={() => ver(p)}>{t.pestanas[p]}</button
            >
          {/each}
        </div>
        <div class="tono" role="group" aria-label={t.tono}>
          <span>{t.tono}</span>
          <button
            type="button"
            class="icono"
            aria-label={t.bajar}
            title={t.bajar}
            disabled={musico.semitonos <= -12}
            onclick={() => musico.transponer(musico.semitonos - 1)}
            ><Icon nombre="abajo" tamano={18} /></button
          >
          <button
            type="button"
            class="valor"
            title={t.original}
            aria-label={t.original}
            onclick={() => musico.transponer(0)}
            >{musico.semitonos > 0 ? '+' : ''}{musico.semitonos}</button
          >
          <button
            type="button"
            class="icono"
            aria-label={t.subir}
            title={t.subir}
            disabled={musico.semitonos >= 12}
            onclick={() => musico.transponer(musico.semitonos + 1)}
            ><Icon nombre="arriba" tamano={18} /></button
          >
        </div>
        <button type="button" class="chip" onclick={() => (ajustando = true)}>
          <Icon nombre="ajustes" tamano={16} />{t.ajustar.boton}
        </button>
      </div>

      <div class="barra">
        {#if musico.pestana === 'acordes'}
          <MenuSelector
            opciones={INSTRUMENTOS.map((i) => ({ valor: i, etiqueta: t.instrumentos[i] }))}
            valor={musico.gustos.instrumento}
            ariaLabel={t.instrumento}
            onchange={(instrumento) => musico.gustar({ instrumento })}
          />
          {#if musico.gustos.instrumento !== 'piano'}
            <MenuSelector
              opciones={TRASTES.map((n) => ({
                valor: n,
                etiqueta: n === 0 ? t.sinCapo : t.traste(n)
              }))}
              bind:valor={musico.capo}
              rotulo={t.capo}
              ariaLabel={t.capo}
            />
          {/if}
          {#if (musico.letra?.sincronizada.length ?? 0) > 0 || musico.preparada}
            <button
              type="button"
              class="chip"
              aria-pressed={!musico.gustos.porCompases}
              onclick={() => musico.gustar({ porCompases: !musico.gustos.porCompases })}
              >{t.conLetra}</button
            >
          {/if}
        {:else if hoja.partes.length > 0}
          <MenuSelector
            opciones={PARTES.filter(
              (p) => hoja.partes.includes(p) && (musico.pestana !== 'tablatura' || p !== 'bateria')
            ).map((p) => ({ valor: p, etiqueta: t.partes[p] }))}
            bind:valor={musico.parte}
            rotulo={t.parte}
            ariaLabel={t.parte}
            onchange={() => void musico.leerParte()}
          />
          {#if musico.pestana === 'tablatura' && musico.parte !== 'bajo'}
            <MenuSelector
              opciones={(['guitarra', 'ukelele'] as const).map((i) => ({
                valor: i,
                etiqueta: t.instrumentos[i]
              }))}
              valor={musico.gustos.instrumento === 'ukelele' ? 'ukelele' : 'guitarra'}
              ariaLabel={t.instrumento}
              onchange={(instrumento) => {
                musico.gustar({ instrumento });
                void musico.leerParte();
              }}
            />
          {/if}
        {/if}
        <span class="hueco"></span>
        <button
          type="button"
          class="chip"
          aria-pressed={musico.gustos.seguir}
          title={t.seguirAyuda}
          onclick={() => musico.gustar({ seguir: !musico.gustos.seguir })}>{t.seguir}</button
        >
        <div class="papeles" role="group" aria-label={t.papel}>
          {#each PAPELES as p (p)}
            <button
              type="button"
              class="muestra papel"
              data-papel={p}
              aria-pressed={musico.gustos.papel === p}
              aria-label={t.papeles[p]}
              title={t.papeles[p]}
              onclick={() => musico.gustar({ papel: p })}
              ><Icon nombre="partitura" tamano={14} /></button
            >
          {/each}
        </div>
        {#if musico.pestana === 'acordes' || hoja.partes.length > 0}
          <ExportarMusico {hoja} />
        {/if}
      </div>

      {#if musico.pestana === 'acordes'}
        <HojaAcordes {hoja} />
      {:else if hoja.partes.length > 0}
        {#await import('./Partitura.svelte') then m}
          <m.default {hoja} />
        {/await}
      {:else if falta}
        <div class="aviso">
          <span>{falta === 'notas' ? t.faltaNotas : t.faltaPistas}</span>
          <button type="button" class="chip" onclick={() => (oferta = falta)}>{t.instalar}</button>
        </div>
      {:else if !incompleta}
        <p>{t.sinPartes}</p>
      {/if}
    {/if}
  {/if}
</section>

{#if ajustando && hoja}
  <AjustarLectura {hoja} oncerrar={() => (ajustando = false)} />
{/if}
{#if oferta}
  <OfertaAgregado
    id={oferta}
    oncerrar={() => {
      oferta = null;
      void musico.pedir();
    }}
  />
{/if}

<style>
  .vista {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--ns-texto-xl);
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  header p {
    margin-top: var(--ns-espacio-1);
  }

  .cancion,
  .barra,
  .tono,
  .aviso {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  .barra {
    flex-wrap: wrap;
    gap: var(--ns-espacio-3);
  }

  .aviso {
    justify-content: space-between;
    padding: var(--ns-espacio-3) var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .preparando {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  progress {
    width: 100%;
    height: 0.375rem;
    accent-color: var(--m3c-primary);
  }

  img {
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong {
    font-size: var(--ns-texto-md);
  }

  .datos strong,
  .datos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hueco {
    flex: 1 1 auto;
  }

  .pestanas {
    display: flex;
    gap: var(--ns-espacio-1);
    padding: 2px;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .pestana {
    min-width: 6rem;
    height: 2.125rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    cursor: pointer;
  }

  .pestana:hover:not(.activa) {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .pestana.activa {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
    font-weight: 700;
    box-shadow: 0 1px 3px var(--m3c-shadow);
  }

  .chip,
  .icono,
  .valor {
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-2);
    height: 2.25rem;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .chip {
    padding: 0 var(--ns-espacio-4);
  }

  .icono {
    width: 2.25rem;
  }

  .valor {
    min-width: 2.75rem;
    font-variant-numeric: tabular-nums;
  }

  .chip:hover,
  .valor:hover,
  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .papeles {
    display: flex;
    gap: var(--ns-espacio-1);
  }

  .muestra {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container);
    cursor: pointer;
  }

  .muestra[aria-pressed='true'] {
    border-color: var(--m3c-primary);
    box-shadow: 0 0 0 2px var(--m3c-primary);
  }

  .chip[aria-pressed='true'] {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  :disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
