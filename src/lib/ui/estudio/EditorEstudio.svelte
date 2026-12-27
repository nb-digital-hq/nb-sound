<!--
  @component
  El editor: una canción abierta en pistas, con su estructura, su mezcla y sus
  efectos. Se oye mientras se cambia; la original no se toca.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import { sitioDeLaBarra } from '#lib/core/barraPropia.svelte.ts';
  import {
    alAbrirLaMesa,
    alExportar,
    type Cadena,
    estudioEstilos,
    estudioExportar,
    estudioExportarCancelar,
    estudioGuardar,
    type EstiloEstudio,
    type Formato,
    type Receta,
    versionesPedir
  } from '#lib/core/ipc/estudio.ts';
  import { NsError, urlPortada } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import BarraEditor from './BarraEditor.svelte';
  import {
    alPulsoEn,
    corta,
    cortar,
    entera,
    inicioDe,
    mover,
    porSecciones,
    quitar,
    repetir
  } from './edicion.ts';
  import { cadenaVacia, editor, type NombrePista, PISTAS } from './editor.svelte.ts';
  import ElegirCancion from './ElegirCancion.svelte';
  import { estudio } from './estado.svelte.ts';
  import LineaTiempo from './LineaTiempo.svelte';
  import Mando from './Mando.svelte';
  import MandosCadena from './MandosCadena.svelte';

  const t = textosEstudio.editor;
  /** A lo que aspira la versión corta. */
  const CORTA = 150;

  let zoom = $state(0);
  let compas = $state(true);
  let efectosDe = $state<NombrePista | 'todo' | null>(null);
  let nombre = $state('');
  let estilos = $state<EstiloEstudio[]>([]);
  let exportando = $state<number | null>(null);
  let guardando = $state(false);

  const e = $derived(editor.edicion);
  const r = $derived(e.receta);
  const elegido = $derived(editor.elegido);
  const secciones = $derived(editor.estructura?.secciones ?? []);
  const versionCorta = $derived(corta(secciones, editor.proyecto?.segundos ?? 0, CORTA));
  const conPulso = $derived(Boolean(editor.estructura?.bpm));
  const conPistas = $derived(editor.proyecto?.conPistas ?? false);

  $effect(() => {
    const quitarAvisos = [
      alAbrirLaMesa((p) => (editor.avance = p)),
      alExportar((p) => {
        if (exportando !== null) exportando = p;
      })
    ];
    // Al volver, la canción se carga otra vez con la edición como estaba.
    // Solo al entrar: abrir cambia lo mismo que mira.
    untrack(() => {
      if (editor.pista && !editor.proyecto && !editor.abriendo) void editor.abrir(editor.pista);
    });
    return () => {
      for (const q of quitarAvisos) void q.then((f) => f());
      editor.soltar();
    };
  });

  // Con una canción abierta, la barra de abajo es la de la edición. Al salir de la
  // vista o cerrar la canción vuelve la de siempre.
  $effect(() => {
    if (!editor.pista || editor.fallo) return;
    sitioDeLaBarra.puesta = {
      componente: BarraEditor,
      pausar: () => void editor.tocar(!editor.sonando)
    };
    return () => (sitioDeLaBarra.puesta = null);
  });

  $effect(() => {
    void estudioEstilos(editor.pista?.id ?? null)
      .then((x) => (estilos = x))
      .catch(() => undefined);
  });

  function aqui() {
    const seg = editor.posicion;
    const i = editor.estructura;
    return compas && i ? alPulsoEn(e.tramos, seg, i.bpm, i.primerPulsoSeg) : seg;
  }

  function partir() {
    editor.cambiar({ tramos: cortar(e.tramos, aqui()) });
  }

  function enParte(hacer: (i: number) => void) {
    if (elegido !== null) hacer(elegido);
  }

  function moverParte(d: number) {
    enParte((i) => {
      const a = i + d;
      if (a < 0 || a >= e.tramos.length) return;
      editor.cambiar({ tramos: mover(e.tramos, i, a) });
      editor.elegir(a);
    });
  }

  function alternar(donde: 'calladas' | 'solas', p: NombrePista) {
    const lista = e[donde];
    editor.cambiar({ [donde]: lista.includes(p) ? lista.filter((x) => x !== p) : [...lista, p] });
  }

  function ajustarPista(p: NombrePista, cambio: Partial<Receta['pistas']['voz']>, clave: string) {
    editor.ajustar(
      { pistas: { ...r.pistas, [p]: { ...r.pistas[p], ...cambio } } },
      `${p}-${clave}`
    );
  }

  const cadenaAbierta = $derived(
    efectosDe === null
      ? null
      : efectosDe === 'todo'
        ? r.cadena
        : (r.pistas[efectosDe].cadena ?? cadenaVacia())
  );

  function ajustarCadena(cambio: Partial<Cadena>) {
    if (efectosDe === null || !cadenaAbierta) return;
    const cadena = { ...cadenaAbierta, ...cambio };
    const clave = Object.keys(cambio).join();
    if (efectosDe === 'todo') editor.ajustar({ cadena }, `todo-${clave}`);
    else ajustarPista(efectosDe, { cadena }, clave);
  }

  const partidas = $derived([
    { valor: '', etiqueta: t.partida },
    ...estilos
      .filter((x) => x.disponible)
      .map((x) => ({ valor: x.estilo as string, etiqueta: textosEstudio.estilos[x.estilo] })),
    ...(estudio.datos?.recetas ?? []).map((g) => ({ valor: `g${g.id}`, etiqueta: g.nombre }))
  ]);

  function partirDe(valor: string) {
    const receta =
      estilos.find((x) => x.estilo === valor)?.receta ??
      estudio.datos?.recetas.find((g) => `g${g.id}` === valor)?.datos;
    if (!receta) return;
    editor.cambiar({ receta: { ...receta, tramos: [] }, calladas: [], solas: [] });
    nombre = partidas.find((p) => p.valor === valor)?.etiqueta ?? nombre;
  }

  const elNombre = () => nombre.trim() || t.miVersion;

  async function guardar() {
    const p = editor.pista;
    if (!p || guardando) return;
    guardando = true;
    try {
      await versionesPedir([p.id], elNombre(), { receta: editor.receta });
      notificar.exito(textosEstudio.versiones.pedida(`${p.titulo} (${elNombre()})`));
    } catch {
      notificar.error(textosEstudio.versiones.error);
    } finally {
      guardando = false;
    }
  }

  async function guardarEstilo() {
    try {
      // Los cortes son de esta canción; el estilo sirve para cualquiera.
      const datos = { ...editor.receta, tramos: [] };
      await estudioGuardar(elNombre(), { tipo: 'receta', datos });
      await estudio.recargarGuardados();
      notificar.exito(t.estiloGuardado(elNombre()));
    } catch {
      notificar.error(textosEstudio.sonido.error);
    }
  }

  async function exportar(formato: Formato) {
    const p = editor.pista;
    if (!p || exportando !== null) return;
    exportando = 0;
    try {
      if (await estudioExportar(p.id, nombre.trim(), editor.receta, formato)) {
        notificar.exito(t.exportada);
      }
    } catch (causa) {
      const codigo = causa instanceof NsError ? causa.code : null;
      if (codigo === 'PATH_NOT_ALLOWED') notificar.error(t.enMusica);
      else if (codigo !== 'CANCELLED') notificar.error(t.noExporta);
    } finally {
      exportando = null;
    }
  }

  function teclear(ev: KeyboardEvent) {
    const en = ev.target as HTMLElement;
    if (en.closest('input:not([type="range"]), textarea, select')) return;
    const mando = ev.ctrlKey || ev.metaKey;
    const tecla = ev.key.toLowerCase();
    if (mando && tecla === 'z' && ev.shiftKey) editor.rehacer();
    else if (mando && tecla === 'z') editor.deshacer();
    else if (mando && tecla === 'y') editor.rehacer();
    else if (mando) return;
    else if (tecla === ' ' && !en.closest('button')) void editor.tocar(!editor.sonando);
    else if (tecla === 'c') partir();
    else if (tecla === 'delete' && !en.closest('input')) {
      enParte((i) => editor.cambiar({ tramos: quitar(e.tramos, i) }));
    } else return;
    ev.preventDefault();
    ev.stopPropagation();
  }

  const lado = (v: number) => {
    const p = Math.round(Math.abs(v) * 100);
    return p === 0 ? t.centro : v < 0 ? t.izquierda(p) : t.derecha(p);
  };
</script>

{#snippet boton(
  icono: NombreDeIcono,
  texto: string,
  hacer: () => void,
  no = false,
  puesto?: boolean
)}
  <button
    type="button"
    class="icono"
    disabled={no}
    aria-label={texto}
    title={texto}
    aria-pressed={puesto}
    onclick={hacer}
  >
    <Icon nombre={icono} tamano={18} />
  </button>
{/snippet}

{#if !editor.pista}
  <section class="hueco">
    <h2>{t.elige}</h2>
    <ElegirCancion
      soloOriginales
      onelegir={(p) => {
        nombre = '';
        void editor.abrir(p);
      }}
    />
  </section>
{:else}
  {@const p = editor.pista}
  <!-- Los atajos valen con el foco en cualquier parte del editor. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section class="editor" aria-label={textosEstudio.pestanas.editor} onkeydown={teclear}>
    <div class="cancion">
      <img src={urlPortada('pista', p.id, 128)} alt="" width="56" height="56" />
      <span class="datos"><strong>{p.titulo}</strong><small>{p.artista}</small></span>
      {@render boton('cerrar', t.cerrar, () => editor.cerrar())}
    </div>

    {#if editor.fallo}
      <p>{t.noAbre}</p>
    {:else if !editor.proyecto}
      <div class="abriendo" role="status">
        <span>
          {editor.avance > 0 ? t.separando(Math.round(editor.avance * 100)) : t.abriendo}
        </span>
        <progress max="1" value={editor.avance > 0 ? editor.avance : undefined}></progress>
      </div>
    {:else}
      {#if !conPistas}<p>{t.sinPistas}</p>{/if}
      <div class="barra">
        {@render boton('deshacer', t.deshacer, () => editor.deshacer(), !editor.puedeDeshacer)}
        {@render boton('rehacer', t.rehacer, () => editor.rehacer(), !editor.puedeRehacer)}
        <span class="raya"></span>
        {@render boton('cortar', t.cortar, partir)}
        {@render boton(
          'copiar',
          t.repetirParte,
          () => enParte((i) => editor.cambiar({ tramos: repetir(e.tramos, i) })),
          elegido === null
        )}
        {@render boton('izquierda', t.antes, () => moverParte(-1), !elegido)}
        {@render boton(
          'derecha',
          t.despues,
          () => moverParte(1),
          elegido === null || elegido >= e.tramos.length - 1
        )}
        {@render boton(
          'borrar',
          t.quitarParte,
          () => enParte((i) => editor.cambiar({ tramos: quitar(e.tramos, i) })),
          elegido === null || e.tramos.length <= 1
        )}
        <div class="acercar">
          <Mando
            nombre={t.zoom}
            valor={zoom}
            max={6}
            texto={(v) => `${Math.round(2 ** v * 100)} %`}
            onmover={(v) => (zoom = v)}
          />
        </div>
      </div>

      <div class="mesa" class:sola={!conPistas}>
        {#if conPistas}
          <div class="mandos">
            {#each PISTAS as k (k)}
              {@const a = r.pistas[k]}
              <div class="pista">
                <span class="titulo">
                  <strong>{t.pistas[k]}</strong>
                  <button
                    type="button"
                    class="mini"
                    aria-pressed={e.calladas.includes(k)}
                    aria-label={t.callar(t.pistas[k])}
                    title={t.callar(t.pistas[k])}
                    onclick={() => alternar('calladas', k)}
                  >
                    <Icon nombre="silencio" tamano={14} />
                  </button>
                  <button
                    type="button"
                    class="mini"
                    aria-pressed={e.solas.includes(k)}
                    aria-label={t.sola(t.pistas[k])}
                    title={t.sola(t.pistas[k])}
                    onclick={() => alternar('solas', k)}>{t.soloCorto}</button
                  >
                  <button
                    type="button"
                    class="mini"
                    class:con={a.cadena !== null}
                    aria-pressed={efectosDe === k}
                    aria-label={t.efectos(t.pistas[k])}
                    title={t.efectos(t.pistas[k])}
                    onclick={() => (efectosDe = efectosDe === k ? null : k)}
                  >
                    <Icon nombre="ecualizador" tamano={14} />
                  </button>
                </span>
                <span class="niveles">
                  <input
                    type="range"
                    min="0"
                    max="2"
                    step="0.01"
                    value={a.volumen}
                    aria-label="{t.volumen}: {t.pistas[k]}"
                    title="{t.volumen}: {Math.round(a.volumen * 100)} %"
                    oninput={(ev) =>
                      ajustarPista(k, { volumen: Number(ev.currentTarget.value) }, 'volumen')}
                    onchange={() => editor.soltarMando()}
                  />
                  <input
                    type="range"
                    min="-1"
                    max="1"
                    step="0.02"
                    value={a.paneo}
                    aria-label="{t.paneo}: {t.pistas[k]}"
                    aria-valuetext={lado(a.paneo)}
                    title="{t.paneo}: {lado(a.paneo)}"
                    oninput={(ev) =>
                      ajustarPista(k, { paneo: Number(ev.currentTarget.value) }, 'paneo')}
                    onchange={() => editor.soltarMando()}
                  />
                </span>
              </div>
            {/each}
          </div>
        {/if}
        <LineaTiempo zoom={2 ** zoom} />
      </div>

      <div class="chips">
        <button
          type="button"
          class="chip"
          disabled={secciones.length < 2}
          onclick={() =>
            editor.cambiar({ tramos: porSecciones(secciones, editor.proyecto?.segundos ?? 0) })}
          >{t.secciones}</button
        >
        <button
          type="button"
          class="chip"
          disabled={!versionCorta}
          title={versionCorta ? t.cortaAyuda : t.noCorta}
          onclick={() => {
            if (versionCorta) editor.cambiar({ tramos: versionCorta });
          }}>{t.corta}</button
        >
        <button
          type="button"
          class="chip"
          onclick={() => editor.cambiar({ tramos: entera(editor.proyecto?.segundos ?? 0) })}
          >{t.entera}</button
        >
        <button
          type="button"
          class="chip"
          aria-pressed={compas && conPulso}
          disabled={!conPulso}
          title={conPulso ? t.alPulsoAyuda : t.sinPulso}
          onclick={() => (compas = !compas)}>{t.alPulso}</button
        >
        <button
          type="button"
          class="chip"
          aria-pressed={efectosDe === 'todo'}
          onclick={() => (efectosDe = efectosDe === 'todo' ? null : 'todo')}
        >
          <Icon nombre="ecualizador" tamano={16} />{t.efectos(t.todo)}
        </button>
        <MenuSelector
          compacto
          controlado
          ariaLabel={t.partida}
          opciones={partidas}
          valor=""
          onchange={partirDe}
        />
      </div>

      {#if cadenaAbierta && efectosDe}
        <h2>{t.efectos(efectosDe === 'todo' ? t.todo : t.pistas[efectosDe])}</h2>
        <MandosCadena cadena={cadenaAbierta} onajustar={ajustarCadena} />
      {/if}

      <div class="tarjeta">
        <h2>{t.ritmo}</h2>
        <div class="rejilla">
          <Mando
            nombre={t.tempo}
            valor={r.tempo}
            min={0.5}
            max={2}
            inicial={1}
            onmover={(tempo) => editor.ajustar({ tempo }, 'tempo')}
          />
          <Mando
            nombre={t.tono}
            valor={r.semitonos}
            min={-12}
            max={12}
            paso={1}
            texto={t.semitonos}
            onmover={(semitonos) => editor.ajustar({ semitonos }, 'semitonos')}
          />
          <Mando
            nombre={t.velocidad}
            valor={r.velocidad}
            min={0.5}
            max={2}
            inicial={1}
            onmover={(velocidad) => editor.ajustar({ velocidad }, 'velocidad')}
          />
          <Mando
            nombre={t.entrada}
            valor={r.fundidoEntrada}
            max={30}
            paso={0.5}
            texto={(v) => t.segundos(v.toFixed(1))}
            onmover={(fundidoEntrada) => editor.ajustar({ fundidoEntrada }, 'entrada')}
          />
          <Mando
            nombre={t.salida}
            valor={r.fundidoSalida}
            max={30}
            paso={0.5}
            texto={(v) => t.segundos(v.toFixed(1))}
            onmover={(fundidoSalida) => editor.ajustar({ fundidoSalida }, 'salida')}
          />
          {#if conPistas}
            <Mando
              nombre={t.publico}
              valor={r.publico}
              onmover={(publico) => editor.ajustar({ publico }, 'publico')}
            />
          {/if}
        </div>
        <button
          type="button"
          class="chip"
          aria-pressed={r.conservarVoz}
          onclick={() => editor.ajustar({ conservarVoz: !r.conservarVoz })}>{t.conservarVoz}</button
        >
      </div>

      <div class="salida">
        <input
          class="campo"
          bind:value={nombre}
          maxlength="60"
          placeholder={t.nombre}
          aria-label={t.nombre}
        />
        <button
          type="button"
          class="chip principal"
          disabled={guardando}
          onclick={() => void guardar()}
        >
          <Icon nombre="biblioteca" tamano={16} />{t.guardar}
        </button>
        <button type="button" class="chip" onclick={() => void guardarEstilo()}>
          {t.guardarEstilo}
        </button>
        {#if exportando === null}
          <button type="button" class="chip" onclick={() => void exportar('flac')}>
            <Icon nombre="exportar" tamano={16} />{t.exportar('FLAC')}
          </button>
          <button type="button" class="chip" onclick={() => void exportar('wav')}>
            <Icon nombre="exportar" tamano={16} />{t.exportar('WAV')}
          </button>
          <button type="button" class="chip" onclick={() => void exportar('opus')}>
            <Icon nombre="exportar" tamano={16} />{t.exportar('Opus')}
          </button>
        {:else}
          <span role="status">{t.exportando(Math.round(exportando * 100))}</span>
          <button
            type="button"
            class="chip"
            onclick={() => void estudioExportarCancelar().catch(() => undefined)}
          >
            {textosEstudio.versiones.cancelar}
          </button>
        {/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  .hueco,
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    min-width: 0;
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  .cancion,
  .barra,
  .chips,
  .salida {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-2);
  }

  .barra,
  .chips,
  .salida {
    flex-wrap: wrap;
  }

  img {
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    object-fit: cover;
  }

  .datos {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .datos strong,
  .datos small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .abriendo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    font-size: var(--ns-texto-sm);
  }

  progress {
    width: 100%;
    height: 0.375rem;
    accent-color: var(--m3c-primary);
  }

  .raya {
    width: 1px;
    height: 1.5rem;
    background: var(--m3c-outline-variant);
  }

  .acercar {
    width: 10rem;
    margin-left: auto;
  }

  .mesa {
    display: grid;
    grid-template-columns: 13rem minmax(0, 1fr);
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .mesa.sola {
    grid-template-columns: minmax(0, 1fr);
  }

  /* Cada pista queda a la altura de su onda: la regla y las partes van encima. */
  .mandos {
    padding-top: 3.25rem;
  }

  .pista {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--ns-espacio-1);
    height: 56px;
  }

  .titulo,
  .niveles {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-1);
  }

  .titulo strong {
    flex: 1 1 auto;
    overflow: hidden;
    font-size: var(--ns-texto-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .niveles input {
    min-width: 0;
    margin: 0;
    accent-color: var(--m3c-primary);
  }

  .niveles input:first-child {
    flex: 2 1 0;
  }

  .niveles input:last-child {
    flex: 1 1 0;
  }

  .mini {
    display: inline-grid;
    place-items: center;
    min-width: 1.5rem;
    height: 1.5rem;
    padding: 0 var(--ns-espacio-1);
    border: none;
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--ns-texto-xs);
    font-weight: 700;
    cursor: pointer;
  }

  .mini.con {
    color: var(--m3c-primary);
  }

  .icono {
    display: inline-grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: none;
    border-radius: var(--ns-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    cursor: pointer;
  }

  .icono:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--ns-espacio-2);
    align-self: flex-start;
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

  .chip:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
  }

  .chip[aria-pressed='true'],
  .icono[aria-pressed='true'],
  .mini[aria-pressed='true'],
  .chip.principal {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  /* Relleno también al pasar por encima: si no, el texto deja de leerse. */
  .chip.principal:hover:not(:disabled) {
    background: var(--m3c-primary);
    filter: brightness(1.06);
  }

  :disabled {
    opacity: 0.45;
    cursor: default;
  }

  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: var(--ns-espacio-4);
  }

  .campo {
    flex: 1 1 9rem;
    height: 2.25rem;
    padding: 0 var(--ns-espacio-3);
    border: 1px solid var(--m3c-outline);
    border-radius: var(--ns-radio-sm);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  @container carcasa (max-width: 60rem) {
    .mesa {
      grid-template-columns: 9rem minmax(0, 1fr);
    }

    .acercar {
      margin-left: 0;
    }
  }
</style>
