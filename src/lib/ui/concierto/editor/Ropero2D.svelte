<!--
  @component
  Cómo se dibuja a alguien en el concierto en 2D: su cuerpo, su pelo, su cara y su ropa.
-->
<script lang="ts">
  import type { Dibujo } from '#lib/bindings/index.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';

  import { PELOS, PIELES, ROPA } from '../colores';
  import { miniatura } from '../mundo/miniatura';
  import { BAJOS, PRENDAS } from '../mundo/muneco';
  import { PEINADOS } from '../mundo/peinados';
  import Formas from './Formas.svelte';
  import Paleta from './Paleta.svelte';

  interface Props {
    dibujo: Dibujo;
    oncambiar: (cambio: Partial<Dibujo>) => void;
  }

  let { dibujo, oncambiar }: Props = $props();

  const t = textosConcierto.banda;
  const LABIOS = ['#b0303f', '#8a2433', '#d2506a', '#c0705a', '#5a1f3a'] as const;
  const hasta = (n: number) => Array.from({ length: n }, (_, i) => i);

  type DeColor = 'arriba' | 'dentro' | 'abajo' | 'zapatos';
  const TELAS: readonly { de: DeColor; nombre: string }[] = $derived([
    { de: 'arriba', nombre: t.rasgos.colorArriba },
    { de: 'dentro', nombre: t.rasgos.dentro },
    { de: 'abajo', nombre: t.rasgos.colorAbajo },
    { de: 'zapatos', nombre: t.rasgos.zapatos }
  ]);

  /** Con gorro no se distingue un peinado de otro. */
  const destapado = $derived({ ...dibujo, tocado: 0 });

  function entero(l: HTMLCanvasElement, look: Dibujo) {
    miniatura(l, look, 'entero');
    return { update: (otro: Dibujo) => miniatura(l, otro, 'entero') };
  }
</script>

<div class="cuerpos" role="group" aria-label={t.formas.cuerpo}>
  {#each [true, false] as mujer, i (mujer)}
    <button
      type="button"
      class:elegida={dibujo.mujer === mujer}
      aria-pressed={dibujo.mujer === mujer}
      aria-label={t.opcion(t.formas.cuerpo, i + 1)}
      onclick={() => oncambiar({ mujer })}
    >
      <canvas use:entero={{ ...dibujo, mujer }}></canvas>
    </button>
  {/each}
</div>
<Paleta
  nombre={t.rasgos.piel}
  colores={PIELES}
  valor={dibujo.piel}
  onelegir={(c) => c && oncambiar({ piel: c })}
/>
<Formas
  nombre={t.formas.peinado}
  de="peinado"
  opciones={hasta(PEINADOS.length)}
  parte="cabeza"
  dibujo={destapado}
  onelegir={(peinado) => oncambiar({ peinado })}
/>
<Paleta
  nombre={t.rasgos.pelo}
  colores={PELOS}
  valor={dibujo.pelo}
  onelegir={(c) => c && oncambiar({ pelo: c })}
/>
<Formas
  nombre={t.formas.barba}
  de="barba"
  opciones={hasta(5)}
  parte="cabeza"
  {dibujo}
  onelegir={(barba) => oncambiar({ barba })}
/>
<Paleta
  nombre={t.rasgos.labios}
  colores={LABIOS}
  valor={dibujo.labios}
  suyo
  onelegir={(labios) => oncambiar({ labios })}
/>
<Formas
  nombre={t.formas.gafas}
  de="gafas"
  opciones={hasta(3)}
  parte="cabeza"
  {dibujo}
  onelegir={(gafas) => oncambiar({ gafas })}
/>
<Formas
  nombre={t.formas.tocado}
  de="tocado"
  opciones={hasta(6)}
  parte="cabeza"
  {dibujo}
  onelegir={(tocado) => oncambiar({ tocado })}
/>
{#if dibujo.tocado > 0}
  <Paleta
    nombre={t.rasgos.colorTocado}
    colores={ROPA}
    valor={dibujo.colorTocado}
    onelegir={(c) => c && oncambiar({ colorTocado: c })}
  />
{/if}
<Formas
  nombre={t.formas.prenda}
  de="prenda"
  opciones={hasta(PRENDAS.length)}
  parte="torso"
  {dibujo}
  onelegir={(prenda) => oncambiar({ prenda })}
/>
<Formas
  nombre={t.formas.bajo}
  de="bajo"
  opciones={hasta(BAJOS.length)}
  parte="piernas"
  {dibujo}
  onelegir={(bajo) => oncambiar({ bajo })}
/>
{#each TELAS as { de, nombre } (de)}
  <Paleta
    {nombre}
    colores={ROPA}
    valor={dibujo[de]}
    onelegir={(c) => c && oncambiar({ [de]: c })}
  />
{/each}
{#each ['aretes', 'cadena'] as const as de (de)}
  <label class="interruptor">
    <span>{t[de]}</span>
    <input
      type="checkbox"
      role="switch"
      checked={dibujo[de]}
      onchange={(e) => oncambiar({ [de]: e.currentTarget.checked })}
    />
  </label>
{/each}

<style>
  .cuerpos {
    display: flex;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-1);
  }

  button {
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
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

  .interruptor {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }
</style>
