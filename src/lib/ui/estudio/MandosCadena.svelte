<!--
  @component
  Los mandos de una cadena de efectos: realce, espacio y carácter. Los usan el
  sonido en directo y cada pista del editor.
-->
<script lang="ts">
  import type { Cadena, ModoEspacio, TipoSala } from '#lib/core/ipc/estudio.ts';
  import { textosEstudio } from '#lib/i18n/estudio.ts';
  import MenuSelector from '#lib/ui/MenuSelector.svelte';

  import { textoDb } from './curva.ts';
  import Mando from './Mando.svelte';

  interface Props {
    cadena: Cadena;
    apagada?: boolean;
    onajustar: (cambio: Partial<Cadena>) => void;
  }

  let { cadena: c, apagada = false, onajustar }: Props = $props();

  const t = textosEstudio;
  const id = $props.id();
  const REALCE = ['graves', 'claridad', 'pegada'] as const;
  const CARACTER = ['cinta', 'vaiven', 'crujido', 'soplo', 'grano'] as const;

  const opciones = <T extends string>(o: Record<T, string>) =>
    (Object.keys(o) as T[]).map((valor) => ({ valor, etiqueta: o[valor] }));
  const espacios = $derived(opciones<ModoEspacio>(t.espacios));
  const salas = $derived(opciones<TipoSala>(t.salas));
</script>

<div class="grupos" class:apagada>
  <section aria-labelledby="{id}-realce">
    <h2 id="{id}-realce">{t.mandos.realce}</h2>
    {#each REALCE as k (k)}
      <Mando nombre={t.mandos[k]} valor={c[k]} onmover={(v) => onajustar({ [k]: v })} />
    {/each}
    <Mando
      nombre={t.mandos.anchura}
      valor={c.anchura}
      max={2}
      inicial={1}
      onmover={(anchura) => onajustar({ anchura })}
    />
    <Mando
      nombre={t.ecualizador.entrada}
      valor={c.entradaDb}
      min={-24}
      max={24}
      paso={0.1}
      texto={textoDb}
      onmover={(entradaDb) => onajustar({ entradaDb })}
    />
  </section>
  <section aria-labelledby="{id}-espacio">
    <h2 id="{id}-espacio">{t.mandos.espacio}</h2>
    <div class="opcion">
      <span>{t.mandos.auriculares}</span>
      <MenuSelector
        compacto
        controlado
        ariaLabel={t.mandos.auriculares}
        opciones={espacios}
        valor={c.espacio}
        onchange={(espacio) => onajustar({ espacio })}
      />
    </div>
    <Mando
      nombre={t.mandos.cantidad}
      valor={c.espacioCantidad}
      inicial={1}
      deshabilitado={c.espacio === 'apagado'}
      onmover={(espacioCantidad) => onajustar({ espacioCantidad })}
    />
    <div class="opcion">
      <span>{t.mandos.sala}</span>
      <MenuSelector
        compacto
        controlado
        ariaLabel={t.mandos.sala}
        opciones={salas}
        valor={c.sala}
        onchange={(sala) => onajustar({ sala })}
      />
    </div>
    <Mando
      nombre={t.mandos.ambiente}
      valor={c.ambiente}
      onmover={(ambiente) => onajustar({ ambiente })}
    />
  </section>
  <section aria-labelledby="{id}-caracter">
    <h2 id="{id}-caracter">{t.mandos.caracter}</h2>
    {#each CARACTER as k (k)}
      <Mando nombre={t.mandos[k]} valor={c[k]} onmover={(v) => onajustar({ [k]: v })} />
    {/each}
  </section>
</div>

<style>
  .grupos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
    gap: var(--ns-espacio-3);
  }

  .apagada {
    opacity: 0.6;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-4);
    border-radius: var(--ns-radio-md);
    background: var(--m3c-surface-container);
  }

  h2 {
    margin: 0;
    font-size: var(--ns-texto-lg);
  }

  .opcion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-3);
    font-size: var(--ns-texto-sm);
  }
</style>
