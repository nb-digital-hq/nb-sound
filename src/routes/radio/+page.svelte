<!--
  Radio (ADR-021). Su contenido se carga a demanda: los nodos de ruta entran
  en el arranque (`check-paquete`).
-->

{#await import('#lib/ui/radio/VistaRadio.svelte') then m}
  <m.default />
{/await}
