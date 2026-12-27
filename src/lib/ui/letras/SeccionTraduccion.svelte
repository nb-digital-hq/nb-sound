<!--
  @component
  Ajustes > Agregados > Traducción de letras: qué traductor se usa y los que se
  pueden instalar, con el mismo aspecto que los agregados. El básico se descarga
  solo; los otros dos se piden aquí y, al terminar, pasan a ser el elegido.
-->
<script lang="ts">
  import { type EstadoAgregado, NsError } from '#lib/core/ipc/index.ts';
  import {
    agregadoInstalar,
    agregadosEstado,
    alCambiarLosAgregados
  } from '#lib/core/ipc/aparte.ts';
  import {
    alCambiarLaTraduccion,
    type MotoresTraduccion,
    type MotorTraduccion,
    traduccionElegirDestino,
    traduccionElegirMotor,
    traduccionMotores
  } from '#lib/core/ipc/letras.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';
  import { idioma } from '#lib/i18n/idioma.svelte.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { AGREGADO_DE, MOTORES } from './traductores.ts';

  const t = textosLetras.traductor;
  const ta = textosAparte.agregados;

  let motores = $state<MotoresTraduccion | null>(null);
  let agregados = $state<EstadoAgregado[]>([]);
  let fallo = $state<string | null>(null);

  async function refrescar() {
    motores = await traduccionMotores().catch(() => null);
    agregados = await agregadosEstado().catch(() => []);
  }

  $effect(() => {
    void refrescar();
    const q1 = alCambiarLosAgregados(() => void refrescar());
    const q2 = alCambiarLaTraduccion((p) => {
      if (p === 0) void refrescar();
    });
    return () => {
      void q1.then((f) => f());
      void q2.then((f) => f());
    };
  });

  const estadoDe = (m: MotorTraduccion) => agregados.find((a) => a.id === AGREGADO_DE[m]);
  const instalados = $derived(motores?.instalados ?? []);
  const opciones = $derived(instalados.map((m) => ({ valor: m, etiqueta: t.motores[m] })));
  const nombre = (l: string) => textosLetras.idiomas[l] ?? l;
  /** El primero, vacío, sigue al idioma de la aplicación. */
  const destinos = $derived([
    { valor: '', etiqueta: t.auto(nombre(idioma())) },
    ...(motores?.destinos ?? []).map((l) => ({ valor: l, etiqueta: nombre(l) }))
  ]);
  const megas = (bytes: number) => Math.round(bytes / 1_048_576);

  async function instalar(m: MotorTraduccion) {
    fallo = null;
    try {
      await agregadoInstalar(AGREGADO_DE[m]);
    } catch (error) {
      const codigo = error instanceof NsError ? error.code : '';
      fallo = ta.errores[codigo] ?? ta.error;
    }
  }

  async function elegir(m: MotorTraduccion) {
    await traduccionElegirMotor(m).catch(() => undefined);
    await refrescar();
  }

  async function elegirDestino(l: string) {
    await traduccionElegirDestino(l || null).catch(() => undefined);
    await refrescar();
  }
</script>

<section id="traduccion" aria-labelledby="t-traduccion">
  <h2 id="t-traduccion">{t.titulo}</h2>
  <p>{t.ayuda}</p>

  {#if instalados.length > 0 && motores?.activo}
    <div class="ajuste">
      <span class="rotulo">{t.motor}</span>
      <MenuSelector
        {opciones}
        valor={motores.activo}
        ariaLabel={t.motor}
        controlado
        onchange={(m) => void elegir(m)}
      />
    </div>
  {/if}

  {#if motores}
    <div class="ajuste">
      <span class="datos"><strong>{t.destino}</strong><span>{t.destinoAyuda}</span></span>
      <MenuSelector
        opciones={destinos}
        valor={motores.destinoAuto ? '' : motores.destino}
        ariaLabel={t.destino}
        controlado
        onchange={(l) => void elegirDestino(l)}
      />
    </div>
  {/if}

  <ul class="tarjetas">
    {#each MOTORES as m (m)}
      {@const a = estadoDe(m)}
      <li class="tarjeta">
        <div class="datos">
          <strong>{t.motores[m]}</strong>
          <span>{t.descripciones[m]}</span>
          {#if m === 'amplio' && !instalados.includes('basico')}
            <span>{t.necesitaBasico}</span>
          {/if}
          {#if a?.error}
            <span class="error" role="alert">{ta.errores[a.error] ?? ta.error}</span>
          {/if}
        </div>
        <div class="accion">
          {#if a?.progreso != null}
            <progress max="1" value={a.progreso} aria-label={t.motores[m]}></progress>
            <small>{t.descargando(Math.floor(a.progreso * 100))}</small>
          {:else if a?.instalado}
            <small class="hecho">{t.instalado}</small>
          {:else if a}
            <button type="button" class="boton principal" onclick={() => void instalar(m)}>
              {t.instalar(megas(a.bytes))}
            </button>
          {/if}
        </div>
      </li>
    {/each}
  </ul>
  {#if fallo}<p role="alert" class="error">{fallo}</p>{/if}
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
    scroll-margin-top: var(--ns-espacio-4);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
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
    gap: var(--ns-espacio-3);
  }

  .rotulo {
    font-weight: 600;
  }

  .error {
    color: var(--m3c-error);
  }

  .tarjetas {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tarjeta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-3) var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .datos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    min-width: 0;
    font-size: var(--ns-texto-sm);
  }

  .datos span {
    color: var(--m3c-on-surface-variant);
  }

  .accion {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .accion small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .accion small.hecho {
    color: var(--m3c-primary);
    font-weight: 600;
  }

  progress {
    width: 8rem;
    accent-color: var(--m3c-primary);
  }

  .boton {
    height: 2.5rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .boton.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
</style>
