<!--
  @component
  Sacar lo que se ve: la hoja de acordes en texto o PDF; la parte, en PDF; y las
  notas, en MusicXML o MIDI para otros programas.
-->
<script lang="ts">
  import {
    type ArchivoMusico,
    type Hoja,
    musicoExportar,
    musicoExportarPdf,
    musicoExportarTexto
  } from '#lib/core/ipc/musico.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosMusico } from '#lib/i18n/musico.ts';
  import Icon from '#lib/ui/Icon.svelte';

  import { enTexto, renglones, versos } from './hoja.ts';
  import { musico } from './musico.svelte.ts';
  import { conBemoles, nombreAcorde, nombreNota, subir } from './teoria.ts';

  interface Props {
    hoja: Hoja;
  }

  let { hoja }: Props = $props();
  const t = textosMusico.exportar;
  let todas = $state(false);
  let ocupado = $state(false);

  const acordes = $derived(musico.pestana === 'acordes');

  function detalle() {
    const b = conBemoles(hoja.tonalidad);
    const n = nombreNota(hoja.tonalidad.tonica, b, musico.gustos.notacion);
    const a = textosMusico.ajustar;
    return [
      ...(acordes ? [] : [textosMusico.partes[musico.parte]]),
      t.tonalidad(hoja.tonalidad.menor ? a.menor(n) : a.mayor(n)),
      ...(acordes && musico.capo > 0 ? [t.capo(musico.capo)] : []),
      t.ritmo(Math.round(hoja.bpm))
    ].join('   ');
  }

  function texto(cabecera: readonly string[]) {
    const b = conBemoles(hoja.tonalidad);
    return enTexto(
      cabecera,
      renglones(hoja, versos(musico.letra, musico.preparada, hoja.duracion)),
      (i) => {
        const a = hoja.acordes[i]?.acorde;
        return a ? nombreAcorde(subir(a, -musico.capo), b, musico.gustos.notacion) : '';
      },
      (s) => textosMusico.seccion[s] ?? s
    );
  }

  async function guardar(hacer: (pista: number) => Promise<boolean>) {
    const id = musico.pista?.id;
    if (id === undefined || ocupado) return;
    ocupado = true;
    try {
      if (await hacer(id)) notificar.exito(t.hecho);
    } catch {
      notificar.error(t.fallo);
    } finally {
      ocupado = false;
    }
  }

  async function pdf(pista: number) {
    const [m, { obraDe }] = await Promise.all([import('./paginas.ts'), import('./obra.ts')]);
    const cabecera = { titulo: hoja.titulo, artista: hoja.artista, detalle: detalle() };
    if (acordes) return musicoExportarPdf(pista, await m.deTexto(cabecera, texto([]).trim()));
    const cuerdas = musico.pestana === 'tablatura' ? musico.cuerdas.length : null;
    const obra = obraDe(hoja, musico.compases ?? [], musico.parte, cuerdas, musico.gustos.notacion);
    return musicoExportarPdf(pista, await m.deObra(cabecera, obra));
  }

  const notas = (archivo: ArchivoMusico) => (pista: number) =>
    musicoExportar(pista, archivo, todas ? hoja.partes : [musico.parte], musico.semitonos);
</script>

<div class="exportar" role="group" aria-label={t.boton}>
  <Icon nombre="exportar" tamano={16} />
  <button
    type="button"
    class="chip"
    disabled={ocupado || (!acordes && !musico.compases)}
    onclick={() => void guardar(pdf)}>{ocupado ? t.preparando : t.pdf}</button
  >
  {#if acordes}
    <button
      type="button"
      class="chip"
      disabled={ocupado}
      onclick={() =>
        void guardar((p) => musicoExportarTexto(p, texto([hoja.titulo, hoja.artista, detalle()])))}
      >{t.texto}</button
    >
  {:else}
    <button
      type="button"
      class="chip"
      disabled={ocupado}
      onclick={() => void guardar(notas('musicXml'))}>{t.musicXml}</button
    >
    <button
      type="button"
      class="chip"
      disabled={ocupado}
      onclick={() => void guardar(notas('midi'))}>{t.midi}</button
    >
    {#if hoja.partes.length > 1}
      <label><input type="checkbox" bind:checked={todas} />{t.todas}</label>
    {/if}
  {/if}
</div>

<style>
  .exportar,
  label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  input {
    accent-color: var(--m3c-primary);
  }

  .chip {
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .chip:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  :disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
