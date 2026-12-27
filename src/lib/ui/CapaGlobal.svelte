<script lang="ts">
  import { onMount } from 'svelte';
  import { iniciarSolicitudHub } from '#lib/core/enlace-hub.ts';
  import Avisos from './Avisos.svelte';
  import ReaccionesFiesta from './dispositivos/ReaccionesFiesta.svelte';

  let solicitudHub = $state(false);
  onMount(() => {
    let activo = true;
    let soltar: (() => void) | undefined;
    void iniciarSolicitudHub(() => {
      if (activo) solicitudHub = true;
    })
      .then((terminar) => {
        if (activo) soltar = terminar;
        else terminar();
      })
      .catch(() => {});
    return () => {
      activo = false;
      soltar?.();
    };
  });
</script>

<Avisos />
<ReaccionesFiesta />
{#if solicitudHub}
  {#await import('./hub/AutorizacionHub.svelte') then m}
    <m.default />
  {/await}
{/if}
