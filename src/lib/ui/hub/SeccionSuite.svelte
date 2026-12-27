<!--
  @component
  Ajustes › NB Hub › Suite NB Digital (ADR-023): qué módulos de NB Hub lleva esta
  compilación, el vínculo por el QR único de NB Mesh, las copias cifradas con la
  Llave Soberana, el almacén único de modelos y las funciones con otras apps, todas
  apagadas de fábrica y deshabilitadas con su explicación si falta la otra app.
-->
<script lang="ts">
  import { reiniciar } from '#lib/core/ipc/aparte.ts';
  import { NsError } from '#lib/core/ipc/index.ts';
  import {
    type EstadoSuite,
    type Puente,
    suiteEstado,
    suiteLlave,
    suiteModelosMigrar,
    suitePuente
  } from '#lib/core/ipc/suite.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosSuite } from '#lib/i18n/suite.ts';

  const t = textosSuite;
  let estado = $state<EstadoSuite | null>(null);
  let ocupado = $state(false);
  let frase = $state('');

  $effect(() => {
    void suiteEstado()
      .then((e) => (estado = e))
      .catch(() => notificar.error(t.error));
  });

  async function aplicar(accion: () => Promise<EstadoSuite>) {
    ocupado = true;
    try {
      estado = await accion();
    } catch (e) {
      const codigo = e instanceof NsError ? e.code : '';
      notificar.error(
        codigo === 'INVALID_INPUT'
          ? t.fraseInvalida
          : codigo === 'COMPONENT_UNAVAILABLE'
            ? t.sinLlavero
            : t.error
      );
    } finally {
      ocupado = false;
    }
  }

  function ponerLlave() {
    const f = frase.trim();
    frase = '';
    void aplicar(() => suiteLlave(f));
  }

  const textoPuente = (p: Puente) => t.puentes[p];
</script>

{#if estado}
  {@const e = estado}
  <section aria-labelledby="t-suite">
    <h2 id="t-suite">{t.titulo}</h2>
    <p>{t.descripcion}</p>
    <p class="detalle">{t.contrato(e.modulos.contrato)}</p>
    <p>{e.modulos.hubPresente ? t.hubPresente : t.hubAusente}</p>
    <p>{t.vinculo}</p>
    <p>{t.mando}</p>
    <h3>{t.ambitos}</h3>
    <ul class="ambitos">
      {#each e.modulos.ambitos as a (a)}
        <li><code>{a}</code></li>
      {/each}
    </ul>
  </section>

  <section aria-labelledby="t-suite-copia">
    <h3 id="t-suite-copia">{t.copiaTitulo}</h3>
    {#if !e.modulos.copias}
      <p>{t.copiaNoDisponible}</p>
    {:else if e.copiaCifrada}
      <p>{t.copiaActiva}</p>
      <button type="button" disabled={ocupado} onclick={() => void aplicar(() => suiteLlave(null))}>
        {t.quitarLlave}
      </button>
    {:else}
      <p>{t.copiaDescripcion}</p>
      <label class="campo">
        <span>{t.frase}</span>
        <input type="password" autocomplete="off" spellcheck="false" bind:value={frase} />
      </label>
      <button type="button" disabled={ocupado || frase.trim() === ''} onclick={ponerLlave}>
        {t.ponerLlave}
      </button>
    {/if}
  </section>

  <section aria-labelledby="t-suite-modelos">
    <h3 id="t-suite-modelos">{t.modelosTitulo}</h3>
    {#if !e.modelos.disponible}
      <p>{t.modelosSinRuta}</p>
    {:else}
      {#if e.modelos.enAlmacen}
        <p>{t.modelosEnAlmacen}</p>
      {/if}
      {#if e.modelos.propios > 0}
        <p>{t.modelosPropios(e.modelos.propios)}</p>
        {#if e.modelos.pendiente}
          <p>{t.modelosPendiente}</p>
          <div class="fila">
            <button type="button" disabled={ocupado} onclick={() => void reiniciar()}>
              {t.reiniciar}
            </button>
            <button
              type="button"
              disabled={ocupado}
              onclick={() => void aplicar(() => suiteModelosMigrar(false))}
            >
              {t.modelosCancelar}
            </button>
          </div>
        {:else}
          <button
            type="button"
            disabled={ocupado}
            onclick={() => void aplicar(() => suiteModelosMigrar(true))}
          >
            {t.modelosMover}
          </button>
        {/if}
      {/if}
      {#if e.modelos.ultima}
        {@const u = e.modelos.ultima}
        <p class="detalle">{t.modelosUltima(u.movidos, u.yaEstaban, u.fallidos)}</p>
      {/if}
    {/if}
  </section>

  <section aria-labelledby="t-suite-puentes">
    <h3 id="t-suite-puentes">{t.puentesTitulo}</h3>
    <p>{t.puentesDescripcion}</p>
    {#each e.puentes as p (p.puente)}
      <label class="puente" class:apagado={!p.disponible}>
        <span class="texto">
          <strong>{textoPuente(p.puente).titulo}</strong>
          <span>{textoPuente(p.puente).descripcion}</span>
          {#if !p.disponible}
            <span class="falta">{t.falta(p.apps.join(t.o))}</span>
          {/if}
        </span>
        <input
          type="checkbox"
          role="switch"
          disabled={ocupado || !p.disponible}
          checked={p.activo}
          onchange={(ev) => {
            const activo = ev.currentTarget.checked;
            void aplicar(() => suitePuente(p.puente, activo));
          }}
        />
      </label>
    {/each}
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  p,
  .texto span {
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }
  .detalle {
    font-size: var(--ns-texto-sm);
  }
  .ambitos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
    padding: 0;
    list-style: none;
  }
  .fila {
    display: flex;
    gap: var(--ns-espacio-3);
  }
  .campo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }
  input[type='password'] {
    padding: var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
  }
  .puente {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }
  .puente.apagado {
    opacity: 0.7;
  }
  .texto {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
  }
  .texto strong {
    color: var(--m3c-on-surface);
  }
  .falta {
    font-size: var(--ns-texto-sm);
  }
  button {
    align-self: flex-start;
    padding: var(--ns-espacio-3) var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
