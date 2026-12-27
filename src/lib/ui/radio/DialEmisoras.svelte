<!--
  @component
  El dial de emisoras: una barra horizontal con el emblema de cada emisora, la
  sintonizada en el centro y más grande. Se recorre con las flechas o la rueda
  y se sintoniza con Intro o al pulsar. Cada emisora tiene su forma y su color
  (salen de su clave: siempre los mismos).
-->
<script lang="ts">
  import type { Emisora } from '#lib/core/ipc/radio.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { colorDe, trazado } from './formas.ts';

  interface Props {
    emisoras: Emisora[];
    sintonizada: number | null;
    onsintonizar: (e: Emisora) => void;
  }

  const { emisoras, sintonizada, onsintonizar }: Props = $props();
  const t = textosRadio.emisoras;

  let foco = $state(0);
  let pista: HTMLElement | undefined = $state();

  $effect(() => {
    const i = emisoras.findIndex((e) => e.id === sintonizada);
    if (i >= 0) foco = i;
  });

  $effect(() => {
    // Solo se desplaza el dial, en horizontal: `scrollIntoView` movía también la
    // vista entera hacia arriba al sintonizar una emisora de la lista.
    const nodo = pista?.children[foco] as HTMLElement | undefined;
    if (!pista || !nodo) return;
    const izquierda = nodo.offsetLeft - (pista.clientWidth - nodo.offsetWidth) / 2;
    pista.scrollTo({ left: izquierda, behavior: 'smooth' });
  });

  function mover(paso: number) {
    if (emisoras.length === 0) return;
    foco = (foco + paso + emisoras.length) % emisoras.length;
  }

  function tecla(ev: KeyboardEvent) {
    if (ev.key === 'ArrowRight') {
      mover(1);
      ev.preventDefault();
    } else if (ev.key === 'ArrowLeft') {
      mover(-1);
      ev.preventDefault();
    } else if (ev.key === 'Enter' || ev.key === ' ') {
      const e = emisoras[foco];
      if (e) onsintonizar(e);
      ev.preventDefault();
    }
  }

  function rueda(ev: WheelEvent) {
    if (Math.abs(ev.deltaY) < 4 && Math.abs(ev.deltaX) < 4) return;
    mover((ev.deltaY || ev.deltaX) > 0 ? 1 : -1);
    ev.preventDefault();
  }
</script>

<div class="dial">
  <button
    type="button"
    class="flecha"
    aria-label={t.anterior}
    title={t.anterior}
    onclick={() => mover(-1)}
  >
    <Icon nombre="izquierda" tamano={20} />
  </button>
  <div
    class="pista"
    role="listbox"
    tabindex="0"
    aria-label={t.barra}
    aria-activedescendant={emisoras[foco]?.id === undefined
      ? undefined
      : `emisora-${emisoras[foco]?.id}`}
    bind:this={pista}
    onkeydown={tecla}
    onwheel={rueda}
  >
    {#each emisoras as e, i (e.id)}
      <button
        type="button"
        role="option"
        id={`emisora-${e.id}`}
        tabindex="-1"
        aria-selected={i === foco}
        class="emblema"
        class:foco={i === foco}
        class:sonando={e.id === sintonizada}
        style:--color={colorDe(e.tono)}
        onclick={() => {
          foco = i;
          onsintonizar(e);
        }}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={trazado(e.forma)} /></svg>
        <span class="dial-num">{e.dial.toFixed(1)}</span>
        <span class="nombre">{e.nombre}</span>
      </button>
    {/each}
  </div>
  <button
    type="button"
    class="flecha"
    aria-label={t.siguiente}
    title={t.siguiente}
    onclick={() => mover(1)}
  >
    <Icon nombre="derecha" tamano={20} />
  </button>
</div>

<style>
  .dial {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-3) 0;
    border-radius: var(--ns-radio-xl);
    background: linear-gradient(
      180deg,
      var(--m3c-surface-container-high),
      var(--m3c-surface-container)
    );
    border: 1px solid var(--m3c-outline-variant);
  }

  .pista {
    position: relative;
    flex: 1;
    display: flex;
    gap: var(--ns-espacio-4);
    overflow-x: auto;
    scroll-snap-type: x mandatory;
    padding: var(--ns-espacio-3) 30%;
    scrollbar-width: none;
    outline-offset: -2px;
  }

  .pista::-webkit-scrollbar {
    display: none;
  }

  .emblema {
    scroll-snap-align: center;
    flex: none;
    width: 7.5rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-1);
    border: none;
    background: none;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    cursor: pointer;
    opacity: 0.6;
    transition:
      opacity var(--ns-duracion-media) var(--ns-curva),
      scale var(--ns-duracion-media) var(--ns-curva);
  }

  .emblema.foco {
    opacity: 1;
    scale: 1.18;
    color: var(--m3c-on-surface);
  }

  .emblema svg {
    width: 3.5rem;
    height: 3.5rem;
    fill: var(--color);
    stroke: var(--m3c-surface);
    stroke-width: 1;
  }

  .emblema.sonando svg {
    stroke: var(--m3c-primary);
    stroke-width: 1.6;
  }

  .dial-num {
    font-size: var(--ns-texto-xs);
    font-weight: 800;
    letter-spacing: 0.06em;
    font-variant-numeric: tabular-nums;
  }

  .nombre {
    font-size: var(--ns-texto-sm);
    font-weight: 700;
    text-align: center;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .flecha {
    border: none;
    background: none;
    color: var(--m3c-on-surface);
    padding: var(--ns-espacio-2);
    border-radius: var(--ns-radio-pleno);
    cursor: pointer;
  }
</style>
