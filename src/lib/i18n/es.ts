/**
 * Los textos de la interfaz, en español.
 *
 * Ningún texto visible se escribe en el marcado: sale de aquí. NB Sound empieza en
 * español, pero con los textos fuera del código otro idioma es un archivo más y no
 * una búsqueda por todo el proyecto (la misma regla que NB Books).
 */
export const es = {
  app: {
    nombre: 'NB Sound'
  },
  comun: {
    cerrar: 'Cerrar'
  },
  avisos: {
    region: 'Avisos',
    regionFallos: 'Fallos',
    cerrar: 'Cerrar el aviso',
    ventanaNoVisible: 'No se pudo mostrar la ventana de NB Sound.',
    veces: (n: number) => `${n} veces`
  },
  nav: {
    principal: 'Navegación principal',
    inicio: 'Inicio',
    biblioteca: 'Biblioteca',
    playlists: 'Playlists',
    dj: 'DJ Privado',
    radio: 'Radio',
    estudio: 'Estudio',
    musico: 'Modo músico',
    concierto: 'Concierto',
    aCiegas: 'A ciegas',
    tuMusica: 'Tu música',
    ajustes: 'Ajustes',
    porRevisar: 'Por revisar',
    pendientes: (n: number) => (n === 1 ? '1 pendiente' : `${n} pendientes`),
    colapsarLateral: 'Contraer',
    expandirLateral: 'Expandir barra lateral',
    secciones: {
      explorar: 'Explorar',
      tuMusica: 'Tu música',
      experiencias: 'Experiencias'
    }
  },
  busqueda: {
    etiqueta: 'Buscar en tu música',
    marcador: 'Canciones, álbumes, artistas o letras',
    ayudaAtajo: 'Buscar en tu música',
    borrar: 'Borrar búsqueda',
    titulo: 'Buscar',
    subtitulo: 'Encuentra artistas, álbumes, pistas y letras en toda tu biblioteca.',
    artistas: 'Artistas',
    albumes: 'Álbumes',
    pistas: 'Pistas',
    playlists: 'Playlists',
    sinResultados: (q: string) => `Nada en tu biblioteca coincide con «${q}».`,
    sinResultadosSub: 'Prueba con menos palabras, otra grafía o una frase de la letra.',
    resultados: (q: string) => `Resultados de «${q}»`,
    mejor: 'Mejor resultado',
    canciones: 'Canciones',
    todas: 'Todas las canciones',
    tipoArtista: 'Artista',
    tipoAlbum: 'Álbum',
    tipoCancion: 'Canción',
    escribe: 'Escribe arriba para buscar.',
    cerrarBusqueda: 'Cerrar búsqueda'
  },
  reproductor: {
    region: 'Reproductor',
    nadaSonando: 'Nada sonando',
    aCiegas: 'A ciegas',
    adivina: '¿Sabes cuál es?',
    mashup: 'DJ Mashups',
    barra: {
      enVivo: 'En vivo',
      estadosVivo: {
        conectando: 'Conectando…',
        sonando: 'Sonando',
        reconectando: 'Reconectando…',
        caida: 'Sin señal'
      },
      radioEnVivo: 'Radio en vivo',
      despues: (titulo: string) => `Después: ${titulo}`,
      locutor: (texto: string) => `Al micro: ${texto}`,
      alAire: 'Ver lo que está al aire',
      volverAlDirecto: 'Volver al directo',
      dejarRadio: 'Dejar la radio',
      favorita: 'Añadir la emisora a favoritas',
      quitarFavorita: 'Quitar la emisora de favoritas',
      guardarTitulo: 'Guardar lo que suena',
      tituloGuardado: 'Guardado en tus títulos de la radio.',
      djPrivado: 'DJ Privado',
      djPista: (n: number, total: number) => `Pista ${n} de ${total}`,
      mezclando: (pct: number) => `Mezclando · ${pct} %`,
      verSesion: 'Ver la sesión',
      meGusta: 'Me gusta en esta sesión',
      mezclarYa: 'Mezclar ya con la siguiente',
      volverAnterior: 'Volver a la anterior',
      verMashup: 'Ver el mashup',
      verPartida: 'Volver a la partida',
      callarFragmento: 'Callar el fragmento',
      atras10: 'Atrás 10 segundos',
      adelante10: 'Adelante 10 segundos',
      aBiblioteca: 'Añadir a la biblioteca',
      enBiblioteca: 'Añadido a la biblioteca.',
      mashupDatos: (bpm: number) => `Mashup · ${bpm} BPM`
    },
    eligeAlgo: 'Elige una canción para empezar',
    anterior: 'Anterior',
    siguiente: 'Siguiente',
    reproducir: 'Reproducir',
    pausar: 'Pausar',
    aleatorio: 'Aleatorio',
    repetir: 'Repetir',
    marcarFavorita: 'Añadir a favoritas',
    quitarFavorita: 'Quitar de favoritas',
    karaoke: 'Modo karaoke',
    // Los botones de tres estados dicen el estado y lo que hará la siguiente
    // pulsación: el color solo no basta para saber si es "esta" o "todas".
    karaokeModo: {
      desactivado: 'Karaoke desactivado. Pulsa para cantar esta canción',
      cancion: 'Karaoke en esta canción. Pulsa para dejarlo en todas',
      persistente: 'Karaoke en todas las canciones. Pulsa para desactivarlo'
    },
    modoSeguro: 'Modo seguro',
    modoSeguroModo: {
      desactivado: 'Modo seguro desactivado. Pulsa para filtrar esta canción',
      cancion: 'Modo seguro en esta canción. Pulsa para dejarlo en todas',
      persistente: 'Modo seguro en todas las canciones. Pulsa para desactivarlo'
    },
    karaokeNoAplica:
      'Esta canción no tiene instrumental: el karaoke sigue como lo dejaste y vuelve en la siguiente que lo tenga',
    cobertura: {
      completa: 'Filtrada palabra por palabra',
      porLinea: 'Filtrada por líneas: algunas palabras no tienen tiempo propio',
      parcial: 'Filtrada en parte: alguna palabra no se pudo situar y suena',
      limpia: 'Su letra no tiene nada que filtrar',
      sinPreparar: 'Suena sin filtrar: su letra no está preparada',
      instrumental: 'Instrumental: no hay nada que filtrar'
    },
    esperandoLetra: 'En pausa mientras se prepara lo que falta. Sigue sola al terminar.',
    sinCancionesAptas:
      'Ninguna canción de la cola se puede filtrar todavía. Prepara sus letras en la consola de Letras o cambia los ajustes del Modo seguro.',
    letras: 'Letras',
    cola: 'Cola',
    colaCon: (n: number) => (n === 1 ? 'Cola, 1 canción' : `Cola, ${n} canciones`),
    volumen: 'Volumen',
    silenciar: 'Silenciar',
    quitarSilencio: 'Quitar silencio',
    expandir: 'Reproducción ampliada',
    pantallaCompleta: 'Pantalla completa',
    salirPantallaCompleta: 'Salir de pantalla completa',
    mini: 'Minirreproductor',
    progreso: 'Progreso de la canción',
    repeticion: {
      ninguno: 'Repetir',
      todo: 'Repetir la cola',
      uno: 'Repetir esta canción'
    },
    masOpciones: 'Más opciones'
  },
  biblioteca: {
    titulo: 'Biblioteca',
    vistas: { albumes: 'Álbumes', artistas: 'Artistas', pistas: 'Pistas' },
    cuentaPistas: (n: number) => (n === 1 ? '1 pista' : `${n.toLocaleString('es')} pistas`),
    cuentaAlbumes: (n: number) => (n === 1 ? '1 álbum' : `${n.toLocaleString('es')} álbumes`),
    cuentaArtistas: (n: number) => (n === 1 ? '1 artista' : `${n.toLocaleString('es')} artistas`),
    densidad: {
      gridSm: 'Cuadrícula pequeña',
      gridMd: 'Cuadrícula mediana',
      gridLg: 'Cuadrícula grande',
      lista: 'Lista'
    },
    buscar: 'Buscar por pista, artista, álbum o letra',
    favoritas: 'Favoritas',
    sinVerificar: 'Sin verificar',
    con: {
      cantar: 'Listas para cantar',
      letra: 'Con letra lista',
      traducida: 'Traducidas',
      voces: 'Quién canta'
    },
    grupos: { todos: 'Todos', albumes: 'Álbumes', sencillos: 'Sencillos y EP' },
    favoritasEnCola: (n: number) =>
      n === 0
        ? 'Tus favoritas ya están listas o en camino.'
        : `${n === 1 ? '1 favorita' : `${n} favoritas`} en preparación. Puedes seguir escuchando.`,
    orden: 'Orden',
    ordenes: {
      tituloAsc: 'Título A-Z',
      tituloDesc: 'Título Z-A',
      artistaAsc: 'Artista A-Z',
      artistaDesc: 'Artista Z-A',
      albumAsc: 'Álbum A-Z',
      albumDesc: 'Álbum Z-A',
      anioDesc: 'Año reciente',
      anioAsc: 'Año antiguo',
      duracionDesc: 'Mayor duración',
      duracionAsc: 'Menor duración',
      recientes: 'Recientes',
      antiguas: 'Antiguas',
      masReproducidas: 'Más reproducidas',
      menosReproducidas: 'Menos reproducidas',
      relevancia: 'Relevancia',
      nombreAsc: 'Nombre A-Z',
      nombreDesc: 'Nombre Z-A',
      masPistas: 'Más pistas'
    },
    reproducir: 'Reproducir',
    anadirACola: 'Añadir a la cola',
    crearVersion: 'Crear una versión',
    crearVersiones: 'Crear versiones',
    verAcordes: 'Ver acordes y partitura',
    prepararAcordes: 'Preparar acordes y partituras',
    verEnConcierto: 'Verlo en concierto',
    hacerFestival: 'Hacer un festival',
    reproducirDespues: 'Reproducir a continuación',
    anadidasACola: (n: number) =>
      n === 1 ? 'Añadida a la cola' : `${n.toLocaleString('es')} canciones añadidas a la cola`,
    sonaraDespues: (n: number) =>
      n === 1
        ? 'Sonará a continuación'
        : `${n.toLocaleString('es')} canciones sonarán a continuación`,
    colaFallo: 'No se pudo cambiar la cola.',
    favoritaFallo: 'No se pudo guardar la favorita.',
    explorarFallo: 'El archivo de esta canción ya no está en el disco.',
    abrirAlbum: 'Abrir álbum',
    abrirArtista: 'Abrir artista',
    marcarFavorita: 'Marcar como favorita',
    quitarFavorita: 'Quitar de favoritas',
    convertirEnEmisora: 'Convertir en emisora',
    masAcciones: 'Más acciones',
    sinVerificarInsignia: 'Sin verificar',
    verCreditos: 'Ver créditos',
    completarDatos: 'Completar datos',
    editarDatos: 'Editar datos',
    mostrarEnExplorador: 'Mostrar en su carpeta',
    borrarCancion: 'Eliminar canción',
    cancelar: 'Cancelar',
    sonando: 'Reproduciéndose actualmente',
    completando: 'Buscando sus datos',
    completado: (r: {
      identificada: boolean;
      portada: boolean;
      letra: boolean;
      creditos: boolean;
    }) => {
      const nuevas = [
        r.portada && 'la portada',
        r.letra && 'la letra',
        r.creditos && 'los créditos'
      ].filter(Boolean);
      const anadidas =
        nuevas.length === 0
          ? ''
          : `${nuevas.length === 1 && !r.creditos ? 'Se añadió' : 'Se añadieron'} ${nuevas.join(' y ')}.`;
      if (r.identificada) return `Identificada. ${anadidas}`.trim();
      return anadidas || 'No se encontró nada nuevo.';
    },
    completarSinArchivo: 'No se encuentra el archivo de esta canción.',
    completarFallo: 'No se pudo completar. Vuelve a intentarlo.',
    lista: 'Canciones',
    columnas: { titulo: 'Título', album: 'Álbum', duracion: 'Duración' },
    vacia: 'No hay canciones que coincidan.',
    vaciaBiblioteca: 'Tu biblioteca está vacía.',
    vaciaTexto: 'Añade canciones o una carpeta entera: aparecerán aquí con sus portadas y letras.',
    sinCoincidencias: 'Nada coincide con lo que buscas.',
    sinCoincidenciasTexto: 'Prueba con menos palabras o quita algún filtro.',
    cargando: 'Cargando',
    // `albumes.tipo` guarda lo que trajo MusicBrainz, en inglés.
    tipos: { Album: 'Álbum', Single: 'Sencillo', EP: 'EP', Compilation: 'Recopilatorio' },
    album: {
      volver: 'Volver a la biblioteca',
      pistas: (n: number, duracion: string) =>
        `${n === 1 ? '1 pista' : `${n} pistas`} · ${duracion}`,
      aleatorio: 'Aleatorio',
      noEncontrado: 'Este álbum ya no está en la biblioteca.',
      masDe: (artista: string) => `Más de ${artista}`
    }
  },
  inicio: {
    pistas: 'Pistas',
    artistas: 'Artistas',
    albumes: 'Álbumes',
    retomar: 'Retomar reproducción',
    continuar: 'Continuar',
    destacado: 'Álbum destacado del día',
    verAlbum: 'Ver álbum',
    reproducir: 'Reproducir',
    vuelve: 'Vuelve a tu música',
    vuelveSub: 'Retoma canciones, álbumes y playlists de tu biblioteca.',
    ultima: 'Última reproducción',
    reproducciones: (n: number) => (n === 1 ? '1 reproducción' : `${n} reproducciones`),
    top: 'Tu top 10 canciones',
    topSub: 'Las que más has repetido en tu biblioteca.',
    podio: {
      lugar1: '1.º lugar',
      lugar2: '2.º lugar',
      lugar3: '3.º lugar'
    },
    playlists: 'Tus playlists destacadas',
    playlistsSub: 'Listas que has creado o escuchado más.',
    queGustan: 'Álbumes que vuelven a aparecer',
    queGustanSub: 'Discos con canciones favoritas o escuchas frecuentes.',
    artistas10: 'Artistas que más suenan',
    artistasSub: 'Los nombres que más aparecen en tu historial.',
    anadidos: 'Últimos añadidos',
    anadidosSub: 'Lo más reciente que entró a tu biblioteca.',
    anterior: 'Anterior',
    siguiente: 'Siguiente',
    masEscuchados: 'Tus 10 álbumes más escuchados',
    masEscuchadosSub: 'Los discos que más han pasado por reproducción.',
    sorprendeme: (titulo: string, artista: string) => `Sorpréndeme: «${titulo}» de ${artista}`
  },
  playlists: {
    titulo: 'Playlists',
    subtitulo: 'Listas manuales, favoritas y mezclas locales preparadas con tu biblioteca.',
    vaciasTitulo: 'Aún no hay playlists',
    vaciasTexto:
      'Crea la tuya, o pulsa «Crear para mí» cuando tengas música y NB Sound armará unas cuantas con lo que escuchas.',
    nueva: 'Nueva playlist',
    densidad: {
      gridSm: 'Cuadrícula pequeña',
      gridMd: 'Cuadrícula mediana',
      gridLg: 'Cuadrícula grande',
      lista: 'Lista'
    },
    buscar: 'Buscar por nombre o tipo',
    cuenta: (n: number) => (n === 1 ? '1 playlist' : `${n} playlists`),
    categoria: 'Categoría',
    categorias: {
      todo: 'Todo',
      meGusta: 'Me gusta',
      creada: 'Creadas por mí',
      inteligente: 'Creadas para ti',
      thisIs: 'This is...',
      sistema: 'Sistema'
    },
    ordenes: {
      recientes: 'Recientes',
      antiguas: 'Antiguas',
      nombreAsc: 'A → Z',
      nombreDesc: 'Z → A',
      masCanciones: 'Canciones ↓',
      menosCanciones: 'Canciones ↑'
    },
    resumen: (n: number, duracion: string) =>
      `${n === 1 ? '1 pista' : `${n} pistas`} · ${duracion}`,
    abrir: 'Abrir',
    anclar: 'Anclar',
    desanclar: 'Desanclar',
    anclada: 'Anclada',
    reproducir: 'Reproducir',
    aleatorio: 'Aleatorio',
    renombrar: 'Renombrar',
    borrar: 'Borrar',
    encolar: 'Añadir a la cola',
    duplicar: 'Duplicar',
    duplicada: (nombre: string) => `Copia creada: «${nombre}»`,
    vaciar: 'Vaciar',
    confirmarVaciarTitulo: '¿Vaciar la playlist?',
    confirmarVaciar: (nombre: string) =>
      `Se quitarán todas las canciones de «${nombre}». Las canciones siguen en tu biblioteca.`,
    vaciada: 'Playlist vaciada',
    anadirCanciones: 'Añadir canciones',
    buscarParaAnadir: 'Busca en tu biblioteca para añadir',
    yaEnLista: 'Ya está en la playlist',
    confirmarBorrar: (nombre: string) =>
      `¿Borrar «${nombre}»? Las canciones siguen en tu biblioteca.`,
    quitar: 'Quitar de la playlist',
    subir: 'Subir',
    bajar: 'Bajar',
    vacia: 'Esta playlist todavía no tiene canciones.',
    verMasCanciones: (n: number) => `Ver ${n.toLocaleString('es')} canciones más...`,
    noEncontrada: 'Esta playlist ya no existe.',
    volver: 'Volver a Playlists',
    nombre: 'Nombre',
    descripcion: 'Descripción (opcional)',
    crear: 'Crear',
    guardar: 'Guardar',
    cancelar: 'Cancelar',
    anadirA: 'Añadir a playlist',
    anadida: (nombre: string) => `Añadida a «${nombre}»`,
    quitada: (nombre: string) => `Eliminada de «${nombre}»`,
    yaEstaba: (nombre: string) => `Ya estaba en «${nombre}»`,
    errores: {
      INVALID_INPUT: 'El nombre no puede estar vacío ni pasar de 120 caracteres.',
      NAME_TAKEN: 'Ya tienes una playlist con ese nombre.'
    } as Record<string, string>
  },
  ajustes: {
    atajos: 'Atajos',
    listaAtajos: [
      { tecla: 'F11', accion: 'Pantalla completa' },
      { tecla: 'Ctrl + K', accion: 'Buscar' },
      { tecla: 'Ctrl + Q', accion: 'Cola de reproducción' },
      { tecla: 'Ctrl + M', accion: 'Minirreproductor' },
      { tecla: 'S', accion: 'Aleatorio' },
      { tecla: 'R', accion: 'Repetición' },
      { tecla: 'L', accion: 'Letras' },
      { tecla: 'F', accion: 'Reproducción ampliada' },
      { tecla: 'K', accion: 'Karaoke' },
      { tecla: 'D', accion: 'Sorpréndeme' },
      { tecla: '+ / -', accion: 'Subir / bajar volumen' },
      { tecla: 'Escape', accion: 'Salir de la reproducción ampliada' }
    ],
    lenguajeDiseno: 'Lenguaje de diseño',
    gruposTemas: {
      nb_sound: 'NB Sound',
      nb_hub: 'NB Hub',
      nb_books: 'NB Books',
      nb_selfcare: 'NB SelfCare',
      nb_capital: 'NB Capital',
      nb_vault: 'NB Vault',
      nb_memory: 'NB Memory',
      personal: 'Estilos personales'
    },
    titulo: 'Ajustes',
    secciones: 'Secciones de Ajustes',
    biblioteca: 'Biblioteca',
    reproduccion: 'Reproducción',
    apariencia: 'Apariencia',
    almacenamiento: 'Almacenamiento',
    acercaDe: 'Acerca de',
    producto: 'NB Sound',
    dispositivos: 'Dispositivos',
    dispositivosSub: 'Tu música en el teléfono, en una tarjeta o en la fiesta.',
    telefonos: 'Tus teléfonos',
    permitirTelefonos: 'Permitir que tus teléfonos se conecten',
    permitirAyuda:
      'NB Sound Mobile sincroniza tu música y controla este equipo desde la misma red Wi-Fi.',
    escuchandoEn: (d: string) => `Disponible en ${d}`,
    conectarTelefono: 'Conectar un teléfono',
    sinTelefonos: 'Todavía no has conectado ningún teléfono.',
    conectadoAhora: 'Conectado ahora',
    controlando: 'Controlando este equipo',
    ultimaConexion: (fecha: string) => `Última conexión: ${fecha}`,
    sinConexiones: 'Aún no se ha conectado',
    quitar: 'Quitar',
    quitarTelefono: (nombre: string) => `Quitar ${nombre}`,
    quitarAyuda: (nombre: string) =>
      `${nombre} dejará de sincronizar y de controlar este equipo. Para volver a usarlo tendrás que conectarlo de nuevo.`,
    cancelar: 'Cancelar',
    tituloQr: 'Conectar un teléfono',
    instruccionesQr:
      'Abre NB Sound Mobile y escanea este código. El teléfono tiene que estar en la misma red Wi-Fi que este equipo.',
    codigoManual: 'Si no puedes escanearlo, escribe este código:',
    caduca: (s: number) => `Caduca en ${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`,
    caducado: 'El código caducó.',
    otroCodigo: 'Generar otro código',
    cerrar: 'Cerrar',
    qr: 'Código QR para conectar un teléfono',
    emparejado: (nombre: string) => `${nombre} ya está conectado.`,
    sinServidor:
      'No se pudo abrir la conexión con los teléfonos. Comprueba que este equipo está conectado a una red.',
    carpeta: 'Carpeta de tu música',
    sinCarpeta: 'Todavía no hay carpeta. La eliges al importar música.',
    nombre: 'Tu nombre',
    fotoPerfil: 'Foto de perfil',
    cambiarFoto: 'Cambiar imagen',
    normalizar: 'Igualar el volumen entre canciones',
    normalizarAyuda:
      'Lleva todas las canciones al mismo nivel (EBU R128). Se aplica desde la siguiente.',
    seguirEnBandeja: 'Seguir en la bandeja al cerrar',
    seguirEnBandejaAyuda:
      'Cerrar la ventana la esconde y la música sigue; vuelve o sal desde el icono de NB Sound en la bandeja. Sin bandeja, cerrar cierra NB Sound.',
    tema: 'Tema',
    tipografia: 'Tipografía',
    escala: 'Tamaño de la interfaz',
    porcentaje: (n: number) => `${n} %`,
    colorPortada:
      'La reproducción, los álbumes, los artistas y las playlists toman el color de su portada',
    muestra: 'NB Sound, tu música',
    version: (v: string) => `NB Sound ${v}`,
    licencia:
      'Software libre bajo la licencia Apache 2.0. Los modelos de los agregados tienen sus propias licencias.',
    terceros: 'Incluye componentes de terceros con sus licencias (THIRD-PARTY-NOTICES.md).',
    modelos:
      'Los agregados usan htdemucs de Meta (MIT) para el karaoke, los modelos de Essentia del MTG de la Universitat Pompeu Fabra (CC BY-NC, uso no comercial) para el análisis y all-MiniLM-L6-v2 (Apache-2.0) para los pedidos al DJ.',
    agregados: 'Agregados',
    modoSeguro: 'Modo seguro',
    karaoke: 'Karaoke',
    voces: 'Voces',
    privacidad: 'Privacidad y servicios en línea',
    irAPrivacidad: 'Ir a privacidad',
    ia: 'Inteligencia artificial'
  },
  importacion: {
    cancelar: 'Cancelar la importación: lo ya añadido se queda',
    soltar: 'Suelta para añadir a tu biblioteca',
    soltarAyuda:
      'Canciones o carpetas enteras. Lo que no se pueda identificar queda en Por revisar.',
    anadir: 'Añadir música',
    anadirArchivos: 'Añadir archivos',
    anadirCarpeta: 'Añadir carpeta',
    catalogando: (n: number) => (n === 1 ? 'Catalogando 1 canción' : `Catalogando ${n} canciones`),
    deTotal: (hechos: number, total: number) => `${hechos} de ${total}`,
    deTotalCon: (hechos: number, total: number, archivo: string) =>
      `${hechos} de ${total} · ${archivo}`,
    resumen: (anadidas: number, revisar: number) =>
      revisar > 0
        ? `${anadidas === 1 ? '1 añadida' : `${anadidas} añadidas`}. ${revisar} por revisar`
        : anadidas === 1
          ? '1 añadida'
          : `${anadidas} añadidas`,
    sinVerificar: (n: number) => (n === 1 ? '1 sin verificar' : `${n} sin verificar`),
    verPorRevisar: 'Ver Por revisar',
    cerrar: 'Cerrar',
    subtitulo: 'Importa pistas individuales o carpetas a tu biblioteca local',
    archivosDesc: 'Selecciona pistas de audio (.mp3, .flac, .m4a, .wav)',
    carpetaDesc: 'Escanea un directorio entero con sus subcarpetas y carátulas',
    arrastrarTitulo: 'Arrastrar y soltar',
    arrastrarDesc: 'Puedes arrastrar archivos o carpetas a la ventana en cualquier momento',
    arrastrarActivo: 'Suelta los archivos aquí para comenzar a importar',
    estadoBiblioteca: 'Estado de la biblioteca',
    archivosPorRevisar: (n: number) =>
      n === 1 ? '1 archivo pendiente por revisar' : `${n} archivos pendientes por revisar`,
    sinPendientes: 'Todo el contenido catalogado sin incidencias'
  },
  permisos: {
    titulo: 'Permisos',
    ayuda:
      'Lo que NB Sound necesita del sistema. Se comprueba solo, y si algo falta se pide desde aquí con la ventana de tu sistema.',
    servicios: { telefono: 'Tu teléfono', fiesta: 'El Modo fiesta' },
    para: {
      telefono: 'Que NB Sound Mobile encuentre este equipo y se conecte en tu red.',
      fiesta: 'Que tus invitados abran la página de la fiesta desde su móvil.'
    },
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado por el cortafuegos',
      sinCortafuegos: 'Permitido',
      desconocido: 'No se puede comprobar'
    },
    comprobando: 'Comprobando',
    permitir: 'Permitir',
    pidiendo: 'Esperando al sistema',
    cortafuegos: (nombre: string) =>
      `Cortafuegos del sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'cortafuegos', macos: 'cortafuegos' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'NB Sound no usa el micrófono, la cámara ni tu ubicación, y solo lee la carpeta de música que eliges.',
    bloqueadoTitulo: 'El cortafuegos lo está bloqueando',
    avisoAlAbrir: 'Tu teléfono no puede conectarse. Permítelo en Ajustes > Permisos.',
    bloqueadoTelefono:
      'Tu teléfono no puede llegar a este equipo. Permítelo y el sistema te pedirá confirmarlo.',
    bloqueadoFiesta:
      'Los móviles de tus invitados no pueden abrir la página. Permítelo y el sistema te pedirá confirmarlo.'
  },
  karaokeConsola: {
    titulo: 'Karaoke',
    abrir: 'Abrir la consola de karaoke'
  },
  vocesConsola: {
    titulo: '¿Quién canta?',
    abrir: 'Averiguar quién canta cada verso'
  },
  letrasConsola: {
    titulo: 'Letras',
    abrir: 'Abrir la consola de letras'
  }
} as const;

export type Textos = typeof es;
