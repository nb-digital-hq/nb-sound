<!--
  @component
  La banda de un artista: quién está, cómo es cada uno y los colores de sus luces. Se
  ve en vivo, en 2D o en 3D según la vista del concierto que se prepara.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import type {
    BandaConcierto,
    Dibujo,
    MusicoEscena,
    PapelBanda,
    VistaConcierto
  } from '#lib/bindings/index.ts';
  import { conciertoGuardarBanda } from '#lib/core/ipc/concierto.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';
  import Mando from '#lib/ui/estudio/Mando.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  import { bandaDe, propuestaDe } from './bandas';
  import { ROPA } from './colores';
  import Espejo from './editor/Espejo.svelte';
  import Paleta from './editor/Paleta.svelte';
  import Ropero2D from './editor/Ropero2D.svelte';
  import Ropero3D from './editor/Ropero3D.svelte';
  import { hay3D } from './motor';
  import { dibujoDe } from './mundo/aspecto';
  import { musicoAlAzar, PAPELES } from './propuesta';

  interface Props {
    artista: { id: number; nombre: string; pista: number };
    vista: VistaConcierto;
    oncerrar: () => void;
  }

  let { artista, vista, oncerrar }: Props = $props();

  const t = textosConcierto.banda;
  let dialogo: HTMLDialogElement;
  let banda = $state<BandaConcierto | null>(null);
  let papel = $state<PapelBanda>('voz');
  let sinCambios = $state(true);
  let guardando = $state(false);
  // En 2D siempre hay espejo; en 3D, si el equipo puede.
  const conEspejo = $derived(vista === '2d' || hay3D());

  const musico = $derived(banda?.miembros.find((m) => m.papel === papel) ?? null);
  const enLaBanda = $derived(banda?.miembros.map((m) => m.persona) ?? []);

  onMount(() => {
    dialogo.showModal();
    void bandaDe(artista.id, artista.nombre, artista.pista).then((b) => {
      banda = b;
    });
  });

  function cambiar(cambio: Partial<MusicoEscena>) {
    if (!musico) return;
    Object.assign(musico, cambio);
    sinCambios = false;
  }

  const redibujar = (cambio: Partial<Dibujo>) => {
    if (musico) cambiar({ dibujo: { ...dibujoDe(musico), ...cambio } });
  };

  function enEscena(p: PapelBanda, si: boolean) {
    if (!banda) return;
    banda.miembros = si
      ? [
          ...banda.miembros,
          musicoAlAzar(p, Math.random, banda.colores[0] ?? ROPA[8], null, enLaBanda)
        ]
      : banda.miembros.filter((m) => m.papel !== p);
    sinCambios = false;
  }

  function azar() {
    if (!banda || !musico) return;
    const nuevo = musicoAlAzar(
      papel,
      Math.random,
      banda.colores[Math.floor(Math.random() * 3)] ?? ROPA[8],
      null,
      enLaBanda
    );
    banda.miembros = banda.miembros.map((m) => (m.papel === papel ? nuevo : m));
    sinCambios = false;
  }

  /** Vuelve a la propuesta: al guardar, deja de haber una propia. */
  let propuesta = $state(false);
  async function volver() {
    banda = await propuestaDe(artista.nombre, artista.pista);
    propuesta = true;
    sinCambios = true;
  }

  async function guardar() {
    if (!banda) return;
    if (sinCambios && !propuesta) return oncerrar();
    guardando = true;
    try {
      const dato = $state.snapshot(banda);
      await conciertoGuardarBanda(artista.id, propuesta && sinCambios ? null : dato);
      oncerrar();
    } catch {
      notificar.error(t.error);
    } finally {
      guardando = false;
    }
  }
</script>

<dialog
  bind:this={dialogo}
  class="dialogo"
  aria-label={t.titulo(artista.nombre)}
  oncancel={(e) => {
    e.preventDefault();
    oncerrar();
  }}
>
  <header>
    <div>
      <h2>{t.titulo(artista.nombre)}</h2>
      <p>{t.ayuda}</p>
    </div>
    <button
      type="button"
      class="redondo"
      aria-label={t.cancelar}
      title={t.cancelar}
      onclick={oncerrar}
    >
      <Icon nombre="cerrar" tamano={18} />
    </button>
  </header>
  <div class="papeles" role="group" aria-label={t.enEscena}>
    {#each PAPELES as p (p)}
      <button
        type="button"
        class="ficha"
        class:activa={papel === p}
        class:falta={!banda?.miembros.some((m) => m.papel === p)}
        aria-pressed={papel === p}
        onclick={() => (papel = p)}>{t.papeles[p]}</button
      >
    {/each}
  </div>
  <div class="cuerpo" class:solo={!conEspejo}>
    {#if conEspejo}
      <Espejo {musico} {vista} luz={banda?.colores[0] ?? ROPA[8]} />
    {/if}
    <div class="ropero">
      {#if banda}
        <label class="interruptor">
          <span>{t.enEscena}</span>
          <input
            type="checkbox"
            role="switch"
            checked={!!musico}
            disabled={!!musico && banda.miembros.length === 1}
            onchange={(e) => enEscena(papel, e.currentTarget.checked)}
          />
        </label>
        {#if musico}
          {#if vista === '2d'}
            <Ropero2D dibujo={dibujoDe(musico)} oncambiar={redibujar} />
          {:else}
            <Ropero3D {musico} oncambiar={cambiar} />
          {/if}
          {#if papel !== 'voz' && papel !== 'coros'}
            <Paleta
              nombre={t.rasgos.colorDetalle}
              colores={ROPA}
              valor={musico.colorDetalle}
              onelegir={(c) => c && cambiar({ colorDetalle: c })}
            />
          {/if}
          <Mando
            nombre={t.rasgos.altura}
            valor={musico.altura}
            min={0.9}
            max={1.1}
            inicial={1}
            onmover={(v) =>
              cambiar({ altura: v, dibujo: musico && { ...dibujoDe(musico), altura: v } })}
          />
        {/if}
        <div class="rasgo">
          <span class="nombre">{t.luces}</span>
          <div class="luces">
            {#each banda.colores as c, i (i)}
              <input
                type="color"
                value={c}
                aria-label={t.luz(i + 1)}
                title={t.luz(i + 1)}
                onchange={(e) => {
                  if (!banda) return;
                  banda.colores[i] = e.currentTarget.value;
                  sinCambios = false;
                }}
              />
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </div>
  <footer>
    <button type="button" class="boton" disabled={!musico} onclick={azar}>
      <Icon nombre="aleatorio" tamano={16} />{t.azar}
    </button>
    <button type="button" class="boton" onclick={() => void volver()}>{t.propuesta}</button>
    <span class="hueco"></span>
    <button type="button" class="boton" onclick={oncerrar}>{t.cancelar}</button>
    <button
      type="button"
      class="boton relleno"
      disabled={guardando || !banda}
      onclick={() => void guardar()}
    >
      {t.guardar}
    </button>
  </footer>
</dialog>

<style>
  .dialogo {
    width: min(58rem, calc(100% - var(--ns-espacio-6)));
    max-height: calc(100% - var(--ns-espacio-6));
    padding: var(--ns-espacio-5);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .dialogo[open] {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  .dialogo::backdrop {
    background: var(--m3c-scrim);
    opacity: 0.5;
  }

  header,
  footer,
  .papeles,
  .interruptor,
  .luces {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  header {
    justify-content: space-between;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .papeles,
  footer {
    flex-wrap: wrap;
  }

  .cuerpo {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    gap: var(--ns-espacio-5);
    min-height: 0;
    flex: 1 1 24rem;
  }

  .cuerpo.solo {
    grid-template-columns: minmax(0, 1fr);
  }

  .ropero {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    min-height: 0;
    padding-right: var(--ns-espacio-2);
    overflow-y: auto;
  }

  .interruptor {
    justify-content: space-between;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .rasgo {
    display: grid;
    grid-template-columns: 6.5rem minmax(0, 1fr);
    align-items: center;
    gap: var(--ns-espacio-1) var(--ns-espacio-3);
    font-size: var(--ns-texto-sm);
  }

  .nombre {
    color: var(--m3c-on-surface-variant);
  }

  .luces input {
    width: 3rem;
    height: 2rem;
    padding: 0;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-sm);
    background: none;
    cursor: pointer;
  }

  .redondo {
    display: grid;
    place-items: center;
    flex: none;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    cursor: pointer;
  }

  .redondo:hover {
    background: var(--m3c-surface-variant);
  }

  .ficha,
  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .ficha:hover,
  .boton:hover {
    background: var(--m3c-surface-container-highest);
  }

  .ficha.falta {
    color: var(--m3c-on-surface-variant);
    border-style: dashed;
  }

  .ficha.activa {
    border: 1px solid var(--m3c-primary);
    background: color-mix(in srgb, var(--m3c-primary) 18%, transparent);
    color: var(--m3c-primary);
  }

  .boton.relleno {
    border-color: transparent;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .boton:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .hueco {
    flex: 1;
  }
</style>
