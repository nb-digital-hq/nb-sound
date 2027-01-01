/**
 * Textos de las pantallas que se cargan aparte del arranque (`check-paquete`).
 *
 * `es.ts` entra entero en el arranque, así que un texto que solo usa un diálogo o
 * una sección diferida lo pagaría cada apertura de la aplicación. Aquí van esos:
 * solo los importan módulos que ya se cargan a demanda, y con ellos se cargan.
 */
export const esAparte = {
  cola: {
    titulo: 'Cola de reproducción',
    vaciar: 'Vaciar',
    vaciarDetalle: 'Quita todas menos la que suena',
    quitarFiesta: (n: number) => `Quitar las de la fiesta (${n})`,
    quitarFiestaDetalle: 'Quita las canciones que pidieron los invitados del Modo fiesta',
    deFiesta: 'Fiesta',
    vacia: 'La cola está vacía. Reproduce algo o añádelo desde tu biblioteca.',
    sonando: 'Sonando',
    pausada: 'Pausada',
    reproducir: (t: string) => `Reproducir ${t}`,
    quitar: (t: string) => `Quitar ${t} de la cola`,
    moverConTeclado: 'Alt+Arriba y Alt+Abajo para mover'
  },
  reproduciendo: {
    titulo: 'Reproduciendo',
    volver: 'Volver',
    karaoke: 'Karaoke: canta tú',
    album: (a: string) => `Álbum · ${a}`,
    anio: (a: number) => `Año · ${a}`,
    duracion: (d: string) => `Duración · ${d}`,
    letras: 'Letras',
    sinLetra: 'Esta canción no tiene letra guardada.',
    nadaSonando: 'No suena nada. Elige una canción en tu biblioteca.',
    irA: (t: string) => `Ir a ${t}`,
    verLetras: 'Ver letras',
    cantan: 'Quién canta',
    losDos: 'Los dos',
    verPortada: 'Ver portada'
  },
  mini: {
    cerrarMini: 'Cerrar el minirreproductor',
    volverDeMini: 'Volver a la ventana de NB Sound'
  },
  menuBarra: {
    sorprendeme: 'Sorpréndeme',
    destino: 'Dónde suena',
    esteEquipo: 'Este equipo',
    sonandoAqui: 'Sonando aquí',
    controlandoDesde: (nombre: string) => `${nombre} lo está controlando`,
    escucharEnElTelefono: 'Para escuchar en el teléfono, elígelo desde NB Sound Mobile.',
    conectarTelefono: 'Conectar un teléfono',
    anadirAPlaylist: 'Añadir a una playlist'
  },
  tuMusica: {
    fotoInvalida: 'Esa imagen no se pudo usar. Elige un PNG o un JPG.',
    identidad: 'Tu identidad musical',
    anonimo: 'Tu música',
    cambiarNombre: 'Cambiar tu nombre',
    nombreMarcador: 'Cómo quieres que te llame',
    resumen: (r: number, d: number, b: number) =>
      `${r.toLocaleString('es')} reproducciones · ${d.toLocaleString('es')} pistas distintas de ${b.toLocaleString('es')} en biblioteca.`,
    anioFavorito: (a: number) => `Año favorito: ${a}`,
    horaPico: (h: string) => `Hora pico: ${h}`,
    diasActivos: (n: number) => (n === 1 ? '1 día activo este mes' : `${n} días activos este mes`),
    esencia: 'Reproducir tu esencia',
    actualizar: 'Actualizar',
    actividad: 'Tu actividad',
    actividadSub: 'Lo que tu historial local dice de ti.',
    escuchadas: 'Pistas escuchadas',
    artistas: 'Artistas distintos',
    albumes: 'Álbumes distintos',
    tiempo: 'Tiempo escuchado',
    animo: 'Mood del día',
    sinEscuchasHoy: 'Todavía no has escuchado nada hoy.',
    escuchasHoy: (n: number) =>
      n === 1 ? '1 pista reproducida hoy.' : `${n} pistas reproducidas hoy.`,
    mes: 'Actividad del mes',
    leyenda: { nada: 'Sin escuchas', poco: '1–5', medio: '6–15', mucho: '16+' },
    dia: (d: number, n: number) => `Día ${d}: ${n === 1 ? '1 escucha' : `${n} escuchas`}`,
    querido: 'Lo que más has querido',
    queridoSub: 'Tus tops según el historial. Álbum o artista llevan a su vista en la biblioteca.',
    topCanciones: 'Top canciones',
    topAlbumes: 'Top álbumes',
    topArtistas: 'Top artistas',
    vacio: 'Escucha música y aquí aparecerá lo que tu historial dice de ti.'
  },
  artista: {
    tipo: 'Artista',
    populares: 'Populares',
    mostrarMas: 'Mostrar más',
    mostrarMenos: 'Mostrar menos',
    albumes: 'Álbumes',
    sencillos: 'Sencillos y EP',
    canciones: 'Todas sus canciones',
    aleatorio: 'Aleatorio',
    resumen: (albumes: number, pistas: number) =>
      `${albumes === 1 ? '1 álbum' : `${albumes} álbumes`} · ${pistas === 1 ? '1 pista' : `${pistas} pistas`}`,
    noEncontrado: 'Este artista ya no está en la biblioteca.'
  },
  borrarPista: {
    titulo: '¿Eliminar canción?',
    detalle: (titulo: string) =>
      `«${titulo}» saldrá de la biblioteca, de tus playlists y del móvil. Su archivo puede quedarse donde está o ir a la papelera, desde donde se recupera.`,
    soloBiblioteca: 'Quitar de la biblioteca',
    tambienArchivo: 'Quitar y mover el archivo a la papelera',
    borrada: (titulo: string) => `«${titulo}» ya no está en la biblioteca`,
    fallo: 'No se pudo quitar la canción. Su archivo no se tocó.'
  },
  porRevisar: {
    titulo: 'Por revisar',
    subtitulo:
      'Canciones que NB Sound no pudo confirmar solo. Están agrupadas por lo que les pasa, con lo que suele convenir a la vista.',
    resumen: 'Qué les pasa',
    vacioTitulo: 'Nada por revisar',
    vacio: 'Todo lo que importaste está en tu biblioteca.',
    cuenta: (n: number) =>
      n === 1 ? '1 canción espera tu decisión' : `${n} canciones esperan tu decisión`,
    enCurso: (hechas: number, total: number) =>
      `Trabajando… ${hechas.toLocaleString('es')} de ${total.toLocaleString('es')}`,
    /** Cada grupo dice su motivo una vez; las filas ya no lo repiten. */
    grupos: {
      elegir: {
        titulo: '¿Es la versión correcta?',
        ayuda: 'Encontramos cómo se llaman, pero no estamos seguros. Confirma la que es.'
      },
      sinConfirmar: {
        titulo: 'Sin confirmar',
        ayuda: 'Traen sus datos, pero ninguna fuente los confirma.'
      },
      noEncontradas: {
        titulo: 'No las encontramos',
        ayuda: 'Ninguna fuente las conoce. Puedes importarlas con lo que traen.'
      },
      repetidas: {
        titulo: 'Ya las tienes',
        ayuda: 'Son copias de canciones que ya están en tu biblioteca.'
      },
      fallidas: {
        titulo: 'No se pudieron guardar',
        ayuda: 'Algo falló al escribir sus datos en el archivo.'
      },
      danadas: {
        titulo: 'Archivos dañados',
        ayuda: 'Están incompletos o no se pueden leer.'
      }
    },
    sonido: {
      falta:
        'Conecta tu cuenta gratuita de AcoustID y NB Sound podrá reconocer canciones por su sonido. Después, usa «Buscar de nuevo».',
      rechazada:
        'AcoustID ya no acepta tu conexión, así que NB Sound no está reconociendo canciones por su sonido. Vuelve a conectarla.'
    },
    esEsta: 'Es esta',
    verMas: (n: number) => (n === 1 ? 'Otra versión' : `Otras ${n} versiones`),
    verMenos: 'Menos versiones',
    importar: 'Importar',
    importarTalCual: 'Importar tal como está',
    importarGrupo: (n: number) => (n === 1 ? 'Importar' : `Importar las ${n}`),
    importarTodas: 'Importar todas tal como están',
    descartar: 'Descartar',
    descartarGrupo: (n: number) => (n === 1 ? 'Descartar' : `Descartar las ${n}`),
    descartarTodas: 'Descartar todas',
    reintentar: 'Reintentar',
    reintentarGrupo: (n: number) => (n === 1 ? 'Reintentar' : `Reintentar las ${n}`),
    buscarDeNuevo: 'Buscar de nuevo',
    masAcciones: 'Más acciones',
    sinEtiquetas: 'Sin etiquetas',
    yaEsta: (cual: string) => `Ya está como ${cual}`,
    importada: 'Importada sin verificar.',
    importadas: (n: number) => (n === 1 ? '1 canción importada.' : `${n} canciones importadas.`),
    elegida: 'Importada con sus datos.',
    descartadas: (n: number) =>
      n === 1 ? 'Enviada a la papelera.' : `${n} archivos enviados a la papelera.`,
    reintentando: 'Se vuelve a buscar.',
    confirmarImportar: (n: number) =>
      n === 1 ? '¿Importar 1 canción sin verificar?' : `¿Importar ${n} canciones sin verificar?`,
    faltara: 'Entrarán con los datos que traen. Les faltará:',
    falta: { portada: 'portada', letra: 'letra', album: 'álbum', anio: 'año' } as Record<
      string,
      string
    >,
    nadaFalta: 'Entrarán con los datos que traen.',
    confirmarDescartar: (n: number) =>
      n === 1 ? '¿Descartar 1 archivo?' : `¿Descartar ${n} archivos?`,
    papelera: 'Irán a la papelera del sistema: puedes recuperarlos desde allí.',
    confirmar: 'Importar',
    confirmarDescarte: 'Descartar',
    cancelar: 'Cancelar',
    error: 'No se pudo completar. Vuelve a intentarlo.'
  },
  playlistDj: { actuacion: 'Actuación del DJ: suena con sus mezclas.' },
  comun: {
    error: 'No se pudo completar. Vuelve a intentarlo.'
  },
  apariencia: {
    idioma: 'Idioma',
    idiomaAyuda: 'Cambia toda la interfaz al momento, sin reiniciar.',
    // En el orden de `audio/ecualizador.rs` (el de libVLC); el índice es lo que se guarda.
    preseleccionesEq: [
      'Plano',
      'Clásica',
      'Club',
      'Dance',
      'Graves',
      'Graves y agudos',
      'Agudos',
      'Auriculares',
      'Sala grande',
      'En vivo',
      'Fiesta',
      'Pop',
      'Reggae',
      'Rock',
      'Ska',
      'Suave',
      'Soft rock',
      'Techno'
    ],
    nombresTemas: {
      hub_forja_nocturna: 'Forja Nocturna',
      hub_arcilla_nocturna: 'Arcilla Nocturna',
      hub_carbono_frio: 'Carbono Frío',
      hub_titanio_industrial: 'Titanio Industrial',
      hub_cobre_oxidado: 'Cobre Oxidado',
      hub_terracota_solar: 'Terracota Solar',
      hub_arcilla_calida: 'Arcilla Cálida',
      hub_marfil_grafito: 'Marfil Grafito',
      hub_piedra_arena: 'Piedra Arena',
      hub_blanco_editorial: 'Blanco Editorial',
      books_gabinete: 'Gabinete',
      books_oro_negro: 'Oro Negro',
      books_cafe_nocturno: 'Café Nocturno',
      books_tinta_nocturna: 'Tinta Nocturna',
      books_vigilia: 'Vigilia',
      books_marfil_dorado: 'Marfil Dorado',
      books_sepia_imperial: 'Sepia Imperial',
      books_pergamino: 'Pergamino',
      books_papel_claro: 'Papel Claro',
      books_papel_sepia: 'Papel Sepia',
      selfcare_pulso_nocturno: 'Pulso Nocturno',
      selfcare_esmeralda_nocturna: 'Esmeralda Nocturna',
      selfcare_bosque_boreal: 'Bosque Boreal',
      selfcare_amatista_zen: 'Amatista Zen',
      selfcare_coral_abisal: 'Coral Abisal',
      selfcare_lino_carmesi: 'Lino Carmesí',
      selfcare_salvia_lino: 'Salvia y Lino',
      selfcare_menta_cristalina: 'Menta Cristalina',
      selfcare_lavanda_calma: 'Lavanda Calma',
      selfcare_coral_amanecer: 'Coral Amanecer',
      sound_terciopelo_borgona: 'Terciopelo Borgoña',
      sound_carmesi_nocturno: 'Carmesí Nocturno',
      sound_crepusculo_violeta: 'Crepúsculo Violeta',
      sound_aurora_boreal: 'Aurora Boreal',
      sound_ocean_abisal: 'Océano Abisal',
      sound_marfil_borgona: 'Marfil Borgoña',
      sound_rosa_polar: 'Rosa Polar',
      sound_glacial_azul: 'Glaciar Azul',
      sound_menta_fresh: 'Menta Fresh',
      sound_cielo_coral: 'Cielo Coral',
      capital_boveda_esmeralda: 'Bóveda Esmeralda',
      capital_jade_nocturno: 'Jade Nocturno',
      capital_oro_liquido: 'Oro Líquido',
      capital_acero_azul: 'Acero Azul',
      capital_bronce_antiguo: 'Bronce Antiguo',
      capital_papel_moneda: 'Papel Moneda',
      capital_lino_oliva: 'Lino Oliva',
      capital_banca_clara: 'Banca Clara',
      capital_arena_fiscal: 'Arena Fiscal',
      capital_perla_neutra: 'Perla Neutra',
      vault_tinta_zafiro: 'Tinta Zafiro',
      vault_cobalto_nocturno: 'Cobalto Nocturno',
      vault_medianoche_azul: 'Medianoche Azul',
      vault_zafiro_profundo: 'Zafiro Profundo',
      vault_indigo_profundo: 'Índigo Profundo',
      vault_folio_marino: 'Folio Marino',
      vault_nieve_zafiro: 'Nieve Zafiro',
      vault_papel_color: 'Papel en Color',
      vault_bruma_clara: 'Bruma Clara',
      vault_tinta_fria: 'Tinta Fría',
      memory_cuarto_oscuro: 'Cuarto Oscuro',
      memory_vampiro_royal: 'Vampiro Royal',
      memory_sakura_nocturno: 'Sakura Nocturno',
      memory_latte_cosmico: 'Latte Cósmico',
      memory_ambar_calido: 'Ámbar Cálido',
      memory_album_ciruela: 'Álbum Ciruela',
      memory_rosa_polvo: 'Rosa Polvo',
      memory_violeta_suave: 'Violeta Suave',
      memory_crema_revelado: 'Crema Revelado',
      memory_malva_clara: 'Malva Clara',
      personal_oled_cian: 'Negro Puro (OLED)',
      personal_oled_hielo: 'Hielo OLED',
      personal_oled_esmeralda: 'Esmeralda OLED',
      personal_oled_amatista: 'Amatista OLED',
      personal_voltaje_azul: 'Voltaje Azul',
      personal_lima_laser: 'Lima Láser',
      personal_selva_neon: 'Selva Neón',
      personal_cyberpunk_neon: 'Cyberpunk Neón',
      personal_terminal_verde: 'Terminal Verde',
      personal_plasma_morado: 'Plasma Morado',
      personal_neon_citrico: 'Neón Cítrico',
      personal_obsidiana_neon: 'Obsidiana Neón',
      personal_sangre_dragon: 'Sangre de Dragón',
      personal_lava_negra: 'Lava Negra',
      personal_fuego_solar: 'Fuego Solar',
      personal_magma_violeta: 'Magma Violeta',
      personal_grafito_radioactivo: 'Grafito Radioactivo',
      personal_papel_oscuro: 'Papel Oscuro',
      personal_eink_alto_claro: 'Tinta Alto Contraste Claro',
      personal_eink_alto_oscuro: 'Tinta Alto Contraste Oscuro',
      personal_synthwave_atardecer: 'Synthwave Atardecer',
      personal_oled_rubi: 'Rubí OLED',
      personal_abismo_turquesa: 'Abismo Turquesa',
      personal_fiordo_nordico: 'Fiordo Nórdico',
      personal_espresso_tostado: 'Espresso Tostado',
      personal_matcha_suave: 'Matcha Suave',
      personal_amanecer_coral: 'Amanecer Coral',
      personal_niebla_nordica: 'Niebla Nórdica',
      personal_lavanda_editorial: 'Lavanda Editorial',
      personal_papel_perla: 'Papel Perla'
    } as Record<string, string>
  },
  bienvenida: {
    titulo: 'Tu música, en su mejor versión',
    subtitulo:
      'NB Sound ordena tu biblioteca, completa portadas y letras, y la hace sonar como merece. Todo en este equipo.',
    nombre: '¿Cómo te llamamos?',
    nombreMarcador: 'Tu nombre',
    carpetaTitulo: 'Tengo una carpeta con mi música',
    carpetaTexto: 'NB Sound la importa entera y vigila lo que copies en ella después.',
    carpetaBoton: 'Elegir la carpeta',
    sueltaTitulo: 'Quiero añadir canciones sueltas',
    sueltaTexto: 'Elige archivos o arrástralos a la ventana cuando quieras.',
    sueltaBoton: 'Añadir canciones',
    copiaTitulo: 'Vengo de otro equipo',
    copiaTexto: 'Restaura una copia de seguridad de NB Sound: biblioteca, playlists e historial.',
    copiaBoton: 'Restaurar una copia',
    buscando: 'Buscando canciones en tu carpeta. Puedes seguir usando NB Sound mientras tanto.',
    restaurada: 'Copia restaurada. NB Sound se reinicia para aplicarla.'
  },
  dondeVive: {
    titulo: 'Dónde vive tu música',
    ayuda:
      'Si mueves la carpeta, formateas o vienes de otro equipo, NB Sound la busca sola al abrir. Si no la encuentra, te pregunta dónde está.',
    sinCarpeta: 'Aún no tienes carpeta de música: se elige al importar.',
    todas: (n: number) =>
      n === 1 ? 'Tu canción está aquí.' : `Tus ${n.toLocaleString('es')} canciones están aquí.`,
    faltan: (faltan: number, total: number) =>
      faltan === 1
        ? `Falta 1 de tus ${total.toLocaleString('es')} canciones.`
        : `Faltan ${faltan.toLocaleString('es')} de tus ${total.toLocaleString('es')} canciones.`,
    perdida: 'Tu música no está en esta carpeta. Elige dónde está ahora.',
    vacia: 'Tu biblioteca aún no tiene canciones.',
    comprobar: 'Comprobar',
    elegir: 'Elegir',
    comprobado: 'Comprobado: todo está en su sitio.',
    // El aviso del arranque
    preguntaTitulo: '¿Dónde está tu música?',
    pregunta: (total: number) =>
      `Tus ${total.toLocaleString('es')} canciones estaban en esta carpeta, pero ya no están ahí. Si la moviste, formateaste o vienes de otro equipo, dime dónde está ahora y todo seguirá como lo dejaste.`,
    buscar: 'Buscar mi música',
    ahoraNo: 'Ahora no',
    recuperada: 'Tu música cambió de sitio y NB Sound la encontró sola.',
    ninguna: 'Ahí no está ninguna de tus canciones. Prueba con otra carpeta.'
  },
  carpetaMusica: {
    cambiar: 'Cambiar',
    titulo: 'Cambiar la carpeta de tu música',
    misma: 'Esa ya es la carpeta de tu música.',
    yaEsta: (n: number) =>
      n === 1
        ? 'Tu canción ya está ahí: NB Sound solo tiene que apuntar a la nueva carpeta.'
        : `Tus ${n.toLocaleString('es')} canciones ya están ahí: NB Sound solo tiene que apuntar a la nueva carpeta.`,
    faltan: (encontradas: number, total: number) =>
      encontradas === 0
        ? `Ahí no hay ninguna de tus ${total.toLocaleString('es')} canciones. NB Sound puede llevarlas: cada una a su misma subcarpeta, y las originales se quitan al terminar.`
        : `Ahí están ${encontradas.toLocaleString('es')} de tus ${total.toLocaleString('es')} canciones. NB Sound puede llevar las demás: cada una a su misma subcarpeta.`,
    mover: 'Llevar mi música',
    usar: 'Usar esta carpeta',
    otra: 'Elegir otra',
    parcial: (encontradas: number, total: number) =>
      `Ahí están ${encontradas.toLocaleString('es')} de tus ${total.toLocaleString('es')} canciones. Las demás no se podrán reproducir hasta que estén en esa carpeta.`,
    usarSinMover: 'Usar sin mover',
    usarSinMoverAviso:
      'Si no mueves la música, las canciones que no estén en la carpeta nueva no se podrán reproducir hasta que las lleves tú.',
    moviendo: (hechas: number, total: number) =>
      `Llevando tu música… ${hechas.toLocaleString('es')} de ${total.toLocaleString('es')}`,
    hecho: 'La carpeta de tu música ya es la nueva.',
    movidas: (n: number) =>
      n === 1
        ? 'Una canción movida a la carpeta nueva.'
        : `${n.toLocaleString('es')} canciones movidas a la carpeta nueva.`,
    fallo:
      'No se pudo llevar tu música (¿espacio, permisos?). Todo ha vuelto a su sitio y la carpeta no ha cambiado.',
    dentro: 'La carpeta nueva no puede estar dentro de la actual, ni al revés.'
  },
  descubrir: {
    titulo: (que: string) => `Para lo que pides: ${que}`,
    sinAnalisis:
      'Todavía no hay canciones analizadas. Se analizan solas en segundo plano después de importarlas.',
    nada: 'Ninguna canción encaja lo bastante con lo que pides.',
    intenciones: {
      triste: 'triste',
      alegre: 'alegre',
      fiesta: 'para fiesta',
      entrenar: 'para entrenar',
      concentrarse: 'para concentrarte',
      tranquila: 'tranquila',
      nocturna: 'nocturna',
      intensa: 'intensa',
      suave: 'suave',
      rapida: 'rápida',
      lenta: 'lenta'
    },
    secciones: {
      masFiesteras: 'Más fiesteras',
      masBailables: 'Más bailables',
      masRapidas: 'Más rápidas',
      energiaAlta: 'Energía alta',
      masMelancolicas: 'Más melancólicas',
      tristesSuaves: 'Tristes pero suaves',
      tristesConEnergia: 'Tristes con más energía',
      masIntensas: 'Más intensas',
      ritmoAlto: 'Ritmo alto',
      energiaParaMoverse: 'Energía para moverse',
      masEnfocadas: 'Más enfocadas',
      tranquilasParaTrabajar: 'Tranquilas para trabajar',
      bajaDistraccion: 'Baja distracción',
      masNocturnas: 'Más nocturnas',
      oscurasYCalmadas: 'Oscuras y calmadas',
      suavesDeNoche: 'Suaves de noche',
      masTranquilas: 'Más tranquilas',
      suavesParaBajarRitmo: 'Suaves para bajar ritmo',
      paraLevantarAnimo: 'Para levantar ánimo',
      alegresYLigeras: 'Alegres y ligeras',
      masSuaves: 'Más suaves',
      bajaEnergia: 'Baja energía',
      masLentas: 'Más lentas',
      bajaVelocidad: 'Baja velocidad',
      seleccionSugerida: 'Selección sugerida'
    } as Record<string, string>
  },
  agregados: {
    ayuda:
      'Funciones grandes y opcionales. Se descargan con un clic de las publicaciones de NB Sound (los modelos de letras, de su repositorio público en una versión fija y comprobada), y quitarlas libera su espacio en el acto.',
    nombres: {
      karaoke: 'Karaoke',
      analisis: 'Análisis musical',
      textoDj: 'Pedidos al DJ en tus palabras',
      aceleracion: 'Aceleración por GPU',
      whisperTiny: 'Letras: modelo Tiny',
      whisperBase: 'Letras: modelo Base',
      whisperSmall: 'Letras: modelo Small',
      whisperMedium: 'Letras: modelo Medium',
      whisperLargeV3Turbo: 'Letras: modelo Large v3 Turbo',
      vozEsEs1: 'Locutor: español de España 1',
      vozEsEs2: 'Locutor: español de España 2',
      vozEsEs3: 'Locutor: español de España 3',
      vozEsMx1: 'Locutor: español de México 1',
      vozEsMx2: 'Locutor: español de México 2',
      vozEnUs1: 'Locutor: inglés de Estados Unidos 1',
      vozEnUs2: 'Locutor: inglés de Estados Unidos 2',
      vozEnUs3: 'Locutor: inglés de Estados Unidos 3',
      vozEnUs4: 'Locutor: inglés de Estados Unidos 4',
      vozEnUs5: 'Locutor: inglés de Estados Unidos 5',
      vozEnGb1: 'Locutor: inglés del Reino Unido 1',
      vozEnGb2: 'Locutor: inglés del Reino Unido 2',
      vozEnGb3: 'Locutor: inglés del Reino Unido 3',
      vozPtBr1: 'Locutor: portugués de Brasil 1',
      vozPtBr2: 'Locutor: portugués de Brasil 2',
      vozPtBr3: 'Locutor: portugués de Brasil 3',
      vozPtPt1: 'Locutor: portugués de Portugal 1',
      traduccionBasica: 'Traducción de letras: básica',
      traduccionAmplia: 'Traducción de letras: más idiomas',
      traduccionMadlad: 'Traducción de letras: MADLAD-400',
      significado: 'Letras: búsqueda por significado',
      notas: 'Modo músico: lectura de notas',
      voces: 'Quién canta: distinguir las voces'
    },
    descripciones: {
      karaoke:
        'Separa la voz de cualquier canción para cantarla, y prepara los instrumentales para el teléfono y el DJ.',
      analisis:
        'Reconoce el ánimo, la bailabilidad y el estilo de cada canción para las listas inteligentes y el DJ.',
      textoDj: 'Entiende lo que le pides al DJ con tus propias palabras.',
      aceleracion:
        'Hace el karaoke y el análisis varias veces más rápidos con la tarjeta gráfica NVIDIA. Se aplica al volver a abrir NB Sound.',
      whisperTiny:
        'Sincroniza y escribe letras palabra por palabra en este equipo. El más rápido y el menos preciso: para equipos modestos.',
      whisperBase:
        'Sincroniza y escribe letras palabra por palabra. Rápido, con algo más de precisión.',
      whisperSmall:
        'Sincroniza y escribe letras palabra por palabra. El equilibrio recomendado entre precisión y tiempo.',
      whisperMedium:
        'Sincroniza y escribe letras palabra por palabra con mucha precisión. Lento y pesado: para equipos potentes.',
      whisperLargeV3Turbo:
        'Sincroniza y escribe letras palabra por palabra con la mayor precisión. Ocupa unos 3 GB y necesita mucha memoria: para equipos potentes.',
      vozEsEs1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEsEs2:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEsEs3:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEsMx1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEsMx2:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnUs1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnUs2:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnUs3:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnUs4:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnUs5:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnGb1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnGb2:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozEnGb3:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozPtBr1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozPtBr2:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozPtBr3:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      vozPtPt1:
        'Una voz local para el locutor de la radio. Se descarga una vez y habla sin conexión.',
      traduccionBasica:
        'Traduce las letras entre español, inglés, portugués y otras lenguas romances.',
      traduccionAmplia: 'Añade la traducción desde muchos más idiomas (alemán, ruso, japonés…).',
      traduccionMadlad: 'Un solo modelo grande para más de 400 idiomas. Más lento y pesado.',
      significado:
        'Encuentra canciones por lo que cuentan sus letras y las agrupa por temas, en más de 50 idiomas.',
      notas: 'Escribe la partitura y la tablatura de cada instrumento de tus canciones.',
      voces:
        'Distingue las voces de cada canción para saber quién canta cada parte, en los créditos y en Concierto.'
    },
    tamano: (megas: number) => `${megas} MB`,
    instalar: (megas: number) => `Instalar (${megas} MB)`,
    descargando: (porcentaje: number) => `Descargando ${porcentaje} %`,
    instalado: 'Instalado',
    actualizar: 'Actualizar',
    quitar: 'Quitar',
    noDisponible: 'No disponible en este equipo',
    ofertaNecesita: (megas: number) =>
      `Necesita un agregado de ${megas} MB. Se descarga una vez y puedes seguir escuchando mientras.`,
    ofertaSigue: 'puedes seguir escuchando',
    ofertaLista: 'Instalado. Pulsa el micrófono para preparar esta canción.',
    cerrar: 'Cerrar',
    recomendado: (gpu: string) => `Recomendado: tu equipo tiene ${gpu}.`,
    gpus: {
      cuda: 'una tarjeta NVIDIA'
    },
    sinConexion:
      'Activa los servicios en línea en «Privacidad y servicios en línea» para descargarlo.',
    errores: {
      NETWORK_FAILURE: 'La descarga se cortó. Al volver a pulsar Instalar sigue donde se quedó.',
      INTEGRITY_MISMATCH:
        'El archivo descargado no es el esperado y se ha descartado. Vuelve a intentarlo.',
      STORAGE_FAILURE: 'No hay espacio o no se pudo escribir en el disco.',
      NETWORK_DISABLED:
        'Activa los servicios en línea en «Privacidad y servicios en línea» para descargarlo.'
    } as Record<string, string>,
    error: 'No se pudo instalar. Vuelve a intentarlo.'
  },
  actualizacion: {
    buscar: 'Buscar actualizaciones',
    buscando: 'Buscando',
    alDia: 'Tienes la versión más reciente.',
    disponible: (v: string) => `NB Sound ${v} está disponible.`,
    instalar: 'Instalar y reiniciar',
    instalando: 'Instalando. NB Sound se cerrará y se abrirá solo; puede tardar unos minutos.',
    descargando: (n: number) => `Descargando: ${n} %. NB Sound se reiniciará solo.`,
    sinConexion:
      'Activa los servicios en línea en «Privacidad y servicios en línea» para buscar actualizaciones.',
    noDisponible:
      'Esta instalación se actualiza con el gestor de paquetes del sistema o descargando la nueva versión.',
    firma: 'La descarga no lleva la firma de NB Sound, así que no se ha instalado.',
    administrada: 'Esta instalación se actualiza desde NB Hub.',
    error: 'No se pudo conectar. Vuelve a intentarlo más tarde.'
  },
  copia: {
    titulo: 'Copia de seguridad',
    ayuda:
      'Guarda tu biblioteca, playlists, historial, portadas y tu foto en un solo archivo. No incluye la música ni tus claves.',
    crear: 'Crear una copia ahora',
    creando: 'Creando la copia',
    creada: (megas: string, portadas: number) =>
      `Copia guardada: ${megas} MB, con ${portadas === 1 ? '1 portada' : `${portadas} portadas`}.`,
    restaurar: 'Restaurar una copia',
    confirmarTitulo: '¿Restaurar una copia?',
    confirmarTexto:
      'Tu biblioteca actual se sustituirá por la de la copia al reiniciar NB Sound. La de ahora se aparta, por si hay que volver atrás. Tu música no se toca.',
    elegirCopia: 'Elegir la copia',
    cancelar: 'Cancelar',
    pendiente: 'La copia está lista. Se aplicará al reiniciar NB Sound.',
    reiniciar: 'Reiniciar ahora',
    errorFormato: 'Este archivo no es una copia de esta versión de NB Sound.',
    errorNueva:
      'La copia es de una versión más nueva de NB Sound. Actualiza la aplicación para restaurarla.',
    errorDanada: 'La copia está dañada o incompleta.',
    error: 'No se pudo completar. Vuelve a intentarlo.',
    automaticas: 'Copias automáticas',
    conflicto:
      'La frecuencia cambió desde otro control. Se muestra el valor guardado; vuelve a elegir si quieres cambiarlo.',
    frecuencias: { 0: 'Nunca', 1: 'Cada día', 7: 'Cada semana', 30: 'Cada mes' } as Record<
      number,
      string
    >,
    carpeta: 'Carpeta de las copias',
    sinCarpeta: 'Elige una carpeta para que se hagan.',
    elegirCarpeta: 'Elegir carpeta',
    ultima: (fecha: string) => `Última copia: ${fecha}`,
    ninguna: 'Todavía no se ha hecho ninguna copia.'
  },
  edicion: {
    tituloPista: 'Editar datos de la canción',
    tituloAlbum: 'Editar datos del álbum',
    ayuda:
      'Se guardan en tu biblioteca y, si se puede, en el archivo. Las playlists y el teléfono la siguen reconociendo.',
    titulo: 'Título',
    artista: 'Artista',
    album: 'Álbum',
    albumAyuda: 'Vacío si no es de ningún álbum.',
    numero: 'Número de pista',
    anio: 'Año',
    genero: 'Género',
    guardar: 'Guardar',
    cancelar: 'Cancelar',
    invalido:
      'Revisa los datos: el título y el artista no pueden quedar vacíos, el número de pista va de 1 a 999 y el año de 1000 a 9999.',
    sinArchivo: 'No se encuentra el archivo de esta canción.',
    fallo: 'No se pudo guardar. Vuelve a intentarlo.'
  },
  privacidad: {
    privacidadAyuda:
      'NB Sound funciona sin conexión. Cada servicio solo se usa si lo activas, y solo recibe lo que se indica.',
    conexion: 'Usar servicios en línea',
    conexionAyuda: 'Apagado, nada sale de este equipo, sea cual sea el ajuste de cada servicio.',
    servicios: {
      acoustId: {
        nombre: 'Reconocimiento por huella acústica',
        envia: 'La huella acústica de cada canción y su duración, para reconocerla. Nunca el audio.'
      },
      musicBrainz: {
        nombre: 'Catálogo musical abierto',
        envia:
          'Título, artista y álbum, o el identificador que dio el reconocimiento acústico, para completar los datos.'
      },
      coverArtArchive: {
        nombre: 'Archivo abierto de portadas',
        envia: 'El identificador del álbum en el catálogo musical, para descargar su portada.'
      },
      itunes: {
        nombre: 'Tienda de música en línea',
        envia: 'Título y artista, para confirmar la canción y buscar portadas.'
      },
      lrclib: {
        nombre: 'Letras sincronizadas en línea',
        envia: 'Título, artista, álbum y duración, para buscar la letra sincronizada.'
      },
      lyricsOvh: {
        nombre: 'Letras en línea (alternativa)',
        envia:
          'Título y artista, para buscar la letra si el servicio de letras sincronizadas no la tiene.'
      },
      wikipedia: {
        nombre: 'Enciclopedia libre',
        envia: 'El nombre del artista, para buscar su foto.'
      },
      theAudioDb: {
        nombre: 'Base de datos musical comunitaria',
        envia: 'El nombre del artista y del álbum, para buscar portadas e imágenes de artista.'
      },
      radioBrowser: {
        nombre: 'Directorio abierto de emisoras',
        envia:
          'Lo que buscas en Radio en vivo (texto, país o estilo), para listar emisoras de AM, FM e internet.'
      },
      radioEnVivo: {
        nombre: 'Emisoras en vivo',
        envia:
          'La conexión a la emisora que eliges, para escucharla. Cada emisora es un servidor distinto y ve tu dirección IP.'
      },
      actualizaciones: {
        nombre: 'Actualizaciones de NB Sound',
        envia:
          'La versión instalada y el sistema, al servidor de versiones, solo cuando buscas una versión nueva desde Acerca de.'
      }
    },
    iaAyuda:
      'Opcional. Cuando dos versiones de una canción empatan, un modelo de lenguaje elige entre ellas con tu propia cuenta. Solo recibe los datos de la canción y de los candidatos, nunca el audio.',
    iaActiva: 'Desempatar con IA',
    iaSinConexion: 'Activa antes los servicios en línea en «Privacidad y servicios en línea».',
    proveedor: 'Proveedor',
    proveedores: { anthropic: 'Anthropic (Claude)', openai: 'OpenAI' },
    modelo: 'Modelo',
    modeloAyuda: 'Déjalo vacío para usar el de fábrica.',
    clave: 'Clave de API',
    claveGuardada: 'Guardada en el llavero del sistema.',
    claveNueva: 'Pega aquí tu clave',
    guardarClave: 'Guardar clave',
    olvidarClave: 'Olvidar clave',
    sinLlavero:
      'Este sistema no tiene llavero de contraseñas, así que no se puede guardar ninguna clave. NB Sound nunca la guarda en un archivo.',
    noGuardado: 'No se pudo guardar. Vuelve a intentarlo.',
    acoustId: {
      titulo: 'Cuenta de AcoustID',
      sinConectar:
        'Conéctala para reconocer canciones por su sonido. Es gratuita y se aprueba en acoustid.org.',
      conectada: 'Conectada. Las canciones sin datos se reconocen por su sonido.',
      rechazada: 'AcoustID ya no acepta esta conexión. Vuelve a conectarla.',
      apagado: 'Enciende este servicio para conectar tu cuenta.',
      conectar: 'Conectar',
      reconectar: 'Volver a conectar',
      desconectar: 'Desconectar',
      cancelar: 'Cancelar',
      esperando: (codigo: string) =>
        `Aprueba la conexión en tu navegador. Comprueba que el código sea ${codigo}.`,
      siNoAbre: 'Si no se abrió, entra en:',
      noSalio: {
        rechazado: 'No se aprobó la conexión.',
        caducado: 'El código caducó. Vuelve a intentarlo.',
        error: 'No se pudo hablar con AcoustID. Inténtalo de nuevo.'
      }
    }
  },
  inteligentes: {
    nueva: 'Nueva inteligente',
    editar: 'Editar regla',
    crearParaMi: 'Crear para mí',
    // Cuenta las que se crearon o cambiaron: con cero decía "0 listas hechas",
    // que parecía un fallo cuando solo significaba que ya estaban al día.
    creadasParaTi: (n: number) =>
      n === 0
        ? 'Tus listas ya estaban al día con tu música'
        : n === 1
          ? '1 lista nueva o puesta al día con tu música'
          : `${n.toLocaleString('es')} listas nuevas o puestas al día con tu música`,
    creandoParaMi: 'Preparando listas',
    ayuda:
      'Se actualiza sola cada vez que importas música, marcas favoritas o escuchas canciones que cumplen estas condiciones.',
    animo: 'Ánimo',
    cualquierAnimo: 'Cualquiera',
    animos: {
      energetica: 'Enérgica',
      tranquila: 'Tranquila',
      bailable: 'Bailable',
      triste: 'Triste',
      nocturna: 'Nocturna',
      entrenamiento: 'Para entrenar',
      concentracion: 'Para concentrarse',
      fiesta: 'Para fiesta',
      feliz: 'Alegre',
      relajada: 'Relajada',
      intensa: 'Intensa'
    } as Record<string, string>,
    bpmMin: 'BPM mínimo',
    bpmMax: 'BPM máximo',
    energiaMin: 'Energía mínima (0 a 100 %)',
    energiaMax: 'Energía máxima (0 a 100 %)',
    instrumental: 'Instrumental de karaoke',
    instrumentalOpciones: {
      cualquiera: 'Cualquiera',
      con: 'Solo con instrumental listo',
      sin: 'Solo sin instrumental'
    },
    soloFavoritas: 'Solo canciones favoritas',
    reproduccionesMin: 'Mínimo de reproducciones',
    reproduccionesMax: 'Máximo de reproducciones',
    frecuencia: 'Última escucha',
    frecuenciaOpciones: {
      cualquiera: 'En cualquier momento',
      reciente: 'Escuchadas en los últimos días',
      olvidada: 'Sin escuchar desde hace días'
    },
    dias: 'Días',
    anioMin: 'Año desde',
    anioMax: 'Año hasta',
    genero: 'Género contiene',
    orden: 'Ordenar por',
    ordenes: {
      recientes: 'Añadidas más recientes',
      masEscuchadas: 'Más escuchadas',
      menosEscuchadas: 'Menos escuchadas',
      ultimaEscuchaAsc: 'Más tiempo sin sonar',
      bpmAsc: 'BPM de menor a mayor',
      bpmDesc: 'BPM de mayor a menor',
      energiaDesc: 'Mayor energía',
      tituloAsc: 'Título (A a Z)'
    },
    limite: 'Máximo de canciones',
    invalida: 'Revisa los rangos: el mínimo no puede superar al máximo.'
  },

  resumenEscucha: {
    titulo: 'Resumen local de escucha',
    sub: 'Tu actividad por mes, por año o en todo tu historial, sin salir del equipo.',
    todo: 'Todo el historial',
    exportar: 'Exportar tarjeta SVG',
    exportando: 'Exportando…',
    exportada: 'Tarjeta guardada.',
    radarTitulo: 'Radar de ánimos',
    radarSub: 'Promedio de las canciones escuchadas en el periodo.',
    ejes: {
      energia: 'Energía',
      bailable: 'Bailable',
      alegre: 'Alegre',
      calma: 'Calma',
      nocturna: 'Nocturna',
      melancolica: 'Melancólica'
    },
    diasSemana: ['Lun', 'Mar', 'Mié', 'Jue', 'Vie', 'Sáb', 'Dom'] as const,
    mesesTitulo: 'Mes a mes',
    mesesSub: 'Cuánta música escuchaste cada mes. Toca uno para verlo día a día.',
    celdaMes: (mes: string, escuchas: number) =>
      `${mes} · ${escuchas} ${escuchas === 1 ? 'escucha' : 'escuchas'}`,
    calendarioTitulo: 'Tu mes, día a día',
    calendarioSub: 'Cuánta música escuchaste cada día del mes.',
    celdaDia: (dia: number, escuchas: number) =>
      `Día ${dia} · ${escuchas} ${escuchas === 1 ? 'escucha' : 'escuchas'}`,
    reproduccionesPeriodo: (n: number) =>
      `${n.toLocaleString('es')} ${n === 1 ? 'reproducción' : 'reproducciones'}`,
    meses: {
      '01': 'Ene',
      '02': 'Feb',
      '03': 'Mar',
      '04': 'Abr',
      '05': 'May',
      '06': 'Jun',
      '07': 'Jul',
      '08': 'Ago',
      '09': 'Sep',
      '10': 'Oct',
      '11': 'Nov',
      '12': 'Dic'
    } as Record<string, string>
  },

  copiaDispositivo: {
    titulo: 'Copiar a una tarjeta o un USB',
    ayuda:
      'Exporta tu música con nombres válidos para FAT32/exFAT, portada incrustada y archivo de lista .m3u8.',
    origen: 'Qué copiar',
    origenes: {
      biblioteca: 'Toda la biblioteca',
      favoritas: 'Mis canciones favoritas',
      playlist: 'Una playlist'
    },
    playlist: 'Playlist a copiar',
    sinPlaylists: 'Aún no hay playlists creadas.',
    estructura: 'Estructura de carpetas',
    estructuras: {
      artistaAlbum: 'Artista / Álbum / 01 - Canción',
      artista: 'Artista / 01 - Canción',
      plana: 'Todo en una carpeta (Artista - Canción)'
    },
    incrustarPortada: 'Incrustar portada y etiquetas en las copias',
    convertirWav: 'Convertir a WAV PCM (16 bits, 44,1 kHz) para máxima compatibilidad',
    botonCopiar: 'Elegir carpeta y copiar',
    copiando: 'Copiando al dispositivo…',
    resumen: (copiadas: number, omitidas: number, mb: string, m3u: string | null) =>
      `${copiadas.toLocaleString('es')} ${copiadas === 1 ? 'pista copiada' : 'pistas copiadas'}${omitidas > 0 ? `, ${omitidas.toLocaleString('es')} ya existentes` : ''} (${mb} MB)${m3u ? ` · ${m3u}` : ''}.`,
    error: 'No se pudo completar la copia al dispositivo.'
  },

  modoFiesta: {
    titulo: 'Modo fiesta',
    ayuda:
      'Tus invitados escanean un código y sugieren canciones desde su navegador, sin instalar nada.',
    interruptor: 'Activar el modo fiesta',
    interruptorAyuda:
      'Solo funciona mientras está encendido. Al apagarlo se cierra el puerto y se borran las sesiones.',
    qrEtiqueta: 'Código QR para unirse al Modo fiesta',
    urlEtiqueta: 'Enlace para invitados en la misma red:',
    copiarEnlace: 'Copiar enlace',
    enlaceCopiado: 'Enlace copiado',
    regenerarQr: 'Rotar QR',
    automatico: 'Encolar sugerencias automáticamente',
    automaticoAyuda:
      'Si está apagado, tú apruebas o descartas cada sugerencia antes de que pase a la cola.',
    sugerenciasTitulo: 'Sugerencias de los invitados',
    sinSugerencias: 'Todavía no han enviado sugerencias.',
    porInvitado: (alias: string) => `Sugerida por ${alias}`,
    enCola: 'En la cola',
    aceptar: 'Aceptar',
    descartar: 'Descartar',
    bloquear: 'Bloquear invitado',
    bloqueados: (n: number) =>
      `${n} ${n === 1 ? 'invitado bloqueado' : 'invitados bloqueados'} en esta sesión`
  },

  duplicados: {
    titulo: 'Canciones duplicadas',
    descripcion:
      'Copias que NB Sound apartó porque ya tenías la canción. No se ven ni van al móvil, y su archivo sigue en su sitio.',
    sinDuplicados: 'No hay copias apartadas.',
    encontrados: (n: number, megas: number) =>
      n === 1
        ? `1 copia apartada (${megas.toLocaleString('es')} MB)`
        : `${n.toLocaleString('es')} copias apartadas (${megas.toLocaleString('es')} MB)`,
    limpiar: 'Limpiar duplicados',
    buscar: 'Buscar duplicados',
    buscando: 'Buscando copias…',
    apartadas: (n: number) =>
      n === 0
        ? 'No hay copias nuevas en tu biblioteca.'
        : n === 1
          ? '1 copia apartada: ya no se ve en tu biblioteca.'
          : `${n.toLocaleString('es')} copias apartadas: ya no se ven en tu biblioteca.`,
    confirmarTitulo: '¿Limpiar canciones duplicadas?',
    confirmarPregunta: (n: number) =>
      n === 1
        ? 'Se quitará 1 copia de la biblioteca. La canción original no se toca.'
        : `Se quitarán ${n.toLocaleString('es')} copias de la biblioteca. La canción original no se toca.`,
    borrarArchivos: 'Mover también sus archivos a la papelera',
    purgarBtn: 'Limpiar',
    cancelar: 'Cancelar',
    purgadas: (n: number) =>
      n === 1
        ? '1 copia quitada de la biblioteca'
        : `${n.toLocaleString('es')} copias quitadas de la biblioteca`,
    error: 'No se pudieron limpiar las copias.'
  },

  buscar: {
    bienvenida: {
      titulo: 'Pídeselo a tu biblioteca',
      descripcion:
        'Escribe un título, un artista, una frase de la letra o lo que te apetece escuchar. Prueba con una de estas:'
    },
    // Cada idea la entiende el descubrimiento: lo comprueba
    // `descubrir::tests::las_ideas_de_buscar_las_entiende_el_descubrimiento`.
    ideas: [
      'Canciones alegres para empezar el día',
      'Algo tranquilo para cocinar',
      'Música para concentrarme',
      'Temas enérgicos para el gym',
      'Algo triste para una noche de lluvia',
      'Música para fiesta',
      'Canciones suaves para leer',
      'Para manejar de noche',
      'Algo chill para relajarme',
      'Temas intensos y potentes',
      'Bailables para limpiar la casa',
      'Canciones lentas y románticas',
      'Música oscura y nocturna',
      'Rápidas para correr',
      'Nostalgia para la tarde',
      'Para estudiar sin distracciones'
    ]
  },
  karaokeConsola: {
    noPreparado: 'Preparar el karaoke de esta canción',
    titulo: 'Karaoke',
    subtitulo:
      'Canta cualquier canción de tu biblioteca. La voz se separa en este equipo, sin internet.',
    abrir: 'Abrir la consola de karaoke',
    motorNoInstalado: 'Falta el agregado de karaoke',
    motorExplicacion:
      'Es lo que quita la voz de las canciones. Se descarga una vez y funciona sin conexión.',
    instalar: 'Instalar el agregado',
    ahora: 'Ahora suena',
    nadaSonando: 'Pon una canción para cantarla.',
    lista: 'Lista para cantar',
    noLista: 'Sin preparar',
    preparandoEsta: (pct: number) => `Preparándose · ${pct} %`,
    cantar: 'Cantar ahora',
    dejarDeCantar: 'Volver a la original',
    prepararPistaActual: 'Preparar esta canción',
    enPreparacion: 'En preparación',
    enEspera: 'En espera',
    fallidas: (n: number) =>
      n === 1 ? '1 canción no se pudo preparar.' : `${n} canciones no se pudieron preparar.`,
    yMas: (n: number) => (n === 1 ? 'Y 1 más después.' : `Y ${n} más después.`),
    siguePorSuCuenta:
      'Se preparan una detrás de otra mientras escuchas. Si cierras NB Sound, sigue donde lo dejó al volver a abrirlo.',
    sinPendientes: 'Nada en preparación. Puedes seguir escuchando mientras se preparan.',
    repertorio: 'Tu repertorio',
    listas: (n: number) =>
      n === 1
        ? '1 canción lista para cantar'
        : `${n.toLocaleString('es')} canciones listas para cantar`,
    verListas: 'Verlas en la biblioteca',
    prepararFavoritas: 'Preparar mis favoritas',
    prepararPlaylist: 'Preparar una playlist',
    elegirPlaylist: 'Playlist que preparar',
    prepararBiblioteca: 'Preparar toda la biblioteca',
    confirmarBiblioteca:
      'Preparar el karaoke de toda la biblioteca puede llevar horas o días y ocupar bastante espacio en disco. Sigue en segundo plano y se puede pausar o cancelar. ¿Empezar?',
    bibliotecaEnCola: (n: number) =>
      n === 0
        ? 'Toda la biblioteca ya está lista o en camino.'
        : `${n === 1 ? '1 canción' : `${n.toLocaleString('es')} canciones`} en preparación. Puedes seguir escuchando.`,
    pausar: 'Pausar',
    reanudar: 'Reanudar',
    pausada: 'En pausa. Lo pendiente sigue en la cola.',
    cancelarTodo: 'Cancelar la preparación',
    reintentar: 'Volver a intentarlo',
    playlistEnCola: (n: number) =>
      n === 0
        ? 'Esa playlist ya está lista o en camino.'
        : `${n === 1 ? '1 canción' : `${n} canciones`} en preparación. Puedes seguir escuchando.`
  },
  letrasConsola: {
    titulo: 'Letras',
    subtitulo:
      'Sincroniza las letras palabra por palabra, o escríbelas desde la canción si no hay. Todo se hace en este equipo, con la canción original.',
    abrir: 'Abrir la consola de letras',
    sinModelo: 'Falta un modelo de letras',
    sinModeloExplicacion:
      'Es lo que escucha la canción para situar cada palabra. Se descarga una vez y funciona sin conexión.',
    instalarModelo: 'Elegir un modelo',
    modelo: 'Modelo activo',
    modelos: {
      tiny: 'Tiny: el más rápido',
      base: 'Base: rápido',
      small: 'Small: equilibrado',
      medium: 'Medium: muy preciso',
      largeV3Turbo: 'Large v3 Turbo: el más preciso'
    },
    cambiarModeloNota: 'Cambiar de modelo no rehace lo ya preparado. Para eso, "Rehacer".',
    ahora: 'Ahora suena',
    nadaSonando: 'Pon una canción para preparar su letra.',
    estados: {
      palabra: 'Sincronizada por palabra',
      linea: 'Sincronizada por línea',
      sinPreparar: 'Sin preparar',
      instrumental: 'Instrumental: sin letra',
      corregida: 'Corregida por ti'
    },
    origen: {
      proveedor: 'Letra de un servicio de letras',
      transcripcion: 'Letra escrita desde la canción',
      usuario: 'Letra escrita por ti'
    },
    preparandoEsta: (pct: number) => `Preparándose · ${pct} %`,
    preparar: 'Preparar esta letra',
    rehacer: 'Rehacer con el modelo activo',
    refinar: 'Afinar los tiempos por palabra',
    corregir: 'Corregir la letra',
    corregirAyuda:
      'Una línea por renglón, en el mismo orden. Cada línea conserva su momento; las palabras que cambies pierden su tiempo propio.',
    guardarCorreccion: 'Guardar la corrección',
    cancelarCorreccion: 'Cancelar',
    corregidaGuardada: 'Corrección guardada. Ninguna preparación automática la sustituye.',
    borrar: 'Borrar lo preparado',
    borrada: 'Se borró lo preparado. La letra original sigue.',
    pegar: 'Pegar la letra',
    pegarAyuda:
      'Pega la letra buscada en otro sitio, en texto plano o en LRC. Se guarda tal cual y el modelo activo sitúa cada palabra en el audio sin cambiar tu texto.',
    formato: 'Formato',
    formatoPlana: 'Texto plano',
    formatoLrc: 'LRC',
    guardarPegada: 'Guardar y sincronizar',
    pegadaGuardada: 'Letra guardada. Se está sincronizando palabra por palabra.',
    pegadaLrcInvalida: 'No se encontró ninguna línea con tiempo [mm:ss]. Prueba como texto plano.',
    confirmarRehacerTuyo:
      'Esta letra es tuya. Rehacerla vuelve a situar tus palabras en el audio y conserva tu texto; los tiempos que ajustaste se recalculan. ¿Seguir?',
    confirmarRehacerCorregida:
      'Corregiste esta letra. Rehacerla sustituye tu corrección por lo que prepare el modelo. ¿Seguir?',
    enPreparacion: 'En preparación',
    enEspera: 'En espera',
    operaciones: {
      auto: 'Preparar',
      generar: 'Escribir',
      sincronizar: 'Sincronizar',
      refinar: 'Afinar',
      regenerar: 'Rehacer'
    },
    yMas: (n: number) => (n === 1 ? 'Y 1 más después.' : `Y ${n} más después.`),
    siguePorSuCuenta:
      'Se preparan de una en una con prioridad baja. Si cierras NB Sound, sigue donde lo dejó al volver.',
    sinPendientes: 'Nada en preparación.',
    pausar: 'Pausar',
    reanudar: 'Reanudar',
    pausada: 'En pausa. Lo pendiente sigue en la cola.',
    nombresModelo: {
      tiny: 'Tiny',
      base: 'Base',
      small: 'Small',
      medium: 'Medium',
      largeV3Turbo: 'Large v3 Turbo'
    },
    hechaCon: (modelo: string) => `Hecha con ${modelo}`,
    porModelo: 'Por modelo',
    deModelo: (modelo: string, n: number) =>
      `${modelo}: ${n === 1 ? '1 letra' : `${n.toLocaleString('es')} letras`}`,
    rehacerModelo: 'Rehacer las de este modelo',
    elegirModeloRehacer: 'Modelo cuyas letras rehacer',
    confirmarRehacerModelo: (modelo: string, n: number, activo: string) =>
      `Se rehacen con ${activo} ${n === 1 ? 'la letra hecha' : `las ${n.toLocaleString('es')} letras hechas`} con ${modelo}, también las sincronizadas por palabra. Las que corregiste no se tocan. ¿Seguir?`,
    cancelarTodo: 'Vaciar la cola',
    cancelar: 'Quitar de la cola',
    fallidas: (n: number) =>
      n === 1 ? '1 canción no se pudo preparar.' : `${n} canciones no se pudieron preparar.`,
    reintentar: 'Volver a intentarlo',
    preparadas: 'Preparadas',
    listas: (n: number) =>
      n === 1 ? '1 letra preparada' : `${n.toLocaleString('es')} letras preparadas`,
    instrumentales: (n: number) =>
      n === 1 ? '1 instrumental' : `${n.toLocaleString('es')} instrumentales`,
    prepararFavoritas: 'Preparar mis favoritas',
    prepararPlaylist: 'Preparar una playlist',
    elegirPlaylist: 'Playlist que preparar',
    prepararBiblioteca: 'Preparar toda la biblioteca',
    confirmarBiblioteca:
      'Preparar toda la biblioteca puede llevar horas o días según el modelo. Sigue en segundo plano y se puede pausar. ¿Empezar?',
    enCola: (n: number) =>
      n === 0
        ? 'Ya estaban preparadas o en camino.'
        : `${n === 1 ? '1 canción' : `${n.toLocaleString('es')} canciones`} en preparación.`,
    error: 'No se pudo completar. Vuelve a intentarlo.'
  },
  modoSeguroAjustes: {
    titulo: 'Modo seguro',
    ayuda:
      'Tapa las palabras que elijas mientras suenan, con la letra sincronizada de cada canción. Se decide en este equipo con reglas fijas: nada se envía a ningún sitio.',
    categoriasTitulo: 'Qué tapar',
    categorias: {
      groserias: 'Groserías',
      insultos: 'Insultos',
      sexual: 'Contenido sexual',
      drogas: 'Drogas',
      violencia: 'Violencia',
      religion: 'Expresiones religiosas',
      personalizada: 'Mis palabras'
    },
    ocultarEnLetras: 'Ocultar también en la letra',
    ocultarEnLetrasAyuda: 'Las palabras tapadas se ven como puntos en la vista de letras.',
    suaves: 'Incluir palabras suaves',
    suavesAyuda: 'Insultos y groserías leves, de las categorías elegidas.',
    formasAyuda: 'El singular y el plural de cada palabra se tapan igual.',
    regionesTitulo: 'Jerga regional',
    regionesAyuda:
      'Palabras que son ofensivas en un país y corrientes en otro. Activa las de donde viene tu música.',
    regionesTodas: 'Todas',
    regionesNinguna: 'Ninguna',
    regiones: {
      mexico: 'México',
      centroamerica: 'Centroamérica',
      caribe: 'Caribe (Puerto Rico, República Dominicana, Cuba)',
      colombia: 'Colombia',
      venezuela: 'Venezuela',
      peru: 'Perú',
      chile: 'Chile',
      rioplatense: 'Río de la Plata (Argentina, Uruguay)',
      espana: 'España',
      brasil: 'Brasil',
      portugal: 'Portugal',
      anglosajona: 'Inglés de Reino Unido y Estados Unidos'
    },
    propias: 'Mis palabras o expresiones',
    propiasAyuda: 'Una por línea. Un asterisco al final tapa también lo que empieza igual.',
    excepciones: 'Nunca tapar',
    excepcionesAyuda: 'Una por línea. Gana a las categorías y a tus palabras.',
    efecto: 'Cómo se tapa',
    efectos: {
      silencio: 'Silencio',
      atenuar: 'Bajar el volumen',
      pitido: 'Pitido'
    },
    atenuacion: 'Cuánto baja',
    atenuacionValor: (db: number) => `${db} dB`,
    usarInstrumental: 'Si hay instrumental preparado, sonarlo en lugar de tapar',
    usarInstrumentalAyuda:
      'Durante la palabra tapada suena la música sin voz, en lugar de un hueco.',
    estricto: 'Con el karaoke, tapar también el instrumental',
    estrictoAyuda: 'Por si al separar la voz quedan restos. Se recomienda dejarlo activado.',
    lineaCompleta: 'Si una palabra no tiene tiempo propio, tapar su línea entera',
    sinPreparar: 'Canciones sin letra preparada',
    sinPrepararOpciones: {
      omitir: 'Saltarlas',
      originalConAviso: 'Sonarlas sin filtrar, avisando',
      pausarYPreparar: 'Pausar y preparar su letra'
    },
    sinPrepararAyuda: 'Saltarlas es lo más seguro: nada suena sin filtrar sin que lo sepas.',
    recordar: 'Recordar "en todas las canciones" al volver a abrir NB Sound',
    limite:
      'El filtrado depende de la letra y de sus tiempos: si una palabra no está en la letra o no se pudo situar, suena. La cobertura de cada canción se ve en el escudo de la barra.',
    guardado: 'Guardado'
  },
  karaokeAjustes: {
    titulo: 'Karaoke',
    ayuda: 'Cómo se comporta el karaoke cuando lo dejas activado para todas las canciones.',
    sinInstrumental: 'Canciones sin instrumental preparado',
    sinInstrumentalOpciones: {
      original: 'Sonarlas con la voz original',
      omitir: 'Saltarlas',
      pausarYPreparar: 'Pausar y preparar su instrumental'
    },
    transicion: 'Paso entre original e instrumental',
    transicionValor: (ms: number) => `${ms} ms`,
    recordar: 'Recordar "en todas las canciones" al volver a abrir NB Sound',
    guardado: 'Guardado'
  },
  almacenamiento: {
    titulo: 'Almacenamiento',
    subtitulo:
      'Lo que NB Sound guarda en este equipo. Lo que se puede rehacer tiene su propio límite: llenar una categoría nunca borra otra.',
    categorias: {
      portadas: 'Carátulas y fotos de artistas',
      miniaturas: 'Miniaturas de carátulas',
      separaciones: 'Separaciones de voz e instrumentos',
      karaoke: 'Instrumentales del karaoke',
      mashups: 'Mashups creados',
      estudio: 'Versiones de Estudio',
      musico: 'Acordes y partituras',
      concierto: 'Conciertos preparados',
      base_de_datos: 'Biblioteca, historial y ajustes'
    },
    ayudas: {
      portadas:
        'Las originales. No se borran: algunas vinieron de servicios que quizá ya no las den.',
      miniaturas: 'Se rehacen solas al ver cada carátula.',
      separaciones:
        'La voz, la batería, el bajo y el resto de cada canción, para el karaoke y los mashups. Con cada canción separada, el siguiente mashup o karaoke con ella tarda segundos.',
      karaoke: 'Lo que suena al cantar y lo que descarga el teléfono.',
      mashups: 'Los que has creado. Solo se borran si tú los borras.',
      estudio: 'Las que has creado en Estudio. Solo se borran si tú las borras.',
      musico: 'Las del Modo músico. Se rehacen al abrir la canción; tus correcciones no se borran.',
      concierto:
        'El guion de cada canción para el concierto virtual. Se rehace solo al volver a tocarla.',
      base_de_datos:
        'Tu biblioteca, playlists, historial y ajustes, con los respaldos de cada actualización.'
    },
    usado: 'Ocupa',
    todaLaBiblioteca: (s: string) => `Con toda tu biblioteca: unos ${s}`,
    limite: 'Límite',
    liberar: 'Liberar',
    liberado: (s: string) => `Liberados ${s}.`,
    confirmarLiberar: (cat: string, s: string) => `¿Vaciar ${cat}? Se liberan ${s}.`,
    rehacer: (t: string) => `Rehacerlo llevaría unas ${t} de trabajo del equipo.`,
    rehacerSolo: 'Se rehacen solas al usarlas.',
    total: (s: string) => `NB Sound ocupa ${s} en total`,
    libre: (s: string) => `${s} libres en el disco`,
    noCabe: (s: string) =>
      `Con estos límites NB Sound podría llegar a ocupar ${s} más de lo que queda libre en el disco. Baja algún límite o libera espacio.`,
    cancelar: 'Cancelar'
  }
};

export type TextosAparte = typeof esAparte;
