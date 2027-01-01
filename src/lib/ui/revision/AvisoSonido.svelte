<!--
  @component
  En Por revisar, si falta la conexión con AcoustID que las reconocería por su
  sonido o dejó de servir. Se carga aparte: casi nadie lo ve.
-->
<script lang="ts">
  import { privacidad } from '#lib/core/privacidad.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import BotonPrivacidad from '#lib/ui/privacidad/BotonPrivacidad.svelte';

  const t = textosAparte.porRevisar.sonido;

  $effect(() => {
    void privacidad.refrescar().catch(() => undefined);
  });

  const texto = $derived.by(() => {
    const c = privacidad.claves;
    if (!c?.llavero) return null;
    if (!c.acoustId) return t.falta;
    return c.acoustIdRechazada ? t.rechazada : null;
  });
</script>

{#if texto}
  <div class="sonido">
    <p>{texto}</p>
    <BotonPrivacidad ajuste="acoustId" />
  </div>
{/if}

<style>
  .sonido {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3) var(--ns-espacio-4);
    padding: var(--ns-espacio-4) var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-xl);
    background: var(--m3c-surface-container);
  }

  .sonido p {
    flex: 1 1 18rem;
    margin: 0;
    font-size: var(--ns-texto-sm);
  }
</style>
