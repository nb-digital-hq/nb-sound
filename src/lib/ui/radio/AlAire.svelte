<!--
  @component
  «Al aire»: la emisora que suena, lo que sonó (¿Qué acaba de sonar?) y lo que
  sonará y lo que dice el locutor. Con la vista ambiente ocupa la pantalla entera con la portada y el color de la
  emisora.
-->
<script lang="ts">
  import type { PistaResumen } from '#lib/core/ipc/index.ts';
  import { pistasResumen, urlPortada } from '#lib/core/ipc/index.ts';
  import {
    type Emisora,
    type Parrilla,
    radioGuardarTitulo,
    radioParrilla
  } from '#lib/core/ipc/radio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';

  const { emisoras }: { emisoras: Emisora[] } = $props();
  const t = textosRadio;

  const radio = $derived(reproductor.instantanea.radio ?? null);
  const emisora = $derived(emisoras.find((e) => e.id === radio?.emisoraId) ?? null);
  let parrilla = $state<Parrilla | null>(null);
  let datos = $state<Map<number, PistaResumen>>(new Map());
  let ambiente = $state(false);

  async function cargar(id: number) {
    const p = await radioParrilla(id, 5, 5).catch(() => null);
    parrilla = p;
    if (!p) return;
    const ids = [...p.anteriores, p.actual, ...p.siguientes].map((e) => e.pistaId);
    const resumenes = await pistasResumen(ids).catch(() => []);
    datos = new Map(resumenes.map((r) => [r.id, r]));
  }

  // Al cambiar de emisión (o de emisora), la parrilla se recalcula: es la
  // misma cuenta del reloj, no hace falta preguntar a nadie más.
  $effect(() => {
    const id = radio?.emisoraId;
    void radio?.emision?.inicioMs;
    if (id != null) void cargar(id);
    else parrilla = null;
  });

  const hora = (ms: number) =>
    new Date(ms).toLocaleTimeString(localeActual(), { hour: '2-digit', minute: '2-digit' });

  async function guardarTitulo() {
    if (!radio?.tituloVivo) return;
    await radioGuardarTitulo(radio.tituloVivo, radio.vivo ?? '')
      .then(() => notificar.exito(t.alAire.tituloGuardado))
      .catch(() => undefined);
  }
</script>

<section
  class="al-aire"
  class:ambiente
  style:--color={emisora ? `var(--ns-rueda-${Math.floor(emisora.tono / 30) % 12})` : undefined}
>
  {#if !radio}
    <p class="ayuda">{t.alAire.sinEmisora}</p>
  {:else if radio.vivo}
    <div class="ahora">
      <Icon nombre="radio" tamano={64} />
      <div>
        <span class="etiqueta"
          >{t.vivo.estados[(radio.estadoVivo ?? 'conectando') as 'conectando']}</span
        >
        <h2>{radio.tituloVivo ?? '…'}</h2>
        {#if radio.tituloVivo}
          <button type="button" class="boton" onclick={() => void guardarTitulo()}>
            <Icon nombre="favorito" tamano={16} />{t.alAire.guardarTitulo}
          </button>
        {/if}
      </div>
    </div>
  {:else}
    {@const actual = parrilla ? datos.get(parrilla.actual.pistaId) : undefined}
    <div class="ahora">
      {#if actual?.tienePortada}
        <img src={urlPortada('pista', actual.id, 512)} alt="" />
      {:else}
        <span class="sin-portada"><Icon nombre="radio" tamano={64} /></span>
      {/if}
      <div>
        <span class="etiqueta"
          >{emisora?.nombre ?? ''} · {emisora ? t.emisoras.dial(emisora.dial.toFixed(1)) : ''}</span
        >
        <h2>{actual?.titulo ?? '…'}</h2>
        <p>{actual?.artista ?? ''}</p>
        {#if radio.subtitulo}
          <p class="locutor"><Icon nombre="microfono" tamano={16} /> {radio.subtitulo}</p>
        {/if}
        <button type="button" class="boton tonal" onclick={() => (ambiente = !ambiente)}>
          <Icon nombre={ambiente ? 'salirPantallaCompleta' : 'pantallaCompleta'} tamano={16} />
          {ambiente ? t.alAire.salirPantallaCompleta : t.alAire.pantallaCompleta}
        </button>
      </div>
    </div>
    {#if parrilla && !ambiente}
      <div class="columnas">
        <div>
          <h3>{t.alAire.siguen}</h3>
          <ol>
            {#each parrilla.siguientes as e (e.inicioMs)}
              {@const p = datos.get(e.pistaId)}
              <li>
                <time>{hora(e.inicioMs)}</time><span>{p?.titulo ?? '…'} · {p?.artista ?? ''}</span>
              </li>
            {/each}
          </ol>
        </div>
        <div>
          <h3>{t.alAire.sonaron}</h3>
          <ol>
            {#each parrilla.anteriores as e (e.inicioMs)}
              {@const p = datos.get(e.pistaId)}
              <li>
                <time>{hora(e.inicioMs)}</time>
                <span>{p?.titulo ?? '…'} · {p?.artista ?? ''}</span>
                <button
                  type="button"
                  class="icono"
                  title={formatoTiempo(e.duracionMs / 1000)}
                  aria-label={t.emisoras.sintonizar}
                  onclick={() => void reproductor.reproducirPistas([e.pistaId])}
                  ><Icon nombre="reproducir" tamano={16} /></button
                >
              </li>
            {/each}
          </ol>
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  .al-aire {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-5);
    border-radius: var(--ns-radio-xl);
    padding: var(--ns-espacio-5);
    background: radial-gradient(
      circle at 20% 20%,
      color-mix(in srgb, var(--color, var(--m3c-primary)) 35%, var(--m3c-surface)),
      var(--m3c-surface) 75%
    );
  }

  .al-aire.ambiente {
    position: fixed;
    inset: 0;
    z-index: 20;
    border-radius: 0;
    justify-content: center;
    align-items: center;
  }

  .ahora {
    display: flex;
    gap: var(--ns-espacio-5);
    align-items: center;
  }

  .ahora img,
  .sin-portada {
    width: min(32vh, 16rem);
    aspect-ratio: 1;
    border-radius: var(--ns-radio-lg);
    object-fit: cover;
    display: grid;
    place-items: center;
    background: var(--m3c-surface-container-high);
    box-shadow: 0 var(--ns-espacio-3) var(--ns-espacio-6) var(--m3c-shadow);
  }

  .ambiente .ahora img,
  .ambiente .sin-portada {
    width: min(55vh, 28rem);
  }

  .etiqueta {
    font-size: var(--ns-texto-xs);
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--color, var(--m3c-primary));
  }

  h2 {
    margin: var(--ns-espacio-1) 0;
    font-size: var(--ns-texto-2xl);
  }

  .ambiente h2 {
    font-size: var(--ns-texto-4xl);
  }

  h3 {
    margin: 0 0 var(--ns-espacio-2);
    font-size: var(--ns-texto-md);
  }

  .locutor {
    display: flex;
    gap: var(--ns-espacio-2);
    align-items: center;
    font-style: italic;
    color: var(--m3c-on-surface-variant);
  }

  .columnas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr));
    gap: var(--ns-espacio-5);
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    gap: var(--ns-espacio-3);
    align-items: center;
    padding: var(--ns-espacio-1) 0;
  }

  li span {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  time {
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .boton.tonal {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .icono {
    border: none;
    background: none;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    padding: var(--ns-espacio-1);
    border-radius: var(--ns-radio-pleno);
  }
</style>
