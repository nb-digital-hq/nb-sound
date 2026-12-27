/**
 * Cómo se dibuja la tarjeta del verso: los versos elegidos sobre la portada del
 * álbum, la foto del artista o un color sólido, con los datos que se pidan, en
 * uno de tres tamaños. Es un lienzo, que luego se guarda como PNG.
 *
 * Los colores salen de la paleta viva de la vista (la del color de la portada si
 * está activo): la tarjeta se parece a lo que se está mirando.
 */

export type FondoTarjeta = 'portada' | 'artista' | 'color';
export type ColorTarjeta = 'primario' | 'secundario' | 'terciario' | 'oscuro' | 'claro';
export type TamanoTarjeta = 'cuadrada' | 'vertical' | 'historia';
export type CampoTarjeta = 'momento' | 'titulo' | 'artista' | 'album' | 'anio';

export const DIMENSIONES: Record<TamanoTarjeta, readonly [number, number]> = {
  cuadrada: [1080, 1080],
  vertical: [1080, 1350],
  historia: [1080, 1920]
};

/** Los pares de fondo y tinta de cada color sólido, como tokens del tema. */
export const COLORES: Record<ColorTarjeta, readonly [string, string]> = {
  primario: ['--m3c-primary-container', '--m3c-on-primary-container'],
  secundario: ['--m3c-secondary-container', '--m3c-on-secondary-container'],
  terciario: ['--m3c-tertiary-container', '--m3c-on-tertiary-container'],
  oscuro: ['--m3c-surface-container-lowest', '--m3c-on-surface'],
  claro: ['--m3c-inverse-surface', '--m3c-inverse-on-surface']
};

export interface DatosTarjeta {
  versos: string[];
  /** El momento del primer verso, en segundos. */
  momento: string | null;
  titulo: string;
  artista: string;
  album: string | null;
  anio: number | null;
}

export interface OpcionesTarjeta {
  fondo: FondoTarjeta;
  color: ColorTarjeta;
  tamano: TamanoTarjeta;
  campos: ReadonlySet<CampoTarjeta>;
  /** La imagen del fondo ya cargada, si el fondo es una imagen. */
  imagen: HTMLImageElement | null;
}

/** Los campos que se pueden mostrar con los datos que hay. */
export function camposDisponibles(d: Omit<DatosTarjeta, 'versos'>): CampoTarjeta[] {
  const c: CampoTarjeta[] = [];
  if (d.momento) c.push('momento');
  c.push('titulo');
  if (d.artista) c.push('artista');
  if (d.album) c.push('album');
  if (d.anio) c.push('anio');
  return c;
}

/** Parte un texto en filas que caben en `ancho`, sin cortar palabras. */
export function partir(medir: (s: string) => number, frase: string, ancho: number): string[] {
  const filas: string[] = [];
  let fila = '';
  for (const p of frase.split(/\s+/).filter(Boolean)) {
    const prueba = fila ? `${fila} ${p}` : p;
    if (medir(prueba) > ancho && fila) {
      filas.push(fila);
      fila = p;
    } else fila = prueba;
  }
  if (fila) filas.push(fila);
  return filas;
}

/** Las líneas de datos del pie, en el orden en que se leen. */
export function pie(d: DatosTarjeta, campos: ReadonlySet<CampoTarjeta>): string[] {
  const lineas: string[] = [];
  const cabeza = [campos.has('titulo') ? d.titulo : '', campos.has('artista') ? d.artista : '']
    .filter(Boolean)
    .join(' · ');
  if (cabeza) lineas.push(cabeza);
  const cola = [
    campos.has('album') ? d.album : null,
    campos.has('anio') && d.anio ? String(d.anio) : null,
    campos.has('momento') ? d.momento : null
  ]
    .filter((x): x is string => Boolean(x))
    .join(' · ');
  if (cola) lineas.push(cola);
  return lineas;
}

function token(estilo: CSSStyleDeclaration, nombre: string, respaldo: string): string {
  return estilo.getPropertyValue(nombre).trim() || respaldo;
}

/** Dibuja la tarjeta en el lienzo, al tamaño real de la imagen. */
export function pintarTarjeta(
  lienzo: HTMLCanvasElement,
  paleta: HTMLElement,
  d: DatosTarjeta,
  o: OpcionesTarjeta
): void {
  const ctx = lienzo.getContext('2d');
  if (!ctx) return;
  const [w, h] = DIMENSIONES[o.tamano];
  lienzo.width = w;
  lienzo.height = h;
  const estilo = getComputedStyle(paleta);
  const familia = getComputedStyle(document.body).fontFamily || 'sans-serif';
  const superficie = token(estilo, '--m3c-surface', 'black');
  const acento = token(estilo, '--m3c-primary', 'white');
  let tinta = token(estilo, '--m3c-on-surface', 'white');
  let suave = token(estilo, '--m3c-on-surface-variant', 'white');

  if (o.fondo !== 'color' && o.imagen && o.imagen.naturalWidth > 0) {
    // La imagen cubre la tarjeta entera, recortada al centro.
    const img = o.imagen;
    const escala = Math.max(w / img.naturalWidth, h / img.naturalHeight);
    const iw = img.naturalWidth * escala;
    const ih = img.naturalHeight * escala;
    ctx.drawImage(img, (w - iw) / 2, (h - ih) / 2, iw, ih);
    // Un velo del color de la superficie para que el texto se lea siempre.
    const velo = ctx.createLinearGradient(0, 0, 0, h);
    velo.addColorStop(0, 'transparent');
    velo.addColorStop(0.35, 'transparent');
    velo.addColorStop(1, superficie);
    ctx.fillStyle = velo;
    ctx.fillRect(0, 0, w, h);
    ctx.globalAlpha = 0.45;
    ctx.fillStyle = superficie;
    ctx.fillRect(0, 0, w, h);
    ctx.globalAlpha = 1;
  } else {
    const [fondo, sobre] = COLORES[o.color];
    ctx.fillStyle = token(estilo, fondo, superficie);
    ctx.fillRect(0, 0, w, h);
    tinta = token(estilo, sobre, tinta);
    suave = tinta;
  }

  const margen = Math.round(w * 0.1);
  const ancho = w - margen * 2 - 32;
  const datos = pie(d, o.campos);
  const altoPie = datos.length * 56 + (datos.length > 0 ? 48 : 0) + 72;
  const altoDisponible = h - margen * 2 - altoPie;

  // El tamaño de letra más grande con el que todos los versos caben.
  let cuerpo = o.tamano === 'historia' ? 88 : 80;
  let filas: string[] = [];
  for (; cuerpo >= 36; cuerpo -= 4) {
    ctx.font = `800 ${cuerpo}px ${familia}`;
    filas = d.versos.flatMap((v) => partir((s) => ctx.measureText(s).width, v, ancho));
    if (filas.length * cuerpo * 1.18 <= altoDisponible) break;
  }
  const interlinea = Math.round(cuerpo * 1.18);
  const altoTexto = filas.length * interlinea;
  // El bloque de versos, centrado en el hueco que deja el pie.
  const y0 = margen + Math.max(0, (altoDisponible - altoTexto) / 2);

  ctx.fillStyle = acento;
  ctx.fillRect(margen, y0, 10, altoTexto - interlinea * 0.18);
  ctx.fillStyle = tinta;
  ctx.textBaseline = 'top';
  ctx.font = `800 ${cuerpo}px ${familia}`;
  filas.forEach((f, k) => {
    ctx.fillText(f, margen + 32, y0 + k * interlinea);
  });

  let y = h - margen - altoPie + 48;
  ctx.fillStyle = suave;
  datos.forEach((linea, k) => {
    ctx.font = `${k === 0 ? 700 : 500} 40px ${familia}`;
    const recortada = partir((s) => ctx.measureText(s).width, linea, w - margen * 2)[0] ?? '';
    ctx.fillText(recortada, margen, y);
    y += 56;
  });

  ctx.fillStyle = acento;
  ctx.font = `800 34px ${familia}`;
  ctx.textAlign = 'right';
  ctx.fillText('NB Sound', w - margen, h - margen - 34);
  ctx.textAlign = 'left';
}
