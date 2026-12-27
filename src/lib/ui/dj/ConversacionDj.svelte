<!--
  @component
  Habla con tu biblioteca (1.1): preguntas y órdenes en lenguaje natural sobre
  la música local, con lo que suena como referencia. Una pregunta enseña la
  lista; una orden o un arco la ponen a sonar. Lo que no se entiende se pasa
  al DJ de siempre. También aquí: el locutor que presenta y cierra las
  sesiones del DJ, si hay una voz instalada.
-->
<script lang="ts">
  import type { PistaResumen } from '#lib/core/ipc/index.ts';
  import { pistasResumen } from '#lib/core/ipc/index.ts';
  import { djConversar, type RespuestaConversacion } from '#lib/core/ipc/radio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    /** Lo que no se entendió, para pedírselo al DJ de siempre. */
    onaldj: (texto: string) => void;
  }

  const { onaldj }: Props = $props();
  const t = textosRadio.dj;

  // El módulo del locutor se carga aparte (lo comparte con el arranque).
  let locutorDj = $state<(typeof import('#lib/core/locutorDj.svelte.ts'))['locutorDj'] | null>(
    null
  );
  void import('#lib/core/locutorDj.svelte.ts').then((m) => (locutorDj = m.locutorDj));

  let texto = $state('');
  let pensando = $state(false);
  let respuesta = $state<RespuestaConversacion | null>(null);
  let pistas = $state<PistaResumen[]>([]);

  async function enviar(ev: SubmitEvent) {
    ev.preventDefault();
    const pedido = texto.trim();
    if (!pedido || pensando) return;
    pensando = true;
    try {
      const r = await djConversar(pedido, reproductor.instantanea.pistaId);
      respuesta = r;
      pistas = r.pistas.length > 0 ? await pistasResumen(r.pistas) : [];
      if (r.forma === 'desconocida') {
        onaldj(pedido);
      } else if (r.forma !== 'consulta' && r.pistas.length > 0) {
        await reproductor.reproducirPistas(r.pistas);
      }
    } catch {
      notificar.error(t.error);
    } finally {
      pensando = false;
    }
  }

  const resumen = $derived.by(() => {
    const e = respuesta?.entendido;
    if (!e) return '';
    const partes: string[] = [];
    if (e.genero) partes.push(e.genero);
    if (e.anio) partes.push(String(e.anio));
    if (e.decada) partes.push(t.decada(e.decada));
    if (e.mismoArtista) partes.push(t.mismoArtista);
    if (e.energia === 1) partes.push(t.masMovido);
    if (e.energia === -1) partes.push(t.masTranquilo);
    if (e.pocoEscuchadas) partes.push(t.pocoEscuchadas);
    if (e.favoritas) partes.push(t.favoritas);
    if (e.sentido) partes.push(e.sentido === 'sube' ? t.arcoSube : t.arcoBaja);
    if (e.minutos) partes.push(t.minutos(e.minutos));
    return partes.join(' · ');
  });
</script>

<section class="conversacion" aria-labelledby="t-conversacion">
  <h2 id="t-conversacion">{t.titulo}</h2>
  <p class="ayuda">{t.ayuda}</p>
  <form onsubmit={enviar}>
    <input
      type="text"
      bind:value={texto}
      maxlength="500"
      placeholder={t.ejemplo}
      aria-label={t.titulo}
    />
    <button type="submit" class="boton" disabled={pensando || !texto.trim()}>
      <Icon nombre="adelante" tamano={16} />{t.preguntar}
    </button>
  </form>

  {#if respuesta && respuesta.forma !== 'desconocida'}
    <div class="respuesta" aria-live="polite">
      {#if resumen}<p class="entendido">{t.entendido(resumen)}</p>{/if}
      {#if respuesta.entendido.faltaReferencia}
        <p class="ayuda">{t.faltaReferencia}</p>
      {/if}
      {#if respuesta.pistas.length === 0}
        <p class="ayuda">{t.nada}</p>
      {:else}
        <p class="ayuda">
          {respuesta.forma === 'consulta'
            ? t.encontradas(respuesta.pistas.length)
            : t.sonando(respuesta.pistas.length)}
        </p>
        <ol>
          {#each pistas.slice(0, 12) as p (p.id)}
            <li><strong>{p.titulo}</strong> · {p.artista}</li>
          {/each}
        </ol>
        {#if respuesta.forma === 'consulta'}
          <button
            type="button"
            class="boton tonal"
            onclick={() => void reproductor.reproducirPistas(respuesta?.pistas ?? [])}
          >
            <Icon nombre="reproducir" tamano={16} />{t.reproducirTodas}
          </button>
        {/if}
      {/if}
    </div>
  {:else if respuesta}
    <p class="ayuda">{t.alDj}</p>
  {/if}

  <label class="interruptor">
    <input
      type="checkbox"
      checked={locutorDj?.activo ?? false}
      onchange={(e) => locutorDj?.fijar(e.currentTarget.checked)}
    />
    <span>{t.locutor}</span>
  </label>
  <p class="ayuda">{t.locutorAyuda}</p>
</section>

<style>
  .conversacion {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
    border: 1px solid var(--m3c-outline-variant);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  .ayuda,
  .entendido {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .entendido {
    color: var(--m3c-on-surface);
    font-weight: 600;
  }

  form {
    display: flex;
    gap: var(--ns-espacio-2);
  }

  input[type='text'] {
    flex: 1;
    min-width: 0;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-lowest);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .respuesta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  ol {
    margin: 0;
    padding-left: var(--ns-espacio-5);
    font-size: var(--ns-texto-sm);
  }

  .interruptor {
    display: inline-flex;
    gap: var(--ns-espacio-2);
    align-items: center;
    margin-top: var(--ns-espacio-2);
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    align-self: flex-start;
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

  .boton:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
