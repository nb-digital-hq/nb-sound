/**
 * Arrastrar una fila o una parte hasta otro lugar.
 *
 * No se usa el arrastre de HTML: la ventana recibe los archivos que se sueltan
 * para importarlos, y con eso activo Windows no entrega al webview ningún
 * arrastre propio y Linux lo entrega a medias. Con el puntero va igual en todos.
 *
 * Los lugares donde se puede soltar llevan `data-lugar` con su índice. El
 * equivalente de teclado lo pone cada vista.
 */

/** Lo que hay que mover el puntero para que no sea un clic. */
const UMBRAL = 5;
/** La franja del borde de la lista que la desplaza, y cuánto por fotograma. */
const BORDE = 36;
const PASO = 9;

interface Opciones {
  /** Dónde caería ahora: `null` si no es un lugar o si se ha terminado. */
  sobre: (lugar: number | null) => void;
  soltar: (lugar: number) => void;
  /** Lo que se desplaza al acercarse a su borde. */
  lista?: HTMLElement | undefined;
}

function lugarEn(x: number, y: number): number | null {
  const e = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-lugar]');
  return e ? Number(e.dataset.lugar) : null;
}

/** Va en `onpointerdown` de lo que se arrastra. */
export function arrastrar(inicio: PointerEvent, { sobre, soltar, lista }: Opciones) {
  if (inicio.button !== 0 || inicio.pointerType === 'touch') return;
  let [x, y] = [inicio.clientX, inicio.clientY];
  let activo = false;
  let cuadro = 0;
  const fin = new AbortController();
  const oir = { signal: fin.signal };

  const desplazar = () => {
    if (lista) {
      const r = lista.getBoundingClientRect();
      const empuje = y < r.top + BORDE ? -PASO : y > r.bottom - BORDE ? PASO : 0;
      if (empuje !== 0) {
        lista.scrollTop += empuje;
        sobre(lugarEn(x, y));
      }
    }
    cuadro = requestAnimationFrame(desplazar);
  };
  const acabar = () => {
    fin.abort();
    cancelAnimationFrame(cuadro);
    sobre(null);
  };

  window.addEventListener(
    'pointermove',
    (e) => {
      [x, y] = [e.clientX, e.clientY];
      if (!activo) {
        if (Math.hypot(x - inicio.clientX, y - inicio.clientY) < UMBRAL) return;
        activo = true;
        cuadro = requestAnimationFrame(desplazar);
      }
      sobre(lugarEn(x, y));
    },
    oir
  );
  window.addEventListener(
    'pointerup',
    () => {
      const lugar = activo ? lugarEn(x, y) : null;
      acabar();
      if (!activo) return;
      // El clic que llega tras soltar no es un clic.
      const callar = (e: Event) => e.stopPropagation();
      window.addEventListener('click', callar, { capture: true, once: true });
      setTimeout(() => window.removeEventListener('click', callar, { capture: true }));
      if (lugar !== null) soltar(lugar);
    },
    oir
  );
  window.addEventListener('pointercancel', acabar, oir);
  window.addEventListener('blur', acabar, oir);
  window.addEventListener('selectstart', (e) => e.preventDefault(), oir);
  window.addEventListener(
    'keydown',
    (e) => {
      if (e.key !== 'Escape' || !activo) return;
      e.stopPropagation();
      acabar();
    },
    { ...oir, capture: true }
  );
}
