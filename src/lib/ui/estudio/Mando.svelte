<!--
  @component
  Un mando deslizante con su nombre y su valor. Doble clic o Supr lo devuelve a su
  valor de partida.
-->
<script lang="ts">
  interface Props {
    nombre: string;
    valor: number;
    min?: number;
    max?: number;
    paso?: number;
    inicial?: number;
    deshabilitado?: boolean;
    texto?: (v: number) => string;
    onmover: (v: number) => void;
  }

  let {
    nombre,
    valor,
    min = 0,
    max = 1,
    paso = 0.01,
    inicial = 0,
    deshabilitado = false,
    texto = (v) => `${Math.round(v * 100)} %`,
    onmover
  }: Props = $props();
</script>

<label class="mando">
  <span class="nombre">{nombre}</span>
  <span class="valor">{texto(valor)}</span>
  <input
    type="range"
    {min}
    {max}
    step={paso}
    value={valor}
    disabled={deshabilitado}
    aria-valuetext={texto(valor)}
    oninput={(e) => onmover(Number(e.currentTarget.value))}
    ondblclick={() => onmover(inicial)}
    onkeydown={(e) => {
      if (e.key === 'Delete') onmover(inicial);
    }}
  />
</label>

<style>
  .mando {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--ns-espacio-1) var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  .valor {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  input {
    grid-column: 1 / -1;
    width: 100%;
    margin: 0;
    accent-color: var(--m3c-primary);
    cursor: pointer;
  }

  input:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
