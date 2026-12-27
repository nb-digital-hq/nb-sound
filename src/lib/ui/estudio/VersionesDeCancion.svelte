<!--
  @component
  Una canción y sus versiones, con las mismas piezas que un álbum de la Biblioteca: la
  original primero y debajo cada versión. «Tus versiones» vuelve a la rejilla.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { encolar } from '#lib/core/acciones.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import {
    alAvanzarUnaVersion,
    alCambiarLasVersiones,
    type CancionConVersiones,
    type Creando,
    type Version,
    versionesCanciones,
    versionesListar,
    versionesProgreso,
    versionesQuitar,
    versionesReintentar
  } from '#lib/core/ipc/estudio.ts';
  import { pistasResumen, type PistaResumen, urlPortada } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import { textos } from '#lib/i18n/index.ts';
  import AccionesColeccion from '#lib/ui/AccionesColeccion.svelte';
  import CabeceraPistas from '#lib/ui/biblioteca/CabeceraPistas.svelte';
  import FilaPista from '#lib/ui/biblioteca/FilaPista.svelte';
  import FranjaColeccion from '#lib/ui/FranjaColeccion.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MasColecciones from '#lib/ui/MasColecciones.svelte';
  import type { Accion } from '#lib/ui/MenuAcciones.svelte';

  import { editor } from './editor.svelte.ts';
  import { estudio } from './estado.svelte.ts';

  interface Props {
    /** La canción original o, en negativo, una versión que se quedó sin ella. */
    id: number;
  }
  let { id }: Props = $props();

  const t = textosEstudio.versiones;
  /** Cuántas canciones más se enseñan al pie. */
  const OTRAS = 12;
  let versiones = $state.raw<Version[] | null>(null);
  let pistas = $state.raw<ReadonlyMap<number, PistaResumen>>(new Map());
  let creando = $state<Creando | null>(null);
  /** Las demás canciones con versiones, para saltar de una a otra. */
  let otras = $state.raw<CancionConVersiones[]>([]);

  async function refrescar() {
    const pedido = id;
    const todas = await versionesListar(pedido > 0 ? pedido : null).catch(() => versiones ?? []);
    const v = pedido > 0 ? todas : todas.filter((x) => x.pistaId === -pedido);
    const ids = [...(pedido > 0 ? [pedido] : []), ...v.flatMap((x) => x.pistaId ?? [])];
    const p = await pistasResumen(ids).catch(() => []);
    const c = await versionesProgreso().catch(() => null);
    const demas = await versionesCanciones().catch(() => []);
    if (pedido !== id) return;
    otras = demas
      .filter((x) => x.listas > 0 && (x.origenId ?? -(x.pistaId ?? 0)) !== pedido)
      .slice(0, OTRAS);
    pistas = new Map(p.map((x) => [x.id, x]));
    versiones = v;
    creando = c;
  }

  $effect(() => {
    void cambios.biblioteca;
    void id;
    void refrescar();
  });

  $effect(() => {
    const quitar = [
      alAvanzarUnaVersion((c) => (creando = c)),
      alCambiarLasVersiones(() => void refrescar())
    ];
    return () => {
      for (const q of quitar) void q.then((f) => f());
    };
  });

  const original = $derived(id > 0 ? pistas.get(id) : undefined);
  const listas = $derived(
    (versiones ?? []).flatMap((v) => {
      const pista = v.pistaId === null ? undefined : pistas.get(v.pistaId);
      return pista ? [{ v, pista }] : [];
    })
  );
  const enCamino = $derived((versiones ?? []).filter((v) => v.estado !== 'lista'));
  /** En el orden en que se ven: así suenan seguidas. */
  const cola = $derived([...(original ? [original.id] : []), ...listas.map((x) => x.pista.id)]);
  const cabecera = $derived(original ?? listas[0]?.pista);

  const duracion = $derived(
    (original?.duracionSeg ?? 0) + listas.reduce((n, x) => n + x.pista.duracionSeg, 0)
  );
  const acciones = $derived<Accion[]>([
    {
      texto: textos.biblioteca.anadirACola,
      icono: 'cola',
      accion: () => encolar(cola, false),
      deshabilitada: cola.length === 0
    },
    ...(original
      ? [{ texto: t.abrirEditor, icono: 'editar' as const, accion: () => abrirEnEditor(original) }]
      : []),
    ...(cabecera?.albumId
      ? [
          {
            texto: textos.biblioteca.abrirAlbum,
            icono: 'album' as const,
            accion: () => goto(`/biblioteca/album?id=${cabecera?.albumId}`),
            separada: true
          }
        ]
      : [])
  ]);

  function aleatorio() {
    if (!reproductor.instantanea.aleatorio) void reproductor.alternarAleatorio();
    void reproductor.reproducirPistas(cola, Math.floor(Math.random() * cola.length));
  }

  function abrirEnEditor(p: PistaResumen, receta?: Version['receta']) {
    estudio.pestana = 'editor';
    void editor.abrir(p, receta);
    void goto('/estudio?parte=editor');
  }

  const volver = () => void goto('/estudio?parte=versiones');

  async function hacer(orden: Promise<void>) {
    await orden.catch(() => notificar.error(t.error));
    await refrescar();
  }

  function editar(v: Version) {
    if (original) abrirEnEditor(original, v.receta);
  }

  function crearOtra() {
    if (!original) return;
    estudio.lote = null;
    estudio.pista = original;
    volver();
  }

  function estadoDe(v: Version): string {
    if (v.estado === 'fallida') return t.fallida;
    if (creando?.id !== v.id) return t.enCola;
    const p = Math.round(creando.avance * 100);
    return creando.separando ? t.separando(p) : t.creando(p);
  }
  const nombreDe = (v: Version) => (v.estilo ? textosEstudio.estilos[v.estilo] : v.nombre);
</script>

<section class="detalle">
  <FranjaColeccion
    pistaId={cabecera?.id ?? null}
    volver={t.volver}
    onvolver={volver}
    titulo={cabecera?.titulo}
    tipo={t.tipo}
    icono="cancion"
    portada={cabecera?.tienePortada ? urlPortada('pista', cabecera.id, 640) : null}
  >
    {#if cabecera}
      {#if cabecera.artistaId}
        <a class="artista" href={`/biblioteca/artista?id=${cabecera.artistaId}`}
          >{cabecera.artista}</a
        >
      {:else}
        <span class="artista">{cabecera.artista}</span>
      {/if}
      <span aria-hidden="true">·</span><span>{t.cuantas(listas.length)}</span>
      <span aria-hidden="true">·</span><span>{formatoTiempo(duracion)}</span>
    {/if}
  </FranjaColeccion>

  {#if cabecera}
    <AccionesColeccion
      vacia={cola.length === 0}
      onreproducir={() => void reproductor.reproducirPistas(cola)}
      onaleatorio={aleatorio}
      {acciones}
    >
      {#if original}
        <button type="button" class="pildora" onclick={crearOtra}>
          <Icon nombre="mas" tamano={18} />{t.otra}
        </button>
      {/if}
    </AccionesColeccion>
  {/if}

  {#if versiones && versiones.length === 0}
    <p>{t.sinVersiones}</p>
  {/if}

  {#if enCamino.length > 0}
    <ul class="en-camino">
      {#each enCamino as v (v.id)}
        <li class="camino">
          <span class="marca" class:fallo={v.estado === 'fallida'}>
            <Icon nombre={v.estado === 'fallida' ? 'advertencia' : 'ecualizador'} tamano={18} />
          </span>
          <span class="datos">
            <strong>{nombreDe(v)}</strong>
            <small class:fallo={v.estado === 'fallida'}>{estadoDe(v)}</small>
            {#if creando?.id === v.id}
              <progress max="1" value={creando.avance}></progress>
            {/if}
          </span>
          {#if v.estado === 'fallida'}
            <button
              type="button"
              class="boton"
              onclick={() => void hacer(versionesReintentar(v.id))}>{t.reintentar}</button
            >
          {/if}
          <button type="button" class="boton" onclick={() => void hacer(versionesQuitar(v.id))}>
            {v.estado === 'fallida' ? t.quitar : t.cancelar}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if cola.length > 0}
    <CabeceraPistas contexto="album" />
    <ul class="pistas" aria-label={textos.biblioteca.lista}>
      {#if original}
        <li>
          <FilaPista
            contexto="album"
            pista={original}
            numero={1}
            insignia={t.original}
            sonando={reproductor.instantanea.pistaId === original.id}
            onreproducir={() => void reproductor.reproducirPistas(cola)}
            oncambiada={() => void refrescar()}
          />
        </li>
      {/if}
      {#each listas as { v, pista }, i (v.id)}
        {@const n = i + (original ? 1 : 0)}
        <li>
          <FilaPista
            contexto="album"
            {pista}
            numero={n + 1}
            sonando={reproductor.instantanea.pistaId === pista.id}
            onreproducir={() => void reproductor.reproducirPistas(cola, n)}
            oncambiada={() => void refrescar()}
            extra={original ? [{ texto: t.editar, icono: 'editar', accion: () => editar(v) }] : []}
          />
        </li>
      {/each}
    </ul>
  {/if}

  {#if otras.length > 0}
    <MasColecciones
      titulo={t.masCanciones}
      icono="cancion"
      otras={otras.map((c) => ({
        clave: c.origenId ?? `s${c.pistaId}`,
        href: `/estudio?parte=versiones&cancion=${c.origenId ?? -(c.pistaId ?? 0)}`,
        titulo: c.titulo,
        dato: t.cuantas(c.listas),
        portada: c.tienePortada && c.pistaId !== null ? urlPortada('pista', c.pistaId, 240) : null
      }))}
    />
  {/if}
</section>

<style>
  .detalle {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  p,
  ul {
    margin: 0;
    padding: 0;
  }

  ul {
    display: flex;
    flex-direction: column;
    list-style: none;
  }

  .pistas li {
    height: 3.5rem;
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .en-camino {
    gap: var(--ns-espacio-2);
  }

  .camino {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .marca {
    display: grid;
    flex: none;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-primary);
  }

  .datos {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    min-width: 0;
  }

  .boton {
    flex: none;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .boton:hover {
    border-color: var(--m3c-outline);
    background: var(--m3c-surface-container-highest);
  }

  .fallo {
    color: var(--m3c-error);
  }

  progress {
    width: 100%;
    height: 0.25rem;
    accent-color: var(--m3c-primary);
  }
</style>
