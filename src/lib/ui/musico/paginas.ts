/**
 * Las páginas del PDF, dibujadas en un lienzo del tamaño de un A4 a unos 200
 * puntos por pulgada. Rust las junta en el archivo.
 */

import { CanvasContext } from 'vexflow/core';

import { cargarFuente, dibujar, type Obra, repartir } from './grabado.ts';

const ESCALA = 2.4;
const [ANCHO, ALTO] = [690, 976];
const MARGEN = 44;
/** La partitura impresa va más menuda que en pantalla, como en un libro. */
const MENUDA = 0.72;
const CALIDAD = 0.9;

export interface Cabecera {
  titulo: string;
  artista: string;
  /** Parte, tonalidad y velocidad. */
  detalle: string;
}

/** VexFlow borra tras los números de la tablatura; sobre papel, borrar es pintar de papel. */
class EnPapel extends CanvasContext {
  override clearRect(x: number, y: number, ancho: number, alto: number): this {
    const c = this.context2D;
    c.save();
    c.fillStyle = getComputedStyle(c.canvas as HTMLCanvasElement).backgroundColor;
    c.fillRect(x, y, ancho, alto);
    c.restore();
    return this;
  }
}

interface Hoja {
  lienzo: HTMLCanvasElement;
  ctx: CanvasRenderingContext2D;
}

function hojaNueva(raiz: HTMLElement): Hoja {
  const lienzo = document.createElement('canvas');
  lienzo.width = Math.round(ANCHO * ESCALA);
  lienzo.height = Math.round(ALTO * ESCALA);
  // Un papel siempre es claro, con tinta oscura, sea cual sea el tema.
  lienzo.className = 'papel-de-imprimir';
  lienzo.hidden = true;
  raiz.append(lienzo);
  const ctx = lienzo.getContext('2d');
  if (!ctx) throw new Error('sin lienzo');
  const { backgroundColor, color } = getComputedStyle(lienzo);
  ctx.fillStyle = backgroundColor;
  ctx.fillRect(0, 0, lienzo.width, lienzo.height);
  ctx.scale(ESCALA, ESCALA);
  ctx.fillStyle = color;
  ctx.strokeStyle = color;
  return { lienzo, ctx };
}

function titular(ctx: CanvasRenderingContext2D, c: Cabecera): number {
  const familia = getComputedStyle(document.body).fontFamily;
  ctx.textAlign = 'center';
  ctx.font = `700 22px ${familia}`;
  ctx.fillText(c.titulo, ANCHO / 2, MARGEN + 18, ANCHO - 2 * MARGEN);
  ctx.font = `500 13px ${familia}`;
  ctx.fillText(c.artista, ANCHO / 2, MARGEN + 38, ANCHO - 2 * MARGEN);
  ctx.textAlign = 'left';
  ctx.font = `500 11px ${familia}`;
  ctx.fillText(c.detalle, MARGEN, MARGEN + 58, ANCHO - 2 * MARGEN);
  return MARGEN + 72;
}

/** Deja respirar a la interfaz entre página y página. */
const respiro = () => new Promise((r) => setTimeout(r));

/** Las páginas, cada una un JPEG en base 64. */
export async function paginas(
  c: Cabecera,
  pintar: (h: Hoja, y: number, tope: number, primera: boolean) => boolean
): Promise<string[]> {
  await cargarFuente();
  const salida: string[] = [];
  for (let sigue = true; sigue; ) {
    const h = hojaNueva(document.body);
    try {
      const primera = salida.length === 0;
      const y = primera ? titular(h.ctx, c) : MARGEN;
      sigue = pintar(h, y, ALTO - MARGEN, primera);
      salida.push(h.lienzo.toDataURL('image/jpeg', CALIDAD).split(',')[1] ?? '');
    } finally {
      h.lienzo.remove();
    }
    await respiro();
  }
  return salida;
}

/** La partitura entera, línea a línea. */
export function deObra(c: Cabecera, o: Obra): Promise<string[]> {
  const ancho = (ANCHO - 2 * MARGEN) / MENUDA;
  let lineas: [number, number][] | undefined;
  let i = 0;
  // Medir es dibujar fuera de la hoja: la altura sale de las notas.
  const medida = document.createElement('canvas').getContext('2d');
  return paginas(c, (h, desde, tope, primera) => {
    lineas ??= repartir(o, ancho);
    let y = desde;
    for (let k = 0; i < lineas.length; i++, k++) {
      const l = lineas[i];
      if (!l || !medida) break;
      const alto = dibujar(new CanvasContext(medida), o, l, ancho).alto * MENUDA;
      if (y + alto > tope && (k > 0 || primera)) return true;
      h.ctx.save();
      h.ctx.scale(MENUDA, MENUDA);
      dibujar(new EnPapel(h.ctx), o, l, ancho, MARGEN / MENUDA, y / MENUDA);
      h.ctx.restore();
      y += alto + 6;
    }
    return false;
  });
}

/** Un texto de ancho fijo: la hoja de acordes. */
export function deTexto(c: Cabecera, texto: string): Promise<string[]> {
  const filas = texto.split('\n');
  const largo = Math.max(1, ...filas.map((f) => f.length));
  let i = 0;
  return paginas(c, ({ ctx }, desde, tope) => {
    // La línea más larga cabe entera: los acordes siguen sobre su sílaba.
    const cuerpo = Math.min(12, (ANCHO - 2 * MARGEN) / (largo * 0.602));
    ctx.font = `${cuerpo}px monospace`;
    let y = desde + cuerpo;
    for (; i < filas.length; i++) {
      if (y > tope) return true;
      ctx.fillText(filas[i] ?? '', MARGEN, y);
      y += cuerpo * 1.45;
    }
    return false;
  });
}
