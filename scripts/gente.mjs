#!/usr/bin/env node
/**
 * Prepara a las personas del concierto virtual (ADR-027) a partir de Microsoft
 * Rocketbox (MIT). Solo hace falta para cambiarlas: lo que produce ya está en
 * `src/lib/ui/concierto/recursos/gente/`.
 *
 *   node scripts/gente.mjs <carpeta con los recursos> [--solo-publico]
 *
 * La carpeta lleva `high/` (los modelos en glTF de rocketbox-threejs, MIT) y
 * tiene instalados `@gltf-transform/{core,extensions,functions}`, `meshoptimizer` y
 * `sharp`.
 *
 * De cada persona sale un `.bin` con su malla y sus gestos, y sus texturas. El mapa
 * de zonas dice qué es piel, pelo o ropa, para teñirlo sin tocar lo demás. De unas
 * cuantas sale además una versión ligera para el público, en una sola textura.
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const FUENTE = process.argv[2];
/** Rehace solo la versión ligera, y deja a las personas como están. */
const SOLO_PUBLICO = process.argv.includes('--solo-publico');
if (!FUENTE) {
  console.error('gente: falta la carpeta con los recursos de Rocketbox');
  process.exit(1);
}
const pide = createRequire(pathToFileURL(join(FUENTE, 'package.json')));
const de = (n) => import(pathToFileURL(pide.resolve(n)));
const { NodeIO } = await de('@gltf-transform/core');
const { ALL_EXTENSIONS } = await de('@gltf-transform/extensions');
const { dequantize } = await de('@gltf-transform/functions');
const { MeshoptDecoder, MeshoptSimplifier } = await de('meshoptimizer');
const sharp = (await de('sharp')).default;
await MeshoptDecoder.ready;
await MeshoptSimplifier.ready;
const io = new NodeIO()
  .registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({ 'meshopt.decoder': MeshoptDecoder });

const SALIDA = join(import.meta.dirname, '../src/lib/ui/concierto/recursos/gente');
/** Puntos por metro: cinco centésimas de milímetro en los gestos, una décima en la malla. */
const ESCALA = 10000;
const ZONAS = 512;

/**
 * Quién es quién. `publico`: también sale entre el público. `manga`: solo enseña las
 * manos, y su ropa se parece a la piel. `gorro`: lo que lleva en la cabeza no es pelo.
 * `borra`: un trozo de su ropa (en la textura) con un dibujo que recuerda a una marca.
 */
const PERSONAS = {
  m01: { de: 'Business_Female_01', publico: true },
  m02: { de: 'Business_Female_02' },
  m03: { de: 'Business_Female_04' },
  m04: { de: 'Female_Adult_01', publico: true },
  m05: { de: 'Female_Adult_02' },
  m06: { de: 'Female_Adult_03', publico: true },
  m07: { de: 'Female_Adult_04' },
  m08: { de: 'Female_Adult_05', manga: true },
  m09: { de: 'Female_Adult_06', publico: true, gorro: true },
  m10: { de: 'Female_Adult_07' },
  m11: { de: 'Female_Adult_08', publico: true },
  m12: { de: 'Female_Adult_11' },
  m13: { de: 'Female_Adult_12', publico: true },
  m14: { de: 'Female_Adult_13' },
  m15: { de: 'Female_Adult_15' },
  m16: { de: 'Female_Adult_17', publico: true },
  m17: { de: 'Female_Party_01' },
  m18: { de: 'Female_Party_02', publico: true },
  m19: { de: 'Sports_Female_02', publico: true },
  h01: { de: 'Business_Male_01' },
  h02: { de: 'Business_Male_04' },
  h03: { de: 'Business_Male_05' },
  h04: { de: 'Male_Adult_01', publico: true },
  h05: { de: 'Male_Adult_02', manga: true },
  h06: { de: 'Male_Adult_03' },
  h07: { de: 'Male_Adult_04', publico: true },
  h08: { de: 'Male_Adult_05', manga: true },
  h09: { de: 'Male_Adult_06', publico: true },
  h10: { de: 'Male_Adult_07', manga: true },
  h11: { de: 'Male_Adult_08' },
  h12: { de: 'Male_Adult_09', publico: true, borra: [0.447, 0.53, 0.59, 0.69] },
  h13: { de: 'Male_Adult_10' },
  h14: { de: 'Male_Adult_11' },
  h15: { de: 'Male_Adult_12', publico: true },
  h16: { de: 'Male_Adult_16', publico: true },
  h17: { de: 'Male_Adult_17', publico: true, gorro: true, borra: [0.505, 0.483, 0.57, 0.507] },
  h18: { de: 'Male_Adult_18', gorro: true },
  h19: { de: 'Male_Adult_20', publico: true },
  h20: { de: 'Delivery_Male_01', gorro: true },
  h21: { de: 'Wood_Male_01', gorro: true }
};

const dedos = ['0', '01', '02', '1', '11', '12', '2', '21', '22', '3', '31', '32', '4', '41', '42'];
const lado = (l) => [
  `${l} Clavicle`,
  `${l} UpperArm`,
  `${l} Forearm`,
  `${l} Hand`,
  ...dedos.map((d) => `${l} Finger${d}`)
];
const pierna = (l) => [`${l} Thigh`, `${l} Calf`, `${l} Foot`, `${l} Toe0`];
const HUESOS = [
  'Pelvis',
  'Spine',
  'Spine1',
  'Spine2',
  'Neck',
  'Head',
  ...lado('L'),
  ...lado('R'),
  ...pierna('L'),
  ...pierna('R'),
  'LEye',
  'REye'
];
/** Los que mueven a quien está entre el público: sin dedos ni ojos. */
const DE_LEJOS = HUESOS.filter((h) => !/Finger|Eye/.test(h));

const par = (n, w = 1) => ({ [`${n}Left`]: w, [`${n}Right`]: w });
/** Cada gesto de la cara, sumando los de la biblioteca. */
const GESTOS = {
  a: { VI_10_aa: 1 },
  e: { VI_11_E: 1 },
  i: { VI_12_I: 1 },
  o: { VI_13_O: 1 },
  u: { VI_14_U: 1 },
  p: { VI_01_PP: 1 },
  f: { VI_02_FF: 1 },
  sonrie: { ...par('MouthSmile', 0.9), ...par('CheekSquint', 0.35) },
  cejas: { BrowInnerUp: 0.8, ...par('BrowOuterUp', 0.8) },
  frunce: { ...par('BrowDown', 1), ...par('EyeSquint', 0.35) },
  cierra: { ...par('EyeBlink', 1) },
  entorna: { ...par('EyeSquint', 1), ...par('EyeBlink', 0.18) }
};

// ---------------------------------------------------------------- Geometría

const punto = (m, p) => [
  m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
  m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
  m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14]
];
const giro = (m, p) => [
  m[0] * p[0] + m[4] * p[1] + m[8] * p[2],
  m[1] * p[0] + m[5] * p[1] + m[9] * p[2],
  m[2] * p[0] + m[6] * p[1] + m[10] * p[2]
];
function por(a, b) {
  const r = new Array(16).fill(0);
  for (let c = 0; c < 4; c++)
    for (let f = 0; f < 4; f++)
      for (let k = 0; k < 4; k++) r[c * 4 + f] += a[k * 4 + f] * b[c * 4 + k];
  return r;
}
const sinPrefijo = (n) => n.replace(/^Bip01[ _]/, '').replace(/_/g, ' ');

/** A qué hueso de los nuestros va lo que movía uno de la cara. */
const aQuien = (n) => {
  const h = sinPrefijo(n);
  const i = HUESOS.indexOf(h);
  return i >= 0 ? i : HUESOS.indexOf('Head');
};

/** Las mallas de una persona, en metros y en reposo. */
function leerMallas(doc) {
  const partes = [];
  for (const nodo of doc.getRoot().listNodes()) {
    const [malla, piel] = [nodo.getMesh(), nodo.getSkin()];
    if (!malla || !piel) continue;
    const huesos = piel.listJoints();
    const M = huesos.map((h, i) =>
      por(h.getWorldMatrix(), piel.getInverseBindMatrices().getElement(i, []))
    );
    const cabeza = M[huesos.findIndex((h) => /Head$/.test(h.getName()))];
    const nombres = malla.getExtras().targetNames ?? [];
    for (const p of malla.listPrimitives()) partes.push(leerParte(p, M, huesos, cabeza, nombres));
  }
  return partes;
}

function leerParte(p, M, huesos, cabeza, nombres) {
  const [A, N, J, W, U] = ['POSITION', 'NORMAL', 'JOINTS_0', 'WEIGHTS_0', 'TEXCOORD_0'].map((k) =>
    p.getAttribute(k)
  );
  const r = { tipo: tipoDe(p.getMaterial().getName()), material: p.getMaterial() };
  Object.assign(r, { pos: [], nor: [], uv: [], huesos: [], pesos: [] });
  r.ind = [...p.getIndices().getArray()];
  for (let i = 0; i < A.getCount(); i++) {
    const [a, n, j, w] = [A, N, J, W].map((x) => x.getElement(i, []));
    const suma = w.reduce((x, y) => x + y, 0) || 1;
    const [q, o] = [
      [0, 0, 0],
      [0, 0, 0]
    ];
    const pesa = new Map();
    for (let k = 0; k < 4; k++) {
      if (!w[k]) continue;
      const [t, s] = [punto(M[j[k]], a), giro(M[j[k]], n)];
      for (let c = 0; c < 3; c++) {
        q[c] += (t[c] * w[k]) / suma;
        o[c] += (s[c] * w[k]) / suma;
      }
      const h = aQuien(huesos[j[k]].getName());
      pesa.set(h, (pesa.get(h) ?? 0) + w[k] / suma);
    }
    const l = Math.hypot(...o) || 1;
    const orden = [...pesa].sort((x, y) => y[1] - x[1]);
    while (orden.length < 4) orden.push([0, 0]);
    r.pos.push(q);
    r.nor.push(o.map((x) => x / l));
    r.uv.push(U.getElement(i, []));
    r.huesos.push(orden.slice(0, 4).map((x) => x[0]));
    r.pesos.push(enteros(orden.slice(0, 4).map((x) => x[1])));
  }
  r.gestos = sumarGestos(p, cabeza, nombres, r.pos.length);
  return r;
}

/** Pesos de 0 a 255 que suman 255 justos: si no, la malla se encoge. */
function enteros(w) {
  const e = w.map((x) => Math.round(x * 255));
  e[0] += 255 - e.reduce((a, b) => a + b, 0);
  return e;
}

function tipoDe(material) {
  if (/opacity|hair/i.test(material)) return 'pelo';
  if (/glasses/i.test(material)) return 'gafas';
  return /head/i.test(material) ? 'cara' : 'cuerpo';
}

function sumarGestos(p, cabeza, nombres, n) {
  const formas = p.listTargets();
  if (formas.length === 0) return null;
  const r = {};
  for (const [gesto, receta] of Object.entries(GESTOS)) {
    const s = new Float32Array(n * 3);
    for (const [clave, w] of Object.entries(receta)) {
      const i = nombres.findIndex((x) => x.endsWith(`_${clave}`));
      if (i < 0) throw new Error(`falta el gesto ${clave}`);
      const T = formas[i].getAttribute('POSITION');
      const e = [];
      for (let k = 0; k < n; k++) {
        T.getElement(k, e);
        const d = giro(cabeza, e);
        for (let c = 0; c < 3; c++) s[k * 3 + c] += d[c] * w;
      }
    }
    r[gesto] = s;
  }
  return r;
}

// ------------------------------------------------------------------ Zonas

async function pixeles(textura, lado, canales = 3) {
  const s = sharp(textura.getImage()).resize(lado, lado, { fit: 'fill' });
  const { data } = await (canales === 3 ? s.removeAlpha() : s.ensureAlpha())
    .raw()
    .toBuffer({ resolveWithObject: true });
  return data;
}

const lineal = (v) => (v > 10.31 ? ((v / 255 + 0.055) / 1.055) ** 2.4 : v / 3294.6);
function lab(r, g, b) {
  const [x, y, z] = [r, g, b].map(lineal);
  const f = (t) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const X = f((0.4124 * x + 0.3576 * y + 0.1805 * z) / 0.9505);
  const Y = f(0.2126 * x + 0.7152 * y + 0.0722 * z);
  const Z = f((0.0193 * x + 0.1192 * y + 0.9505 * z) / 1.089);
  return [116 * Y - 16, 500 * (X - Y), 200 * (Y - Z)];
}

/** Pinta en la textura los triángulos que cumplen algo. */
function rasterizar(parte, cual) {
  const m = new Uint8Array(ZONAS * ZONAS);
  for (let i = 0; i < parte.ind.length; i += 3) {
    const t = [parte.ind[i], parte.ind[i + 1], parte.ind[i + 2]];
    const v = cual(t);
    if (!v) continue;
    const q = t.map((k) => parte.uv[k].map((x) => (x - Math.floor(x)) * ZONAS));
    const [x0, x1] = [Math.min(...q.map((p) => p[0])), Math.max(...q.map((p) => p[0]))];
    const [y0, y1] = [Math.min(...q.map((p) => p[1])), Math.max(...q.map((p) => p[1]))];
    const area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
    if (!area) continue;
    for (let y = Math.max(0, Math.floor(y0 - 1)); y <= Math.min(ZONAS - 1, y1 + 1); y++)
      for (let x = Math.max(0, Math.floor(x0 - 1)); x <= Math.min(ZONAS - 1, x1 + 1); x++) {
        const [px, py] = [x + 0.5, y + 0.5];
        const a = ((q[1][0] - px) * (q[2][1] - py) - (q[2][0] - px) * (q[1][1] - py)) / area;
        const b = ((q[2][0] - px) * (q[0][1] - py) - (q[0][0] - px) * (q[2][1] - py)) / area;
        if (a > -0.08 && b > -0.08 && 1 - a - b > -0.08) m[y * ZONAS + x] = v;
      }
  }
  return m;
}

const suave = (a, b, x) => {
  const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const media = (v) => v.reduce((a, b) => a + b, 0) / Math.max(1, v.length);
const mediana = (v) => [...v].sort((a, b) => a - b)[v.length >> 1] ?? 0;

/** El color de la piel de alguien: el de su frente, mejillas y nariz. */
function pielDe(px) {
  const v = [];
  for (let y = ZONAS * 0.3; y < ZONAS * 0.5; y += 2)
    for (let x = ZONAS * 0.4; x < ZONAS * 0.6; x += 2) {
      const i = ((y | 0) * ZONAS + (x | 0)) * 3;
      v.push([px[i], px[i + 1], px[i + 2]]);
    }
  const l = v.map((c) => lab(...c));
  const m = [0, 1, 2].map((k) => mediana(l.map((c) => c[k])));
  const cerca = v.filter((_, i) => Math.hypot(...l[i].map((x, k) => x - m[k])) < 14);
  return { lab: m, rgb: [0, 1, 2].map((k) => media(cerca.map((c) => lineal(c[k])))) };
}

/** Cuánto se parece un color a esa piel: importa más el tono que la luz. */
function esPiel(c, piel) {
  const [L, a, b] = lab(...c);
  const [P, A, B] = piel;
  const tono = Math.hypot(a - A, b - B) / Math.max(12, Math.hypot(A, B));
  const luz = L < P ? (P - L) / P : (L - P) / (100 - P + 25);
  return 1 - suave(0.34, 0.62, Math.hypot(tono, luz * 0.62));
}

/** El color que domina en una zona, para teñir solo la tela y no sus adornos. */
function dominante(px, zona, cual, piel) {
  const cubos = new Map();
  for (let i = 0; i < zona.length; i++) {
    if (zona[i] !== cual || piel[i * 3] > 90) continue;
    const c = lab(px[i * 3], px[i * 3 + 1], px[i * 3 + 2]);
    const k = `${Math.round(c[1] / 9)},${Math.round(c[2] / 9)},${Math.round(c[0] / 22)}`;
    const s = cubos.get(k) ?? { n: 0, c: [0, 0, 0] };
    s.n += 1;
    c.forEach((x, j) => (s.c[j] += x));
    cubos.set(k, s);
  }
  const g = [...cubos.values()].sort((a, b) => b.n - a.n)[0];
  return g ? g.c.map((x) => x / g.n) : null;
}

function difuminar(m, canal, n = 1) {
  for (let v = 0; v < n; v++) {
    const o = Float32Array.from({ length: ZONAS * ZONAS }, (_, i) => m[i * 3 + canal]);
    for (let y = 1; y < ZONAS - 1; y++)
      for (let x = 1; x < ZONAS - 1; x++) {
        const i = y * ZONAS + x;
        m[i * 3 + canal] = Math.round(
          (o[i] * 4 + (o[i - 1] + o[i + 1] + o[i - ZONAS] + o[i + ZONAS]) * 2 +
            o[i - ZONAS - 1] + o[i - ZONAS + 1] + o[i + ZONAS - 1] + o[i + ZONAS + 1]) / 16
        );
      }
  }
}

/** Una zona por color sale con agujeros y motas: se queda lo que dicen sus vecinos. */
function limpiar(m, canal, radio) {
  const N = ZONAS + 1;
  const s = new Float64Array(N * N);
  for (let y = 0; y < ZONAS; y++)
    for (let x = 0; x < ZONAS; x++)
      s[(y + 1) * N + x + 1] =
        m[(y * ZONAS + x) * 3 + canal] + s[y * N + x + 1] + s[(y + 1) * N + x] - s[y * N + x];
  for (let y = 0; y < ZONAS; y++)
    for (let x = 0; x < ZONAS; x++) {
      const [a, b] = [Math.max(0, x - radio), Math.min(ZONAS, x + radio + 1)];
      const [c, d] = [Math.max(0, y - radio), Math.min(ZONAS, y + radio + 1)];
      const t = (s[d * N + b] - s[c * N + b] - s[d * N + a] + s[c * N + a]) / ((b - a) * (d - c));
      m[(y * ZONAS + x) * 3 + canal] = Math.round(255 * suave(0.36, 0.62, t / 255));
    }
}

/** Los ojos y el interior de la boca están juntos abajo a la izquierda. */
const bocaYOjos = (x, y) => x < 0.34 && y > 0.6 && y - 0.6 > (x - 0.2) * 1.2;

/** Cuánto cambia la luz alrededor de cada punto: el pelo tiene hebras y la piel no. */
function hebras(px) {
  const L = Float32Array.from({ length: ZONAS * ZONAS }, (_, i) => lab(px[i * 3], px[i * 3 + 1], px[i * 3 + 2])[0]);
  const r = new Float32Array(ZONAS * ZONAS);
  for (let y = 3; y < ZONAS - 3; y++)
    for (let x = 3; x < ZONAS - 3; x++) {
      let [s, q] = [0, 0];
      for (let b = -3; b <= 3; b++)
        for (let a = -3; a <= 3; a++) {
          const v = L[(y + b) * ZONAS + x + a];
          s += v;
          q += v * v;
        }
      r[y * ZONAS + x] = Math.sqrt(Math.max(0, q / 49 - (s / 49) ** 2));
    }
  // Entre hebra y hebra también es pelo: cuenta lo que hay alrededor.
  const o = new Float32Array(ZONAS * ZONAS);
  for (const [paso, de, a] of [[1, r, o], [ZONAS, o, r]])
    for (let i = 8 * paso; i < de.length - 8 * paso; i++) {
      let t = 0;
      for (let k = -8; k <= 8; k++) t += de[i + k * paso];
      a[i] = t / 17;
    }
  return r;
}

/** De las cejas a la barbilla, que está en el mismo sitio en todas las texturas. */
const deLaCara = (x, y) => 1 - suave(0.8, 1.1, Math.hypot((x - 0.5) / 0.15, (y - 0.36) / 0.17));

async function zonasDeCara(parte, piel, gorro) {
  const px = await pixeles(parte.material.getBaseColorTexture(), ZONAS);
  const rug = parte.material.getMetallicRoughnessTexture();
  const ru = rug ? await pixeles(rug, ZONAS) : null;
  const hay = rasterizar(parte, () => 1);
  const h = hebras(px);
  const m = Buffer.alloc(ZONAS * ZONAS * 3);
  const pelo = [];
  for (let i = 0; i < hay.length; i++) {
    const [x, y] = [(i % ZONAS) / ZONAS, Math.floor(i / ZONAS) / ZONAS];
    const c = [px[i * 3], px[i * 3 + 1], px[i * 3 + 2]];
    m[i * 3 + 2] = ru ? ru[i * 3 + 1] : 150;
    if (bocaYOjos(x, y)) continue;
    // Por debajo de la barbilla todo es cuello, menos el pelo que cuelga aparte.
    const cuello = y > 0.42 && y < 0.78 && Math.abs(x - 0.5) < 0.4;
    const oreja = Math.hypot(Math.abs(x - 0.5) - 0.235, (y - 0.33) * 0.8) < 0.045;
    const liso = cuello || oreja || deLaCara(x, y) > 0.1 ? 1 : 1 - suave(1.5, 2.6, h[i]);
    m[i * 3] = Math.round(255 * esPiel(c, piel.lab) * liso);
  }
  limpiar(m, 0, 5);
  // La cara es piel aunque tenga sombras, cejas o labios: el tinte los acompaña.
  for (let i = 0; i < hay.length; i++) {
    const [x, y] = [(i % ZONAS) / ZONAS, Math.floor(i / ZONAS) / ZONAS];
    if (!bocaYOjos(x, y)) m[i * 3] = Math.max(m[i * 3], Math.round(255 * deLaCara(x, y)));
    if (!hay[i] || bocaYOjos(x, y)) continue;
    m[i * 3 + 1] = gorro ? 0 : 255 - m[i * 3];
    if (m[i * 3] < 20) pelo.push([px[i * 3], px[i * 3 + 1], px[i * 3 + 2]].map(lineal));
  }
  difuminar(m, 0, 2);
  difuminar(m, 1, 1);
  const color = pelo.length > 200 ? [0, 1, 2].map((k) => media(pelo.map((c) => c[k]))) : [0.02, 0.014, 0.01];
  return { mapa: m, pelo: color };
}

const [PIE, PUNTA, MUSLO, PANTORRILLA, MANO] = ['Foot', 'Toe0', 'Thigh', 'Calf', 'Hand'].map((h) =>
  HUESOS.flatMap((x, i) => (x.endsWith(h) ? [i] : []))
);
const DEDO = HUESOS.flatMap((x, i) => (/Finger/.test(x) ? [i] : []));

async function zonasDeCuerpo(parte, piel, manga) {
  const px = await pixeles(parte.material.getBaseColorTexture(), ZONAS);
  const manda = parte.huesos.map((h) => h[0]);
  const deEsos = (t, lista) => t.filter((k) => lista.includes(manda[k])).length >= 2;
  const cadera = 0.95;
  const zona = rasterizar(parte, (t) => {
    if (deEsos(t, [...PIE, ...PUNTA])) return 4;
    if (deEsos(t, [...MANO, ...DEDO])) return 3;
    if (deEsos(t, [...MUSLO, ...PANTORRILLA])) return 2;
    return media(t.map((k) => parte.pos[k][1])) < cadera ? 2 : 1;
  });
  const m = Buffer.alloc(ZONAS * ZONAS * 3);
  const luces = [[], []];
  for (let i = 0; i < zona.length; i++) {
    const c = [px[i * 3], px[i * 3 + 1], px[i * 3 + 2]];
    if (zona[i] === 0 || zona[i] === 4 || (manga && zona[i] !== 3)) continue;
    m[i * 3] = Math.round(255 * esPiel(c, piel.lab));
  }
  limpiar(m, 0, 4);
  const telas = [1, 2].map((z) => dominante(px, zona, z, m));
  for (let i = 0; i < zona.length; i++) {
    const t = telas[zona[i] - 1];
    if (!t || zona[i] > 2) continue;
    const c = [px[i * 3], px[i * 3 + 1], px[i * 3 + 2]];
    const l = lab(...c);
    const lejos = Math.hypot((l[0] - t[0]) * 0.42, l[1] - t[1], l[2] - t[2]);
    const es = (1 - suave(15, 27, lejos)) * (1 - m[i * 3] / 255);
    m[i * 3 + zona[i]] = Math.round(255 * es);
    if (es > 0.8) luces[zona[i] - 1].push(0.2126 * lineal(c[0]) + 0.7152 * lineal(c[1]) + 0.0722 * lineal(c[2]));
  }
  for (const k of [0, 1, 2]) difuminar(m, k, 1);
  return { mapa: m, luz: luces.map((l) => (l.length > 300 ? media(l) : 0)), zona };
}

// ---------------------------------------------------------------- Escribir

class Archivo {
  #trozos = [];
  #largo = 0;
  poner(v) {
    const b = Buffer.from(v.buffer, v.byteOffset, v.byteLength);
    const de = this.#largo;
    this.#trozos.push(b);
    this.#largo += b.length;
    const falta = (4 - (this.#largo % 4)) % 4;
    if (falta) {
      this.#trozos.push(Buffer.alloc(falta));
      this.#largo += falta;
    }
    return [de, v.length];
  }
  get datos() {
    return Buffer.concat(this.#trozos);
  }
}

const cortos = (v) => Int16Array.from(v, (x) => Math.max(-32768, Math.min(32767, Math.round(x))));

function escribirParte(a, p) {
  const f = {
    pos: a.poner(cortos(p.pos.flat().map((x) => x * ESCALA))),
    nor: a.poner(Int8Array.from(p.nor.flatMap((n) => [...n, 0]), (x) => Math.round(x * 127))),
    uv: a.poner(Uint16Array.from(p.uv.flat(), (x) => Math.round(Math.max(0, Math.min(1, x)) * 65535))),
    ind: a.poner(Uint16Array.from(p.ind)),
    huesos: a.poner(Uint8Array.from(p.huesos.flat())),
    pesos: a.poner(Uint8Array.from(p.pesos.flat()))
  };
  if (p.gestos) {
    f.gestos = {};
    for (const [g, s] of Object.entries(p.gestos)) {
      // Solo los puntos que se mueven.
      const quien = [];
      const cuanto = [];
      for (let i = 0; i < p.pos.length; i++) {
        const d = [s[i * 3], s[i * 3 + 1], s[i * 3 + 2]];
        if (Math.hypot(...d) < 0.00012) continue;
        quien.push(i);
        cuanto.push(...d.map((x) => x * ESCALA));
      }
      if (quien.length > 0) f.gestos[g] = [a.poner(Uint16Array.from(quien)), a.poner(cortos(cuanto))];
    }
  }
  return f;
}

/** Junta partes del mismo tipo: menos dibujos. */
function juntar(partes) {
  const r = { ...partes[0], pos: [], nor: [], uv: [], huesos: [], pesos: [], ind: [] };
  const n = partes.reduce((s, p) => s + p.pos.length, 0);
  r.gestos = partes.some((p) => p.gestos)
    ? Object.fromEntries(Object.keys(GESTOS).map((g) => [g, new Float32Array(n * 3)]))
    : null;
  for (const p of partes) {
    const base = r.pos.length;
    for (const k of ['pos', 'nor', 'uv', 'huesos', 'pesos']) r[k].push(...p[k]);
    r.ind.push(...p.ind.map((i) => i + base));
    if (p.gestos) for (const g of Object.keys(GESTOS)) r.gestos[g].set(p.gestos[g], base * 3);
  }
  return r;
}

/** Tapa un trozo de una textura con la tela que lo rodea. */
async function borrar(textura, [x0, y0, x1, y1]) {
  const { data, info } = await sharp(textura.getImage()).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const { width: w, height: h } = info;
  const [a, b, c, d] = [x0 * w, y0 * h, x1 * w, y1 * h].map(Math.round);
  const en = (x, y, k) => {
    let t = 0;
    for (let j = -3; j <= 3; j++) for (let i = -3; i <= 3; i++) t += data[((y + j) * w + x + i) * 3 + k];
    return t / 49;
  };
  const o = Buffer.from(data);
  for (let y = b; y < d; y++)
    for (let x = a; x < c; x++) {
      const [u, v] = [(x - a) / (c - a), (y - b) / (d - b)];
      // Cada borde pesa más cuanto más cerca; la trama se toma de la tela de debajo.
      const p = [1 / (u + 0.01), 1 / (1.01 - u), 1 / (v + 0.01), 1 / (1.01 - v)];
      const total = p.reduce((s, q) => s + q);
      for (let k = 0; k < 3; k++) {
        const [i, z] = [(y * w + x) * 3 + k, Math.min(h - 5, d + 4 + ((y - b) % 40))];
        const trama = data[(z * w + x) * 3 + k] - en(x, z, k);
        const tela = p[0] * en(a - 4, y, k) + p[1] * en(c + 4, y, k) + p[2] * en(x, b - 4, k) + p[3] * en(x, d + 4, k);
        o[i] = Math.max(0, Math.min(255, tela / total + trama));
      }
    }
  textura.setImage(await sharp(o, { raw: { width: w, height: h, channels: 3 } }).png({ compressionLevel: 1 }).toBuffer());
  textura.setMimeType('image/png');
}

const guardar = (textura, nombre, lado, q, alfa = false) =>
  sharp(textura.getImage())
    .resize(lado, lado, { fit: 'fill', kernel: 'lanczos3' })
    .webp({ quality: q, alphaQuality: alfa ? 90 : 100, effort: 6, smartSubsample: true })
    .toFile(join(SALIDA, `${nombre}.webp`));

const zonasA = (m, nombre) =>
  sharp(m, { raw: { width: ZONAS, height: ZONAS, channels: 3 } })
    .webp({ quality: 88, effort: 6, smartSubsample: true })
    .toFile(join(SALIDA, `${nombre}.webp`));

/** El esqueleto en reposo: cada hueso, su padre y su sitio frente a él. */
function esqueletoDe(doc) {
  const nodos = new Map(doc.getRoot().listNodes().map((n) => [sinPrefijo(n.getName()), n]));
  return HUESOS.map((h) => {
    const n = nodos.get(h);
    let p = n.getParentNode();
    while (p && !HUESOS.includes(sinPrefijo(p.getName()))) p = p.getParentNode();
    const giros = n.getWorldRotation();
    return {
      n: h,
      padre: p ? HUESOS.indexOf(sinPrefijo(p.getName())) : -1,
      sitio: n.getWorldTranslation().map((x) => +x.toFixed(5)),
      giro: giros.map((x) => +x.toFixed(6))
    };
  });
}

// ---------------------------------------------------------------- Público

const CELDA = 384;
/** Triángulos de cada versión, de la más cercana a la más lejana. */
const DETALLE = [1500, 640, 220];
/** Una cara sin el interior de la boca, que está siempre en la misma esquina. */
const sinBoca = (p) => {
  const dentro = (i) => p.uv[i][0] < 0.13 && p.uv[i][1] > 0.6;
  const ind = [];
  for (let t = 0; t < p.ind.length; t += 3)
    if (![0, 1, 2].every((k) => dentro(p.ind[t + k]))) ind.push(p.ind[t], p.ind[t + 1], p.ind[t + 2]);
  return { ...p, ind };
};

/** A qué parte pertenece cada hueso: juntar dos partes al simplificar deja alas al moverse. */
const PARTE_DE = DE_LEJOS.map((n) => {
  if (/UpperArm|Forearm|Hand/.test(n)) return n[0] === 'L' ? [1, 0, 0] : [-1, 0, 0];
  if (/Thigh|Calf|Foot|Toe/.test(n)) return [0, n[0] === 'L' ? 1 : -1, 0];
  return /Head|Neck/.test(n) ? [0, 0, 1] : [0, 0, 0];
});

/** Una versión ligera: `meta` triángulos, con los huesos que se ven de lejos. */
function aligerar(partes, meta) {
  const [pos, uv, nor, hue, pes, ind] = [[], [], [], [], [], []];
  partes.forEach((p, k) => {
    const base = pos.length / 3;
    p.pos.forEach((v, i) => {
      pos.push(...v);
      nor.push(...p.nor[i]);
      // La cara a la izquierda de su celda y el cuerpo a la derecha.
      uv.push((k + Math.max(0.004, Math.min(0.996, p.uv[i][0]))) / 2, Math.max(0.002, Math.min(0.998, p.uv[i][1])));
      const m = new Map();
      p.huesos[i].forEach((h, j) => {
        const n = HUESOS[h];
        const a = /Finger/.test(n) ? `${n[0]} Hand` : /Eye/.test(n) ? 'Head' : n;
        const d = DE_LEJOS.indexOf(a);
        m.set(d, (m.get(d) ?? 0) + p.pesos[i][j]);
      });
      const o = [...m].sort((a, b) => b[1] - a[1]).slice(0, 2);
      const s = o.reduce((a, b) => a + b[1], 0);
      hue.push(o[0][0], o[1]?.[0] ?? 0);
      const w = Math.round((o[0][1] / s) * 255);
      pes.push(w, 255 - w);
    });
    ind.push(...p.ind.map((i) => i + base));
  });
  const atr = new Float32Array((pos.length / 3) * 8);
  for (let i = 0; i < pos.length / 3; i++) {
    const w = pes[i * 2] / 255;
    const parte = [0, 1, 2].map(
      (k) => PARTE_DE[hue[i * 2]][k] * w + PARTE_DE[hue[i * 2 + 1]][k] * (1 - w)
    );
    atr.set([nor[i * 3], nor[i * 3 + 1], nor[i * 3 + 2], uv[i * 2], uv[i * 2 + 1], ...parte], i * 8);
  }
  const [nuevo] = MeshoptSimplifier.simplifyWithAttributes(
    Uint32Array.from(ind),
    Float32Array.from(pos),
    3,
    atr,
    8,
    [0.12, 0.12, 0.12, 0.3, 0.3, 0.5, 0.5, 0.5],
    null,
    meta * 3,
    1,
    ['Prune']
  );
  const cual = new Map();
  const r = { pos: [], nor: [], uv: [], huesos: [], pesos: [], ind: [] };
  for (const i of nuevo) {
    if (!cual.has(i)) {
      cual.set(i, cual.size);
      r.pos.push(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
      r.nor.push(nor[i * 3], nor[i * 3 + 1], nor[i * 3 + 2], 0);
      r.uv.push(uv[i * 2], uv[i * 2 + 1]);
      r.huesos.push(hue[i * 2], hue[i * 2 + 1]);
      r.pesos.push(pes[i * 2], pes[i * 2 + 1]);
    }
    r.ind.push(cual.get(i));
  }
  return r;
}

function escribirLejana(a, m) {
  return {
    pos: a.poner(cortos(m.pos.map((x) => x * ESCALA))),
    nor: a.poner(Int8Array.from(m.nor, (x) => Math.round(x * 127))),
    uv: a.poner(Uint16Array.from(m.uv, (x) => Math.round(x * 65535))),
    huesos: a.poner(Uint8Array.from(m.huesos)),
    pesos: a.poner(Uint8Array.from(m.pesos)),
    ind: a.poner(Uint16Array.from(m.ind))
  };
}

/** Sus dos texturas en su celda; en la transparencia, qué parte de la ropa se tiñe. */
async function celda(cara, cuerpo, zonas) {
  const [a, b] = await Promise.all(
    [cara, cuerpo].map((p) => pixeles(p.material.getBaseColorTexture(), CELDA))
  );
  const s = Buffer.alloc(CELDA * 2 * CELDA * 4);
  for (let y = 0; y < CELDA; y++)
    for (let x = 0; x < CELDA; x++) {
      const [i, o] = [(y * CELDA + x) * 3, (y * CELDA * 2 + x) * 4];
      s.set([a[i], a[i + 1], a[i + 2], 255], o);
      const k = ZONAS / CELDA;
      const z = zonas[(Math.floor(y * k) * ZONAS + Math.floor(x * k)) * 3 + 1];
      s.set([b[i], b[i + 1], b[i + 2], 255 - Math.round(z * 0.9)], o + CELDA * 4);
    }
  return s;
}

/** El archivo y las texturas de alguien, y su ficha en el índice. */
async function escribirPersona(id, { cara, cuerpo, pelo, gafas }, { gorro, piel, zc, zb }) {
  const a = new Archivo();
  const ficha = {
    ...(gorro && { gorro }),
    piel: piel.rgb.map((x) => +x.toFixed(4)),
    pelo: zc.pelo.map((x) => +x.toFixed(4)),
    telas: zb.luz.map((x) => +x.toFixed(4)),
    partes: { cara: escribirParte(a, cara), cuerpo: escribirParte(a, cuerpo) }
  };
  if (pelo) ficha.partes.pelo = escribirParte(a, pelo);
  if (gafas) ficha.partes.gafas = escribirParte(a, gafas);
  indice.gente[id] = ficha;
  writeFileSync(join(SALIDA, `${id}.bin`), a.datos);
  const color = (p) => p.material.getBaseColorTexture();
  await Promise.all([
    guardar(color(cara), `${id}-cara`, 1536, 80),
    guardar(color(cuerpo), `${id}-cuerpo`, 1024, 82),
    guardar(cara.material.getNormalTexture(), `${id}-cara-relieve`, 1024, 78),
    guardar(cuerpo.material.getNormalTexture(), `${id}-cuerpo-relieve`, 1024, 78),
    pelo && guardar(color(pelo), `${id}-pelo`, 1024, 80, true),
    zonasA(zc.mapa, `${id}-cara-zonas`),
    zonasA(zb.mapa, `${id}-cuerpo-zonas`)
  ]);
}

// ------------------------------------------------------------------- Todo

if (!SOLO_PUBLICO) rmSync(SALIDA, { recursive: true, force: true });
mkdirSync(SALIDA, { recursive: true });
const indice = SOLO_PUBLICO
  ? { ...JSON.parse(readFileSync(join(SALIDA, 'gente.json'), 'utf8')), publico: [] }
  : { escala: ESCALA, huesos: {}, lejanos: DE_LEJOS.map((h) => HUESOS.indexOf(h)), gente: {}, publico: [] };
const publico = new Archivo();
const celdas = [];

for (const [id, { de: nombre, publico: enPublico, manga = false, gorro = false, borra }] of Object.entries(PERSONAS)) {
  if (SOLO_PUBLICO && !enPublico) continue;
  const doc = await io.read(join(FUENTE, 'high', `${nombre}.high.glb`));
  await doc.transform(dequantize());
  const sexo = id[0];
  indice.huesos[sexo] ??= esqueletoDe(doc);
  const partes = leerMallas(doc);
  const una = (t) => {
    const v = partes.filter((p) => p.tipo === t);
    return v.length > 0 ? juntar(v) : null;
  };
  const [cara, cuerpo, pelo, gafas] = ['cara', 'cuerpo', 'pelo', 'gafas'].map(una);
  if (borra) await borrar(cuerpo.material.getBaseColorTexture(), borra);
  const piel = pielDe(await pixeles(cara.material.getBaseColorTexture(), ZONAS));
  const [zc, zb] = await Promise.all([zonasDeCara(cara, piel, gorro), zonasDeCuerpo(cuerpo, piel, manga)]);
  if (!SOLO_PUBLICO)
    await escribirPersona(id, { cara, cuerpo, pelo, gafas }, { gorro, piel, zc, zb });
  if (enPublico) {
    // Los dientes y la lengua no se ven desde el escenario.
    const ligeras = [sinBoca(cara), cuerpo];
    indice.publico.push({
      sexo,
      telas: zb.luz[0] ? +zb.luz[0].toFixed(4) : 0,
      mallas: DETALLE.map((n) => escribirLejana(publico, aligerar(ligeras, n)))
    });
    celdas.push(await celda(cara, cuerpo, zb.mapa));
  }
  console.log(id, nombre, cara.pos.length, cuerpo.pos.length, pelo?.pos.length ?? 0);
}

const COLUMNAS = 4;
const filas = Math.ceil(celdas.length / COLUMNAS);
const ancha = CELDA * 2 * COLUMNAS;
const hoja = Buffer.alloc(ancha * CELDA * filas * 4);
celdas.forEach((c, i) => {
  const [x, y] = [(i % COLUMNAS) * CELDA * 2, Math.floor(i / COLUMNAS) * CELDA];
  for (let f = 0; f < CELDA; f++)
    c.copy(hoja, ((y + f) * ancha + x) * 4, f * CELDA * 8, (f + 1) * CELDA * 8);
});
await sharp(hoja, { raw: { width: ancha, height: CELDA * filas, channels: 4 } })
  .webp({ quality: 82, alphaQuality: 90, effort: 6, exact: true })
  .toFile(join(SALIDA, 'publico.webp'));
indice.rejilla = [COLUMNAS, filas];
writeFileSync(join(SALIDA, 'publico.bin'), publico.datos);
writeFileSync(join(SALIDA, 'gente.json'), JSON.stringify(indice));
console.log('listo');
