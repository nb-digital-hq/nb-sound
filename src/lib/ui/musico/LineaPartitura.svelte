<!--
  @component
  Una línea de la partitura. Se dibuja al acercarse a la vista: una canción entera
  de una vez son miles de elementos.
-->
<script lang="ts">
  import { Renderer } from 'vexflow/core';

  import { textosMusico } from '#lib/i18n/musico.ts';

  import { type Caja, dibujar, type Obra } from './grabado.ts';
  import { musico } from './musico.svelte.ts';

  interface Props {
    obra: Obra;
    linea: readonly [number, number];
    ancho: number;
    oneditar: (compas: number) => void;
  }

  let { obra, linea, ancho, oneditar }: Props = $props();
  const t = textosMusico;

  let caja = $state<HTMLElement | null>(null);
  let lamina = $state<HTMLDivElement | null>(null);
  let cerca = $state(false);
  let alto = $state(190);
  let cajas = $state.raw<readonly Caja[]>([]);

  const actual = $derived(musico.compas >= linea[0] && musico.compas < linea[1]);

  $effect(() => {
    if (!caja) return;
    const o = new IntersectionObserver((v) => (cerca ||= v.some((e) => e.isIntersecting)), {
      rootMargin: '600px'
    });
    o.observe(caja);
    return () => o.disconnect();
  });

  $effect(() => {
    if (!cerca || !lamina) return;
    lamina.replaceChildren();
    const r = new Renderer(lamina, Renderer.Backends.SVG);
    r.resize(ancho, 10);
    const ctx = r.getContext();
    // Lo que borra tras los números de la tablatura es del color de la hoja.
    ctx.setBackgroundFillStyle('var(--m3c-surface-container)');
    const d = dibujar(ctx, obra, linea, ancho);
    r.resize(ancho, d.alto);
    alto = d.alto;
    cajas = d.cajas;
  });

  $effect(() => {
    if (actual && musico.sonando && musico.gustos.seguir)
      caja?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  });
</script>

<div class="linea" bind:this={caja} style:height="{alto}px">
  <div class="lamina" bind:this={lamina} aria-hidden="true"></div>
  {#each cajas as c (c.compas)}
    {@const v = obra.compases[c.compas]}
    <button
      type="button"
      class="compas"
      class:suena={musico.compas === c.compas}
      class:dudoso={v && !v.corregido && v.confianza < 0.5}
      class:corregido={v?.corregido}
      style:left="{c.x}px"
      style:width="{c.ancho}px"
      aria-label={t.irACompas(c.compas + 1)}
      title={v?.corregido ? t.corregido : v && v.confianza < 0.5 ? t.dudoso : undefined}
      onclick={() => musico.ir(c.compas)}
      ondblclick={() => oneditar(c.compas)}
      onkeydown={(e) => {
        if (e.key === 'F2') oneditar(c.compas);
      }}
    ></button>
  {/each}
</div>

<style>
  .linea {
    position: relative;
    color: var(--m3c-on-surface);
  }

  .lamina {
    position: absolute;
    inset: 0;
  }

  .compas {
    position: absolute;
    top: 0;
    bottom: 0;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    cursor: pointer;
  }

  .compas::before {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--m3c-primary);
    opacity: 0;
    content: '';
  }

  .compas:hover::before {
    opacity: 0.06;
  }

  .compas.dudoso::before {
    background: var(--m3c-tertiary);
    opacity: 0.12;
  }

  .compas.suena::before {
    background: var(--m3c-primary);
    opacity: 0.16;
  }

  .compas.corregido {
    border-bottom: 2px solid var(--m3c-primary);
  }
</style>
