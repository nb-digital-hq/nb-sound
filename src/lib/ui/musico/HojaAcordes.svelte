<!--
  @component
  Los acordes sobre la letra, o por compases. Un clic en la línea lleva la música
  ahí; un clic en el acorde lo corrige.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import type { Hoja } from '#lib/core/ipc/musico.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';

  import DiagramaAcorde from './DiagramaAcorde.svelte';
  import EditarAcorde from './EditarAcorde.svelte';
  import { rejilla, renglones, versos } from './hoja.ts';
  import { musico } from './musico.svelte.ts';
  import { conBemoles, nombreAcorde, subir } from './teoria.ts';

  interface Props {
    hoja: Hoja;
  }

  let { hoja }: Props = $props();
  const t = textosMusico;

  const cantada = $derived(versos(musico.letra, musico.preparada, hoja.duracion));
  const porCompases = $derived(musico.gustos.porCompases || cantada.length === 0);
  const filas = $derived(porCompases ? [] : renglones(hoja, cantada));
  const compases = $derived(porCompases ? rejilla(hoja) : []);
  const bemoles = $derived(conBemoles(hoja.tonalidad));
  const conCapo = $derived(musico.gustos.instrumento !== 'piano' ? musico.capo : 0);
  /** Los nombres tal como se ponen, con la cejilla descontada. */
  const nombres = $derived(
    hoja.acordes.map((a) =>
      a.acorde
        ? nombreAcorde(subir(a.acorde, -conCapo), bemoles, musico.gustos.notacion)
        : t.sinAcorde
    )
  );
  const usados = $derived.by(() => {
    const v: { nombre: string; indice: number }[] = [];
    hoja.acordes.forEach((a, indice) => {
      const nombre = nombres[indice] ?? '';
      if (a.acorde && !v.some((u) => u.nombre === nombre)) v.push({ nombre, indice });
    });
    return v;
  });
  const instrumento = $derived(
    musico.gustos.instrumento === 'bajo' ? 'guitarra' : musico.gustos.instrumento
  );

  let editando = $state<number | null>(null);
  let raiz = $state<HTMLElement | null>(null);

  const fila = $derived(
    porCompases ? musico.compas : filas.findLastIndex((f) => f.inicio <= musico.posicion + 0.05)
  );

  // La línea que suena se queda a la vista, si se quiere.
  $effect(() => {
    const i = fila;
    if (!musico.gustos.seguir || !untrack(() => musico.sonando)) return;
    raiz
      ?.querySelector(`[data-fila="${i}"]`)
      ?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  });
</script>

{#snippet acorde(i: number)}
  {@const a = hoja.acordes[i]}
  <button
    type="button"
    class="acorde"
    class:suena={musico.acorde === i}
    class:dudoso={a && !a.corregido && a.confianza < 0.5}
    class:corregido={a?.corregido}
    title={a?.corregido ? t.corregido : a && a.confianza < 0.5 ? t.dudoso : undefined}
    aria-label={t.corregirAcorde(nombres[i] ?? '')}
    onclick={() => (editando = i)}
  >
    {nombres[i]}
  </button>
{/snippet}

<div class="usados" role="list" aria-label={t.acordesUsados}>
  {#each usados as u (u.nombre)}
    {@const a = hoja.acordes[u.indice]?.acorde}
    {#if a}
      <figure role="listitem" class:suena={nombres[musico.acorde] === u.nombre}>
        <figcaption>{u.nombre}</figcaption>
        <DiagramaAcorde acorde={subir(a, -conCapo)} nombre={u.nombre} {instrumento} />
      </figure>
    {/if}
  {/each}
</div>

<div class="hoja papel" data-papel={musico.gustos.papel} bind:this={raiz}>
  {#if porCompases}
    {#if cantada.length === 0}<p>{t.sinLetra}</p>{/if}
    <ol class="compases">
      {#each compases as c, n (n)}
        <li data-fila={n} class:suena={musico.compas === n}>
          <button
            type="button"
            class="numero"
            aria-label={t.irACompas(n + 1)}
            onclick={() => musico.ir(n)}>{n + 1}</button
          >
          <div class="pulsos" style:--pulsos={c.pulsos.length}>
            {#each c.pulsos as a, i (i)}
              <span>
                {#if a !== null && (i === 0 || c.pulsos[i - 1] !== a)}
                  {@render acorde(a)}
                {/if}
              </span>
            {/each}
          </div>
        </li>
      {/each}
    </ol>
  {:else}
    {#each filas as f, n (n)}
      {#if f.seccion}<h3>{t.seccion[f.seccion] ?? f.seccion}</h3>{/if}
      <div class="fila" class:actual={fila === n} class:suelta={!f.cantado} data-fila={n}>
        {#each f.trozos as z, i (i)}
          <span class="trozo">
            <span class="arriba"
              >{#if z.acorde !== null}{@render acorde(z.acorde)}{/if}</span
            >
            {#if f.cantado}
              <button type="button" class="letra" onclick={() => musico.buscar(f.inicio)}
                >{z.texto || ' '}</button
              >
            {/if}
          </span>
        {/each}
      </div>
    {/each}
  {/if}
</div>

{#if editando !== null}
  <EditarAcorde {hoja} indice={editando} oncerrar={() => (editando = null)} />
{/if}

<style>
  p,
  h3,
  figure,
  ol {
    margin: 0;
    padding: 0;
  }

  p {
    margin-bottom: var(--ns-espacio-3);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  h3 {
    margin: var(--ns-espacio-4) 0 var(--ns-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 700;
  }

  .usados {
    display: flex;
    gap: var(--ns-espacio-2);
    padding-bottom: var(--ns-espacio-2);
    overflow-x: auto;
  }

  figure {
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    align-items: center;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: 1px solid transparent;
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  figure.suena {
    border-color: var(--m3c-primary);
  }

  figcaption {
    font-size: var(--ns-texto-sm);
    font-weight: 700;
  }

  .hoja {
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .fila {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    margin: 0 calc(var(--ns-espacio-2) * -1);
    padding: var(--ns-espacio-1) var(--ns-espacio-2);
    border-radius: var(--ns-radio-sm);
  }

  .fila.actual {
    background: var(--m3c-surface-container-highest);
  }

  .suelta {
    gap: var(--ns-espacio-3);
  }

  .trozo {
    display: inline-flex;
    flex-direction: column;
    align-items: flex-start;
  }

  .arriba {
    min-height: 1.75rem;
  }

  .letra {
    padding: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-md);
    text-align: left;
    white-space: pre-wrap;
    cursor: pointer;
  }

  .acorde {
    padding: 0 var(--ns-espacio-1) 0 0;
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--ns-texto-md);
    font-weight: 700;
    white-space: nowrap;
    cursor: pointer;
  }

  .acorde:hover {
    text-decoration: underline;
  }

  .acorde.dudoso {
    opacity: 0.7;
    text-decoration: underline dotted;
  }

  .acorde.corregido {
    text-decoration: underline;
  }

  .acorde.suena {
    background: var(--m3c-primary);
    box-shadow: 0 0 0 3px var(--m3c-primary);
    color: var(--m3c-on-primary);
    opacity: 1;
  }

  .compases {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-width: 0;
    height: 3.25rem;
    padding: 0 var(--ns-espacio-2);
    border-left: 1px solid var(--m3c-outline-variant);
  }

  li.suena {
    background: var(--m3c-surface-container-highest);
  }

  .numero {
    align-self: flex-start;
    min-width: 1.5rem;
    padding: var(--ns-espacio-1) 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-xs);
    text-align: left;
    cursor: pointer;
  }

  .numero:hover {
    color: var(--m3c-primary);
  }

  .pulsos {
    display: grid;
    flex: 1 1 auto;
    grid-template-columns: repeat(var(--pulsos), minmax(0, 1fr));
  }
</style>
