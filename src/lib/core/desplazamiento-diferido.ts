/**
 * La acción de `desplazamiento.ts`, cargada aparte: la carcasa y las listas del
 * arranque la usan, y el presupuesto de arranque (`check-paquete`) no tiene sitio
 * para ella. Llega tras el primer pintado; hasta entonces no hay nada que recordar.
 */
type Accion = { update(clave: string | null): void; destroy(): void };

export function recordarDesplazamiento(nodo: HTMLElement, clave: string | null): Accion {
  let actual = clave;
  let vivo = true;
  let accion: Accion | undefined;
  void import('./desplazamiento.ts').then((m) => {
    if (vivo) accion = m.recordarDesplazamiento(nodo, actual);
  });
  return {
    update(nueva) {
      actual = nueva;
      accion?.update(nueva);
    },
    destroy() {
      vivo = false;
      accion?.destroy();
    }
  };
}
