<!--
  @component
  El temporizador de sueño como opciones de menú: en cuánto se apaga la música
  (minutos, al acabar la canción o tras el próximo estribillo) y, si ya corre,
  cuánto queda y cancelarlo. Vive desplegado dentro del menú ··· de la barra de
  reproducción (`MenuBarra`); el estado es el del reproductor, así que cualquier
  otro sitio que lo monte ve lo mismo.
-->
<script lang="ts" module>
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { formatoTiempo } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';

  /** Lo que dice la opción del menú que despliega el temporizador. */
  export function resumenSueno(): string {
    const t = textosRadio.sueno;
    const s = reproductor.instantanea.sueno ?? null;
    if (!s) return t.titulo;
    if (s.apagando) return t.apagando;
    return s.quedanSeg !== null ? t.quedan(formatoTiempo(s.quedanSeg)) : t.titulo;
  }
</script>

<script lang="ts">
  import { reproductorSueno, type Sueno } from '#lib/core/ipc/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { modoBarra, suenosDe } from './barra/modos.ts';

  interface Props {
    /** Tras elegir: el menú se cierra o pliega el desplegable. */
    onelegir?: () => void;
  }

  const { onelegir }: Props = $props();
  const t = textosRadio.sueno;
  const sueno = $derived(reproductor.instantanea.sueno ?? null);

  const MINUTOS = [15, 30, 45, 60, 90] as const;
  const igual = (a: Sueno | undefined, b: Sueno) =>
    a?.tipo === b.tipo &&
    (a.tipo !== 'minutos' || (b.tipo === 'minutos' && a.minutos === b.minutos));

  // Las opciones dependen de lo que suena (`suenosDe`): «el próximo estribillo»
  // no existe en la radio en vivo, el DJ acaba la pista o la sesión, etc.
  const modoActual = $derived(modoBarra(reproductor.instantanea));
  const opciones = $derived.by<{ modo: Sueno; etiqueta: string }[]>(() => {
    const validas = suenosDe(modoActual);
    const finCancion =
      modoActual === 'dj' ? t.finPista : modoActual === 'mashup' ? t.finMashup : t.finCancion;
    const otras: { modo: Sueno; etiqueta: string }[] = [
      { modo: { tipo: 'finDeCancion' }, etiqueta: finCancion },
      { modo: { tipo: 'trasCoro' }, etiqueta: t.trasCoro },
      { modo: { tipo: 'finDeSesion' }, etiqueta: t.finSesion },
      { modo: { tipo: 'despedida' }, etiqueta: t.despedida }
    ];
    return [
      ...MINUTOS.map((m) => ({
        modo: { tipo: 'minutos', minutos: m } as Sueno,
        etiqueta: t.minutos(m)
      })),
      ...otras.filter((o) => validas.includes(o.modo.tipo))
    ];
  });

  async function dormir(modo: Sueno | null) {
    await reproductorSueno(modo).catch(() => undefined);
    onelegir?.();
  }
</script>

<div class="temporizador" role="group" aria-label={t.titulo}>
  {#each opciones as o (o.etiqueta)}
    {@const activa = igual(sueno?.modo, o.modo)}
    <button
      type="button"
      role="menuitemradio"
      class="opcion"
      class:activa
      aria-checked={activa}
      onclick={() => void dormir(o.modo)}
    >
      <span class="marca"
        >{#if activa}<Icon nombre="comprobado" tamano={16} />{/if}</span
      >
      {o.etiqueta}
    </button>
  {/each}
  {#if sueno}
    <button type="button" role="menuitem" class="opcion" onclick={() => void dormir(null)}>
      <span class="marca"><Icon nombre="cerrar" tamano={16} /></span>
      {t.cancelar}
    </button>
  {/if}
</div>

<style>
  .temporizador {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    margin: 0 0 var(--ns-espacio-1) var(--ns-espacio-5);
    padding-left: var(--ns-espacio-2);
    border-left: 2px solid var(--m3c-outline-variant);
  }

  .opcion {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--ns-texto-sm);
    text-align: left;
    cursor: pointer;
  }

  .opcion:hover,
  .opcion:focus-visible {
    background: var(--m3c-surface-container-highest);
  }

  .opcion.activa {
    color: var(--m3c-primary);
    font-weight: 600;
  }

  .marca {
    display: grid;
    place-items: center;
    width: 1rem;
    height: 1rem;
  }
</style>
