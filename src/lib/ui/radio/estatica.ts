/**
 * La estática al cambiar de emisora: un barrido corto de ruido filtrado, como
 * el de girar el dial. Se genera en el navegador (Web Audio): no es un archivo
 * de audio ni sale del equipo. Siempre suena: es parte de la radio, no un ajuste.
 */

let contexto: AudioContext | null = null;

/** Suena el barrido. Dura `ms` milisegundos. */
export function barrido(ms = 420): void {
  if (typeof AudioContext === 'undefined') return;
  contexto ??= new AudioContext();
  const ctx = contexto;
  const n = Math.floor((ctx.sampleRate * ms) / 1000);
  const buffer = ctx.createBuffer(1, n, ctx.sampleRate);
  const datos = buffer.getChannelData(0);
  for (let i = 0; i < n; i++) {
    // Envolvente en campana: entra y sale sin chasquido.
    const env = Math.sin((Math.PI * i) / n);
    datos[i] = (Math.random() * 2 - 1) * env * 0.18;
  }
  const fuente = ctx.createBufferSource();
  fuente.buffer = buffer;
  const filtro = ctx.createBiquadFilter();
  filtro.type = 'bandpass';
  filtro.Q.value = 0.9;
  const t = ctx.currentTime;
  filtro.frequency.setValueAtTime(600, t);
  filtro.frequency.exponentialRampToValueAtTime(3200, t + ms / 2000);
  filtro.frequency.exponentialRampToValueAtTime(900, t + ms / 1000);
  fuente.connect(filtro).connect(ctx.destination);
  fuente.start();
}
