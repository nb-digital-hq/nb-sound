import { type EstadoMesa, mesaEstado } from '#lib/core/ipc/estudio.ts';

const LECTURA = 100;

/**
 * Sigue por dónde va la mesa: pregunta diez veces por segundo y entre medias lo
 * calcula, para que la aguja no vaya a saltos.
 */
export class Seguidor {
  #paso: () => number;
  #mover: (seg: number, contando: number) => void;
  #paro: () => void;
  #leido = { seg: 0, en: 0, contando: 0 };
  #reloj: ReturnType<typeof setInterval> | undefined;
  #cuadro = 0;

  /**
   * `paso` son los segundos de la canción que pasan en cada segundo que suena;
   * `paro` avisa de que la mesa se paró sola.
   */
  constructor(
    paso: () => number,
    mover: (seg: number, contando: number) => void,
    paro: () => void
  ) {
    this.#paso = paso;
    this.#mover = mover;
    this.#paro = paro;
  }

  saltar(seg: number) {
    this.#leido = { ...this.#leido, seg, en: performance.now() };
  }

  seguir(pista: number, desde: number) {
    this.parar();
    this.#leido = { seg: desde, en: performance.now(), contando: 0 };
    let leyendo = false;
    const turno = setInterval(() => {
      if (leyendo) return;
      leyendo = true;
      void mesaEstado(pista)
        .then((e: EstadoMesa) => {
          if (this.#reloj !== turno) return;
          const seg = e.posicionSeg * this.#paso();
          this.#leido = { seg, en: performance.now(), contando: e.contando };
          if (e.sonando) return;
          this.parar();
          this.#mover(seg, 0);
          this.#paro();
        })
        .catch(() => {
          if (this.#reloj !== turno) return;
          this.parar();
          this.#paro();
        })
        .finally(() => (leyendo = false));
    }, LECTURA);
    this.#reloj = turno;
    const cuadro = () => {
      const { seg, en, contando } = this.#leido;
      const va = contando ? 0 : ((performance.now() - en) / 1000) * this.#paso();
      this.#mover(seg + va, contando);
      this.#cuadro = requestAnimationFrame(cuadro);
    };
    this.#cuadro = requestAnimationFrame(cuadro);
  }

  parar() {
    clearInterval(this.#reloj);
    this.#reloj = undefined;
    cancelAnimationFrame(this.#cuadro);
  }
}
