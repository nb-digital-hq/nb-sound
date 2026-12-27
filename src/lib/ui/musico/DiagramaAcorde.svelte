<!--
  @component
  Cómo se pone un acorde: los trastes en guitarra y ukelele, las teclas en el piano.
-->
<script lang="ts">
  import type { Acorde } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';

  import { type Instrumento, postura, teclas } from './teoria.ts';

  interface Props {
    acorde: Acorde;
    nombre: string;
    instrumento: Instrumento;
  }

  let { acorde, nombre, instrumento }: Props = $props();

  const TRASTES = 4;
  const [ANCHO, ALTO, X0, Y0] = [72, 84, 12, 14];
  const PASO_Y = 16;
  const BLANCAS = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23];
  const NEGRAS = [1, 3, 6, 8, 10, 13, 15, 18, 20, 22];

  const p = $derived(
    instrumento === 'guitarra' || instrumento === 'ukelele' ? postura(acorde, instrumento) : null
  );
  const paso = $derived(p ? (ANCHO - X0 - 8) / (p.trastes.length - 1) : 0);
  const pulsadas = $derived(new Set(teclas(acorde)));
  const x = (i: number) => X0 + i * paso;
  const y = (traste: number) => Y0 + (traste - (p?.desde ?? 1) + 0.5) * PASO_Y;
</script>

{#if p}
  <svg
    viewBox="0 0 {ANCHO} {ALTO}"
    width={ANCHO}
    height={ALTO}
    role="img"
    aria-label={textosMusico.posturaDe(nombre)}
  >
    {#each Array.from({ length: TRASTES + 1 }, (_, i) => i) as i (i)}
      <line
        x1={X0}
        x2={x(p.trastes.length - 1)}
        y1={Y0 + i * PASO_Y}
        y2={Y0 + i * PASO_Y}
        class:cejuela={i === 0 && p.desde === 1}
      />
    {/each}
    {#each p.trastes as t, i (i)}
      <line x1={x(i)} x2={x(i)} y1={Y0} y2={Y0 + TRASTES * PASO_Y} />
      {#if t === null}
        <path d="M{x(i) - 3} 4l6 6m0-6l-6 6" />
      {:else if t === 0}
        <circle class="aire" cx={x(i)} cy="7" r="3" />
      {/if}
    {/each}
    {#if p.desde > 1}
      <text x={X0 - 4} y={y(p.desde) + 3} text-anchor="end">{p.desde}</text>
    {/if}
    {#if p.cejilla}
      <rect
        x={x(p.cejilla.de) - 5}
        y={y(p.cejilla.traste) - 5}
        width={x(p.cejilla.a) - x(p.cejilla.de) + 10}
        height="10"
        rx="5"
      />
    {/if}
    {#each p.trastes as t, i (i)}
      {#if t}<circle cx={x(i)} cy={y(t)} r="5" />{/if}
    {/each}
  </svg>
{:else}
  <svg
    viewBox="0 0 112 56"
    width="112"
    height="56"
    role="img"
    aria-label={textosMusico.posturaDe(nombre)}
  >
    {#each BLANCAS as n, i (n)}
      <rect class="blanca" class:si={pulsadas.has(n)} x={i * 8} y="0.5" width="8" height="55" />
    {/each}
    {#each NEGRAS as n (n)}
      <rect
        class="negra"
        class:si={pulsadas.has(n)}
        x={BLANCAS.findIndex((b) => b === n + 1) * 8 - 2.5}
        y="0.5"
        width="5"
        height="33"
      />
    {/each}
  </svg>
{/if}

<style>
  svg {
    display: block;
    fill: var(--m3c-primary);
  }

  line,
  path {
    fill: none;
    stroke: var(--m3c-on-surface-variant);
  }

  .cejuela {
    stroke-width: 3;
  }

  .aire {
    fill: none;
    stroke: var(--m3c-on-surface-variant);
  }

  text {
    fill: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .blanca,
  .negra {
    stroke: var(--m3c-outline);
  }

  .blanca {
    fill: var(--m3c-surface-container-lowest);
  }

  .negra {
    fill: var(--m3c-on-surface-variant);
  }

  .si {
    fill: var(--m3c-primary);
  }
</style>
