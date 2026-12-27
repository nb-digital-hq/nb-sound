<!--
  Modo músico (ADR-026). Su contenido se carga a demanda: los nodos de ruta entran
  en el arranque (`check-paquete`).
-->

{#await import('#lib/ui/musico/VistaMusico.svelte') then m}
  <m.default />
{/await}
