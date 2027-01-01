<!--
  @component
  La cuenta de AcoustID, debajo de su interruptor en Privacidad. Se aprueba en el
  navegador, sin copiar claves; la que da AcoustID va al llavero del sistema y
  nunca llega a la interfaz: aquí solo se ve si hay una y si todavía sirve.
-->
<script lang="ts">
  import { conexionAcoustId } from '#lib/core/conexion-acoustid.svelte.ts';
  import { privacidad } from '#lib/core/privacidad.svelte.ts';
  import { textosAparte } from '#lib/i18n/aparte.ts';

  const t = textosAparte.privacidad.acoustId;
  const claves = $derived(privacidad.claves);
  const enlace = $derived(conexionAcoustId.enlace);
  const encendido = $derived(privacidad.politica.general && privacidad.activo('acoustId'));
  const rechazada = $derived(claves?.acoustIdRechazada ?? false);

  let pidiendo = $state(false);

  async function conectar() {
    pidiendo = true;
    await conexionAcoustId.conectar();
    pidiendo = false;
  }
</script>

{#if claves}
  <div class="clave-servicio" role="group" aria-label={t.titulo}>
    <span class="rotulo" aria-live="polite">
      {t.titulo}
      {#if !claves.llavero}<small>{textosAparte.privacidad.sinLlavero}</small>
      {:else if enlace}
        <small>{t.esperando(enlace.codigo)}</small>
        <small>{t.siNoAbre} <span class="direccion">{enlace.url}</span></small>
      {:else if claves.acoustId && rechazada}<small class="aviso">{t.rechazada}</small>
      {:else if claves.acoustId}<small>{t.conectada}</small>
      {:else if !encendido}<small>{t.apagado}</small>
      {:else}<small>{t.sinConectar}</small>{/if}
      {#if conexionAcoustId.sinConectar && !enlace}
        <small class="aviso">{t.noSalio[conexionAcoustId.sinConectar]}</small>
      {/if}
    </span>
    {#if claves.llavero}
      <div class="acciones">
        {#if enlace}
          <button type="button" class="boton" onclick={() => conexionAcoustId.cancelar()}>
            {t.cancelar}
          </button>
        {:else}
          {#if claves.acoustId}
            <button
              type="button"
              class="boton"
              onclick={() => privacidad.olvidarClaveServicio('acoustId')}
            >
              {t.desconectar}
            </button>
          {/if}
          {#if !claves.acoustId || rechazada}
            <button
              type="button"
              class="boton principal"
              disabled={!encendido || pidiendo}
              onclick={conectar}
            >
              {rechazada ? t.reconectar : t.conectar}
            </button>
          {/if}
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .clave-servicio {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-2) var(--ns-espacio-4);
    padding: var(--ns-espacio-2) 0 0 var(--ns-espacio-4);
  }

  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }

  .acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }

  .direccion {
    overflow-wrap: anywhere;
    user-select: all;
  }

  .aviso {
    color: var(--m3c-error);
  }

  .boton {
    display: inline-flex;
    flex: none;
    align-items: center;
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

  .boton:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
