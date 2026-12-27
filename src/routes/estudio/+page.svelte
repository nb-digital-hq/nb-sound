<!--
  Estudio (ADR-025). Su contenido se carga a demanda: los nodos de ruta entran
  en el arranque (`check-paquete`).
-->

{#await import('#lib/ui/estudio/VistaEstudio.svelte') then m}
  <m.default />
{/await}
