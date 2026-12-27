<!--
  @component
  El panel de la tarjeta del verso, al lado de la letra: la vista previa y sus
  opciones (fondo, color, qué datos mostrar y tamaño) y Guardar, que la deja en
  la carpeta Descargas del sistema. Los versos se eligen tocándolos en la letra,
  que mientras tanto no se desplaza sola.
-->
<script lang="ts">
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { letrasGuardarTarjeta } from '#lib/core/ipc/letras.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import type { LineaVista } from './LetrasModos.svelte';
  import {
    COLORES,
    type CampoTarjeta,
    type ColorTarjeta,
    camposDisponibles,
    type DatosTarjeta,
    type FondoTarjeta,
    pintarTarjeta,
    type TamanoTarjeta
  } from './tarjeta.ts';

  interface Props {
    lineas: LineaVista[];
    /** Los índices de los versos elegidos, en el orden de la canción. */
    elegidos: number[];
    oncerrar: () => void;
  }

  const { lineas, elegidos, oncerrar }: Props = $props();
  const t = textosLetras.tarjeta;
  const pista = $derived(reproductor.pista);

  let fondo = $state<FondoTarjeta>('portada');
  let color = $state<ColorTarjeta>('primario');
  let tamano = $state<TamanoTarjeta>('vertical');
  let campos = $state<Set<CampoTarjeta>>(new Set(['titulo', 'artista']));
  let guardando = $state(false);
  let lienzo: HTMLCanvasElement | undefined = $state();
  let panel: HTMLElement | undefined = $state();

  const texto = (l: LineaVista | undefined) => l?.palabras.map((p) => p.texto).join(' ') ?? '';
  const primero = $derived(elegidos[0] !== undefined ? lineas[elegidos[0]] : undefined);
  const datos = $derived<DatosTarjeta>({
    versos: elegidos.map((i) => texto(lineas[i])).filter(Boolean),
    momento:
      primero?.inicioMs !== null && primero?.inicioMs !== undefined
        ? formatoTiempo(primero.inicioMs / 1000)
        : null,
    titulo: pista?.titulo ?? '',
    artista: pista?.artista ?? '',
    album: pista?.album || null,
    anio: pista?.anio ?? null
  });
  const disponibles = $derived(camposDisponibles(datos));

  // --- Las imágenes de fondo: solo se ofrecen las que existen ---------------
  let portada = $state<HTMLImageElement | null>(null);
  let fotoArtista = $state<HTMLImageElement | null>(null);

  function cargar(url: string): Promise<HTMLImageElement | null> {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.src = url;
    return img
      .decode()
      .then(() => (img.naturalWidth > 0 ? img : null))
      .catch(() => null);
  }

  $effect(() => {
    const p = pista;
    portada = null;
    fotoArtista = null;
    if (!p) return;
    let vigente = true;
    if (p.tienePortada)
      void cargar(urlPortada('pista', p.id, 1024)).then((i) => vigente && (portada = i));
    if (p.artistaId !== null)
      void cargar(urlPortada('artista', p.artistaId, 1024)).then(
        (i) => vigente && (fotoArtista = i)
      );
    return () => {
      vigente = false;
    };
  });

  const opcionesFondo = $derived(
    (
      [
        ['portada', portada],
        ['artista', fotoArtista],
        ['color', true]
      ] as const
    )
      .filter(([, ok]) => ok)
      .map(([v]) => ({
        valor: v as FondoTarjeta,
        etiqueta: t.fondos[v],
        icono:
          v === 'portada'
            ? ('album' as const)
            : v === 'artista'
              ? ('artista' as const)
              : ('apariencia' as const)
      }))
  );
  // Si la imagen elegida no existe, el fondo pasa al primero que sí.
  const fondoEfectivo = $derived<FondoTarjeta>(
    opcionesFondo.some((o) => o.valor === fondo) ? fondo : (opcionesFondo[0]?.valor ?? 'color')
  );

  const opcionesTamano = (['cuadrada', 'vertical', 'historia'] as const).map((v) => ({
    valor: v,
    get etiqueta() {
      return t.tamanos[v];
    }
  }));

  // La vista previa se repinta con cada cambio.
  $effect(() => {
    if (!lienzo || !panel) return;
    pintarTarjeta(lienzo, panel, datos, {
      fondo: fondoEfectivo,
      color,
      tamano,
      campos: new Set([...campos].filter((c) => disponibles.includes(c))),
      imagen:
        fondoEfectivo === 'portada' ? portada : fondoEfectivo === 'artista' ? fotoArtista : null
    });
  });

  function alternarCampo(c: CampoTarjeta, si: boolean) {
    const n = new Set(campos);
    if (si) n.add(c);
    else n.delete(c);
    campos = n;
  }

  async function guardar() {
    const c = lienzo;
    if (!c || datos.versos.length === 0) return;
    guardando = true;
    try {
      const blob = await new Promise<Blob | null>((r) => c.toBlob(r, 'image/png'));
      if (!blob) throw new Error('lienzo');
      const nombre = await letrasGuardarTarjeta(new Uint8Array(await blob.arrayBuffer()), {
        titulo: datos.titulo,
        artista: datos.artista
      });
      notificar.exito(t.guardada(nombre));
    } catch {
      notificar.error(t.error);
    } finally {
      guardando = false;
    }
  }
</script>

<aside class="panel" aria-label={t.titulo} bind:this={panel}>
  <header>
    <h2>{t.titulo}</h2>
    <button type="button" class="icono" aria-label={t.cerrar} title={t.cerrar} onclick={oncerrar}>
      <Icon nombre="cerrar" tamano={18} />
    </button>
  </header>

  <p class="ayuda" aria-live="polite">
    {elegidos.length === 0 ? t.ayuda : t.elegidos(elegidos.length)}
  </p>

  <div class="previa" data-tamano={tamano} role="img" aria-label={t.vistaPrevia}>
    <canvas bind:this={lienzo}></canvas>
    {#if elegidos.length === 0}
      <span class="sin-versos">{t.ninguno}</span>
    {/if}
  </div>

  <div class="ajuste">
    <span class="rotulo">{t.fondo}</span>
    <MenuSelector
      opciones={opcionesFondo}
      valor={fondoEfectivo}
      ariaLabel={t.fondo}
      onchange={(v) => (fondo = v)}
    />
  </div>

  {#if fondoEfectivo === 'color'}
    <div class="ajuste">
      <span class="rotulo">{t.color}</span>
      <div class="colores" role="radiogroup" aria-label={t.color}>
        {#each Object.keys(COLORES) as ColorTarjeta[] as c (c)}
          <button
            type="button"
            role="radio"
            class="muestra"
            aria-checked={color === c}
            aria-label={t.colores[c]}
            title={t.colores[c]}
            style:--muestra={`var(${COLORES[c][0]})`}
            style:--sobre={`var(${COLORES[c][1]})`}
            onclick={() => (color = c)}
          >
            {#if color === c}<Icon nombre="comprobado" tamano={14} />{/if}
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="ajuste">
    <span class="rotulo">{t.tamano}</span>
    <MenuSelector
      opciones={opcionesTamano}
      valor={tamano}
      ariaLabel={t.tamano}
      onchange={(v) => (tamano = v)}
    />
  </div>

  <fieldset>
    <legend class="rotulo">{t.campos}</legend>
    {#each disponibles as c (c)}
      <label class="interruptor">
        <span>{t.camposNombres[c]}</span>
        <input
          type="checkbox"
          role="switch"
          checked={campos.has(c)}
          onchange={(e) => alternarCampo(c, e.currentTarget.checked)}
        />
      </label>
    {/each}
  </fieldset>

  <button
    type="button"
    class="guardar"
    disabled={elegidos.length === 0 || guardando}
    onclick={() => void guardar()}
  >
    <Icon nombre="descargar" tamano={18} />{t.guardar}
  </button>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    width: min(22rem, 34vw);
    min-height: 0;
    max-height: 100%;
    overflow-y: auto;
    padding: var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
    scrollbar-width: thin;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-2);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-md);
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .icono {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .icono:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .previa {
    position: relative;
    /* Sin encoger: en la columna del panel se recortaba la imagen por abajo. */
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  canvas {
    display: block;
    max-width: 100%;
    max-height: 18rem;
    width: auto;
    height: auto;
  }

  /* La historia es alta: se limita para que las opciones sigan a la vista. */
  .previa[data-tamano='historia'] canvas {
    max-height: 22rem;
  }

  .sin-versos {
    position: absolute;
    inset: auto var(--ns-espacio-3) var(--ns-espacio-3);
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    text-align: center;
  }

  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
  }

  .rotulo {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .colores {
    display: flex;
    gap: var(--ns-espacio-2);
  }

  .muestra {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--muestra);
    color: var(--sobre);
    cursor: pointer;
  }

  .muestra[aria-checked='true'] {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    border: none;
  }

  legend {
    margin-bottom: var(--ns-espacio-2);
  }

  .interruptor {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    font-size: var(--ns-texto-sm);
    cursor: pointer;
  }

  /* El interruptor de Ajustes. */
  input[type='checkbox'] {
    flex-shrink: 0;
    appearance: none;
    -webkit-appearance: none;
    position: relative;
    width: 3rem;
    height: 1.75rem;
    margin: 0;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    cursor: pointer;
    transition:
      background var(--ns-duracion-corta) var(--ns-curva),
      border-color var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']::before {
    content: '';
    position: absolute;
    top: 50%;
    left: 0.25rem;
    transform: translateY(-50%);
    width: 1rem;
    height: 1rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-outline);
    transition:
      transform var(--ns-duracion-corta) var(--ns-curva),
      background var(--ns-duracion-corta) var(--ns-curva),
      width var(--ns-duracion-corta) var(--ns-curva),
      height var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']:checked {
    background: var(--m3c-primary);
    border-color: var(--m3c-primary);
  }

  input[type='checkbox']:checked::before {
    transform: translate(1.25rem, -50%);
    background: var(--m3c-on-primary);
    width: 1.25rem;
    height: 1.25rem;
  }

  input[type='checkbox']:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .guardar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-2);
    height: 2.5rem;
    margin-top: var(--ns-espacio-1);
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .guardar:disabled {
    opacity: 0.38;
    cursor: default;
  }
</style>
