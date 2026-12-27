<!--
  @component
  Una fila de miniaturas para elegir una forma, dibujadas sobre la misma persona que
  se está vistiendo: un peinado, una barba, una prenda.
-->
<script lang="ts">
  import type { Dibujo } from '#lib/bindings/index.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';

  import { miniatura, type Parte } from '../mundo/miniatura';

  type Forma = 'peinado' | 'barba' | 'gafas' | 'tocado' | 'prenda' | 'bajo';
  interface Props {
    nombre: string;
    de: Forma;
    opciones: readonly number[];
    parte: Parte;
    dibujo: Dibujo;
    onelegir: (n: number) => void;
  }

  let { nombre, de, opciones, parte, dibujo, onelegir }: Props = $props();

  const t = textosConcierto.banda;

  /** Lo pinta al aparecer y cada vez que cambia algo de quien lo lleva. */
  function retrato(l: HTMLCanvasElement, look: Dibujo) {
    miniatura(l, look, parte);
    return { update: (otro: Dibujo) => miniatura(l, otro, parte) };
  }
</script>

<div class="bloque">
  <span class="nombre">{nombre}</span>
  <div class="formas" role="group" aria-label={nombre}>
    {#each opciones as n, i (n)}
      <button
        type="button"
        class:elegida={dibujo[de] === n}
        aria-pressed={dibujo[de] === n}
        aria-label={t.opcion(nombre, i + 1)}
        onclick={() => onelegir(n)}
      >
        <canvas use:retrato={{ ...dibujo, [de]: n }}></canvas>
      </button>
    {/each}
  </div>
</div>

<style>
  .bloque {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
  }

  .nombre {
    color: var(--m3c-on-surface-variant);
  }

  .formas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-1);
  }

  button {
    display: grid;
    place-items: center;
    padding: var(--ns-espacio-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-highest);
    cursor: pointer;
  }

  button:hover {
    border-color: var(--m3c-primary);
  }

  .elegida {
    border-color: var(--m3c-primary);
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }

  canvas {
    display: block;
    image-rendering: pixelated;
  }
</style>
