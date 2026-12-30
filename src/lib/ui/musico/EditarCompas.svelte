<!--
  @component
  Corregir un compás de una parte: una rejilla de notas por pasos.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import type { Evento, Hoja } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import Icon from '#lib/ui/Icon.svelte';

  import { alargar, alternar, PULSO, rango, suenaEn } from './compas.ts';
  import { musico } from './musico.svelte.ts';
  import { conBemoles, nombreNota } from './teoria.ts';

  interface Props {
    hoja: Hoja;
    indice: number;
    oncerrar: () => void;
  }

  let { hoja, indice, oncerrar }: Props = $props();
  const t = textosMusico.compas;
  const GOLPES = $derived([
    { midi: 42, nombre: t.golpes.platillo },
    { midi: 38, nombre: t.golpes.caja },
    { midi: 36, nombre: t.golpes.bombo }
  ]);
  const CENTRO = { voz: 65, armonia: 60, bajo: 40, bateria: 38 };

  let dialogo = $state<HTMLDialogElement>();
  // Lo que había al abrir: si la hoja cambia detrás, no se mueve.
  const inicial = untrack(() => {
    const c = musico.compases?.[indice];
    return {
      parte: musico.parte,
      semitonos: musico.semitonos,
      porCompas: hoja.metrica.porCompas,
      bemoles: conBemoles(hoja.tonalidad),
      corregido: c?.corregido ?? false,
      eventos: $state.snapshot(c?.eventos ?? []) as Evento[]
    };
  });
  const total = inicial.porCompas * PULSO;
  const bateria = inicial.parte === 'bateria';
  let eventos = $state.raw<Evento[]>(inicial.eventos);
  let ternario = $state(inicial.eventos.some((e) => e.paso % 3 !== 0));
  let elegido = $state<number | null>(null);

  const paso = $derived(ternario ? 4 : 3);
  const pasos = $derived(Array.from({ length: total / paso }, (_, i) => i * paso));
  const notas = (() => {
    if (bateria) return GOLPES;
    const { bajo, alto } = rango(inicial.eventos, CENTRO[inicial.parte]);
    return Array.from({ length: alto - bajo + 1 }, (_, i) => {
      const midi = alto - i;
      const nombre = nombreNota(midi, inicial.bemoles, musico.gustos.notacion);
      return { midi, nombre: `${nombre}${Math.floor(midi / 12) - 1}` };
    });
  })();
  /** El ataque que ocupa cada paso. */
  const suena = $derived(pasos.map((p) => suenaEn(eventos, p)));

  $effect(() => dialogo?.showModal());

  function tocar(p: number, midi: number) {
    const e = eventos[suenaEn(eventos, p)];
    // Dentro de una nota larga se la elige, no se parte.
    if (e && e.paso !== p && e.tonos.includes(midi)) {
      elegido = eventos.indexOf(e);
      return;
    }
    eventos = alternar(eventos, p, midi, bateria ? paso : PULSO, total);
    const i = eventos.findIndex((x) => x.paso === p);
    elegido = i < 0 ? null : i;
  }

  function largo(cambio: number) {
    if (elegido !== null) eventos = alargar(eventos, elegido, cambio, total);
  }

  function moverse(ev: KeyboardEvent, fila: number, columna: number) {
    const [f, c] =
      { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] }[ev.key] ?? [];
    if (f === undefined || c === undefined) return;
    ev.preventDefault();
    dialogo?.querySelector<HTMLButtonElement>(`[data-celda="${fila + f}-${columna + c}"]`)?.focus();
  }

  function guardar() {
    void musico.corregir({
      que: 'compas',
      parte: inicial.parte,
      compas: indice,
      eventos,
      semitonos: inicial.semitonos
    });
    dialogo?.close();
  }

  function volver() {
    void musico.corregir({ que: 'compasOido', parte: inicial.parte, compas: indice });
    dialogo?.close();
  }
</script>

<dialog bind:this={dialogo} onclose={oncerrar} aria-labelledby="titulo-compas">
  <h2 id="titulo-compas">{t.titulo(indice + 1)}</h2>
  <p>{t.ayuda}</p>
  <div class="barra">
    <button
      type="button"
      class="chip"
      aria-pressed={ternario}
      onclick={() => (ternario = !ternario)}>{t.ternario}</button
    >
    <button
      type="button"
      class="icono"
      aria-label={t.masCorta}
      title={t.masCorta}
      disabled={elegido === null}
      onclick={() => largo(-paso)}><Icon nombre="izquierda" tamano={18} /></button
    >
    <button
      type="button"
      class="icono"
      aria-label={t.masLarga}
      title={t.masLarga}
      disabled={elegido === null}
      onclick={() => largo(paso)}><Icon nombre="derecha" tamano={18} /></button
    >
    <button
      type="button"
      class="chip"
      disabled={eventos.length === 0}
      onclick={() => {
        eventos = [];
        elegido = null;
      }}>{t.vaciar}</button
    >
  </div>
  <div class="rejilla" role="grid" aria-labelledby="titulo-compas">
    {#each notas as n, f (n.midi)}
      <div class="fila" role="row">
        <span class="nombre" role="rowheader">{n.nombre}</span>
        {#each pasos as p, c (p)}
          {@const e = suena[c] ?? -1}
          {@const si = eventos[e]?.tonos.includes(n.midi) ?? false}
          <span role="gridcell" class="celda" class:pulso={p % PULSO === 0}>
            <button
              type="button"
              data-celda="{f}-{c}"
              tabindex={f === 0 && c === 0 ? 0 : -1}
              class:si
              class:ataque={si && eventos[e]?.paso === p}
              class:elegido={si && e === elegido}
              aria-pressed={si}
              aria-label={t.casilla(n.nombre, Math.floor(p / PULSO) + 1)}
              onclick={() => tocar(p, n.midi)}
              onkeydown={(ev) => moverse(ev, f, c)}
            ></button>
          </span>
        {/each}
      </div>
    {/each}
  </div>
  <div class="pie">
    {#if inicial.corregido}
      <button type="button" class="chip" onclick={volver}>{textosMusico.acorde.oido}</button>
    {/if}
    <span class="hueco"></span>
    <button type="button" class="chip" onclick={() => dialogo?.close()}>
      {textosMusico.acorde.cancelar}
    </button>
    <button type="button" class="chip principal" onclick={guardar}>
      {textosMusico.acorde.guardar}
    </button>
  </div>
</dialog>

<style>
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    width: min(48rem, calc(100vw - 2rem));
    max-height: calc(100vh - 4rem);
    padding: var(--ns-espacio-5);
    border: none;
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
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
    font-size: var(--ns-texto-sm);
  }

  .barra,
  .pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .hueco {
    flex: 1 1 auto;
  }

  .rejilla {
    min-height: 0;
    overflow: auto;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container);
  }

  .fila {
    display: flex;
    border-bottom: 1px solid var(--m3c-outline-variant);
  }

  .nombre {
    position: sticky;
    left: 0;
    z-index: 1;
    flex: 0 0 4.5rem;
    padding: 0 var(--ns-espacio-2);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    line-height: 1.5rem;
  }

  .celda {
    flex: 1 1 0;
    min-width: 1.5rem;
    height: 1.5rem;
    border-left: 1px solid transparent;
  }

  .celda.pulso {
    border-left-color: var(--m3c-outline-variant);
  }

  .celda button {
    display: block;
    width: 100%;
    height: 100%;
    padding: 0;
    border: none;
    background: transparent;
    cursor: pointer;
  }

  .celda button:hover {
    background: var(--m3c-surface-container-highest);
  }

  .celda button.si {
    background: var(--m3c-primary);
  }

  .celda button.ataque {
    border-left: 3px solid var(--m3c-on-primary-container);
  }

  .celda button.elegido {
    background: var(--m3c-tertiary);
  }

  .celda button:focus-visible {
    outline-offset: -2px;
  }

  .chip,
  .icono {
    display: inline-grid;
    place-items: center;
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

  .icono {
    width: 2.25rem;
  }

  .chip:hover:not(:disabled),
  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .chip[aria-pressed='true'],
  .chip.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  /* Relleno también al pasar por encima: si no, el texto deja de leerse. */
  .chip.principal:hover:not(:disabled) {
    background: var(--m3c-primary);
    filter: brightness(1.06);
  }

  :disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
