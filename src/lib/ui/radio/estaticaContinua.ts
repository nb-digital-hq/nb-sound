/**
 * La estática del sintonizador: el ruido de una radio entre emisoras, que se
 * va limpiando al acercarse a una y vuelve al alejarse. Se genera en el
 * navegador (Web Audio), como el barrido de `estatica.ts`: no es un archivo de
 * audio ni sale del equipo, y la música sigue siendo cosa del motor.
 *
 * `fijar(intensidad, volumen)` se llama con cada movimiento de la aguja; los
 * cambios se suavizan para que no chasquee.
 */

/** El nivel con la aguja en mitad de la nada y el volumen al máximo. */
const NIVEL = 0.16;
/** Lo que tarda en seguir a la aguja, en segundos (constante de tiempo). */
const SUAVIDAD = 0.06;

export class EstaticaContinua {
  #ctx: AudioContext | null = null;
  #ganancia: GainNode | null = null;
  #filtro: BiquadFilterNode | null = null;
  #fuente: AudioBufferSourceNode | null = null;

  /** Ajusta la estática: `intensidad` de 0 (limpio) a 1 (sin señal). */
  fijar(intensidad: number, volumen: number): void {
    const nivel = NIVEL * Math.min(1, Math.max(0, intensidad)) * Math.min(1, Math.max(0, volumen));
    if (nivel <= 0.0005 && !this.#ctx) return;
    this.#montar();
    const ctx = this.#ctx;
    if (!ctx || !this.#ganancia || !this.#filtro) return;
    if (ctx.state === 'suspended') void ctx.resume();
    const t = ctx.currentTime;
    this.#ganancia.gain.setTargetAtTime(nivel, t, SUAVIDAD);
    // Cuanto más cerca de una emisora, más apagado y estrecho: la señal tapa el ruido.
    const corte = 1200 + 5200 * Math.min(1, Math.max(0, intensidad));
    this.#filtro.frequency.setTargetAtTime(corte, t, SUAVIDAD);
  }

  /** Para la estática y libera el audio. */
  apagar(): void {
    const ctx = this.#ctx;
    this.#ctx = null;
    this.#ganancia = null;
    this.#filtro = null;
    this.#fuente?.stop();
    this.#fuente = null;
    void ctx?.close();
  }

  #montar(): void {
    if (this.#ctx || typeof AudioContext === 'undefined') return;
    const ctx = new AudioContext();
    // Dos segundos de ruido con chisporroteos sueltos, en bucle: suficiente para
    // que no se note la vuelta.
    const n = ctx.sampleRate * 2;
    const buffer = ctx.createBuffer(1, n, ctx.sampleRate);
    const datos = buffer.getChannelData(0);
    let marron = 0;
    for (let i = 0; i < n; i++) {
      const blanco = Math.random() * 2 - 1;
      marron = (marron + 0.02 * blanco) / 1.02;
      const chispa = Math.random() < 0.0008 ? (Math.random() * 2 - 1) * 0.9 : 0;
      datos[i] = blanco * 0.55 + marron * 2.5 + chispa;
    }
    // Sin escalón en la vuelta del bucle.
    const borde = Math.floor(ctx.sampleRate * 0.01);
    for (let i = 0; i < borde; i++) {
      const k = i / borde;
      datos[i] = (datos[i] ?? 0) * k + (datos[n - borde + i] ?? 0) * (1 - k);
    }
    const fuente = ctx.createBufferSource();
    fuente.buffer = buffer;
    fuente.loop = true;
    const paso = ctx.createBiquadFilter();
    paso.type = 'highpass';
    paso.frequency.value = 180;
    const filtro = ctx.createBiquadFilter();
    filtro.type = 'lowpass';
    filtro.Q.value = 0.7;
    const ganancia = ctx.createGain();
    ganancia.gain.value = 0;
    fuente.connect(paso).connect(filtro).connect(ganancia).connect(ctx.destination);
    fuente.start();
    this.#ctx = ctx;
    this.#fuente = fuente;
    this.#filtro = filtro;
    this.#ganancia = ganancia;
  }
}
