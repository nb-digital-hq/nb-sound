<!--
  @component
  La sala del concierto, a ventana completa: la escena y, encima, los controles,
  que se esconden mientras nadie mueve el ratón. La escena solo lee: el tiempo es
  el del reproductor y los gestos salen del guion de cada canción.
-->
<script lang="ts" module>
  import type { ModoCamara } from './camaras';

  /** La cámara elegida sigue puesta al salir de la sala y volver. */
  let ultimoModo: ModoCamara = 'suave';
</script>

<script lang="ts">
  import { onMount, untrack } from 'svelte';

  import type {
    BandaConcierto,
    Cartel,
    EstadoConcierto,
    GestoLuz,
    Guion
  } from '#lib/bindings/index.ts';
  import { alReaccionFiesta } from '#lib/core/ipc/aparte.ts';
  import {
    alLlegarGuion,
    conciertoGuion,
    conciertoIr,
    conciertoLuces,
    conciertoPublico
  } from '#lib/core/ipc/concierto.ts';
  import { urlPortada } from '#lib/core/ipc/index.ts';
  import { pantalla } from '#lib/core/pantalla.svelte.ts';
  import { formatoTiempo, reproductor } from '#lib/core/reproductor.svelte.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';
  import Mando from '#lib/ui/estudio/Mando.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { colorDeVoz, quienesEntre } from '#lib/ui/creditos/lineas.ts';
  import Spinner from '#lib/ui/Spinner.svelte';

  import { bandaDe, NADIE, type Reparto, repartoDe } from './bandas';
  import { seCoge, siguienteModo } from './camaras';
  import { canciones as cancionesDe } from './cartelera';
  import { type Cuadro, leerCuadro } from './cuadro';
  import { type Formacion, formacionDe, igual, TODOS } from './formacion';
  import { Lector } from './lector';
  import { type LineaPantalla, lineasDe, versoEn } from './letra';
  import type { Cartelera } from './lienzo';
  import { hay3D, type Motor, prefiereCalma } from './motor';
  import type { Voz } from './rotulo';

  interface Props {
    cartel: Cartel;
    estado: EstadoConcierto;
    onminimizar: () => void;
    onterminar: () => void;
  }

  let { cartel, estado, onminimizar, onterminar }: Props = $props();

  const t = textosConcierto.sala;
  /** Los controles se esconden a los tres segundos y medio, como en Reproduciendo. */
  const ESCONDER_MS = 3500;
  const FUNDIDO_MS = 700;
  /** Lo más que se espera con el telón echado a que todo esté en su sitio. */
  const MONTAR_MS = 15_000;
  const ASENTAR_MS = 4000;

  let capa: HTMLDivElement;
  let lienzo: HTMLCanvasElement | undefined = $state();
  // La vista se eligió al crear el concierto; solo cambia si el 3D no arranca.
  let con3D = $state(untrack(() => estado.vista === '3d') && hay3D());
  let visibles = $state(true);
  let velo = $state(true);
  /** Las luces se apagan un momento para cambiar a quienes tocan. */
  let apagon = $state(false);
  let modo = $state<ModoCamara>(ultimoModo);
  const libre = $derived(modo === 'libre');
  /** La que iba sola hasta que la arrastraron: el botón vuelve a ella. */
  let deVuelta: ModoCamara | null = null;
  /** Cómo se mueve la cámara: se cuenta un momento, al cogerla. */
  let conAyuda = $state(false);
  let conLista = $state(false);
  let motor = $state.raw<Motor | null>(null);
  let lector = $state.raw<Lector | null>(null);

  const canciones = $derived(cancionesDe(cartel));
  const cancion = $derived(canciones[estado.indice] ?? canciones[0]);
  const acto = $derived(cartel.actos[estado.acto] ?? cartel.actos[0]);
  const pausado = $derived(!reproductor.sonando);
  const idPista = $derived(cancion?.pistaId ?? null);
  const enCancion = $derived(estado.fase === 'cancion');

  let lineas: LineaPantalla[] = [];
  let portada: HTMLImageElement | null = null;
  let reparto = $state.raw<Reparto>(NADIE);
  let recibido = 0;
  $effect(() => {
    void estado.restan;
    void estado.fase;
    recibido = performance.now();
  });

  // --- Lo de cada canción
  $effect(() => {
    const id = idPista;
    if (id === null) return;
    lector = null;
    lineas = [];
    const mia = () => idPista === id;
    void quienes(id).then(() => mia() && adelantar(id));
    void conciertoGuion(id)
      .then((g) => {
        if (mia()) sabido(g);
      })
      .catch(() => undefined);
    // Comparte lo ya pedido por la barra de reproducción.
    const previa = import('#lib/ui/reproduciendo/precarga.ts');
    void Promise.all([
      previa.then((m) => m.cargarLetra(id)).catch(() => null),
      previa.then((m) => m.cargarPreparada(id)).catch(() => null)
    ]).then(([l, p]) => {
      if (mia()) lineas = lineasDe(l, p);
    });
    void previa
      .then(async (m) => {
        const p = await m.cargarPaleta(id);
        if (mia()) m.ponerPaleta(capa, p);
      })
      .catch(() => undefined);
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.src = urlPortada('pista', id, 640);
    portada = img;
  });

  /** Llegó el guion de la canción, o aún no lo hay. */
  function sabido(g: Guion | null) {
    lector = g && new Lector(g);
    const b = montado?.[1];
    // Quienes tocan cambian entre canciones. A mitad de una, solo si aún no se sabía.
    if (!b || (formada === idPista && enCancion)) return;
    formada = g ? idPista : null;
    void formar(formacionDe(g, cancion?.caracter ?? 'animada', b, acto?.artista ?? ''));
  }
  let formada: number | null = null;
  let formacion = TODOS;

  /** Se apagan las luces un momento, y al volver están quienes tocan esta canción. */
  async function formar(que: Formacion) {
    if (igual(que, formacion)) return;
    formacion = que;
    if (velo) return motor?.formar(que);
    apagon = true;
    await new Promise((r) => setTimeout(r, FUNDIDO_MS));
    motor?.formar(formacion);
    await asentada();
    apagon = false;
  }

  /** Quién canta esta canción, además de quien da el concierto, y cuándo. */
  async function quienes(id: number) {
    const a = untrack(() => acto);
    if (!a) return;
    const r = await repartoDe(id, a.artistaId, a.artista).catch(() => null);
    if (idPista === id) reparto = r ?? NADIE;
  }
  /** Deja buscadas las fotos de la canción que viene, para que no haya que esperarlas. */
  function adelantar(id: number) {
    const todas = cartel.actos.flatMap((a) => a.canciones.map((c) => ({ a, c })));
    const sigue = todas[todas.findIndex(({ c }) => c.pistaId === id) + 1];
    if (!sigue) return;
    const { a, c } = sigue;
    void repartoDe(c.pistaId, a.artistaId, a.artista).catch(() => null);
    if (a.artistaId !== acto?.artistaId)
      void bandaDe(a.artistaId, a.artista, c.pistaId).catch(() => null);
  }
  $effect(() => motor?.invitar(reparto.invitados));

  /** Los sitios de quienes cantan en un momento; `null` si no se sabe. */
  function cantan(ms: number): number[] | null {
    if (reparto.partes.length === 0) return null;
    return reparto.partes.find((p) => ms >= p.desdeMs && ms < p.hastaMs)?.quienes ?? null;
  }

  /** Los mismos colores que en su letra; con una sola voz, el del escenario. */
  const voces = $derived.by((): Voz[] => {
    const personas = reparto.sabido?.personas ?? [];
    const css = getComputedStyle(document.documentElement);
    return personas.map((nombre, i) => ({
      nombre,
      color:
        personas.length > 1 ? css.getPropertyValue(colorDeVoz(i).slice(4, -1)).trim() || null : null
    }));
  });
  const enSitio = $derived(
    (reparto.sabido?.enSitio ?? []).map((i) => voces[i] ?? { nombre: '', color: null })
  );
  function tintesDe(verso: Cartelera['verso']): string[] {
    if (!verso || !reparto.sabido) return [];
    const quienes = quienesEntre(reparto.sabido.partes, verso.desdeMs, verso.hastaMs);
    return quienes.flatMap((i) => voces[i]?.color ?? []);
  }

  /**
   * Los primeros fotogramas suben a la gráfica todo lo que se ve y se traban: el
   * telón espera a que salgan varios seguidos a buen ritmo.
   */
  function asentada(): Promise<void> {
    return new Promise((listo) => {
      const tope = performance.now() + ASENTAR_MS;
      let antes = performance.now();
      let bien = 0;
      const mirar = (ahora: number) => {
        bien = ahora - antes < 60 ? bien + 1 : 0;
        antes = ahora;
        if (bien >= 8 || ahora > tope) listo();
        else requestAnimationFrame(mirar);
      };
      requestAnimationFrame(mirar);
    });
  }

  // --- Cada acto trae su escenario y su banda, tras un fundido
  $effect(() => {
    const a = acto;
    const m = motor;
    if (!a || !m) return;
    let vivo = true;
    velo = true;
    const espera = new Promise((r) => setTimeout(r, FUNDIDO_MS));
    void Promise.all([bandaDe(a.artistaId, a.artista, a.canciones[0]?.pistaId ?? 0), espera]).then(
      ([b]) => {
        if (!vivo) return;
        montado = [a.escenario, b];
        if (lector) sabido(lector.guion);
        m.formar(formacion);
        const listo = m.montar(a.escenario, b);
        untrack(ponerCamara);
        const tarde = new Promise<void>((r) => setTimeout(r, MONTAR_MS));
        void Promise.race([listo.then(asentada), tarde]).then(() => {
          if (vivo) velo = false;
        });
      }
    );
    return () => {
      vivo = false;
    };
  });
  let montado: [(typeof cartel.actos)[number]['escenario'], BandaConcierto] | null = null;

  $effect(() => {
    // La escena puede no estar montada aún, y la cámara, con ella.
    void [motor, modo];
    ponerCamara();
  });

  // --- El motor de la escena: el de la vista que se eligió
  $effect(() => {
    const l = lienzo;
    if (!l) return;
    let vivo = true;
    let cuadro = 0;
    let antes = 0;
    let reloj = 0;
    let mio: Motor | null = null;
    const ojo = new ResizeObserver(([e]) => {
      if (e) mio?.medir(e.contentRect.width, e.contentRect.height);
    });
    const alPerder = (e: Event) => {
      e.preventDefault();
      if (vivo) con3D = false;
    };
    const paso = (ahora: number) => {
      cuadro = requestAnimationFrame(paso);
      if (document.hidden || !mio) return;
      const quieta = pausado && !libre && ahora > camaraHasta;
      // En pausa no hay nada que mover: basta con refrescar de vez en cuando.
      if (quieta && ahora - antes < 250) return;
      const dt = Math.min(0.1, (ahora - antes) / 1000);
      const real = (ahora - antes) / 1000;
      antes = ahora;
      if (!pausado) reloj += dt;
      const c = leer(reloj, pausado ? 0 : dt);
      mio.pintar(c, cartelera(c));
      if (!pausado) seguir(mio, c, ahora, real);
    };
    const arrancar = (m: Motor) => {
      if (!vivo) return m.soltar();
      mio = m;
      m.calma = prefiereCalma();
      m.medir(l.clientWidth, l.clientHeight);
      ojo.observe(l);
      motor = m;
      cuadro = requestAnimationFrame(paso);
    };
    l.addEventListener('webglcontextlost', alPerder);
    if (con3D) {
      void import('./escena/escena')
        .then((m) => m.cargarCuerpos().then(() => m))
        .then((m) => arrancar(new m.Concierto3D(l)))
        .catch(() => {
          // El lienzo ya pidió 3D y no vale para lo demás: se cambia por otro.
          if (vivo) con3D = false;
        });
    } else void import('./mundo/mundo').then((m) => arrancar(new m.Concierto2D(l)));
    return () => {
      vivo = false;
      cancelAnimationFrame(cuadro);
      ojo.disconnect();
      l.removeEventListener('webglcontextlost', alPerder);
      motor = null;
      mio?.soltar();
    };
  });

  function leer(reloj: number, dt: number): Cuadro {
    const pasa = pausado ? 0 : (performance.now() - recibido) / 1000;
    const c = leerCuadro(
      {
        reloj,
        dt,
        t: enCancion ? reproductor.posicionAhora() : 0,
        fase: estado.fase,
        restan: Math.max(0, estado.restan - pasa),
        duracion: cancion?.duracionSeg ?? 0,
        papel: cancion?.papel ?? 'cuerpo',
        caracter: cancion?.caracter ?? 'animada',
        antes: canciones[estado.indice - 1]?.caracter ?? null,
        energiaCancion: cancion?.energia ?? 0.5
      },
      lector
    );
    if (c.toca) c.cantan = cantan(c.t * 1000);
    return c;
  }

  function cartelera(c: Cuadro): Cartelera {
    const artista = acto?.artista ?? '';
    const base = {
      artista,
      titulo: cancion?.titulo ?? '',
      aviso: '',
      verso: null,
      tintes: [],
      voces: [],
      portada,
      cuenta: null
    };
    switch (c.fase) {
      case 'cancion': {
        const verso = versoEn(c.t * 1000, lineas);
        return { ...base, verso, tintes: tintesDe(verso), voces: enSitio };
      }
      case 'apertura':
      case 'cambio':
        return { ...base, titulo: artista, artista: '', aviso: t.empieza, cuenta: c.restan };
      case 'entre':
        return { ...base, aviso: t.siguiente };
      case 'bis':
        return { ...base, titulo: t.otra };
      default:
        return { ...base, titulo: t.gracias };
    }
  }

  // --- Los móviles de la fiesta son luces del concierto
  let ultimo = '';
  let enviado = 0;
  /** Con la canción en marcha: las luces de los teléfonos y la calidad. */
  function seguir(m: Motor, c: Cuadro, ahora: number, real: number) {
    avisarMoviles(c, ahora);
    if (m.vigilar(real) && montado) void m.montar(...montado);
  }

  function avisarMoviles(c: Cuadro, ahora: number) {
    let gesto: GestoLuz = 'apagada';
    if (c.silencio) {
      // Los teléfonos también se callan.
      gesto = 'apagada';
    } else if (c.toca) {
      gesto = c.balada ? 'linterna' : c.climax && !motor?.calma ? 'destello' : 'pulso';
    } else if (c.fase === 'bis' || c.fase === 'final') gesto = 'linterna';
    const clave = `${gesto}${c.indiceMomento}${estado.indice}`;
    if (clave === ultimo && ahora - enviado < 5000) return;
    if (ahora - enviado < 700) return;
    ultimo = clave;
    enviado = ahora;
    const [color, otro] = montado?.[1].colores ?? [];
    if (!color) return;
    void conciertoLuces({
      gesto,
      color,
      otroColor: otro ?? color,
      pulsoSeg: Math.min(4, Math.max(0.2, c.duraPulso)),
      llevaSeg: Math.min(4, c.pulso * c.duraPulso)
    }).catch(() => undefined);
  }

  onMount(() => {
    // En la capa superior: tapa la barra lateral y el reproductor sin tocarlos.
    capa.showPopover();
    lienzo?.focus();
    despertar();
    const bajas = [
      alReaccionFiesta(() => motor?.animar()),
      alLlegarGuion((p) => {
        if (p !== idPista) return;
        // Con las pistas llega también quién canta cada parte.
        if (!reparto.sabido) void quienes(p);
        void conciertoGuion(p).then((g) => {
          if (g && idPista === p) sabido(g);
        });
      })
    ];
    return () => {
      clearTimeout(espera);
      clearTimeout(quitaAyuda);
      for (const b of bajas) void b.then((f) => f());
      void conciertoLuces(null).catch(() => undefined);
      if (pantalla.completa) void pantalla.alternar();
    };
  });

  let espera: ReturnType<typeof setTimeout> | undefined;
  let raton = { x: -1, y: -1 };
  function despertar() {
    visibles = true;
    clearTimeout(espera);
    espera = setTimeout(() => {
      const dentro = document.activeElement?.closest('.controles');
      if (!conLista && !dentro?.matches(':focus-visible, :has(:focus-visible)')) visibles = false;
    }, ESCONDER_MS);
  }

  const AYUDA_MS = 6000;
  /** Lo que hay que mover el puntero, en píxeles, para que cuente como arrastrar. */
  const ARRASTRE = 5;
  let quitaAyuda: ReturnType<typeof setTimeout> | undefined;
  /** Hasta cuándo se pinta a todo ritmo en pausa, mientras la cámara llega. */
  let camaraHasta = 0;
  function ponerCamara() {
    const cam = motor?.camara;
    if (!cam) return;
    cam.modo = modo;
    camaraHasta = performance.now() + 8000;
  }
  function explicarCamara() {
    conAyuda = true;
    clearTimeout(quitaAyuda);
    quitaAyuda = setTimeout(() => (conAyuda = false), AYUDA_MS);
  }
  /** Solo se cogen las que van solas: las fijas no se mueven de su sitio. */
  function cogerCamara(): boolean {
    if (libre) return true;
    if (velo || !seCoge(modo)) return false;
    deVuelta = modo;
    modo = 'libre';
    ponerCamara();
    explicarCamara();
    return true;
  }
  function otraCamara() {
    ultimoModo = modo = deVuelta ?? siguienteModo(modo);
    deVuelta = null;
    explicarCamara();
  }
  function acercar(d: number) {
    if (cogerCamara()) motor?.camara?.acercar(d);
  }

  let arrastra = $state.raw<{ x: number; y: number } | null>(null);
  function alMover(e: PointerEvent) {
    if (e.screenX === raton.x && e.screenY === raton.y) return;
    raton = { x: e.screenX, y: e.screenY };
    if (arrastra) {
      // Arrastrar la escena ya coge la cámara.
      const lejos = Math.hypot(e.clientX - arrastra.x, e.clientY - arrastra.y);
      if (!libre && lejos < ARRASTRE) return;
      cogerCamara();
      motor?.camara?.arrastrar(e.clientX - arrastra.x, e.clientY - arrastra.y);
      arrastra = { x: e.clientX, y: e.clientY };
      return;
    }
    despertar();
  }

  /** Cuánto acerca una tecla o un botón. */
  const PASO = 0.06;
  function alPulsar(e: KeyboardEvent) {
    despertar();
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      if (conLista) conLista = false;
      else if (pantalla.completa) void pantalla.alternar();
      else onminimizar();
      return;
    }
    const cam = motor?.camara;
    if (!libre || !cam || e.target instanceof HTMLInputElement) return;
    const giros: Record<string, () => void> = {
      ArrowLeft: () => cam.empujar(-1, 0),
      ArrowRight: () => cam.empujar(1, 0),
      ArrowUp: () => cam.empujar(0, -1),
      ArrowDown: () => cam.empujar(0, 1),
      '+': () => cam.acercar(-PASO),
      '=': () => cam.acercar(-PASO),
      '-': () => cam.acercar(PASO)
    };
    const giro = giros[e.key];
    if (!giro) return;
    e.preventDefault();
    e.stopPropagation();
    giro();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={capa}
  class="sala"
  class:dormida={!visibles}
  popover="manual"
  data-esquema="oscuro"
  data-contraste="normal"
  onpointermove={alMover}
  onpointerup={() => (arrastra = null)}
  onpointercancel={() => (arrastra = null)}
  onkeydown={alPulsar}
>
  {#key con3D}
    <canvas
      bind:this={lienzo}
      class:suelta={seCoge(modo)}
      class:cogida={arrastra !== null}
      tabindex="0"
      aria-label={t.nombre(
        acto?.artista ?? '',
        textosConcierto.escenarios[acto?.escenario ?? 'club']
      )}
      onpointerdown={(e) => {
        if (e.button !== 0 || !seCoge(modo)) return;
        // Así sigue aunque el puntero pase por encima de los controles.
        e.currentTarget.setPointerCapture(e.pointerId);
        arrastra = { x: e.clientX, y: e.clientY };
      }}
      onwheel={(e) => acercar(e.deltaY * 0.0007)}
      onkeydown={() => undefined}
    ></canvas>
  {/key}
  <div class="velo" class:echado={velo || apagon}>
    {#if velo}<div class="montando" class:pronto={con3D} role="status">
        <Spinner tamano={22} />{t.montando}
      </div>{/if}
  </div>

  {#if conAyuda}
    <p class="ayuda" role="status">
      {t.camaraDe[modo]}
      {#if libre}{con3D ? t.camaraAyuda : t.camaraAyuda2D}{/if}
    </p>
  {/if}
  {#if estado.subtitulo}<p class="subtitulo" aria-live="polite">{estado.subtitulo}</p>{/if}

  <div class="controles arriba">
    <div class="quien">
      <strong>{acto?.artista}</strong>
      <span>
        {textosConcierto.escenarios[acto?.escenario ?? 'club']} · {t.cancion(
          estado.indice + 1,
          estado.total
        )}
      </span>
      <span class="nota">
        {textosConcierto.vistas[con3D ? '3d' : '2d']}
      </span>
      {#if !con3D && estado.vista === '3d'}<span class="nota">{t.sencilla}</span>{/if}
      {#if enCancion && !lector}<span class="nota" role="status">{t.afinando}</span>{/if}
    </div>
    <div class="grupo">
      <button
        type="button"
        class="redondo"
        aria-label={t.minimizar}
        title={t.minimizar}
        onclick={onminimizar}
      >
        <Icon nombre="contraer" tamano={20} />
      </button>
      <button
        type="button"
        class="redondo"
        aria-label={pantalla.completa ? t.salirCompleta : t.completa}
        title={pantalla.completa ? t.salirCompleta : t.completa}
        onclick={() => void pantalla.alternar()}
      >
        <Icon
          nombre={pantalla.completa ? 'salirPantallaCompleta' : 'pantallaCompleta'}
          tamano={20}
        />
      </button>
      <button
        type="button"
        class="redondo"
        aria-label={t.terminar}
        title={t.terminar}
        onclick={onterminar}
      >
        <Icon nombre="cerrar" tamano={20} />
      </button>
    </div>
  </div>

  {#if conLista}
    <aside class="controles lista" aria-label={t.lista}>
      <header>
        <h2>{t.lista}</h2>
        <button
          type="button"
          class="redondo"
          aria-label={t.cerrarLista}
          onclick={() => (conLista = false)}
        >
          <Icon nombre="cerrar" tamano={18} />
        </button>
      </header>
      <ol>
        {#each cartel.actos as a, k (a.artistaId)}
          {@const antes = cartel.actos.slice(0, k).reduce((s, x) => s + x.canciones.length, 0)}
          {#if cartel.actos.length > 1}<li class="acto">{a.artista}</li>{/if}
          {#each a.canciones as x, i (`${x.pistaId}-${i}`)}
            <li>
              <button
                type="button"
                class:actual={antes + i === estado.indice}
                aria-current={antes + i === estado.indice ? 'true' : undefined}
                onclick={() => void conciertoIr(antes + i)}
              >
                <span>{x.titulo}</span><small>{formatoTiempo(x.duracionSeg)}</small>
              </button>
            </li>
          {/each}
        {/each}
      </ol>
    </aside>
  {/if}

  <div class="controles abajo">
    <div class="titulo" aria-live="polite">{enCancion ? cancion?.titulo : ''}</div>
    {#if enCancion}
      <div class="linea">
        <span>{formatoTiempo(reproductor.posicion)}</span>
        <input
          type="range"
          min="0"
          max={Math.max(1, reproductor.instantanea.duracionSeg)}
          step="1"
          value={reproductor.posicion}
          aria-label={t.posicion}
          aria-valuetext={formatoTiempo(reproductor.posicion)}
          onchange={(e) => void reproductor.buscar(Number(e.currentTarget.value))}
        />
        <span>{formatoTiempo(reproductor.instantanea.duracionSeg)}</span>
      </div>
    {/if}
    <div class="botonera">
      <div class="mandos">
        <Mando
          nombre={t.volumen}
          valor={reproductor.instantanea.volumen}
          inicial={1}
          onmover={(v) => void reproductor.volumen(v)}
        />
        <Mando
          nombre={t.publico}
          valor={estado.publico}
          inicial={0.6}
          onmover={(v) => void conciertoPublico(v)}
        />
      </div>
      <div class="grupo centro">
        <button
          type="button"
          class="redondo"
          aria-label={t.anterior}
          title={t.anterior}
          onclick={() => void reproductor.anterior()}><Icon nombre="anterior" tamano={22} /></button
        >
        <button
          type="button"
          class="redondo grande"
          aria-label={pausado ? t.seguir : t.pausar}
          title={pausado ? t.seguir : t.pausar}
          onclick={() => void reproductor.pausarReanudar()}
          ><Icon nombre={pausado ? 'reproducir' : 'pausa'} tamano={26} /></button
        >
        <button
          type="button"
          class="redondo"
          aria-label={t.siguienteCancion}
          title={t.siguienteCancion}
          onclick={() => void reproductor.siguiente()}
          ><Icon nombre="siguiente" tamano={22} /></button
        >
      </div>
      <div class="grupo fin">
        {#if libre}
          <button
            type="button"
            class="redondo"
            aria-label={t.alejar}
            title={t.alejar}
            onclick={() => acercar(PASO)}><Icon nombre="menos" tamano={20} /></button
          >
          <button
            type="button"
            class="redondo"
            aria-label={t.acercar}
            title={t.acercar}
            onclick={() => acercar(-PASO)}><Icon nombre="mas" tamano={20} /></button
          >
        {/if}
        <button type="button" class="ficha" title={t.camaraOtra} onclick={otraCamara}
          >{t.camara(t.camaras[modo])}</button
        >
        <button
          type="button"
          class="redondo"
          class:activa={conLista}
          aria-pressed={conLista}
          aria-label={t.lista}
          title={t.lista}
          onclick={() => (conLista = !conLista)}><Icon nombre="lista" tamano={20} /></button
        >
      </div>
    </div>
  </div>
</div>

<style>
  .sala {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: none;
    background: var(--ns-escena-fondo);
    color: var(--m3c-on-surface);
    overflow: hidden;
  }

  .sala.dormida {
    cursor: none;
  }

  canvas {
    display: block;
    width: 100%;
    height: 100%;
  }

  canvas.suelta {
    cursor: grab;
    touch-action: none;
  }

  canvas.cogida {
    cursor: grabbing;
  }

  .dormida canvas:not(.cogida) {
    cursor: none;
  }

  canvas:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: -2px;
  }

  .dormida canvas:focus-visible {
    outline-color: transparent;
  }

  .velo {
    position: absolute;
    inset: 0;
    background: var(--ns-escena-fondo);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.7s var(--ns-curva);
  }

  .velo.echado {
    opacity: 1;
  }

  /* Solo se anuncia si la espera se nota. */
  .montando {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--ns-espacio-3);
    margin: 0;
    color: var(--m3c-on-surface-variant);
    animation: aparecer 0.4s 1.1s both;
  }

  /* En 3D siempre se nota, y montar no deja pintar el aviso más tarde. */
  .montando.pronto {
    animation: aparecer 0.2s both;
  }

  @keyframes aparecer {
    from {
      opacity: 0;
    }
  }

  .controles {
    position: absolute;
    transition: opacity var(--ns-duracion-media) var(--ns-curva);
  }

  .dormida .controles {
    opacity: 0;
    pointer-events: none;
  }

  .arriba {
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
    padding: var(--ns-espacio-4) var(--ns-espacio-5) var(--ns-espacio-7);
    background: linear-gradient(var(--ns-escena-velo), transparent);
  }

  .quien {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: var(--ns-texto-sm);
  }

  .quien strong {
    overflow: hidden;
    font-size: var(--ns-texto-lg);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nota {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-xs);
  }

  .abajo {
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: var(--ns-espacio-7) var(--ns-espacio-5) var(--ns-espacio-4);
    background: linear-gradient(transparent, var(--ns-escena-velo));
  }

  .titulo {
    overflow: hidden;
    font-weight: 700;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .linea {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    font-size: var(--ns-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .linea input {
    flex: 1;
    min-width: 0;
    margin: 0;
    accent-color: var(--m3c-primary);
    cursor: pointer;
  }

  .botonera {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
    gap: var(--ns-espacio-4);
  }

  .mandos {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 9rem));
    gap: var(--ns-espacio-4);
  }

  .grupo {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .fin {
    justify-content: flex-end;
  }

  .redondo {
    display: grid;
    place-items: center;
    flex: none;
    width: 2.5rem;
    height: 2.5rem;
    padding: 0;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    cursor: pointer;
  }

  .redondo:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 14%, transparent);
  }

  .redondo.grande {
    width: 3.25rem;
    height: 3.25rem;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .ficha {
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-pleno);
    background: none;
    color: var(--m3c-on-surface);
    font-size: var(--ns-texto-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .activa {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .subtitulo,
  .ayuda {
    position: absolute;
    left: 50%;
    bottom: 11rem;
    max-width: min(46rem, 86%);
    margin: 0;
    padding: var(--ns-espacio-2) var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--ns-escena-velo);
    font-size: var(--ns-texto-lg);
    text-align: center;
    transform: translateX(-50%);
  }

  .ayuda {
    top: 5.5rem;
    bottom: auto;
    width: max-content;
    font-size: var(--ns-texto-md);
    pointer-events: none;
  }

  .lista {
    top: 5.5rem;
    right: var(--ns-espacio-5);
    bottom: 11rem;
    display: flex;
    flex-direction: column;
    width: min(22rem, calc(100% - 2 * var(--ns-espacio-5)));
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container);
    overflow: hidden;
  }

  .lista header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--ns-espacio-2) var(--ns-espacio-2) var(--ns-espacio-2) var(--ns-espacio-4);
  }

  .lista h2 {
    font-size: var(--ns-texto-md);
  }

  ol {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 0 var(--ns-espacio-2) var(--ns-espacio-2);
    list-style: none;
    overflow-y: auto;
  }

  .acto {
    padding: var(--ns-espacio-3) var(--ns-espacio-2) var(--ns-espacio-1);
    color: var(--m3c-primary);
    font-size: var(--ns-texto-sm);
    font-weight: 700;
  }

  ol button {
    display: flex;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    width: 100%;
    padding: var(--ns-espacio-2);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: none;
    font-size: var(--ns-texto-sm);
    text-align: left;
    cursor: pointer;
  }

  ol button:hover {
    background: var(--m3c-surface-container-highest);
  }

  ol button.actual {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  ol button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  :global(.carcasa:not([data-ancho='amplio'])) .mandos {
    grid-template-columns: minmax(0, 9rem);
    gap: var(--ns-espacio-1);
  }
</style>
