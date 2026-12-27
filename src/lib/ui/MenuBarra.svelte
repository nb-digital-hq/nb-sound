<!--
  @component
  El menú ··· de la barra de reproducción: lo que antes ocupaba sitio junto al
  título (la favorita y "+") y en los extras (el minirreproductor y dónde suena).
  Con ellos fuera, el título, el artista y el álbum largos se leen enteros.

  Cuando la barra es estrecha (`anchos.ts`), lo que no cabe en ella aparece aquí
  arriba, en una fila de botones: aleatorio, repetir, karaoke, Modo seguro y
  letras. Esconder un control nunca lo quita. Pantalla completa es siempre una
  opción del menú, antes del minirreproductor.

  Vive dentro de la barra expandida (`BarraReproduccion`), no en una capa: la
  canción arriba y sus acciones debajo. Una opción con más contenido (añadir a
  una playlist) se despliega dentro, sin abrir otra capa encima.

  Para añadir una opción: un `<button role="menuitem" class="opcion">` con su
  icono y texto en el grupo que le toque; si necesita elegir algo, se despliega
  como "Añadir a una playlist", con un nombre nuevo en `Desplegable`.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { favoritas } from '#lib/core/acciones.svelte.ts';
  import { abrirMinirreproductor, sorprendeme, urlPortada } from '#lib/core/ipc/index.ts';
  import { telefonos } from '#lib/core/movil.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';
  import { textos } from '#lib/i18n/index.ts';

  import type { TramoDeBarra } from './anchos';
  import Icon from './Icon.svelte';
  import MenuAnadir from './playlists/MenuAnadir.svelte';
  import TemporizadorSueno, { resumenSueno } from './TemporizadorSueno.svelte';

  interface Props {
    oncerrar: () => void;
    /** Abre el diálogo de conectar un teléfono, que vive fuera de este menú. */
    onconectar: () => void;
    /** Abre el cajón de los créditos, que también vive fuera. */
    oncreditos: () => void;
    /** El tramo de la barra: decide qué controles viven aquí. */
    tramo: TramoDeBarra;
    onletras: () => void;
  }

  let { oncerrar, onconectar, oncreditos, tramo, onletras }: Props = $props();
  const t = textos.reproductor;
  const m = textosAparte.menuBarra;
  const i = $derived(reproductor.instantanea);
  const hayPista = $derived(i.pistaId !== null);
  // Como en la barra: sin instrumental o sin letra preparada, el botón queda en
  // su estado, apagado y sin poder cambiarlo.
  const karaokeNoAplica = $derived(hayPista && !i.karaokeDisponible);
  const seguroNoAplica = $derived(hayPista && i.coberturaSegura === 'sinPreparar');
  const pista = $derived(reproductor.pista);
  const favorita = $derived(pista ? favoritas.es(pista) : false);
  /** Qué opción está desplegada dentro del menú; una a la vez. */
  type Desplegable = 'anadir' | 'sueno';
  let desplegada = $state<Desplegable | null>(null);
  function desplegar(d: Desplegable) {
    desplegada = desplegada === d ? null : d;
  }

  function pantallaCompleta() {
    oncerrar();
    void pantalla.alternar();
  }

  function mini() {
    oncerrar();
    void abrirMinirreproductor();
  }

  // Dónde suena, como el botón que tenía la barra: este equipo y los teléfonos que
  // lo controlan, aquí mismo. No abre la consola de dispositivos entera.
  function conectar() {
    oncerrar();
    onconectar();
  }

  function creditos() {
    oncerrar();
    oncreditos();
  }

  function sala() {
    oncerrar();
    // Con la vista ya abierta, el aviso; si no, la sala se abre al llegar.
    window.dispatchEvent(new CustomEvent('ns:sala'));
    void goto('/concierto?sala');
  }

  async function sorpresa() {
    oncerrar();
    const p = await sorprendeme().catch(() => null);
    if (p) notificar.informacion(textos.inicio.sorprendeme(p.titulo, p.artista));
  }
</script>

<div class="menu" role="menu" aria-label={t.masOpciones}>
  {#if tramo !== 'amplia'}
    <div class="controles" role="group" aria-label={t.region}>
      {#if tramo === 'estrecha'}
        <button
          type="button"
          class="control"
          class:activo={i.aleatorio}
          aria-label={t.aleatorio}
          aria-pressed={i.aleatorio}
          title={t.aleatorio}
          onclick={reproductor.alternarAleatorio}
        >
          <Icon nombre="aleatorio" tamano={20} />
        </button>
        <button
          type="button"
          class="control"
          class:activo={i.repeticion !== 'ninguno'}
          aria-label={t.repeticion[i.repeticion as keyof typeof t.repeticion] ?? t.repetir}
          title={t.repeticion[i.repeticion as keyof typeof t.repeticion] ?? t.repetir}
          onclick={reproductor.rotarRepeticion}
        >
          <Icon nombre={i.repeticion === 'uno' ? 'repetirUna' : 'repetir'} tamano={20} />
        </button>
        <button
          type="button"
          class="control"
          class:activo={i.karaokeModo !== 'desactivado'}
          class:una={i.karaokeModo === 'cancion'}
          aria-label={t.karaokeModo[i.karaokeModo]}
          aria-pressed={i.karaokeModo !== 'desactivado'}
          title={karaokeNoAplica
            ? `${t.karaokeModo[i.karaokeModo]}. ${t.karaokeNoAplica}`
            : t.karaokeModo[i.karaokeModo]}
          disabled={!hayPista || karaokeNoAplica}
          onclick={reproductor.ciclarKaraoke}
        >
          <Icon nombre="microfono" tamano={20} />
        </button>
        <button
          type="button"
          class="control"
          class:activo={i.modoSeguro !== 'desactivado'}
          class:una={i.modoSeguro === 'cancion'}
          aria-label={t.modoSeguroModo[i.modoSeguro]}
          aria-pressed={i.modoSeguro !== 'desactivado'}
          title={seguroNoAplica && i.coberturaSegura
            ? `${t.modoSeguroModo[i.modoSeguro]}. ${t.cobertura[i.coberturaSegura]}`
            : t.modoSeguroModo[i.modoSeguro]}
          disabled={!hayPista || seguroNoAplica}
          onclick={reproductor.ciclarModoSeguro}
        >
          <Icon nombre="escudo" tamano={20} />
        </button>
      {/if}
      <button
        type="button"
        class="control"
        aria-label={t.letras}
        title={t.letras}
        disabled={!hayPista}
        onclick={() => {
          oncerrar();
          onletras();
        }}
      >
        <Icon nombre="letras" tamano={20} />
      </button>
    </div>
    <hr />
  {/if}
  {#if i.concierto}
    <button type="button" role="menuitem" class="opcion destacada" onclick={sala}>
      <Icon nombre="escenario" tamano={20} />
      {textosConcierto.volverSala}
    </button>
  {/if}
  {#if pista}
    <header>
      <span class="portada">
        {#if pista.tienePortada}<img
            draggable="false"
            src={urlPortada('pista', pista.id, 128)}
            alt=""
          />{:else}<Icon nombre="cancion" tamano={22} />{/if}
      </span>
      <span class="datos">
        <strong>{pista.titulo}</strong>
        <small>{pista.artista}</small>
        {#if pista.album}<small>{pista.album}</small>{/if}
      </span>
    </header>

    <button
      type="button"
      role="menuitemcheckbox"
      class="opcion"
      class:activa={favorita}
      aria-checked={favorita}
      onclick={() => pista && favoritas.alternar(pista)}
    >
      <Icon nombre="favorito" tamano={20} />
      {favorita ? t.quitarFavorita : t.marcarFavorita}
    </button>
    <button
      type="button"
      role="menuitem"
      class="opcion"
      aria-expanded={desplegada === 'anadir'}
      onclick={() => desplegar('anadir')}
    >
      <Icon nombre="mas" tamano={20} />
      {m.anadirAPlaylist}
      <span class="flecha"
        ><Icon nombre={desplegada === 'anadir' ? 'arriba' : 'abajo'} tamano={16} /></span
      >
    </button>
    {#if desplegada === 'anadir'}
      <div class="anadir"><MenuAnadir pistas={[pista.id]} {oncerrar} /></div>
    {/if}
    <button type="button" role="menuitem" class="opcion" onclick={creditos}>
      <Icon nombre="artista" tamano={20} />
      {textos.biblioteca.verCreditos}
    </button>
  {/if}
  <button type="button" role="menuitem" class="opcion" onclick={sorpresa}>
    <Icon nombre="aleatorio" tamano={20} />
    {m.sorprendeme}
  </button>
  <button
    type="button"
    role="menuitemcheckbox"
    class="opcion"
    class:activa={pantalla.completa}
    aria-checked={pantalla.completa}
    onclick={pantallaCompleta}
  >
    <Icon nombre={pantalla.completa ? 'salirPantallaCompleta' : 'pantallaCompleta'} tamano={20} />
    {pantalla.completa ? t.salirPantallaCompleta : t.pantallaCompleta}
  </button>
  {#if pista}
    <button type="button" role="menuitem" class="opcion" onclick={mini}>
      <Icon nombre="minirreproductor" tamano={20} />
      {t.mini}
    </button>
  {/if}
  <!-- El temporizador de sueño vive aquí y en ningún otro sitio de la barra. -->
  <button
    type="button"
    role="menuitem"
    class="opcion"
    class:activa={reproductor.instantanea.sueno != null}
    aria-expanded={desplegada === 'sueno'}
    onclick={() => desplegar('sueno')}
  >
    <Icon nombre="reloj" tamano={20} />
    {resumenSueno()}
    <span class="flecha"
      ><Icon nombre={desplegada === 'sueno' ? 'arriba' : 'abajo'} tamano={16} /></span
    >
  </button>
  {#if desplegada === 'sueno'}
    <TemporizadorSueno onelegir={() => (desplegada = null)} />
  {/if}

  <hr />
  <span class="rotulo">{m.destino}</span>
  <div class="destino">
    <Icon nombre="volumen" tamano={20} />
    <span class="datos">
      <strong>{m.esteEquipo}</strong>
      <small>{m.sonandoAqui}</small>
    </span>
  </div>
  {#each telefonos.controlando as tel (tel.id)}
    <div class="destino">
      <Icon nombre="telefono" tamano={20} />
      <span class="datos">
        <strong>{tel.nombre}</strong>
        <small>{m.controlandoDesde(tel.nombre)}</small>
      </span>
    </div>
  {/each}
  <p class="nota">{m.escucharEnElTelefono}</p>
  <button type="button" role="menuitem" class="opcion" onclick={conectar}>
    <Icon nombre="telefono" tamano={20} />
    {m.conectarTelefono}
  </button>
</div>

<style>
  .menu {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    width: min(22rem, 90vw);
    max-height: min(36rem, 75vh);
    overflow-y: auto;
    padding: var(--ns-espacio-2);
    color: var(--m3c-on-surface);
  }

  .controles {
    display: flex;
    justify-content: space-around;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-1) 0;
  }

  .control {
    position: relative;
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .control:hover:not(:disabled),
  .control:focus-visible {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .control:disabled {
    opacity: 0.38;
    cursor: default;
  }

  .control.activo {
    background: color-mix(in srgb, var(--m3c-primary) 12%, transparent);
    color: var(--m3c-primary);
  }

  .control.activo::after {
    content: '';
    position: absolute;
    bottom: 2px;
    left: 50%;
    width: 4px;
    height: 4px;
    border-radius: var(--ns-radio-pleno);
    background: currentColor;
    translate: -50% 0;
  }

  /* "Solo esta canción": un aro en lugar del punto, como en la barra. */
  .control.activo.una::after {
    width: 5px;
    height: 5px;
    border: 1.5px solid currentColor;
    background: transparent;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2);
    margin-bottom: var(--ns-espacio-1);
  }

  .portada {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: 3.5rem;
    height: 3.5rem;
    overflow: hidden;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }

  .portada img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong,
  .datos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .datos small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .opcion {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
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

  .opcion.destacada {
    background: color-mix(in srgb, var(--m3c-primary) 12%, transparent);
    color: var(--m3c-primary);
    font-weight: 700;
  }

  .opcion.activa {
    color: var(--m3c-primary);
  }

  /* La flecha del desplegable va al borde derecho, como en los selectores. */
  .flecha {
    display: inline-flex;
    margin-inline-start: auto;
    color: var(--m3c-on-surface-variant);
  }

  .anadir {
    padding: 0 var(--ns-espacio-2) var(--ns-espacio-2);
  }

  .anadir :global(.menu-anadir),
  .anadir :global(> *) {
    box-shadow: none;
  }

  hr {
    width: 100%;
    margin: var(--ns-espacio-1) 0;
    border: none;
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .destino {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    color: var(--m3c-primary);
  }

  .destino .datos {
    color: var(--m3c-on-surface);
  }

  .rotulo {
    padding: var(--ns-espacio-1) var(--ns-espacio-3) 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .nota {
    margin: 0;
    padding: 0 var(--ns-espacio-3);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    line-height: 1.4;
  }
</style>
