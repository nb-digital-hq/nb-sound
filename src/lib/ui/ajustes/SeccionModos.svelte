<!--
  @component
  Ajustes > Modo seguro y Ajustes > Karaoke (ADR-020). Cada cambio se guarda al
  momento, validado por el runtime, y se aplica a lo que suena. Las listas de
  palabras se guardan al salir del campo, no en cada tecla.
-->
<script lang="ts">
  import {
    type AjustesKaraoke,
    type AjustesModoSeguro,
    type CategoriaSegura,
    type Region,
    karaokeAjustes,
    karaokeGuardar,
    modoSeguroAjustes,
    modoSeguroGuardar
  } from '#lib/core/ipc/letras.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  interface Props {
    seccion: 'modoSeguro' | 'karaoke';
  }
  let { seccion }: Props = $props();

  const ts = textosAparte.modoSeguroAjustes;
  const tk = textosAparte.karaokeAjustes;

  /** "Mis palabras" no se elige: se activa sola al escribir alguna. */
  const CATEGORIAS: CategoriaSegura[] = [
    'groserias',
    'insultos',
    'sexual',
    'drogas',
    'violencia',
    'religion'
  ];

  const REGIONES: Region[] = [
    'mexico',
    'centroamerica',
    'caribe',
    'colombia',
    'venezuela',
    'peru',
    'chile',
    'rioplatense',
    'espana',
    'brasil',
    'portugal',
    'anglosajona'
  ];

  let seguro = $state<AjustesModoSeguro | null>(null);
  let karaoke = $state<AjustesKaraoke | null>(null);

  $effect(() => {
    void modoSeguroAjustes().then((a) => (seguro = a));
    void karaokeAjustes().then((a) => (karaoke = a));
  });

  async function guardarSeguro(cambio: Partial<AjustesModoSeguro>) {
    if (!seguro) return;
    try {
      seguro = await modoSeguroGuardar({ ...seguro, ...cambio });
    } catch {
      notificar.error(textosAparte.letrasConsola.error);
    }
  }

  async function guardarKaraoke(cambio: Partial<AjustesKaraoke>) {
    if (!karaoke) return;
    try {
      karaoke = await karaokeGuardar({ ...karaoke, ...cambio });
    } catch {
      notificar.error(textosAparte.letrasConsola.error);
    }
  }

  function alternarCategoria(c: CategoriaSegura, si: boolean) {
    if (!seguro) return;
    const categorias = si ? [...seguro.categorias, c] : seguro.categorias.filter((x) => x !== c);
    void guardarSeguro({ categorias });
  }

  function alternarRegion(r: Region, si: boolean) {
    if (!seguro) return;
    const regiones = si ? [...seguro.regiones, r] : seguro.regiones.filter((x) => x !== r);
    void guardarSeguro({ regiones });
  }

  const lineas = (texto: string) =>
    texto
      .split('\n')
      .map((l) => l.trim())
      .filter((l) => l.length > 0);
</script>

{#if seccion === 'modoSeguro' && seguro}
  <section id="modoSeguro" aria-labelledby="t-seguro">
    <h2 id="t-seguro">{ts.titulo}</h2>
    <p class="ayuda">{ts.ayuda}</p>

    <h3>{ts.categoriasTitulo}</h3>
    {#each CATEGORIAS as c (c)}
      <label class="ajuste interruptor">
        <span class="rotulo">{ts.categorias[c]}</span>
        <input
          type="checkbox"
          role="switch"
          checked={seguro.categorias.includes(c)}
          onchange={(e) => alternarCategoria(c, e.currentTarget.checked)}
        />
      </label>
    {/each}

    <label class="ajuste interruptor">
      <span class="rotulo">{ts.suaves}<small>{ts.suavesAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.suaves}
        onchange={(e) => void guardarSeguro({ suaves: e.currentTarget.checked })}
      />
    </label>
    <p class="ayuda">{ts.formasAyuda}</p>

    <h3>{ts.regionesTitulo}</h3>
    <p class="ayuda">{ts.regionesAyuda}</p>
    <div class="acciones-regiones">
      <button type="button" onclick={() => void guardarSeguro({ regiones: [...REGIONES] })}>
        {ts.regionesTodas}
      </button>
      <button type="button" onclick={() => void guardarSeguro({ regiones: [] })}>
        {ts.regionesNinguna}
      </button>
    </div>
    {#each REGIONES as r (r)}
      <label class="ajuste interruptor">
        <span class="rotulo">{ts.regiones[r]}</span>
        <input
          type="checkbox"
          role="switch"
          checked={seguro.regiones.includes(r)}
          onchange={(e) => alternarRegion(r, e.currentTarget.checked)}
        />
      </label>
    {/each}

    <label class="campo">
      <span class="rotulo">{ts.propias}<small>{ts.propiasAyuda}</small></span>
      <textarea
        rows="3"
        maxlength="40000"
        spellcheck="false"
        value={seguro.propias.join('\n')}
        onchange={(e) => void guardarSeguro({ propias: lineas(e.currentTarget.value) })}></textarea>
    </label>
    <label class="campo">
      <span class="rotulo">{ts.excepciones}<small>{ts.excepcionesAyuda}</small></span>
      <textarea
        rows="2"
        maxlength="40000"
        spellcheck="false"
        value={seguro.excepciones.join('\n')}
        onchange={(e) => void guardarSeguro({ excepciones: lineas(e.currentTarget.value) })}
      ></textarea>
    </label>

    <div class="ajuste">
      <span class="rotulo">{ts.efecto}</span>
      <MenuSelector
        opciones={[
          { valor: 'silencio', etiqueta: ts.efectos.silencio },
          { valor: 'atenuar', etiqueta: ts.efectos.atenuar },
          { valor: 'pitido', etiqueta: ts.efectos.pitido }
        ]}
        valor={seguro.efecto}
        ariaLabel={ts.efecto}
        onchange={(efecto) => void guardarSeguro({ efecto })}
      />
    </div>
    {#if seguro.efecto === 'atenuar'}
      <label class="ajuste">
        <span class="rotulo">{ts.atenuacion}</span>
        <span class="deslizador">
          <input
            type="range"
            min="-40"
            max="-6"
            step="1"
            value={seguro.atenuacionDb}
            onchange={(e) => void guardarSeguro({ atenuacionDb: Number(e.currentTarget.value) })}
          />
          <output>{ts.atenuacionValor(seguro.atenuacionDb)}</output>
        </span>
      </label>
    {/if}

    <label class="ajuste interruptor">
      <span class="rotulo">{ts.usarInstrumental}<small>{ts.usarInstrumentalAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.usarInstrumental}
        onchange={(e) => void guardarSeguro({ usarInstrumental: e.currentTarget.checked })}
      />
    </label>
    <label class="ajuste interruptor">
      <span class="rotulo">{ts.estricto}<small>{ts.estrictoAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.estrictoSobreInstrumental}
        onchange={(e) => void guardarSeguro({ estrictoSobreInstrumental: e.currentTarget.checked })}
      />
    </label>
    <label class="ajuste interruptor">
      <span class="rotulo">{ts.ocultarEnLetras}<small>{ts.ocultarEnLetrasAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.ocultarEnLetras}
        onchange={(e) => void guardarSeguro({ ocultarEnLetras: e.currentTarget.checked })}
      />
    </label>
    <label class="ajuste interruptor">
      <span class="rotulo">{ts.lineaCompleta}</span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.lineaCompleta}
        onchange={(e) => void guardarSeguro({ lineaCompleta: e.currentTarget.checked })}
      />
    </label>

    <div class="ajuste">
      <span class="rotulo">{ts.sinPreparar}<small>{ts.sinPrepararAyuda}</small></span>
      <MenuSelector
        opciones={[
          { valor: 'omitir', etiqueta: ts.sinPrepararOpciones.omitir },
          { valor: 'originalConAviso', etiqueta: ts.sinPrepararOpciones.originalConAviso },
          { valor: 'pausarYPreparar', etiqueta: ts.sinPrepararOpciones.pausarYPreparar }
        ]}
        valor={seguro.sinPreparar}
        ariaLabel={ts.sinPreparar}
        onchange={(sinPreparar) => void guardarSeguro({ sinPreparar })}
      />
    </div>
    <label class="ajuste interruptor">
      <span class="rotulo">{ts.recordar}</span>
      <input
        type="checkbox"
        role="switch"
        checked={seguro.recordar}
        onchange={(e) => void guardarSeguro({ recordar: e.currentTarget.checked })}
      />
    </label>
    <p class="ayuda">{ts.limite}</p>
  </section>
{:else if seccion === 'karaoke' && karaoke}
  <section id="karaoke" aria-labelledby="t-karaoke">
    <h2 id="t-karaoke">{tk.titulo}</h2>
    <p class="ayuda">{tk.ayuda}</p>
    <div class="ajuste">
      <span class="rotulo">{tk.sinInstrumental}</span>
      <MenuSelector
        opciones={[
          { valor: 'original', etiqueta: tk.sinInstrumentalOpciones.original },
          { valor: 'omitir', etiqueta: tk.sinInstrumentalOpciones.omitir },
          { valor: 'pausarYPreparar', etiqueta: tk.sinInstrumentalOpciones.pausarYPreparar }
        ]}
        valor={karaoke.sinInstrumental}
        ariaLabel={tk.sinInstrumental}
        onchange={(sinInstrumental) => void guardarKaraoke({ sinInstrumental })}
      />
    </div>
    <label class="ajuste">
      <span class="rotulo">{tk.transicion}</span>
      <span class="deslizador">
        <input
          type="range"
          min="20"
          max="300"
          step="10"
          value={karaoke.transicionMs}
          onchange={(e) => void guardarKaraoke({ transicionMs: Number(e.currentTarget.value) })}
        />
        <output>{tk.transicionValor(karaoke.transicionMs)}</output>
      </span>
    </label>
    <label class="ajuste interruptor">
      <span class="rotulo">{tk.recordar}</span>
      <input
        type="checkbox"
        role="switch"
        checked={karaoke.recordar}
        onchange={(e) => void guardarKaraoke({ recordar: e.currentTarget.checked })}
      />
    </label>
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  h3 {
    margin: var(--ns-espacio-3) 0 0;
    font-size: var(--ns-texto-md);
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }

  .acciones-regiones {
    display: flex;
    gap: var(--ns-espacio-2);
  }

  .acciones-regiones button {
    min-height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    cursor: pointer;
  }

  .acciones-regiones button:hover {
    background: var(--m3c-surface-container-highest);
  }

  .acciones-regiones button:focus-visible {
    outline: 2px solid var(--m3c-primary);
  }

  .campo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  textarea {
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    resize: vertical;
  }

  textarea:focus-visible {
    outline: 2px solid var(--m3c-primary);
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .rotulo small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }

  .deslizador {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  output {
    min-width: 4rem;
    font-size: var(--ns-texto-sm);
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  input[type='range'] {
    accent-color: var(--m3c-primary);
  }

  input[type='checkbox'] {
    flex-shrink: 0;
    appearance: none;
    -webkit-appearance: none;
    position: relative;
    width: 3rem;
    height: 1.75rem;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    cursor: pointer;
    transition:
      background var(--ns-duracion-corta) var(--ns-curva),
      border-color var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']::before {
    content: '';
    position: absolute;
    top: 50%;
    left: 0.25rem;
    transform: translateY(-50%);
    width: 1rem;
    height: 1rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-outline);
    transition:
      transform var(--ns-duracion-corta) var(--ns-curva),
      background var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']:checked {
    background: var(--m3c-primary);
    border-color: var(--m3c-primary);
  }

  input[type='checkbox']:checked::before {
    transform: translate(1.25rem, -50%);
    background: var(--m3c-on-primary);
    width: 1.25rem;
    height: 1.25rem;
  }

  input[type='checkbox']:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
</style>
