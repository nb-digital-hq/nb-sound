import { parseDesignStyle } from './base/contrato';

/** Los dos ejes son independientes: el papel pertenece al tema y la geometría al lenguaje. */
export function aplicarLenguaje(raiz: HTMLElement, lenguaje: unknown, papel: unknown): void {
  raiz.dataset.style = parseDesignStyle(lenguaje);
  raiz.dataset.paper = String(papel === true);
}
