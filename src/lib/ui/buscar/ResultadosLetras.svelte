<!--
  @component
  Buscar en lo que dicen las letras. Primero las canciones que dicen lo escrito,
  con el verso marcado; después, con el agregado, las que hablan de ello con
  otras palabras. En la pestaña Todo se enseñan solo las primeras.
-->
<script lang="ts">
  import {
    alCambiarLosVersos,
    type CancionPorLetra,
    type EstadoVersos,
    type ResultadoVersos,
    versosBuscar,
    versosEstado
  } from '#lib/core/ipc/versos.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosVersos } from '#lib/i18n/versos.ts';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';

  import CancionVersos from './CancionVersos.svelte';
  import { estadoBuscar, SIN_FILTROS } from './estado.svelte.ts';
  import FiltrosLetras from './FiltrosLetras.svelte';
  import OfertaSignificado from './OfertaSignificado.svelte';

  interface Props {
    consulta: string;
    /** Solo unas cuantas, dentro de la pestaña Todo. */
    resumen?: boolean;
    onresultado?: (hay: boolean) => void;
  }

  let { consulta, resumen = false, onresultado }: Props = $props();
  const t = textosVersos;
  const EN_RESUMEN = 4;

  let estado = $state<EstadoVersos | null>(null);
  let r = $state<ResultadoVersos | null>(null);
  let version = 0;

  async function refrescar() {
    estado = await versosEstado().catch(() => null);
  }

  $effect(() => {
    if (resumen) return;
    void refrescar();
    const quitar = alCambiarLosVersos(() => void refrescar());
    return () => void quitar.then((f) => f());
  });

  $effect(() => {
    const texto = consulta.slice(0, 200);
    const filtros = { ...(resumen ? SIN_FILTROS : estadoBuscar.filtros) };
    const v = ++version;
    if (texto.length < 2) {
      r = null;
      return;
    }
    // Buscar por significado cuesta unas centésimas: se espera a que se pare de
    // escribir en vez de hacerlo por cada letra.
    const espera = setTimeout(() => {
      versosBuscar(texto, filtros)
        .catch(() => ({ exactas: [], porSignificado: [] }))
        .then((x) => {
          if (v !== version) return;
          r = x;
          onresultado?.(x.exactas.length + x.porSignificado.length > 0);
        });
    }, 120);
    return () => clearTimeout(espera);
  });

  const reproducir = (lista: CancionPorLetra[], i: number) =>
    reproductor.reproducirPistas(
      lista.map((c) => c.pista.id),
      i
    );
  const primeras = $derived(r ? [...r.exactas, ...r.porSignificado].slice(0, EN_RESUMEN) : []);
</script>

{#snippet lista(canciones: CancionPorLetra[])}
  <ul class="canciones">
    {#each canciones as c, i (c.pista.id)}
      <li><CancionVersos cancion={c} onreproducir={() => reproducir(canciones, i)} /></li>
    {/each}
  </ul>
{/snippet}

{#if resumen}
  {#if primeras.length > 0}
    <div class="titulo">
      <h2>{t.enLasLetras}</h2>
      <button type="button" class="todas" onclick={() => (estadoBuscar.pestana = 'letras')}>
        {t.verTodas}
      </button>
    </div>
    {@render lista(primeras)}
  {/if}
{:else if estado}
  {#if estado.conLetra === 0}
    <EstadoVacio icono="letras" titulo={t.sinLetras} texto={t.sinLetrasSub} />
  {:else}
    <FiltrosLetras {estado} />
    <OfertaSignificado {estado} />
    {#if consulta.length < 2}
      <EstadoVacio icono="letras" titulo={t.escribe} texto={t.escribeSub} />
    {:else if r}
      {#if r.exactas.length > 0}
        <h2>{t.loDice}<span class="cuenta">{r.exactas.length}</span></h2>
        {@render lista(r.exactas)}
      {/if}
      {#if r.porSignificado.length > 0}
        <h2>{t.hablanDeEso}<span class="cuenta">{r.porSignificado.length}</span></h2>
        {@render lista(r.porSignificado)}
      {/if}
      {#if r.exactas.length + r.porSignificado.length === 0}
        <EstadoVacio icono="letras" titulo={t.nada} texto={t.nadaSub} />
      {/if}
    {/if}
  {/if}
{/if}

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin: var(--ns-espacio-4) 0 0;
    font-size: var(--ns-texto-lg);
  }

  .titulo {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  .todas {
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .todas:hover {
    background: var(--m3c-surface-container-high);
  }

  .cuenta {
    min-width: 1.5rem;
    padding: 0 var(--ns-espacio-2);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    text-align: center;
  }

  .canciones {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(24rem, 100%), 1fr));
    align-items: start;
    gap: var(--ns-espacio-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
