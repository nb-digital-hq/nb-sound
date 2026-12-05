/** Permite copiar y editar solo donde la interfaz lo declara. */
export function bloquearMenuWeb(evento: MouseEvent): void {
  if (
    !(evento.target instanceof Element) ||
    !evento.target.closest("input, textarea, [contenteditable='true'], [data-seleccionable='true']")
  )
    evento.preventDefault();
}
export function bloquearArrastreWeb(evento: DragEvent): void {
  evento.preventDefault();
}

/** La protección se instala también en la ventana del minirreproductor. */
export function protegerEscritorio(): () => void {
  window.addEventListener('contextmenu', bloquearMenuWeb);
  window.addEventListener('dragstart', bloquearArrastreWeb);
  return () => {
    window.removeEventListener('contextmenu', bloquearMenuWeb);
    window.removeEventListener('dragstart', bloquearArrastreWeb);
  };
}
