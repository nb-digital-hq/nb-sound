<!--
  @component
  Los filtros de las letras: tema, ánimo, energía, idioma y década, que se combinan. Solo
  se ofrece lo que hay en la biblioteca.
-->
<script lang="ts">
  import type { EstadoVersos, Intencion, NivelEnergia, Tema } from '#lib/core/ipc/versos.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { localeActual } from '#lib/i18n/idioma.svelte.ts';
  import { textosVersos } from '#lib/i18n/versos.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { estadoBuscar } from './estado.svelte.ts';

  interface Props {
    estado: EstadoVersos;
    /** En un tema abierto, elegir otro sobra. */
    conTema?: boolean;
  }

  let { estado, conTema = true }: Props = $props();
  const t = textosVersos.filtros;
  const f = $derived(estadoBuscar.filtros);

  const cualquiera = $derived({ valor: '', etiqueta: t.cualquiera });
  const temas = $derived([
    cualquiera,
    ...Object.entries(textosVersos.temas.nombres).map(([valor, etiqueta]) => ({ valor, etiqueta }))
  ]);
  const animos = $derived([
    cualquiera,
    ...Object.entries(textosAparte.descubrir.intenciones).map(([valor, etiqueta]) => ({
      valor,
      etiqueta: etiqueta.charAt(0).toLocaleUpperCase(localeActual()) + etiqueta.slice(1)
    }))
  ]);
  const energias = $derived([
    cualquiera,
    ...Object.entries(t.energias).map(([valor, etiqueta]) => ({ valor, etiqueta }))
  ]);
  const idiomas = $derived.by(() => {
    const locale = localeActual();
    const nombres = new Intl.DisplayNames([locale], { type: 'language' });
    return [
      cualquiera,
      ...estado.idiomas.map((valor) => {
        const n = nombres.of(valor) ?? valor;
        return { valor, etiqueta: n.charAt(0).toLocaleUpperCase(locale) + n.slice(1) };
      })
    ];
  });
  const decadas = $derived([
    cualquiera,
    ...estado.decadas.map((d) => ({ valor: String(d), etiqueta: t.decadaDe(d) }))
  ]);
  const alguno = $derived(
    Object.entries(f).some(([cual, valor]) => valor !== null && (conTema || cual !== 'tema'))
  );
</script>

<div class="filtros">
  {#if conTema && estado.entendidas > 0}
    <MenuSelector
      rotulo={t.tema}
      opciones={temas}
      valor={f.tema ?? ''}
      controlado
      onchange={(v) => (estadoBuscar.filtros.tema = (v || null) as Tema | null)}
    />
  {/if}
  <MenuSelector
    rotulo={t.animo}
    opciones={animos}
    valor={f.animo ?? ''}
    controlado
    onchange={(v) => (estadoBuscar.filtros.animo = (v || null) as Intencion | null)}
  />
  <MenuSelector
    rotulo={t.energia}
    opciones={energias}
    valor={f.energia ?? ''}
    controlado
    onchange={(v) => (estadoBuscar.filtros.energia = (v || null) as NivelEnergia | null)}
  />
  {#if estado.idiomas.length > 1}
    <MenuSelector
      rotulo={t.idioma}
      opciones={idiomas}
      valor={f.idioma ?? ''}
      controlado
      onchange={(v) => (estadoBuscar.filtros.idioma = v || null)}
    />
  {/if}
  {#if estado.decadas.length > 1}
    <MenuSelector
      rotulo={t.decada}
      opciones={decadas}
      valor={f.decada === null ? '' : String(f.decada)}
      controlado
      onchange={(v) => (estadoBuscar.filtros.decada = v ? Number(v) : null)}
    />
  {/if}
  {#if alguno}
    <button type="button" class="quitar" onclick={() => estadoBuscar.quitarFiltros()}>
      {t.quitar}
    </button>
  {/if}
</div>

<style>
  .filtros {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .quitar {
    height: 2.125rem;
    padding: 0 var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .quitar:hover {
    background: var(--m3c-surface-container-high);
  }
</style>
