/**
 * Mantener centrado el verso activo de una lista de letra.
 *
 * Solo desplaza el contenedor (nunca la ventana ni la carcasa, como hacía
 * `scrollIntoView`): al verso siguiente con suavidad; tras un salto (buscar,
 * cambiar de modo, volver a la vista) directo. Y si cambia el tamaño del
 * contenedor o de las líneas (pantalla completa, redimensionar, traducción que
 * aparece o desaparece) vuelve a centrar sin animar, para que nada quede a
 * medias ni dé un tirón después.
 */
export function centrador(contenedor: HTMLElement, lista: HTMLElement) {
  let activa = -1;
  let anterior = -2;
  let marco = 0;

  function objetivo(nodo: HTMLElement): number {
    // `offsetTop` cuenta desde el contenedor si es el ancestro posicionado; si
    // no, se resta el de la lista dentro de él.
    const base = nodo.offsetParent === contenedor ? 0 : -contenedor.offsetTop;
    return Math.max(0, nodo.offsetTop + base - contenedor.clientHeight / 2 + nodo.offsetHeight / 2);
  }

  function centrar(suave: boolean) {
    cancelAnimationFrame(marco);
    marco = requestAnimationFrame(() => {
      const nodo = lista.children[activa] as HTMLElement | undefined;
      if (!nodo) return;
      contenedor.scrollTo({ top: objetivo(nodo), behavior: suave ? 'smooth' : 'instant' });
    });
  }

  const observador = new ResizeObserver(() => centrar(false));
  observador.observe(contenedor);
  const vigilar = () => {
    for (const hijo of lista.children) observador.observe(hijo);
  };
  vigilar();
  const mutaciones = new MutationObserver(vigilar);
  mutaciones.observe(lista, { childList: true });

  return {
    /** El verso activo cambió (o se pide centrarlo de nuevo). */
    ir(i: number) {
      if (i < 0) return;
      const contiguo = i === anterior + 1;
      anterior = i;
      activa = i;
      centrar(contiguo);
    },
    soltar() {
      cancelAnimationFrame(marco);
      observador.disconnect();
      mutaciones.disconnect();
    }
  };
}
