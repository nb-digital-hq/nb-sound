<!--
  @component
  Quién canta cada línea: se averigua por el sonido, o lo marca la persona. Tocar
  una línea la hace sonar; tocar un nombre pone o quita a esa persona.
-->
<script lang="ts">
  import type { LineaTemporizada } from '#lib/bindings/index.ts';
  import {
    type Credito,
    type QuienCanta,
    quienCanta,
    quienCantaCorregir
  } from '#lib/core/ipc/creditos.ts';
  import type { PistaResumen } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosCreditos } from '#lib/i18n/creditos.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { colorDeVoz, type LineaCantada, lineasDe, partesDe } from './lineas.ts';
  import { voces } from './voces.svelte.ts';

  interface Props {
    pista: PistaResumen;
    creditos: readonly Credito[];
    /** Dice si se puede averiguar; sin lo que hace falta, quien llama lo ofrece. */
    listo: () => boolean;
    /** Corregir quiénes cantan. */
    oncreditos: () => void;
  }

  let { pista, creditos, listo, oncreditos }: Props = $props();
  const t = textosCreditos;
  const MAX_PERSONAS = 12;
  /** Por qué se sabe. */
  const DE_DONDE = $derived({
    creditos: t.una,
    voz: t.supuesto,
    letra: t.deLaLetra,
    usuario: t.tuyo
  });

  let sabido = $state<QuienCanta | null>(null);
  let letra = $state<LineaTemporizada[]>([]);
  let lineas = $state<LineaCantada[]>([]);
  /** Sigue ahí al volver a abrir el cajón a media canción. */
  const avance = $derived(voces.avanceDe(pista.id));
  const enMarcha = $derived(avance !== undefined);

  /** Quienes pueden cantar: las voces y quienes firman. */
  const cantantes = $derived([
    ...new Set(
      creditos.filter((c) => c.papel === 'voz' || c.papel === 'interprete').map((c) => c.nombre)
    )
  ]);
  const nombreDe = (i: number) => sabido?.personas[i] || t.voz(i + 1);

  function poner(q: QuienCanta | null) {
    sabido = q;
    lineas = lineasDe(letra, q?.partes ?? []);
  }

  $effect(() => voces.mirar(pista.id));

  // Al abrir y al terminar de averiguarse, también si empezó en otra apertura.
  $effect(() => {
    const id = pista.id;
    void voces.cambios.get(id);
    if (enMarcha) return;
    let vigente = true;
    void Promise.all([
      import('#lib/core/ipc/letras.ts').then((m) => m.letraPreparada(id)).catch(() => null),
      quienCanta(id).catch(() => null)
    ]).then(([l, q]) => {
      if (!vigente) return;
      letra = l?.lineas ?? [];
      poner(q);
    });
    return () => (vigente = false);
  });

  async function averiguar() {
    if (!listo()) return;
    try {
      await voces.pedir({ tipo: 'pista', id: pista.id }, pista.titulo);
    } catch {
      notificar.error(t.falloVoces, pista.titulo);
    }
  }

  async function guardar(personas: string[]) {
    try {
      await quienCantaCorregir(pista.id, personas, partesDe(lineas));
      const q = await quienCanta(pista.id);
      // Las líneas sin nadie también se conservan a la vista.
      sabido = q;
    } catch {
      notificar.error(t.errorGuardar);
    }
  }

  function aMano() {
    const personas = cantantes.slice(0, MAX_PERSONAS);
    sabido = { personas, partes: [], origen: 'usuario', confianza: 1 };
    lineas = lineasDe(letra, []);
  }

  function opcionesDe(nombre: string, i: number) {
    const nombres = new Set([...(sabido?.personas ?? []).filter(Boolean), ...cantantes]);
    const suyas = [...nombres].map((c) => ({ valor: c, etiqueta: c }));
    return nombre ? suyas : [{ valor: '', etiqueta: t.voz(i + 1) }, ...suyas];
  }

  /** Cambiar el nombre de una voz; si otra lo tenía, se intercambian. */
  function llamar(i: number, nombre: string) {
    if (!sabido || !nombre) return;
    const personas = [...sabido.personas];
    const otra = personas.indexOf(nombre);
    if (otra >= 0) personas[otra] = personas[i] ?? '';
    personas[i] = nombre;
    void guardar(personas);
  }

  function alternar(l: LineaCantada, i: number) {
    if (!sabido) return;
    l.quienes = l.quienes.includes(i) ? l.quienes.filter((x) => x !== i) : [...l.quienes, i];
    void guardar([...sabido.personas]);
  }

  async function escuchar(l: LineaCantada) {
    try {
      if (reproductor.pista?.id !== pista.id) await reproductor.reproducirPistas([pista.id]);
      await reproductor.buscar(l.desdeMs / 1000);
    } catch {
      notificar.error(t.sinMusica);
    }
  }

  async function olvidar() {
    await quienCantaCorregir(pista.id, [], []).catch(() => notificar.error(t.errorGuardar));
    // Si solo canta una persona, sigue sabiéndose.
    poner(await quienCanta(pista.id).catch(() => null));
  }
</script>

<div class="quien">
  {#if avance !== undefined}
    <p role="status">{avance === null ? t.enCola : t.separando(Math.round(avance * 100))}</p>
    <progress max="1" value={avance ?? 0}></progress>
    <p>{t.sigueSolo}</p>
  {:else if !sabido}
    {#if cantantes.length < 2}
      <p>{t.nadie}</p>
      <div class="fila">
        <button type="button" class="boton" onclick={oncreditos}>{t.titulo}</button>
      </div>
    {:else}
      <div class="fila">
        <button type="button" class="boton principal" onclick={() => void averiguar()}>
          {t.averiguar}
        </button>
        {#if letra.length > 0}
          <button type="button" class="boton" onclick={aMano}>{t.marcar}</button>
        {/if}
      </div>
    {/if}
  {:else}
    <p>
      {DE_DONDE[sabido.origen]}
      {sabido.origen === 'creditos' ? '' : t.quienAyuda}
    </p>
    <div class="personas">
      {#each sabido.personas as nombre, i (i)}
        <div class="persona" style:--voz={colorDeVoz(i)}>
          <span class="punto" aria-hidden="true"></span>
          <MenuSelector
            opciones={opcionesDe(nombre, i)}
            valor={nombre}
            controlado
            ariaLabel={`${t.de(t.voz(i + 1))}: ${nombreDe(i)}`}
            onchange={(n) => llamar(i, n)}
          />
        </div>
      {/each}
    </div>
    <ol aria-label={t.lineas}>
      {#each lineas as l (l.desdeMs)}
        {@const texto = l.texto || formatoTiempo(l.desdeMs / 1000)}
        <li>
          <button type="button" class="linea" onclick={() => void escuchar(l)}>
            <time>{formatoTiempo(l.desdeMs / 1000)}</time>
            <span>{l.texto || t.sinLetra}</span>
          </button>
          <span class="chips">
            {#each sabido.personas as _, i (i)}
              <button
                type="button"
                class="chip"
                style:--voz={colorDeVoz(i)}
                aria-pressed={l.quienes.includes(i)}
                aria-label={t.canta(nombreDe(i), texto)}
                title={nombreDe(i)}
                onclick={() => alternar(l, i)}>{nombreDe(i).slice(0, 1).toUpperCase()}</button
              >
            {/each}
          </span>
        </li>
      {/each}
    </ol>
    <div class="fila">
      {#if sabido.origen === 'creditos'}
        <button type="button" class="boton" onclick={oncreditos}>{t.titulo}</button>
      {:else}
        <button type="button" class="boton" onclick={() => void olvidar()}>{t.olvidar}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .quien {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  p,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p,
  time {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  progress {
    width: 100%;
    height: 0.375rem;
    accent-color: var(--m3c-primary);
  }

  .fila,
  .personas,
  .chips,
  .persona {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  /* Una letra larga no se lleva por delante lo que hay debajo. */
  ol {
    max-height: 24rem;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .punto {
    width: 0.75rem;
    height: 0.75rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--voz);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .linea {
    display: flex;
    flex: 1;
    align-items: baseline;
    gap: var(--ns-espacio-3);
    min-width: 0;
    padding: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    text-align: start;
    cursor: pointer;
  }

  time {
    font-variant-numeric: tabular-nums;
  }

  .chips {
    flex-wrap: nowrap;
    gap: var(--ns-espacio-1);
  }

  .chip {
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: 1px solid var(--voz);
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 700;
    cursor: pointer;
  }

  .chip[aria-pressed='true'] {
    background: color-mix(in srgb, var(--voz) 40%, transparent);
    color: var(--m3c-on-surface);
  }

  .boton {
    height: 2.25rem;
    padding: 0 var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .boton.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .linea:hover,
  .boton:hover:not(.principal) {
    background: var(--m3c-surface-container-highest);
  }
</style>
