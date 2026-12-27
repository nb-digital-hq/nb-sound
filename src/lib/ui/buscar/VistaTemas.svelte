<!--
  @component
  De qué habla la biblioteca: los temas con sus portadas y, dentro de uno, sus
  canciones, que se reproducen, se guardan como playlist o pasan a ser una
  emisora.
-->
<script lang="ts">
  import { agregarAPlaylist, crearPlaylist, type PistaResumen } from '#lib/core/ipc/index.ts';
  import {
    alCambiarLosVersos,
    type EstadoVersos,
    type Tema,
    type TemaResumen,
    versosDeTema,
    versosEmisora,
    versosEstado,
    versosTemas
  } from '#lib/core/ipc/versos.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import { textosVersos } from '#lib/i18n/versos.ts';
  import AccionesColeccion from '#lib/ui/AccionesColeccion.svelte';
  import FilaPista from '#lib/ui/biblioteca/FilaPista.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Mosaico from '#lib/ui/playlists/Mosaico.svelte';
  import { MINIMO_EMISORA } from '#lib/ui/radio/convertir.ts';
  import { goto } from '$app/navigation';

  import { estadoBuscar } from './estado.svelte.ts';
  import FiltrosLetras from './FiltrosLetras.svelte';
  import OfertaSignificado from './OfertaSignificado.svelte';

  const t = textosVersos.temas;

  let estado = $state<EstadoVersos | null>(null);
  let temas = $state<TemaResumen[]>([]);
  let pistas = $state<PistaResumen[] | null>(null);
  let version = 0;

  async function refrescar() {
    estado = await versosEstado().catch(() => null);
    temas = await versosTemas().catch(() => []);
  }

  $effect(() => {
    void refrescar();
    const quitar = alCambiarLosVersos(() => void refrescar());
    return () => void quitar.then((f) => f());
  });

  $effect(() => {
    const tema = estadoBuscar.tema;
    const filtros = { ...estadoBuscar.filtros, tema: null };
    const v = ++version;
    if (!tema) {
      pistas = null;
      return;
    }
    versosDeTema(tema, filtros)
      .catch(() => [])
      .then((x) => {
        if (v === version) pistas = x;
      });
  });

  const ids = () => (pistas ?? []).map((p) => p.id);

  async function aleatorio() {
    const a = ids();
    for (let i = a.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [a[i], a[j]] = [a[j] as number, a[i] as number];
    }
    await reproductor.reproducirPistas(a);
  }

  async function guardar(tema: Tema) {
    const base = t.listaDe(t.nombres[tema]);
    try {
      // Dos veces el mismo tema: la segunda lleva un número.
      let nombre = base;
      let id = await crearPlaylist(nombre, null).catch(() => null);
      for (let i = 2; id === null && i < 20; i++) {
        nombre = `${base} ${i}`;
        id = await crearPlaylist(nombre, null).catch(() => null);
      }
      if (id === null) throw new Error();
      await agregarAPlaylist(id, ids());
      notificar.exito(t.guardada(nombre));
    } catch {
      notificar.error(t.noGuardada);
    }
  }

  async function emisora(tema: Tema) {
    const r = textosRadio.convertir;
    const total = temas.find((x) => x.tema === tema)?.canciones ?? 0;
    if (total < MINIMO_EMISORA) {
      notificar.informacion(r.faltan(total));
      return;
    }
    try {
      const e = await versosEmisora(tema, t.nombres[tema]);
      notificar.exito(r.hecha(e.nombre));
      await goto('/radio');
    } catch {
      notificar.error(r.error);
    }
  }
</script>

{#if estado}
  {#if estado.conLetra === 0}
    <EstadoVacio icono="letras" titulo={textosVersos.sinLetras} texto={textosVersos.sinLetrasSub} />
  {:else if estadoBuscar.tema}
    {@const tema = estadoBuscar.tema}
    <button type="button" class="volver" onclick={() => (estadoBuscar.tema = null)}>
      <Icon nombre="atras" tamano={16} />{t.volver}
    </button>
    <h2>{t.nombres[tema]}</h2>
    {#if pistas}
      <AccionesColeccion
        onreproducir={() => reproductor.reproducirPistas(ids())}
        onaleatorio={aleatorio}
        vacia={pistas.length === 0}
      >
        <button
          type="button"
          class="accion"
          disabled={pistas.length === 0}
          onclick={() => void guardar(tema)}
        >
          <Icon nombre="playlists" tamano={18} />{t.guardar}
        </button>
        <button type="button" class="accion" onclick={() => void emisora(tema)}>
          <Icon nombre="radio" tamano={18} />{t.emisora}
        </button>
        <span class="total">{t.cuenta(pistas.length)}</span>
      </AccionesColeccion>
      <FiltrosLetras {estado} conTema={false} />
      {#if pistas.length === 0}
        <EstadoVacio icono="letras" titulo={t.nadaTema} />
      {:else}
        <ul class="lista">
          {#each pistas as p, i (p.id)}
            <li>
              <FilaPista
                pista={p}
                numero={i + 1}
                sonando={reproductor.instantanea.pistaId === p.id}
                onreproducir={() => reproductor.reproducirPistas(ids(), i)}
              />
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  {:else}
    <OfertaSignificado {estado} />
    {#if temas.length > 0}
      <div>
        <h2>{t.titulo}</h2>
        <p>{t.subtitulo}</p>
      </div>
      <ul class="rejilla">
        {#each temas as x (x.tema)}
          <li>
            <button type="button" class="tarjeta" onclick={() => (estadoBuscar.tema = x.tema)}>
              <span class="imagen"><Mosaico pistas={x.mosaico} tamano={240} /></span>
              <strong>{t.nombres[x.tema]}</strong>
              <span>{t.cuenta(x.canciones)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
{/if}

<style>
  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-xl);
  }

  p,
  .total {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .volver,
  .accion {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--ns-espacio-2);
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .accion {
    align-self: center;
  }

  .volver:hover,
  .accion:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .accion:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .lista {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .lista li {
    height: 3.5rem;
    /* Hasta 500 canciones: lo que no se ve no se dibuja. */
    content-visibility: auto;
    contain-intrinsic-height: 3.5rem;
  }

  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--ns-espacio-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    width: 100%;
    padding: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .tarjeta:hover {
    background: var(--m3c-surface-container);
  }

  .tarjeta span:last-child {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .imagen {
    width: 100%;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    box-shadow: 0 4px 14px var(--m3c-shadow);
  }
</style>
