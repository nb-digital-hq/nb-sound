<!--
  @component
  Los ajustes de una emisora: nombre, locutor (cuántos, cuánto hablan, su
  personalidad, si pueden hablar sobre la música y sus voces) y el color
  acústico. Cada apartado es un selector de lista, como el resto de Ajustes. Las
  automáticas llegan ya configuradas según su música; lo que se cambie aquí se
  respeta al reagrupar. La programación por horario y la estática son internas.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { ColorAcustico, FrecuenciaLocutor, Personalidad } from '#lib/bindings/index.ts';
  import { type Emisora, radioAjustar, type VozDisponible } from '#lib/core/ipc/radio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Cajon from '#lib/ui/Cajon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  interface Props {
    emisora: Emisora;
    voces: VozDisponible[];
    oncerrar: () => void;
    onguardada: (e: Emisora) => void;
  }

  const { emisora: inicial, voces, oncerrar, onguardada }: Props = $props();
  // El cajón se abre para una emisora y se cierra al guardar: el formulario parte
  // de sus valores de entonces.
  const emisora = untrack(() => inicial);
  const t = textosRadio;
  const ta = t.ajustesEmisora;

  const PERSONALIDADES: Personalidad[] = [
    'cercana',
    'energica',
    'nocturna',
    'divertida',
    'elegante'
  ];
  const FRECUENCIAS: FrecuenciaLocutor[] = ['poca', 'normal', 'mucha'];
  const COLORES: ColorAcustico[] = ['ninguno', 'calida', 'broadcast', 'vinilo'];

  /** La clave de carpeta del agregado, que es lo que guarda la emisora. */
  const clave = (v: VozDisponible) =>
    `voz${v.id.slice(3).replace(/([A-Z]|\d+)/g, '-$1')}`.toLowerCase();

  let nombre = $state(emisora.nombre);
  let personalidad = $state<Personalidad>(emisora.personalidad);
  // «Sin locutor» es una sola cosa en la interfaz, aunque el núcleo lo guarde de
  // dos maneras (cero locutores o frecuencia apagada).
  let locutores = $state(emisora.frecuenciaLocutor === 'apagado' ? 0 : emisora.locutores);
  let frecuencia = $state<FrecuenciaLocutor>(
    emisora.frecuenciaLocutor === 'apagado' ? 'normal' : emisora.frecuenciaLocutor
  );
  let hablarEncima = $state(emisora.hablarEncima);
  let color = $state<ColorAcustico>(emisora.colorAcustico);
  /** Una voz por locutor; '' es «automática». */
  let elegidas = $state<string[]>([0, 1, 2].map((i) => emisora.voces[i] ?? emisora.voces[0] ?? ''));
  let guardando = $state(false);

  const instaladas = $derived(voces.filter((v) => v.instalada));
  const principal = $derived(voces.find((v) => v.principal && v.instalada) ?? null);
  const nombreVoz = (v: VozDisponible) =>
    `${v.nombre} · ${t.locutores.regiones[v.region as keyof typeof t.locutores.regiones] ?? v.region}`;

  const opcionesVoz = (i: number) => [
    {
      valor: '',
      etiqueta: i === 0 && principal ? ta.vozPrincipal(principal.nombre) : ta.vozAutomatica
    },
    ...instaladas.map((v) => ({ valor: clave(v), etiqueta: nombreVoz(v) }))
  ];

  /** Las voces que se guardan: si se eligió alguna, las automáticas toman la principal. */
  function vocesAGuardar(): string[] {
    const n = Math.max(locutores, 1);
    const v = elegidas.slice(0, n);
    if (v.every((x) => x === '')) return [];
    const relleno = principal ? clave(principal) : (v.find((x) => x !== '') ?? '');
    return v.map((x) => x || relleno);
  }

  async function guardar(ev: SubmitEvent) {
    ev.preventDefault();
    guardando = true;
    try {
      const e = await radioAjustar(emisora.id, {
        // Solo si se cambió: así las automáticas siguen nombrándose en el
        // idioma de la aplicación.
        nombre: nombre.trim() && nombre.trim() !== emisora.nombre ? nombre.trim() : null,
        personalidad,
        locutores,
        frecuenciaLocutor: locutores === 0 ? 'apagado' : frecuencia,
        hablarEncima,
        colorAcustico: color,
        voces: locutores === 0 ? emisora.voces : vocesAGuardar(),
        porHorario: emisora.porHorario
      });
      onguardada(e);
    } catch {
      notificar.error(ta.error);
    } finally {
      guardando = false;
    }
  }
</script>

<Cajon titulo={ta.titulo} subtitulo={emisora.nombre} icono="radio" {oncerrar}>
  <form class="formulario" onsubmit={guardar}>
    <label class="campo">
      <span class="rotulo">{ta.nombre}</span>
      <input bind:value={nombre} maxlength="60" />
    </label>

    {#if emisora.automatica}
      <p class="ayuda">{ta.perfilAyuda}</p>
    {/if}

    <div class="ajuste">
      <span class="rotulo">{ta.locutores}</span>
      <MenuSelector
        opciones={[0, 1, 2, 3].map((n) => ({ valor: n, etiqueta: ta.locutoresN(n) }))}
        valor={locutores}
        ariaLabel={ta.locutores}
        onchange={(n) => (locutores = n)}
      />
    </div>

    {#if locutores > 0}
      <div class="ajuste">
        <span class="rotulo">{ta.frecuencia}</span>
        <MenuSelector
          opciones={FRECUENCIAS.map((f) => ({ valor: f, etiqueta: t.frecuencias[f] }))}
          valor={frecuencia}
          ariaLabel={ta.frecuencia}
          onchange={(f) => (frecuencia = f)}
        />
      </div>

      <div class="ajuste">
        <span class="rotulo">{ta.personalidad}</span>
        <MenuSelector
          opciones={PERSONALIDADES.map((p) => ({ valor: p, etiqueta: t.personalidades[p] }))}
          valor={personalidad}
          ariaLabel={ta.personalidad}
          onchange={(p) => (personalidad = p)}
        />
      </div>

      <div class="ajuste">
        <span class="rotulo">{ta.hablarEncima}<small>{ta.hablarEncimaAyuda}</small></span>
        <MenuSelector
          opciones={[
            { valor: 'si', etiqueta: ta.hablarEncimaOpciones.si },
            { valor: 'no', etiqueta: ta.hablarEncimaOpciones.no }
          ]}
          valor={hablarEncima ? 'si' : 'no'}
          ariaLabel={ta.hablarEncima}
          onchange={(v) => (hablarEncima = v === 'si')}
        />
      </div>

      {#if instaladas.length === 0}
        <p class="ayuda">{t.locutores.sinVoces}</p>
      {:else}
        {#each Array.from({ length: locutores }, (_, i) => i) as i (i)}
          <div class="ajuste">
            <span class="rotulo">{locutores === 1 ? ta.voces : ta.vozN(i + 1)}</span>
            <MenuSelector
              opciones={opcionesVoz(i)}
              valor={elegidas[i] ?? ''}
              ariaLabel={locutores === 1 ? ta.voces : ta.vozN(i + 1)}
              onchange={(v) => (elegidas[i] = v)}
            />
          </div>
        {/each}
      {/if}
    {/if}

    <div class="ajuste">
      <span class="rotulo">{ta.color}<small>{ta.colorAyuda}</small></span>
      <MenuSelector
        opciones={COLORES.map((c) => ({ valor: c, etiqueta: t.colores[c] }))}
        valor={color}
        ariaLabel={ta.color}
        onchange={(c) => (color = c)}
      />
    </div>

    <div class="acciones">
      <button type="button" class="boton tonal" onclick={oncerrar}>{ta.cancelar}</button>
      <button type="submit" class="boton" disabled={guardando}>{ta.guardar}</button>
    </div>
  </form>
</Cajon>

<style>
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
  }

  .campo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
  }

  .campo input {
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-lowest);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .campo input:focus-visible {
    outline: 2px solid var(--m3c-primary);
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
    min-width: 0;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .rotulo small {
    color: var(--m3c-on-surface-variant);
    font-weight: 400;
  }

  .ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .acciones {
    display: flex;
    justify-content: flex-end;
    gap: var(--ns-espacio-2);
    padding-top: var(--ns-espacio-2);
  }

  .boton {
    border: none;
    border-radius: var(--ns-radio-pleno);
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .boton.tonal {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .boton:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
