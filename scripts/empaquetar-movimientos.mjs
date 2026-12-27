#!/usr/bin/env node
/**
 * Elige y comprime los movimientos del concierto (ADR-027), capturados de personas y
 * publicados en Microsoft Rocketbox (MIT).
 *
 *   node scripts/empaquetar-movimientos.mjs <carpeta con los movimientos>
 *
 * La carpeta sale de los FBX de la biblioteca, abiertos en Blender a 30 cuadros por
 * segundo. De cada clip lleva `<nombre>.txt`, con un hueso por línea, y `<nombre>.f32`,
 * con números de 32 bits: por cuadro, el giro en el mundo de cada hueso (x, y, z, w) y
 * el sitio de la cadera, con +y arriba y +z al frente.
 *
 * Se ejecuta después de `scripts/gente.mjs`, que deja el esqueleto. Mide además el
 * compás de cada baile, para llevarlo al de la canción, y a qué velocidad se anda en
 * cada paso, para que los pies no patinen.
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const FUENTE = process.argv[2];
const SALIDA = join(import.meta.dirname, '../src/lib/ui/concierto/recursos/gente');
const { huesos } = JSON.parse(readFileSync(join(SALIDA, 'gente.json'), 'utf8'));
const POR_SEGUNDO = 15;

/** El final de cada clip se funde con su principio, para que no se note la vuelta. */
const CRUCE = 0.8;

/**
 * Nombre con el que se usa, de qué clip sale y qué segundos: todos empiezan y acaban
 * en la misma postura quieta, que aquí sobra. `anda` y `baila` piden sus medidas.
 */
const CLIPS = {
  reposo: { de: 'idle_neutral_02', tramo: [0, 11] },
  espera: { de: 'idle_neutral_06', tramo: [2, 18] },
  escucha: { de: 'headphones_idle', tramo: [4, 18], baila: true },
  baila: { de: 'dancing_neutral', tramo: [3, 19], baila: true },
  bailaAlegre: { de: 'dancing_cool', tramo: [2, 18], baila: true },
  bailaFuerte: { de: 'dancing_aggressive', tramo: [2, 18], baila: true },
  bailaSuelto: { m: 'dancing_affective', h: 'dancing_sexy', tramo: [1.6, 17], baila: true },
  cuenta: { de: 'gestic_talk_excited_01', tramo: [1.6, 18] },
  explica: {
    m: 'gestic_talk_self-assured_01',
    h: 'gestic_talk_self_assured_01',
    tramo: [2.4, 18]
  },
  anima: { de: 'cheer_02', tramo: [0.6, 13], baila: true },
  palmas: { de: 'claphands_01', tramo: [1.3, 5.4], baila: true },
  saluda: { de: 'wave_02', tramo: [1, 4.8] },
  anda: { m: 'walk_neutral_01', h: 'walk_cool_01', anda: true },
  sentado: { de: 'sit_chair_breathe_01', tramo: [0, 11] },
  graba: { de: 'take_picture', tramo: [1.6, 4.4] }
};

/** Los que se guardan: los dedos los cierra la escena según lo que agarren. */
const usados = huesos.m.flatMap((h, i) => (/Finger|Eye/.test(h.n) ? [] : [i]));

const por = (a, b) => [
  a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
  a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
  a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
  a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]
];
const inversa = (q) => [-q[0], -q[1], -q[2], q[3]];
function girar(q, v) {
  const [x, y, z] = v;
  const p = por(por(q, [x, y, z, 0]), inversa(q));
  return [p[0], p[1], p[2]];
}

function leer(nombre) {
  const base = join(FUENTE, nombre);
  if (!existsSync(`${base}.f32`)) return null;
  const nombres = readFileSync(`${base}.txt`, 'utf8')
    .split('\n')
    .map((n) => n.replace(/^Bip01[ _]/, '').replace(/_/g, ' '));
  const b = readFileSync(`${base}.f32`);
  const v = new Float32Array(b.buffer, b.byteOffset, b.length / 4);
  const ancho = nombres.length * 4 + 3;
  return { nombres, v, ancho, cuadros: v.length / ancho };
}

/** Dónde queda cada hueso en cada cuadro. */
function posturas(clip, esqueleto) {
  const sitioDe = esqueleto.map((h) => clip.nombres.indexOf(h.n));
  const mano = esqueleto.map((h, i) => {
    if (h.padre < 0) return null;
    const p = esqueleto[h.padre];
    return girar(inversa(p.giro), h.sitio.map((x, k) => x - p.sitio[k]));
  });
  return Array.from({ length: clip.cuadros }, (_, f) => {
    const o = f * clip.ancho;
    const q = esqueleto.map((h, i) => {
      const s = sitioDe[i];
      return s < 0 ? null : [...clip.v.subarray(o + s * 4, o + s * 4 + 4)];
    });
    const p = [];
    esqueleto.forEach((h, i) => {
      if (h.padre < 0) p.push([...clip.v.subarray(o + clip.ancho - 3, o + clip.ancho)]);
      else {
        q[i] ??= q[h.padre];
        p.push(girar(q[h.padre], mano[i]).map((x, k) => x + p[h.padre][k]));
      }
    });
    return { q, p };
  });
}

/**
 * Cada cuánto se repite el movimiento, en segundos: lo que hay que desplazarlo para
 * que las velocidades del cuerpo encajen consigo mismas. Un baile va a dos tiempos,
 * así que lo que se repite del todo son dos.
 */
function compasDe(ps, idx) {
  const señales = ['Pelvis', 'Head', 'L Hand', 'R Hand', 'L Foot', 'R Foot'].flatMap((h) =>
    [0, 1, 2].map((k) => {
      const s = ps.map((p) => p.p[idx(h)][k]);
      const v = s.slice(3).map((x, i) => x - s[i]);
      const e = Math.sqrt(v.reduce((t, x) => t + x * x, 0) / v.length) || 1;
      return v.map((x) => x / e);
    })
  );
  const encaja = (d) => {
    const n = señales[0].length - Math.ceil(d) - 1;
    const [e, f] = [Math.floor(d), d % 1];
    let t = 0;
    for (const s of señales)
      for (let i = 0; i < n; i++) t += s[i] * (s[i + e] * (1 - f) + s[i + e + 1] * f);
    return t / n / señales.length;
  };
  let mejor = { t: 0, v: -1 };
  for (let bpm = 66; bpm <= 140; bpm += 0.5) {
    const d = (60 / bpm) * 30;
    const v = encaja(2 * d) + 0.5 * encaja(4 * d);
    if (v > mejor.v) mejor = { t: 60 / bpm, v };
  }
  return mejor;
}

/** En qué instante de cada tiempo está el cuerpo más abajo: ahí cae el golpe. */
function faseDe(ps, idx, t) {
  let [a, b] = [0, 0];
  for (const h of ['Pelvis', 'Head'])
    ps.forEach((p, i) => {
      const y = p.p[idx(h)][1];
      a -= y * Math.cos((2 * Math.PI * i) / 30 / t);
      b -= y * Math.sin((2 * Math.PI * i) / 30 / t);
    });
  return ((Math.atan2(b, a) / (2 * Math.PI)) * t + t) % t;
}

/** Un giro a medio camino entre dos. */
function entre(a, b, k) {
  const s = Math.sign(a.reduce((t, x, i) => t + x * b[i], 0)) || 1;
  const q = a.map((x, i) => x * (1 - k) + b[i] * s * k);
  const l = Math.hypot(...q);
  return q.map((x) => x / l);
}

/** Corta un tramo y lo cierra en bucle. */
function enBucle(ps, [desde, hasta]) {
  const n = Math.round(CRUCE * 30);
  const v = ps.slice(Math.round(desde * 30), Math.min(ps.length, Math.round(hasta * 30) + 1));
  v.splice(v.length - n, n).forEach((c, i) => {
    const k = (i + 1) / (n + 1);
    const s = k * k * (3 - 2 * k);
    v[i] = {
      q: v[i].q.map((q, h) => entre(c.q[h], q, s)),
      p: v[i].p.map((p, h) => p.map((x, j) => c.p[h][j] * (1 - s) + x * s))
    };
  });
  v.push(v[0]);
  return v;
}

/** Los tres menores de un cuaternión, en 16 bits cada uno; el mayor se deduce. */
function comprimir(q, salida) {
  let m = 0;
  for (let i = 1; i < 4; i++) if (Math.abs(q[i]) > Math.abs(q[m])) m = i;
  const s = Math.sign(q[m]) || 1;
  const otros = [0, 1, 2, 3].filter((i) => i !== m).map((i) => q[i] * s);
  const n = otros.map((x) => Math.round((x / Math.SQRT1_2) * 16383) + 16384);
  // Los dos bits de arriba de los dos primeros dicen cuál falta.
  salida.push(n[0] | ((m & 1) << 15), n[1] | ((m >> 1) << 15), n[2]);
}

const trozos = [];
let largo = 0;
const fichas = { m: {}, h: {} };
for (const [nombre, c] of Object.entries(CLIPS)) {
  for (const sexo of ['m', 'h']) {
    const letra = sexo === 'm' ? 'f' : 'm';
    const clip = leer(`${letra}_${c[sexo] ?? c.de}`);
    if (!clip) {
      console.warn('no está', sexo, nombre);
      continue;
    }
    const esq = huesos[sexo];
    const idx = (n) => esq.findIndex((h) => h.n === n);
    let ps = posturas(clip, esq);
    if (c.tramo) ps = enBucle(ps, c.tramo);
    // El último cuadro es el primero otra vez.
    const dura = (ps.length - 1) / 30;
    const n = Math.max(2, Math.round(dura * POR_SEGUNDO));
    const avance = c.anda ? ps.at(-1).p[0][2] - ps[0].p[0][2] : 0;
    const giros = [];
    const cadera = [];
    for (let i = 0; i < n; i++) {
      const { q, p } = ps[Math.round((i / n) * (ps.length - 1))];
      for (const h of usados) {
        const padre = esq[h].padre;
        comprimir(padre < 0 ? q[h] : por(inversa(q[padre]), q[h]), giros);
      }
      // Quien anda lo hace en el sitio: el camino lo pone la escena.
      const [x, y, z] = p[0];
      cadera.push(...[x, y, z - avance * (i / n)].map((v) => Math.round(v * 10000)));
    }
    const f = { dura: +dura.toFixed(4), n, giros: [largo, giros.length] };
    const a = Buffer.from(Uint16Array.from(giros).buffer);
    f.cadera = [largo + a.length, cadera.length];
    const b = Buffer.from(Int16Array.from(cadera).buffer);
    trozos.push(a, b);
    largo += a.length + b.length;
    if (c.anda) f.rapidez = +(avance / dura).toFixed(3);
    if (c.baila) {
      const { t, v } = compasDe(ps, idx);
      f.compas = +t.toFixed(4);
      f.fase = +faseDe(ps, idx, t).toFixed(4);
      console.log(sexo, nombre, `tiempo de ${t.toFixed(2)} s, encaja ${v.toFixed(2)}`);
    }
    fichas[sexo][nombre] = f;
  }
}
writeFileSync(join(SALIDA, 'movimientos.bin'), Buffer.concat(trozos));
writeFileSync(join(SALIDA, 'movimientos.json'), JSON.stringify({ huesos: usados, clips: fichas }));
console.log((largo / 1024) | 0, 'KB');
