/**
 * Romanización local para el modo bilingüe de las letras: cirílico, griego,
 * kana japonés y hangul coreano al alfabeto latino. Son tablas propias y
 * algoritmos públicos (la descomposición del hangul es la del estándar
 * Unicode); nada sale del equipo.
 *
 * El kanji y el chino no se romanizan: su lectura depende del contexto y no
 * se inventa. Lo que no se sabe pasar se deja como está.
 */

const CIRILICO: Record<string, string> = {
  а: 'a',
  б: 'b',
  в: 'v',
  г: 'g',
  д: 'd',
  е: 'e',
  ё: 'yo',
  ж: 'zh',
  з: 'z',
  и: 'i',
  й: 'y',
  к: 'k',
  л: 'l',
  м: 'm',
  н: 'n',
  о: 'o',
  п: 'p',
  р: 'r',
  с: 's',
  т: 't',
  у: 'u',
  ф: 'f',
  х: 'kh',
  ц: 'ts',
  ч: 'ch',
  ш: 'sh',
  щ: 'shch',
  ъ: '',
  ы: 'y',
  ь: '',
  э: 'e',
  ю: 'yu',
  я: 'ya',
  і: 'i',
  ї: 'yi',
  є: 'ye',
  ґ: 'g',
  ў: 'u'
};

const GRIEGO: Record<string, string> = {
  α: 'a',
  ά: 'a',
  β: 'v',
  γ: 'g',
  δ: 'd',
  ε: 'e',
  έ: 'e',
  ζ: 'z',
  η: 'i',
  ή: 'i',
  θ: 'th',
  ι: 'i',
  ί: 'i',
  ϊ: 'i',
  ΐ: 'i',
  κ: 'k',
  λ: 'l',
  μ: 'm',
  ν: 'n',
  ξ: 'x',
  ο: 'o',
  ό: 'o',
  π: 'p',
  ρ: 'r',
  σ: 's',
  ς: 's',
  τ: 't',
  υ: 'y',
  ύ: 'y',
  ϋ: 'y',
  ΰ: 'y',
  φ: 'f',
  χ: 'ch',
  ψ: 'ps',
  ω: 'o',
  ώ: 'o'
};

/** Hiragana; el katakana se pasa a hiragana antes de buscar. */
const KANA: Record<string, string> = {
  あ: 'a',
  い: 'i',
  う: 'u',
  え: 'e',
  お: 'o',
  か: 'ka',
  き: 'ki',
  く: 'ku',
  け: 'ke',
  こ: 'ko',
  が: 'ga',
  ぎ: 'gi',
  ぐ: 'gu',
  げ: 'ge',
  ご: 'go',
  さ: 'sa',
  し: 'shi',
  す: 'su',
  せ: 'se',
  そ: 'so',
  ざ: 'za',
  じ: 'ji',
  ず: 'zu',
  ぜ: 'ze',
  ぞ: 'zo',
  た: 'ta',
  ち: 'chi',
  つ: 'tsu',
  て: 'te',
  と: 'to',
  だ: 'da',
  ぢ: 'ji',
  づ: 'zu',
  で: 'de',
  ど: 'do',
  な: 'na',
  に: 'ni',
  ぬ: 'nu',
  ね: 'ne',
  の: 'no',
  は: 'ha',
  ひ: 'hi',
  ふ: 'fu',
  へ: 'he',
  ほ: 'ho',
  ば: 'ba',
  び: 'bi',
  ぶ: 'bu',
  べ: 'be',
  ぼ: 'bo',
  ぱ: 'pa',
  ぴ: 'pi',
  ぷ: 'pu',
  ぺ: 'pe',
  ぽ: 'po',
  ま: 'ma',
  み: 'mi',
  む: 'mu',
  め: 'me',
  も: 'mo',
  や: 'ya',
  ゆ: 'yu',
  よ: 'yo',
  ら: 'ra',
  り: 'ri',
  る: 'ru',
  れ: 're',
  ろ: 'ro',
  わ: 'wa',
  を: 'o',
  ん: 'n',
  ゔ: 'vu',
  ぁ: 'a',
  ぃ: 'i',
  ぅ: 'u',
  ぇ: 'e',
  ぉ: 'o'
};
const PEQUENAS: Record<string, string> = { ゃ: 'ya', ゅ: 'yu', ょ: 'yo' };

const HANGUL_INICIAL = [
  'g',
  'kk',
  'n',
  'd',
  'tt',
  'r',
  'm',
  'b',
  'pp',
  's',
  'ss',
  '',
  'j',
  'jj',
  'ch',
  'k',
  't',
  'p',
  'h'
];
const HANGUL_VOCAL = [
  'a',
  'ae',
  'ya',
  'yae',
  'eo',
  'e',
  'yeo',
  'ye',
  'o',
  'wa',
  'wae',
  'oe',
  'yo',
  'u',
  'wo',
  'we',
  'wi',
  'yu',
  'eu',
  'ui',
  'i'
];
const HANGUL_FINAL = [
  '',
  'k',
  'k',
  'k',
  'n',
  'n',
  'n',
  't',
  'l',
  'k',
  'm',
  'l',
  'l',
  'l',
  'p',
  'l',
  'm',
  'p',
  'p',
  't',
  't',
  'ng',
  't',
  't',
  'k',
  't',
  'p',
  't'
];

function hangul(c: number): string {
  const s = c - 0xac00;
  const i = Math.floor(s / 588);
  const v = Math.floor((s % 588) / 28);
  const f = s % 28;
  return (HANGUL_INICIAL[i] ?? '') + (HANGUL_VOCAL[v] ?? '') + (HANGUL_FINAL[f] ?? '');
}

/** Si un texto tiene letras que no son del alfabeto latino que se sepan pasar. */
export function necesitaRomanizar(texto: string): boolean {
  return /[\u0370-\u03ff\u0400-\u04ff\u3040-\u30ff\uac00-\ud7a3]/.test(texto);
}

function mayuscula(original: string, latino: string): string {
  return original !== original.toLowerCase() && latino.length > 0
    ? latino.charAt(0).toUpperCase() + latino.slice(1)
    : latino;
}

/** Katakana a hiragana: el mismo bloque desplazado 0x60. */
function aHiragana(letra: string): string {
  const c = letra.codePointAt(0) ?? 0;
  return c >= 0x30a1 && c <= 0x30f6 ? String.fromCodePoint(c - 0x60) : letra;
}

/** Una letra que no es kana: cirílico, griego, hangul o tal cual. */
function letraSuelta(original: string): string {
  const minuscula = original.toLowerCase();
  const cirilico = CIRILICO[minuscula];
  if (cirilico !== undefined) return mayuscula(original, cirilico);
  const griego = GRIEGO[minuscula];
  if (griego !== undefined) return mayuscula(original, griego);
  const c = original.codePointAt(0) ?? 0;
  if (c >= 0xac00 && c <= 0xd7a3) return hangul(c);
  return original;
}

/** La sílaba de un kana con la pequeña que la sigue (きょ = kyo); `junta` si la usó. */
function silabaKana(kana: string, siguiente: string): { silaba: string; junta: boolean } {
  const silaba = KANA[kana] ?? '';
  const y = PEQUENAS[aHiragana(siguiente)];
  if (y === undefined || !silaba.endsWith('i')) return { silaba, junta: false };
  const base = silaba.slice(0, -1);
  return { silaba: /(sh|ch|j)$/.test(base) ? base + y.slice(1) : base + y, junta: true };
}

/** La consonante doblada por el tsu pequeño (っ): «chotto», «kitte». */
function doblar(silaba: string): string {
  return (silaba.startsWith('ch') ? 't' : silaba.charAt(0)) + silaba;
}

/** Lo que añade una letra a la salida y cuántas letras consume. */
function paso(
  letras: string[],
  k: number,
  salida: string,
  duplicar: boolean
): { texto: string; avance: number; duplicar: boolean } {
  const original = letras[k] ?? '';
  const kana = aHiragana(original);
  if (kana === 'っ') return { texto: '', avance: 1, duplicar: true };
  if (original === 'ー') return { texto: salida.slice(-1), avance: 1, duplicar };
  if (kana in KANA) {
    const { silaba, junta } = silabaKana(kana, letras[k + 1] ?? '');
    return { texto: duplicar ? doblar(silaba) : silaba, avance: junta ? 2 : 1, duplicar: false };
  }
  return { texto: letraSuelta(original), avance: 1, duplicar };
}

/** El texto con lo que se sabe pasar en alfabeto latino. */
export function romanizar(texto: string): string {
  const letras = Array.from(texto.normalize('NFC'));
  let salida = '';
  let duplicar = false;
  let k = 0;
  while (k < letras.length) {
    const p = paso(letras, k, salida, duplicar);
    salida += p.texto;
    duplicar = p.duplicar;
    k += p.avance;
  }
  return salida;
}
