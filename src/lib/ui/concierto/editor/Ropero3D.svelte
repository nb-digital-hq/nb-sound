<!--
  @component
  Quién es alguien en el concierto en 3D, de la galería, y con qué colores.
-->
<script lang="ts">
  import type { MusicoEscena } from '#lib/bindings/index.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';

  import { PELOS, PIELES, ROPA } from '../colores';
  import { GENTE, rasgosDe } from '../gente';
  import retratos from '../recursos/retratos.webp?url';
  import Paleta from './Paleta.svelte';

  interface Props {
    musico: MusicoEscena;
    oncambiar: (cambio: Partial<MusicoEscena>) => void;
  }

  let { musico, oncambiar }: Props = $props();

  const t = textosConcierto.banda;
  type DeColor = 'piel' | 'pelo' | 'colorArriba' | 'colorAbajo';
  const COLORES: readonly { de: DeColor; entre: readonly string[] }[] = [
    { de: 'piel', entre: PIELES },
    { de: 'pelo', entre: PELOS },
    { de: 'colorArriba', entre: ROPA },
    { de: 'colorAbajo', entre: ROPA }
  ];
  /** Cómo está puesta la hoja de retratos, en el orden de la galería. */
  const HOJA = { columnas: 10, filas: 4 } as const;
  const enHoja = (i: number) =>
    `${((i % HOJA.columnas) / (HOJA.columnas - 1)) * 100}% ${(Math.floor(i / HOJA.columnas) / (HOJA.filas - 1)) * 100}%`;

  const suyos = $derived(rasgosDe(musico.persona));

  /** Otra persona llega con su propio aspecto: los tintes de la anterior no le van. */
  function poner(persona: string) {
    if (musico.persona === persona) return;
    oncambiar({
      persona,
      piel: null,
      pelo: null,
      colorArriba: null,
      colorAbajo: null,
      gafas: 0
    });
  }
</script>

<div class="galeria" role="group" aria-label={t.quien}>
  {#each GENTE as p, i (p.id)}
    <button
      type="button"
      class="retrato"
      class:elegida={p.id === musico.persona}
      aria-pressed={p.id === musico.persona}
      aria-label={t.persona(i + 1)}
      style:background-image={`url(${retratos})`}
      style:background-position={enHoja(i)}
      onclick={() => poner(p.id)}
    ></button>
  {/each}
</div>
{#each COLORES as { de, entre } (de)}
  {#if de !== 'pelo' || !suyos.cubre}
    <Paleta
      nombre={t.rasgos[de]}
      colores={entre}
      valor={musico[de]}
      suyo
      onelegir={(c) => oncambiar({ [de]: c })}
    />
  {/if}
{/each}
{#if !suyos.gafas}
  <label class="interruptor">
    <span>{t.rasgos.gafas}</span>
    <input
      type="checkbox"
      role="switch"
      checked={musico.gafas > 0}
      onchange={(e) => oncambiar({ gafas: e.currentTarget.checked ? 1 : 0 })}
    />
  </label>
{/if}

<style>
  .galeria {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(3.4rem, 1fr));
    gap: var(--ns-espacio-2);
    flex: none;
    max-height: 15rem;
    padding: var(--ns-espacio-1);
    overflow-y: auto;
  }

  .retrato {
    aspect-ratio: 4 / 5;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background-color: var(--m3c-surface-container-highest);
    background-size: 1000% 400%;
    cursor: pointer;
  }

  .retrato:hover {
    border-color: var(--m3c-primary);
  }

  .retrato.elegida {
    border-color: var(--m3c-primary);
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }

  .interruptor {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }
</style>
