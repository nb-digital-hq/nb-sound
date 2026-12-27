/** The Lyrics view texts, in English. */

import type { TextosLetras } from './es-letras';
import type { Forma } from './forma';

export const enLetras: Forma<TextosLetras> = {
  controles: 'Lyrics tools',
  modo: 'How to show the lyrics',
  modos: {
    actual: 'Classic',
    enfasis: 'Emphasis',
    soloLinea: 'Just the line',
    progresivo: 'Progressive karaoke',
    dobleLinea: 'Two lines',
    escenario: 'Stage',
    teleprompter: 'Teleprompter',
    bilingue: 'Bilingual',
    pulso: 'Pulse',
    sinLetra: 'No lyrics'
  },
  cuenta: 'Get ready',
  buscar: {
    campo: 'Search for a line',
    resultados: 'Matching lines',
    sinCoincidencias: 'No line matches.',
    irAlVerso: (tiempo: string) => `Go to ${tiempo}`,
    sinTiempo: 'No time in the song',
    borrar: 'Clear the search'
  },
  traduccion: {
    traduciendo: (pct: number) => `Translating the lyrics on your computer… ${pct}%`,
    enCola: 'The translation starts in a moment.',
    transcribiendo: 'Getting the lyrics from the audio so they can be translated…',
    sinMotor:
      'Translating lyrics offline needs the translator. It downloads once and runs on your computer.',
    descargar: (mb: number) => `Download the translator (${mb} MB)`,
    descargando: (pct: number) => `Downloading the translator… ${pct}%`,
    sinLetra:
      'This song has no timed lyrics. Install a lyrics model in the Lyrics console to get them from the audio.',
    mismoIdioma:
      'The lyrics are already in this language. Point at "Bilingual" in the menu to see another.',
    error: 'The lyrics could not be translated.'
  },
  idiomas: {
    es: 'Spanish',
    en: 'English',
    pt: 'Portuguese',
    fr: 'French',
    it: 'Italian',
    ca: 'Catalan',
    de: 'German',
    nl: 'Dutch',
    ru: 'Russian',
    ja: 'Japanese',
    ko: 'Korean',
    zh: 'Chinese'
  },
  voces: {
    boton: 'Voices',
    poner: 'Color each line by who sings it',
    quitar: 'Remove the voice colors',
    una: 'According to its credits, only one person sings',
    voz: (n) => `Voice ${n}`,
    sinSaber: 'Who sings each line is not known yet.',
    averiguar: 'Find out',
    escuchando: (pct) => `Finding out who sings… ${pct}%`,
    enCola: 'Waiting to find out who sings.',
    falta: 'Install what is missing in the "Who sings?" console, above.'
  },
  bilingue: {
    idiomas: 'Languages of these lyrics',
    traducir: (l) => `Translate to ${l}`
  },
  cola: {
    titulo: 'In progress',
    enEspera: 'Waiting',
    yMas: (n) => (n === 1 ? 'And 1 more after that.' : `And ${n} more after that.`),
    sigue: 'One at a time, out of your way. If you close NB Sound, it picks up where it left off.',
    nada: 'Nothing pending.',
    pausar: 'Pause',
    reanudar: 'Resume',
    pausada: 'Paused. What is pending stays in the queue.',
    quitar: 'Remove from the queue',
    vaciar: 'Empty the queue',
    fallidas: (n) => (n === 1 ? '1 song failed.' : `${n} songs failed.`),
    reintentar: 'Try again',
    conKaraoke: (n) => `The ones with karaoke ready (${n})`,
    favoritas: 'My favorites',
    playlist: 'A playlist',
    biblioteca: 'The whole library'
  },
  traducir: {
    titulo: 'Translate',
    ayuda:
      'The language of the lyrics is recognized on its own, line by line. Each song keeps every translation you make.',
    con: 'Translator',
    a: 'Translate to',
    sinInstalar: (nombre) => `${nombre} · install`,
    instalando: (pct) => `Installing the translator… ${pct}%`,
    sinTraductor: 'Choose a translator to install it. It downloads once and works offline.',
    viene: (l) => `Lyrics in: ${l}`,
    sinReconocer: 'The language of these lyrics is not recognized.',
    sinLetra: 'This song has no timed lyrics yet.',
    estaEn: 'Translated to',
    ninguna: 'Not translated yet.',
    esta: 'Translate this song',
    yaEn: (l) => `The lyrics are already in ${l}`,
    traduciendo: (l, pct) => `Translating to ${l}… ${pct}%`,
    lote: 'Translate in one go',
    confirmarBiblioteca: (l) =>
      `Every song with lyrics will be translated to ${l}. It can take hours; it runs in the background and can be paused. Start?`,
    entraron: (n) =>
      n === 0
        ? 'Nothing new to translate'
        : n === 1
          ? '1 song in the queue'
          : `${n} songs in the queue`,
    yaEstaban: (n) => (n === 1 ? '1 was already translated.' : `${n} were already translated.`),
    faltaLetra: (n) =>
      n === 1 ? '1 has no lyrics: prepare them first.' : `${n} have no lyrics: prepare them first.`,
    borrar: (l) => `Delete the ${l} translation`,
    error: 'It could not be completed.'
  },
  tarjeta: {
    abrir: 'Lyric card',
    cerrar: 'Close the card',
    titulo: 'Lyric card',
    ayuda: 'Tap the lines you want on the card.',
    elegidos: (n: number) => (n === 1 ? '1 line chosen' : `${n} lines chosen`),
    ninguno: 'No line chosen yet.',
    vistaPrevia: 'Card preview',
    fondo: 'Background',
    fondos: {
      portada: 'Album cover',
      artista: 'Artist photo',
      color: 'Solid color'
    },
    color: 'Background color',
    colores: {
      primario: 'Primary',
      secundario: 'Secondary',
      terciario: 'Tertiary',
      oscuro: 'Dark',
      claro: 'Light'
    },
    campos: 'What to show',
    camposNombres: {
      momento: 'Minute and second',
      titulo: 'Title',
      artista: 'Artist',
      album: 'Album',
      anio: 'Year'
    },
    tamano: 'Size',
    tamanos: {
      cuadrada: 'Square · 1080 × 1080',
      vertical: 'Portrait · 1080 × 1350',
      historia: 'Story · 1080 × 1920'
    },
    guardar: 'Save to Downloads',
    guardada: (nombre: string) => `Card saved to Downloads: ${nombre}`,
    error: 'The card could not be saved.'
  },
  traductor: {
    titulo: 'Lyrics translation',
    ayuda:
      'Lyrics are translated on your computer, line by line and from the language of each line. Nothing leaves your computer.',
    motor: 'Translator in use',
    destino: 'Language to translate to',
    destinoAyuda:
      'The one Bilingual mode uses unless you choose another. Each song can keep several.',
    auto: (l) => `The app language (${l})`,
    motores: {
      basico: 'Basic: Spanish, English and Portuguese',
      amplio: 'Many languages (lighter)',
      madlad: 'MADLAD-400: over 400 languages (better quality)'
    },
    descripciones: {
      basico:
        'Opus-MT. Translates between Spanish, English, Portuguese, French, Italian and Catalan. Downloads on its own.',
      amplio:
        'Multilingual Opus-MT. Adds about a hundred source languages through English. For modest computers.',
      madlad:
        'MADLAD-400 3B. Translates directly between over 400 languages with better quality. Needs about 4 GB of memory and is slower.'
    },
    instalar: (mb: number) => `Install (${mb} MB)`,
    descargando: (pct: number) => `Downloading… ${pct}%`,
    instalado: 'Installed',
    necesitaBasico: 'Also needs the basic translator.'
  }
};
