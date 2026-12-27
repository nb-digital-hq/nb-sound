<!--
  @component
  Pedir algo para muchas canciones a la vez: las favoritas, una playlist o toda la
  biblioteca, que se confirma antes.
-->
<script lang="ts">
  import type { GrupoPistas, Preparado } from '#lib/bindings/index.ts';
  import { type PlaylistResumen, playlistsListar } from '#lib/core/ipc/index.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import VerLasListas from '#lib/ui/biblioteca/VerLasListas.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  interface Props {
    titulo: string;
    /** Lo que se confirma antes de pedir toda la biblioteca. */
    confirmar: string;
    /** Dice si se puede pedir: sin lo que hace falta, quien llama lo ofrece. */
    listo: () => boolean;
    onpedir: (grupo: GrupoPistas) => void;
    /** Ofrece ver en la biblioteca las que ya lo tienen. */
    ver?: { con: Preparado; oncerrar: () => void } | null;
    /** Cuántas tienen ya el karaoke y saldrían enseguida; con 0 no se ofrece. */
    conKaraoke?: number;
  }

  const { titulo, confirmar, listo, onpedir, ver = null, conKaraoke = 0 }: Props = $props();
  const t = textosLetras.cola;

  let playlists = $state<PlaylistResumen[]>([]);
  let confirmando = $state(false);

  $effect(() => {
    void playlistsListar({ texto: null, categoria: null, orden: 'nombreAsc' })
      .then((p) => (playlists = p.filter((x) => x.numPistas > 0)))
      .catch(() => undefined);
  });

  const opciones = $derived([
    { valor: 0, etiqueta: t.playlist, icono: 'playlists' as const },
    ...playlists.map((p) => ({ valor: p.id, etiqueta: p.nombre, icono: 'playlists' as const }))
  ]);

  function pedir(grupo: GrupoPistas) {
    if (listo()) onpedir(grupo);
  }
</script>

<div class="botones" role="group" aria-label={titulo}>
  {#if ver}<VerLasListas {...ver} />{/if}
  {#if conKaraoke > 0}
    <button type="button" class="boton" onclick={() => pedir({ tipo: 'conKaraoke' })}>
      <Icon nombre="microfono" tamano={16} />{t.conKaraoke(conKaraoke)}
    </button>
  {/if}
  <button type="button" class="boton" onclick={() => pedir({ tipo: 'favoritas' })}>
    <Icon nombre="favorito" tamano={16} />{t.favoritas}
  </button>
  {#if playlists.length > 0}
    <MenuSelector
      {opciones}
      valor={0}
      controlado
      ariaLabel={t.playlist}
      onchange={(id) => {
        if (id !== 0) pedir({ tipo: 'playlist', id });
      }}
    />
  {/if}
  <button
    type="button"
    class="boton"
    onclick={() => {
      if (listo()) confirmando = true;
    }}
  >
    <Icon nombre="biblioteca" tamano={16} />{t.biblioteca}
  </button>
</div>

<DialogoConfirmar
  abierto={confirmando}
  {titulo}
  mensaje={confirmar}
  onconfirmar={() => {
    confirmando = false;
    onpedir({ tipo: 'biblioteca' });
  }}
  oncerrar={() => (confirmando = false)}
/>

<style>
  .botones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.5rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .boton:hover {
    background: var(--m3c-surface-container-highest);
  }
</style>
