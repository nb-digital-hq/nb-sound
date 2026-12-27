<!--
  El detalle de un álbum: la portada grande, título, artista, año y duración, Reproducir, Aleatorio y Editar datos,
  y sus canciones en orden.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { encolar } from '#lib/core/acciones.svelte.ts';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import {
    type AlbumResumen,
    bibliotecaAlbum,
    bibliotecaAlbumes,
    bibliotecaPistas,
    type ConsultaPistas,
    type PistaResumen,
    reproducirLista,
    urlPortada
  } from '#lib/core/ipc/index.ts';
  import { recordado, type PaginaPistas } from '#lib/core/ipc/index.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import CabeceraPistas from '#lib/ui/biblioteca/CabeceraPistas.svelte';
  import FilaPista from '#lib/ui/biblioteca/FilaPista.svelte';
  import AccionesColeccion from '#lib/ui/AccionesColeccion.svelte';
  import FranjaColeccion from '#lib/ui/FranjaColeccion.svelte';
  import MasColecciones from '#lib/ui/MasColecciones.svelte';
  import type { Accion } from '#lib/ui/MenuAcciones.svelte';

  const t = textos.biblioteca;
  const id = $derived(Number(page.url.searchParams.get('id')));

  let album = $state<AlbumResumen | null | undefined>(undefined);
  let pistas = $state<PistaResumen[]>([]);
  let otrosAlbumes = $state<AlbumResumen[]>([]);
  let creditos = $state(false);
  let editando = $state(false);
  // Editar el álbum o una de sus pistas los cambia en la base: se vuelven a pedir.
  let recargas = $state(0);

  const consulta = $derived<ConsultaPistas>({
    texto: null,
    favoritas: false,
    sinVerificar: false,
    albumId: id,
    artistaId: null,
    orden: 'albumAsc'
  });

  $effect(() => {
    const c = consulta;
    void recargas;
    void cambios.biblioteca;
    if (!Number.isFinite(id) || id <= 0) {
      album = null;
      return;
    }
    // Lo de la última visita, al instante; lo nuevo lo sustituye al llegar.
    // Sin seguirlo: este efecto lo escribe, y con cada respuesta volvería a pedirlo todo.
    if (untrack(() => album?.id) !== id) {
      album = recordado<AlbumResumen | null>('biblioteca_album', { id });
      pistas =
        recordado<PaginaPistas>('biblioteca_pistas', { consulta: c, desde: 0, limite: 500 })
          ?.pistas ?? [];
    }
    // Las tres peticiones salen a la vez: antes los otros álbumes del artista
    // esperaban al álbum, y el álbum a nada, pero en serie con la página.
    // Si lo recordado ya dice el artista, sus álbumes no esperan al álbum;
    // si no, se piden en cuanto llega. Una respuesta de un álbum anterior
    // (se cambió de álbum antes de que llegara) se descarta.
    const pedido = id;
    const vigente = () => pedido === id;
    const otros = (artista: number) =>
      bibliotecaAlbumes({ texto: null, artistaId: artista, orden: 'recientes' }, 0, 8).then(
        (resp) => {
          if (vigente()) otrosAlbumes = resp.albumes.filter((x) => x.id !== pedido);
        }
      );
    const artistaRecordado = untrack(() =>
      album?.id === pedido ? (album?.artistaId ?? null) : null
    );
    const pedidos: Promise<unknown>[] = [
      bibliotecaAlbum(pedido).then((a) => {
        if (!vigente()) return;
        album = a;
        if (!a?.artistaId) otrosAlbumes = [];
        else if (a.artistaId !== artistaRecordado) return otros(a.artistaId);
      }),
      bibliotecaPistas(c, 0, 500).then((p) => {
        if (vigente()) pistas = p.pistas;
      })
    ];
    if (artistaRecordado !== null) pedidos.push(otros(artistaRecordado));
    void Promise.allSettled(pedidos);
  });

  const acciones = $derived<Accion[]>([
    {
      texto: t.anadirACola,
      icono: 'cola',
      accion: () =>
        encolar(
          pistas.map((p) => p.id),
          false
        ),
      deshabilitada: pistas.length === 0
    },
    {
      texto: textos.biblioteca.crearVersiones,
      icono: 'ecualizador',
      accion: () => goto(`/estudio?album=${id}`),
      deshabilitada: pistas.length === 0
    },
    {
      texto: textos.biblioteca.prepararAcordes,
      icono: 'partitura',
      accion: () => goto(`/musico?album=${id}`),
      deshabilitada: pistas.length === 0
    },
    {
      texto: textos.biblioteca.verCreditos,
      icono: 'artista',
      accion: () => (creditos = true),
      deshabilitada: pistas.length === 0
    },
    ...(album?.artistaId
      ? [
          {
            texto: t.abrirArtista,
            icono: 'artista' as const,
            accion: () => goto(`/biblioteca/artista?id=${album?.artistaId}`)
          }
        ]
      : []),
    { texto: t.editarDatos, icono: 'editar', accion: () => (editando = true), separada: true }
  ]);

  function aleatorio() {
    if (!reproductor.instantanea.aleatorio) void reproductor.alternarAleatorio();
    void reproducirLista(consulta, Math.floor(Math.random() * pistas.length));
  }
</script>

<section class="detalle">
  <FranjaColeccion
    pistaId={pistas[0]?.id ?? null}
    volver={t.album.volver}
    onvolver={() => {
      if (typeof window !== 'undefined' && window.history.length > 1) {
        window.history.back();
      } else {
        void goto('/biblioteca?vista=albumes');
      }
    }}
    titulo={album?.titulo}
    tipo={album ? (t.tipos[album.tipo as keyof typeof t.tipos] ?? album.tipo) : ''}
    portada={album?.tienePortada ? urlPortada('album', album.id, 640) : null}
  >
    {#if album}
      {#if album.artistaId}
        <a class="artista" href={`/biblioteca/artista?id=${album.artistaId}`}>{album.artista}</a>
      {:else}
        <span class="artista">{album.artista}</span>
      {/if}
      {#each [album.anio ?? '', t.album.pistas(album.numPistas, formatoTiempo(album.duracionSeg))].filter((x) => x !== '') as dato (dato)}
        <span aria-hidden="true">·</span><span>{dato}</span>
      {/each}
    {/if}
  </FranjaColeccion>

  {#if album === null}
    <p class="vacio">{t.album.noEncontrado}</p>
  {:else if album}
    <AccionesColeccion
      vacia={pistas.length === 0}
      onreproducir={() => reproducirLista(consulta, 0)}
      onaleatorio={aleatorio}
      {acciones}
    />

    <CabeceraPistas contexto="album" />
    <ul class="pistas" aria-label={t.lista}>
      {#each pistas as p, i (p.id)}
        <li>
          <FilaPista
            contexto="album"
            pista={p}
            numero={i + 1}
            sonando={reproductor.instantanea.pistaId === p.id}
            onreproducir={() => reproducirLista(consulta, i)}
            oncambiada={() => recargas++}
          />
        </li>
      {/each}
    </ul>

    {#if otrosAlbumes.length > 0}
      <MasColecciones
        titulo={t.album.masDe(album.artista)}
        otras={otrosAlbumes.map((o) => ({
          clave: o.id,
          href: `/biblioteca/album?id=${o.id}`,
          titulo: o.titulo,
          dato: String(o.anio ?? ''),
          portada: o.tienePortada ? urlPortada('album', o.id, 240) : null
        }))}
      />
    {/if}
  {/if}
  {#if creditos}
    {#await import('#lib/ui/creditos/CajonCreditos.svelte') then m}
      <m.default album={{ id, titulo: album?.titulo ?? '' }} oncerrar={() => (creditos = false)} />
    {/await}
  {/if}
  {#if editando}
    {#await import('#lib/ui/edicion/DialogoEditar.svelte') then m}
      <m.default
        tipo="album"
        {id}
        oncerrar={() => (editando = false)}
        onguardado={(nuevo) => {
          editando = false;
          // Si se juntó con otro álbum, este ya no existe: se va al resultante.
          if (nuevo !== id) void goto(`/biblioteca/album?id=${nuevo}`);
          else recargas++;
        }}
      />
    {/await}
  {/if}
</section>

<style>
  .detalle {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  .pistas {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pistas li {
    height: 3.5rem;
  }

  .vacio {
    color: var(--m3c-on-surface-variant);
  }
</style>
