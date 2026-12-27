<!--
  @component
  Modo fiesta (ADR-012): las reacciones de los invitados flotan sobre la
  pantalla del anfitrión, en grande, unos segundos, y se desvanecen (como en un
  directo). No tapan nada: la capa no recibe el ratón. Cota: 24 a la vez.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { alReaccionFiesta } from '#lib/core/ipc/aparte.ts';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  const MAX = 24;
  const DURACION_MS = 3200;
  const TIPOS: { clave: 'aplauso' | 'fuego' | 'corazon' | 'risa'; icono: NombreDeIcono }[] = [
    { clave: 'aplauso', icono: 'aplauso' },
    { clave: 'fuego', icono: 'fuego' },
    { clave: 'corazon', icono: 'favorito' },
    { clave: 'risa', icono: 'risa' }
  ];

  interface Burbuja {
    id: number;
    tipo: number;
    /** Desplazamiento horizontal (rem) y vaivén, para que no salgan en fila. */
    x: number;
    vaiven: number;
    escala: number;
  }

  let burbujas = $state<Burbuja[]>([]);
  let siguiente = 0;

  function lanzar(tipo: number) {
    if (!TIPOS[tipo]) return;
    const id = siguiente++;
    const b: Burbuja = {
      id,
      tipo,
      x: Math.random() * 8 - 4,
      vaiven: (Math.random() < 0.5 ? -1 : 1) * (1 + Math.random() * 2),
      escala: 0.85 + Math.random() * 0.4
    };
    burbujas = [...burbujas.slice(-(MAX - 1)), b];
    setTimeout(() => {
      burbujas = burbujas.filter((x) => x.id !== id);
    }, DURACION_MS);
  }

  onMount(() => {
    let activo = true;
    let soltar: (() => void) | undefined;
    void alReaccionFiesta(lanzar)
      .then((fn) => {
        if (activo) soltar = fn;
        else fn();
      })
      .catch(() => {});
    return () => {
      activo = false;
      soltar?.();
    };
  });
</script>

<div class="capa" aria-hidden="true">
  {#each burbujas as b (b.id)}
    <span
      class="burbuja tipo-{TIPOS[b.tipo]?.clave}"
      style:--x={`${b.x}rem`}
      style:--vaiven={`${b.vaiven}rem`}
      style:--escala={b.escala}
      style:--duracion={`${DURACION_MS}ms`}
    >
      <Icon nombre={TIPOS[b.tipo]?.icono ?? 'favorito'} tamano={44} />
    </span>
  {/each}
</div>

<style>
  .capa {
    position: fixed;
    right: var(--ns-espacio-6, 2rem);
    bottom: 7rem;
    z-index: 55;
    width: 12rem;
    height: 60vh;
    pointer-events: none;
    overflow: visible;
  }

  .burbuja {
    position: absolute;
    bottom: 0;
    left: calc(50% + var(--x) - 2.5rem);
    display: grid;
    place-items: center;
    width: 5rem;
    height: 5rem;
    border-radius: var(--ns-radio-pleno);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-flotante);
    opacity: 0;
    animation: subir var(--duracion) var(--ns-curva, ease-out) forwards;
  }

  .tipo-aplauso {
    color: var(--m3c-tertiary);
  }

  .tipo-fuego {
    color: var(--m3c-error);
  }

  .tipo-corazon {
    color: var(--m3c-primary);
  }

  .tipo-risa {
    color: var(--m3c-secondary);
  }

  @keyframes subir {
    0% {
      opacity: 0;
      transform: translate(0, 0) scale(calc(var(--escala) * 0.4));
    }
    12% {
      opacity: 1;
      transform: translate(0, -4vh) scale(calc(var(--escala) * 1.1));
    }
    35% {
      transform: translate(var(--vaiven), -18vh) scale(var(--escala));
    }
    65% {
      opacity: 0.9;
      transform: translate(calc(var(--vaiven) * -1), -36vh) scale(var(--escala));
    }
    100% {
      opacity: 0;
      transform: translate(0, -54vh) scale(calc(var(--escala) * 0.9));
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .burbuja {
      animation: aparecer var(--duracion) linear forwards;
    }

    @keyframes aparecer {
      0%,
      100% {
        opacity: 0;
      }
      15%,
      70% {
        opacity: 1;
      }
    }
  }
</style>
