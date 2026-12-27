<!--
  @component
  «Traducir», en la consola de Letras: con qué traductor y a qué idioma, la canción
  que suena con sus idiomas, muchas a la vez, lo que está en marcha y lo ya hecho.
-->
<script lang="ts">
  import {
    agregadoInstalar,
    agregadosEstado,
    alCambiarLosAgregados
  } from '#lib/core/ipc/aparte.ts';
  import {
    bibliotecaPistas,
    type ConsultaPistas,
    type EstadoAgregado,
    NsError
  } from '#lib/core/ipc/index.ts';
  import {
    alCambiarLasLetras,
    alCambiarLaTraduccion,
    type ColaTraduccion,
    type GrupoPistas,
    type IdiomasDeLetra,
    letrasTraduccionCancelar,
    type MotoresTraduccion,
    type MotorTraduccion,
    traduccionBorrar,
    traduccionCola,
    traduccionElegirMotor,
    traduccionIdiomas,
    traduccionMotores,
    traduccionPausar,
    traduccionPedir,
    traduccionReintentar,
    traduccionVaciar
  } from '#lib/core/ipc/letras.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import BotonPrivacidad from '#lib/ui/privacidad/BotonPrivacidad.svelte';

  import ColaDeLetra from './ColaDeLetra.svelte';
  import LoteDeCanciones from './LoteDeCanciones.svelte';
  import { AGREGADO_DE, MOTORES } from './traductores.ts';

  const { oncerrar }: { oncerrar: () => void } = $props();
  const t = textosLetras.traducir;
  const tm = textosLetras.traductor;
  const ta = textosAparte.agregados;
  const TRADUCIDAS: ConsultaPistas = {
    texto: null,
    favoritas: false,
    sinVerificar: false,
    con: ['traducida'],
    albumId: null,
    artistaId: null,
    orden: 'tituloAsc'
  };

  let motores = $state<MotoresTraduccion | null>(null);
  let agregados = $state<EstadoAgregado[]>([]);
  let cola = $state.raw<ColaTraduccion | null>(null);
  let idiomas = $state<IdiomasDeLetra | null>(null);
  /** El idioma elegido aquí; sin tocarlo, el de Ajustes. */
  let elegido = $state<string | null>(null);
  let fallo = $state<string | null>(null);
  let sinRed = $state(false);

  /** Cuántas canciones hay ya traducidas, a cualquier idioma. */
  let total = $state(0);

  const pista = $derived(reproductor.pista);
  const destino = $derived(
    elegido !== null && motores?.destinos.includes(elegido) ? elegido : (motores?.destino ?? 'es')
  );
  const nombre = (l: string) => textosLetras.idiomas[l] ?? l;
  const instalados = $derived(motores?.instalados ?? []);
  const instalando = $derived(
    MOTORES.map((m) => agregados.find((a) => a.id === AGREGADO_DE[m])?.progreso).find(
      (p) => p != null
    ) ?? null
  );
  const opcionesMotor = $derived(
    MOTORES.map((m) => ({
      valor: m,
      etiqueta: instalados.includes(m) ? tm.motores[m] : t.sinInstalar(tm.motores[m]),
      ...(instalados.includes(m) ? {} : { icono: 'descargar' as const })
    }))
  );
  const opcionesDestino = $derived(
    (motores?.destinos ?? []).map((l) => ({ valor: l, etiqueta: nombre(l) }))
  );
  const ahora = $derived(cola?.ahora ?? null);
  const deEsta = $derived(ahora !== null && ahora.pista === pista?.id ? ahora : null);
  const enEspera = $derived(
    cola?.cola.cola.some((c) => c.pista === pista?.id && c.destino === destino) ?? false
  );
  const yaEsta = $derived(idiomas?.origen.length === 1 && idiomas.origen[0] === destino);
  const yaHecha = $derived(idiomas?.hechas.some((h) => h.destino === destino) ?? false);

  async function leer() {
    const id = pista?.id;
    const [m, a, c, i, n] = await Promise.all([
      traduccionMotores().catch(() => null),
      agregadosEstado().catch(() => []),
      traduccionCola().catch(() => null),
      id === undefined ? null : traduccionIdiomas(id).catch(() => null),
      bibliotecaPistas(TRADUCIDAS, 0, 1).catch(() => null)
    ]);
    motores = m;
    agregados = a;
    cola = c;
    total = n?.total ?? 0;
    if (pista?.id === id) idiomas = i;
  }

  $effect(() => {
    void pista?.id;
    void leer();
  });

  $effect(() => {
    let pendiente: ReturnType<typeof setTimeout> | undefined;
    // Los avisos de avance llegan seguidos: se agrupan.
    const luego = () => {
      pendiente ??= setTimeout(() => {
        pendiente = undefined;
        void leer();
      }, 200);
    };
    const quitar = [
      alCambiarLaTraduccion(luego),
      alCambiarLosAgregados(luego),
      alCambiarLasLetras(luego)
    ];
    return () => {
      clearTimeout(pendiente);
      for (const q of quitar) void q.then((f) => f());
    };
  });

  async function instalar(m: MotorTraduccion) {
    fallo = null;
    sinRed = false;
    try {
      // El amplio pasa por el inglés del básico: sin él no traduce.
      if (m === 'amplio' && !instalados.includes('basico'))
        await agregadoInstalar(AGREGADO_DE.basico);
      await agregadoInstalar(AGREGADO_DE[m]);
    } catch (error) {
      const codigo = error instanceof NsError ? error.code : '';
      fallo = ta.errores[codigo] ?? ta.error;
      sinRed = codigo === 'NETWORK_DISABLED';
    }
    await leer();
  }

  async function orden(accion: () => Promise<unknown>) {
    await accion().catch(() => notificar.error(t.error));
    await leer();
  }

  const elegirMotor = (m: MotorTraduccion) =>
    instalados.includes(m) ? orden(() => traduccionElegirMotor(m)) : instalar(m);

  function listo(): boolean {
    if (motores?.activo) return true;
    if (instalando === null) void instalar('basico');
    return false;
  }

  async function pedir(grupo: GrupoPistas) {
    try {
      const p = await traduccionPedir(grupo, destino);
      const resto = [
        p.yaEstaban > 0 ? t.yaEstaban(p.yaEstaban) : '',
        p.sinLetra > 0 ? t.faltaLetra(p.sinLetra) : ''
      ];
      notificar.informacion(t.entraron(p.entraron), resto.filter(Boolean).join(' '));
    } catch {
      notificar.error(t.error);
    }
    await leer();
  }

  const borrar = (id: number, l: string) => orden(() => traduccionBorrar(id, l));
</script>

{#snippet idiomasDe(id: number, lista: readonly string[])}
  <span class="chips">
    {#each lista as l (l)}
      <span class="chip">
        {nombre(l)}
        <button
          type="button"
          aria-label={t.borrar(nombre(l))}
          title={t.borrar(nombre(l))}
          onclick={() => void borrar(id, l)}
        >
          <Icon nombre="cerrar" tamano={12} />
        </button>
      </span>
    {/each}
  </span>
{/snippet}

<section class="tarjeta" aria-labelledby="tr-titulo">
  <h3 id="tr-titulo" class="rotulo">{t.titulo}</h3>
  <p class="nota">{t.ayuda}</p>
  <div class="ajuste">
    <span>{t.con}</span>
    <MenuSelector
      opciones={opcionesMotor}
      valor={motores?.activo ?? 'basico'}
      ariaLabel={t.con}
      controlado
      onchange={(m) => void elegirMotor(m)}
    />
  </div>
  {#if instalando !== null}
    <p class="nota" role="status">{t.instalando(Math.floor(instalando * 100))}</p>
  {:else if motores && !motores.activo}
    <p class="nota">{t.sinTraductor}</p>
  {/if}
  {#if fallo}<p class="nota aviso" role="alert">{fallo}</p>{/if}
  {#if sinRed}<BotonPrivacidad />{/if}
  {#if opcionesDestino.length > 0}
    <div class="ajuste">
      <span>{t.a}</span>
      <MenuSelector
        opciones={opcionesDestino}
        valor={destino}
        ariaLabel={t.a}
        controlado
        onchange={(l) => (elegido = l)}
      />
    </div>
  {/if}

  {#if pista && idiomas}
    <div class="esta">
      <strong>{pista.titulo}</strong>
      {#if !idiomas.conTiempos}
        <span class="nota">{t.sinLetra}</span>
      {:else}
        <span class="nota">
          {idiomas.origen.length > 0
            ? t.viene(idiomas.origen.map(nombre).join(', '))
            : t.sinReconocer}
        </span>
        {#if idiomas.hechas.length > 0}
          <span class="nota">{t.estaEn}</span>
          {@render idiomasDe(
            pista.id,
            idiomas.hechas.map((h) => h.destino)
          )}
        {:else}
          <span class="nota">{t.ninguna}</span>
        {/if}
        {#if deEsta}
          <span class="nota" role="status">
            {t.traduciendo(nombre(deEsta.destino), Math.round(deEsta.fraccion * 100))}
          </span>
        {:else if yaEsta}
          <span class="nota">{t.yaEn(nombre(destino))}</span>
        {:else if !yaHecha}
          <button
            type="button"
            class="boton relleno"
            disabled={enEspera}
            onclick={() => {
              if (listo()) void pedir({ tipo: 'pista', id: pista.id });
            }}
          >
            <Icon nombre="traducir" tamano={16} />
            {enEspera ? textosLetras.cola.enEspera : t.esta}
          </button>
        {/if}
      {/if}
    </div>
  {/if}

  <h4 class="rotulo">{t.lote}</h4>
  <LoteDeCanciones
    titulo={t.lote}
    confirmar={t.confirmarBiblioteca(nombre(destino))}
    {listo}
    onpedir={(g) => void pedir(g)}
    ver={total > 0 ? { con: 'traducida', oncerrar } : null}
  />
</section>

{#if cola && (cola.cola.pendientes > 0 || cola.cola.fallidas > 0 || cola.cola.pausada)}
  <ColaDeLetra
    cola={cola.cola}
    ahora={ahora && { pista: ahora.pista, destino: ahora.destino, avance: ahora.fraccion }}
    onpausar={(si) => void orden(() => traduccionPausar(si))}
    onquitar={(p, l) => void orden(() => letrasTraduccionCancelar(p, l))}
    onvaciar={() => void orden(traduccionVaciar)}
    onreintentar={() => void orden(traduccionReintentar)}
  />
{/if}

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

  .nota {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .nota.aviso {
    color: var(--m3c-error);
  }

  .ajuste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .esta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    padding: var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container-highest);
  }

  .esta .boton {
    margin-top: var(--ns-espacio-2);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-1);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    padding: 0 var(--ns-espacio-1) 0 var(--ns-espacio-3);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .chip button {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  .chip button:hover {
    background: color-mix(in srgb, currentColor 14%, transparent);
  }

  .boton {
    display: inline-flex;
    align-self: flex-start;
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

  .boton:hover:not(.relleno, :disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .boton.relleno {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .boton:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
