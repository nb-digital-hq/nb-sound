/**
 * Textos en inglés de la radio, del locutor y de los extras de la 1.1.
 */
import type { TextosRadio } from './es-radio';
import type { Forma } from './forma';

export const enRadio: Forma<TextosRadio> = {
  titulo: 'Radio',
  subtitulo:
    'Your stations, made from your music, and the world’s radio live. Everything plays on your computer.',
  pestanas: {
    emisoras: 'Your stations',
    vivo: 'Live',
    alAire: 'On air'
  },
  emisoras: {
    vacio: 'No stations yet. NB Sound can group them from your library.',
    generar: 'Create my stations',
    regenerar: 'Group again',
    generando: 'Grouping your music…',
    sintonizar: 'Tune in',
    sintonizada: 'Tuned in',
    salir: 'Leave the radio',
    ajustes: 'Station settings',
    borrar: 'Delete the station',
    confirmarBorrar: (nombre: string) =>
      `Delete ${nombre}? Your songs are not touched; only the station goes away.`,
    canciones: (n: number) => (n === 1 ? '1 song' : `${n.toLocaleString('en')} songs`),
    dial: (mhz: string) => `${mhz} FM`,
    automatica: 'Automatic',
    tuya: 'Yours',
    barra: 'Station dial',
    anterior: 'Previous station',
    siguiente: 'Next station',
    error: 'The station could not be tuned in.',
    vistas: 'How to see your stations',
    vistaLista: 'List',
    vistaSintonizador: 'Tuner',
    megahercios: 'MHz',
    senal: 'Signal',
    ayudaSintonizador: 'Turn the knob to fine-tune · Page Up and Page Down jump between stations',
    parar: 'Stop',
    continuar: 'Resume',
    estatica: 'Static sound',
    si: 'Yes',
    no: 'No',
    sintonizador: 'Tuner',
    sinSenal: 'No signal',
    girar: 'Turn the knob to find your stations',
    sonando: (titulo: string) => `Playing: ${titulo}`,
    frecuencia: (mhz: string, nombre: string | null) =>
      nombre ? `${mhz} FM, ${nombre}` : `${mhz} FM, no signal`
  },
  personalidades: {
    cercana: 'Warm',
    energica: 'Energetic',
    nocturna: 'Late night',
    divertida: 'Fun',
    elegante: 'Classy'
  },
  frecuencias: {
    apagado: 'No host',
    poca: 'A little',
    normal: 'Normal',
    mucha: 'A lot'
  },
  colores: {
    ninguno: 'No colour',
    calida: 'Warm',
    broadcast: 'Broadcast',
    vinilo: 'Vinyl'
  },
  ajustesEmisora: {
    hablarEncimaOpciones: {
      si: 'Over the music when needed',
      no: 'Only over intros'
    },
    vozN: (n: number) => `Host voice ${n}`,
    vozAutomatica: 'Automatic',
    vozPrincipal: (nombre: string) => `Main voice (${nombre})`,
    perfilAyuda:
      'NB Sound picked these settings for the music on this station. Whatever you change is kept when grouping again.',
    titulo: 'Station settings',
    nombre: 'Name',
    personalidad: 'Host personality',
    locutores: 'Hosts',
    locutoresN: (n: number) => (n === 0 ? 'None' : n === 1 ? 'One' : `${n} in conversation`),
    frecuencia: 'How much they talk',
    hablarEncima: 'Can talk over the music',
    hablarEncimaAyuda:
      'If not, they only talk over instrumental intros and, when that does not fit, the music goes all the way down.',
    color: 'Acoustic colour',
    colorAyuda: 'A sound character for the station. “No colour” leaves the audio untouched.',
    voces: 'Voices',
    vocesAyuda: 'If none is chosen, the first installed voice in NB Sound’s language speaks.',
    guardar: 'Save',
    cancelar: 'Cancel',
    error: 'The settings could not be saved.'
  },
  alAire: {
    titulo: 'On air',
    sinEmisora: 'Tune in to a station to see it on air.',
    ahora: 'Now playing',
    siguen: 'Up next',
    sonaron: 'What just played?',
    locutor: 'The host says',
    pantallaCompleta: 'Ambient view',
    salirPantallaCompleta: 'Leave the ambient view',
    tituloVivo: 'Playing on the station',
    guardarTitulo: 'Save what is playing',
    tituloGuardado: 'Saved to your radio titles.'
  },
  vivo: {
    sugerencias: 'Suggestions for right now',
    sugerenciasAyuda: 'Stations on air right now, picked for your language and your music.',
    buscando: 'Looking for stations…',
    sinSugerencias: 'No suggestions right now. Try searching for a station.',
    volverASugerencias: 'Back to suggestions',
    guardadas: 'Your saved ones',
    buscar: 'Search for a station, a city or a style…',
    pais: 'Country (e.g. US)',
    estilo: 'Style',
    bandas: { todas: 'All', am: 'AM', fm: 'FM' },
    favoritas: 'Favourites',
    sinFavoritas: 'Mark stations as favourites to keep them here.',
    resultados: 'Results',
    sinResultados: 'No station matches that search.',
    permiso:
      'Live radio uses the internet: an open directory to search and the station you choose to listen to it. Turn it on in “Privacy and online services”.',
    sintonizar: 'Listen',
    estados: {
      conectando: 'Connecting…',
      sonando: 'Live',
      reconectando: 'Reconnecting…',
      caida: 'The station is not responding'
    },
    favorita: 'Add to favourites',
    quitarFavorita: 'Remove from favourites',
    kbps: (n: number) => `${n} kbps`,
    titulos: 'Saved titles',
    sinTitulos: 'You have not saved anything from the radio yet.',
    error: 'Could not connect to the station.',
    errorBusqueda: 'Could not search the station directory.'
  },
  locutores: {
    ayudaAjustes:
      'They talk on the radio, read Party mode dedications and introduce Private DJ. They are downloaded once to the models folder and speak offline; all of them have a licence that allows free use.',
    autodescarga: 'The voices for your language download on their own.',
    permiso: 'To download voices, add-ons need to use the internet.',
    delIdioma: 'Your language',
    otros: 'Other languages',
    principal: 'Main voice',
    usarPrincipal: 'Use as main voice',
    principalAyuda:
      'The main voice reads dedications and announcements, and talks on stations that do not choose another one.',
    generos: { mujer: 'Woman', hombre: 'Man' },
    ficha: (genero: string, region: string) => `${genero} · ${region}`,
    hablando: 'Speaking…',
    titulo: 'Hosts',
    ayuda:
      'Voices are downloaded once to the models folder and speak offline. All of them have a licence that allows free use.',
    idiomas: { es: 'Spanish', en: 'English', pt: 'Portuguese' },
    regiones: {
      ES: 'Spain',
      MX: 'Mexico',
      US: 'United States',
      GB: 'United Kingdom',
      BR: 'Brazil',
      PT: 'Portugal'
    },
    voz: (region: string, n: number) => `${region} · voice ${n}`,
    instalar: 'Download',
    instalada: 'Installed',
    quitar: 'Remove',
    probar: 'Listen',
    descargando: (pct: number) => `Downloading ${pct} %`,
    sinVoces: 'Without installed voices, stations play without a host.',
    error: 'The voice could not be used.',
    enDj: 'Host intro and outro in Private DJ',
    enDjAyuda: 'The host introduces the session when it starts and signs off when it ends.'
  },
  convertir: {
    accion: 'Turn into a station',
    faltan: (n: number) =>
      `A station needs at least 20 songs (there are ${n.toLocaleString('en')}).`,
    hecha: (nombre: string) => `${nombre} is now on the dial.`,
    error: 'The station could not be created.'
  },
  sueno: {
    titulo: 'Sleep timer',
    apagado: 'Off',
    minutos: (n: number) => `In ${n} min`,
    finCancion: 'When this song ends',
    finPista: 'When this track ends (before the mix)',
    finMashup: 'When the mashup ends',
    finSesion: 'When the session ends',
    despedida: 'When the song ends, with a goodbye from the host',
    trasCoro: 'After the next chorus',
    quedan: (texto: string) => `Turns off in ${texto}`,
    apagando: 'Turning off…',
    cancelar: 'Cancel the timer'
  },
  karaoke: {
    tono: 'Key',
    tonoValor: (n: number) => (n > 0 ? `+${n}` : `${n}`),
    tonoOriginal: 'Original',
    subir: 'Up a semitone',
    bajar: 'Down a semitone',
    bucle: 'Practise a part',
    quitarBucle: 'Remove the loop',
    enBucle: 'Looping',
    sinSecciones:
      'This song’s structure has not been analysed yet. It is analysed when it is prepared for the DJ.',
    secciones: {
      intro: 'Intro',
      verso: 'Verse',
      coro: 'Chorus',
      puente: 'Bridge',
      final: 'Outro'
    }
  },
  fiesta: {
    turnos: 'Karaoke turns',
    sinTurnos: 'Nobody has signed up to sing yet.',
    siguienteTurno: 'Next turn',
    quitarTurno: 'Remove the turn',
    cantando: 'Singing',
    espera: 'Waiting',
    hecho: 'Already sang',
    duo: 'Duet',
    reacciones: 'Reactions to what is playing',
    aplausometro: 'Applause meter',
    batalla: (a: number, b: number) => `Chorus battle: ${a} against ${b}`,
    marcador: 'Blind test scoreboard',
    sinMarcador: 'Nobody has scored yet.',
    puntos: (n: number) => (n === 1 ? '1 point' : `${n} points`),
    dedicatorias: (n: number) =>
      n === 1 ? '1 dedication waiting for its song' : `${n} dedications waiting for their song`,
    tiposReaccion: { aplauso: 'Applause', fuego: 'Fire', corazon: 'Hearts', risa: 'Laughs' },
    karaoke: 'Karaoke',
    karaokeAyuda:
      'Your guests sign up from the Karaoke tab on their phone. Whenever you like, start the turn: the song plays with the lyrics on screen and on their phone.',
    darPaso: (alias: string) => `${alias}'s turn to sing`,
    terminarTurno: 'End the turn',
    cantandoAhora: (alias: string, titulo: string) => `${alias} is singing: ${titulo}`,
    proximos: 'Next turns',
    aCiegasAyuda:
      'Start a Blind Test game and your guests will play from their phones. Your correct guesses score under your name.',
    abrirACiegas: 'Open Blind Test'
  },
  dj: {
    titulo: 'Talk to your library',
    ayuda:
      'Ask or request in your own words. What is playing is the reference (“like this one”, “same year”). Everything is worked out on your computer.',
    ejemplo: 'Which salsa songs do I have that I rarely listen to?',
    preguntar: 'Ask',
    error: 'Could not answer.',
    entendido: (r: string) => `Understood: ${r}`,
    decada: (d: number) => `the ${String(d).slice(2)}s`,
    mismoArtista: 'same artist',
    masMovido: 'more upbeat',
    masTranquilo: 'calmer',
    pocoEscuchadas: 'what you rarely play',
    favoritas: 'favorites',
    arcoSube: 'building up',
    arcoBaja: 'winding down',
    minutos: (n: number) => `${n} min`,
    faltaReferencia: 'For “like this one”, a song has to be playing.',
    nada: 'No songs in your library match that.',
    encontradas: (n: number) => (n === 1 ? '1 song found.' : `${n} songs found.`),
    sonando: (n: number) => (n === 1 ? 'Playing 1 song.' : `Playing ${n} songs.`),
    reproducirTodas: 'Play all',
    alDj: 'That goes to the DJ: it is written above, ready to request the session.',
    locutor: 'Host in Private DJ',
    locutorAyuda:
      'A short line when each session starts and ends, with the voice you installed for the radio.'
  }
};
