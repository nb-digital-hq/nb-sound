import type { TextosCreditos } from './es-creditos';

export const enCreditos: TextosCreditos = {
  titulo: 'Credits',
  buscando: 'Looking for credits…',
  ninguno: 'No credits were found for this song.',
  ningunoAlbum: 'There are no credits for this album yet. They are looked up in the background.',
  buscar: 'Search MusicBrainz',
  nada: 'Nothing new was found',
  falloBuscar: 'The search failed. Check your connection.',
  editar: 'Correct',
  listo: 'Done',
  anadir: 'Add',
  quitar: 'Remove',
  nombre: 'Name',
  papel: 'Role',
  errorGuardar: 'The change could not be saved',
  corregidos: 'Corrected by you',
  quienAyuda:
    'Tap a line to hear it. If something is off, change the name of the voice or who sings each line.',
  supuesto:
    'The names come from comparing each voice with other songs in your library. They can be wrong: check them.',
  deLaLetra: 'The lyrics say so.',
  tuyo: 'Set by you.',
  averiguar: 'Find out who sings',
  marcar: 'Set it by hand',
  olvidar: 'Start over',
  una: 'According to the credits, only one person sings. If that is wrong, add whoever is missing as “Vocals”.',
  nadie: "The credits don't say who sings. Add whoever sings as “Vocals”.",
  falloVoces: 'The voices could not be told apart',
  sinMusica: 'The song could not be played',
  lineas: 'Lines of the song',
  sinLetra: 'No timed lyrics',
  enCola: 'Waiting for another song',
  sigueSolo:
    'You can close this and carry on: it keeps going in the background and tells you when it is done.',
  averiguado: (titulo: string) => `Now you can see who sings “${titulo}”`,
  averiguadoAyuda: 'See it in "Who sings?" or in its lyrics',
  noAveriguado: (titulo: string) => `Could not tell who sings “${titulo}”`,
  separando: (p) => `Separating the vocals: ${p}%`,
  voz: (n) => `Voice ${n}`,
  de: (voz) => `Who is ${voz}`,
  canta: (quien, linea) => `${quien} sings “${linea}”`,
  canciones: (n) => (n === 1 ? '1 song' : `${n} songs`),
  consola: {
    titulo: 'Who sings?',
    subtitulo:
      'Listens to the voices in each song and colors the lyrics, the party and the concert by who sings each line.',
    falta: 'Something is missing to tell the voices apart',
    faltaKaraoke: 'The karaoke separator isolates the voice from the music.',
    faltaVoces: 'The voice model tells one person from another.',
    ahora: 'Now playing',
    nada: 'Play a song to find out who sings it.',
    lote: 'Find out in one go',
    loteAyuda:
      'Only songs where more than one person sings, according to their credits, are added: the rest are already known. With karaoke ready it is quick; otherwise, separating each one takes a few minutes and uses disk space.',
    sabidas: (n) =>
      n === 0
        ? 'Not known for any song yet'
        : n === 1
          ? 'Known for 1 song'
          : `Known for ${n} songs`,
    confirmar:
      'Finding out who sings across the whole library can take hours or days and use quite some disk space. It runs in the background and can be paused. Start?',
    entraron: (n) =>
      n === 0
        ? 'Nothing new to find out'
        : n === 1
          ? '1 song in the queue'
          : `${n} songs in the queue`,
    yaEstaban: (n) => (n === 1 ? '1 was already known.' : `${n} were already known.`),
    deUnaVoz: (n) => (n === 1 ? '1 has a single voice.' : `${n} have a single voice.`),
    error: 'It could not be completed.'
  },
  papeles: {
    interprete: 'Artists',
    voz: 'Vocals',
    coros: 'Backing vocals',
    instrumento: 'Instruments',
    composicion: 'Songwriting',
    letra: 'Lyrics',
    produccion: 'Production',
    arreglos: 'Arrangement',
    grabacion: 'Recording',
    mezcla: 'Mixing',
    masterizacion: 'Mastering',
    remezcla: 'Remix'
  },
  /** Los nombres que da MusicBrainz; lo que no está se enseña tal cual. */
  instrumentos: {
    'drums (drum set)': 'drums'
  }
};
