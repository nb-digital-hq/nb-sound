<!--
  @component
  Ajustes › Voces (ADR-022): las voces del locutor como tarjetas, cada una con
  su nombre, si es de mujer o de hombre y su acento. Escuchar dice una frase de
  prueba y anima la tarjeta mientras habla; solo suena una a la vez. La voz
  principal lee las dedicatorias y los avisos y habla en las emisoras que no
  eligen otra. Las del idioma de la aplicación se descargan solas.
-->
<script lang="ts">
  import { type EstadoAgregado, type IdAgregado, NsError } from '#lib/core/ipc/index.ts';
  import { agregadosEstado, alCambiarLosAgregados } from '#lib/core/ipc/aparte.ts';
  import {
    locutorFijarPrincipal,
    locutorInstalar,
    locutorPreparar,
    locutorProbar,
    locutorQuitar,
    locutorVoces,
    type VozDisponible
  } from '#lib/core/ipc/radio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { privacidad } from '#lib/core/privacidad.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';
  import { idioma } from '#lib/i18n/idioma.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import BotonPrivacidad from '#lib/ui/privacidad/BotonPrivacidad.svelte';

  const t = textosRadio.locutores;

  let voces = $state<VozDisponible[]>([]);
  let agregados = $state<EstadoAgregado[]>([]);
  /** La voz que está hablando (hasta que acaba su frase de prueba). */
  let hablando = $state<IdAgregado | null>(null);
  let preparando = $state<IdAgregado | null>(null);
  /** Las vueltas de la animación de la tarjeta que habla (una cada 0,9 s). */
  let vueltas = $state(1);
  let temporizador: ReturnType<typeof setTimeout> | undefined;

  async function cargar() {
    [voces, agregados] = await Promise.all([
      locutorVoces().catch(() => voces),
      agregadosEstado().catch(() => agregados)
    ]);
  }

  $effect(() => {
    void cargar();
    void privacidad.refrescar().catch(() => undefined);
    // Al abrir la sección, lo que falte del idioma empieza a bajar (si hay permiso).
    void locutorPreparar().catch(() => undefined);
    const quitar = alCambiarLosAgregados(() => void cargar());
    return () => {
      clearTimeout(temporizador);
      void quitar.then((q) => q());
    };
  });

  const conRed = $derived(privacidad.politica.general && privacidad.activo('agregados'));
  const propio = $derived(idioma());
  const delIdioma = $derived(voces.filter((v) => v.idioma === propio));
  const otros = $derived(
    (['es', 'en', 'pt'] as const)
      .filter((i) => i !== propio)
      .map((i) => ({ idioma: i, voces: voces.filter((v) => v.idioma === i) }))
  );
  const instaladas = $derived(voces.filter((v) => v.instalada));
  const principal = $derived(voces.find((v) => v.principal) ?? null);

  const progreso = (id: IdAgregado) => agregados.find((a) => a.id === id)?.progreso ?? null;
  const region = (v: VozDisponible) => t.regiones[v.region as keyof typeof t.regiones] ?? v.region;
  const ficha = (v: VozDisponible) => t.ficha(t.generos[v.genero], region(v));

  async function escuchar(v: VozDisponible) {
    if (hablando || preparando) return;
    preparando = v.id;
    try {
      const ms = await locutorProbar(v.id);
      vueltas = Math.max(1, Math.ceil(ms / 900));
      hablando = v.id;
      clearTimeout(temporizador);
      temporizador = setTimeout(() => (hablando = null), ms + 200);
    } catch {
      notificar.error(t.error);
    } finally {
      preparando = null;
    }
  }

  async function descargar(v: VozDisponible) {
    try {
      await locutorInstalar(v.id);
    } catch (e) {
      notificar.error(e instanceof NsError && e.code === 'NETWORK_DISABLED' ? t.permiso : t.error);
    }
    await cargar();
  }

  async function quitar(v: VozDisponible) {
    await locutorQuitar(v.id).catch(() => notificar.error(t.error));
    await cargar();
  }

  async function hacerPrincipal(id: IdAgregado) {
    await locutorFijarPrincipal(id).catch(() => notificar.error(t.error));
    await cargar();
  }
</script>

<section id="voces" aria-labelledby="t-voces">
  <h2 id="t-voces">{textos.ajustes.voces}</h2>
  <p class="ayuda">{t.ayudaAjustes}</p>
  {#if conRed}
    <p class="ayuda">{t.autodescarga}</p>
  {:else}
    <div class="aviso">
      <p class="ayuda">{t.permiso}</p>
      <BotonPrivacidad ajuste="agregados" />
    </div>
  {/if}

  <div class="ajuste">
    <span class="rotulo">{t.principal}<small>{t.principalAyuda}</small></span>
    {#if instaladas.length > 0 && principal}
      <MenuSelector
        opciones={instaladas.map((v) => ({ valor: v.id, etiqueta: `${v.nombre} · ${region(v)}` }))}
        valor={principal.id}
        ariaLabel={t.principal}
        onchange={(id) => void hacerPrincipal(id)}
      />
    {:else}
      <span class="ayuda">{t.sinVoces}</span>
    {/if}
  </div>

  {#snippet tarjeta(v: VozDisponible)}
    {@const p = progreso(v.id)}
    {@const suena = hablando === v.id}
    <li class="voz" class:principal={v.principal} class:suena class:instalada={v.instalada}>
      <div class="avatar" class:mujer={v.genero === 'mujer'} aria-hidden="true">
        {#if suena}
          <span class="ondas" style:--vueltas={vueltas}><i></i><i></i><i></i><i></i></span>
        {:else}
          {v.nombre.slice(0, 1)}
        {/if}
      </div>
      <div class="datos">
        <strong>{v.nombre}</strong>
        <span>{suena ? t.hablando : ficha(v)}</span>
      </div>
      {#if v.principal}
        <span class="chip">{t.principal}</span>
      {/if}
      <div class="acciones">
        {#if v.instalada}
          <button
            type="button"
            class="boton"
            disabled={hablando !== null || preparando !== null}
            aria-busy={preparando === v.id}
            onclick={() => void escuchar(v)}
          >
            <Icon nombre="reproducir" tamano={16} />{t.probar}
          </button>
          {#if !v.principal}
            <button
              type="button"
              class="icono"
              title={t.usarPrincipal}
              aria-label={`${t.usarPrincipal}: ${v.nombre}`}
              onclick={() => void hacerPrincipal(v.id)}
              ><Icon nombre="favorito" tamano={18} /></button
            >
          {/if}
          <button
            type="button"
            class="icono"
            title={t.quitar}
            aria-label={`${t.quitar}: ${v.nombre}`}
            disabled={suena}
            onclick={() => void quitar(v)}><Icon nombre="borrar" tamano={18} /></button
          >
        {:else if p !== null}
          <div
            class="progreso"
            role="progressbar"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={Math.round(p * 100)}
            aria-label={t.descargando(Math.round(p * 100))}
          >
            <span style:width={`${Math.round(p * 100)}%`}></span>
          </div>
          <small class="pct">{t.descargando(Math.round(p * 100))}</small>
        {:else}
          <button type="button" class="boton tonal" onclick={() => void descargar(v)}>
            <Icon nombre="descargar" tamano={16} />{t.instalar}
          </button>
        {/if}
      </div>
    </li>
  {/snippet}

  <h3>{t.delIdioma} · {t.idiomas[propio]}</h3>
  <ul class="rejilla">
    {#each delIdioma as v (v.id)}{@render tarjeta(v)}{/each}
  </ul>

  <h3>{t.otros}</h3>
  {#each otros as grupo (grupo.idioma)}
    <h4>{t.idiomas[grupo.idioma]}</h4>
    <ul class="rejilla">
      {#each grupo.voces as v (v.id)}{@render tarjeta(v)}{/each}
    </ul>
  {/each}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    container-type: inline-size;
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  h3 {
    margin: var(--ns-espacio-3) 0 0;
    font-size: var(--ns-texto-md);
  }

  h4 {
    margin: var(--ns-espacio-1) 0 0;
    font-size: var(--ns-texto-sm);
    color: var(--m3c-on-surface-variant);
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .aviso {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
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
    font-weight: 400;
  }

  .rejilla {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--ns-espacio-3);
  }

  .voz {
    position: relative;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-areas:
      'avatar datos'
      'acciones acciones';
    align-items: center;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    transition:
      border-color var(--ns-duracion-corta) var(--ns-curva),
      background-color var(--ns-duracion-corta) var(--ns-curva),
      box-shadow var(--ns-duracion-media) var(--ns-curva);
  }

  .voz.principal {
    border-color: var(--m3c-primary);
  }

  .voz.suena {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--m3c-primary) 30%, transparent);
  }

  .avatar {
    grid-area: avatar;
    display: grid;
    place-items: center;
    width: 3rem;
    height: 3rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-size: var(--ns-texto-lg);
    font-weight: 800;
  }

  .avatar.mujer {
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
  }

  .voz:not(.instalada) .avatar {
    opacity: 0.6;
  }

  .ondas {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    height: 1.25rem;
  }

  .ondas i {
    display: block;
    width: 3px;
    height: 100%;
    border-radius: 2px;
    background: currentColor;
    transform-origin: center;
    /* Tantas vueltas como dura la frase: la animación acaba con la voz. */
    animation: onda 0.9s ease-in-out var(--vueltas, 1);
  }

  .ondas i:nth-child(2) {
    animation-delay: -0.3s;
  }

  .ondas i:nth-child(3) {
    animation-delay: -0.6s;
  }

  .ondas i:nth-child(4) {
    animation-delay: -0.15s;
  }

  @keyframes onda {
    0%,
    100% {
      transform: scaleY(0.3);
    }
    50% {
      transform: scaleY(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ondas i {
      animation: none;
      transform: scaleY(0.7);
    }
  }

  .datos {
    grid-area: datos;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong {
    font-size: var(--ns-texto-md);
  }

  .datos span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .voz.suena .datos span {
    color: inherit;
  }

  /* En la fila de acciones, a la derecha: arriba recortaba el país. */
  .chip {
    grid-area: acciones;
    justify-self: end;
    padding: 2px var(--ns-espacio-2);
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
  }

  .acciones {
    grid-area: acciones;
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    min-height: 2.5rem;
  }

  .boton {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .boton.tonal {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .boton:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .boton:focus-visible,
  .icono:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .icono {
    display: inline-grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .icono:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .acciones .icono:first-of-type {
    margin-left: auto;
  }

  .progreso {
    flex: 1;
    height: 6px;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .progreso span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
    transition: width var(--ns-duracion-corta) linear;
  }

  .pct {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
    white-space: nowrap;
  }
</style>
