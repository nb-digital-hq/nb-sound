<!--
  @component
  «Ir a privacidad»: el botón de todo lo que espera un permiso de red. Lleva a
  Ajustes > Privacidad y servicios en línea y resalta el ajuste que hace falta.
-->
<script lang="ts">
  import { type AjustePrivacidad, irAPrivacidad } from '#lib/core/irPrivacidad.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import Icon from '#lib/ui/Icon.svelte';

  interface Props {
    /** El ajuste que hay que encender; sin él, el interruptor general. */
    ajuste?: AjustePrivacidad;
    /** Lo que hay que hacer antes de irse (cerrar un diálogo, por ejemplo). */
    antes?: () => void;
  }
  let { ajuste = 'general', antes }: Props = $props();
</script>

<button
  type="button"
  class="boton"
  onclick={() => {
    antes?.();
    void irAPrivacidad(ajuste);
  }}
>
  <Icon nombre="privacidad" tamano={16} />{textos.ajustes.irAPrivacidad}
</button>

<style>
  .boton {
    display: inline-flex;
    flex: none;
    align-items: center;
    align-self: flex-start;
    gap: var(--ns-espacio-2);
    height: 2.5rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .boton:hover {
    background: var(--m3c-surface-container-highest);
  }

  .boton:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
</style>
