<!--
  @component
  Lo que está en marcha en una cola de la letra (traducir o averiguar quién canta):
  la que se hace con su avance, las que siguen y pausar, quitar o reintentar.
-->
<script lang="ts">
  import type { ResumenCola } from '#lib/bindings/index.ts';
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    cola: ResumenCola;
    /** La que se hace ahora; `destino`, solo al traducir. `avance`, de 0 a 1. */
    ahora: { pista: number; destino?: string; avance: number } | null;
    onpausar: (pausar: boolean) => void;
    onquitar: (pista: number, destino: string) => void;
    onvaciar: () => void;
    onreintentar: () => void;
  }

  const { cola, ahora, onpausar, onquitar, onvaciar, onreintentar }: Props = $props();
  const t = textosLetras.cola;
  const id = $props.id();
  const pct = $derived(Math.round((ahora?.avance ?? 0) * 100));
</script>

<section class="tarjeta" aria-labelledby={id}>
  <h3 {id} class="rotulo">{t.titulo}</h3>
  {#if cola.pausada}<p class="nota">{t.pausada}</p>{/if}
  {#if cola.cola.length > 0}
    <ol>
      {#each cola.cola as c (`${c.pista}-${c.destino}`)}
        {@const activa = ahora?.pista === c.pista && (ahora.destino ?? '') === c.destino}
        <li class:activa>
          <span class="portada">
            {#if c.tienePortada}
              <img
                draggable="false"
                src={urlPortada('pista', c.pista, 96)}
                alt=""
                loading="lazy"
                decoding="async"
              />
            {:else}
              <Icon nombre="cancion" tamano={16} />
            {/if}
          </span>
          <span class="datos">
            <strong>{c.titulo}</strong>
            <span
              >{c.artista}{c.destino && ` · ${textosLetras.idiomas[c.destino] ?? c.destino}`}</span
            >
          </span>
          <span class="turno">{activa ? `${pct} %` : t.enEspera}</span>
          <button
            type="button"
            class="quitar"
            aria-label="{t.quitar}: {c.titulo}"
            title={t.quitar}
            onclick={() => onquitar(c.pista, c.destino)}
          >
            <Icon nombre="cerrar" tamano={16} />
          </button>
          {#if activa}
            <div
              class="barra"
              role="progressbar"
              aria-label={c.titulo}
              aria-valuenow={pct}
              aria-valuemin={0}
              aria-valuemax={100}
            >
              <span style:width={`${pct}%`}></span>
            </div>
          {/if}
        </li>
      {/each}
    </ol>
    {#if cola.pendientes > cola.cola.length}
      <p class="nota">{t.yMas(cola.pendientes - cola.cola.length)}</p>
    {/if}
    <p class="nota">{t.sigue}</p>
  {:else}
    <p class="nota">{t.nada}</p>
  {/if}
  {#if cola.pendientes > 0 || cola.pausada}
    <div class="botones">
      <button type="button" class="boton" onclick={() => onpausar(!cola.pausada)}>
        <Icon nombre={cola.pausada ? 'reproducir' : 'pausa'} tamano={16} />
        {cola.pausada ? t.reanudar : t.pausar}
      </button>
      {#if cola.pendientes > 0}
        <button type="button" class="boton" onclick={onvaciar}>
          <Icon nombre="borrar" tamano={16} />{t.vaciar}
        </button>
      {/if}
    </div>
  {/if}
  {#if cola.fallidas > 0}
    <p class="nota aviso">{t.fallidas(cola.fallidas)}</p>
    <button type="button" class="boton" onclick={onreintentar}>
      <Icon nombre="reintentar" tamano={16} />{t.reintentar}
    </button>
  {/if}
</section>

<style>
  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
  }

  .rotulo {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--ns-espacio-1) var(--ns-espacio-3);
    padding: var(--ns-espacio-2);
    border-radius: var(--ns-radio-md);
  }

  li.activa {
    background: var(--m3c-surface-container-highest);
  }

  .portada {
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .datos span,
  .nota {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .nota.aviso {
    color: var(--m3c-error);
  }

  .turno {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
  }

  .activa .turno {
    color: var(--m3c-primary);
  }

  .barra {
    grid-column: 1 / -1;
    height: 0.375rem;
    overflow: hidden;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-low);
  }

  .barra span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
    transition: width var(--ns-duracion-media) var(--ns-curva);
  }

  .quitar {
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

  .botones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .boton {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.5rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .quitar:hover,
  .boton:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }
</style>
