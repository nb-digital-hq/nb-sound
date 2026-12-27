<!--
  @component
  Quien se está vistiendo, en vivo y en la vista en que saldrá: en 3D se gira y en 2D
  se le da la vuelta.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import type { MusicoEscena, VistaConcierto } from '#lib/bindings/index.ts';
  import { textosConcierto } from '#lib/i18n/concierto.ts';

  import { prefiereCalma } from '../motor';

  interface Props {
    musico: MusicoEscena | null;
    luz: string;
    vista: VistaConcierto;
  }

  let { musico, luz, vista }: Props = $props();

  const t = textosConcierto.banda;
  interface Prueba {
    vestir(m: MusicoEscena, luz: string): void;
    pintar(dt: number, quieto: boolean): void;
    girar(x: number): void;
    medir(ancho: number, alto: number): void;
    soltar(): void;
  }

  let lienzo: HTMLCanvasElement;
  let prueba = $state.raw<Prueba | null>(null);

  async function preparar(): Promise<Prueba> {
    if (vista === '3d') {
      const m = await import('../escena/probador');
      await m.cargarCuerpos();
      const p = new m.Probador(lienzo);
      return {
        vestir: (q, l) => p.vestir(q, l),
        pintar: (dt, quieto) => p.pintar(dt, quieto),
        girar: (x) => (p.giro += x),
        medir: (w, h) => p.medir(w, h),
        soltar: () => p.soltar()
      };
    }
    const m = await import('../mundo/probador');
    const p = new m.Probador2D(lienzo);
    let suma = 0;
    return {
      vestir: (q, l) => p.vestir(q, l),
      pintar: (dt, quieto) => p.pintar(dt, quieto),
      girar: (x) => {
        suma += x;
        if (Math.abs(suma) < 0.19) return;
        p.espalda = !p.espalda;
        suma = 0;
      },
      medir: () => undefined,
      soltar: () => undefined
    };
  }

  onMount(() => {
    let vivo = true;
    let cuadro = 0;
    let antes = performance.now();
    let mia: Prueba | null = null;
    const calma = prefiereCalma();
    const ojo = new ResizeObserver(
      ([e]) => e && mia?.medir(e.contentRect.width, e.contentRect.height)
    );
    void preparar()
      .then((p) => {
        if (!vivo) return p.soltar();
        mia = prueba = p;
        ojo.observe(lienzo);
        p.medir(lienzo.clientWidth, lienzo.clientHeight);
        const paso = (ahora: number) => {
          if (!document.hidden) p.pintar(Math.min(0.1, (ahora - antes) / 1000), calma);
          antes = ahora;
          cuadro = requestAnimationFrame(paso);
        };
        cuadro = requestAnimationFrame(paso);
      })
      .catch(() => undefined);
    return () => {
      vivo = false;
      cancelAnimationFrame(cuadro);
      ojo.disconnect();
      mia?.soltar();
    };
  });

  $effect(() => {
    if (prueba && musico) prueba.vestir($state.snapshot(musico), luz);
  });

  const ayuda = $derived(vista === '3d' ? t.girar : t.voltear);
  let arrastra: number | null = null;
</script>

<div class="espejo">
  <canvas
    bind:this={lienzo}
    class:vacio={!musico}
    class:pixeles={vista === '2d'}
    tabindex={musico ? 0 : -1}
    aria-label={ayuda}
    title={ayuda}
    onkeydown={(e) => {
      const hacia = { ArrowLeft: -0.2, ArrowRight: 0.2 }[e.key];
      if (!hacia) return;
      e.preventDefault();
      prueba?.girar(hacia);
    }}
    onpointerdown={(e) => {
      if (vista === '2d') return prueba?.girar(1);
      arrastra = e.clientX;
      e.currentTarget.setPointerCapture(e.pointerId);
    }}
    onpointermove={(e) => {
      if (arrastra === null) return;
      prueba?.girar((e.clientX - arrastra) * 0.01);
      arrastra = e.clientX;
    }}
    onpointerup={() => (arrastra = null)}
  ></canvas>
</div>

<style>
  .espejo {
    position: relative;
    min-height: 0;
    border-radius: var(--ns-radio-lg);
    background: var(--m3c-surface-container-lowest);
    overflow: hidden;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    cursor: grab;
    touch-action: none;
  }

  canvas.pixeles {
    object-fit: contain;
    image-rendering: pixelated;
    cursor: pointer;
  }

  canvas.vacio {
    visibility: hidden;
  }
</style>
