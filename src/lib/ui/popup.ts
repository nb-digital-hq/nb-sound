import { tick } from 'svelte';

/** Geometría del viewport en píxeles CSS, incluido el zoom nativo. */
export function popupPosition(
  anchor: { left: number; right: number; top: number; bottom: number; width: number },
  naturalWidth: number,
  naturalHeight: number,
  viewportWidth: number,
  viewportHeight: number
) {
  const margin = 8;
  const gap = 4;
  const width = Math.max(
    0,
    Math.min(Math.max(anchor.width, naturalWidth, 176), viewportWidth - margin * 2)
  );
  const below = Math.max(0, viewportHeight - margin - anchor.bottom - gap);
  const above = Math.max(0, anchor.top - margin - gap);
  const upwards = below < Math.min(naturalHeight, 320) && above > below;
  const height = Math.min(
    naturalHeight,
    320,
    Math.max(0, viewportHeight - margin * 2),
    upwards ? above : below
  );
  const left = Math.max(margin, Math.min(anchor.right - width, viewportWidth - margin - width));
  const top = Math.max(
    margin,
    Math.min(
      upwards ? anchor.top - gap - height : anchor.bottom + gap,
      viewportHeight - margin - height
    )
  );
  return { left, top, width, height };
}

/**
 * La capa superior nativa es el portal: escapa de overflow, transform y contain de los padres.
 * Las opciones se miden después de renderizar; el espacio disponible limita el scroll interno.
 */
export function popup(node: HTMLElement, ancla: () => HTMLElement | null | undefined) {
  let vivo = true;
  // Las flechas se quedan en la capa del foco: el menú o el que se abrió a su lado.
  const opciones = () => {
    const activo = document.activeElement;
    const capa = (node.contains(activo) && activo?.closest('[popover]')) || node;
    return [...node.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')].filter(
      (b) => b.closest('[popover]') === capa
    );
  };
  const cerrar = () => {
    if (node.matches(':popover-open')) node.hidePopover();
  };
  const colocar = async () => {
    await tick();
    const boton = ancla();
    if (!vivo || !boton || !node.matches(':popover-open')) return;
    const interior = node.firstElementChild as HTMLElement | null;
    if (!interior) return;
    node.style.width = '';
    node.style.maxHeight = '';
    if (interior.classList.contains('menu-opciones')) interior.style.maxHeight = '';

    const p = popupPosition(
      boton.getBoundingClientRect(),
      Math.max(node.scrollWidth, interior?.scrollWidth ?? 0),
      Math.max(node.scrollHeight, interior?.scrollHeight ?? 0),
      window.innerWidth,
      window.innerHeight
    );
    Object.assign(node.style, {
      left: `${p.left}px`,
      top: `${p.top}px`,
      right: 'auto',
      bottom: 'auto',
      width: `${p.width}px`,
      maxHeight: `${p.height}px`,
      overflowY: 'auto'
    });
    if (interior) {
      interior.style.maxHeight = `${p.height}px`;
      interior.style.minWidth = '0';
      interior.style.maxWidth = '100%';
    }
    if (!node.contains(document.activeElement))
      (node.querySelector<HTMLButtonElement>('[aria-selected="true"]') ?? opciones()[0])?.focus();
  };
  const teclado = (e: KeyboardEvent) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      cerrar();
      ancla()?.focus();
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    const lista = opciones();
    const i = lista.indexOf(document.activeElement as HTMLButtonElement);
    const siguiente =
      e.key === 'Home'
        ? 0
        : e.key === 'End'
          ? lista.length - 1
          : (i + (e.key === 'ArrowDown' ? 1 : -1) + lista.length) % lista.length;
    lista[siguiente]?.focus();
  };
  const observador = new MutationObserver(() => {
    void colocar();
  });
  observador.observe(node, { childList: true, subtree: true, characterData: true });
  node.addEventListener('toggle', colocar);
  node.addEventListener('keydown', teclado, true);
  window.addEventListener('resize', cerrar);
  return {
    destroy() {
      vivo = false;
      observador.disconnect();
      node.removeEventListener('toggle', colocar);
      node.removeEventListener('keydown', teclado, true);
      window.removeEventListener('resize', cerrar);
    }
  };
}
