<!--
  @component
  La consola «¿Quién canta?» (ADR-028), hermana de Letras y Karaoke: quién canta lo
  que suena, lo que se está averiguando y pedirlo para muchas canciones.
-->
<script lang="ts">
  import { agregadosEstado, alCambiarLosAgregados } from '#lib/core/ipc/aparte.ts';
  import {
    type Credito,
    creditosBuscar,
    creditosPista,
    type GrupoPistas,
    quienCantaCancelar,
    quienCantaPausar,
    quienCantaReintentar
  } from '#lib/core/ipc/creditos.ts';
  import { type EstadoAgregado, urlPortada } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { textosCreditos } from '#lib/i18n/creditos.ts';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import ColaDeLetra from '#lib/ui/letras/ColaDeLetra.svelte';
  import LoteDeCanciones from '#lib/ui/letras/LoteDeCanciones.svelte';

  import QuienCanta from './QuienCanta.svelte';
  import { voces } from './voces.svelte.ts';

  const { oncerrar }: { oncerrar: () => void } = $props();
  const t = textosCreditos;
  const c = t.consola;
  const ta = textosAparte.agregados;
  const NECESARIOS = ['karaoke', 'voces'] as const;

  let agregados = $state<EstadoAgregado[]>([]);
  let oferta = $state<(typeof NECESARIOS)[number] | null>(null);
  let creditos = $state<Credito[] | null>(null);
  let verCreditos = $state(false);

  const pista = $derived(reproductor.pista);
  /** Mientras el cajón entra no se pinta nada más: la cola y las letras lo trababan. */
  const ENTRA_MS = 320;
  let dentro = $state(false);
  const alEntrar = new Promise<void>((r) => setTimeout(r, ENTRA_MS));
  void alEntrar.then(() => (dentro = true));
  const estado = $derived(dentro ? voces.estado : null);
  const faltan = $derived(
    NECESARIOS.filter(
      (id) => agregados.length > 0 && !agregados.some((a) => a.id === id && a.instalado)
    )
  );
  const progresoDe = (id: string) => agregados.find((a) => a.id === id)?.progreso ?? null;

  /** Se puede averiguar, o se ofrece lo que falta. */
  function listo(): boolean {
    oferta = faltan.find((id) => progresoDe(id) === null) ?? null;
    return faltan.length === 0;
  }

  $effect(() => {
    voces.seguir();
    const leer = () =>
      agregadosEstado()
        .then((a) => alEntrar.then(() => (agregados = a)))
        .catch(() => undefined);
    void leer();
    const quitar = alCambiarLosAgregados(() => void leer());
    return () => void quitar.then((f) => f());
  });

  // Quiénes pueden cantarla sale de sus créditos; la primera vez se buscan solos.
  $effect(() => {
    const id = pista?.id;
    void verCreditos;
    creditos = null;
    if (id === undefined) return;
    let vigente = true;
    void (async () => {
      let d = await creditosPista(id).catch(() => null);
      if (vigente && d && !d.buscados && (await creditosBuscar(id).catch(() => false)))
        d = await creditosPista(id).catch(() => d);
      await alEntrar;
      if (vigente) creditos = d?.creditos ?? [];
    })();
    return () => (vigente = false);
  });

  async function orden(accion: () => Promise<unknown>) {
    await accion().catch(() => notificar.error(c.error));
    await voces.refrescar();
  }

  async function pedir(grupo: GrupoPistas) {
    try {
      const p = await voces.pedir(grupo);
      const resto = [
        p.yaEstaban > 0 ? c.yaEstaban(p.yaEstaban) : '',
        p.deUnaVoz > 0 ? c.deUnaVoz(p.deUnaVoz) : ''
      ];
      notificar.informacion(c.entraron(p.entraron), resto.filter(Boolean).join(' '));
    } catch {
      notificar.error(c.error);
    }
  }
</script>

<Cajon titulo={c.titulo} subtitulo={c.subtitulo} icono="voces" {oncerrar}>
  {#if faltan.length > 0}
    <section class="tarjeta" aria-labelledby="q-falta">
      <h3 id="q-falta" class="rotulo">{c.falta}</h3>
      {#each faltan as id (id)}
        {@const p = progresoDe(id)}
        <div class="falta">
          <span class="datos">
            <strong>{ta.nombres[id]}</strong>
            <span>{id === 'karaoke' ? c.faltaKaraoke : c.faltaVoces}</span>
          </span>
          {#if p !== null}
            <span class="turno">{ta.descargando(Math.floor(p * 100))}</span>
          {:else}
            <button type="button" class="boton" onclick={() => (oferta = id)}>
              <Icon nombre="descargar" tamano={16} />{ta.instalar(
                Math.round((agregados.find((a) => a.id === id)?.bytes ?? 0) / 1_048_576)
              )}
            </button>
          {/if}
        </div>
      {/each}
    </section>
  {/if}

  <section class="tarjeta" aria-labelledby="q-ahora">
    <h3 id="q-ahora" class="rotulo">{c.ahora}</h3>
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
        </span>
      </div>
      {#if creditos}
        <QuienCanta {pista} {creditos} {listo} oncreditos={() => (verCreditos = true)} />
      {:else}
        <p class="nota" role="status">{t.buscando}</p>
      {/if}
    {:else}
      <p class="nota">{c.nada}</p>
    {/if}
  </section>

  {#if estado}
    <ColaDeLetra
      cola={estado.cola}
      ahora={estado.ahora}
      onpausar={(si) => void orden(() => quienCantaPausar(si))}
      onquitar={(p) => void orden(() => quienCantaCancelar(p))}
      onvaciar={() => void orden(() => quienCantaCancelar(null))}
      onreintentar={() => void orden(quienCantaReintentar)}
    />
  {/if}

  <section class="tarjeta" aria-labelledby="q-lote">
    <h3 id="q-lote" class="rotulo">{c.lote}</h3>
    {#if estado}<p class="cifra">{c.sabidas(estado.sabidas)}</p>{/if}
    <p class="nota">{c.loteAyuda}</p>
    <LoteDeCanciones
      titulo={c.lote}
      confirmar={c.confirmar}
      {listo}
      onpedir={(g) => void pedir(g)}
      ver={estado && estado.sabidas > 0 ? { con: 'voces', oncerrar } : null}
      conKaraoke={estado?.conKaraoke ?? 0}
    />
  </section>
</Cajon>

{#if verCreditos && pista}
  {#await import('./CajonCreditos.svelte') then m}
    <m.default {pista} oncerrar={() => (verCreditos = false)} />
  {/await}
{/if}

{#if oferta}
  {#await import('#lib/ui/agregados/OfertaAgregado.svelte') then m}
    <m.default id={oferta} oncerrar={() => (oferta = null)} />
  {/await}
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

  .pista,
  .falta {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  .falta {
    justify-content: space-between;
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

  .datos span,
  .turno,
  .nota {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .turno {
    flex: none;
    font-variant-numeric: tabular-nums;
  }

  .cifra {
    margin: 0;
    font-size: var(--ns-texto-lg);
    font-weight: 700;
  }

  .boton {
    display: inline-flex;
    flex: none;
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
