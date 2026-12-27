<!--
  @component
  Una fila de colores para elegir uno. Con `suyo`, también el que trae la persona.
-->
<script lang="ts">
  import { textosConcierto } from '#lib/i18n/concierto.ts';

  interface Props {
    nombre: string;
    colores: readonly string[];
    valor: string | null;
    suyo?: boolean;
    onelegir: (color: string | null) => void;
  }

  let { nombre, colores, valor, suyo = false, onelegir }: Props = $props();

  const t = textosConcierto.banda;
</script>

<div class="rasgo">
  <span class="nombre">{nombre}</span>
  <div class="paleta" role="group" aria-label={nombre}>
    {#if suyo}
      <button
        type="button"
        class="suyo"
        class:elegida={valor === null}
        aria-pressed={valor === null}
        onclick={() => onelegir(null)}>{t.suyo}</button
      >
    {/if}
    <!-- El de la foto no está en la lista: se enseña el primero. -->
    {#if valor && !colores.includes(valor)}
      <span class="muestra elegida" style:background-color={valor}></span>
    {/if}
    {#each colores as c, i (c)}
      <button
        type="button"
        class="muestra"
        class:elegida={c === valor}
        aria-pressed={c === valor}
        aria-label={t.color(nombre, i + 1)}
        style:background-color={c}
        onclick={() => onelegir(c)}
      ></button>
    {/each}
  </div>
</div>

<style>
  .rasgo {
    display: grid;
    grid-template-columns: 6.5rem minmax(0, 1fr);
    align-items: center;
    gap: var(--ns-espacio-1) var(--ns-espacio-3);
    font-size: var(--ns-texto-sm);
  }

  .nombre {
    color: var(--m3c-on-surface-variant);
  }

  .paleta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-1);
  }

  .muestra {
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
  }

  button.muestra {
    cursor: pointer;
  }

  .suyo {
    height: 1.5rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font-size: var(--ns-texto-xs);
    cursor: pointer;
  }

  .suyo:hover {
    background: var(--m3c-surface-container-highest);
  }

  .elegida {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }
</style>
