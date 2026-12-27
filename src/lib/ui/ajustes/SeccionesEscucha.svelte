<!--
  @component
  Ajustes > Reproducción y Apariencia: la normalización, los temas y las
  tipografías. Se cargan aparte del arranque (`check-paquete`).
-->
<script lang="ts">
  import { DESIGN_STYLE_CATALOG } from '#lib/ui/lenguajes/base/contrato.ts';
  import { GRUPOS_TEMAS } from '#lib/ui/ordenTemas.ts';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { IDIOMAS, idioma, NOMBRE_DEL_IDIOMA, textos } from '#lib/i18n/index.ts';
  import type { TemaDelCatalogo } from '#lib/ui/temas.ts';

  interface Props {
    seccion?: 'reproduccion' | 'apariencia';
  }
  let { seccion }: Props = $props();

  const t = textos.ajustes;
  const ta = textosAparte.apariencia;
  const TIPOGRAFIAS = [
    'Inter',
    'Fira Sans',
    'IBM Plex Sans',
    'Atkinson Hyperlegible',
    'Source Sans 3'
  ];
  const ESCALAS = [75, 90, 100, 110, 125, 150];
  let grupoEscala = $state<HTMLElement>();

  /**
   * Cambiar el tamaño recoloca toda la página: sin esto, lo que se acababa de
   * pulsar se iba de la vista y había que buscarlo para probar otro.
   */
  async function elegirEscala(e: number) {
    await aparienciaActual.cambiar('escala', e);
    requestAnimationFrame(() => grupoEscala?.scrollIntoView({ block: 'center' }));
  }

  // Los 100 temas se cargan aparte: no pesan en el arranque (`check-paquete`).
  let temas = $state<readonly TemaDelCatalogo[]>([]);
  $effect(() => {
    void import('#lib/ui/temas.ts').then((m) => (temas = m.TEMAS));
  });
</script>

{#if !seccion || seccion === 'reproduccion'}
  <section id="reproduccion" aria-labelledby="t-reproduccion">
    <h2 id="t-reproduccion">{t.reproduccion}</h2>
    <label class="ajuste interruptor">
      <span class="rotulo">{t.normalizar}<small>{t.normalizarAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={reproductor.instantanea.normalizar}
        onchange={(e) => reproductor.orden({ tipo: 'normalizar', activo: e.currentTarget.checked })}
      />
    </label>
    <label class="ajuste interruptor">
      <span class="rotulo">{t.seguirEnBandeja}<small>{t.seguirEnBandejaAyuda}</small></span>
      <input
        type="checkbox"
        role="switch"
        checked={aparienciaActual.actual.seguirEnBandeja}
        onchange={(e) => aparienciaActual.cambiar('seguirEnBandeja', e.currentTarget.checked)}
      />
    </label>
  </section>
{/if}

{#if !seccion || seccion === 'apariencia'}
  <section id="apariencia" aria-labelledby="t-apariencia">
    <h2 id="t-apariencia">{t.apariencia}</h2>

    <div class="ajuste">
      <span class="rotulo">{ta.idioma}<small>{ta.idiomaAyuda}</small></span>
      <div class="escalas" role="radiogroup" aria-label={ta.idioma}>
        {#each IDIOMAS as i (i)}
          <button
            type="button"
            role="radio"
            lang={i}
            aria-checked={idioma() === i}
            class:activa={idioma() === i}
            onclick={() => void aparienciaActual.cambiar('idioma', i)}
          >
            {NOMBRE_DEL_IDIOMA[i]}
          </button>
        {/each}
      </div>
    </div>

    <h3>{t.lenguajeDiseno}</h3>
    <div class="lenguajes" role="radiogroup" aria-label={t.lenguajeDiseno}>
      {#each DESIGN_STYLE_CATALOG as estilo (estilo.id)}
        <button
          type="button"
          role="radio"
          class="lenguaje"
          aria-checked={aparienciaActual.actual.lenguajeDiseno === estilo.id}
          onclick={() => void aparienciaActual.cambiar('lenguajeDiseno', estilo.id)}
        >
          <span class="muestra-lenguaje" data-estilo={estilo.id} aria-hidden="true"
            ><i></i><span><i></i><i></i></span></span
          >
          <strong>{estilo.labels[idioma()]}</strong><small>{estilo.descriptions[idioma()]}</small>
        </button>
      {/each}
    </div>
    {#each GRUPOS_TEMAS as grupo (grupo)}
      <h3>{t.gruposTemas[grupo]}</h3>
      <div class="temas" role="radiogroup" aria-label={t.gruposTemas[grupo]}>
        {#each temas.filter((tema) => tema.grupo === grupo) as tema (tema.id)}
          {@const elegido = aparienciaActual.actual.tema === tema.id}
          <button
            type="button"
            role="radio"
            class="tema"
            class:elegido
            aria-checked={elegido}
            onclick={() => aparienciaActual.cambiar('tema', tema.id)}
          >
            <span
              class="maqueta-tema"
              style:--fondo={tema.colores.fondo}
              style:--superficie={tema.colores.superficie}
              style:--elevado={tema.colores.fondoElevado}
              style:--acento={tema.colores.acento}
              aria-hidden="true"
            >
              <span class="maqueta-lateral"></span>
              <span class="maqueta-principal">
                <span class="maqueta-cabecera"></span>
                <span class="maqueta-cuerpo">
                  <span class="maqueta-tarjeta"></span>
                  <span class="maqueta-boton"></span>
                </span>
              </span>
            </span>
            <span class="nombre-tema">{ta.nombresTemas[tema.id] ?? tema.nombre}</span>
          </button>
        {/each}
      </div>
    {/each}

    <h3>{t.tipografia}</h3>
    <div class="tipografias" role="radiogroup" aria-label={t.tipografia}>
      {#each TIPOGRAFIAS as familia (familia)}
        {@const elegida = aparienciaActual.actual.tipografia === familia}
        <button
          type="button"
          role="radio"
          class="tipografia"
          class:elegido={elegida}
          aria-checked={elegida}
          style:font-family={`'${familia}'`}
          onclick={() => aparienciaActual.cambiar('tipografia', familia)}
        >
          <strong>{familia.replace(/^IBM /, '')}</strong>
          <span>{t.muestra}</span>
        </button>
      {/each}
    </div>

    <div class="ajuste">
      <span class="rotulo">{t.escala}</span>
      <div class="escalas" role="radiogroup" aria-label={t.escala} bind:this={grupoEscala}>
        {#each ESCALAS as e (e)}
          <button
            type="button"
            role="radio"
            aria-checked={aparienciaActual.actual.escala === e}
            class:activa={aparienciaActual.actual.escala === e}
            onclick={() => void elegirEscala(e)}
          >
            {t.porcentaje(e)}
          </button>
        {/each}
      </div>
    </div>
    <label class="ajuste interruptor">
      <span class="rotulo">{t.colorPortada}</span>
      <input
        type="checkbox"
        role="switch"
        checked={aparienciaActual.actual.colorPorPortada}
        onchange={(e) => aparienciaActual.cambiar('colorPorPortada', e.currentTarget.checked)}
      />
    </label>
  </section>
{/if}

<style>
  .lenguajes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--ns-espacio-3);
  }
  .lenguaje {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-3);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    cursor: pointer;
    text-align: left;
  }
  .lenguaje[aria-checked='true'] {
    border-color: var(--m3c-primary);
  }
  .lenguaje small {
    color: var(--m3c-on-surface-variant);
  }
  .muestra-lenguaje {
    display: flex;
    width: 100%;
    height: 4rem;
    gap: var(--ns-espacio-2);
    background: var(--m3c-surface);
    padding: var(--ns-espacio-2);
  }
  .muestra-lenguaje i {
    display: block;
    background: var(--m3c-primary-container);
    width: 1rem;
    height: 100%;
    border-radius: var(--ns-radio-sm);
  }
  .muestra-lenguaje span {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--ns-espacio-1);
  }
  .muestra-lenguaje span i {
    width: 100%;
  }
  .muestra-lenguaje[data-estilo='material'] {
    border-radius: var(--ns-radio-lg);
  }
  .muestra-lenguaje[data-estilo='cupertino'] > i {
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
  }
  .muestra-lenguaje[data-estilo='fluent'] i {
    border-radius: 0;
    border-left: 3px solid var(--m3c-primary);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    scroll-margin-top: var(--ns-espacio-4);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  h3 {
    margin: var(--ns-espacio-3) 0 0;
    font-size: var(--ns-texto-md);
  }

  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .escalas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
  }

  .escalas button {
    min-width: 3.5rem;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 0;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }

  .escalas button:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .escalas button.activa {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .rotulo small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }

  input[type='checkbox'] {
    /* Con un rótulo largo al lado, el flex lo encogía y el interruptor se rompía. */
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
      background var(--ns-duracion-corta) var(--ns-curva),
      width var(--ns-duracion-corta) var(--ns-curva),
      height var(--ns-duracion-corta) var(--ns-curva);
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

  .temas {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
    gap: var(--ns-espacio-2);
  }

  .tema,
  .tipografia {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-2);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-campo);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .tema.elegido,
  .tipografia.elegido {
    border-color: var(--m3c-primary);
  }

  /* La maqueta dibuja la interfaz en miniatura con los colores del tema */
  .maqueta-tema {
    position: relative;
    display: flex;
    width: 100%;
    height: 3.5rem;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--fondo);
  }

  .maqueta-lateral {
    width: 24%;
    height: 100%;
    background: var(--superficie);
  }

  .maqueta-principal {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .maqueta-cabecera {
    width: 100%;
    height: 30%;
    background: var(--elevado);
  }

  .maqueta-cuerpo {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1);
  }

  .maqueta-tarjeta {
    flex: 1 1 auto;
    height: 80%;
    border-radius: var(--ns-radio-sm);
    background: var(--superficie);
  }

  .maqueta-boton {
    width: 1rem;
    height: 80%;
    border-radius: var(--ns-radio-sm);
    background: var(--acento);
  }

  .nombre-tema {
    overflow: hidden;
    font-size: var(--ns-texto-xs);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .tipografias {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--ns-espacio-2);
  }

  .tipografia span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }
</style>
