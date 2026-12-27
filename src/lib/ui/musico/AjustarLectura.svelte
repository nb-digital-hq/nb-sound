<!--
  @component
  Lo que se corrige de la canción entera: el compás, cómo se cuenta y la tonalidad.
-->
<script lang="ts">
  import type { Hoja, LecturaTempo, Metrica } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { musico } from './musico.svelte.ts';
  import { conBemoles, nombreNota, type Notacion } from './teoria.ts';

  interface Props {
    hoja: Hoja;
    oncerrar: () => void;
  }

  let { hoja, oncerrar }: Props = $props();
  const t = textosMusico.ajustar;
  const TEMPOS: readonly LecturaTempo[] = ['normal', 'doble', 'mitad', 'dosTercios'];
  const NOTACIONES: readonly Notacion[] = ['letras', 'silabas'];

  let dialogo = $state<HTMLDialogElement>();
  let seguro = $state(false);

  $effect(() => dialogo?.showModal());

  const m = $derived(hoja.metrica);
  const distinta = $derived(JSON.stringify(m) !== JSON.stringify(hoja.metricaOida));

  function metrica(cambio: Partial<Metrica>) {
    const nueva = { ...m, ...cambio };
    void musico.corregir({
      que: 'metrica',
      metrica: { ...nueva, corrido: nueva.corrido % nueva.porCompas }
    });
  }

  const tonalidades = $derived(
    [false, true].flatMap((menor) =>
      Array.from({ length: 12 }, (_, tonica) => {
        const bemoles = conBemoles({ tonica, menor });
        const n = nombreNota(tonica, bemoles, musico.gustos.notacion);
        return { valor: tonica + (menor ? 12 : 0), etiqueta: menor ? t.menor(n) : t.mayor(n) };
      })
    )
  );
</script>

<dialog bind:this={dialogo} onclose={oncerrar} aria-labelledby="titulo-ajustar">
  <h2 id="titulo-ajustar">{t.titulo}</h2>
  <p>{hoja.pulsoClaro ? t.ayuda : t.pulsoDudoso}</p>

  <div class="fila">
    <span>{t.pulsos}</span>
    <div class="grupo" role="radiogroup" aria-label={t.pulsos}>
      {#each [2, 3, 4, 5, 6, 7] as n (n)}
        <button
          type="button"
          role="radio"
          class="chip"
          aria-checked={m.porCompas === n}
          onclick={() => metrica({ porCompas: n })}>{n}</button
        >
      {/each}
    </div>
  </div>
  <div class="fila">
    <span>{t.primero}</span>
    <div class="grupo">
      <button
        type="button"
        class="chip"
        onclick={() => metrica({ corrido: (m.corrido + m.porCompas - 1) % m.porCompas })}
        >{t.antes}</button
      >
      <button
        type="button"
        class="chip"
        onclick={() => metrica({ corrido: (m.corrido + 1) % m.porCompas })}>{t.despues}</button
      >
    </div>
  </div>
  <div class="fila">
    <span>{t.tempo}</span>
    <MenuSelector
      opciones={TEMPOS.map((x) => ({ valor: x, etiqueta: t.tempos[x] }))}
      valor={m.tempo}
      controlado
      ariaLabel={t.tempo}
      onchange={(tempo) => metrica({ tempo })}
    />
  </div>
  <div class="fila">
    <span>{t.tonalidad}</span>
    <MenuSelector
      opciones={tonalidades}
      valor={hoja.tonalidad.tonica + (hoja.tonalidad.menor ? 12 : 0)}
      controlado
      ariaLabel={t.tonalidad}
      onchange={(v) =>
        void musico.corregir({
          que: 'tonalidad',
          tonalidad: { tonica: v % 12, menor: v >= 12 },
          semitonos: musico.semitonos
        })}
    />
  </div>
  <div class="fila">
    <span>{t.notacion}</span>
    <div class="grupo" role="radiogroup" aria-label={t.notacion}>
      {#each NOTACIONES as n (n)}
        <button
          type="button"
          role="radio"
          class="chip"
          aria-checked={musico.gustos.notacion === n}
          onclick={() => musico.gustar({ notacion: n })}>{t[n]}</button
        >
      {/each}
    </div>
  </div>

  {#if seguro}
    <p role="alert">{t.borrarSeguro}</p>
  {/if}
  <div class="pie">
    {#if seguro}
      <button type="button" class="chip" onclick={() => (seguro = false)}>{t.no}</button>
      <button
        type="button"
        class="chip peligro"
        onclick={() => {
          seguro = false;
          void musico.corregir({ que: 'todo' });
        }}>{t.si}</button
      >
    {:else}
      {#if distinta}
        <button
          type="button"
          class="chip"
          onclick={() => void musico.corregir({ que: 'metrica', metrica: null })}>{t.oida}</button
        >
      {/if}
      {#if hoja.corregida}
        <button type="button" class="chip" onclick={() => (seguro = true)}>{t.borrar}</button>
      {/if}
      <span class="hueco"></span>
      <button type="button" class="chip principal" onclick={() => dialogo?.close()}>
        {t.cerrar}
      </button>
    {/if}
  </div>
</dialog>

<style>
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    width: min(36rem, calc(100vw - 2rem));
    padding: var(--ns-espacio-5);
    border: none;
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font-size: var(--ns-texto-sm);
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  p {
    color: var(--m3c-on-surface-variant);
  }

  .fila,
  .grupo,
  .pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .fila {
    justify-content: space-between;
  }

  .hueco {
    flex: 1 1 auto;
  }

  .chip {
    min-width: 2.25rem;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .chip:hover {
    background: var(--m3c-surface-container-highest);
  }

  .chip[aria-checked='true'],
  .chip.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .chip.peligro {
    border-color: var(--m3c-error);
    background: var(--m3c-error);
    color: var(--m3c-on-error);
  }
</style>
