<!--
  @component
  «Verlas en la biblioteca»: cierra la consola y enseña en Pistas las canciones que
  ya tienen hecho lo suyo.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import type { Preparado } from '#lib/bindings/Preparado.ts';
  import { estadoBiblioteca } from '#lib/core/estadoVistas.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import Icon from '#lib/ui/Icon.svelte';

  const { con, oncerrar }: { con: Preparado; oncerrar: () => void } = $props();

  function ver() {
    estadoBiblioteca.vista = 'pistas';
    estadoBiblioteca.pistas.con = [con];
    oncerrar();
    void goto(`/biblioteca?vista=pistas&con=${con}`);
  }
</script>

<button type="button" onclick={ver}>
  <Icon nombre="biblioteca" tamano={16} />{textosAparte.karaokeConsola.verListas}
</button>

<style>
  button {
    display: inline-flex;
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

  button:hover {
    background: var(--m3c-surface-container-highest);
  }
</style>
