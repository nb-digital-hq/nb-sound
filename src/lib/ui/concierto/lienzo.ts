/**
 * Lo que se ve en la pantalla gigante, dibujado en un lienzo: letra palabra por
 * palabra, portada, cuenta atrás y lo que viene. Lo usan la escena en 3D y la
 * sencilla.
 */
import { partir } from '../letras/tarjeta';
import { MATERIAL } from './colores';
import type { Cuadro } from './cuadro';
import type { VersoEnPantalla } from './letra';
import type { Voz } from './rotulo';

export interface Cartelera {
  artista: string;
  titulo: string;
  /** Lo que se lee sobre el título entre canciones; ya en el idioma de la interfaz. */
  aviso: string;
  verso: VersoEnPantalla | null;
  /** De qué color se pinta el verso: el de cada persona que lo canta; vacío, el del escenario. */
  tintes: readonly string[];
  /** Quién canta desde cada sitio, para las pantallas de los lados; vacío si no se sabe. */
  voces: readonly Voz[];
  portada: HTMLImageElement | null;
  /** Segundos hasta que empiece, si hay cuenta atrás. */
  cuenta: number | null;
}

const ALTO = 512;

/** Barras de color que siguen a la energía. */
function barras(
  x: CanvasRenderingContext2D,
  c: Cuadro,
  w: number,
  h: number,
  [a, b]: readonly [string, string]
) {
  x.globalCompositeOperation = 'lighter';
  x.globalAlpha = c.toca ? 0.2 : 0.08;
  const n = 28;
  const late = 0.5 * c.energia * (0.45 + 0.55 * c.bombo);
  for (let i = 0; i < n; i++) {
    const u = i / (n - 1);
    const alto = h * (0.05 + late * (0.5 + 0.5 * Math.sin(u * 9 + c.reloj * 1.7)));
    x.fillStyle = i % 2 ? a : b;
    x.fillRect(u * (w - w / n), h - alto, w / n - 5, alto);
  }
}

/** Un verso de varias personas pasa del color de una al de otra. */
function deQuien(
  x: CanvasRenderingContext2D,
  w: number,
  tintes: readonly string[],
  propio: string
): string | CanvasGradient {
  if (tintes.length < 2) return tintes[0] ?? propio;
  const g = x.createLinearGradient(w * 0.15, 0, w * 0.85, 0);
  for (const [i, t] of tintes.entries()) g.addColorStop(i / (tintes.length - 1), t);
  return g;
}

export class LienzoPantalla {
  readonly lienzo = document.createElement('canvas');
  #portada: HTMLImageElement | null = null;
  #fondo = document.createElement('canvas');
  #clave = '';
  #reloj = 0;

  /** `forma`: ancho entre alto. */
  constructor(forma: number) {
    this.lienzo.height = ALTO;
    this.lienzo.width = Math.round(ALTO * forma);
    this.#fondo.width = this.lienzo.width / 4;
    this.#fondo.height = ALTO / 4;
  }

  /** Lo vuelve a dibujar si hace falta; dice si cambió. */
  mover(c: Cuadro, que: Cartelera, colores: readonly [string, string], familia: string): boolean {
    const v = que.verso;
    const cuenta = que.cuenta === null ? '' : Math.ceil(que.cuenta);
    const clave = `${c.fase}|${que.artista}|${que.titulo}|${que.aviso}|${cuenta}|${v ? `${v.textos.join(' ')}|${Math.round(v.cantado * 6)}|${v.siguiente}|${que.tintes.join()}` : ''}|${que.portada?.src ?? ''}|${que.portada?.complete}`;
    // El fondo se mueve despacio: quince veces por segundo sobra.
    this.#reloj += c.dt;
    if (clave === this.#clave && this.#reloj < 1 / 15) return false;
    this.#clave = clave;
    this.#reloj = 0;
    this.pintar(c, que, colores, familia);
    return true;
  }

  private pintar(c: Cuadro, que: Cartelera, colores: readonly [string, string], familia: string) {
    const x = this.lienzo.getContext('2d');
    if (!x) return;
    const { width: w, height: h } = this.lienzo;
    const [a, b] = colores;
    x.globalAlpha = 1;
    x.fillStyle = MATERIAL.sombra;
    x.fillRect(0, 0, w, h);
    const giro = c.reloj * 0.11;
    const degradado = x.createLinearGradient(
      w * (0.5 - 0.5 * Math.cos(giro)),
      0,
      w * (0.5 + 0.5 * Math.cos(giro)),
      h
    );
    degradado.addColorStop(0, a);
    degradado.addColorStop(1, b);
    x.globalAlpha = 0.3;
    x.fillStyle = degradado;
    x.fillRect(0, 0, w, h);
    const img = que.portada?.complete && que.portada.naturalWidth > 0 ? que.portada : null;
    if (img) {
      this.#desenfocar(img);
      const zoom = 1.1 + 0.05 * Math.sin(c.reloj * 0.2);
      x.globalAlpha = c.toca ? 0.5 : 0.38;
      x.drawImage(this.#fondo, (w - w * zoom) / 2, (h - h * zoom) / 2, w * zoom, h * zoom);
    }
    barras(x, c, w, h, colores);
    x.globalCompositeOperation = 'source-over';
    x.globalAlpha = 1;
    x.textAlign = 'center';
    x.textBaseline = 'middle';
    x.shadowColor = MATERIAL.sombra;
    x.shadowBlur = 16;
    const letra = (tam: number, peso = 700) => {
      x.font = `${peso} ${tam}px ${familia}`;
    };
    if (que.verso) this.#verso(x, que.verso, w, h, letra, deQuien(x, w, que.tintes, a));
    else if (que.cuenta !== null) {
      letra(h * 0.42);
      x.fillStyle = MATERIAL.hueso;
      x.fillText(String(Math.max(1, Math.ceil(que.cuenta))), w / 2, h * 0.36);
      this.#titulos(x, que, w / 2, h * 0.78, w * 0.86, letra, h * 0.12);
    } else this.#presentar(x, que, img, w, h, letra);
    x.shadowBlur = 0;
  }

  /** Una vez por canción: la portada, muy pequeña, sirve de fondo borroso. */
  #desenfocar(img: HTMLImageElement) {
    if (this.#portada === img) return;
    this.#portada = img;
    const f = this.#fondo.getContext('2d');
    if (!f) return;
    const { width: w, height: h } = this.#fondo;
    // WebKit no tiene `filter` en el lienzo: se encoge y se amplía por pasos.
    f.imageSmoothingQuality = 'high';
    let de: CanvasImageSource = img;
    for (const lado of [160, 40, 12, 24, 56, 140]) {
      const paso = document.createElement('canvas');
      paso.width = paso.height = lado;
      const p = paso.getContext('2d');
      if (!p) return;
      p.imageSmoothingQuality = 'high';
      p.drawImage(de, 0, 0, lado, lado);
      de = paso;
    }
    f.drawImage(de, -20, (h - w) / 2 - 20, w + 40, w + 40);
  }

  /** Entre versos: la portada y lo que suena. */
  #presentar(
    x: CanvasRenderingContext2D,
    que: Cartelera,
    img: HTMLImageElement | null,
    w: number,
    h: number,
    letra: (tam: number, peso?: number) => void
  ) {
    if (!img) return this.#titulos(x, que, w / 2, h / 2, w * 0.84, letra, h * 0.13);
    const lado = h * 0.52;
    const px = w * 0.09;
    x.drawImage(img, px, (h - lado) / 2, lado, lado);
    x.textAlign = 'left';
    this.#titulos(x, que, px + lado + w * 0.045, h / 2, w * 0.82 - lado, letra, h * 0.105);
  }

  #titulos(
    x: CanvasRenderingContext2D,
    que: Cartelera,
    px: number,
    y: number,
    cabe: number,
    letra: (tam: number, peso?: number) => void,
    tam: number
  ) {
    letra(tam);
    const filas = partir((s) => x.measureText(s).width, que.titulo || que.artista, cabe).slice(
      0,
      2
    );
    const arriba = y - ((filas.length - 1) * tam * 1.1) / 2;
    x.fillStyle = MATERIAL.hueso;
    for (const [i, f] of filas.entries()) x.fillText(f, px, arriba + i * tam * 1.1, cabe);
    letra(tam * 0.52, 500);
    x.globalAlpha = 0.85;
    if (que.aviso) x.fillText(que.aviso, px, arriba - tam * 1.05, cabe);
    if (que.titulo)
      x.fillText(que.artista, px, arriba + filas.length * tam * 1.1 - tam * 0.12, cabe);
    x.globalAlpha = 1;
  }

  #verso(
    x: CanvasRenderingContext2D,
    v: VersoEnPantalla,
    w: number,
    h: number,
    letra: (tam: number, peso?: number) => void,
    acento: string | CanvasGradient
  ) {
    const cabe = w * 0.9;
    let tam = h * 0.17;
    let filas: string[] = [];
    // Se achica hasta que quepa en tres filas.
    for (; tam > h * 0.07; tam *= 0.9) {
      letra(tam);
      filas = partir((s) => x.measureText(s).width, v.textos.join(' '), cabe);
      if (filas.length <= 3) break;
    }
    const y0 = h * 0.44 - ((filas.length - 1) * tam * 1.16) / 2;
    let k = 0;
    x.textAlign = 'left';
    const espacio = x.measureText(' ').width;
    filas.forEach((fila, f) => {
      let px = (w - x.measureText(fila).width) / 2;
      for (const palabra of fila.split(' ')) {
        const y = y0 + f * tam * 1.16;
        const largo = x.measureText(palabra).width;
        const va = Math.min(1, Math.max(0, v.cantado - k));
        if (va < 1) {
          x.globalAlpha = 0.42;
          x.fillStyle = MATERIAL.hueso;
          x.fillText(palabra, px, y);
        }
        if (va > 0) {
          x.save();
          if (va < 1) {
            x.beginPath();
            x.rect(px - espacio, y - tam, largo * va + espacio, tam * 2);
            x.clip();
          }
          x.globalAlpha = 1;
          x.fillStyle = acento;
          x.fillText(palabra, px, y);
          x.restore();
        }
        px += largo + espacio;
        k += 1;
      }
    });
    x.textAlign = 'center';
    letra(h * 0.065, 500);
    x.globalAlpha = 0.5;
    x.fillStyle = MATERIAL.hueso;
    if (v.siguiente) x.fillText(v.siguiente, w / 2, h * 0.87, cabe);
    x.globalAlpha = 1;
  }
}
