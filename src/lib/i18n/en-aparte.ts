/**
 * Textos en inglés de las pantallas que se cargan aparte del arranque.
 */
import type { TextosAparte } from './es-aparte';
import type { Forma } from './forma';

const n = (v: number) => v.toLocaleString('en');
const canciones = (v: number) => (v === 1 ? '1 song' : `${n(v)} songs`);

export const enAparte: Forma<TextosAparte> = {
  cola: {
    titulo: 'Play queue',
    vaciar: 'Clear',
    vaciarDetalle: 'Removes everything except what is playing',
    quitarFiesta: (n: number) => `Remove party requests (${n})`,
    quitarFiestaDetalle: 'Removes the songs requested by Party Mode guests',
    deFiesta: 'Party',
    vacia: 'The queue is empty. Play something or add it from your library.',
    sonando: 'Playing',
    pausada: 'Paused',
    reproducir: (t: string) => `Play ${t}`,
    quitar: (t: string) => `Remove ${t} from the queue`,
    moverConTeclado: 'Alt+Up and Alt+Down to move'
  },
  reproduciendo: {
    titulo: 'Now Playing',
    volver: 'Back',
    karaoke: 'Karaoke: you sing',
    album: (a: string) => `Album · ${a}`,
    anio: (a: number) => `Year · ${a}`,
    duracion: (d: string) => `Length · ${d}`,
    letras: 'Lyrics',
    sinLetra: 'This song has no saved lyrics.',
    nadaSonando: 'Nothing is playing. Pick a song from your library.',
    irA: (t: string) => `Go to ${t}`,
    verLetras: 'Show lyrics',
    cantan: 'Who is singing',
    losDos: 'Both',
    verPortada: 'Show cover'
  },
  mini: {
    cerrarMini: 'Close the mini player',
    volverDeMini: 'Back to the NB Sound window'
  },
  menuBarra: {
    sorprendeme: 'Surprise me',
    destino: 'Playing on',
    esteEquipo: 'This computer',
    sonandoAqui: 'Playing here',
    controlandoDesde: (nombre: string) => `${nombre} is in control`,
    escucharEnElTelefono: 'To listen on your phone, choose it from NB Sound Mobile.',
    conectarTelefono: 'Connect a phone',
    anadirAPlaylist: 'Add to a playlist'
  },
  tuMusica: {
    fotoInvalida: 'That image could not be used. Choose a PNG or a JPG.',
    identidad: 'Your musical identity',
    anonimo: 'Your Music',
    cambiarNombre: 'Change your name',
    nombreMarcador: 'What should I call you',
    resumen: (r: number, d: number, b: number) =>
      `${n(r)} plays · ${n(d)} different tracks out of ${n(b)} in the library.`,
    anioFavorito: (a: number) => `Favorite year: ${a}`,
    horaPico: (h: string) => `Peak hour: ${h}`,
    diasActivos: (v: number) =>
      v === 1 ? '1 active day this month' : `${v} active days this month`,
    esencia: 'Play your essence',
    actualizar: 'Refresh',
    actividad: 'Your activity',
    actividadSub: 'What your local history says about you.',
    escuchadas: 'Tracks played',
    artistas: 'Different artists',
    albumes: 'Different albums',
    tiempo: 'Time listened',
    animo: 'Mood of the day',
    sinEscuchasHoy: 'You have not listened to anything today yet.',
    escuchasHoy: (v: number) => (v === 1 ? '1 track played today.' : `${v} tracks played today.`),
    mes: 'This month’s activity',
    leyenda: { nada: 'No plays', poco: '1–5', medio: '6–15', mucho: '16+' },
    dia: (d: number, v: number) => `Day ${d}: ${v === 1 ? '1 play' : `${v} plays`}`,
    querido: 'What you loved most',
    queridoSub: 'Your tops by history. Albums and artists open their view in the library.',
    topCanciones: 'Top songs',
    topAlbumes: 'Top albums',
    topArtistas: 'Top artists',
    vacio: 'Listen to music and what your history says about you will appear here.'
  },
  artista: {
    tipo: 'Artist',
    populares: 'Popular',
    mostrarMas: 'Show more',
    mostrarMenos: 'Show less',
    albumes: 'Albums',
    sencillos: 'Singles and EPs',
    canciones: 'All their songs',
    aleatorio: 'Shuffle',
    resumen: (albumes: number, pistas: number) =>
      `${albumes === 1 ? '1 album' : `${albumes} albums`} · ${pistas === 1 ? '1 track' : `${pistas} tracks`}`,
    noEncontrado: 'This artist is no longer in the library.'
  },
  borrarPista: {
    titulo: 'Delete song?',
    detalle: (titulo: string) =>
      `“${titulo}” will leave the library, your playlists and your phone. Its file can stay where it is or go to the trash, where it can be recovered.`,
    soloBiblioteca: 'Remove from library',
    tambienArchivo: 'Remove and move the file to the trash',
    borrada: (titulo: string) => `“${titulo}” is no longer in the library`,
    fallo: 'The song could not be removed. Its file was not touched.'
  },
  porRevisar: {
    titulo: 'To Review',
    subtitulo:
      'Songs NB Sound could not confirm on its own. They are grouped by what is wrong, with the usual fix at hand.',
    resumen: 'What is wrong',
    vacioTitulo: 'Nothing to review',
    vacio: 'Everything you imported is in your library.',
    cuenta: (v: number) =>
      v === 1 ? '1 song awaits your decision' : `${v} songs await your decision`,
    enCurso: (hechas: number, total: number) => `Working… ${n(hechas)} of ${n(total)}`,
    grupos: {
      elegir: {
        titulo: 'Is this the right version?',
        ayuda: 'We found what they are called, but we are not sure. Confirm the right one.'
      },
      sinConfirmar: {
        titulo: 'Unconfirmed',
        ayuda: 'They carry their own details, but no source confirms them.'
      },
      noEncontradas: {
        titulo: 'Not found',
        ayuda: 'No source knows them. You can import them with what they carry.'
      },
      repetidas: {
        titulo: 'Already in your library',
        ayuda: 'They are copies of songs already in your library.'
      },
      fallidas: {
        titulo: 'Could not be saved',
        ayuda: 'Something failed while writing their details to the file.'
      },
      danadas: {
        titulo: 'Damaged files',
        ayuda: 'They are incomplete or cannot be read.'
      }
    },
    sonido: {
      falta:
        'Connect your free AcoustID account so NB Sound can recognize songs by their sound. Then use “Search again”.',
      rechazada:
        'AcoustID no longer accepts your connection, so NB Sound is not recognizing songs by their sound. Connect it again.'
    },
    esEsta: 'This one',
    verMas: (v: number) => (v === 1 ? 'Another version' : `${v} other versions`),
    verMenos: 'Fewer versions',
    importar: 'Import',
    importarTalCual: 'Import as is',
    importarGrupo: (v: number) => (v === 1 ? 'Import' : `Import all ${v}`),
    importarTodas: 'Import all as they are',
    descartar: 'Discard',
    descartarGrupo: (v: number) => (v === 1 ? 'Discard' : `Discard all ${v}`),
    descartarTodas: 'Discard all',
    reintentar: 'Retry',
    reintentarGrupo: (v: number) => (v === 1 ? 'Retry' : `Retry all ${v}`),
    buscarDeNuevo: 'Search again',
    masAcciones: 'More actions',
    sinEtiquetas: 'No tags',
    yaEsta: (cual: string) => `Already in as ${cual}`,
    importada: 'Imported unverified.',
    importadas: (v: number) => (v === 1 ? '1 song imported.' : `${v} songs imported.`),
    elegida: 'Imported with its details.',
    descartadas: (v: number) =>
      v === 1 ? 'Moved to the trash.' : `${v} files moved to the trash.`,
    reintentando: 'Searching again.',
    confirmarImportar: (v: number) =>
      v === 1 ? 'Import 1 unverified song?' : `Import ${v} unverified songs?`,
    faltara: 'They will come in with the details they carry. They will be missing:',
    falta: { portada: 'cover', letra: 'lyrics', album: 'album', anio: 'year' } as Record<
      string,
      string
    >,
    nadaFalta: 'They will come in with the details they carry.',
    confirmarDescartar: (v: number) => (v === 1 ? 'Discard 1 file?' : `Discard ${v} files?`),
    papelera: 'They will go to the system trash: you can recover them from there.',
    confirmar: 'Import',
    confirmarDescarte: 'Discard',
    cancelar: 'Cancel',
    error: 'It could not be completed. Try again.'
  },
  playlistDj: { actuacion: 'DJ performance: it plays with its mixes.' },
  comun: {
    error: 'It could not be completed. Try again.'
  },
  apariencia: {
    idioma: 'Language',
    idiomaAyuda: 'Changes the whole interface at once, without restarting.',
    preseleccionesEq: [
      'Flat',
      'Classical',
      'Club',
      'Dance',
      'Bass',
      'Bass and treble',
      'Treble',
      'Headphones',
      'Large hall',
      'Live',
      'Party',
      'Pop',
      'Reggae',
      'Rock',
      'Ska',
      'Soft',
      'Soft rock',
      'Techno'
    ],
    nombresTemas: {
      hub_forja_nocturna: 'Night Forge',
      hub_arcilla_nocturna: 'Night Clay',
      hub_carbono_frio: 'Cold Carbon',
      hub_titanio_industrial: 'Industrial Titanium',
      hub_cobre_oxidado: 'Oxidized Copper',
      hub_terracota_solar: 'Solar Terracotta',
      hub_arcilla_calida: 'Warm Clay',
      hub_marfil_grafito: 'Ivory Graphite',
      hub_piedra_arena: 'Sandstone',
      hub_blanco_editorial: 'Editorial White',
      books_gabinete: 'Cabinet',
      books_oro_negro: 'Black Gold',
      books_cafe_nocturno: 'Night Coffee',
      books_tinta_nocturna: 'Night Ink',
      books_vigilia: 'Vigil',
      books_marfil_dorado: 'Golden Ivory',
      books_sepia_imperial: 'Imperial Sepia',
      books_pergamino: 'Parchment',
      books_papel_claro: 'Light Paper',
      books_papel_sepia: 'Sepia Paper',
      selfcare_pulso_nocturno: 'Night Pulse',
      selfcare_esmeralda_nocturna: 'Night Emerald',
      selfcare_bosque_boreal: 'Boreal Forest',
      selfcare_amatista_zen: 'Zen Amethyst',
      selfcare_coral_abisal: 'Abyssal Coral',
      selfcare_lino_carmesi: 'Crimson Linen',
      selfcare_salvia_lino: 'Sage and Linen',
      selfcare_menta_cristalina: 'Crystal Mint',
      selfcare_lavanda_calma: 'Calm Lavender',
      selfcare_coral_amanecer: 'Coral Sunrise',
      sound_terciopelo_borgona: 'Burgundy Velvet',
      sound_carmesi_nocturno: 'Night Crimson',
      sound_crepusculo_violeta: 'Violet Dusk',
      sound_aurora_boreal: 'Northern Lights',
      sound_ocean_abisal: 'Abyssal Ocean',
      sound_marfil_borgona: 'Burgundy Ivory',
      sound_rosa_polar: 'Polar Pink',
      sound_glacial_azul: 'Blue Glacier',
      sound_menta_fresh: 'Fresh Mint',
      sound_cielo_coral: 'Coral Sky',
      capital_boveda_esmeralda: 'Emerald Vault',
      capital_jade_nocturno: 'Night Jade',
      capital_oro_liquido: 'Liquid Gold',
      capital_acero_azul: 'Blue Steel',
      capital_bronce_antiguo: 'Antique Bronze',
      capital_papel_moneda: 'Paper Money',
      capital_lino_oliva: 'Olive Linen',
      capital_banca_clara: 'Light Banking',
      capital_arena_fiscal: 'Fiscal Sand',
      capital_perla_neutra: 'Neutral Pearl',
      vault_tinta_zafiro: 'Sapphire Ink',
      vault_cobalto_nocturno: 'Night Cobalt',
      vault_medianoche_azul: 'Midnight Blue',
      vault_zafiro_profundo: 'Deep Sapphire',
      vault_indigo_profundo: 'Deep Indigo',
      vault_folio_marino: 'Marine Folio',
      vault_nieve_zafiro: 'Sapphire Snow',
      vault_papel_color: 'Color Paper',
      vault_bruma_clara: 'Light Mist',
      vault_tinta_fria: 'Cool Ink',
      memory_cuarto_oscuro: 'Darkroom',
      memory_vampiro_royal: 'Royal Vampire',
      memory_sakura_nocturno: 'Night Sakura',
      memory_latte_cosmico: 'Cosmic Latte',
      memory_ambar_calido: 'Warm Amber',
      memory_album_ciruela: 'Plum Album',
      memory_rosa_polvo: 'Dusty Rose',
      memory_violeta_suave: 'Soft Violet',
      memory_crema_revelado: 'Developing Cream',
      memory_malva_clara: 'Light Mauve',
      personal_oled_cian: 'Pure Black (OLED)',
      personal_oled_hielo: 'OLED Ice',
      personal_oled_esmeralda: 'OLED Emerald',
      personal_oled_amatista: 'OLED Amethyst',
      personal_voltaje_azul: 'Blue Voltage',
      personal_lima_laser: 'Laser Lime',
      personal_selva_neon: 'Neon Jungle',
      personal_cyberpunk_neon: 'Cyberpunk Neon',
      personal_terminal_verde: 'Green Terminal',
      personal_plasma_morado: 'Purple Plasma',
      personal_neon_citrico: 'Citrus Neon',
      personal_obsidiana_neon: 'Neon Obsidian',
      personal_sangre_dragon: 'Dragon Blood',
      personal_lava_negra: 'Black Lava',
      personal_fuego_solar: 'Solar Fire',
      personal_magma_violeta: 'Violet Magma',
      personal_grafito_radioactivo: 'Radioactive Graphite',
      personal_papel_oscuro: 'Dark Paper',
      personal_eink_alto_claro: 'Light High Contrast Ink',
      personal_eink_alto_oscuro: 'Dark High Contrast Ink',
      personal_synthwave_atardecer: 'Synthwave Sunset',
      personal_oled_rubi: 'OLED Ruby',
      personal_abismo_turquesa: 'Turquoise Abyss',
      personal_fiordo_nordico: 'Nordic Fjord',
      personal_espresso_tostado: 'Roasted Espresso',
      personal_matcha_suave: 'Soft Matcha',
      personal_amanecer_coral: 'Coral Dawn',
      personal_niebla_nordica: 'Nordic Mist',
      personal_lavanda_editorial: 'Editorial Lavender',
      personal_papel_perla: 'Pearl Paper'
    } as Record<string, string>
  },
  bienvenida: {
    titulo: 'Your music, at its best',
    subtitulo:
      'NB Sound organizes your library, fills in covers and lyrics, and makes it sound the way it deserves. All on this computer.',
    nombre: 'What should we call you?',
    nombreMarcador: 'Your name',
    carpetaTitulo: 'I have a folder with my music',
    carpetaTexto: 'NB Sound imports all of it and keeps an eye on what you copy into it later.',
    carpetaBoton: 'Choose the folder',
    sueltaTitulo: 'I want to add individual songs',
    sueltaTexto: 'Choose files or drag them onto the window whenever you like.',
    sueltaBoton: 'Add songs',
    copiaTitulo: 'I am coming from another computer',
    copiaTexto: 'Restore an NB Sound backup: library, playlists and history.',
    copiaBoton: 'Restore a backup',
    buscando: 'Looking for songs in your folder. You can keep using NB Sound meanwhile.',
    restaurada: 'Backup restored. NB Sound restarts to apply it.'
  },
  dondeVive: {
    titulo: 'Where your music lives',
    ayuda:
      'If you move the folder, reformat or come from another computer, NB Sound looks for it on its own at startup. If it cannot find it, it asks you where it is.',
    sinCarpeta: 'You do not have a music folder yet: you choose it when importing.',
    todas: (v: number) => (v === 1 ? 'Your song is here.' : `Your ${n(v)} songs are here.`),
    faltan: (faltan: number, total: number) =>
      `${n(faltan)} of your ${n(total)} songs ${faltan === 1 ? 'is' : 'are'} missing.`,
    perdida: 'Your music is not in this folder. Choose where it is now.',
    vacia: 'Your library has no songs yet.',
    comprobar: 'Check',
    elegir: 'Choose',
    comprobado: 'Checked: everything is in place.',
    preguntaTitulo: 'Where is your music?',
    pregunta: (total: number) =>
      `Your ${n(total)} songs were in this folder, but they are not there anymore. If you moved it, reformatted or came from another computer, tell me where it is now and everything will stay as you left it.`,
    buscar: 'Find my music',
    ahoraNo: 'Not now',
    recuperada: 'Your music moved and NB Sound found it on its own.',
    ninguna: 'None of your songs are there. Try another folder.'
  },
  carpetaMusica: {
    cambiar: 'Change',
    titulo: 'Change your music folder',
    misma: 'That is already your music folder.',
    yaEsta: (v: number) =>
      v === 1
        ? 'Your song is already there: NB Sound only has to point to the new folder.'
        : `Your ${n(v)} songs are already there: NB Sound only has to point to the new folder.`,
    faltan: (encontradas: number, total: number) =>
      encontradas === 0
        ? `None of your ${n(total)} songs are there. NB Sound can move them: each one to the same subfolder, and the originals are removed when it finishes.`
        : `${n(encontradas)} of your ${n(total)} songs are there. NB Sound can move the rest: each one to the same subfolder.`,
    mover: 'Move my music',
    usar: 'Use this folder',
    otra: 'Choose another',
    parcial: (encontradas: number, total: number) =>
      `${n(encontradas)} of your ${n(total)} songs are there. The rest cannot be played until they are in that folder.`,
    usarSinMover: 'Use without moving',
    usarSinMoverAviso:
      'If you do not move the music, songs that are not in the new folder cannot be played until you move them yourself.',
    moviendo: (hechas: number, total: number) => `Moving your music… ${n(hechas)} of ${n(total)}`,
    hecho: 'Your music folder is now the new one.',
    movidas: (v: number) =>
      v === 1 ? 'One song moved to the new folder.' : `${n(v)} songs moved to the new folder.`,
    fallo:
      'Your music could not be moved (space, permissions?). Everything is back in place and the folder has not changed.',
    dentro: 'The new folder cannot be inside the current one, or the other way round.'
  },
  descubrir: {
    titulo: (que: string) => `For what you asked: ${que}`,
    sinAnalisis:
      'No songs have been analyzed yet. They are analyzed on their own in the background after import.',
    nada: 'No song fits what you asked closely enough.',
    intenciones: {
      triste: 'sad',
      alegre: 'happy',
      fiesta: 'for a party',
      entrenar: 'for working out',
      concentrarse: 'to focus',
      tranquila: 'calm',
      nocturna: 'late night',
      intensa: 'intense',
      suave: 'soft',
      rapida: 'fast',
      lenta: 'slow'
    },
    secciones: {
      masFiesteras: 'Most party-ready',
      masBailables: 'Most danceable',
      masRapidas: 'Fastest',
      energiaAlta: 'High energy',
      masMelancolicas: 'Most melancholic',
      tristesSuaves: 'Sad but soft',
      tristesConEnergia: 'Sad with more energy',
      masIntensas: 'Most intense',
      ritmoAlto: 'Fast rhythm',
      energiaParaMoverse: 'Energy to move',
      masEnfocadas: 'Most focused',
      tranquilasParaTrabajar: 'Calm for working',
      bajaDistraccion: 'Low distraction',
      masNocturnas: 'Most nocturnal',
      oscurasYCalmadas: 'Dark and calm',
      suavesDeNoche: 'Soft at night',
      masTranquilas: 'Calmest',
      suavesParaBajarRitmo: 'Soft to slow down',
      paraLevantarAnimo: 'To lift your mood',
      alegresYLigeras: 'Happy and light',
      masSuaves: 'Softest',
      bajaEnergia: 'Low energy',
      masLentas: 'Slowest',
      bajaVelocidad: 'Low tempo',
      seleccionSugerida: 'Suggested selection'
    } as Record<string, string>
  },
  agregados: {
    ayuda:
      'Large, optional features. They download with one click from the NB Sound releases (the lyrics models, from their public repository at a fixed, checked version), and removing them frees their space at once.',
    nombres: {
      karaoke: 'Karaoke',
      analisis: 'Music analysis',
      textoDj: 'DJ requests in your own words',
      aceleracion: 'GPU acceleration',
      whisperTiny: 'Lyrics: Tiny model',
      whisperBase: 'Lyrics: Base model',
      whisperSmall: 'Lyrics: Small model',
      whisperMedium: 'Lyrics: Medium model',
      whisperLargeV3Turbo: 'Lyrics: Large v3 Turbo model',
      vozEsEs1: 'Radio host: Spanish (Spain) 1',
      vozEsEs2: 'Radio host: Spanish (Spain) 2',
      vozEsEs3: 'Radio host: Spanish (Spain) 3',
      vozEsMx1: 'Radio host: Spanish (Mexico) 1',
      vozEsMx2: 'Radio host: Spanish (Mexico) 2',
      vozEnUs1: 'Radio host: English (United States) 1',
      vozEnUs2: 'Radio host: English (United States) 2',
      vozEnUs3: 'Radio host: English (United States) 3',
      vozEnUs4: 'Radio host: English (United States) 4',
      vozEnUs5: 'Radio host: English (United States) 5',
      vozEnGb1: 'Radio host: English (United Kingdom) 1',
      vozEnGb2: 'Radio host: English (United Kingdom) 2',
      vozEnGb3: 'Radio host: English (United Kingdom) 3',
      vozPtBr1: 'Radio host: Portuguese (Brazil) 1',
      vozPtBr2: 'Radio host: Portuguese (Brazil) 2',
      vozPtBr3: 'Radio host: Portuguese (Brazil) 3',
      vozPtPt1: 'Radio host: Portuguese (Portugal) 1',
      traduccionBasica: 'Lyrics translation: basic',
      traduccionAmplia: 'Lyrics translation: more languages',
      traduccionMadlad: 'Lyrics translation: MADLAD-400',
      significado: 'Lyrics: search by meaning',
      notas: 'Musician mode: note reading',
      voces: 'Who sings: tell voices apart'
    },
    descripciones: {
      karaoke:
        'Separates the vocals from any song so you can sing it, and prepares instrumentals for the phone and the DJ.',
      analisis:
        'Recognizes the mood, danceability and style of each song for smart playlists and the DJ.',
      textoDj: 'Understands what you ask the DJ in your own words.',
      aceleracion:
        'Makes karaoke and analysis several times faster with an NVIDIA graphics card. Applies the next time NB Sound opens.',
      whisperTiny:
        'Syncs and writes lyrics word by word on this computer. The fastest and least accurate: for modest computers.',
      whisperBase: 'Syncs and writes lyrics word by word. Fast, a little more accurate.',
      whisperSmall:
        'Syncs and writes lyrics word by word. The recommended balance of accuracy and time.',
      whisperMedium:
        'Syncs and writes lyrics word by word with high accuracy. Slow and heavy: for powerful computers.',
      whisperLargeV3Turbo:
        'Syncs and writes lyrics word by word with the highest accuracy. About 3 GB and needs a lot of memory: for powerful computers.',
      vozEsEs1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEsEs2: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEsEs3: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEsMx1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEsMx2: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnUs1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnUs2: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnUs3: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnUs4: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnUs5: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnGb1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnGb2: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozEnGb3: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozPtBr1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozPtBr2: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozPtBr3: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      vozPtPt1: 'A local voice for the radio host. Downloaded once, it speaks offline.',
      traduccionBasica:
        'Translates lyrics between Spanish, English, Portuguese and other Romance languages.',
      traduccionAmplia: 'Adds translation from many more languages (German, Russian, Japanese…).',
      traduccionMadlad: 'A single large model for over 400 languages. Slower and heavier.',
      significado:
        'Finds songs by what their lyrics are about and groups them by theme, in over 50 languages.',
      notas: 'Writes the score and tab of each instrument in your songs.',
      voces:
        'Tells apart the voices in each song to know who sings each part, in the credits and in Concert.'
    },
    tamano: (megas: number) => `${megas} MB`,
    instalar: (megas: number) => `Install (${megas} MB)`,
    descargando: (porcentaje: number) => `Downloading ${porcentaje}%`,
    instalado: 'Installed',
    actualizar: 'Update',
    quitar: 'Remove',
    noDisponible: 'Not available on this computer',
    ofertaNecesita: (megas: number) =>
      `Needs a ${megas} MB add-on. It downloads once and you can keep listening meanwhile.`,
    ofertaSigue: 'you can keep listening',
    ofertaLista: 'Installed. Press the microphone to prepare this song.',
    cerrar: 'Close',
    recomendado: (gpu: string) => `Recommended: your computer has ${gpu}.`,
    gpus: {
      cuda: 'an NVIDIA card'
    },
    sinConexion: 'Turn on online services in “Privacy and online services” to download it.',
    errores: {
      NETWORK_FAILURE:
        'The download was interrupted. Press Install again to resume where it stopped.',
      INTEGRITY_MISMATCH:
        'The downloaded file is not the expected one and was discarded. Try again.',
      STORAGE_FAILURE: 'There is no space or the disk could not be written.',
      NETWORK_DISABLED: 'Turn on online services in “Privacy and online services” to download it.'
    } as Record<string, string>,
    error: 'It could not be installed. Try again.'
  },
  actualizacion: {
    buscar: 'Check for updates',
    buscando: 'Checking',
    alDia: 'You have the latest version.',
    disponible: (v: string) => `NB Sound ${v} is available.`,
    instalar: 'Install and restart',
    instalando: 'Installing. NB Sound will close and open on its own; it may take a few minutes.',
    descargando: (n: number) => `Downloading: ${n}%. NB Sound will restart on its own.`,
    sinConexion: 'Turn on online services in “Privacy and online services” to check for updates.',
    noDisponible:
      'This installation is updated with the system package manager or by downloading the new version.',
    firma: 'The download does not carry the NB Sound signature, so it was not installed.',
    administrada: 'This installation is updated from NB Hub.',
    error: 'Could not connect. Try again later.'
  },
  copia: {
    titulo: 'Backup',
    ayuda:
      'Saves your library, playlists, history, covers and your picture in a single file. It does not include the music or your keys.',
    crear: 'Create a backup now',
    creando: 'Creating the backup',
    creada: (megas: string, portadas: number) =>
      `Backup saved: ${megas} MB, with ${portadas === 1 ? '1 cover' : `${portadas} covers`}.`,
    restaurar: 'Restore a backup',
    confirmarTitulo: 'Restore a backup?',
    confirmarTexto:
      'Your current library will be replaced by the one in the backup when NB Sound restarts. The current one is set aside in case you need to go back. Your music is not touched.',
    elegirCopia: 'Choose the backup',
    cancelar: 'Cancel',
    pendiente: 'The backup is ready. It will be applied when NB Sound restarts.',
    reiniciar: 'Restart now',
    errorFormato: 'This file is not a backup from this version of NB Sound.',
    errorNueva:
      'The backup is from a newer version of NB Sound. Update the application to restore it.',
    errorDanada: 'The backup is damaged or incomplete.',
    error: 'It could not be completed. Try again.',
    automaticas: 'Automatic backups',
    conflicto:
      'The frequency was changed from another control. The saved value is shown; choose again if you want to change it.',
    frecuencias: { 0: 'Never', 1: 'Daily', 7: 'Weekly', 30: 'Monthly' } as Record<number, string>,
    carpeta: 'Backup folder',
    sinCarpeta: 'Choose a folder so they can be made.',
    elegirCarpeta: 'Choose folder',
    ultima: (fecha: string) => `Last backup: ${fecha}`,
    ninguna: 'No backup has been made yet.'
  },
  edicion: {
    tituloPista: 'Edit song details',
    tituloAlbum: 'Edit album details',
    ayuda:
      'Saved in your library and, when possible, in the file. Playlists and the phone keep recognizing it.',
    titulo: 'Title',
    artista: 'Artist',
    album: 'Album',
    albumAyuda: 'Empty if it does not belong to an album.',
    numero: 'Track number',
    anio: 'Year',
    genero: 'Genre',
    guardar: 'Save',
    cancelar: 'Cancel',
    invalido:
      'Check the details: title and artist cannot be empty, the track number goes from 1 to 999 and the year from 1000 to 9999.',
    sinArchivo: 'This song’s file cannot be found.',
    fallo: 'It could not be saved. Try again.'
  },
  privacidad: {
    privacidadAyuda:
      'NB Sound works offline. Each service is only used if you turn it on, and it only receives what is stated.',
    conexion: 'Use online services',
    conexionAyuda: 'When off, nothing leaves this computer, whatever each service is set to.',
    servicios: {
      acoustId: {
        nombre: 'Acoustic fingerprint recognition',
        envia: 'The acoustic fingerprint and length of each song, to recognize it. Never the audio.'
      },
      musicBrainz: {
        nombre: 'Open music catalogue',
        envia:
          'Title, artist and album, or the identifier the acoustic recognition returned, to complete the details.'
      },
      coverArtArchive: {
        nombre: 'Open cover archive',
        envia: 'The album’s catalogue identifier, to download its cover.'
      },
      itunes: {
        nombre: 'Online music store',
        envia: 'Title and artist, to confirm the song and look for covers.'
      },
      lrclib: {
        nombre: 'Online synced lyrics',
        envia: 'Title, artist, album and length, to look for synced lyrics.'
      },
      lyricsOvh: {
        nombre: 'Online lyrics (fallback)',
        envia:
          'Title and artist, to look for lyrics if the synced lyrics service does not have them.'
      },
      wikipedia: {
        nombre: 'Free encyclopedia',
        envia: 'The artist name, to look for their photo.'
      },
      theAudioDb: {
        nombre: 'Community music database',
        envia: 'The artist and album names, to look for covers and artist images.'
      },
      radioBrowser: {
        nombre: 'Open radio station directory',
        envia:
          'What you search for in Live radio (text, country or style), to list AM, FM and internet stations.'
      },
      radioEnVivo: {
        nombre: 'Live radio stations',
        envia:
          'The connection to the station you choose, to listen to it. Each station is a different server and sees your IP address.'
      },
      actualizaciones: {
        nombre: 'NB Sound updates',
        envia:
          'The installed version and the system, to the release server, only when you check for a new version from About.'
      }
    },
    iaAyuda:
      'Optional. When two versions of a song tie, a language model picks between them using your own account. It only receives the details of the song and the candidates, never the audio.',
    iaActiva: 'Break ties with AI',
    iaSinConexion: 'Turn on online services in “Privacy and online services” first.',
    proveedor: 'Provider',
    proveedores: { anthropic: 'Anthropic (Claude)', openai: 'OpenAI' },
    modelo: 'Model',
    modeloAyuda: 'Leave it empty to use the default.',
    clave: 'API key',
    claveGuardada: 'Saved in the system keyring.',
    claveNueva: 'Paste your key here',
    guardarClave: 'Save key',
    olvidarClave: 'Forget key',
    sinLlavero:
      'This system has no password keyring, so no key can be saved. NB Sound never stores it in a file.',
    noGuardado: 'It could not be saved. Try again.',
    acoustId: {
      titulo: 'AcoustID account',
      sinConectar:
        'Connect it to recognize songs by their sound. It is free and you approve it at acoustid.org.',
      conectada: 'Connected. Songs without details are recognized by their sound.',
      rechazada: 'AcoustID no longer accepts this connection. Connect it again.',
      apagado: 'Turn on this service to connect your account.',
      conectar: 'Connect',
      reconectar: 'Connect again',
      desconectar: 'Disconnect',
      cancelar: 'Cancel',
      esperando: (codigo: string) =>
        `Approve the connection in your browser. Check that the code is ${codigo}.`,
      siNoAbre: 'If it did not open, go to:',
      noSalio: {
        rechazado: 'The connection was not approved.',
        caducado: 'The code expired. Try again.',
        error: 'AcoustID could not be reached. Try again.'
      }
    }
  },
  inteligentes: {
    nueva: 'New smart playlist',
    editar: 'Edit rule',
    crearParaMi: 'Create for me',
    creadasParaTi: (v: number) =>
      v === 0
        ? 'Your playlists were already up to date with your music'
        : v === 1
          ? '1 playlist created or updated with your music'
          : `${n(v)} playlists created or updated with your music`,
    creandoParaMi: 'Preparing playlists',
    ayuda:
      'Updates itself every time you import music, mark favorites or play songs that meet these conditions.',
    animo: 'Mood',
    cualquierAnimo: 'Any',
    animos: {
      energetica: 'Energetic',
      tranquila: 'Calm',
      bailable: 'Danceable',
      triste: 'Sad',
      nocturna: 'Late night',
      entrenamiento: 'For working out',
      concentracion: 'For focusing',
      fiesta: 'For a party',
      feliz: 'Happy',
      relajada: 'Relaxed',
      intensa: 'Intense'
    } as Record<string, string>,
    bpmMin: 'Minimum BPM',
    bpmMax: 'Maximum BPM',
    energiaMin: 'Minimum energy (0 to 100%)',
    energiaMax: 'Maximum energy (0 to 100%)',
    instrumental: 'Karaoke instrumental',
    instrumentalOpciones: {
      cualquiera: 'Any',
      con: 'Only with instrumental ready',
      sin: 'Only without instrumental'
    },
    soloFavoritas: 'Only favorite songs',
    reproduccionesMin: 'Minimum plays',
    reproduccionesMax: 'Maximum plays',
    frecuencia: 'Last played',
    frecuenciaOpciones: {
      cualquiera: 'Any time',
      reciente: 'Played in the last days',
      olvidada: 'Not played for days'
    },
    dias: 'Days',
    anioMin: 'Year from',
    anioMax: 'Year to',
    genero: 'Genre contains',
    orden: 'Sort by',
    ordenes: {
      recientes: 'Most recently added',
      masEscuchadas: 'Most played',
      menosEscuchadas: 'Least played',
      ultimaEscuchaAsc: 'Longest without playing',
      bpmAsc: 'BPM low to high',
      bpmDesc: 'BPM high to low',
      energiaDesc: 'Highest energy',
      tituloAsc: 'Title (A to Z)'
    },
    limite: 'Maximum songs',
    invalida: 'Check the ranges: the minimum cannot exceed the maximum.'
  },

  resumenEscucha: {
    titulo: 'Local listening summary',
    sub: 'Your activity by month, by year or across your whole history, without leaving this computer.',
    todo: 'All history',
    exportar: 'Export SVG card',
    exportando: 'Exporting…',
    exportada: 'Card saved.',
    radarTitulo: 'Mood radar',
    radarSub: 'Average of the songs played in the period.',
    ejes: {
      energia: 'Energy',
      bailable: 'Danceable',
      alegre: 'Happy',
      calma: 'Calm',
      nocturna: 'Nocturnal',
      melancolica: 'Melancholic'
    },
    diasSemana: ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'],
    mesesTitulo: 'Month by month',
    mesesSub: 'How much music you listened to each month. Tap one to see it day by day.',
    celdaMes: (mes: string, escuchas: number) =>
      `${mes} · ${escuchas} ${escuchas === 1 ? 'play' : 'plays'}`,
    calendarioTitulo: 'Your month, day by day',
    calendarioSub: 'How much music you listened to each day of the month.',
    celdaDia: (dia: number, escuchas: number) =>
      `Day ${dia} · ${escuchas} ${escuchas === 1 ? 'play' : 'plays'}`,
    reproduccionesPeriodo: (v: number) => `${n(v)} ${v === 1 ? 'play' : 'plays'}`,
    meses: {
      '01': 'Jan',
      '02': 'Feb',
      '03': 'Mar',
      '04': 'Apr',
      '05': 'May',
      '06': 'Jun',
      '07': 'Jul',
      '08': 'Aug',
      '09': 'Sep',
      '10': 'Oct',
      '11': 'Nov',
      '12': 'Dec'
    } as Record<string, string>
  },

  copiaDispositivo: {
    titulo: 'Copy to a card or USB drive',
    ayuda:
      'Exports your music with names valid for FAT32/exFAT, embedded cover and a .m3u8 playlist file.',
    origen: 'What to copy',
    origenes: {
      biblioteca: 'The whole library',
      favoritas: 'My favorite songs',
      playlist: 'A playlist'
    },
    playlist: 'Playlist to copy',
    sinPlaylists: 'No playlists created yet.',
    estructura: 'Folder structure',
    estructuras: {
      artistaAlbum: 'Artist / Album / 01 - Song',
      artista: 'Artist / 01 - Song',
      plana: 'Everything in one folder (Artist - Song)'
    },
    incrustarPortada: 'Embed cover and tags in the copies',
    convertirWav: 'Convert to WAV PCM (16-bit, 44.1 kHz) for maximum compatibility',
    botonCopiar: 'Choose folder and copy',
    copiando: 'Copying to the device…',
    resumen: (copiadas: number, omitidas: number, mb: string, m3u: string | null) =>
      `${n(copiadas)} ${copiadas === 1 ? 'track copied' : 'tracks copied'}${omitidas > 0 ? `, ${n(omitidas)} already there` : ''} (${mb} MB)${m3u ? ` · ${m3u}` : ''}.`,
    error: 'The copy to the device could not be completed.'
  },

  modoFiesta: {
    titulo: 'Party Mode',
    ayuda:
      'Your guests scan a code and suggest songs from their browser, without installing anything.',
    interruptor: 'Turn on Party Mode',
    interruptorAyuda:
      'It only works while it is on. Turning it off closes the port and deletes the sessions.',
    qrEtiqueta: 'QR code to join Party Mode',
    urlEtiqueta: 'Link for guests on the same network:',
    copiarEnlace: 'Copy link',
    enlaceCopiado: 'Link copied',
    regenerarQr: 'Rotate QR',
    automatico: 'Queue suggestions automatically',
    automaticoAyuda:
      'When off, you approve or discard each suggestion before it goes to the queue.',
    sugerenciasTitulo: 'Guest suggestions',
    sinSugerencias: 'No suggestions have been sent yet.',
    porInvitado: (alias: string) => `Suggested by ${alias}`,
    enCola: 'In the queue',
    aceptar: 'Accept',
    descartar: 'Discard',
    bloquear: 'Block guest',
    bloqueados: (v: number) =>
      `${v} ${v === 1 ? 'guest blocked' : 'guests blocked'} in this session`
  },

  duplicados: {
    titulo: 'Duplicate songs',
    descripcion:
      'Copies NB Sound set aside because you already had the song. They are not shown and do not go to the phone, and their file stays where it is.',
    sinDuplicados: 'There are no copies set aside.',
    encontrados: (v: number, megas: number) =>
      v === 1 ? `1 copy set aside (${n(megas)} MB)` : `${n(v)} copies set aside (${n(megas)} MB)`,
    limpiar: 'Clean up duplicates',
    buscar: 'Find duplicates',
    buscando: 'Looking for copies…',
    apartadas: (v: number) =>
      v === 0
        ? 'There are no new copies in your library.'
        : v === 1
          ? '1 copy set aside: it is no longer shown in your library.'
          : `${n(v)} copies set aside: they are no longer shown in your library.`,
    confirmarTitulo: 'Clean up duplicate songs?',
    confirmarPregunta: (v: number) =>
      v === 1
        ? '1 copy will be removed from the library. The original song is not touched.'
        : `${n(v)} copies will be removed from the library. The original song is not touched.`,
    borrarArchivos: 'Also move their files to the trash',
    purgarBtn: 'Clean up',
    cancelar: 'Cancel',
    purgadas: (v: number) =>
      v === 1 ? '1 copy removed from the library' : `${n(v)} copies removed from the library`,
    error: 'The copies could not be cleaned up.'
  },

  buscar: {
    bienvenida: {
      titulo: 'Ask your library',
      descripcion:
        'Type a title, an artist, a line from the lyrics or what you feel like hearing. Try one of these:'
    },
    ideas: [
      'Happy songs to start the day',
      'Something calm for cooking',
      'Music to focus',
      'Energetic tracks for the gym',
      'Something sad for a rainy night',
      'Party music',
      'Soft songs for reading',
      'For driving at night',
      'Something chill to relax',
      'Intense and powerful tracks',
      'Danceable songs for cleaning the house',
      'Slow and romantic songs',
      'Dark late-night music',
      'Fast songs for running',
      'Nostalgia for the afternoon',
      'To study without distractions'
    ]
  },
  karaokeConsola: {
    noPreparado: 'Prepare karaoke for this song',
    titulo: 'Karaoke',
    subtitulo: 'Sing any song in your library. The vocals are separated on this computer, offline.',
    abrir: 'Open the karaoke console',
    motorNoInstalado: 'The karaoke add-on is missing',
    motorExplicacion: 'It removes the vocals from songs. It downloads once and works offline.',
    instalar: 'Install the add-on',
    ahora: 'Now playing',
    nadaSonando: 'Play a song to sing it.',
    lista: 'Ready to sing',
    noLista: 'Not prepared',
    preparandoEsta: (pct: number) => `Preparing · ${pct}%`,
    cantar: 'Sing now',
    dejarDeCantar: 'Back to the original',
    prepararPistaActual: 'Prepare this song',
    enPreparacion: 'Being prepared',
    enEspera: 'Waiting',
    fallidas: (v: number) =>
      v === 1 ? '1 song could not be prepared.' : `${v} songs could not be prepared.`,
    yMas: (v: number) => `And ${v} more after that.`,
    siguePorSuCuenta:
      'They are prepared one after another while you listen. If you close NB Sound, it picks up where it left off when you open it again.',
    sinPendientes: 'Nothing being prepared. You can keep listening while they are prepared.',
    repertorio: 'Your repertoire',
    listas: (v: number) => `${canciones(v)} ready to sing`,
    verListas: 'See them in the library',
    prepararFavoritas: 'Prepare my favorites',
    prepararPlaylist: 'Prepare a playlist',
    elegirPlaylist: 'Playlist to prepare',
    prepararBiblioteca: 'Prepare the whole library',
    confirmarBiblioteca:
      'Preparing karaoke for the whole library can take hours or days and use a fair amount of disk space. It runs in the background and can be paused or cancelled. Start?',
    bibliotecaEnCola: (v: number) =>
      v === 0
        ? 'The whole library is already ready or on its way.'
        : `${canciones(v)} being prepared. You can keep listening.`,
    pausar: 'Pause',
    reanudar: 'Resume',
    pausada: 'Paused. What is pending stays in the queue.',
    cancelarTodo: 'Cancel the preparation',
    reintentar: 'Try again',
    playlistEnCola: (v: number) =>
      v === 0
        ? 'That playlist is already ready or on its way.'
        : `${canciones(v)} being prepared. You can keep listening.`
  },
  letrasConsola: {
    titulo: 'Lyrics',
    subtitulo:
      'Syncs lyrics word by word, or writes them from the song when there are none. Everything happens on this computer, from the original song.',
    abrir: 'Open the lyrics console',
    sinModelo: 'A lyrics model is missing',
    sinModeloExplicacion:
      'It listens to the song to place each word. It downloads once and works offline.',
    instalarModelo: 'Choose a model',
    modelo: 'Active model',
    modelos: {
      tiny: 'Tiny: the fastest',
      base: 'Base: fast',
      small: 'Small: balanced',
      medium: 'Medium: very accurate',
      largeV3Turbo: 'Large v3 Turbo: the most accurate'
    },
    cambiarModeloNota:
      'Changing the model does not redo what is already prepared. Use "Redo" for that.',
    ahora: 'Now playing',
    nadaSonando: 'Play a song to prepare its lyrics.',
    estados: {
      palabra: 'Synced word by word',
      linea: 'Synced line by line',
      sinPreparar: 'Not prepared',
      instrumental: 'Instrumental: no lyrics',
      corregida: 'Corrected by you'
    },
    origen: {
      proveedor: 'Lyrics from a lyrics service',
      transcripcion: 'Lyrics written from the song',
      usuario: 'Lyrics written by you'
    },
    preparandoEsta: (pct: number) => `Preparing · ${pct}%`,
    preparar: 'Prepare these lyrics',
    rehacer: 'Redo with the active model',
    refinar: 'Refine word timings',
    corregir: 'Correct the lyrics',
    corregirAyuda:
      'One line per row, in the same order. Each line keeps its moment; words you change lose their own timing.',
    guardarCorreccion: 'Save the correction',
    cancelarCorreccion: 'Cancel',
    corregidaGuardada: 'Correction saved. No automatic preparation replaces it.',
    borrar: 'Delete what was prepared',
    borrada: 'What was prepared is gone. The original lyrics remain.',
    pegar: 'Paste lyrics',
    pegarAyuda:
      'Paste lyrics found elsewhere, as plain text or LRC. They are saved as they are and the active model places each word in the audio without changing your text.',
    formato: 'Format',
    formatoPlana: 'Plain text',
    formatoLrc: 'LRC',
    guardarPegada: 'Save and sync',
    pegadaGuardada: 'Lyrics saved. Syncing word by word.',
    pegadaLrcInvalida: 'No line with a [mm:ss] time was found. Try it as plain text.',
    confirmarRehacerTuyo:
      'These lyrics are yours. Redoing them places your words in the audio again and keeps your text; the times you adjusted are recalculated. Continue?',
    confirmarRehacerCorregida:
      'You corrected these lyrics. Redoing them replaces your correction with what the model prepares. Continue?',
    enPreparacion: 'Preparing',
    enEspera: 'Waiting',
    operaciones: {
      auto: 'Prepare',
      generar: 'Write',
      sincronizar: 'Sync',
      refinar: 'Refine',
      regenerar: 'Redo'
    },
    yMas: (v: number) => (v === 1 ? 'And 1 more after that.' : `And ${n(v)} more after that.`),
    siguePorSuCuenta:
      'They are prepared one at a time at low priority. If you close NB Sound, it picks up where it left off.',
    sinPendientes: 'Nothing being prepared.',
    pausar: 'Pause',
    reanudar: 'Resume',
    pausada: 'Paused. What is pending stays in the queue.',
    nombresModelo: {
      tiny: 'Tiny',
      base: 'Base',
      small: 'Small',
      medium: 'Medium',
      largeV3Turbo: 'Large v3 Turbo'
    },
    hechaCon: (modelo: string) => `Made with ${modelo}`,
    porModelo: 'By model',
    deModelo: (modelo: string, v: number) =>
      `${modelo}: ${v === 1 ? '1 lyric' : `${v.toLocaleString('en')} lyrics`}`,
    rehacerModelo: "Redo this model's lyrics",
    elegirModeloRehacer: 'Model whose lyrics to redo',
    confirmarRehacerModelo: (modelo: string, v: number, activo: string) =>
      `${v === 1 ? 'The lyric made' : `The ${v.toLocaleString('en')} lyrics made`} with ${modelo} will be redone with ${activo}, including those synced word by word. The ones you corrected are left alone. Continue?`,
    cancelarTodo: 'Clear the queue',
    cancelar: 'Remove from the queue',
    fallidas: (v: number) =>
      v === 1 ? '1 song could not be prepared.' : `${n(v)} songs could not be prepared.`,
    reintentar: 'Try again',
    preparadas: 'Prepared',
    listas: (v: number) => (v === 1 ? '1 lyrics prepared' : `${n(v)} lyrics prepared`),
    instrumentales: (v: number) => (v === 1 ? '1 instrumental' : `${n(v)} instrumentals`),
    prepararFavoritas: 'Prepare my favorites',
    prepararPlaylist: 'Prepare a playlist',
    elegirPlaylist: 'Playlist to prepare',
    prepararBiblioteca: 'Prepare the whole library',
    confirmarBiblioteca:
      'Preparing the whole library can take hours or days depending on the model. It runs in the background and can be paused. Start?',
    enCola: (v: number) =>
      v === 0 ? 'They were already prepared or on their way.' : `${canciones(v)} being prepared.`,
    error: 'It could not be completed. Try again.'
  },
  modoSeguroAjustes: {
    titulo: 'Safe mode',
    ayuda:
      "Covers the words you choose as they play, using each song's synced lyrics. It is decided on this computer with fixed rules: nothing is sent anywhere.",
    categoriasTitulo: 'What to cover',
    categorias: {
      groserias: 'Profanity',
      insultos: 'Insults',
      sexual: 'Sexual content',
      drogas: 'Drugs',
      violencia: 'Violence',
      religion: 'Religious expressions',
      personalizada: 'My words'
    },
    ocultarEnLetras: 'Also hide them in the lyrics',
    ocultarEnLetrasAyuda: 'Covered words show as dots in the lyrics view.',
    suaves: 'Include mild words',
    suavesAyuda: 'Mild insults and swear words, in the chosen categories.',
    formasAyuda: 'The singular and plural of each word are covered alike.',
    regionesTitulo: 'Regional slang',
    regionesAyuda:
      'Words that are offensive in one country and ordinary in another. Turn on the ones where your music comes from.',
    regionesTodas: 'All',
    regionesNinguna: 'None',
    regiones: {
      mexico: 'Mexico',
      centroamerica: 'Central America',
      caribe: 'Caribbean (Puerto Rico, Dominican Republic, Cuba)',
      colombia: 'Colombia',
      venezuela: 'Venezuela',
      peru: 'Peru',
      chile: 'Chile',
      rioplatense: 'River Plate (Argentina, Uruguay)',
      espana: 'Spain',
      brasil: 'Brazil',
      portugal: 'Portugal',
      anglosajona: 'British and American English'
    },
    propias: 'My words or expressions',
    propiasAyuda: 'One per line. An asterisk at the end also covers what starts the same way.',
    excepciones: 'Never cover',
    excepcionesAyuda: 'One per line. Wins over the categories and your words.',
    efecto: 'How to cover',
    efectos: {
      silencio: 'Silence',
      atenuar: 'Lower the volume',
      pitido: 'Beep'
    },
    atenuacion: 'How much lower',
    atenuacionValor: (db: number) => `${db} dB`,
    usarInstrumental: 'If an instrumental is prepared, play it instead of covering',
    usarInstrumentalAyuda: 'During a covered word the music plays without vocals instead of a gap.',
    estricto: 'With karaoke, cover the instrumental too',
    estrictoAyuda: 'In case vocal traces remain after separation. Leaving it on is recommended.',
    lineaCompleta: 'If a word has no timing of its own, cover its whole line',
    sinPreparar: 'Songs without prepared lyrics',
    sinPrepararOpciones: {
      omitir: 'Skip them',
      originalConAviso: 'Play them unfiltered, with a notice',
      pausarYPreparar: 'Pause and prepare their lyrics'
    },
    sinPrepararAyuda: 'Skipping them is the safest: nothing plays unfiltered without you knowing.',
    recordar: 'Remember "every song" the next time NB Sound opens',
    limite:
      "Filtering depends on the lyrics and their timings: a word that is not in the lyrics or could not be placed will play. Each song's coverage shows on the shield in the bar.",
    guardado: 'Saved'
  },
  karaokeAjustes: {
    titulo: 'Karaoke',
    ayuda: 'How karaoke behaves when you leave it on for every song.',
    sinInstrumental: 'Songs without a prepared instrumental',
    sinInstrumentalOpciones: {
      original: 'Play them with the original vocals',
      omitir: 'Skip them',
      pausarYPreparar: 'Pause and prepare their instrumental'
    },
    transicion: 'Crossfade between original and instrumental',
    transicionValor: (ms: number) => `${ms} ms`,
    recordar: 'Remember "every song" the next time NB Sound opens',
    guardado: 'Saved'
  },
  almacenamiento: {
    titulo: 'Storage',
    subtitulo:
      'What NB Sound keeps on this computer. Whatever can be rebuilt has its own limit: filling one category never deletes another.',
    categorias: {
      portadas: 'Covers and artist photos',
      miniaturas: 'Cover thumbnails',
      separaciones: 'Vocal and instrument separations',
      karaoke: 'Karaoke instrumentals',
      mashups: 'Created mashups',
      estudio: 'Studio versions',
      musico: 'Chords and scores',
      concierto: 'Prepared concerts',
      base_de_datos: 'Library, history and settings'
    },
    ayudas: {
      portadas:
        'The originals. They are not deleted: some came from services that may no longer provide them.',
      miniaturas: 'Rebuilt on their own when each cover is shown.',
      separaciones:
        'The vocals, drums, bass and the rest of each song, for karaoke and mashups. Once a song is separated, the next mashup or karaoke with it takes seconds.',
      karaoke: 'What plays when you sing and what the phone downloads.',
      mashups: 'The ones you created. They are only deleted if you delete them.',
      estudio: 'The ones you created in Studio. They are only deleted if you delete them.',
      musico:
        'The ones from Musician mode. They are redone when you open the song; your corrections are kept.',
      concierto:
        'The script of each song for the virtual concert. Rebuilt on its own when it plays again.',
      base_de_datos:
        'Your library, playlists, history and settings, with the backups from each update.'
    },
    usado: 'Uses',
    todaLaBiblioteca: (s: string) => `With your whole library: about ${s}`,
    limite: 'Limit',
    liberar: 'Free up',
    liberado: (s: string) => `Freed ${s}.`,
    confirmarLiberar: (cat: string, s: string) => `Empty ${cat}? This frees ${s}.`,
    rehacer: (t: string) => `Rebuilding it would take about ${t} of computer work.`,
    rehacerSolo: 'Rebuilt on their own when used.',
    total: (s: string) => `NB Sound uses ${s} in total`,
    libre: (s: string) => `${s} free on the disk`,
    noCabe: (s: string) =>
      `With these limits NB Sound could take up ${s} more than what is free on the disk. Lower a limit or free up space.`,
    cancelar: 'Cancel'
  }
};
