<!--
  @component
  Lo que falta para buscar por significado: ofrecer el agregado, su descarga o
  cuántas letras lleva leídas. Con todo hecho no pinta nada.
-->
<script lang="ts">
  import type { EstadoVersos } from '#lib/core/ipc/versos.ts';
  import { textosVersos } from '#lib/i18n/versos.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    estado: EstadoVersos;
  }

  let { estado }: Props = $props();
  const t = textosVersos;
  let ofreciendo = $state(false);
</script>

{#if !estado.instalado}
  <aside class="oferta" aria-label={t.oferta.titulo}>
    <span class="icono"><Icon nombre="letras" tamano={24} /></span>
    <div>
      <strong>{t.oferta.titulo}</strong>
      <p>{t.oferta.texto}</p>
    </div>
    <button type="button" onclick={() => (ofreciendo = true)}>{t.oferta.instalar}</button>
  </aside>
{:else if estado.entendidas < estado.conLetra}
  <div class="leyendo" role="status">
    <span>{t.leyendo(estado.entendidas, estado.conLetra)}</span>
    <progress max={estado.conLetra} value={estado.entendidas}></progress>
  </div>
{/if}
{#if ofreciendo}
  {#await import('#lib/ui/agregados/OfertaAgregado.svelte') then m}
    <m.default id="significado" oncerrar={() => (ofreciendo = false)} />
  {/await}
{/if}

<style>
  .oferta {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
  }

  .oferta div {
    flex: 1;
    min-width: 0;
  }

  .icono {
    color: var(--m3c-primary);
  }

  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  button {
    flex: none;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 700;
    cursor: pointer;
  }

  .leyendo {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  progress {
    flex: 1;
    max-width: 16rem;
    height: 4px;
    accent-color: var(--m3c-primary);
  }
</style>
