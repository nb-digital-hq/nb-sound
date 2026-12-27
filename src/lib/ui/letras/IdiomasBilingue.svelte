<!--
  @component
  El menú al lado de «Bilingüe»: los idiomas en los que ya está esta letra y, si
  falta, el de Ajustes. Se abre al pasar por la opción o con la flecha derecha.
-->
<script lang="ts">
  import {
    type IdiomasDeLetra,
    traduccionIdiomas,
    traduccionMotores
  } from '#lib/core/ipc/letras.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    pistaId: number;
    /** El que se ve ahora; `null`, ninguno. */
    puesto: string | null;
    onelegir: (destino: string) => void;
  }

  const { pistaId, puesto, onelegir }: Props = $props();
  const t = textosLetras;

  let menu: HTMLDivElement | undefined = $state();
  let idiomas = $state<IdiomasDeLetra | null>(null);
  let preferido = $state<string | null>(null);
  let cierre: ReturnType<typeof setTimeout> | undefined;

  const hechas = $derived(idiomas?.hechas.map((h) => h.destino) ?? []);
  const falta = $derived(
    preferido !== null &&
      !hechas.includes(preferido) &&
      !(idiomas?.origen.length === 1 && idiomas.origen[0] === preferido)
      ? preferido
      : null
  );
  const nombre = (l: string) => t.idiomas[l] ?? l;
  const opcion = () => menu?.previousElementSibling as HTMLElement | null | undefined;

  $effect(() => {
    const id = pistaId;
    let vigente = true;
    void Promise.all([
      traduccionIdiomas(id).catch(() => null),
      traduccionMotores().catch(() => null)
    ]).then(([i, m]) => {
      if (!vigente) return;
      idiomas = i;
      preferido = m?.destino ?? null;
    });
    return () => (vigente = false);
  });

  function abrir() {
    clearTimeout(cierre);
    const o = opcion();
    if (!menu || !o || (hechas.length === 0 && !falta)) return;
    if (!menu.matches(':popover-open')) menu.showPopover();
    const r = o.getBoundingClientRect();
    const { width, height } = menu.getBoundingClientRect();
    // Al lado de la opción; sin sitio a la derecha, a la izquierda.
    const x = r.right + width + 8 <= window.innerWidth ? r.right : r.left - width;
    menu.style.left = `${Math.max(8, x)}px`;
    menu.style.top = `${Math.max(8, Math.min(r.top - 4, window.innerHeight - height - 8))}px`;
  }

  /** Con un respiro, para llegar de la opción al menú sin que se cierre. */
  function cerrarLuego() {
    clearTimeout(cierre);
    cierre = setTimeout(() => {
      if (menu?.matches(':popover-open')) menu.hidePopover();
    }, 180);
  }

  $effect(() => {
    const o = opcion();
    if (!o) return;
    const tecla = (e: KeyboardEvent) => {
      if (e.key !== 'ArrowRight') return;
      e.preventDefault();
      abrir();
      menu?.querySelector('button')?.focus();
    };
    o.addEventListener('mouseenter', abrir);
    o.addEventListener('mouseleave', cerrarLuego);
    o.addEventListener('keydown', tecla);
    return () => {
      clearTimeout(cierre);
      o.removeEventListener('mouseenter', abrir);
      o.removeEventListener('mouseleave', cerrarLuego);
      o.removeEventListener('keydown', tecla);
    };
  });
</script>

<div
  bind:this={menu}
  popover="manual"
  class="idiomas"
  role="listbox"
  tabindex="-1"
  aria-label={t.bilingue.idiomas}
  onmouseenter={() => clearTimeout(cierre)}
  onmouseleave={cerrarLuego}
  onkeydown={(e) => {
    if (e.key !== 'ArrowLeft') return;
    e.preventDefault();
    opcion()?.focus();
    menu?.hidePopover();
  }}
>
  {#each hechas as l (l)}
    <button
      type="button"
      class:activa={l === puesto}
      role="option"
      aria-selected={l === puesto}
      onclick={() => onelegir(l)}
    >
      <span>{nombre(l)}</span>
      {#if l === puesto}<Icon nombre="comprobado" tamano={14} />{/if}
    </button>
  {/each}
  {#if falta}
    {@const l = falta}
    <button type="button" role="option" aria-selected="false" onclick={() => onelegir(l)}>
      <Icon nombre="traducir" tamano={16} />
      <span>{t.bilingue.traducir(nombre(l))}</span>
    </button>
  {/if}
</div>

<style>
  .idiomas {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: var(--ns-espacio-1);
    min-width: 10rem;
    max-height: 60vh;
    overflow-y: auto;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-2, none);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
    min-height: 2rem;
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover {
    background: var(--m3c-surface-container-highest);
  }

  button span {
    flex: 1;
  }

  button.activa {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }
</style>
