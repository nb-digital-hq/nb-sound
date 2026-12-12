<!--
  @component
  Ocupa el sitio de un control que pasó a NB Hub: dice quién lo gestiona y lleva a
  la sección NB Hub de Ajustes, donde están los permisos concedidos.
-->
<script lang="ts">
  import { estadoAjustes } from '#lib/core/estadoVistas.svelte.ts';
  import { textosHub } from '#lib/i18n/hub.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    descripcion: string;
  }
  let { descripcion }: Props = $props();
  const t = textosHub;
</script>

<section class="aviso-hub" aria-label={t.gestionadoTitulo}>
  <Icon nombre="enlace" tamano={20} />
  <div>
    <strong>{t.gestionadoTitulo}</strong>
    <p>{descripcion}</p>
    <button
      type="button"
      onclick={() => {
        estadoAjustes.seccion = 'hub';
      }}>{t.abrirHub}</button
    >
  </div>
</section>

<style>
  .aviso-hub {
    display: flex;
    align-items: flex-start;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    color: var(--m3c-on-surface);
  }
  div {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--ns-espacio-2);
  }
  /* Mismo tamaño que las demás ayudas de Ajustes; heredaba el del cuerpo y destacaba. */
  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    line-height: 1.5;
  }
  button {
    padding: var(--ns-espacio-2) var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    cursor: pointer;
  }
  button:hover {
    background: var(--m3c-surface-container-highest);
  }
</style>
