<!--
  @component
  Buscar un verso de la letra: un campo en la cabecera y, mientras se escribe,
  los versos que coinciden en un desplegable con el aspecto de los selectores
  de la aplicación (`MenuSelector`). Elegir uno lleva la canción a su momento.

  El desplegable es una capa superior nativa en modo manual: el foco se queda en
  el campo mientras se escribe (la capa de `popup.ts` se lo llevaría a la
  primera opción) y las flechas bajan a los resultados.
-->
<script lang="ts">
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { popupPosition } from '#lib/ui/popup.ts';
  import type { LineaVista } from './LetrasModos.svelte';

  interface Props {
    lineas: LineaVista[];
    /** Si el campo o su lista tienen el foco: la cabecera no se esconde entonces. */
    onactivo?: (activo: boolean) => void;
  }

  const { lineas, onactivo }: Props = $props();
  const t = textosLetras.buscar;

  let consulta = $state('');
  let campo: HTMLInputElement | undefined = $state();
  let capa: HTMLDivElement | undefined = $state();
  let caja: HTMLDivElement | undefined = $state();
  let enfocado = $state(false);

  const texto = (l: LineaVista) => l.palabras.map((p) => p.texto).join(' ');
  const normal = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  const buscando = $derived(consulta.trim().length >= 2);
  const coincidencias = $derived.by(() => {
    if (!buscando) return [];
    const q = normal(consulta.trim());
    const vistos = new Set<string>();
    const r: { i: number; texto: string; ms: number | null }[] = [];
    for (const [i, l] of lineas.entries()) {
      const tx = texto(l);
      // Un estribillo repetido sale una vez por momento, no una por línea idéntica
      // sin tiempo.
      const clave = `${tx}|${l.inicioMs ?? ''}`;
      if (vistos.has(clave) || !normal(tx).includes(q)) continue;
      vistos.add(clave);
      r.push({ i, texto: tx, ms: l.inicioMs });
      if (r.length >= 30) break;
    }
    return r;
  });
  const abierta = $derived(enfocado && buscando);

  $effect(() => {
    onactivo?.(enfocado || consulta.length > 0);
  });

  // Abre y coloca la capa bajo el campo cada vez que cambian los resultados.
  $effect(() => {
    const c = capa;
    const ancla = caja;
    void coincidencias.length;
    if (!c || !ancla) return;
    if (!abierta) {
      if (c.matches(':popover-open')) c.hidePopover();
      return;
    }
    if (!c.matches(':popover-open')) c.showPopover();
    const interior = c.firstElementChild as HTMLElement | null;
    c.style.maxHeight = '';
    // Los versos largos se leen enteros: la lista es bastante más ancha que el
    // campo (hasta 40rem o lo que quepa) y cada verso parte en líneas.
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const p = popupPosition(
      ancla.getBoundingClientRect(),
      Math.max(ancla.offsetWidth, Math.min(40 * rem, window.innerWidth * 0.6)),
      interior?.scrollHeight ?? 0,
      window.innerWidth,
      window.innerHeight
    );
    Object.assign(c.style, {
      left: `${p.left}px`,
      top: `${p.top}px`,
      width: `${p.width}px`,
      maxHeight: `${p.height}px`
    });
  });

  function ir(ms: number | null) {
    if (ms === null) return;
    void reproductor.buscar(ms / 1000);
    consulta = '';
    campo?.blur();
  }

  function opciones(): HTMLButtonElement[] {
    return capa ? [...capa.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')] : [];
  }

  function teclaCampo(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      if (consulta) consulta = '';
      else campo?.blur();
    } else if (e.key === 'ArrowDown' && abierta) {
      e.preventDefault();
      opciones()[0]?.focus();
    } else if (e.key === 'Enter' && abierta) {
      e.preventDefault();
      ir(coincidencias.find((c) => c.ms !== null)?.ms ?? null);
    }
  }

  function teclaLista(e: KeyboardEvent) {
    const lista = opciones();
    const i = lista.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      campo?.focus();
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      if (e.key === 'ArrowUp' && i <= 0) campo?.focus();
      else lista[(i + (e.key === 'ArrowDown' ? 1 : -1) + lista.length) % lista.length]?.focus();
    }
  }

  /** El foco sale del campo y de su lista: la lista se cierra. */
  function alSalir(e: FocusEvent) {
    const destino = e.relatedTarget as Node | null;
    if (destino && (campo?.contains(destino) || capa?.contains(destino))) return;
    enfocado = false;
  }
</script>

<div class="buscador" class:activo={enfocado} bind:this={caja}>
  <Icon nombre="buscar" tamano={16} />
  <input
    bind:this={campo}
    bind:value={consulta}
    type="search"
    placeholder={t.campo}
    aria-label={t.campo}
    aria-expanded={abierta}
    aria-controls="resultados-verso"
    aria-autocomplete="list"
    role="combobox"
    autocomplete="off"
    spellcheck="false"
    onfocus={() => (enfocado = true)}
    onblur={alSalir}
    onkeydown={teclaCampo}
  />
  {#if consulta}
    <button
      type="button"
      class="borrar"
      aria-label={t.borrar}
      title={t.borrar}
      onclick={() => {
        consulta = '';
        campo?.focus();
      }}
    >
      <Icon nombre="cerrar" tamano={14} />
    </button>
  {/if}
</div>

<div class="capa-popover" popover="manual" bind:this={capa}>
  <div
    id="resultados-verso"
    class="menu-opciones"
    role="listbox"
    tabindex="-1"
    aria-label={t.resultados}
    onkeydown={teclaLista}
    onfocusout={alSalir}
  >
    {#if coincidencias.length === 0}
      <p class="vacio">{t.sinCoincidencias}</p>
    {/if}
    {#each coincidencias as c (c.i)}
      <button
        type="button"
        class="opcion"
        role="option"
        aria-selected="false"
        disabled={c.ms === null}
        title={c.ms !== null ? t.irAlVerso(formatoTiempo(c.ms / 1000)) : t.sinTiempo}
        onclick={() => ir(c.ms)}
      >
        <time>{c.ms !== null ? formatoTiempo(c.ms / 1000) : '–:––'}</time>
        <span class="etiqueta-opcion">{c.texto}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .buscador {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    /* Ancho de sobra para escribir, pero cede antes que los botones de la
       cabecera: nunca los parte en dos líneas. */
    width: clamp(11rem, 26vw, 24rem);
    min-width: 9rem;
    flex: 0 1 auto;
    min-height: 2.25rem;
    padding: 0 var(--ns-espacio-2) 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    transition:
      background var(--ns-duracion-corta) var(--ns-curva),
      border-color var(--ns-duracion-corta) var(--ns-curva);
  }

  .buscador:hover {
    background: var(--m3c-surface-container-high);
  }

  .buscador.activo {
    border-color: var(--m3c-primary);
    background: var(--m3c-surface-container-high);
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
  }

  input::-webkit-search-cancel-button,
  input::-webkit-search-decoration {
    -webkit-appearance: none;
    appearance: none;
    display: none;
  }

  /* La caja entera ya marca el foco con su borde (.activo); el contorno
     del propio campo, dentro, dibujaba un segundo marco. */
  input:focus-visible {
    outline-color: transparent;
  }

  .borrar {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .borrar:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  /* El desplegable: los mismos tokens que el de `MenuSelector`. */
  .capa-popover {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 0;
    border: none;
    background: none;
    overflow: visible;
  }

  .menu-opciones {
    display: flex;
    flex-direction: column;
    max-height: inherit;
    overflow-y: auto;
    padding: var(--ns-espacio-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-2, none);
  }

  .opcion {
    display: flex;
    align-items: baseline;
    gap: var(--ns-espacio-3);
    width: 100%;
    min-height: 2rem;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    text-align: left;
    cursor: pointer;
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .opcion:hover:not(:disabled),
  .opcion:focus-visible {
    background: var(--m3c-surface-container-highest);
  }

  .opcion:disabled {
    color: var(--m3c-on-surface-variant);
    cursor: default;
  }

  .etiqueta-opcion {
    flex: 1;
    min-width: 0;
    line-height: 1.4;
    overflow-wrap: anywhere;
    white-space: normal;
  }

  time {
    flex: 0 0 auto;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .vacio {
    margin: 0;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }
</style>
