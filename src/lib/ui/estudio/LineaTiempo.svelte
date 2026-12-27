<!--
  @component
  La línea de tiempo del editor: las partes en el orden en que suenan y la onda de
  cada pista debajo. Solo se dibuja lo que se ve, y solo cuando cambia algo.
-->
<script lang="ts">
  import { formatoTiempo } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';

  import { arrastrar } from '../arrastre.ts';
  import { inicioDe, mover, trozoEn } from './edicion.ts';
  import { editor, type NombrePista, ORDEN_ONDAS, PISTAS } from './editor.svelte.ts';

  interface Props {
    /** 1 es la canción entera a lo ancho. */
    zoom: number;
  }

  let { zoom }: Props = $props();

  const t = textosEstudio.editor;
  const FILA = 56;
  const COLOR: Record<NombrePista, string> = {
    voz: '--m3c-primary',
    bateria: '--m3c-tertiary',
    bajo: '--m3c-secondary',
    otros: '--m3c-on-surface-variant'
  };

  let vista = $state(800);
  let corrido = $state(0);
  let marco = $state<HTMLDivElement>();
  let lienzo = $state<HTMLCanvasElement>();
  /** Sobre qué parte caería la que se arrastra. */
  let destino = $state<number | null>(null);

  const total = $derived(Math.max(0.001, editor.total));
  const ancho = $derived(Math.max(vista, vista * zoom));
  const px = $derived(ancho / total);
  const tramos = $derived(editor.edicion.tramos);
  const filas = $derived<readonly NombrePista[]>(editor.proyecto?.conPistas ? PISTAS : []);
  const alto = $derived(Math.max(1, filas.length) * FILA);

  const nombreDe = (desde: number, hasta: number) => {
    const dentro = (editor.estructura?.secciones ?? []).filter(
      (x) => Math.min(hasta, x.hastaSeg) - Math.max(desde, x.desdeSeg) > 1
    );
    if (dentro.length > 1) return desde === 0 && tramos.length === 1 ? t.cancion : t.sinNombre;
    const medio = (desde + hasta) / 2;
    const s = editor.estructura?.secciones.find((x) => medio >= x.desdeSeg && medio < x.hastaSeg);
    const nombres = textosRadio.karaoke.secciones;
    return s ? (nombres[s.tipo as keyof typeof nombres] ?? t.sinNombre) : t.sinNombre;
  };

  const partes = $derived.by(() => {
    let en = 0;
    return tramos.map((x) => {
      const desde = en;
      en += x.hasta - x.desde;
      return { desde, largo: x.hasta - x.desde, nombre: nombreDe(x.desde, x.hasta) };
    });
  });

  /** Una marca cada tantos segundos, para que quepa la hora. */
  const marcas = $derived.by(() => {
    const cada = [1, 2, 5, 10, 15, 30, 60, 120, 300].find((s) => s * px >= 64) ?? 600;
    const y: number[] = [];
    const desde = Math.floor(corrido / px / cada) * cada;
    for (let s = desde; s <= total && s * px < corrido + vista + 64; s += cada) y.push(s);
    return y;
  });

  $effect(() => {
    const ondas = editor.proyecto?.ondas;
    const c = lienzo;
    if (!ondas || !c) return;
    const densidad = window.devicePixelRatio || 1;
    c.width = Math.round(vista * densidad);
    c.height = Math.round(alto * densidad);
    const g = c.getContext('2d');
    if (!g) return;
    g.scale(densidad, densidad);
    g.clearRect(0, 0, vista, alto);
    const estilo = getComputedStyle(c);
    const { calladas, solas, receta } = editor.edicion;
    const dibujar = (onda: readonly number[], fila: number, color: string, volumen: number) => {
      g.fillStyle = estilo.getPropertyValue(color);
      const medio = fila * FILA + FILA / 2;
      const { i: primero, inicio } = trozoEn(tramos, corrido / px);
      let i = primero;
      let en = inicio;
      for (let x = 0; x < vista; x++) {
        const seg = (corrido + x) / px;
        let r = tramos[i];
        while (r && seg >= en + r.hasta - r.desde && i < tramos.length - 1) {
          en += r.hasta - r.desde;
          r = tramos[++i];
        }
        if (!r) break;
        const a = Math.floor((r.desde + seg - en) * ondas.porSegundo);
        const b = Math.max(a + 1, Math.floor((r.desde + seg + 1 / px - en) * ondas.porSegundo));
        let pico = 0;
        for (let k = a; k < b; k++) pico = Math.max(pico, onda[k] ?? 0);
        const h = Math.max(1, Math.min(1, (pico / 255) * volumen) * (FILA - 10));
        g.fillRect(x, medio - h / 2, 1, h);
      }
    };
    if (filas.length === 0) dibujar(ondas.mezcla, 0, '--m3c-primary', 1);
    for (const [fila, p] of filas.entries()) {
      const suena = !calladas.includes(p) && (solas.length === 0 || solas.includes(p));
      const v = receta.pistas[p].volumen;
      dibujar(
        ondas.pistas[ORDEN_ONDAS.indexOf(p)] ?? [],
        fila,
        suena && v > 0 ? COLOR[p] : '--m3c-outline-variant',
        suena && v > 0 ? v : 1
      );
    }
  });

  // Acercar deja quieto lo que se está oyendo.
  let zoomPrevio = 1;
  $effect(() => {
    if (zoom === zoomPrevio || !marco) return;
    zoomPrevio = zoom;
    marco.scrollLeft = editor.posicion * px - vista / 2;
  });

  // Mientras suena, la vista acompaña a la aguja.
  $effect(() => {
    if (!editor.sonando || !marco) return;
    const x = editor.posicion * px;
    if (x < corrido || x > corrido + vista - 24) marco.scrollLeft = x - 48;
  });

  function irA(e: PointerEvent) {
    const r = marco?.getBoundingClientRect();
    if (r) editor.buscar((e.clientX - r.left + corrido) / px);
  }

  function teclear(e: KeyboardEvent) {
    const salto = e.shiftKey ? 0.1 : 5;
    if (e.key === 'ArrowRight') editor.buscar(editor.posicion + salto);
    else if (e.key === 'ArrowLeft') editor.buscar(editor.posicion - salto);
    else if (e.key === 'Home') editor.buscar(0);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  function dejar(desde: number, hasta: number) {
    if (desde === hasta) return;
    editor.cambiar({ tramos: mover(tramos, desde, hasta) });
    editor.elegir(hasta);
  }
</script>

<div
  class="marco"
  bind:this={marco}
  bind:clientWidth={vista}
  onscroll={(e) => (corrido = e.currentTarget.scrollLeft)}
>
  <div class="cinta" style:width="{ancho}px">
    <div class="regla" aria-hidden="true">
      {#each marcas as s (s)}
        <span style:left="{s * px}px">{formatoTiempo(s / editor.paso)}</span>
      {/each}
    </div>
    <div class="partes">
      {#each partes as p, i (i)}
        <button
          type="button"
          class="parte"
          class:elegida={editor.elegido === i}
          aria-pressed={editor.elegido === i}
          aria-label={t.parte(p.nombre, formatoTiempo(p.largo / editor.paso))}
          title={p.nombre}
          style:left="{p.desde * px}px"
          style:width="{p.largo * px}px"
          class:destino={destino === i}
          data-lugar={i}
          onpointerdown={(e) =>
            arrastrar(e, { sobre: (n) => (destino = n), soltar: (n) => dejar(i, n) })}
          onclick={() => editor.elegir(editor.elegido === i ? null : i)}
          ondblclick={() => editor.buscar(inicioDe(tramos, i))}
          onkeydown={(e) => {
            if (!e.altKey || (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight')) return;
            e.preventDefault();
            e.stopPropagation();
            dejar(
              i,
              Math.max(0, Math.min(tramos.length - 1, i + (e.key === 'ArrowLeft' ? -1 : 1)))
            );
          }}
        >
          <span>{p.nombre}</span>
        </button>
      {/each}
    </div>
    <div
      class="ondas"
      role="slider"
      tabindex="0"
      aria-label={t.linea}
      aria-valuemin={0}
      aria-valuemax={Math.round(total)}
      aria-valuenow={Math.round(editor.posicion)}
      aria-valuetext={formatoTiempo(editor.posicion / editor.paso)}
      style:height="{alto}px"
      onpointerdown={(e) => {
        if (e.button !== 0) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        irA(e);
      }}
      onpointermove={(e) => {
        if (e.currentTarget.hasPointerCapture(e.pointerId)) irA(e);
      }}
      onkeydown={teclear}
    >
      <canvas bind:this={lienzo} style:width="{vista}px" style:height="{alto}px"></canvas>
      {#if editor.elegido !== null && partes[editor.elegido]}
        {@const p = partes[editor.elegido]}
        <span
          class="zona"
          style:left="{(p?.desde ?? 0) * px}px"
          style:width="{(p?.largo ?? 0) * px}px"
        ></span>
      {/if}
    </div>
    <span class="aguja" style:transform="translateX({editor.posicion * px}px)"></span>
  </div>
</div>

<style>
  .marco {
    position: relative;
    min-width: 0;
    overflow-x: auto;
    overflow-y: hidden;
  }

  .cinta {
    position: relative;
    /* La última hora puede no caber: que no abra una barra de desplazamiento. */
    overflow: clip;
  }

  .regla {
    position: relative;
    height: 1.25rem;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .regla span {
    position: absolute;
    padding-left: var(--ns-espacio-1);
    border-left: 1px solid var(--m3c-outline-variant);
  }

  .partes {
    position: relative;
    height: 2rem;
  }

  .parte {
    position: absolute;
    top: 0;
    height: 1.75rem;
    padding: 0 var(--ns-espacio-2);
    overflow: hidden;
    border: 1px solid var(--m3c-surface);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }

  .parte.destino {
    outline: 2px dashed var(--m3c-primary);
    outline-offset: -2px;
  }

  .parte.elegida {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .ondas {
    position: relative;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-low);
    touch-action: none;
    cursor: text;
  }

  canvas {
    position: sticky;
    left: 0;
    display: block;
  }

  .zona {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--m3c-primary);
    opacity: 0.12;
    pointer-events: none;
  }

  .aguja {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 2px;
    background: var(--m3c-error);
    pointer-events: none;
  }
</style>
