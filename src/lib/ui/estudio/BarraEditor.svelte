<!--
  @component
  El reproductor del editor: suena la edición, no la biblioteca. Ocupa el sitio de la
  barra de reproducción mientras hay una canción abierta (`barraPropia`), con la misma
  forma, y enseña las partes de la canción en su propia línea.
-->
<script lang="ts">
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  import { inicioDe } from './edicion.ts';
  import { editor } from './editor.svelte.ts';

  const t = textosEstudio.editor;
  const SALTO = 5;

  const total = $derived(Math.max(0.001, editor.total));
  const tramos = $derived(editor.edicion.tramos);
  const partes = $derived(
    tramos.map((x, i) => ({
      desde: (inicioDe(tramos, i) / total) * 100,
      ancho: ((x.hasta - x.desde) / total) * 100
    }))
  );
  const lista = $derived(editor.proyecto !== null);
  const volumen = $derived(reproductor.instantanea.volumen);
  const tiempo = (seg: number) => formatoTiempo(seg / editor.paso);
</script>

{#snippet boton(
  icono: NombreDeIcono,
  texto: string,
  hacer: () => void,
  no = false,
  puesto?: boolean
)}
  <button
    type="button"
    class="icono"
    disabled={no || !lista}
    aria-label={texto}
    title={texto}
    aria-pressed={puesto}
    onclick={hacer}
  >
    <Icon nombre={icono} tamano={20} />
  </button>
{/snippet}

<section class="barra" aria-label={t.reproductor}>
  <div class="cancion">
    {#if editor.pista}
      <img src={urlPortada('pista', editor.pista.id, 128)} alt="" draggable="false" />
      <span class="datos">
        <small class="etiqueta">{t.editando}</small>
        <strong>{editor.pista.titulo}</strong>
        <small>{editor.pista.artista}</small>
      </span>
    {/if}
  </div>

  <div class="centro">
    <div class="mandos">
      {@render boton('anterior', t.parteAnterior, () => editor.saltarParte(-1))}
      {@render boton('izquierda', t.atras, () => editor.buscar(editor.posicion - SALTO))}
      <button
        type="button"
        class="icono tocar"
        disabled={!lista}
        aria-label={editor.sonando ? t.pausar : t.reproducir}
        title={editor.sonando ? t.pausar : t.reproducir}
        onclick={() => void editor.tocar(!editor.sonando)}
      >
        <Icon nombre={editor.sonando ? 'pausa' : 'reproducir'} tamano={24} />
      </button>
      {@render boton('derecha', t.adelante, () => editor.buscar(editor.posicion + SALTO))}
      {@render boton('siguiente', t.parteSiguiente, () => editor.saltarParte(1))}
    </div>
    <div class="recorrido">
      <time>{tiempo(editor.posicion)}</time>
      <div class="pista">
        <div class="partes" aria-hidden="true">
          {#each partes as p, i (i)}
            <span
              class:elegida={editor.elegido === i}
              style:left="{p.desde}%"
              style:width="calc({p.ancho}% - 2px)"
            ></span>
          {/each}
          <span class="hecho" style:width="{(editor.posicion / total) * 100}%"></span>
        </div>
        <input
          type="range"
          min="0"
          max={total}
          step="0.05"
          value={editor.posicion}
          disabled={!lista}
          aria-label={t.linea}
          aria-valuetext={tiempo(editor.posicion)}
          oninput={(e) => editor.buscar(Number(e.currentTarget.value))}
        />
      </div>
      <time>{tiempo(lista ? total : 0)}</time>
    </div>
  </div>

  <div class="extra">
    <button
      type="button"
      class="comparar"
      disabled={!lista}
      aria-pressed={editor.sinEfectos}
      title={t.sinEfectosAyuda}
      onclick={() => editor.comparar(!editor.sinEfectos)}>{t.sinEfectos}</button
    >
    {@render boton(
      'repetir',
      t.bucle,
      () => editor.repetir(!editor.bucle),
      editor.elegido === null && !editor.bucle,
      editor.bucle
    )}
    <label class="volumen" title={t.volumenGeneral}>
      <Icon nombre={volumen > 0 ? 'volumen' : 'silencio'} tamano={20} />
      <input
        type="range"
        min="0"
        max="1"
        step="0.01"
        value={volumen}
        aria-label={t.volumenGeneral}
        aria-valuetext="{Math.round(volumen * 100)} %"
        oninput={(e) => void reproductor.volumen(Number(e.currentTarget.value))}
      />
    </label>
  </div>
</section>

<style>
  /* Las mismas medidas que `BarraReproduccion`: al cambiar una por otra, nada salta. */
  .barra {
    display: grid;
    grid-template-columns: minmax(10rem, 1fr) minmax(0, 38rem) minmax(max-content, 1fr);
    align-items: center;
    gap: var(--ns-espacio-4);
    height: var(--ns-alto-reproductor);
    padding: 0 var(--ns-espacio-4);
    border-top: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-low);
  }

  .cancion,
  .mandos,
  .extra,
  .volumen {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  img {
    flex: 0 0 auto;
    width: 3.5rem;
    height: 3.5rem;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
    box-shadow: 0 2px 8px var(--m3c-shadow);
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }

  .datos > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .etiqueta {
    color: var(--m3c-primary);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .centro {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-width: 0;
  }

  .extra {
    gap: var(--ns-espacio-2);
    justify-self: end;
  }

  .recorrido {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 3rem;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
    max-width: 36rem;
  }

  time {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .pista {
    position: relative;
    height: 1.5rem;
  }

  .partes {
    position: absolute;
    inset: 0.5rem 0;
    overflow: hidden;
    border-radius: var(--ns-radio-pleno);
  }

  .partes span {
    position: absolute;
    inset-block: 0;
    background: var(--m3c-surface-container-highest);
  }

  .partes .elegida {
    background: var(--m3c-tertiary);
  }

  .partes .hecho {
    left: 0;
    background: var(--m3c-primary);
    opacity: 0.75;
  }

  .pista input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    appearance: none;
    -webkit-appearance: none;
    background: transparent;
    cursor: pointer;
  }

  .pista input::-webkit-slider-thumb {
    appearance: none;
    -webkit-appearance: none;
    width: 0.875rem;
    height: 0.875rem;
    border: 2px solid var(--m3c-primary);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-on-surface);
  }

  .volumen {
    gap: var(--ns-espacio-2);
    width: 8rem;
    color: var(--m3c-on-surface-variant);
  }

  .volumen input {
    flex: 1;
    min-width: 0;
    accent-color: var(--m3c-primary);
  }

  .comparar {
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .icono {
    display: inline-grid;
    flex: 0 0 auto;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .icono:hover:not(:disabled),
  .comparar:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  :disabled {
    opacity: 0.38;
    cursor: default;
  }

  .tocar {
    width: 2.75rem;
    height: 2.75rem;
    box-shadow: 0 2px 8px var(--m3c-shadow);
  }

  .tocar,
  .tocar:hover:not(:disabled) {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .icono[aria-pressed='true'],
  .comparar[aria-pressed='true'] {
    border-color: color-mix(in srgb, var(--m3c-primary) 45%, transparent);
    background: color-mix(in srgb, var(--m3c-primary) 12%, transparent);
    color: var(--m3c-primary);
  }

  /* Lo que no cabe cede por orden: el volumen, que también va con la rueda del
     sistema, y el texto de quién canta. */
  @container carcasa (max-width: 72rem) {
    .volumen {
      width: 5.5rem;
    }
  }

  @container carcasa (max-width: 58rem) {
    .barra {
      grid-template-columns: minmax(3.5rem, 0.5fr) minmax(0, 38rem) max-content;
    }

    .volumen {
      display: none;
    }
  }
</style>
