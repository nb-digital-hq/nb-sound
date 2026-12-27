<!--
  @component
  El sintonizador: tus emisoras como en una radio de verdad. Mientras está a la
  vista (y no se ha parado) siempre suena algo: la emisora en la que cae la
  aguja o, entre emisoras, estática que se aclara al acercarse a una y vuelve al
  alejarse. Muy cerca de una emisora, la aguja cae en ella sola: no hace falta
  afinar décima a décima. Alejarse de la emisora la calla.

  Se maneja con la perilla, que da vueltas completas sin tope (una vuelta son
  2 MHz), pulsando o arrastrando sobre la escala, con la rueda del ratón y con
  el teclado: flechas para afinar, Re Pág / Av Pág para saltar de emisora,
  Inicio y Fin para los extremos.

  Parar (desde Radio) calla la emisora y la estática; continuar vuelve a lo
  que diga la aguja. Si se pausa desde la barra, cuenta como parar.
-->
<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { estadoRadio } from '#lib/core/estadoVistas.svelte.ts';
  import type { Emisora } from '#lib/core/ipc/radio.ts';
  import { reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosRadio } from '#lib/i18n/radio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import { EstaticaContinua } from './estaticaContinua.ts';
  import { colorDe, trazado } from './formas.ts';
  import {
    ajustar,
    avance,
    enSenal,
    fraccion,
    giro,
    enTolerancia,
    MAXIMO,
    MINIMO,
    marcas,
    PASO,
    senal,
    vecina
  } from './sintonia.ts';

  interface Props {
    emisoras: Emisora[];
    sintonizada: number | null;
    /** Sintoniza sin el barrido: aquí la estática ya es continua. */
    onsintonizar: (e: Emisora) => void;
  }

  const { emisoras, sintonizada, onsintonizar }: Props = $props();
  const t = textosRadio.emisoras;
  const MARCAS = marcas();
  /** Lo que la aguja tiene que quedarse cerca de una emisora (o lejos) para que cambie lo que suena. */
  const REPOSO_MS = 260;
  const BARRAS = 5;
  /** Desde dónde se iluminan los puntos de la escala al acercar la aguja (solo
   * a la vista: se oye mucho más cerca, a ±0,1 MHz). */
  const BRILLO_MHZ = 0.4;

  let frecuencia = $state(MINIMO);
  let girando = $state(false);
  let perilla: HTMLElement | undefined = $state();
  let escala: HTMLElement | undefined = $state();
  let control: HTMLElement | undefined = $state();
  /** La pausa la puso el sintonizador (al salir de una emisora o al parar), no la barra. */
  let pausaPropia = false;

  const enAire = $derived(enSenal(emisoras, frecuencia));
  /** La emisora que se oye (limpia o entre estática): la que suena. */
  const cerca = $derived(enAire);
  const nivel = $derived(senal(emisoras, frecuencia));
  const activo = $derived(!estadoRadio.parado);
  const estado = $derived(reproductor.instantanea.estado);
  const sonando = $derived(
    enAire !== null && enAire.id === sintonizada && estado === 'reproduciendo'
  );
  const titulo = $derived(sonando ? (reproductor.pista?.titulo ?? null) : null);
  const texto = $derived(frecuencia.toFixed(1));

  // --- Dónde empieza la aguja y cómo sigue a la radio. --------------------
  // Sigue a la emisora que suena, se cambie desde aquí, la barra o el teléfono;
  // sin ninguna, vuelve a donde se dejó o a la primera de la banda.
  $effect(() => {
    const e = emisoras.find((x) => x.id === sintonizada);
    untrack(() => {
      if (e) {
        if (!girando && enSenal(emisoras, frecuencia)?.id !== e.id) frecuencia = e.dial;
        return;
      }
      if (frecuencia !== MINIMO) return;
      const primera = [...emisoras].sort((a, b) => a.dial - b.dial)[0];
      frecuencia = ajustar(estadoRadio.frecuencia ?? primera?.dial ?? MINIMO);
    });
  });

  // --- Lo que suena según la aguja. ---------------------------------------
  // Cerca de una emisora: la aguja cae en ella y suena (o vuelve al directo).
  $effect(() => {
    const e = cerca;
    if (!activo || !e || emisoras.length === 0) return;
    const espera = setTimeout(() => {
      untrack(() => {
        // Quieta dentro de la tolerancia del receptor, la aguja cae en el centro.
        if (!girando && enTolerancia(e.dial, frecuencia)) frecuencia = e.dial;
        estadoRadio.frecuencia = frecuencia;
        const yaSuena = sintonizada === e.id && reproductor.instantanea.estado === 'reproduciendo';
        if (!yaSuena) {
          pausaPropia = false;
          onsintonizar(e);
        }
      });
    }, REPOSO_MS);
    return () => clearTimeout(espera);
  });

  // Lejos de toda emisora: lo que sonaba se calla y queda la estática.
  $effect(() => {
    if (!activo || cerca) return;
    const espera = setTimeout(() => {
      untrack(() => {
        estadoRadio.frecuencia = frecuencia;
        if (reproductor.instantanea.estado === 'reproduciendo') {
          pausaPropia = true;
          void reproductor.pausarReanudar();
        }
      });
    }, REPOSO_MS);
    return () => clearTimeout(espera);
  });

  // Parar calla lo que suene; continuar lo deja a los efectos de arriba.
  let paradoAntes = estadoRadio.parado;
  $effect(() => {
    const parado = estadoRadio.parado;
    untrack(() => {
      if (parado && !paradoAntes && reproductor.instantanea.estado === 'reproduciendo') {
        pausaPropia = true;
        void reproductor.pausarReanudar();
      }
      paradoAntes = parado;
    });
  });

  // Pausar o reanudar desde la barra (o el teléfono) es parar o continuar.
  function alCambiarEstado(ahora: string) {
    if (ahora === 'pausado') {
      if (!pausaPropia && !estadoRadio.parado) estadoRadio.parado = true;
      return;
    }
    if (ahora !== 'reproduciendo') return;
    if (!pausaPropia) {
      if (estadoRadio.parado && cerca && cerca.id === sintonizada) estadoRadio.parado = false;
      return;
    }
    pausaPropia = false;
    // Reanudada desde la barra con la aguja entre emisoras: la aguja vuelve a
    // la emisora que suena, que es lo que se oye.
    const e = emisoras.find((x) => x.id === sintonizada);
    if (e && !cerca) frecuencia = e.dial;
  }

  let estadoAntes = reproductor.instantanea.estado;
  $effect(() => {
    const ahora = estado;
    untrack(() => {
      if (ahora !== estadoAntes) alCambiarEstado(ahora);
      estadoAntes = ahora;
    });
  });

  // --- La estática. -------------------------------------------------------
  const estatica = new EstaticaContinua();
  $effect(() => {
    const intensidad = activo && estadoRadio.estatica ? 1 - nivel : 0;
    estatica.fijar(intensidad, reproductor.instantanea.volumen);
  });
  onDestroy(() => estatica.apagar());

  // --- Gestos y teclado. --------------------------------------------------
  function mover(mhz: number) {
    frecuencia = ajustar(mhz);
  }

  function saltar(sentido: 1 | -1) {
    const e = vecina(emisoras, frecuencia, sentido);
    if (e) frecuencia = e.dial;
  }

  function tecla(ev: KeyboardEvent) {
    const acciones: Record<string, () => void> = {
      ArrowRight: () => mover(frecuencia + PASO),
      ArrowUp: () => mover(frecuencia + PASO),
      ArrowLeft: () => mover(frecuencia - PASO),
      ArrowDown: () => mover(frecuencia - PASO),
      PageUp: () => saltar(1),
      PageDown: () => saltar(-1),
      Home: () => mover(MINIMO),
      End: () => mover(MAXIMO)
    };
    const accion = acciones[ev.key];
    if (!accion) return;
    ev.preventDefault();
    accion();
  }

  function rueda(ev: WheelEvent) {
    const d = Math.abs(ev.deltaY) >= Math.abs(ev.deltaX) ? ev.deltaY : ev.deltaX;
    if (Math.abs(d) < 1) return;
    ev.preventDefault();
    mover(frecuencia + (d < 0 ? PASO : -PASO));
  }

  let gesto: 'perilla' | 'escala' | null = null;
  let anguloPrevio = 0;
  /** La frecuencia sin redondear mientras se gira: los giros pequeños se suman. */
  let exacta = MINIMO;

  function anguloDe(nodo: HTMLElement, ev: PointerEvent): number {
    const r = nodo.getBoundingClientRect();
    const x = ev.clientX - (r.left + r.width / 2);
    const y = ev.clientY - (r.top + r.height / 2);
    // 0° arriba, positivo en el sentido de las agujas del reloj.
    return (Math.atan2(x, -y) * 180) / Math.PI;
  }

  function enEscala(nodo: HTMLElement, ev: PointerEvent) {
    const r = nodo.getBoundingClientRect();
    const x = Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width));
    mover(MINIMO + x * (MAXIMO - MINIMO));
  }

  function empezar(ev: PointerEvent) {
    if (ev.button !== 0 || !control) return;
    const objetivo = ev.target as Node;
    if (perilla?.contains(objetivo)) {
      gesto = 'perilla';
      anguloPrevio = anguloDe(perilla, ev);
      exacta = frecuencia;
    } else if (escala?.contains(objetivo)) {
      gesto = 'escala';
      enEscala(escala, ev);
    } else {
      return;
    }
    control.setPointerCapture(ev.pointerId);
    control.focus();
    girando = true;
  }

  function arrastrar(ev: PointerEvent) {
    if (!girando || !control?.hasPointerCapture(ev.pointerId)) return;
    if (gesto === 'escala' && escala) {
      enEscala(escala, ev);
    } else if (gesto === 'perilla' && perilla) {
      const a = anguloDe(perilla, ev);
      // El giro se suma por pasos: cruzar las 6 en punto no da un salto.
      let delta = a - anguloPrevio;
      if (delta > 180) delta -= 360;
      if (delta < -180) delta += 360;
      anguloPrevio = a;
      exacta = Math.min(MAXIMO, Math.max(MINIMO, exacta + avance(delta)));
      frecuencia = ajustar(exacta);
    }
  }

  function terminar() {
    if (!girando) return;
    gesto = null;
    girando = false;
    // Al soltar dentro de la tolerancia del receptor, la aguja cae en el centro.
    if (cerca && enTolerancia(cerca.dial, frecuencia)) frecuencia = cerca.dial;
  }

  /** Cuánto se acerca la aguja a un punto de la escala: crece al pasar cerca. */
  function proximidad(dial: number): number {
    return Math.max(0, 1 - Math.abs(dial - frecuencia) / BRILLO_MHZ);
  }
</script>

<div class="sintonizador" class:sin-senal={!enAire} class:girando class:parado={!activo}>
  <div class="pantalla">
    <div
      class="figura"
      style:--color={enAire ? colorDe(enAire.tono) : undefined}
      style:--senal={nivel}
      aria-hidden="true"
    >
      {#if enAire}
        <svg viewBox="0 0 24 24"><path d={trazado(enAire.forma)} /></svg>
      {:else}
        <span class="ruido"></span>
      {/if}
    </div>

    <div class="datos" aria-live="polite">
      <p class="mhz">{t.dial(texto)}</p>
      <p class="nombre">{enAire ? enAire.nombre : t.sinSenal}</p>
      <div class="linea">
        {#if enAire}
          <p class="ficha">
            <Icon nombre="radio" tamano={14} />
            <span>{enAire.automatica ? t.automatica : t.tuya}</span>
            <span aria-hidden="true">·</span>
            <span>{t.canciones(enAire.pistas)}</span>
          </p>
        {:else}
          <p class="pista">{t.girar}</p>
        {/if}
      </div>
    </div>

    <div class="lado">
      <!-- Siempre ocupa su sitio: que aparezca no mueve nada. -->
      <p class="sonando" class:oculto={!titulo} aria-hidden={!titulo}>
        <span class="ecualizador" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
        <span class="texto-sonando">{titulo ? t.sonando(titulo) : ''}</span>
      </p>
      <div class="medidor" aria-hidden="true">
        <span class="etiqueta-senal">{t.senal}</span>
        <span class="barras">
          {#each { length: BARRAS } as _, i (i)}
            <i class:encendida={activo && nivel > i / BARRAS + 0.01} style:height="{40 + i * 15}%"
            ></i>
          {/each}
        </span>
      </div>
    </div>
  </div>

  <div
    class="control"
    role="slider"
    tabindex="0"
    aria-label={t.sintonizador}
    aria-orientation="horizontal"
    aria-valuemin={MINIMO}
    aria-valuemax={MAXIMO}
    aria-valuenow={frecuencia}
    aria-valuetext={t.frecuencia(texto, enAire?.nombre ?? null)}
    bind:this={control}
    onpointerdown={empezar}
    onpointermove={arrastrar}
    onpointerup={terminar}
    onpointercancel={terminar}
    onkeydown={tecla}
    onwheel={rueda}
  >
    <div class="escala" aria-hidden="true">
      <div class="regla" bind:this={escala}>
        {#each MARCAS as m (m.mhz)}
          <span class="marca" class:mayor={m.mayor} style:left="{fraccion(m.mhz) * 100}%"></span>
          {#if m.etiqueta}
            <span
              class="numero"
              class:secundario={Number(m.etiqueta) % 4 !== 0}
              style:left="{fraccion(m.mhz) * 100}%">{m.etiqueta}</span
            >
          {/if}
        {/each}
        {#each emisoras as e (e.id)}
          <span
            class="punto"
            class:activa={enAire?.id === e.id}
            style:left="{fraccion(e.dial) * 100}%"
            style:--color={colorDe(e.tono)}
            style:--cerca={proximidad(e.dial)}
          ></span>
        {/each}
        <span class="aguja" style:left="{fraccion(frecuencia) * 100}%">
          <span class="globo">{texto}</span>
        </span>
      </div>
      <span class="unidad">{t.megahercios}</span>
    </div>

    <div class="mando">
      <div
        class="perilla"
        aria-hidden="true"
        bind:this={perilla}
        style:--giro="{giro(frecuencia)}deg"
      >
        <span class="muescas"></span>
        <span class="pomo"><span class="indicador"></span></span>
      </div>
      <p class="ayuda-mando">{t.ayudaSintonizador}</p>
    </div>
  </div>
</div>

<style>
  /* Todo tiene tamaño fijo: cambiar de emisora o perder la señal cambia el
     contenido, nunca el tamaño de los recuadros. */
  .sintonizador {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-4) var(--ns-espacio-5);
    border-radius: var(--ns-radio-xl);
    border: 1px solid var(--m3c-outline-variant);
    background: linear-gradient(
      180deg,
      var(--m3c-surface-container-high),
      var(--m3c-surface-container-low)
    );
    container-type: inline-size;
  }

  /* --- La pantalla: un cristal hundido con la emisora que se oye. -------- */
  .pantalla {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--ns-espacio-5);
    padding: var(--ns-espacio-3) var(--ns-espacio-5);
    border-radius: var(--ns-radio-lg);
    border: 1px solid var(--m3c-outline-variant);
    background:
      radial-gradient(
        ellipse at 12% 50%,
        color-mix(in srgb, var(--m3c-primary) 7%, transparent),
        transparent 55%
      ),
      var(--m3c-surface-container-lowest);
    box-shadow: inset 0 2px 10px color-mix(in srgb, var(--m3c-shadow) 45%, transparent);
  }

  .figura {
    --color: var(--m3c-outline);
    --senal: 0;
    box-sizing: border-box;
    width: 6rem;
    height: 6rem;
    display: grid;
    place-items: center;
    border-radius: 50%;
    /* Dentro, la superficie con un halo del color; el anillo, solo en el borde. */
    background:
      radial-gradient(
          circle at 50% 40%,
          color-mix(in srgb, var(--color) 16%, var(--m3c-surface-container)),
          var(--m3c-surface-container-low) 72%
        )
        padding-box,
      linear-gradient(
          140deg,
          var(--color),
          color-mix(in srgb, var(--color) 40%, var(--m3c-primary))
        )
        border-box;
    border: 3px solid transparent;
    /* El halo crece con la señal. */
    box-shadow: 0 0 calc(0.5rem + 2rem * var(--senal))
      color-mix(in srgb, var(--color) calc(8% + 18% * var(--senal)), transparent);
  }

  .figura svg {
    width: 56%;
    height: 56%;
    fill: var(--color);
    opacity: calc(0.45 + 0.55 * var(--senal));
    filter: drop-shadow(0 0.25rem 0.75rem color-mix(in srgb, var(--color) 35%, transparent));
  }

  .sin-senal .figura {
    background: var(--m3c-surface-container);
    border: 3px dashed var(--m3c-outline-variant);
    box-shadow: none;
  }

  /* Entre emisoras, la figura es estática: grano, sin forma ni color. */
  .ruido {
    width: 62%;
    height: 62%;
    border-radius: 50%;
    opacity: 0.55;
    background-image:
      repeating-radial-gradient(circle at 30% 40%, var(--m3c-outline) 0 1px, transparent 1px 3px),
      repeating-radial-gradient(
        circle at 70% 60%,
        var(--m3c-outline-variant) 0 1px,
        transparent 1px 4px
      );
  }

  .datos {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    min-width: 0;
  }

  .datos p {
    margin: 0;
  }

  .mhz {
    font-size: var(--ns-texto-3xl);
    font-weight: 800;
    line-height: 1.1;
    letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface);
  }

  .nombre {
    font-size: var(--ns-texto-xl);
    font-weight: 700;
    color: var(--m3c-on-surface);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sin-senal .nombre {
    color: var(--m3c-on-surface-variant);
  }

  .linea {
    display: flex;
    align-items: center;
    height: 1.75rem;
  }

  .datos .ficha {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-1);
    padding: 0.2rem 0.65rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .pista {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .lado {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
  }

  .sonando {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    max-width: 22rem;
    margin: 0;
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border-radius: var(--ns-radio-pleno);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
  }

  .sonando.oculto {
    visibility: hidden;
  }

  .texto-sonando {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ecualizador {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 1rem;
  }

  .ecualizador i {
    width: 3px;
    border-radius: 2px;
    background: var(--m3c-primary);
  }

  /* Barras quietas de alturas distintas: dice «suena» sin moverse. */
  .ecualizador i:nth-child(1) {
    height: 45%;
  }

  .ecualizador i:nth-child(2) {
    height: 100%;
  }

  .ecualizador i:nth-child(3) {
    height: 65%;
  }

  .ecualizador i:nth-child(4) {
    height: 85%;
  }

  /* El medidor de señal: cinco barras que se encienden al acercarse. */
  .medidor {
    margin-top: auto;
    display: inline-flex;
    align-items: flex-end;
    gap: var(--ns-espacio-2);
    color: var(--m3c-on-surface-variant);
  }

  .etiqueta-senal {
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .barras {
    display: inline-flex;
    align-items: flex-end;
    gap: 2px;
    height: 1.25rem;
  }

  .barras i {
    width: 5px;
    border-radius: 2px;
    background: var(--m3c-outline-variant);
    transition: background var(--ns-duracion-corta) ease;
  }

  .barras i.encendida {
    background: var(--m3c-primary);
  }

  /* --- La escala y la perilla son un solo control (un deslizador). -------- */
  .control {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-4);
    border-radius: var(--ns-radio-lg);
    touch-action: none;
    user-select: none;
  }

  /* La banda de la escala, iluminada desde dentro como el dial de una radio. */
  .escala {
    display: flex;
    align-items: flex-start;
    gap: var(--ns-espacio-3);
    padding: 2.25rem var(--ns-espacio-4) var(--ns-espacio-1);
    border-radius: var(--ns-radio-lg);
    border: 1px solid color-mix(in srgb, var(--m3c-primary) 22%, var(--m3c-outline-variant));
    background:
      radial-gradient(
        ellipse at 50% 120%,
        color-mix(in srgb, var(--m3c-primary) 16%, transparent),
        transparent 70%
      ),
      linear-gradient(
        180deg,
        color-mix(in srgb, var(--m3c-primary) 6%, var(--m3c-surface-container-lowest)),
        color-mix(in srgb, var(--m3c-primary) 12%, var(--m3c-surface-container-lowest))
      );
    box-shadow: inset 0 2px 8px color-mix(in srgb, var(--m3c-shadow) 45%, transparent);
  }

  .regla {
    position: relative;
    flex: 1;
    height: 3.25rem;
    cursor: pointer;
  }

  .marca {
    position: absolute;
    top: 0.35rem;
    width: 1px;
    height: 0.6rem;
    translate: -50% 0;
    background: var(--m3c-outline-variant);
  }

  .marca.mayor {
    top: 0.1rem;
    height: 1.1rem;
    background: var(--m3c-outline);
  }

  .numero {
    position: absolute;
    top: 1.75rem;
    translate: -50% 0;
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
  }

  /* Los puntos de las emisoras crecen y brillan al pasar la aguja cerca. */
  .punto {
    --cerca: 0;
    position: absolute;
    top: 0.65rem;
    width: 0.55rem;
    height: 0.55rem;
    translate: -50% -50%;
    scale: calc(1 + 0.6 * var(--cerca));
    border-radius: 50%;
    background: var(--color);
    box-shadow: 0 0 calc(0.3rem + 0.7rem * var(--cerca))
      color-mix(in srgb, var(--color) 60%, transparent);
  }

  .punto.activa {
    scale: 1.7;
  }

  .aguja {
    position: absolute;
    top: -0.75rem;
    width: 2px;
    height: 3.1rem;
    translate: -50% 0;
    border-radius: 1px;
    background: var(--m3c-primary);
    box-shadow: 0 0 0.6rem color-mix(in srgb, var(--m3c-primary) 55%, transparent);
    transition: left 160ms var(--ns-curva);
    pointer-events: none;
  }

  .globo {
    position: absolute;
    bottom: 100%;
    left: 50%;
    translate: -50% -0.35rem;
    padding: 0.15rem 0.5rem;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-size: var(--ns-texto-sm);
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .unidad {
    padding-top: 0.1rem;
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    color: var(--m3c-on-surface-variant);
  }

  /* --- La perilla: discreta, con estrías y muescas, sin brillo propio. ---- */
  .mando {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--ns-espacio-2);
    padding-top: var(--ns-espacio-4);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .perilla {
    position: relative;
    width: 8rem;
    height: 8rem;
    border-radius: 50%;
    cursor: grab;
  }

  .girando .perilla {
    cursor: grabbing;
  }

  /* Las muescas de alrededor, quietas: dan la referencia del giro. */
  .muescas {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: repeating-conic-gradient(
      var(--m3c-outline-variant) 0 1.2deg,
      transparent 1.2deg 10deg
    );
    mask: radial-gradient(
      circle,
      transparent 66%,
      var(--m3c-on-surface) 67%,
      var(--m3c-on-surface) 71%,
      transparent 72%
    );
  }

  .pomo {
    position: absolute;
    inset: 0.95rem;
    border-radius: 50%;
    background:
      radial-gradient(
          circle at 40% 32%,
          var(--m3c-surface-container-highest),
          var(--m3c-surface-container-low) 70%
        )
        padding-box,
      repeating-conic-gradient(
          var(--m3c-outline-variant) 0 3deg,
          var(--m3c-surface-container-high) 3deg 6deg
        )
        border-box;
    border: 4px solid transparent;
    box-shadow:
      0 0.6rem 1.25rem color-mix(in srgb, var(--m3c-shadow) 35%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
    rotate: var(--giro);
    transition: rotate 120ms var(--ns-curva);
  }

  .indicador {
    position: absolute;
    top: 0.6rem;
    left: 50%;
    width: 0.45rem;
    height: 0.45rem;
    translate: -50% 0;
    border-radius: 50%;
    background: var(--m3c-primary);
    opacity: 0.85;
  }

  .ayuda-mando {
    margin: 0;
    font-size: var(--ns-texto-xs);
    color: var(--m3c-on-surface-variant);
    text-align: center;
  }

  /* Mientras se arrastra, la aguja y la perilla van pegadas a la mano. */
  .girando .aguja,
  .girando .pomo {
    transition: none;
  }

  /* Parado: la radio sigue a la vista, apagada. */
  .parado .pantalla {
    opacity: 0.7;
  }

  @media (prefers-reduced-motion: reduce) {
    .aguja,
    .pomo,
    .barras i {
      transition: none;
    }
  }

  @container (max-width: 48rem) {
    .pantalla {
      grid-template-columns: auto minmax(0, 1fr);
    }

    .lado {
      grid-column: 1 / -1;
      flex-direction: row;
      align-items: center;
    }

    .medidor {
      margin-top: 0;
    }

    .figura {
      width: 5.5rem;
      height: 5.5rem;
    }

    .numero.secundario {
      visibility: hidden;
    }
  }
</style>
