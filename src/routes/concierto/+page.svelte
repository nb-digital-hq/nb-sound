<!--
  Concierto virtual (ADR-027). Su contenido se carga a demanda: los nodos de ruta
  entran en el arranque (`check-paquete`).
-->

{#await import('#lib/ui/concierto/VistaConcierto.svelte') then m}
  <m.default />
{/await}
