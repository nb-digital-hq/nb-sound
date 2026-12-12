/**
 * Dónde se dejó cada vista desplazada, entre navegaciones y entre sesiones.
 *
 * Se guarda en el almacenamiento del webview (`ns:desplazamiento`), que es de este
 * equipo; sin él, vale para la sesión. Solo se apuntan posiciones en píxeles y una
 * clave de vista (una ruta o un nombre fijo), nunca contenido de la biblioteca.
 * La lista está acotada: las vistas menos recientes se olvidan.
 */

const CLAVE = 'ns:desplazamiento';
export const MAXIMO_VISTAS = 60;
/** Lo que se espera a que el contenido crezca hasta poder volver a la posición. */
const INTENTOS = 30;

let memoria: Map<string, number> | null = null;

function cargar(): Map<string, number> {
  if (memoria) return memoria;
  memoria = new Map();
  try {
    const crudo: unknown = JSON.parse(localStorage.getItem(CLAVE) ?? '[]');
    if (Array.isArray(crudo)) {
      for (const par of crudo.slice(-MAXIMO_VISTAS)) {
        if (
          Array.isArray(par) &&
          typeof par[0] === 'string' &&
          typeof par[1] === 'number' &&
          Number.isFinite(par[1]) &&
          par[1] >= 0
        ) {
          memoria.set(par[0], par[1]);
        }
      }
    }
  } catch {
    // Un valor ilegible se descarta: se empieza arriba.
  }
  return memoria;
}

let pendiente: ReturnType<typeof setTimeout> | undefined;
function escribir() {
  clearTimeout(pendiente);
  // Desplazar emite decenas de eventos por segundo: se escribe al parar.
  pendiente = setTimeout(() => {
    try {
      localStorage.setItem(CLAVE, JSON.stringify([...cargar()]));
    } catch {
      // Sin almacenamiento, vale para esta sesión.
    }
  }, 250);
}

export function posicionGuardada(clave: string): number {
  return cargar().get(clave) ?? 0;
}

export function guardarPosicion(clave: string, posicion: number): void {
  const m = cargar();
  // Al final, la más reciente: al recortar se olvidan las del principio.
  m.delete(clave);
  m.set(clave, Math.max(0, Math.round(posicion)));
  while (m.size > MAXIMO_VISTAS) {
    const primera = m.keys().next().value;
    if (primera === undefined) break;
    m.delete(primera);
  }
  escribir();
}

/** Solo para las pruebas. */
export function olvidarTodo(): void {
  memoria = null;
  clearTimeout(pendiente);
}

/**
 * Acción: `use:recordarDesplazamiento={clave}`. Vuelve a la posición guardada para
 * la clave (esperando a que el contenido cargue) y apunta cada desplazamiento. Si
 * la clave cambia sin desmontar el elemento (otra ruta en la misma carcasa), se
 * vuelve a la posición de la nueva. Una clave `null` no recuerda nada.
 */
export function recordarDesplazamiento(nodo: HTMLElement, clave: string | null) {
  let actual = clave;
  let revision = 0;
  /*
   * Mientras se restaura, los eventos de desplazamiento son nuestros o del
   * navegador al cambiar el contenido (el recorte al encoger la vista anterior):
   * no se apuntan. La restauración termina al llegar, al agotar los intentos o
   * cuando el usuario toca la vista.
   */
  let restaurando = false;

  function restaurar() {
    const mia = ++revision;
    restaurando = actual !== null;
    if (actual === null) return;
    const objetivo = posicionGuardada(actual);
    let intentos = 0;
    const paso = () => {
      if (mia !== revision) return;
      const tope = nodo.scrollHeight - nodo.clientHeight;
      nodo.scrollTop = Math.min(objetivo, Math.max(0, tope));
      // Las vistas piden sus datos después de montarse: se reintenta mientras el
      // contenido aún no llega a la altura guardada.
      if (tope < objetivo && ++intentos < INTENTOS) requestAnimationFrame(paso);
      else restaurando = false;
    };
    requestAnimationFrame(paso);
  }

  function tomaElUsuario() {
    if (!restaurando) return;
    revision++;
    restaurando = false;
  }

  function alDesplazar() {
    if (actual === null || restaurando) return;
    guardarPosicion(actual, nodo.scrollTop);
  }

  const gestos = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;
  for (const g of gestos) nodo.addEventListener(g, tomaElUsuario, { passive: true });
  nodo.addEventListener('scroll', alDesplazar, { passive: true });
  restaurar();
  return {
    update(nueva: string | null) {
      if (nueva === actual) return;
      actual = nueva;
      restaurar();
    },
    destroy() {
      revision++;
      for (const g of gestos) nodo.removeEventListener(g, tomaElUsuario);
      nodo.removeEventListener('scroll', alDesplazar);
    }
  };
}
