<!--
  @component
  Modo fiesta (ADR-012): panel del anfitrión en Ajustes > Dispositivos.
  De arriba abajo, por lo que se usa: encender, el QR para unirse, el karaoke
  (dar paso al siguiente turno), las peticiones de canciones y A ciegas. Las
  reacciones de los invitados no se listan aquí: flotan sobre la pantalla.
-->
<script lang="ts">
  import { permisos } from '#lib/core/permisos.svelte.ts';
  import AvisoCortafuegos from '#lib/ui/permisos/AvisoCortafuegos.svelte';
  import {
    alCambiarFiesta,
    copiarAlPortapapeles,
    type EstadoFiesta,
    fiestaEncender,
    fiestaEstado,
    fiestaModoAutomatico,
    fiestaRegenerarQr,
    fiestaResolverSugerencia,
    fiestaTurnoQuitar,
    fiestaTurnoSiguiente
  } from '#lib/core/ipc/aparte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { goto } from '$app/navigation';

  const tf = textosAparte.modoFiesta;
  const ts = textosRadio.fiesta;

  let estado = $state<EstadoFiesta>({
    activo: false,
    url: null,
    qr: null,
    aceptarAutomaticamente: false,
    sugerencias: [],
    bloqueados: 0,
    sala: { turnos: [], reacciones: [0, 0, 0, 0], marcador: [], dedicatoriasPendientes: 0 }
  });

  const cantando = $derived(estado.sala.turnos.find((x) => x.estado === 'cantando') ?? null);
  const enEspera = $derived(estado.sala.turnos.filter((x) => x.estado === 'espera'));
  const pendientes = $derived(estado.sala.dedicatoriasPendientes);
  const nombres = (t: { cantantes: { alias: string }[] }) =>
    t.cantantes.map((c) => c.alias).join(' + ');

  async function siguienteTurno() {
    estado = await fiestaTurnoSiguiente().catch(() => estado);
  }

  async function quitarTurno(id: number) {
    estado = await fiestaTurnoQuitar(id).catch(() => estado);
  }
  let cargando = $state(false);

  /** Copiar el enlace de invitados, para mandarlo por un chat en vez del QR. */
  let copiado = $state(false);
  async function copiarEnlace() {
    const url = estado.url;
    if (!url) return;
    try {
      await copiarAlPortapapeles(url);
    } catch {
      return;
    }
    copiado = true;
    setTimeout(() => (copiado = false), 2000);
  }

  async function refrescar() {
    try {
      estado = await fiestaEstado();
    } catch {
      // Mantiene el último estado conocido si falla la lectura puntual.
    }
  }

  $effect(() => {
    void refrescar();
    let soltar: (() => void) | null = null;
    void alCambiarFiesta(() => {
      void refrescar();
    }).then((fn) => {
      soltar = fn;
    });
    return () => {
      soltar?.();
    };
  });

  async function alternarActivo(activo: boolean) {
    if (cargando) return;
    cargando = true;
    try {
      estado = await fiestaEncender(activo);
    } finally {
      cargando = false;
    }
    if (activo && estado.activo) await permisos.alEncender('fiesta');
  }

  async function rotarQr() {
    if (cargando || !estado.activo) return;
    cargando = true;
    try {
      estado = await fiestaRegenerarQr();
    } finally {
      cargando = false;
    }
  }

  async function alternarAutomatico(activo: boolean) {
    try {
      estado = await fiestaModoAutomatico(activo);
    } catch {
      // Si falla, el siguiente refresco restaura el interruptor.
    }
  }

  async function resolver(id: number, aceptar: boolean, bloquear: boolean) {
    try {
      estado = await fiestaResolverSugerencia(id, aceptar, bloquear);
    } catch {
      // Ignorado.
    }
  }
</script>

<div class="bloque-fiesta">
  <h3><span class="icono"><Icon nombre="red" tamano={20} /></span>{tf.titulo}</h3>
  <p>{tf.ayuda}</p>

  <label class="ajuste interruptor">
    <span class="rotulo">
      {tf.interruptor}
      <small>{tf.interruptorAyuda}</small>
    </span>
    <input
      type="checkbox"
      role="switch"
      disabled={cargando}
      checked={estado.activo}
      onchange={(e) => alternarActivo(e.currentTarget.checked)}
    />
  </label>

  {#if estado.activo}<AvisoCortafuegos servicio="fiesta" />{/if}

  {#if estado.activo && estado.qr && estado.url}
    <div class="panel-qr">
      <div class="qr">
        <svg
          viewBox={`-4 -4 ${estado.qr.lado + 8} ${estado.qr.lado + 8}`}
          role="img"
          aria-label={tf.qrEtiqueta}
          shape-rendering="crispEdges"
        >
          <rect
            x="-4"
            y="-4"
            width={estado.qr.lado + 8}
            height={estado.qr.lado + 8}
            class="fondo"
          />
          <path d={estado.qr.trazado} class="tinta" />
        </svg>
      </div>

      <div class="info-qr">
        <small>{tf.urlEtiqueta}</small>
        <code class="enlace-fiesta">{estado.url}</code>
        <div class="acciones-qr">
          <button type="button" class="boton tonal" onclick={() => void copiarEnlace()}>
            <Icon nombre={copiado ? 'comprobado' : 'copiar'} tamano={16} />{copiado
              ? tf.enlaceCopiado
              : tf.copiarEnlace}
          </button>
          <button type="button" class="boton" disabled={cargando} onclick={rotarQr}>
            <Icon nombre="reintentar" tamano={16} />{tf.regenerarQr}
          </button>
        </div>
      </div>
    </div>

    <section class="sugerencias-bloque" aria-labelledby="fiesta-karaoke">
      <div class="cabecera-sugerencias">
        <h4 id="fiesta-karaoke">
          <span class="icono"><Icon nombre="microfono" tamano={18} /></span>{ts.karaoke}
        </h4>
      </div>
      {#if cantando}
        <p class="ahora-canta">
          {ts.cantandoAhora(nombres(cantando), cantando.titulo)}
          {#if cantando.cantantes.length > 1 && cantando.aplausos.length > 1}
            · {ts.batalla(cantando.aplausos[0] ?? 0, cantando.aplausos[1] ?? 0)}
          {/if}
        </p>
      {/if}
      {#if enEspera[0]}
        <button type="button" class="boton principal grande" onclick={() => void siguienteTurno()}>
          <Icon nombre="reproducir" tamano={18} />{ts.darPaso(nombres(enEspera[0]))}
          <small>· {enEspera[0].titulo}</small>
        </button>
      {:else if cantando}
        <button type="button" class="boton" onclick={() => void siguienteTurno()}>
          {ts.terminarTurno}
        </button>
      {:else}
        <p>{ts.karaokeAyuda}</p>
      {/if}
      {#if enEspera.length > 1}
        <small class="subtitulo">{ts.proximos}</small>
        <ul class="lista-sugerencias">
          {#each enEspera.slice(1) as turno (turno.id)}
            <li>
              <div class="datos-sugerencia">
                <strong>
                  {#each turno.cantantes as c, i (i)}
                    {#if i > 0}+
                    {/if}<span class="cantante" style:--color={`var(--ns-rueda-${c.color % 12})`}
                      >{c.alias}</span
                    >
                  {/each}
                </strong>
                <small>{turno.titulo} · {turno.artista}</small>
              </div>
              <button type="button" class="boton" onclick={() => void quitarTurno(turno.id)}
                >{ts.quitarTurno}</button
              >
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="sugerencias-bloque" aria-labelledby="fiesta-peticiones">
      <div class="cabecera-sugerencias">
        <h4 id="fiesta-peticiones">
          <span class="icono"><Icon nombre="cola" tamano={18} /></span>{tf.sugerenciasTitulo}
        </h4>
        {#if estado.bloqueados > 0}
          <small>{tf.bloqueados(estado.bloqueados)}</small>
        {/if}
      </div>

      <label class="ajuste interruptor">
        <span class="rotulo">
          {tf.automatico}
          <small>{tf.automaticoAyuda}</small>
        </span>
        <input
          type="checkbox"
          role="switch"
          checked={estado.aceptarAutomaticamente}
          onchange={(e) => alternarAutomatico(e.currentTarget.checked)}
        />
      </label>

      {#if estado.sugerencias.length === 0}
        <p>{tf.sinSugerencias}</p>
      {:else}
        <ul class="lista-sugerencias">
          {#each estado.sugerencias as s (s.id)}
            <li>
              <div class="datos-sugerencia">
                <strong>{s.pista.titulo}</strong>
                <small>
                  {s.pista.artista}
                  {#if s.alias}
                    · {tf.porInvitado(s.alias)}
                  {/if}
                </small>
              </div>

              {#if s.aceptada}
                <span class="insignia-cola">{tf.enCola}</span>
              {:else}
                <div class="botones-sugerencia">
                  <button
                    type="button"
                    class="boton principal"
                    onclick={() => resolver(s.id, true, false)}
                  >
                    {tf.aceptar}
                  </button>
                  <button type="button" class="boton" onclick={() => resolver(s.id, false, false)}>
                    {tf.descartar}
                  </button>
                  <button
                    type="button"
                    class="boton peligro"
                    onclick={() => resolver(s.id, false, true)}
                  >
                    {tf.bloquear}
                  </button>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
      {#if pendientes > 0}
        <p>{ts.dedicatorias(pendientes)}</p>
      {/if}
    </section>

    <section class="sugerencias-bloque" aria-labelledby="fiesta-aciegas">
      <div class="cabecera-sugerencias">
        <h4 id="fiesta-aciegas">
          <span class="icono"><Icon nombre="aCiegas" tamano={18} /></span>{ts.marcador}
        </h4>
        <button type="button" class="boton" onclick={() => void goto('/a-ciegas')}>
          {ts.abrirACiegas}
        </button>
      </div>
      {#if estado.sala.marcador.length === 0}
        <p>{ts.aCiegasAyuda}</p>
      {:else}
        <ol class="lista-sugerencias">
          {#each estado.sala.marcador as j, i (i)}
            <li>
              <span class="cantante" style:--color={`var(--ns-rueda-${j.color % 12})`}
                >{j.alias}</span
              >
              <small>{ts.puntos(j.puntos)}</small>
            </li>
          {/each}
        </ol>
      {/if}
    </section>
  {/if}
</div>

<style>
  .cantante {
    font-weight: 700;
    color: var(--color);
  }

  .ahora-canta {
    color: var(--m3c-on-surface);
    font-weight: 600;
  }

  .subtitulo {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
  }

  .bloque-fiesta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  .icono {
    display: inline-flex;
    color: var(--m3c-primary);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin: 0;
    font-size: var(--ns-texto-md);
  }

  h4 {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    margin: 0;
    font-size: var(--ns-texto-sm);
  }

  p {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .rotulo small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
  }

  input[type='checkbox'] {
    /* Con un rótulo largo al lado, el flex lo encogía y el interruptor se rompía. */
    flex-shrink: 0;
    appearance: none;
    -webkit-appearance: none;
    position: relative;
    width: 3rem;
    height: 1.75rem;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    cursor: pointer;
    transition:
      background var(--ns-duracion-corta) var(--ns-curva),
      border-color var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']::before {
    content: '';
    position: absolute;
    top: 50%;
    left: 0.25rem;
    transform: translateY(-50%);
    width: 1rem;
    height: 1rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-outline);
    transition:
      transform var(--ns-duracion-corta) var(--ns-curva),
      background var(--ns-duracion-corta) var(--ns-curva),
      width var(--ns-duracion-corta) var(--ns-curva),
      height var(--ns-duracion-corta) var(--ns-curva);
  }

  input[type='checkbox']:checked {
    background: var(--m3c-primary);
    border-color: var(--m3c-primary);
  }

  input[type='checkbox']:checked::before {
    transform: translate(1.25rem, -50%);
    background: var(--m3c-on-primary);
    width: 1.25rem;
    height: 1.25rem;
  }

  input[type='checkbox']:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  /* El QR va centrado y, debajo, el enlace con sus acciones. */
  .panel-qr {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .qr {
    width: 11rem;
    border-radius: var(--ns-radio-sm);
    overflow: hidden;
    flex-shrink: 0;
  }

  .qr svg {
    display: block;
    width: 100%;
    height: auto;
  }

  .fondo {
    fill: var(--ns-qr-fondo);
  }

  .tinta {
    fill: var(--ns-qr-tinta);
  }

  .info-qr {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    width: 100%;
    max-width: 32rem;
  }

  .info-qr small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .enlace-fiesta {
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-high);
    font-family: var(--ns-font-mono);
    font-size: var(--ns-texto-xs);
    word-break: break-all;
  }

  .acciones-qr {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--ns-espacio-2);
  }

  .acciones-qr .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .sugerencias-bloque {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .cabecera-sugerencias {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-2);
  }

  .cabecera-sugerencias small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .lista-sugerencias {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .lista-sugerencias li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .datos-sugerencia {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 12rem;
  }

  .datos-sugerencia strong {
    overflow: hidden;
    font-size: var(--ns-texto-sm);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .datos-sugerencia small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .botones-sugerencia {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .insignia-cola {
    padding: var(--ns-espacio-1) var(--ns-espacio-3);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-xs);
    font-weight: 600;
    cursor: pointer;
  }

  .boton.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .boton.grande {
    align-self: flex-start;
    max-width: 100%;
    height: 2.75rem;
    padding: 0 var(--ns-espacio-4);
    font-size: var(--ns-texto-sm);
  }

  .boton.grande small {
    overflow: hidden;
    font-weight: 400;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .boton.peligro {
    border-color: var(--m3c-error);
    background: var(--m3c-error);
    color: var(--m3c-on-error);
  }
</style>
