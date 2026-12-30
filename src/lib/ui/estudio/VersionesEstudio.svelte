<!--
  @component
  Otras versiones de una canción: se elige la canción y se toca un estilo; el que ya
  está creado se escucha en vez de repetirse. Debajo, las canciones con versiones.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { aparienciaActual } from '#lib/core/apariencia.svelte.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { estadoVersiones, type ModoRejilla } from '#lib/core/estadoVistas.svelte.ts';
  import {
    alAvanzarUnaVersion,
    alCambiarLasVersiones,
    type CancionConVersiones,
    type Creando,
    type EstiloEstudio,
    type EstiloVersion,
    estudioEstilos,
    estudioOlvidar,
    type Receta,
    type Version,
    versionesCanciones,
    versionesListar,
    versionesPedir,
    versionesProgreso
  } from '#lib/core/ipc/estudio.ts';
  import { type PistaResumen, urlPortada } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import { textos } from '#lib/i18n/index.ts';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  import { editor } from './editor.svelte.ts';
  import ElegirCancion from './ElegirCancion.svelte';
  import { estudio } from './estado.svelte.ts';

  const t = textosEstudio.versiones;
  const MODOS = $derived<readonly [ModoRejilla, NombreDeIcono, string][]>([
    ['sm', 'cuadriculaPequena', textos.biblioteca.densidad.gridSm],
    ['md', 'cuadricula', textos.biblioteca.densidad.gridMd],
    ['lg', 'cuadriculaGrande', textos.biblioteca.densidad.gridLg],
    ['lista', 'lista', textos.biblioteca.densidad.lista]
  ]);

  let estilos = $state<EstiloEstudio[]>([]);
  let canciones = $state.raw<CancionConVersiones[] | null>(null);
  /** Las de la canción elegida. */
  let suyas = $state.raw<Version[]>([]);
  let creando = $state<Creando | null>(null);
  let pidiendo = $state(false);
  const modo = $derived(estadoVersiones.modoRejilla);

  async function refrescar() {
    const id = estudio.pista?.id ?? null;
    const [c, v, p] = await Promise.all([
      versionesCanciones().catch(() => canciones ?? []),
      id === null ? [] : versionesListar(id).catch(() => suyas),
      versionesProgreso().catch(() => null)
    ]);
    canciones = c;
    creando = p;
    if ((estudio.pista?.id ?? null) === id) suyas = v;
  }

  // Con otra canción elegida, o si la biblioteca cambia, se vuelve a mirar.
  $effect(() => {
    void cambios.biblioteca;
    void estudio.pista?.id;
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

  // La receta de algunos estilos sigue el pulso de la canción elegida.
  $effect(() => {
    const id = estudio.pista?.id ?? null;
    void estudioEstilos(id)
      .then((e) => {
        if ((estudio.pista?.id ?? null) === id) estilos = e;
      })
      .catch(() => undefined);
  });

  function elegir(p: PistaResumen) {
    estudio.lote = null;
    estudio.pista = p;
  }

  const ids = $derived(estudio.lote?.ids ?? (estudio.pista ? [estudio.pista.id] : []));

  /** La versión que ya hay con ese estilo o esa receta; una fallida se repite. */
  function hecha(que: { estilo?: EstiloVersion; receta?: Receta }): Version | undefined {
    if (estudio.lote || !estudio.pista) return undefined;
    const receta = que.receta ? JSON.stringify(que.receta) : null;
    return suyas.find(
      (v) =>
        v.origenId === estudio.pista?.id &&
        v.estado !== 'fallida' &&
        (que.estilo ? v.estilo === que.estilo : !v.estilo && JSON.stringify(v.receta) === receta)
    );
  }

  async function crear(nombre: string, que: { estilo?: EstiloVersion; receta?: Receta }) {
    const ya = hecha(que);
    if (ya) {
      if (ya.pistaId !== null) void reproductor.reproducirPistas([ya.pistaId]);
      return;
    }
    if (ids.length === 0 || pidiendo) return;
    pidiendo = true;
    try {
      const { nuevas } = await versionesPedir(ids, nombre, que);
      if (nuevas === 0) notificar.informacion(t.repetida);
      else {
        notificar.exito(
          estudio.lote ? t.pedidas(nuevas) : t.pedida(`${estudio.pista?.titulo ?? ''} (${nombre})`)
        );
      }
      await refrescar();
    } catch {
      notificar.error(t.error);
    } finally {
      pidiendo = false;
    }
  }

  function avance(v: Version): string {
    if (creando?.id !== v.id) return t.enCola;
    const p = Math.round(creando.avance * 100);
    return creando.separando ? t.separando(p) : t.creando(p);
  }

  const resumen = (c: CancionConVersiones) =>
    [
      c.listas > 0 ? t.cuantas(c.listas) : '',
      c.pendientes > 0 ? t.enCamino(c.pendientes) : '',
      c.fallidas > 0 ? t.sinCrear(c.fallidas) : ''
    ]
      .filter(Boolean)
      .join(' · ');
</script>

<section aria-labelledby="t-cancion">
  <h2 id="t-cancion">{ids.length > 0 ? t.cancion : t.elige}</h2>
  {#if estudio.lote}
    <div class="elegida">
      <span class="hueco"><Icon nombre="playlists" tamano={20} /></span>
      <span class="datos">
        <strong>{t.lote(estudio.lote.ids.length, estudio.lote.nombre)}</strong>
      </span>
      <button type="button" class="boton" onclick={() => (estudio.lote = null)}>{t.cambiar}</button>
    </div>
  {:else if estudio.pista}
    {@const p = estudio.pista}
    <div class="elegida">
      <img src={urlPortada('pista', p.id, 128)} alt="" width="56" height="56" />
      <span class="datos"><strong>{p.titulo}</strong><small>{p.artista}</small></span>
      <button
        type="button"
        class="boton"
        onclick={() => {
          estudio.pestana = 'editor';
          void editor.abrir(p);
        }}>{t.editar}</button
      >
      <button type="button" class="boton" onclick={() => (estudio.pista = null)}>{t.cambiar}</button
      >
    </div>
  {:else}
    <ElegirCancion soloOriginales onelegir={elegir} />
  {/if}
</section>

{#if ids.length > 0}
  <section aria-labelledby="t-crear">
    <h2 id="t-crear">{t.crear}</h2>
    <ul class="estilos">
      {#each estilos as e (e.estilo)}
        {@const nombre = textosEstudio.estilos[e.estilo]}
        {@const ya = hecha({ estilo: e.estilo })}
        <li>
          <button
            type="button"
            class="estilo"
            class:lista={ya?.estado === 'lista'}
            disabled={ya ? ya.estado !== 'lista' : !e.disponible || pidiendo}
            aria-label={ya?.estado === 'lista' ? t.escuchar(nombre) : undefined}
            onclick={() => void crear(nombre, { estilo: e.estilo })}
          >
            <strong>
              {nombre}
              {#if ya?.estado === 'lista'}<Icon nombre="reproducir" tamano={16} />{/if}
            </strong>
            <small>
              {#if !ya}{textosEstudio.estilosAyuda[e.estilo]}
              {:else if ya.estado === 'lista'}{t.yaCreada}
              {:else}{avance(ya)}{/if}
            </small>
            {#if ya && creando?.id === ya.id}
              <progress max="1" value={creando.avance}></progress>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if (estudio.datos?.recetas.length ?? 0) > 0}
      <h3>{t.tusEstilos}</h3>
      <ul class="propios">
        {#each estudio.datos?.recetas ?? [] as g (g.id)}
          {@const ya = hecha({ receta: g.datos })}
          <li>
            <button
              type="button"
              class="boton"
              title={ya ? (ya.estado === 'lista' ? t.yaCreada : avance(ya)) : undefined}
              disabled={ya ? ya.estado !== 'lista' : pidiendo}
              onclick={() => void crear(g.nombre, { receta: g.datos })}
            >
              {#if ya?.estado === 'lista'}<Icon nombre="reproducir" tamano={14} />{/if}{g.nombre}
            </button>
            <button
              type="button"
              class="icono"
              aria-label={textosEstudio.sonido.olvidar(g.nombre)}
              title={textosEstudio.sonido.olvidar(g.nombre)}
              onclick={() =>
                void estudioOlvidar(g.id)
                  .catch(() => notificar.error(t.error))
                  .then(() => estudio.recargarGuardados())}
            >
              <Icon nombre="cerrar" tamano={14} />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if estilos.some((e) => !e.disponible)}
      <p>{t.faltaPistas}</p>
    {/if}
  </section>
{/if}

{#if canciones}
  <section aria-labelledby="t-tuyas">
    <div class="encabezado">
      <h2 id="t-tuyas">{t.tuyas}</h2>
      {#if canciones.length > 0}
        <div class="densidades" role="group" aria-label={t.tuyas}>
          {#each MODOS as [m, icono, nombre] (m)}
            <button
              type="button"
              class="densidad"
              aria-pressed={modo === m}
              aria-label={nombre}
              title={nombre}
              onclick={() => (estadoVersiones.modoRejilla = m)}
            >
              <Icon nombre={icono} tamano={16} />
            </button>
          {/each}
        </div>
      {/if}
    </div>
    <label class="mostrar">
      <span>
        <strong>{t.mostrar}</strong>
        <small>{t.mostrarAyuda}</small>
      </span>
      <input
        type="checkbox"
        role="switch"
        checked={aparienciaActual.actual.mostrarVersiones}
        onchange={(e) => {
          const caja = e.currentTarget;
          void aparienciaActual.cambiar('mostrarVersiones', caja.checked).catch(() => {
            caja.checked = aparienciaActual.actual.mostrarVersiones;
            notificar.error(t.noMostrar);
          });
        }}
      />
    </label>
    {#if canciones.length === 0}
      <EstadoVacio icono="ecualizador" titulo={t.ninguna} texto={t.ningunaAyuda} />
    {:else}
      <ul class="rejilla {modo}">
        {#each canciones as c (c.origenId ?? `s${c.pistaId}`)}
          <li>
            <button
              type="button"
              class="tarjeta"
              onclick={() =>
                void goto(`/estudio?parte=versiones&cancion=${c.origenId ?? -(c.pistaId ?? 0)}`)}
            >
              <span class="caratula">
                {#if c.tienePortada && c.pistaId !== null}
                  <img
                    draggable="false"
                    src={urlPortada('pista', c.pistaId, 320)}
                    alt=""
                    loading="lazy"
                    decoding="async"
                  />
                {:else}
                  <Icon nombre="cancion" tamano={modo === 'lista' ? 20 : 40} />
                {/if}
              </span>
              <span class="datos">
                <strong title={c.titulo}>{c.titulo}</strong>
                <small>{c.artista}</small>
                <small>{resumen(c)}</small>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  h2,
  h3,
  p,
  ul {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  h3 {
    font-size: var(--ns-texto-md);
  }

  .propios,
  .propios li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-1);
  }

  ul {
    padding: 0;
    list-style: none;
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  img,
  .hueco {
    flex-shrink: 0;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
  }

  .hueco {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    color: var(--m3c-on-surface-variant);
  }

  .datos {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong,
  .datos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .elegida {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .elegida {
    padding: var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    flex-shrink: 0;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .boton:hover {
    background: var(--m3c-surface-container-high);
  }

  .estilos {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--ns-espacio-3);
  }

  .estilos li {
    display: flex;
  }

  .estilo {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-3) var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: border-color var(--ns-duracion-corta) var(--ns-curva);
  }

  .estilo:hover:not(:disabled) {
    border-color: var(--m3c-primary);
    background: var(--m3c-surface-container-high);
  }

  .estilo strong {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .estilo.lista {
    border-color: var(--m3c-primary);
  }

  .estilo.lista strong {
    color: var(--m3c-primary);
  }

  .estilo:disabled {
    opacity: 0.5;
    cursor: default;
  }

  progress {
    width: 100%;
    height: 0.25rem;
    margin-top: var(--ns-espacio-1);
    accent-color: var(--m3c-primary);
  }

  .icono {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .icono:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .encabezado,
  .mostrar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }

  .mostrar {
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
    cursor: pointer;
  }

  .mostrar span {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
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

  .densidades {
    display: inline-flex;
    overflow: hidden;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container);
  }

  .densidad {
    display: grid;
    place-items: center;
    width: 2.125rem;
    height: 2.125rem;
    border: none;
    background: none;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .densidad:hover {
    background: var(--m3c-surface-container-high);
  }

  .densidad[aria-pressed='true'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    gap: var(--ns-espacio-4);
  }

  .rejilla > li {
    min-width: 0;
    content-visibility: auto;
    contain-intrinsic-size: auto 15rem;
  }

  .rejilla.sm {
    grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr));
    gap: var(--ns-espacio-2);
  }

  .rejilla.lg {
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--ns-espacio-5);
  }

  .rejilla.lista {
    grid-template-columns: 1fr;
    gap: var(--ns-espacio-1);
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    width: 100%;
    padding: var(--ns-espacio-3);
    border: none;
    border-radius: var(--ns-radio-md);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .tarjeta:hover {
    background: var(--m3c-surface-container);
  }

  .tarjeta .datos {
    width: 100%;
  }

  .caratula {
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    box-shadow: 0 2px 6px var(--m3c-shadow);
  }

  .caratula img {
    width: 100%;
    height: 100%;
  }

  .rejilla.lista > li {
    contain-intrinsic-size: auto 4.5rem;
  }

  .rejilla.lista .tarjeta {
    flex-direction: row;
    align-items: center;
    padding: var(--ns-espacio-2);
  }

  .rejilla.lista .caratula {
    flex: 0 0 3.5rem;
    width: 3.5rem;
  }
</style>
