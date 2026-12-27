<!--
  @component
  La consola de Letras (ADR-020), hermana de la de karaoke: el modelo activo, lo
  que suena con su estado y sus acciones, la cola con su progreso real, y
  preparar favoritas, una playlist o toda la biblioteca. Al final, «Traducir».

  Nada se prepara solo: cada canción entra en la cola por una acción de aquí, de
  la barra (Modo seguro con "pausar y preparar") o del menú de una canción.
  Los modelos se instalan desde aquí mismo: la consola es donde se nota que
  faltan, y mandar a Ajustes a buscarlos era un paso de más.
-->
<script lang="ts">
  import BotonPrivacidad from '#lib/ui/privacidad/BotonPrivacidad.svelte';
  import { onMount } from 'svelte';
  import {
    NsError,
    type EstadoAgregado,
    type PlaylistResumen,
    playlistsListar,
    urlPortada
  } from '#lib/core/ipc/index.ts';
  import {
    agregadoInstalar,
    agregadosEstado,
    alCambiarLosAgregados
  } from '#lib/core/ipc/aparte.ts';
  import {
    alCambiarLasLetras,
    type EstadoLetras,
    type LetraPreparada,
    letraBorrar,
    letraCorregir,
    letraPegar,
    type FormatoLetra,
    letraPreparada,
    letrasCancelar,
    letrasElegirModelo,
    letrasEstado,
    letrasPausar,
    letrasPedir,
    letrasPedirGrupo,
    letrasReintentar,
    type ModeloWhisper,
    type Operacion
  } from '#lib/core/ipc/letras.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import VerLasListas from '#lib/ui/biblioteca/VerLasListas.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import SeccionTraducir from './SeccionTraducir.svelte';

  const { oncerrar }: { oncerrar: () => void } = $props();

  const t = textosAparte.letrasConsola;
  const ta = textosAparte.agregados;

  let estado = $state<EstadoLetras | null>(null);
  let agregados = $state<EstadoAgregado[]>([]);
  let actual = $state<LetraPreparada | null>(null);
  let playlists = $state<PlaylistResumen[]>([]);
  let fallo = $state<string | null>(null);
  /** La descarga chocó con la red apagada: se ofrece ir a encenderla. */
  let falloSinRed = $state(false);
  /** La confirmación pendiente: preparar la biblioteca o rehacer una corregida. */
  let confirmar = $state<'biblioteca' | 'rehacer' | null>(null);
  /** El modelo cuyas letras se van a rehacer en lote, a la espera de confirmar. */
  let rehacerDe = $state<ModeloWhisper | null>(null);

  const pista = $derived(reproductor.pista);
  const preparando = $derived(estado?.preparando ?? null);
  const pct = $derived(Math.round((preparando?.fraccion ?? 0) * 100));
  const estaSePrepara = $derived(preparando !== null && preparando.pista === pista?.id);
  const hayModelo = $derived(estado?.modelos.some((m) => m.activo) ?? false);
  const instalados = $derived(estado?.modelos.filter((m) => m.instalado) ?? []);
  const enCola = $derived(
    pista ? (estado?.cola.some((c) => c.pista === pista.id) ?? false) : false
  );
  const esInstrumental = $derived(
    reproductor.instantanea.coberturaSegura === 'instrumental' && actual === null
  );

  const opcionesPlaylist = $derived([
    { valor: 0, etiqueta: t.prepararPlaylist, icono: 'playlists' as const },
    ...playlists.map((p) => ({ valor: p.id, etiqueta: p.nombre, icono: 'playlists' as const }))
  ]);

  const opcionesModelo = $derived(
    instalados.map((m) => ({ valor: m.modelo, etiqueta: t.modelos[m.modelo] }))
  );

  const progresoDe = (m: ModeloWhisper) =>
    agregados.find((a) => a.id === idDe(m))?.progreso ?? null;

  const IDS = {
    tiny: 'whisperTiny',
    base: 'whisperBase',
    small: 'whisperSmall',
    medium: 'whisperMedium',
    largeV3Turbo: 'whisperLargeV3Turbo'
  } as const satisfies Record<ModeloWhisper, string>;
  const idDe = (m: ModeloWhisper) => IDS[m];
  const primero = $derived(instalados[0]?.modelo ?? 'small');

  const megas = (bytes: number) => Math.round(bytes / 1_048_576);

  // La base guarda la clave del modelo (`large-v3-turbo`); el puente, su
  // variante (`largeV3Turbo`). Una clave desconocida (de un modelo retirado)
  // se enseña tal cual: sigue siendo quien la hizo.
  const CLAVES: Record<string, ModeloWhisper> = {
    tiny: 'tiny',
    base: 'base',
    small: 'small',
    medium: 'medium',
    'large-v3-turbo': 'largeV3Turbo'
  };
  const nombreDeClave = (c: string) => {
    const m = CLAVES[c];
    return m ? t.nombresModelo[m] : c;
  };
  const activo = $derived(estado?.modelos.find((m) => m.activo)?.modelo ?? null);
  const cuantasDe = (m: ModeloWhisper) =>
    estado?.porModelo.find((x) => x.modelo === m)?.pistas ?? 0;

  async function refrescar() {
    estado = await letrasEstado().catch(() => null);
    agregados = await agregadosEstado().catch(() => []);
    const id = pista?.id;
    actual = id === undefined ? null : await letraPreparada(id).catch(() => null);
  }

  onMount(() => {
    void refrescar();
    void playlistsListar({ texto: null, categoria: null, orden: 'nombreAsc' })
      .then((p) => (playlists = p.filter((x) => x.numPistas > 0)))
      .catch(() => undefined);
    const quitarLetras = alCambiarLasLetras(() => void refrescar());
    const quitarAgregados = alCambiarLosAgregados(() => void refrescar());
    return () => {
      void quitarLetras.then((q) => q());
      void quitarAgregados.then((q) => q());
    };
  });

  // Otra canción: su estado.
  $effect(() => {
    const id = pista?.id;
    if (id === undefined) {
      actual = null;
      return;
    }
    void letraPreparada(id)
      .then((l) => {
        if (reproductor.pista?.id === id) actual = l;
      })
      .catch(() => undefined);
  });

  async function instalar(m: ModeloWhisper) {
    fallo = null;
    falloSinRed = false;
    try {
      await agregadoInstalar(idDe(m));
    } catch (error) {
      const codigo = error instanceof NsError ? error.code : '';
      fallo = ta.errores[codigo] ?? ta.error;
      falloSinRed = codigo === 'NETWORK_DISABLED';
    }
  }

  async function elegir(m: ModeloWhisper) {
    await letrasElegirModelo(m).catch(() => notificar.error(t.error));
    await refrescar();
  }

  async function pedir(op: Operacion) {
    if (!pista) return;
    if (op === 'regenerar' && actual?.corregida && confirmar !== 'rehacer') {
      confirmar = 'rehacer';
      return;
    }
    confirmar = null;
    try {
      await letrasPedir([pista.id], op);
      await refrescar();
    } catch {
      notificar.error(t.error);
    }
  }

  /** El texto en edición, una línea por renglón; `null` sin editar. */
  let borrador = $state<string | null>(null);

  /**
   * Cada renglón sustituye a su línea: la línea conserva su momento y cada
   * palabra que siga igual en su sitio conserva el suyo; las cambiadas quedan
   * sin tiempo (no se inventa). Renglones de más se añaden sin tiempo.
   */
  async function guardarCorreccion() {
    if (!pista || !actual || borrador === null) return;
    const renglones = borrador
      .split('\n')
      .map((r) => r.trim())
      .filter((r) => r.length > 0);
    const lineas = renglones.map((texto, i) => {
      const previa = actual?.lineas[i];
      const palabras = texto.split(/\s+/).map((w, j) => {
        const antes = previa?.palabras[j];
        return antes && antes.texto === w
          ? antes
          : { texto: w, inicioMs: null, finMs: null, confianza: null };
      });
      return { inicioMs: previa?.inicioMs ?? null, finMs: previa?.finMs ?? null, palabras };
    });
    try {
      await letraCorregir(pista.id, lineas);
      borrador = null;
      notificar.informacion(t.corregidaGuardada);
      await refrescar();
    } catch {
      notificar.error(t.error);
    }
  }

  /** La letra que se está pegando; `null` sin pegar. */
  let pegada = $state<string | null>(null);
  let formatoElegido = $state<FormatoLetra | null>(null);
  // Si no se elige, se deduce: con marcas [mm:ss] es LRC.
  const formatoPegada = $derived<FormatoLetra>(
    formatoElegido ?? (/^\s*\[\d{1,3}:\d{2}/m.test(pegada ?? '') ? 'lrc' : 'plana')
  );

  async function guardarPegada() {
    if (!pista || pegada === null || pegada.trim().length === 0) return;
    try {
      await letraPegar(pista.id, pegada, formatoPegada);
      pegada = null;
      formatoElegido = null;
      notificar.informacion(t.pegadaGuardada);
      await refrescar();
    } catch {
      notificar.error(formatoPegada === 'lrc' ? t.pegadaLrcInvalida : t.error);
    }
  }

  async function borrar() {
    if (!pista) return;
    try {
      await letraBorrar(pista.id);
      notificar.informacion(t.borrada);
      await refrescar();
    } catch {
      notificar.error(t.error);
    }
  }

  async function grupo(g: Parameters<typeof letrasPedirGrupo>[0]) {
    confirmar = null;
    const n = await letrasPedirGrupo(g).catch(() => null);
    if (n === null) {
      notificar.error(t.error);
      return;
    }
    notificar.informacion(t.enCola(n));
    await refrescar();
  }

  async function rehacerModelo() {
    const m = rehacerDe;
    rehacerDe = null;
    if (m === null) return;
    await grupo({ tipo: 'modelo', modelo: m });
  }

  async function alternarPausa() {
    if (!estado) return;
    await letrasPausar(!estado.pausada).catch(() => notificar.error(t.error));
    await refrescar();
  }

  async function reintentar() {
    await letrasReintentar().catch(() => notificar.error(t.error));
    await refrescar();
  }

  async function cancelar(p: number | null) {
    await letrasCancelar(p).catch(() => notificar.error(t.error));
    await refrescar();
  }
</script>

<Cajon titulo={t.titulo} subtitulo={t.subtitulo} icono="letras" {oncerrar}>
  {#if estado}
    <section class="tarjeta" aria-labelledby="l-modelo">
      <h3 id="l-modelo" class="rotulo">{hayModelo ? t.modelo : t.sinModelo}</h3>
      {#if !hayModelo}
        <p class="nota">{t.sinModeloExplicacion}</p>
      {/if}
      {#if instalados.length > 1}
        <MenuSelector
          opciones={opcionesModelo}
          valor={estado.modelos.find((m) => m.activo)?.modelo ?? primero}
          ariaLabel={t.modelo}
          onchange={(m) => void elegir(m)}
        />
        <p class="nota">{t.cambiarModeloNota}</p>
      {:else if instalados.length === 1}
        <p class="cifra">{t.modelos[primero]}</p>
      {/if}
      <ul class="modelos">
        {#each estado.modelos.filter((m) => !m.instalado) as m (m.modelo)}
          {@const progreso = progresoDe(m.modelo)}
          <li>
            <span class="datos">
              <strong>{ta.nombres[idDe(m.modelo)]}</strong>
              <span>{ta.descripciones[idDe(m.modelo)]}</span>
            </span>
            {#if progreso !== null}
              <span class="turno">{ta.descargando(Math.floor(progreso * 100))}</span>
            {:else}
              <button type="button" class="boton" onclick={() => void instalar(m.modelo)}>
                <Icon nombre="descargar" tamano={16} />{ta.instalar(megas(m.bytes))}
              </button>
            {/if}
          </li>
        {/each}
      </ul>
      {#if fallo}<p class="nota aviso" role="alert">{fallo}</p>{/if}
      {#if falloSinRed}<BotonPrivacidad />{/if}
    </section>
  {/if}

  <section class="tarjeta" aria-labelledby="l-ahora">
    <h3 id="l-ahora" class="rotulo">{t.ahora}</h3>
    {#if pista}
      <div class="pista">
        <span class="portada">
          {#if pista.tienePortada}
            <img draggable="false" src={urlPortada('pista', pista.id, 128)} alt="" />
          {:else}
            <Icon nombre="cancion" tamano={22} />
          {/if}
        </span>
        <span class="datos">
          <strong>{pista.titulo}</strong>
          <span>{pista.artista}</span>
          {#if estaSePrepara}
            <span class="estado">{t.preparandoEsta(pct)}</span>
          {:else if actual}
            <span class="estado lista">
              <Icon nombre="comprobado" tamano={14} />
              {actual.granularidad === 'palabra' ? t.estados.palabra : t.estados.linea}
            </span>
            <span class="estado">
              {actual.corregida ? t.estados.corregida : t.origen[actual.textoOrigen]}
            </span>
            {#if actual.modelo && !actual.corregida}
              <span class="estado">{t.hechaCon(nombreDeClave(actual.modelo))}</span>
            {/if}
          {:else if esInstrumental}
            <span class="estado">{t.estados.instrumental}</span>
          {:else}
            <span class="estado">{t.estados.sinPreparar}</span>
          {/if}
        </span>
      </div>
      {#if estaSePrepara}
        <div
          class="barra"
          role="progressbar"
          aria-valuenow={pct}
          aria-valuemin={0}
          aria-valuemax={100}
        >
          <span style:width={`${pct}%`}></span>
        </div>
      {:else if enCola}
        <button type="button" class="boton" onclick={() => void cancelar(pista.id)}>
          <Icon nombre="cerrar" tamano={16} />{t.cancelar}
        </button>
      {:else if hayModelo}
        <div class="botones">
          <button
            type="button"
            class="boton"
            onclick={() => {
              borrador = null;
              pegada = '';
            }}
          >
            <Icon nombre="letras" tamano={16} />{t.pegar}
          </button>
          {#if !actual}
            <button type="button" class="boton relleno" onclick={() => void pedir('auto')}>
              <Icon nombre="letras" tamano={16} />{t.preparar}
            </button>
          {:else}
            {#if actual.granularidad === 'linea'}
              <button type="button" class="boton relleno" onclick={() => void pedir('refinar')}>
                <Icon nombre="letras" tamano={16} />{t.refinar}
              </button>
            {/if}
            <button type="button" class="boton" onclick={() => void pedir('regenerar')}>
              <Icon nombre="reintentar" tamano={16} />{t.rehacer}
            </button>
            <button
              type="button"
              class="boton"
              onclick={() => (
                (pegada = null),
                (borrador =
                  actual?.lineas.map((l) => l.palabras.map((p) => p.texto).join(' ')).join('\n') ??
                  '')
              )}
            >
              <Icon nombre="editar" tamano={16} />{t.corregir}
            </button>
            <button type="button" class="boton" onclick={() => void borrar()}>
              <Icon nombre="borrar" tamano={16} />{t.borrar}
            </button>
          {/if}
        </div>
        {#if pegada !== null}
          <div class="correccion">
            <span class="nota">{t.pegarAyuda}</span>
            <div class="botones" role="group" aria-label={t.formato}>
              <button
                type="button"
                class="boton"
                class:relleno={formatoPegada === 'plana'}
                aria-pressed={formatoPegada === 'plana'}
                onclick={() => (formatoElegido = 'plana')}>{t.formatoPlana}</button
              >
              <button
                type="button"
                class="boton"
                class:relleno={formatoPegada === 'lrc'}
                aria-pressed={formatoPegada === 'lrc'}
                onclick={() => (formatoElegido = 'lrc')}>{t.formatoLrc}</button
              >
            </div>
            <textarea rows="10" spellcheck="false" aria-label={t.pegar} bind:value={pegada}
            ></textarea>
          </div>
          <div class="botones">
            <button
              type="button"
              class="boton relleno"
              disabled={pegada.trim().length === 0}
              onclick={() => void guardarPegada()}
            >
              {t.guardarPegada}
            </button>
            <button
              type="button"
              class="boton"
              onclick={() => {
                pegada = null;
                formatoElegido = null;
              }}
            >
              {t.cancelarCorreccion}
            </button>
          </div>
        {/if}
        {#if borrador !== null}
          <label class="correccion">
            <span class="nota">{t.corregirAyuda}</span>
            <textarea rows="10" spellcheck="false" bind:value={borrador}></textarea>
          </label>
          <div class="botones">
            <button type="button" class="boton relleno" onclick={() => void guardarCorreccion()}>
              {t.guardarCorreccion}
            </button>
            <button type="button" class="boton" onclick={() => (borrador = null)}>
              {t.cancelarCorreccion}
            </button>
          </div>
        {/if}
      {/if}
    {:else}
      <p class="nota">{t.nadaSonando}</p>
    {/if}
  </section>

  {#if estado && hayModelo}
    <section class="tarjeta" aria-labelledby="l-prep">
      <h3 id="l-prep" class="rotulo">{t.enPreparacion}</h3>
      {#if estado.pausada}
        <p class="nota">{t.pausada}</p>
      {/if}
      {#if estado.cola.length > 0}
        <ol class="cola">
          {#each estado.cola as c (c.pista)}
            {@const activa = preparando?.pista === c.pista}
            <li class:activa>
              <span class="portada mini">
                {#if c.tienePortada}
                  <img
                    draggable="false"
                    src={urlPortada('pista', c.pista, 96)}
                    alt=""
                    loading="lazy"
                    decoding="async"
                  />
                {:else}
                  <Icon nombre="cancion" tamano={16} />
                {/if}
              </span>
              <span class="datos">
                <strong>{c.titulo}</strong>
                <span>{c.artista} · {t.operaciones[c.operacion]}</span>
              </span>
              <span class="turno">{activa ? `${pct} %` : t.enEspera}</span>
              <button
                type="button"
                class="quitar"
                aria-label={t.cancelar}
                title={t.cancelar}
                onclick={() => void cancelar(c.pista)}
              >
                <Icon nombre="cerrar" tamano={16} />
              </button>
              {#if activa}
                <div
                  class="barra"
                  role="progressbar"
                  aria-label={c.titulo}
                  aria-valuenow={pct}
                  aria-valuemin={0}
                  aria-valuemax={100}
                >
                  <span style:width={`${pct}%`}></span>
                </div>
              {/if}
            </li>
          {/each}
        </ol>
        {#if estado.pendientes > estado.cola.length}
          <p class="nota">{t.yMas(estado.pendientes - estado.cola.length)}</p>
        {/if}
        <p class="nota">{t.siguePorSuCuenta}</p>
      {:else}
        <p class="nota">{t.sinPendientes}</p>
      {/if}
      <div class="botones">
        {#if estado.pendientes > 0 || estado.pausada}
          <button type="button" class="boton" onclick={() => void alternarPausa()}>
            <Icon nombre={estado.pausada ? 'reproducir' : 'pausa'} tamano={16} />
            {estado.pausada ? t.reanudar : t.pausar}
          </button>
        {/if}
        {#if estado.pendientes > 0}
          <button type="button" class="boton" onclick={() => void cancelar(null)}>
            <Icon nombre="borrar" tamano={16} />{t.cancelarTodo}
          </button>
        {/if}
      </div>
      {#if estado.fallidas > 0}
        <p class="nota aviso">{t.fallidas(estado.fallidas)}</p>
        <button type="button" class="boton" onclick={() => void reintentar()}>
          <Icon nombre="reintentar" tamano={16} />{t.reintentar}
        </button>
      {/if}
    </section>

    <section class="tarjeta" aria-labelledby="l-rep">
      <h3 id="l-rep" class="rotulo">{t.preparadas}</h3>
      <p class="cifra">{t.listas(estado.listas)}</p>
      {#if estado.instrumentales > 0}
        <p class="nota">{t.instrumentales(estado.instrumentales)}</p>
      {/if}
      {#if estado.porModelo.length > 0}
        <h4 class="rotulo">{t.porModelo}</h4>
        <ul class="modelos">
          {#each estado.porModelo as m (m.modelo)}
            <li>
              <span class="datos">
                <strong>{t.deModelo(t.nombresModelo[m.modelo], m.pistas)}</strong>
              </span>
              <!-- Rehacer con el mismo modelo que las hizo, o sin modelo activo con el
                   que rehacerlas, no cambiaría nada: no se ofrece. -->
              {#if activo !== null && m.modelo !== activo}
                <button type="button" class="boton" onclick={() => (rehacerDe = m.modelo)}>
                  <Icon nombre="reintentar" tamano={16} />{t.rehacerModelo}
                </button>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
      <div class="botones">
        {#if estado.listas > 0}
          <VerLasListas con="letra" {oncerrar} />
        {/if}
        <button type="button" class="boton" onclick={() => void grupo({ tipo: 'favoritas' })}>
          <Icon nombre="favorito" tamano={16} />{t.prepararFavoritas}
        </button>
        {#if playlists.length > 0}
          <MenuSelector
            opciones={opcionesPlaylist}
            valor={0}
            controlado
            ariaLabel={t.elegirPlaylist}
            onchange={(id) => {
              if (id !== 0) void grupo({ tipo: 'playlist', id });
            }}
          />
        {/if}
        <button type="button" class="boton" onclick={() => (confirmar = 'biblioteca')}>
          <Icon nombre="biblioteca" tamano={16} />{t.prepararBiblioteca}
        </button>
      </div>
    </section>
  {/if}

  <SeccionTraducir {oncerrar} />
</Cajon>

<DialogoConfirmar
  abierto={confirmar !== null}
  titulo={confirmar === 'biblioteca' ? t.prepararBiblioteca : t.rehacer}
  mensaje={confirmar === 'biblioteca'
    ? t.confirmarBiblioteca
    : actual?.textoOrigen === 'usuario'
      ? t.confirmarRehacerTuyo
      : t.confirmarRehacerCorregida}
  destructivo={confirmar === 'rehacer'}
  onconfirmar={() =>
    void (confirmar === 'biblioteca' ? grupo({ tipo: 'biblioteca' }) : pedir('regenerar'))}
  oncerrar={() => (confirmar = null)}
/>

<DialogoConfirmar
  abierto={rehacerDe !== null}
  titulo={t.rehacerModelo}
  mensaje={rehacerDe === null || activo === null
    ? ''
    : t.confirmarRehacerModelo(
        t.nombresModelo[rehacerDe],
        cuantasDe(rehacerDe),
        t.nombresModelo[activo]
      )}
  onconfirmar={() => void rehacerModelo()}
  oncerrar={() => (rehacerDe = null)}
/>

<style>
  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-high);
  }

  .rotulo {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .pista {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  .portada {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: 4rem;
    height: 4rem;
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
    gap: 0.125rem;
    min-width: 0;
  }

  .datos strong,
  .datos > span:not(.estado) {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .datos > span:not(.estado) {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .modelos .datos > span {
    white-space: normal;
  }

  .estado {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    margin-top: var(--ns-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-weight: 600;
  }

  .estado.lista {
    color: var(--m3c-primary);
  }

  .barra {
    height: 0.375rem;
    overflow: hidden;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
  }

  .barra span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
    transition: width var(--ns-duracion-media) var(--ns-curva);
  }

  .modelos,
  .cola {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .modelos li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-2) 0;
  }

  .cola li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--ns-espacio-1) var(--ns-espacio-3);
    padding: var(--ns-espacio-2);
    border-radius: var(--ns-radio-md);
  }

  .cola li.activa {
    background: var(--m3c-surface-container-highest);
  }

  .cola li .barra {
    grid-column: 1 / -1;
  }

  .portada.mini {
    width: 2.5rem;
    height: 2.5rem;
  }

  .turno {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
  }

  .activa .turno {
    color: var(--m3c-primary);
  }

  .quitar {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .quitar:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .correccion {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .correccion textarea {
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    resize: vertical;
  }

  .nota {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .nota.aviso {
    color: var(--m3c-error);
  }

  .cifra {
    margin: 0;
    font-size: var(--ns-texto-lg);
    font-weight: 700;
  }

  .botones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .boton {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    justify-content: center;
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
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .boton:hover {
    background: var(--m3c-surface-container-highest);
  }

  .boton.relleno {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .boton.relleno:hover {
    filter: brightness(1.06);
  }
</style>
