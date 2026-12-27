<!--
  @component
  El ecualizador de diez bandas con sus preselecciones. Suena en lugar de la
  mejora de sonido: con una encendida, la otra espera a que se apague.
-->
<script lang="ts">
  import { type PreseleccionEcualizador, preseleccionesEcualizador } from '#lib/core/ipc/index.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { estudio } from './estado.svelte.ts';

  const t = textosEstudio.sencillo;
  const nombres = textosAparte.apariencia.preseleccionesEq;
  const BANDAS = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];

  let preselecciones = $state.raw<PreseleccionEcualizador[]>([]);
  $effect(() => {
    void preseleccionesEcualizador()
      .then((p) => (preselecciones = p))
      .catch(() => undefined);
  });

  const eq = $derived(estudio.eq);
  const bloqueado = $derived(estudio.sonido?.encendido === true);

  function elegir(indice: string) {
    const p = indice === '' ? undefined : preselecciones[Number(indice)];
    if (!p) return;
    soltar();
    estudio.ecualizar({
      activo: true,
      preseleccion: Number(indice),
      bandas: [...p.bandasDb],
      preamp: p.preampDb
    });
  }

  // Los deslizadores mandan a la pausa: arrastrar no es una orden por píxel.
  let arrastre = $state.raw<number[] | null>(null);
  let espera: ReturnType<typeof setTimeout> | undefined;
  const bandas = $derived(arrastre ?? eq?.bandas ?? []);

  /** Dónde queda el mando, en tanto por ciento del carril desde abajo. */
  const altura = (db: number) => ((db + 20) / 40) * 100;

  function soltar() {
    clearTimeout(espera);
    arrastre = null;
  }

  function enviar() {
    if (!eq || !arrastre) return;
    const nuevas = arrastre;
    soltar();
    estudio.ecualizar({ ...eq, preseleccion: null, bandas: nuevas });
  }

  function mover(k: number, valor: number) {
    arrastre = bandas.map((v, i) => (i === k ? valor : v));
    clearTimeout(espera);
    espera = setTimeout(enviar, 120);
  }

  // Al salir de la vista, lo último que se movió también se guarda.
  $effect(() => () => enviar());

  function encender(activo: boolean) {
    enviar();
    if (eq) estudio.ecualizar({ ...eq, activo });
  }
</script>

{#if eq}
  <section class="tarjeta" aria-labelledby="t-sencillo">
    <label class="interruptor">
      <span class="rotulo" id="t-sencillo"
        >{t.titulo}<small>{bloqueado ? t.bloqueado : t.ayuda}</small></span
      >
      <input
        type="checkbox"
        role="switch"
        checked={eq.activo}
        disabled={bloqueado}
        onchange={(e) => encender(e.currentTarget.checked)}
      />
    </label>
    {#if eq.activo}
      <div class="fila">
        <span>{t.preseleccion}</span>
        <MenuSelector
          ariaLabel={t.preseleccion}
          opciones={[
            ...(eq.preseleccion === null || arrastre
              ? [{ valor: '', etiqueta: t.personalizado }]
              : []),
            ...preselecciones.map((p, i) => ({
              valor: String(i),
              etiqueta: nombres[i] ?? p.nombre
            }))
          ]}
          valor={eq.preseleccion === null || arrastre ? '' : String(eq.preseleccion)}
          onchange={elegir}
        />
      </div>
      <div class="bandas">
        {#each bandas as valor, k (k)}
          <label class="banda">
            <span class="db">{valor > 0 ? '+' : ''}{valor.toFixed(1)}</span>
            <input
              type="range"
              min="-20"
              max="20"
              step="0.1"
              value={valor}
              style:--desde={`${Math.min(altura(valor), 50)}%`}
              style:--hasta={`${Math.max(altura(valor), 50)}%`}
              aria-label={t.banda(BANDAS[k] ?? '')}
              oninput={(e) => mover(k, Number(e.currentTarget.value))}
            />
            <span class="hz">{BANDAS[k]}</span>
          </label>
        {/each}
      </div>
    {/if}
  </section>
{/if}

<style>
  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .interruptor {
    display: flex;
    flex-direction: row-reverse;
    align-items: center;
    justify-content: flex-end;
    gap: var(--ns-espacio-3);
    cursor: pointer;
  }

  .interruptor:has(:disabled) {
    cursor: default;
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    font-weight: 600;
  }

  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
  }

  .fila {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .bandas {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: var(--ns-espacio-2);
  }

  .banda {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .banda input {
    writing-mode: vertical-lr;
    direction: rtl;
    appearance: none;
    -webkit-appearance: none;
    width: 1.5rem;
    height: 9rem;
    margin: 0;
    /* El color va de 0 dB al mando: se ve cuánto sube o baja cada banda. */
    background: linear-gradient(
        to top,
        var(--m3c-outline-variant) var(--desde),
        var(--m3c-primary) var(--desde) var(--hasta),
        var(--m3c-outline-variant) var(--hasta)
      )
      center / var(--ns-espacio-1) 100% no-repeat;
    cursor: pointer;
  }

  .banda input::-webkit-slider-thumb {
    appearance: none;
    -webkit-appearance: none;
    width: 1.25rem;
    height: 1.25rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
  }

  .db,
  .hz {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  input[role='switch'] {
    flex-shrink: 0;
    appearance: none;
    -webkit-appearance: none;
    position: relative;
    width: 3rem;
    height: 1.75rem;
    margin: 0;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    cursor: pointer;
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  input[role='switch']::before {
    content: '';
    position: absolute;
    top: 50%;
    left: 0.25rem;
    width: 1rem;
    height: 1rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-outline);
    transform: translateY(-50%);
    transition: transform var(--ns-duracion-corta) var(--ns-curva);
  }

  input[role='switch']:checked {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
  }

  input[role='switch']:checked::before {
    background: var(--m3c-on-primary);
    transform: translate(1.25rem, -50%);
  }

  input[role='switch']:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
