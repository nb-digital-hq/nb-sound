<!--
  @component
  Qué sonido se pone solo: uno para cada salida (auriculares, altavoces) y otro para
  cada género. Si coinciden, manda el género.
-->
<script lang="ts">
  import { type ClaseRegla, estudioRegla, type SonidoDeRegla } from '#lib/core/ipc/estudio.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { estudio } from './estado.svelte.ts';

  const t = textosEstudio.reglas;
  const NINGUNA = 'ninguna';
  const ORIGINAL = 'original';

  const reglas = $derived(estudio.reglas);

  const opciones = $derived([
    { valor: NINGUNA, etiqueta: t.ninguna },
    { valor: ORIGINAL, etiqueta: textosEstudio.sonido.original },
    ...(estudio.datos?.fabrica ?? []).map((f) => ({
      valor: `b${f.base}`,
      etiqueta: textosEstudio.bases[f.base]
    })),
    ...(estudio.datos?.sonidos ?? []).map((g) => ({ valor: `g${g.id}`, etiqueta: g.nombre }))
  ]);

  const deSonido = (s: SonidoDeRegla | undefined) => {
    if (!s) return NINGUNA;
    if (s.guardado !== null) return `g${s.guardado}`;
    return s.base ? `b${s.base}` : ORIGINAL;
  };

  /** Todas las que se conocen, conectadas o no: se preparan antes de usarlas. */
  const salidas = $derived(
    (reglas?.salidas ?? []).map((s) => ({
      ...s,
      donde:
        s.clave === reglas?.salida?.clave ? t.puesta : s.conectada ? t.conectada : t.noConectada,
      sonido: reglas?.reglas.find((r) => r.clase === 'salida' && r.clave === s.clave)?.sonido
    }))
  );

  const generos = $derived(
    (reglas?.generos ?? []).map((clave) => ({
      clave,
      sonido: reglas?.reglas.find((r) => r.clase === 'genero' && r.clave === clave)?.sonido
    }))
  );

  async function fijar(clase: ClaseRegla, clave: string, valor: string) {
    const fabrica = estudio.datos?.fabrica.find((f) => `b${f.base}` === valor);
    const propio = estudio.datos?.sonidos.find((g) => `g${g.id}` === valor);
    const sonido =
      valor === NINGUNA ? null : { base: fabrica?.base ?? null, guardado: propio?.id ?? null };
    try {
      await estudioRegla(clase, clave, sonido);
      // Un sonido automático solo se oye con el interruptor de arriba encendido.
      if (sonido && !estudio.sonido?.encendido) estudio.poner({ encendido: true });
      await estudio.recargarReglas();
    } catch {
      notificar.error(textosEstudio.sonido.error);
    }
  }
</script>

{#if reglas}
  <section aria-labelledby="t-reglas">
    <h2 id="t-reglas">{t.titulo}</h2>
    <p>{t.ayuda}</p>
    {#if salidas.length > 0}
      <h3>{t.salidas}</h3>
      <p>{t.salidasAyuda}</p>
      <ul>
        {#each salidas as s (s.clave)}
          <li>
            <Icon nombre="volumen" tamano={18} />
            <span class="nombre">{s.nombre}<small>{s.donde}</small></span>
            <MenuSelector
              compacto
              controlado
              ariaLabel={t.sonidoDe(s.nombre)}
              {opciones}
              valor={deSonido(s.sonido)}
              onchange={(v) => void fijar('salida', s.clave, v)}
            />
          </li>
        {/each}
      </ul>
    {/if}
    <h3>{t.generos}</h3>
    <ul class="rejilla">
      {#each generos as g (g.clave)}
        {@const nombre = t.genero[g.clave as keyof typeof t.genero]}
        <li>
          <span class="nombre">
            {nombre}{#if reglas.genero === g.clave}<small>{t.suena}</small>{/if}
          </span>
          <MenuSelector
            compacto
            controlado
            ariaLabel={t.sonidoDe(nombre)}
            {opciones}
            valor={deSonido(g.sonido)}
            onchange={(v) => void fijar('genero', g.clave, v)}
          />
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
  }

  h2,
  h3,
  p,
  ul {
    margin: 0;
  }

  h2 {
    font-size: var(--ns-texto-lg);
  }

  h3 {
    font-size: var(--ns-texto-md);
  }

  p,
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-2);
    padding: 0;
    list-style: none;
  }

  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--ns-espacio-3);
    min-width: 0;
    padding: var(--ns-espacio-2) var(--ns-espacio-3);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  .nombre {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
