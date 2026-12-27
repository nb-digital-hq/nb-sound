<!--
  @component
  Cambiar un acorde, aquí o en todos los sitios donde sale igual.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import type { Acorde, CorreccionMusico, Hoja, TipoAcorde } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import DiagramaAcorde from './DiagramaAcorde.svelte';
  import { musico } from './musico.svelte.ts';
  import { conBemoles, iguales, nombreAcorde, nombreNota, TIPOS } from './teoria.ts';

  interface Props {
    hoja: Hoja;
    indice: number;
    oncerrar: () => void;
  }

  let { hoja, indice, oncerrar }: Props = $props();
  const t = textosMusico.acorde;
  const NOTAS = Array.from({ length: 12 }, (_, i) => i);

  let dialogo = $state<HTMLDialogElement>();
  // Lo que había al abrir: si la hoja cambia detrás, no se mueve.
  const { hoja: h, este } = untrack(() => ({ hoja, este: hoja.acordes[indice] }));
  const antes = este?.acorde ?? null;
  let raiz = $state(antes?.raiz ?? h.tonalidad.tonica);
  let tipo = $state<TipoAcorde>(antes?.tipo ?? 'mayor');
  let bajo = $state(antes?.bajo ?? -1);
  let todos = $state(false);

  const bemoles = conBemoles(h.tonalidad);
  const nota = (n: number) => nombreNota(n, bemoles, musico.gustos.notacion);
  const nombre = (a: Acorde) => nombreAcorde(a, bemoles, musico.gustos.notacion);
  const nuevo = $derived<Acorde>({ raiz, tipo, bajo: bajo < 0 || bajo === raiz ? null : bajo });
  const repetidos = antes ? h.acordes.filter((a) => iguales(a.acorde, antes)) : [];

  $effect(() => dialogo?.showModal());

  function guardar(acorde: Acorde | null) {
    const donde = todos ? repetidos : este ? [este] : [];
    void musico.corregir(
      ...donde.map((a): CorreccionMusico => ({
        que: 'acorde',
        inicio: a.inicio,
        fin: a.fin,
        acorde,
        semitonos: musico.semitonos
      }))
    );
    dialogo?.close();
  }

  function volver() {
    if (este) void musico.corregir({ que: 'acordeOido', inicio: este.inicio, fin: este.fin });
    dialogo?.close();
  }
</script>

<dialog bind:this={dialogo} onclose={oncerrar} aria-labelledby="titulo-acorde">
  <h2 id="titulo-acorde">{t.titulo}</h2>
  <div class="arriba">
    <DiagramaAcorde
      acorde={nuevo}
      nombre={nombre(nuevo)}
      instrumento={musico.gustos.instrumento === 'bajo' ? 'guitarra' : musico.gustos.instrumento}
    />
    <strong>{nombre(nuevo)}</strong>
  </div>
  <div class="notas" role="radiogroup" aria-label={t.raiz}>
    {#each NOTAS as n (n)}
      <button
        type="button"
        role="radio"
        class="nota"
        aria-checked={raiz === n}
        onclick={() => (raiz = n)}>{nota(n)}</button
      >
    {/each}
  </div>
  <div class="campos">
    <MenuSelector
      opciones={TIPOS.map((x) => ({ valor: x, etiqueta: t.tipos[x] }))}
      bind:valor={tipo}
      rotulo={t.tipo}
      ariaLabel={t.tipo}
    />
    <MenuSelector
      opciones={[
        { valor: -1, etiqueta: t.mismoBajo },
        ...NOTAS.map((n) => ({ valor: n, etiqueta: nota(n) }))
      ]}
      bind:valor={bajo}
      rotulo={t.bajo}
      ariaLabel={t.bajo}
    />
  </div>
  {#if antes && repetidos.length > 1}
    <label class="todos">
      <input type="checkbox" bind:checked={todos} />
      {t.todos(nombre(antes), repetidos.length)}
    </label>
  {/if}
  <div class="pie">
    <button type="button" class="chip" onclick={() => guardar(null)}>{t.ninguno}</button>
    {#if este?.corregido}
      <button type="button" class="chip" onclick={volver}>{t.oido}</button>
    {/if}
    <span class="hueco"></span>
    <button type="button" class="chip" onclick={() => dialogo?.close()}>{t.cancelar}</button>
    <button type="button" class="chip principal" onclick={() => guardar(nuevo)}>{t.guardar}</button>
  </div>
</dialog>

<style>
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    width: min(32rem, calc(100vw - 2rem));
    padding: var(--ns-espacio-5);
    border: none;
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  .arriba {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-4);
    min-height: 5.5rem;
  }

  .arriba strong {
    color: var(--m3c-primary);
    font-size: var(--ns-texto-xl);
  }

  .notas {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--ns-espacio-1);
  }

  .nota,
  .chip {
    height: 2.25rem;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .chip {
    padding: 0 var(--ns-espacio-4);
  }

  .nota:hover,
  .chip:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nota[aria-checked='true'],
  .chip.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .campos,
  .pie {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .hueco {
    flex: 1 1 auto;
  }

  .todos {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  .todos input {
    accent-color: var(--m3c-primary);
  }
</style>
