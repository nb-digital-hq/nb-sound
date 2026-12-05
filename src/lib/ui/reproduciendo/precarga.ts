/**
 * Lo que la vista de reproducción necesita para su primer fotograma: la letra, la
 * letra preparada y la paleta del color de la portada de la pista que suena.
 *
 * Se piden en cuanto cambia la pista, con la vista cerrada, y quedan guardadas
 * para las últimas pistas. Así abrir Letras pinta ya con su color y su letra, sin
 * un fotograma con los colores del tema ni con el aviso de que no hay letra: bajo
 * carga (Whisper, separación del karaoke) ese fotograma duraba lo bastante para
 * verse y para que WebKitGTK conservara restos de él en los bordes de la vista.
 *
 * Lo guardado es una primera pintura: la vista vuelve a pedirlo al abrirse, por si
 * la letra se acaba de preparar o de editar.
 */
import { ambienteDePista, type Letra, letraDePista } from '#lib/core/ipc/index.ts';
import type { LetraPreparada } from '#lib/core/ipc/letras.ts';

import { semillaDesdeHsl } from '../tema.ts';

type Paleta = Readonly<Record<string, string>>;

const LIMITE = 24;
const paletas = new Map<number, Paleta>();
const letras = new Map<number, Letra>();
const preparadas = new Map<number, LetraPreparada | null>();

function guardar<V>(mapa: Map<number, V>, id: number, valor: V): V {
  mapa.delete(id);
  mapa.set(id, valor);
  if (mapa.size > LIMITE) {
    const antigua = mapa.keys().next().value;
    if (antigua !== undefined) mapa.delete(antigua);
  }
  return valor;
}

export const paletaGuardada = (id: number): Paleta | undefined => paletas.get(id);
export const letraGuardada = (id: number): Letra | undefined => letras.get(id);
/** `undefined`: aún no se sabe; `null`: la pista no tiene letra preparada. */
export const preparadaGuardada = (id: number): LetraPreparada | null | undefined =>
  preparadas.get(id);

/** La paleta oscura de contraste normal del color de la portada, como la vista la usa. */
export async function cargarPaleta(id: number): Promise<Paleta> {
  const [a, { generarVariablesM3 }] = await Promise.all([
    ambienteDePista(id),
    import('../generadorM3')
  ]);
  return guardar(paletas, id, generarVariablesM3(semillaDesdeHsl(a.h, a.s, a.l), true, 0));
}

export async function cargarLetra(id: number): Promise<Letra> {
  return guardar(letras, id, await letraDePista(id));
}

export async function cargarPreparada(id: number): Promise<LetraPreparada | null> {
  const { letraPreparada } = await import('#lib/core/ipc/letras.ts');
  return guardar(preparadas, id, await letraPreparada(id));
}

/** Pide todo lo de una pista sin esperar; un fallo deja a la vista pedirlo al abrirse. */
export function precargar(id: number, conPaleta: boolean): void {
  if (conPaleta && !paletas.has(id)) void cargarPaleta(id).catch(() => undefined);
  if (!letras.has(id)) void cargarLetra(id).catch(() => undefined);
  if (!preparadas.has(id)) void cargarPreparada(id).catch(() => undefined);
}

/**
 * Sustituye de una vez la paleta del elemento: nunca queda un fotograma sin
 * variables, que pintaría los colores del tema entre una portada y la siguiente.
 */
export function ponerPaleta(raiz: HTMLElement, paleta: Paleta): void {
  raiz.dataset.esquema = 'oscuro';
  raiz.dataset.contraste = 'normal';
  for (const nombre of Array.from(raiz.style)) {
    if (nombre.startsWith('--m3c-') && !(nombre in paleta)) raiz.style.removeProperty(nombre);
  }
  for (const [nombre, valor] of Object.entries(paleta)) raiz.style.setProperty(nombre, valor);
}
