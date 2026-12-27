<!--
  @component
  El ecualizador paramétrico: la curva que suena, con sus puntos arrastrables,
  sobre el espectro de lo que se oye. La curva la calcula el motor. Con el
  teclado: Insertar añade un punto; flechas para mover, Mayús para afinar, más y menos para la precisión
  y Supr para quitar.
-->
<script lang="ts">
  import { type BandaEq, type Cadena, estudioCurva } from '#lib/core/ipc/estudio.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';

  import { dbDe, hzDe, PUNTOS, textoDb, textoHz, trazo, xDe, yDe } from './curva.ts';

  interface Props {
    cadena: Cadena;
    espectro: readonly number[];
    elegida: number | null;
    onbandas: (bandas: BandaEq[]) => void;
    onelegir: (i: number | null) => void;
  }

  let { cadena, espectro, elegida, onbandas, onelegir }: Props = $props();

  const t = textosEstudio.ecualizador;
  const ALTO = 260;
  const MAX_BANDAS = 32;
  const MARCAS_HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10_000];
  const MARCAS_DB = [-12, -6, 0, 6, 12];
  const SIN_GANANCIA = new Set<BandaEq['tipo']>(['pasoAlto', 'pasoBajo', 'ranura']);

  let ancho = $state(800);
  let lienzo = $state<SVGSVGElement>();
  let puntos = $state<number[]>([]);
  let arrastrando = $state<number | null>(null);
  let pidiendo = false;
  let otra = false;

  // Una petición cada vez, y siempre la última: arrastrar no hace cola.
  async function calcular() {
    if (pidiendo) {
      otra = true;
      return;
    }
    pidiendo = true;
    do {
      otra = false;
      puntos = await estudioCurva($state.snapshot(cadena), PUNTOS).catch(() => puntos);
    } while (otra);
    pidiendo = false;
  }

  $effect(() => {
    void JSON.stringify([cadena.bandas, cadena.entradaDb, cadena.salidaDb]);
    void calcular();
  });

  const linea = $derived(puntos.length > 0 ? trazo(puntos, ancho, ALTO) : '');
  const relleno = $derived(linea ? `${linea}L${ancho} ${ALTO / 2}L0 ${ALTO / 2}Z` : '');
  /** De -84 a -12 dB: el margen en que se mueve la música. */
  const fondo = $derived.by(() => {
    if (espectro.length === 0) return '';
    const paso = ancho / (espectro.length - 1);
    const alturas = espectro.map((db, i) => {
      const y = ALTO * (1 - Math.min(1, Math.max(0, (db + 84) / 72)));
      return `L${(i * paso).toFixed(1)} ${y.toFixed(1)}`;
    });
    return `M0 ${ALTO}${alturas.join('')}L${ancho} ${ALTO}Z`;
  });

  const alturaDe = (b: BandaEq) => yDe(SIN_GANANCIA.has(b.tipo) ? 0 : b.db) * ALTO;
  const acotar = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));

  function cambiar(i: number, cambio: Partial<BandaEq>) {
    onbandas(cadena.bandas.map((b, k) => (k === i ? { ...b, ...cambio } : b)));
  }

  function lugar(e: MouseEvent) {
    const r = lienzo?.getBoundingClientRect();
    if (!r) return { hz: 1000, db: 0 };
    return {
      hz: hzDe((e.clientX - r.left) / r.width),
      db: dbDe((e.clientY - r.top) / r.height)
    };
  }

  function anadir(e: MouseEvent) {
    if (!(e.target as Element).closest('.punto')) poner(lugar(e));
  }

  function poner(donde: { hz: number; db: number }) {
    if (cadena.bandas.length >= MAX_BANDAS) return;
    onbandas([...cadena.bandas, { tipo: 'campana', ...donde, q: 1, activa: true }]);
    onelegir(cadena.bandas.length);
  }

  function quitar(i: number) {
    onbandas(cadena.bandas.filter((_, k) => k !== i));
    onelegir(null);
  }

  function agarrar(e: PointerEvent, i: number) {
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    arrastrando = i;
    onelegir(i);
  }

  function mover(e: PointerEvent, i: number) {
    const b = cadena.bandas[i];
    if (arrastrando !== i || !b) return;
    const { hz, db } = lugar(e);
    cambiar(i, SIN_GANANCIA.has(b.tipo) ? { hz } : { hz, db });
  }

  function girar(e: WheelEvent) {
    const b = elegida === null ? undefined : cadena.bandas[elegida];
    if (elegida === null || !b || !(e.target as Element).closest('.punto')) return;
    e.preventDefault();
    cambiar(elegida, { q: acotar(b.q * (e.deltaY < 0 ? 1.12 : 1 / 1.12), 0.1, 18) });
  }

  function teclear(e: KeyboardEvent, i: number) {
    const b = cadena.bandas[i];
    if (!b) return;
    const db = e.shiftKey ? 0.1 : 0.5;
    const salto = e.shiftKey ? 1.01 : 1.06;
    const cambios: Record<string, Partial<BandaEq>> = {
      ArrowUp: { db: acotar(b.db + db, -24, 24) },
      ArrowDown: { db: acotar(b.db - db, -24, 24) },
      ArrowRight: { hz: acotar(b.hz * salto, 20, 20_000) },
      ArrowLeft: { hz: acotar(b.hz / salto, 20, 20_000) },
      '+': { q: acotar(b.q * 1.12, 0.1, 18) },
      '-': { q: acotar(b.q / 1.12, 0.1, 18) }
    };
    const cambio = cambios[e.key];
    if (cambio) cambiar(i, cambio);
    else if (e.key === 'Delete' || e.key === 'Backspace') quitar(i);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="marco" bind:clientWidth={ancho}>
  <!-- La rueda se escucha sin `passive`: sobre un punto no debe mover la página. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <svg
    bind:this={lienzo}
    viewBox="0 0 {ancho} {ALTO}"
    height={ALTO}
    role="group"
    aria-label={t.curva}
    ondblclick={anadir}
    onkeydown={(e) => {
      if (e.key === 'Insert') poner({ hz: 1000, db: 0 });
    }}
    onwheel={girar}
  >
    {#each MARCAS_HZ as hz (hz)}
      <line class="guia" x1={xDe(hz) * ancho} x2={xDe(hz) * ancho} y1="0" y2={ALTO} />
      <text x={xDe(hz) * ancho + 4} y={ALTO - 6}>{hz >= 1000 ? `${hz / 1000}k` : hz}</text>
    {/each}
    {#each MARCAS_DB as db (db)}
      <line
        class="guia"
        class:cero={db === 0}
        x1="0"
        x2={ancho}
        y1={yDe(db) * ALTO}
        y2={yDe(db) * ALTO}
      />
      <text x="6" y={yDe(db) * ALTO - 4}>{db > 0 ? `+${db}` : db}</text>
    {/each}
    <path class="espectro" d={fondo} />
    <path class="relleno" d={relleno} />
    <path class="curva" d={linea} />
    {#each cadena.bandas as b, i (i)}
      <g
        class="punto"
        class:elegido={elegida === i}
        class:apagado={!b.activa}
        role="button"
        tabindex="0"
        aria-label={t.punto(textoHz(b.hz), textoDb(b.db))}
        aria-pressed={elegida === i}
        onpointerdown={(e) => agarrar(e, i)}
        onpointermove={(e) => mover(e, i)}
        onpointerup={() => (arrastrando = null)}
        onpointercancel={() => (arrastrando = null)}
        onfocus={() => onelegir(i)}
        onkeydown={(e) => teclear(e, i)}
      >
        <circle class="alcance" cx={xDe(b.hz) * ancho} cy={alturaDe(b)} r="18" />
        <circle class="nudo" cx={xDe(b.hz) * ancho} cy={alturaDe(b)} r="8" />
      </g>
    {/each}
  </svg>
</div>

<style>
  .marco {
    overflow: hidden;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-low);
  }

  svg {
    display: block;
    width: 100%;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }

  .guia {
    stroke: var(--m3c-outline-variant);
    stroke-width: 1;
    opacity: 0.4;
  }

  .guia.cero {
    opacity: 1;
  }

  text {
    fill: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    pointer-events: none;
  }

  .espectro {
    fill: var(--m3c-tertiary);
    opacity: 0.22;
  }

  .relleno {
    fill: var(--m3c-primary);
    opacity: 0.14;
  }

  .curva {
    fill: none;
    stroke: var(--m3c-primary);
    stroke-width: 2.5;
    stroke-linejoin: round;
  }

  .punto {
    cursor: grab;
  }

  .punto:active {
    cursor: grabbing;
  }

  .alcance {
    fill: var(--m3c-primary);
    opacity: 0;
  }

  .punto:hover .alcance,
  .elegido .alcance {
    opacity: 0.2;
  }

  .punto:focus-visible .alcance {
    stroke: var(--m3c-primary);
    stroke-width: 2;
    opacity: 0.6;
  }

  .nudo {
    fill: var(--m3c-primary);
    stroke: var(--m3c-surface);
    stroke-width: 2;
  }

  .apagado .nudo {
    fill: var(--m3c-outline);
  }
</style>
