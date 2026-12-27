<!--
  @component
  Cómo suena la música: sonidos listos, el ecualizador con lo que se oye detrás,
  los mandos y la comparación con el original.
-->
<script lang="ts">
  import {
    alCambiarElAutomatico,
    type BandaEq,
    type Cadena,
    estudioCorreccion,
    estudioGuardar,
    estudioMedidores,
    estudioMirar,
    estudioOlvidar,
    type Medidores,
    type TipoBanda
  } from '#lib/core/ipc/estudio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { textoDb, textoHz } from './curva.ts';
  import CurvaEq from './CurvaEq.svelte';
  import EcualizadorSencillo from './EcualizadorSencillo.svelte';
  import { estudio } from './estado.svelte.ts';
  import Mando from './Mando.svelte';
  import MandosCadena from './MandosCadena.svelte';
  import ReglasSonido from './ReglasSonido.svelte';

  const t = textosEstudio;
  /** Ocho lecturas por segundo bastan para ver el espectro moverse. */
  const CADA_LECTURA = 125;

  let medidas = $state<Medidores | null>(null);
  let elegida = $state<number | null>(null);
  let nombrando = $state(false);
  let nombre = $state('');

  const sonido = $derived(estudio.sonido);
  /** Con el ecualizador de diez bandas puesto, la mejora espera. */
  const bloqueado = $derived(estudio.eq?.activo === true);
  const banda = $derived(elegida === null ? undefined : sonido?.cadena.bandas[elegida]);

  // Los medidores solo trabajan con esta vista delante y algo sonando.
  $effect(() => {
    if (!reproductor.sonando) {
      medidas = null;
      return;
    }
    void estudioMirar(true).catch(() => undefined);
    let leyendo = false;
    const reloj = setInterval(() => {
      if (leyendo || document.hidden) return;
      leyendo = true;
      void estudioMedidores()
        .then((m) => (medidas = m))
        .catch(() => undefined)
        .finally(() => (leyendo = false));
    }, CADA_LECTURA);
    return () => {
      clearInterval(reloj);
      void estudioMirar(false).catch(() => undefined);
    };
  });

  const automatico = $derived(estudio.reglas?.automatico?.regla);

  $effect(() => {
    void estudio.recargarReglas();
    const quitar = alCambiarElAutomatico(() => {
      // La regla nueva ya suena: el botón no puede seguir diciendo «Original».
      estudio.comparando = false;
      void estudio.recargarReglas();
    });
    return () => void quitar.then((f) => f());
  });

  // Al salir de la vista se vuelve a oír el sonido puesto.
  $effect(() => () => estudio.comparar(false));

  function elegir(cadena: Cadena, de: { base?: typeof base; guardado?: number }) {
    elegida = null;
    estudio.poner({
      cadena: $state.snapshot(cadena) as Cadena,
      base: de.base ?? null,
      guardado: de.guardado ?? null,
      encendido: true
    });
  }
  const base = $derived(sonido?.base ?? null);

  function cambiarBanda(cambio: Partial<BandaEq>) {
    if (!sonido) return;
    estudio.ajustar({
      bandas: sonido.cadena.bandas.map((b, i) => (i === elegida ? { ...b, ...cambio } : b))
    });
  }

  function anadir() {
    if (!sonido) return;
    const { bandas } = sonido.cadena;
    estudio.ajustar({
      bandas: [...bandas, { tipo: 'campana', hz: 1000, db: 0, q: 1, activa: true }]
    });
    elegida = bandas.length;
  }

  async function corregir() {
    try {
      const c = await estudioCorreccion();
      if (!c) return;
      elegida = null;
      estudio.ajustar({ entradaDb: c.entradaDb, bandas: c.bandas });
      notificar.exito(t.ecualizador.corregido(c.bandas.length));
    } catch {
      notificar.error(t.ecualizador.noCorregido);
    }
  }

  async function guardar(e: SubmitEvent) {
    e.preventDefault();
    const n = nombre.trim();
    if (!sonido || !n) return;
    try {
      const datos = $state.snapshot(sonido.cadena) as Cadena;
      const id = await estudioGuardar(n, { tipo: 'sonido', datos });
      estudio.poner({ cadena: datos, base: null, guardado: id });
      await estudio.recargarGuardados();
      notificar.exito(t.sonido.guardado(n));
      nombrando = false;
      nombre = '';
    } catch {
      notificar.error(t.sonido.error);
    }
  }

  async function olvidar(id: number) {
    try {
      await estudioOlvidar(id);
      if (estudio.datos?.sonido.guardado === id) estudio.poner({ guardado: null });
      await Promise.all([estudio.recargarGuardados(), estudio.recargarReglas()]);
    } catch {
      notificar.error(t.sonido.error);
    }
  }

  const tipos = $derived(
    (Object.keys(t.ecualizador.tipos) as TipoBanda[]).map((valor) => ({
      valor,
      etiqueta: t.ecualizador.tipos[valor]
    }))
  );
</script>

{#if sonido}
  {@const c = sonido.cadena}
  <div class="tarjeta cabecera">
    <label class="interruptor">
      <span class="rotulo"
        >{t.sonido.encender}<small>{bloqueado ? t.sonido.bloqueado : t.sonido.encenderAyuda}</small
        ></span
      >
      <input
        type="checkbox"
        role="switch"
        checked={sonido.encendido}
        disabled={bloqueado}
        onchange={(e) => estudio.poner({ encendido: e.currentTarget.checked })}
      />
    </label>
    {#if !bloqueado}
      <div class="comparar">
        <div class="ab" role="group" aria-label={t.sonido.comparar} title={t.sonido.comparar}>
          {#each [false, true] as original (original)}
            <button
              type="button"
              disabled={!sonido.encendido}
              aria-pressed={estudio.comparando === original}
              onclick={() => estudio.comparar(original)}
            >
              {original ? t.sonido.original : t.sonido.mejorado}
            </button>
          {/each}
        </div>
        <label class="igualar" title={t.sonido.igualarAyuda}>
          <input
            type="checkbox"
            role="switch"
            checked={sonido.igualar}
            onchange={(e) => estudio.poner({ igualar: e.currentTarget.checked })}
          />
          {t.sonido.igualar}
        </label>
      </div>
    {/if}
  </div>

  {#if sonido.encendido && !bloqueado && (estudio.comparando || !reproductor.sonando)}
    <p class="solo" role="status">
      <Icon nombre="informacion" tamano={18} />
      {reproductor.sonando ? t.sonido.comparando : t.sonido.sinMusica}
    </p>
  {/if}

  <EcualizadorSencillo />

  {#if !bloqueado}
    {#if automatico}
      <p class="solo" role="status">
        <Icon nombre="correcto" tamano={18} />
        {automatico.clase === 'genero'
          ? t.reglas.porGenero(t.reglas.genero[automatico.clave as keyof typeof t.reglas.genero])
          : t.reglas.porSalida(automatico.nombre)}
      </p>
    {/if}

    <section aria-labelledby="t-sonidos">
      <h2 id="t-sonidos">{t.sonido.fabrica}</h2>
      <div class="chips">
        {#each estudio.datos?.fabrica ?? [] as f (f.base)}
          <button
            type="button"
            class="chip"
            aria-pressed={base === f.base}
            onclick={() => elegir(f.cadena, { base: f.base })}>{t.bases[f.base]}</button
          >
        {/each}
      </div>
      {#if (estudio.datos?.sonidos.length ?? 0) > 0}
        <h3>{t.sonido.tuyos}</h3>
        <div class="chips">
          {#each estudio.datos?.sonidos ?? [] as g (g.id)}
            <span class="propio">
              <button
                type="button"
                class="chip"
                aria-pressed={sonido.guardado === g.id}
                onclick={() => elegir(g.datos, { guardado: g.id })}>{g.nombre}</button
              >
              <button
                type="button"
                class="icono"
                aria-label={t.sonido.olvidar(g.nombre)}
                title={t.sonido.olvidar(g.nombre)}
                onclick={() => void olvidar(g.id)}
              >
                <Icon nombre="cerrar" tamano={14} />
              </button>
            </span>
          {/each}
        </div>
      {/if}
      {#if nombrando}
        <form onsubmit={guardar}>
          <!-- svelte-ignore a11y_autofocus -->
          <input
            class="campo"
            bind:value={nombre}
            maxlength="60"
            required
            autofocus
            placeholder={t.sonido.nombre}
            aria-label={t.sonido.nombre}
          />
          <button type="submit" class="boton principal">{t.sonido.aceptar}</button>
          <button type="button" class="boton" onclick={() => (nombrando = false)}>
            {t.sonido.cancelar}
          </button>
        </form>
      {:else}
        <button type="button" class="boton" onclick={() => (nombrando = true)}>
          <Icon nombre="favorito" tamano={18} />{t.sonido.guardar}
        </button>
      {/if}
    </section>

    <section class:apagado={!sonido.encendido} aria-labelledby="t-eq">
      <div class="fila">
        <h2 id="t-eq">{t.ecualizador.titulo}</h2>
        <span class="medidas" aria-label={t.medidores.titulo}>
          <span
            >{t.medidores.sonoridad}
            <b>{t.medidores.lufs(medidas?.lufs?.toFixed(1) ?? '–')}</b></span
          >
          <span
            >{t.medidores.pico}
            <b
              >{t.medidores.db(
                medidas && medidas.picoDb > -90 ? medidas.picoDb.toFixed(1) : '–'
              )}</b
            ></span
          >
        </span>
      </div>
      <CurvaEq
        cadena={c}
        espectro={medidas?.espectro ?? []}
        {elegida}
        onelegir={(i) => (elegida = i)}
        onbandas={(bandas) => estudio.ajustar({ bandas })}
      />
      {#if banda}
        <div class="tarjeta banda">
          <MenuSelector
            compacto
            controlado
            ariaLabel={t.ecualizador.tipo}
            opciones={tipos}
            valor={banda.tipo}
            onchange={(tipo) => cambiarBanda({ tipo })}
          />
          <Mando
            nombre={t.ecualizador.frecuencia}
            valor={Math.log10(banda.hz)}
            min={Math.log10(20)}
            max={Math.log10(20_000)}
            paso={0.001}
            inicial={3}
            texto={(v) => textoHz(10 ** v)}
            onmover={(v) => cambiarBanda({ hz: 10 ** v })}
          />
          <Mando
            nombre={t.ecualizador.ganancia}
            valor={banda.db}
            min={-24}
            max={24}
            paso={0.1}
            texto={textoDb}
            deshabilitado={['pasoAlto', 'pasoBajo', 'ranura'].includes(banda.tipo)}
            onmover={(db) => cambiarBanda({ db })}
          />
          <Mando
            nombre={t.ecualizador.ancho}
            valor={Math.log2(banda.q)}
            min={Math.log2(0.1)}
            max={Math.log2(18)}
            paso={0.01}
            texto={(v) => (2 ** v).toFixed(2)}
            onmover={(v) => cambiarBanda({ q: 2 ** v })}
          />
          <button
            type="button"
            class="icono"
            aria-label={t.ecualizador.quitar}
            title={t.ecualizador.quitar}
            onclick={() => {
              estudio.ajustar({ bandas: c.bandas.filter((_, i) => i !== elegida) });
              elegida = null;
            }}
          >
            <Icon nombre="borrar" tamano={18} />
          </button>
        </div>
      {:else}
        <p class="ayuda">{t.ecualizador.ayuda}</p>
      {/if}
      <div class="chips">
        <button type="button" class="boton" disabled={c.bandas.length >= 32} onclick={anadir}>
          <Icon nombre="mas" tamano={18} />{t.ecualizador.anadir}
        </button>
        <button
          type="button"
          class="boton"
          title={t.ecualizador.corregirAyuda}
          onclick={() => void corregir()}
        >
          <Icon nombre="carpeta" tamano={18} />{t.ecualizador.corregir}
        </button>
        <button
          type="button"
          class="boton"
          disabled={c.bandas.length === 0 && c.entradaDb === 0}
          onclick={() => {
            elegida = null;
            estudio.ajustar({ bandas: [], entradaDb: 0 });
          }}
        >
          {t.ecualizador.vaciar}
        </button>
      </div>
    </section>

    <MandosCadena
      cadena={c}
      apagada={!sonido.encendido}
      onajustar={(cambio) => estudio.ajustar(cambio)}
    />

    <ReglasSonido />
  {/if}
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  h2,
  h3,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  h3 {
    font-size: var(--ns-texto-md);
  }

  .solo {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .tarjeta {
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .cabecera,
  .fila,
  .comparar,
  .interruptor,
  .igualar {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
  }

  .cabecera,
  .fila {
    flex-wrap: wrap;
    justify-content: space-between;
  }

  .interruptor {
    flex: 1 1 20rem;
    flex-direction: row-reverse;
    justify-content: flex-end;
    cursor: pointer;
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    font-weight: 600;
  }

  small,
  .ayuda,
  .medidas {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
  }

  .ab {
    display: flex;
    gap: 2px;
    padding: 2px;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
  }

  .ab button {
    height: 2rem;
    padding: 0 var(--ns-espacio-4);
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .ab button[aria-pressed='true'] {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .ab button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .igualar {
    font-size: var(--ns-texto-sm);
    cursor: pointer;
  }

  .medidas {
    display: flex;
    gap: var(--ns-espacio-4);
    font-variant-numeric: tabular-nums;
  }

  .medidas b {
    display: inline-block;
    min-width: 5.5rem;
    color: var(--m3c-on-surface);
  }

  .chips,
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .propio {
    display: inline-flex;
    align-items: center;
  }

  .chip,
  .boton {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--ns-espacio-2);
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

  .chip:hover,
  .boton:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .chip[aria-pressed='true'],
  .boton.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  /* Relleno también al pasar por encima: si no, el texto deja de leerse. */
  .boton.principal:hover:not(:disabled) {
    background: var(--m3c-primary);
    filter: brightness(1.06);
  }

  .boton:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .icono {
    display: inline-grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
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

  .campo {
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .banda {
    display: grid;
    grid-template-columns: auto repeat(3, minmax(0, 1fr)) auto;
    align-items: center;
    gap: var(--ns-espacio-4);
  }

  .apagado {
    opacity: 0.6;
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

  input[role='switch']:disabled {
    opacity: 0.4;
    cursor: default;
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

  @container carcasa (max-width: 60rem) {
    .banda {
      grid-template-columns: 1fr auto;
    }

    .banda :global(.mando) {
      grid-column: 1 / -1;
    }
  }
</style>
