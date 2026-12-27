<!--
  @component
  Quién hizo una canción o un álbum (ADR-028). Todo se corrige aquí mismo.
-->
<script lang="ts">
  import {
    type Credito,
    type CreditosPista,
    creditosAlbum,
    creditosBuscar,
    creditosCorregir,
    creditosPista,
    type PapelCredito
  } from '#lib/core/ipc/creditos.ts';
  import type { PistaResumen } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosCreditos } from '#lib/i18n/creditos.ts';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  interface Props {
    pista?: PistaResumen;
    album?: { id: number; titulo: string };
    oncerrar: () => void;
  }

  let { pista, album, oncerrar }: Props = $props();
  const t = textosCreditos;
  const PAPELES = Object.keys(t.papeles) as PapelCredito[];

  type Fila = Credito & { canciones?: number };
  let datos = $state<CreditosPista | null>(null);
  let delAlbum = $state<Fila[] | null>(null);
  let buscando = $state(false);
  let editando = $state(false);
  let nombre = $state('');
  let papel = $state<PapelCredito>('voz');

  const lista = $derived<Fila[]>(delAlbum ?? datos?.creditos ?? []);
  const grupos = $derived(
    PAPELES.map((p) => ({ papel: p, filas: personas(lista.filter((c) => c.papel === p)) })).filter(
      (g) => g.filas.length > 0
    )
  );

  /** Quien toca varios instrumentos sale una vez, con todos. */
  function personas(filas: Fila[]) {
    const mapa = new Map<string, { nombre: string; detalles: string[]; canciones: number }>();
    for (const f of filas) {
      const p = mapa.get(f.nombre) ?? { nombre: f.nombre, detalles: [], canciones: 0 };
      if (f.detalle) p.detalles.push(t.instrumentos[f.detalle] ?? f.detalle);
      p.canciones = Math.max(p.canciones, f.canciones ?? 0);
      mapa.set(f.nombre, p);
    }
    return [...mapa.values()];
  }

  async function cargar(buscar: boolean) {
    if (album) {
      delAlbum = await creditosAlbum(album.id).catch(() => []);
      return;
    }
    if (!pista) return;
    datos = await creditosPista(pista.id).catch(() => null);
    // La primera vez se buscan solos; sin red, se enseña lo que haya.
    if (buscar && datos && !datos.buscados) await buscarAhora(false);
  }

  async function buscarAhora(pedido: boolean) {
    if (!pista || buscando) return;
    buscando = true;
    try {
      const algo = await creditosBuscar(pista.id);
      datos = await creditosPista(pista.id);
      if (pedido && !algo) notificar.informacion(t.nada);
    } catch {
      if (pedido) notificar.error(t.falloBuscar);
    } finally {
      buscando = false;
    }
  }

  $effect(() => {
    void cargar(true);
  });

  async function guardar(creditos: Credito[]) {
    if (!pista) return;
    try {
      await creditosCorregir(pista.id, creditos);
      datos = await creditosPista(pista.id);
    } catch {
      notificar.error(t.errorGuardar);
    }
  }

  function anadir(e: SubmitEvent) {
    e.preventDefault();
    if (!nombre.trim() || !datos) return;
    void guardar([...datos.creditos, { papel, nombre: nombre.trim(), detalle: '' }]);
    nombre = '';
  }

  const quitar = (p: PapelCredito, quien: string) =>
    guardar((datos?.creditos ?? []).filter((c) => c.papel !== p || c.nombre !== quien));
</script>

<Cajon
  titulo={t.titulo}
  subtitulo={pista ? `${pista.titulo} · ${pista.artista}` : album?.titulo}
  icono="artista"
  {oncerrar}
>
  <div class="creditos">
    {#if buscando || (!datos && !delAlbum)}
      <p role="status">{t.buscando}</p>
    {:else if grupos.length === 0}
      <p>{album ? t.ningunoAlbum : t.ninguno}</p>
    {/if}
    {#each grupos as g (g.papel)}
      <section>
        <h3>{t.papeles[g.papel]}</h3>
        <ul>
          {#each g.filas as f (f.nombre)}
            <li>
              <span class="nombre">
                {f.nombre}
                {#if f.detalles.length > 0}<small>{f.detalles.join(', ')}</small>{/if}
                {#if album}<small>{t.canciones(f.canciones)}</small>{/if}
              </span>
              {#if editando}
                <button
                  type="button"
                  class="quitar"
                  aria-label="{t.quitar}: {f.nombre}"
                  title={t.quitar}
                  onclick={() => void quitar(g.papel, f.nombre)}
                >
                  <Icon nombre="cerrar" tamano={16} />
                </button>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}

    {#if pista && datos}
      {#if editando}
        <form onsubmit={anadir}>
          <input bind:value={nombre} maxlength="200" placeholder={t.nombre} aria-label={t.nombre} />
          <MenuSelector
            opciones={PAPELES.map((p) => ({ valor: p, etiqueta: t.papeles[p] }))}
            bind:valor={papel}
            ariaLabel={t.papel}
          />
          <button type="submit" class="boton" disabled={!nombre.trim()}>{t.anadir}</button>
        </form>
      {/if}
      <div class="acciones">
        <button type="button" class="boton" onclick={() => (editando = !editando)}>
          {editando ? t.listo : t.editar}
        </button>
        {#if datos.corregidos}
          <small>{t.corregidos}</small>
        {:else}
          <button
            type="button"
            class="boton"
            disabled={buscando}
            onclick={() => void buscarAhora(true)}>{t.buscar}</button
          >
        {/if}
      </div>
    {/if}
  </div>
</Cajon>

<style>
  .creditos,
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .creditos {
    gap: var(--ns-espacio-5);
  }

  h3,
  p,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  h3 {
    color: var(--m3c-primary);
    font-size: var(--ns-texto-sm);
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  li,
  form,
  .acciones {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  li {
    min-height: 2rem;
  }

  .nombre {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--ns-espacio-2);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  input {
    height: 2.5rem;
    min-width: 0;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
  }

  input {
    flex: 1;
  }

  .boton {
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .boton:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .quitar {
    display: inline-grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .boton:hover:not(:disabled),
  .quitar:hover {
    background: var(--m3c-surface-container-highest);
  }
</style>
