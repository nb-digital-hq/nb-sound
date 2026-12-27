<!--
  @component
  Practicar en el karaoke (1.1): subir o bajar el tono de lo que suena (sin
  cambiar el tempo) y repetir una parte de la canción (estrofa, estribillo…)
  sin hueco. Las partes salen de la estructura que ya calcula la inteligencia
  musical; sin ella, se dice y no se inventan.
-->
<script lang="ts">
  import { type EstructuraVisible, reproductorSecciones } from '#lib/core/ipc/radio.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';

  const t = textosRadio.karaoke;
  const pista = $derived(reproductor.pista);
  const tono = $derived(Math.round(reproductor.instantanea.tono ?? 0));
  const bucle = $derived(reproductor.instantanea.bucle ?? null);
  let estructura = $state<EstructuraVisible | null>(null);

  $effect(() => {
    const id = pista?.id;
    estructura = null;
    if (id === undefined) return;
    void reproductorSecciones(id)
      .then((e) => {
        if (reproductor.pista?.id === id) estructura = e;
      })
      .catch(() => undefined);
  });

  const fijarTono = (n: number) =>
    reproductor.orden({ tipo: 'tono', semitonos: Math.max(-6, Math.min(6, n)) });
  const repetir = (desdeSeg: number, hastaSeg: number) =>
    reproductor.orden({ tipo: 'bucle', desdeSeg, hastaSeg });
  const igual = (a: number, b: number) => Math.abs(a - b) < 0.05;
</script>

{#if pista}
  <section class="tarjeta" aria-labelledby="k-practica">
    <h3 id="k-practica">{t.bucle}</h3>
    <div class="tono">
      <span>{t.tono}</span>
      <button
        type="button"
        class="icono"
        aria-label={t.bajar}
        title={t.bajar}
        onclick={() => void fijarTono(tono - 1)}
      >
        <Icon nombre="abajo" tamano={16} />
      </button>
      <strong aria-live="polite">{tono === 0 ? t.tonoOriginal : t.tonoValor(tono)}</strong>
      <button
        type="button"
        class="icono"
        aria-label={t.subir}
        title={t.subir}
        onclick={() => void fijarTono(tono + 1)}
      >
        <Icon nombre="arriba" tamano={16} />
      </button>
      {#if tono !== 0}
        <button type="button" class="chip" onclick={() => void fijarTono(0)}
          >{t.tonoOriginal}</button
        >
      {/if}
    </div>
    {#if !estructura || estructura.secciones.length === 0}
      <p class="ayuda">{t.sinSecciones}</p>
    {:else}
      <ul class="secciones">
        {#each estructura.secciones as s, i (i)}
          {@const activa =
            bucle !== null && igual(bucle[0], s.desdeSeg) && igual(bucle[1], s.hastaSeg)}
          <li>
            <button
              type="button"
              class="chip"
              aria-pressed={activa}
              onclick={() =>
                void (activa
                  ? reproductor.orden({ tipo: 'quitarBucle' })
                  : repetir(s.desdeSeg, s.hastaSeg))}
            >
              {t.secciones[s.tipo as keyof typeof t.secciones] ?? s.tipo}
              <time>{formatoTiempo(s.desdeSeg)}–{formatoTiempo(s.hastaSeg)}</time>
            </button>
          </li>
        {/each}
      </ul>
      {#if bucle}
        <button
          type="button"
          class="chip"
          onclick={() => void reproductor.orden({ tipo: 'quitarBucle' })}
        >
          <Icon nombre="cerrar" tamano={14} />{t.quitarBucle}
        </button>
      {/if}
    {/if}
  </section>
{/if}

<style>
  h3 {
    margin: 0 0 var(--ns-espacio-2);
    font-size: var(--ns-texto-md);
  }

  .tono {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin-bottom: var(--ns-espacio-2);
  }

  .tono strong {
    min-width: 4.5rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  .secciones {
    list-style: none;
    margin: 0 0 var(--ns-espacio-2);
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    cursor: pointer;
  }

  .chip[aria-pressed='true'] {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .chip time {
    font-variant-numeric: tabular-nums;
    opacity: 0.8;
  }

  .icono {
    display: inline-grid;
    place-items: center;
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-1);
    cursor: pointer;
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }
</style>
