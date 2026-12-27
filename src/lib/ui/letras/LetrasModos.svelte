<!--
  @component
  Los modos de ver la letra (1.1), además de la clásica: énfasis extremo, solo
  la línea, karaoke progresivo palabra a palabra, doble línea fija, escenario
  con cuenta 3·2·1, teleprompter, bilingüe (traducción local de cada verso o,
  si ya está en el idioma de la aplicación, su romanización), pulso con la
  estructura de la canción y sin letra.

  Con una letra por líneas (sin tiempo por palabra) todos los modos caen a la
  línea entera: el avance se reparte a lo largo de la línea y se dice.
  El reloj es el del reproductor, leído en cada fotograma solo mientras suena.
-->
<script lang="ts" module>
  export type ModoLetra =
    | 'enfasis'
    | 'soloLinea'
    | 'progresivo'
    | 'dobleLinea'
    | 'escenario'
    | 'teleprompter'
    | 'bilingue'
    | 'pulso'
    | 'sinLetra';

  export interface PalabraVista {
    texto: string;
    inicioMs: number | null;
    finMs: number | null;
  }

  export interface LineaVista {
    inicioMs: number | null;
    finMs: number | null;
    palabras: PalabraVista[];
  }
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import type { EstructuraVisible } from '#lib/core/ipc/radio.ts';
  import { agregadosEstado } from '#lib/core/ipc/aparte.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { necesitaRomanizar, romanizar } from '#lib/core/romanizar.ts';
  import { iniciosPalabras, inicioLinea, lineaEn } from './tiempos.ts';
  import { centrador } from './centrar.ts';
  import { idioma } from '#lib/i18n/idioma.svelte.ts';
  import { textosLetras } from '#lib/i18n/letras.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import type { TraduccionLetra } from './traduccion.svelte.ts';

  interface Props {
    lineas: LineaVista[];
    porPalabra: boolean;
    modo: ModoLetra;
    pistaId: number;
    estructura: EstructuraVisible | null;
    /** El idioma de la segunda línea en bilingüe; `null`, el de Ajustes. */
    destino: string | null;
    /**
     * La pintura de la línea `i` (un `background` CSS: el color de quien la canta o
     * el degradado de varios); sin ella, la del tema.
     */
    pintura?: (i: number) => string | null;
  }

  const { lineas, porPalabra, modo, pistaId, estructura, destino, pintura }: Props = $props();
  const t = textosLetras;

  // Desde el primer fotograma, la posición real (no 0 hasta el primer `requestAnimationFrame`).
  let ms = $state(untrack(() => reproductor.posicionAhora() * 1000));

  $effect(() => {
    if (!reproductor.sonando) {
      ms = reproductor.instantanea.posicionSeg * 1000;
      return;
    }
    let marco = requestAnimationFrame(function paso() {
      ms = reproductor.posicionAhora() * 1000;
      marco = requestAnimationFrame(paso);
    });
    return () => cancelAnimationFrame(marco);
  });

  /** Inicio y fin efectivos de cada línea: sin fin, hasta la siguiente. */
  const tramos = $derived(
    lineas.map((l, i) => {
      const inicio = inicioLinea(l) ?? 0;
      const siguiente =
        lineas
          .slice(i + 1)
          .map(inicioLinea)
          .find((x) => x !== null) ?? null;
      const fin = l.finMs ?? siguiente ?? inicio + 4000;
      return { inicio, fin: Math.max(fin, inicio + 1) };
    })
  );

  const activa = $derived(lineaEn(ms, lineas));

  /** Lo que lleva cantado una palabra (0 a 1), o la línea en el respaldo. */
  function avance(linea: number, palabra: number): number {
    const l = lineas[linea];
    const tr = tramos[linea];
    if (!l || !tr) return 0;
    if (linea < activa) return 1;
    if (linea > activa) return 0;
    if (porPalabra) {
      // Inicio efectivo (una palabra sin tiempo va con la anterior o la línea):
      // la primera también se pinta a su hora (`tiempos.ts`).
      const p = l.palabras[palabra];
      if (!p) return 0;
      const inicios = iniciosPalabras(l);
      const inicio = inicios[palabra] ?? tr.inicio;
      const fin = p.finMs ?? inicios[palabra + 1] ?? tr.fin;
      if (ms < inicio) return 0;
      return Math.min(1, Math.max(0, (ms - inicio) / Math.max(1, fin - inicio)));
    }
    // Respaldo: la línea entera avanza a lo largo de su duración.
    const n = l.palabras.length || 1;
    const fraccion = (ms - tr.inicio) / (tr.fin - tr.inicio);
    return Math.min(1, Math.max(0, fraccion * n - palabra));
  }

  const texto = (l: LineaVista | undefined) => l?.palabras.map((p) => p.texto).join(' ') ?? '';

  // --- Escenario: cuenta atrás antes de cada entrada tras un silencio ------
  const cuenta = $derived.by(() => {
    const siguiente = lineas.findIndex((l) => l.inicioMs !== null && l.inicioMs > ms);
    if (siguiente < 0) return null;
    const inicio = lineas[siguiente]?.inicioMs ?? 0;
    const previa = tramos[siguiente - 1];
    const silencio = previa ? inicio - previa.fin : inicio;
    const falta = inicio - ms;
    return silencio >= 4000 && falta > 0 && falta <= 3000 ? Math.ceil(falta / 1000) : null;
  });

  // --- Teleprompter: desplazamiento continuo proporcional al tiempo -------
  let rollo: HTMLElement | undefined = $state();
  let ventana: HTMLElement | undefined = $state();
  const desplazamiento = $derived.by(() => {
    if (modo !== 'teleprompter' || !rollo || !ventana) return 0;
    const hijos = rollo.children;
    const i = Math.max(0, activa);
    const actual = hijos[i] as HTMLElement | undefined;
    const siguiente = hijos[i + 1] as HTMLElement | undefined;
    if (!actual) return 0;
    const tr = tramos[i];
    const f =
      tr && activa >= 0 ? Math.min(1, Math.max(0, (ms - tr.inicio) / (tr.fin - tr.inicio))) : 0;
    const y0 = actual.offsetTop;
    const y1 = siguiente ? siguiente.offsetTop : y0 + actual.offsetHeight;
    return y0 + (y1 - y0) * f - ventana.clientHeight / 3;
  });

  // --- Bilingüe: traducción local por verso o romanización -----------------
  // La traducción se pide solo en este modo: cambiar de canción o de idioma crea
  // otra.
  let traduccion = $state<TraduccionLetra | null>(null);
  $effect(() => {
    if (modo !== 'bilingue') return;
    void idioma();
    const pista = pistaId;
    const a = destino;
    // Diferida: el traductor (y su puente) solo se carga al abrir este modo.
    let tr: TraduccionLetra | null = null;
    let vigente = true;
    void import('./traduccion.svelte.ts').then((m) => {
      if (!vigente) return;
      tr = new m.TraduccionLetra(pista, a);
      traduccion = tr;
    });
    return () => {
      vigente = false;
      tr?.destruir();
      if (traduccion === tr) traduccion = null;
    };
  });
  const estadoTr = $derived(traduccion?.estado ?? null);
  const pct = $derived(
    estadoTr?.estado === 'traduciendo' ? Math.round(estadoTr.fraccion * 100) : 0
  );
  /** Lo que ocupa el traductor básico, para decirlo en el botón de descarga. */
  let megasBasico = $state<number | null>(null);
  let progresoBasico = $state<number | null>(null);
  $effect(() => {
    if (estadoTr?.estado !== 'sinMotor') return;
    void estadoTr.descargando;
    void agregadosEstado()
      .then((l) => {
        const a = l.find((x) => x.id === 'traduccionBasica');
        megasBasico = a ? Math.round(a.bytes / 1_048_576) : null;
        progresoBasico = a?.progreso ?? null;
      })
      .catch(() => undefined);
  });

  /** Debajo de cada verso: su traducción o, si no hace falta, su pronunciación. */
  const segunda = (i: number) => {
    const tr = traduccion?.linea(i) ?? '';
    if (tr) return tr;
    const original = texto(lineas[i]);
    return necesitaRomanizar(original) ? romanizar(original) : '';
  };

  // --- Pulso: el latido de la canción y la energía de su sección ----------
  const latido = $derived.by(() => {
    const bpm = estructura?.bpm;
    if (!bpm) return 0;
    const periodo = 60_000 / bpm;
    const fase = (((ms - (estructura?.primerPulsoSeg ?? 0) * 1000) % periodo) + periodo) % periodo;
    return Math.max(0, 1 - fase / (periodo * 0.35));
  });
  const energia = $derived(
    estructura?.secciones.find((s) => ms / 1000 >= s.desdeSeg && ms / 1000 < s.hastaSeg)?.energia ??
      0.5
  );

  // Las vistas de lista siguen la línea activa (`centrar.ts`).
  let lista: HTMLElement | undefined = $state();
  const deLista = $derived(
    modo === 'enfasis' || modo === 'progresivo' || modo === 'bilingue' || modo === 'pulso'
  );
  let seguidor: ReturnType<typeof centrador> | undefined = $state();
  $effect(() => {
    if (!lista || !deLista) return;
    const c = centrador(lista, lista);
    seguidor = c;
    return () => {
      c.soltar();
      seguidor = undefined;
    };
  });
  $effect(() => {
    seguidor?.ir(activa);
  });
</script>

{#snippet palabras(i: number)}
  {#each lineas[i]?.palabras ?? [] as p, j (j)}
    <span
      class="pal"
      style:--avance={`${Math.round(avance(i, j) * 100)}%`}
      style:--pintura={pintura?.(i) ?? undefined}>{p.texto}</span
    >{' '}
  {/each}
{/snippet}

<div class="modos" data-modo={modo}>
  {#if modo === 'sinLetra'}
    <!-- Sin letra: la vista queda limpia, sin explicaciones. -->
    <div class="sin-letra" aria-hidden="true"></div>
  {:else if modo === 'soloLinea'}
    <div class="centro">
      <p class="linea-sola" aria-live="polite">
        {#if activa >= 0}{@render palabras(activa)}{/if}
      </p>
      <p class="proxima">{texto(lineas[activa + 1])}</p>
    </div>
  {:else if modo === 'escenario'}
    <div class="centro escenario">
      {#if cuenta !== null}
        <p class="cuenta" aria-live="assertive"><span>{t.cuenta}</span>{cuenta}</p>
      {/if}
      <p class="linea-escenario">
        {#if activa >= 0}{@render palabras(activa)}{/if}
      </p>
      <p class="proxima">{texto(lineas[activa + 1])}</p>
    </div>
  {:else if modo === 'dobleLinea'}
    {@const par = activa < 0 ? 0 : activa - (activa % 2)}
    <div class="centro doble">
      {#each [par, par + 1] as i (i)}
        <p class="fila" class:viva={i === activa}>
          {#if lineas[i]}{@render palabras(i)}{/if}
        </p>
      {/each}
    </div>
  {:else if modo === 'teleprompter'}
    <div class="ventana" bind:this={ventana}>
      <div class="rollo" bind:this={rollo} style:translate={`0 ${-desplazamiento}px`}>
        {#each lineas as _, i (i)}
          {@const pinta = pintura?.(i) ?? null}
          <p
            class:viva={i === activa}
            class:pintada={pinta !== null && i <= activa}
            style:--pintura={pinta ?? undefined}
          >
            {texto(lineas[i])}
          </p>
        {/each}
      </div>
    </div>
  {:else}
    {#if modo === 'bilingue' && traduccion}
      {@const e = estadoTr}
      <div class="barra-bilingue" aria-live="polite">
        {#if traduccion.fallo || e?.estado === 'fallida'}
          <span class="ayuda">{t.traduccion.error}</span>
        {:else if e?.estado === 'traduciendo'}
          <span class="ayuda">{t.traduccion.traduciendo(pct)}</span>
          <span
            class="progreso"
            role="progressbar"
            aria-label={t.traduccion.traduciendo(pct)}
            aria-valuenow={pct}
            aria-valuemin={0}
            aria-valuemax={100}><span style:width={`${pct}%`}></span></span
          >
        {:else if e?.estado === 'enCola'}
          <span class="ayuda">{t.traduccion.enCola}</span>
        {:else if e?.estado === 'transcribiendo'}
          <span class="ayuda">{t.traduccion.transcribiendo}</span>
        {:else if e?.estado === 'sinMotor'}
          {#if e.descargando || progresoBasico !== null}
            <span class="ayuda"
              >{t.traduccion.descargando(Math.floor((progresoBasico ?? 0) * 100))}</span
            >
          {:else}
            <span class="ayuda">{t.traduccion.sinMotor}</span>
            <button type="button" class="boton" onclick={() => void traduccion?.descargar()}>
              <Icon nombre="descargar" tamano={16} />{t.traduccion.descargar(megasBasico ?? 0)}
            </button>
          {/if}
        {:else if e?.estado === 'mismoIdioma' && !lineas.some((_, i) => segunda(i))}
          <span class="ayuda">{t.traduccion.mismoIdioma}</span>
        {:else if e?.estado === 'sinLetra'}
          <span class="ayuda">{t.traduccion.sinLetra}</span>
        {/if}
      </div>
    {/if}
    <ol class="lista" bind:this={lista} style:--latido={latido} style:--energia={energia}>
      {#each lineas as _, i (i)}
        <li class:viva={i === activa} class:pasada={i < activa}>
          <span class="principal">{@render palabras(i)}</span>
          {#if modo === 'bilingue' && segunda(i)}
            <span class="segunda">{segunda(i)}</span>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .modos {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  .ayuda,
  .sin-letra {
    margin: 0;
    text-align: center;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .sin-letra {
    margin: auto;
    font-size: var(--ns-texto-lg);
  }

  /* El avance pinta cada palabra de izquierda a derecha. */
  /* Dos capas: encima, lo que falta por cantar (gris) desde `--avance`; debajo,
     la pintura (el color del tema o, en la fiesta, el de quien canta). */
  .pal {
    background:
      linear-gradient(
        90deg,
        transparent var(--avance),
        color-mix(in srgb, var(--m3c-on-surface-variant) 45%, var(--m3c-surface)) var(--avance)
      ),
      var(--pintura, linear-gradient(var(--m3c-primary), var(--m3c-primary)));
    background-clip: text;
    -webkit-background-clip: text;
    color: transparent;
  }

  .lista {
    position: relative;
    list-style: none;
    margin: 0;
    padding: 30vh 0;
    overflow-y: auto;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-3);
    text-align: center;
    scrollbar-width: none;
  }

  /* Al cambiar de verso solo cambian la opacidad y la escala (sin animar
     tamaños de letra, que recolocaban la lista a cada línea). */
  .lista li {
    display: flex;
    flex-direction: column;
    max-width: 52rem;
    font-size: var(--ns-texto-xl);
    font-weight: 700;
    transform-origin: center;
    transition:
      opacity var(--ns-duracion-media) var(--ns-curva),
      scale var(--ns-duracion-media) var(--ns-curva);
  }

  .lista li.pasada {
    opacity: 0.55;
  }

  .segunda {
    font-size: var(--ns-texto-md);
    font-weight: 500;
    color: var(--m3c-on-surface-variant);
  }

  /* Énfasis extremo: la activa enorme, el resto casi desaparece. */
  [data-modo='enfasis'] .lista {
    gap: var(--ns-espacio-6);
  }

  [data-modo='enfasis'] .lista li {
    max-width: min(52rem, 58vw);
    font-size: var(--ns-texto-2xl);
    opacity: 0.3;
    scale: 0.7;
  }

  [data-modo='enfasis'] .lista li.viva {
    opacity: 1;
    scale: 1.45;
  }

  /* Pulso: la línea activa late con el pulso y brilla con la energía. */
  [data-modo='pulso'] .lista li.viva {
    scale: calc(1 + var(--latido) * 0.06 * (0.5 + var(--energia)));
    text-shadow: 0 0 calc(var(--energia) * 1.5rem) var(--m3c-primary);
  }

  .centro {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
    gap: var(--ns-espacio-4);
  }

  .linea-sola {
    margin: 0;
    font-size: var(--ns-texto-3xl);
    font-weight: 800;
    max-width: 56rem;
  }

  .proxima {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-lg);
  }

  .escenario .linea-escenario {
    margin: 0;
    font-size: clamp(var(--ns-texto-3xl), 6vw, calc(var(--ns-texto-4xl) * 1.6));
    font-weight: 900;
    line-height: 1.1;
    max-width: 90vw;
  }

  .cuenta {
    margin: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    font-size: calc(var(--ns-texto-4xl) * 1.6);
    font-weight: 900;
    color: var(--m3c-primary);
  }

  .cuenta span {
    font-size: var(--ns-texto-md);
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  /* Las dos líneas centradas, una sobre otra: la segunda no se aparta a la derecha. */
  .doble .fila {
    max-width: 56rem;
    margin: 0;
    font-size: var(--ns-texto-2xl);
    font-weight: 800;
    opacity: 0.55;
  }

  .doble .fila.viva {
    opacity: 1;
  }

  .ventana {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    position: relative;
  }

  .rollo p {
    margin: 0 0 var(--ns-espacio-4);
    font-size: var(--ns-texto-2xl);
    font-weight: 700;
    text-align: center;
    color: var(--m3c-on-surface-variant);
  }

  .rollo p.viva {
    color: var(--m3c-on-surface);
  }

  .rollo p.pintada {
    background: var(--pintura);
    background-clip: text;
    -webkit-background-clip: text;
    color: transparent;
  }

  .barra-bilingue {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
    align-items: center;
    justify-content: center;
  }

  .progreso {
    width: 8rem;
    height: 0.375rem;
    overflow: hidden;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-highest);
  }

  .progreso span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
    transition: width var(--ns-duracion-media) var(--ns-curva);
  }

  .boton {
    display: inline-flex;
    align-items: center;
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
    transition: background var(--ns-duracion-corta) var(--ns-curva);
  }

  .boton:hover {
    background: var(--m3c-surface-container-high);
  }
</style>
