<!--
  @component
  Tocar con la canción: silenciar tu parte, ir más despacio sin cambiar el tono,
  repetir un trozo y contar antes de empezar. Ocupa el sitio de la barra de
  reproducción (`barraPropia`), con la misma forma; lo que se ajusta se abre encima.
-->
<script lang="ts">
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { formatoTiempo } from '#lib/core/reproductor.svelte.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import Mando from '#lib/ui/estudio/Mando.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  import { compasEn } from './hoja.ts';
  import { musico, PARTES, PISTA_DE } from './musico.svelte.ts';

  const t = textosMusico.practica;
  /** El doble de lo normal; `estudio::mesa::MAX_CLIC`. */
  const MAX_METRONOMO = 2;

  type Panel = 'velocidad' | 'metronomo' | 'silenciar' | 'repetir';
  /** Lo que se está cambiando: uno cada vez, para no tapar la partitura. */
  let panel = $state<Panel | null>(null);

  const hoja = $derived(musico.hoja);
  const conPistas = $derived(musico.proyecto?.conPistas ?? hoja?.conPistas ?? false);
  const b = $derived(musico.bucle);
  /** Cada sección, en compases. Las que se repiten van numeradas. */
  const secciones = $derived.by(() => {
    if (!hoja) return [];
    const h = hoja;
    const veces = new Map<string, number>();
    return h.secciones.map((s) => {
      const van = (veces.get(s.tipo) ?? 0) + 1;
      veces.set(s.tipo, van);
      const nombre = textosMusico.seccion[s.tipo] ?? s.tipo;
      const repetida = h.secciones.filter((x) => x.tipo === s.tipo).length > 1;
      const desde = compasEn(h, s.desdeSeg + 0.1);
      const hasta = Math.max(desde, compasEn(h, s.hastaSeg - 0.1));
      return { nombre: repetida ? `${nombre} ${van}` : nombre, bucle: [desde, hasta] as const };
    });
  });
  const esBucle = (x: readonly [number, number]) => b?.[0] === x[0] && b[1] === x[1];
  const porciento = (v: number) => `${Math.round(v * 100)} %`;
  const paneles = $derived([
    {
      id: 'velocidad' as const,
      valor: porciento(musico.velocidad),
      puesto: musico.velocidad !== 1
    },
    {
      id: 'metronomo' as const,
      valor: musico.gustos.metronomo > 0 ? porciento(musico.gustos.metronomo) : '',
      puesto: musico.gustos.metronomo > 0
    },
    ...(conPistas
      ? [
          {
            id: 'silenciar' as const,
            valor: musico.calladas.length > 0 ? `${musico.calladas.length}` : '',
            puesto: musico.calladas.length > 0
          }
        ]
      : []),
    {
      id: 'repetir' as const,
      valor: b ? (b[0] === b[1] ? `${b[0] + 1}` : `${b[0] + 1}–${b[1] + 1}`) : '',
      puesto: b !== null
    }
  ]);
</script>

<section class="practica" aria-label={t.titulo}>
  {#if panel === 'velocidad'}
    <div class="panel" id="panel-practica">
      <div class="mando">
        <Mando
          nombre={t.velocidad}
          valor={musico.velocidad}
          min={0.25}
          max={1.5}
          paso={0.05}
          inicial={1}
          onmover={(v) => musico.correr(v)}
        />
      </div>
      {#each [0.5, 0.75, 1] as v (v)}
        <button
          type="button"
          class="chip"
          aria-pressed={musico.velocidad === v}
          onclick={() => musico.correr(v)}>{porciento(v)}</button
        >
      {/each}
    </div>
  {:else if panel === 'metronomo'}
    <div class="panel" id="panel-practica">
      <div class="mando ancho">
        <Mando
          nombre={t.volumen}
          valor={musico.gustos.metronomo}
          max={MAX_METRONOMO}
          paso={0.05}
          onmover={(metronomo) => musico.marcar({ metronomo })}
        />
      </div>
      {#each [0, 0.5, 1, 1.5, MAX_METRONOMO] as v (v)}
        <button
          type="button"
          class="chip"
          aria-pressed={musico.gustos.metronomo === v}
          onclick={() => musico.marcar({ metronomo: v })}>{porciento(v)}</button
        >
      {/each}
      <span class="raya"></span>
      <button
        type="button"
        class="chip"
        aria-pressed={musico.gustos.cuenta}
        title={t.cuentaAyuda}
        onclick={() => musico.marcar({ cuenta: !musico.gustos.cuenta })}>{t.cuenta}</button
      >
    </div>
  {:else if panel === 'silenciar'}
    <div class="panel" id="panel-practica">
      {#each PARTES as p (p)}
        {@const nombre = textosMusico.partes[p]}
        <button
          type="button"
          class="chip"
          aria-pressed={musico.calladas.includes(PISTA_DE[p])}
          aria-label={t.silenciarParte(nombre)}
          onclick={() => musico.callar(PISTA_DE[p])}>{nombre}</button
        >
      {/each}
    </div>
  {:else if panel === 'repetir'}
    <div class="panel" id="panel-practica">
      <button
        type="button"
        class="chip"
        onclick={() =>
          musico.repetir([musico.compas, Math.max(musico.compas, b?.[1] ?? musico.compas)])}
        >{t.desdeAqui}</button
      >
      <button
        type="button"
        class="chip"
        onclick={() =>
          musico.repetir([Math.min(musico.compas, b?.[0] ?? musico.compas), musico.compas])}
        >{t.hastaAqui}</button
      >
      <span class="raya"></span>
      {#each secciones as s, i (i)}
        <button
          type="button"
          class="chip"
          aria-pressed={esBucle(s.bucle)}
          onclick={() => musico.repetir(esBucle(s.bucle) ? null : s.bucle)}>{s.nombre}</button
        >
      {/each}
      {#if b}
        <button type="button" class="chip" onclick={() => musico.repetir(null)}>
          {t.quitar}
        </button>
      {/if}
    </div>
  {/if}

  <div class="cancion">
    {#if musico.pista}
      <img src={urlPortada('pista', musico.pista.id, 128)} alt="" draggable="false" />
      <span class="datos">
        <small class="etiqueta">{t.titulo}</small>
        <strong>{musico.pista.titulo}</strong>
        <small>{musico.pista.artista}</small>
      </span>
    {/if}
  </div>

  <div class="centro">
    <div class="mandos">
      <button
        type="button"
        class="icono"
        aria-label={t.inicio}
        title={t.inicio}
        onclick={() => musico.buscar(musico.zona?.desde ?? 0)}
      >
        <Icon nombre="anterior" tamano={20} />
      </button>
      <button
        type="button"
        class="icono tocar"
        aria-label={musico.sonando ? t.pausar : t.tocar}
        title={musico.sonando ? t.pausar : t.tocar}
        disabled={musico.abriendo}
        onclick={() => void musico.tocar(!musico.sonando)}
      >
        {#if musico.contando > 0}
          <span class="cuenta" role="status">{musico.contando}</span>
        {:else}
          <Icon nombre={musico.sonando ? 'pausa' : 'reproducir'} tamano={24} />
        {/if}
      </button>
      <!-- Deja el botón de tocar en el centro. -->
      <span class="hueco"></span>
    </div>
    {#if musico.abriendo}
      <span class="abriendo" role="status">{t.abriendo}</span>
    {:else}
      <div class="recorrido">
        <time>{formatoTiempo(musico.posicion)}</time>
        <input
          type="range"
          min="0"
          max={hoja?.duracion ?? 0}
          step="0.1"
          value={musico.posicion}
          aria-label={t.posicion}
          aria-valuetext={formatoTiempo(musico.posicion)}
          oninput={(e) => musico.buscar(Number(e.currentTarget.value))}
        />
        <time>{formatoTiempo(hoja?.duracion ?? 0)}</time>
      </div>
    {/if}
  </div>

  <div class="extra">
    {#each paneles as p (p.id)}
      <button
        type="button"
        class="chip abre"
        class:puesto={p.puesto}
        aria-expanded={panel === p.id}
        aria-controls="panel-practica"
        onclick={() => (panel = panel === p.id ? null : p.id)}
      >
        {t[p.id]}
        {#if p.puesto && p.valor}<span class="valor">{p.valor}</span>{/if}
      </button>
    {/each}
  </div>
</section>

<style>
  /* Las mismas medidas que `BarraReproduccion`: al cambiar una por otra, nada salta. */
  .practica {
    position: relative;
    display: grid;
    grid-template-columns: minmax(8rem, 1fr) minmax(0, 32rem) minmax(max-content, 1fr);
    align-items: center;
    gap: var(--ns-espacio-4);
    height: var(--ns-alto-reproductor);
    padding: 0 var(--ns-espacio-4);
    border-top: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-low);
    font-size: var(--ns-texto-sm);
  }

  .cancion,
  .mandos,
  .extra {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  .extra {
    gap: var(--ns-espacio-2);
    justify-self: end;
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

  .datos strong {
    font-size: var(--ns-texto-md);
  }

  small,
  .abriendo {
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

  .recorrido {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 3rem;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
  }

  .recorrido input {
    min-width: 0;
    margin: 0;
    accent-color: var(--m3c-primary);
    cursor: pointer;
  }

  time {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  /* Encima de la barra; las secciones de una canción larga se desplazan. */
  .panel {
    position: absolute;
    right: var(--ns-espacio-4);
    bottom: calc(100% + var(--ns-espacio-2));
    z-index: 2;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    max-width: calc(100% - 2 * var(--ns-espacio-4));
    padding: var(--ns-espacio-3);
    overflow: auto hidden;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-high);
    box-shadow: 0 4px 16px var(--m3c-shadow);
  }

  .mando {
    width: 14rem;
  }

  .mando.ancho {
    width: 20rem;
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
    font: inherit;
    cursor: pointer;
  }

  .hueco {
    width: 2.25rem;
  }

  .tocar {
    width: 2.75rem;
    height: 2.75rem;
    box-shadow: 0 2px 8px var(--m3c-shadow);
  }

  .cuenta {
    font-size: var(--ns-texto-lg);
    font-weight: 700;
  }

  .chip {
    flex: none;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .chip:hover,
  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .tocar,
  .tocar:hover:not(:disabled) {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .chip.abre {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    max-width: 14rem;
  }

  .chip.puesto {
    border-color: var(--m3c-primary);
  }

  .chip[aria-expanded='true'] {
    background: var(--m3c-surface-container-highest);
  }

  .valor {
    overflow: hidden;
    color: var(--m3c-primary);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .raya {
    flex: none;
    width: 1px;
    height: 1.5rem;
    background: var(--m3c-outline-variant);
  }

  .chip[aria-pressed='true'] {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  :disabled {
    opacity: 0.45;
    cursor: default;
  }

  /* Lo primero que cede es el nombre de la canción: la vista ya lo dice arriba. */
  @container carcasa (max-width: 68rem) {
    .practica {
      grid-template-columns: 3.5rem minmax(0, 1fr) max-content;
    }

    .datos {
      display: none;
    }
  }

  @container carcasa (max-width: 52rem) {
    .practica {
      grid-template-columns: minmax(0, 1fr) max-content;
      gap: var(--ns-espacio-2);
    }

    .cancion {
      display: none;
    }

    .chip.abre {
      padding-inline: var(--ns-espacio-2);
    }
  }
</style>
