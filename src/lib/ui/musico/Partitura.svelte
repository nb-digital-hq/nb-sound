<!--
  @component
  La partitura o la tablatura de una parte. Un clic lleva la música a ese compás;
  el lápiz corrige el compás en el que se está.
-->
<script lang="ts">
  import type { Hoja } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import Icon from '#lib/ui/Icon.svelte';

  import EditarCompas from './EditarCompas.svelte';
  import { cargarFuente, repartir } from './grabado.ts';
  import LineaPartitura from './LineaPartitura.svelte';
  import { musico } from './musico.svelte.ts';
  import { obraDe } from './obra.ts';

  interface Props {
    hoja: Hoja;
  }

  let { hoja }: Props = $props();
  const t = textosMusico;

  let ancho = $state(0);
  let lista = $state(false);
  let editando = $state<number | null>(null);

  $effect(() => {
    void cargarFuente().then(() => (lista = true));
  });

  const obra = $derived(
    musico.lectura
      ? obraDe(
          hoja,
          musico.lectura.compases,
          musico.lectura.parte,
          musico.lectura.cuerdas?.length ?? null,
          musico.gustos.notacion
        )
      : null
  );
  // Al ensanchar la ventana se reparte de nuevo solo de tanto en tanto.
  const util = $derived(Math.floor(ancho / 40) * 40);
  const lineas = $derived(obra && util > 0 ? repartir(obra, util) : []);
</script>

<div class="acciones">
  <button type="button" class="chip" onclick={() => (editando = musico.compas)}>
    <Icon nombre="editar" tamano={16} />{t.compas.corregir(musico.compas + 1)}
  </button>
</div>
<div class="hoja papel" data-papel={musico.gustos.papel}>
  <div class="medida" bind:clientWidth={ancho}>
    {#if obra && lista}
      {#key obra}
        {#each lineas as l (`${l[0]}-${util}`)}
          <LineaPartitura {obra} linea={l} ancho={util} oneditar={(c) => (editando = c)} />
        {/each}
      {/key}
    {:else}
      <p role="status">{t.abriendoHoja}</p>
    {/if}
  </div>
</div>

{#if editando !== null}
  <EditarCompas {hoja} indice={editando} oncerrar={() => (editando = null)} />
{/if}

<style>
  .hoja {
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .medida {
    min-height: 12rem;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .chip:hover {
    background: var(--m3c-surface-container-highest);
  }
</style>
