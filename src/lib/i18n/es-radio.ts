/**
 * Textos de la radio (ADR-021), del locutor (ADR-022)
 * y de los extras de karaoke y de la fiesta de la versión 1.1. Van aparte del
 * arranque: solo los importan vistas que se cargan a demanda.
 */

export const esRadio = {
  titulo: 'Radio',
  subtitulo:
    'Tus emisoras, hechas con tu música, y la radio del mundo en vivo. Todo suena en tu equipo.',
  pestanas: {
    emisoras: 'Tus emisoras',
    vivo: 'En vivo',
    alAire: 'Al aire'
  },
  emisoras: {
    vacio: 'Aún no hay emisoras. NB Sound puede agruparlas con tu biblioteca.',
    generar: 'Crear mis emisoras',
    regenerar: 'Volver a agrupar',
    generando: 'Agrupando tu música…',
    sintonizar: 'Sintonizar',
    sintonizada: 'Sintonizada',
    salir: 'Dejar la radio',
    ajustes: 'Ajustes de la emisora',
    borrar: 'Borrar la emisora',
    confirmarBorrar: (nombre: string) =>
      `¿Borrar ${nombre}? Tus canciones no se tocan; solo desaparece la emisora.`,
    canciones: (n: number) => (n === 1 ? '1 canción' : `${n.toLocaleString('es')} canciones`),
    dial: (mhz: string) => `${mhz} FM`,
    automatica: 'Automática',
    tuya: 'Tuya',
    barra: 'Dial de emisoras',
    anterior: 'Emisora anterior',
    siguiente: 'Emisora siguiente',
    error: 'No se pudo sintonizar la emisora.',
    vistas: 'Cómo ver tus emisoras',
    vistaLista: 'Lista',
    vistaSintonizador: 'Sintonizador',
    megahercios: 'MHz',
    senal: 'Señal',
    ayudaSintonizador: 'Gira la perilla para afinar · Re Pág y Av Pág saltan de emisora',
    parar: 'Parar',
    continuar: 'Continuar',
    estatica: 'Sonido de estática',
    si: 'Sí',
    no: 'No',
    sintonizador: 'Sintonizador',
    sinSenal: 'Sin señal',
    girar: 'Gira la perilla para encontrar tus emisoras',
    sonando: (titulo: string) => `Sonando: ${titulo}`,
    frecuencia: (mhz: string, nombre: string | null) =>
      nombre ? `${mhz} FM, ${nombre}` : `${mhz} FM, sin señal`
  },
  personalidades: {
    cercana: 'Cercana',
    energica: 'Enérgica',
    nocturna: 'Nocturna',
    divertida: 'Divertida',
    elegante: 'Elegante'
  },
  frecuencias: {
    apagado: 'Sin locutor',
    poca: 'Poca',
    normal: 'Normal',
    mucha: 'Mucha'
  },
  colores: {
    ninguno: 'Sin color',
    calida: 'Cálida',
    broadcast: 'Emisora',
    vinilo: 'Vinilo'
  },
  ajustesEmisora: {
    hablarEncimaOpciones: {
      si: 'Sobre la música si hace falta',
      no: 'Solo en las intros'
    },
    vozN: (n: number) => `Voz del locutor ${n}`,
    vozAutomatica: 'Automática',
    vozPrincipal: (nombre: string) => `Voz principal (${nombre})`,
    perfilAyuda:
      'NB Sound eligió estos ajustes según la música de la emisora. Lo que cambies se respeta al reagrupar.',
    titulo: 'Ajustes de la emisora',
    nombre: 'Nombre',
    personalidad: 'Personalidad del locutor',
    locutores: 'Locutores',
    locutoresN: (n: number) => (n === 0 ? 'Ninguno' : n === 1 ? 'Uno' : `${n} en conversación`),
    frecuencia: 'Cuánto habla',
    hablarEncima: 'Puede hablar sobre la música',
    hablarEncimaAyuda:
      'Si no, solo habla en las intros instrumentales y, si no cabe, baja la música del todo.',
    color: 'Color acústico',
    colorAyuda: 'Un carácter de sonido para la emisora. «Sin color» deja el audio intacto.',
    voces: 'Voces',
    vocesAyuda: 'Sin elegir, habla la primera voz instalada del idioma de NB Sound.',
    guardar: 'Guardar',
    cancelar: 'Cancelar',
    error: 'No se pudieron guardar los ajustes.'
  },
  alAire: {
    titulo: 'Al aire',
    sinEmisora: 'Sintoniza una emisora para verla al aire.',
    ahora: 'Ahora suena',
    siguen: 'Después',
    sonaron: '¿Qué acaba de sonar?',
    locutor: 'El locutor dice',
    pantallaCompleta: 'Vista ambiente',
    salirPantallaCompleta: 'Salir de la vista ambiente',
    tituloVivo: 'Suena en la emisora',
    guardarTitulo: 'Guardar lo que suena',
    tituloGuardado: 'Guardado en tus títulos de radio.'
  },
  vivo: {
    sugerencias: 'Sugerencias para ahora',
    sugerenciasAyuda: 'Emisoras que suenan ahora mismo, elegidas por tu idioma y tu música.',
    buscando: 'Buscando emisoras…',
    sinSugerencias: 'No hay sugerencias ahora mismo. Prueba a buscar una emisora.',
    volverASugerencias: 'Volver a las sugerencias',
    guardadas: 'Tus guardadas',
    buscar: 'Busca una emisora, una ciudad o un estilo…',
    pais: 'País (p. ej. CO)',
    estilo: 'Estilo',
    bandas: { todas: 'Todas', am: 'AM', fm: 'FM' },
    favoritas: 'Favoritas',
    sinFavoritas: 'Marca emisoras como favoritas para tenerlas aquí.',
    resultados: 'Resultados',
    sinResultados: 'No se encontró ninguna emisora con esa búsqueda.',
    permiso:
      'La radio en vivo usa internet: un directorio abierto para buscar y la emisora que elijas para escucharla. Actívalo en «Privacidad y servicios en línea».',
    sintonizar: 'Escuchar',
    estados: {
      conectando: 'Conectando…',
      sonando: 'En vivo',
      reconectando: 'Reconectando…',
      caida: 'La emisora no responde'
    },
    favorita: 'Añadir a favoritas',
    quitarFavorita: 'Quitar de favoritas',
    kbps: (n: number) => `${n} kbps`,
    titulos: 'Títulos guardados',
    sinTitulos: 'Aún no has guardado nada de la radio.',
    error: 'No se pudo conectar con la emisora.',
    errorBusqueda: 'No se pudo buscar en el directorio de emisoras.'
  },
  locutores: {
    ayudaAjustes:
      'Hablan en la radio, leen las dedicatorias del Modo fiesta y presentan el DJ Privado. Se descargan una vez a la carpeta de modelos y hablan sin conexión; todas tienen una licencia que permite usarlas libremente.',
    autodescarga: 'Las voces de tu idioma se descargan solas.',
    permiso: 'Para descargar voces, los agregados necesitan usar internet.',
    delIdioma: 'Tu idioma',
    otros: 'Otros idiomas',
    principal: 'Voz principal',
    usarPrincipal: 'Usar como voz principal',
    principalAyuda:
      'La voz principal lee las dedicatorias y los avisos, y habla en las emisoras que no eligen otra.',
    generos: { mujer: 'Mujer', hombre: 'Hombre' },
    ficha: (genero: string, region: string) => `${genero} · ${region}`,
    hablando: 'Hablando…',
    titulo: 'Locutores',
    ayuda:
      'Las voces se descargan una vez a la carpeta de modelos y hablan sin conexión. Todas tienen una licencia que permite usarlas libremente.',
    idiomas: { es: 'Español', en: 'Inglés', pt: 'Portugués' },
    regiones: {
      ES: 'España',
      MX: 'México',
      US: 'Estados Unidos',
      GB: 'Reino Unido',
      BR: 'Brasil',
      PT: 'Portugal'
    },
    voz: (region: string, n: number) => `${region} · voz ${n}`,
    instalar: 'Descargar',
    instalada: 'Instalada',
    quitar: 'Quitar',
    probar: 'Escuchar',
    descargando: (pct: number) => `Descargando ${pct} %`,
    sinVoces: 'Sin voces instaladas, las emisoras suenan sin locutor.',
    error: 'No se pudo usar la voz.',
    enDj: 'Entrada y cierre del locutor en el DJ Privado',
    enDjAyuda: 'El locutor presenta la sesión al empezar y la despide al terminar.'
  },
  convertir: {
    accion: 'Convertir en emisora',
    faltan: (n: number) =>
      `Hacen falta al menos 20 canciones para una emisora (hay ${n.toLocaleString('es')}).`,
    hecha: (nombre: string) => `${nombre} ya está en el dial.`,
    error: 'No se pudo crear la emisora.'
  },
  sueno: {
    titulo: 'Temporizador de sueño',
    apagado: 'Desactivado',
    minutos: (n: number) => `En ${n} min`,
    finCancion: 'Al acabar esta canción',
    finPista: 'Al acabar esta pista (antes de la mezcla)',
    finMashup: 'Al acabar el mashup',
    finSesion: 'Al acabar la sesión',
    despedida: 'Al acabar la canción, con despedida del locutor',
    trasCoro: 'Al acabar el próximo estribillo',
    quedan: (texto: string) => `Se apaga en ${texto}`,
    apagando: 'Apagando…',
    cancelar: 'Cancelar el temporizador'
  },
  karaoke: {
    tono: 'Tono',
    tonoValor: (n: number) => (n > 0 ? `+${n}` : `${n}`),
    tonoOriginal: 'Original',
    subir: 'Subir medio tono',
    bajar: 'Bajar medio tono',
    bucle: 'Practicar una parte',
    quitarBucle: 'Quitar el bucle',
    enBucle: 'En bucle',
    sinSecciones:
      'Esta canción aún no tiene su estructura analizada. Se analiza al prepararla para el DJ.',
    secciones: {
      intro: 'Intro',
      verso: 'Estrofa',
      coro: 'Estribillo',
      puente: 'Puente',
      final: 'Final'
    }
  },
  fiesta: {
    turnos: 'Turnos de karaoke',
    sinTurnos: 'Nadie se ha apuntado a cantar todavía.',
    siguienteTurno: 'Siguiente turno',
    quitarTurno: 'Quitar el turno',
    cantando: 'Cantando',
    espera: 'En espera',
    hecho: 'Ya cantó',
    duo: 'Dúo',
    reacciones: 'Reacciones a lo que suena',
    aplausometro: 'Aplausómetro',
    batalla: (a: number, b: number) => `Batalla de coros: ${a} contra ${b}`,
    marcador: 'Marcador de A ciegas',
    sinMarcador: 'Nadie ha puntuado todavía.',
    puntos: (n: number) => (n === 1 ? '1 punto' : `${n} puntos`),
    dedicatorias: (n: number) =>
      n === 1 ? '1 dedicatoria esperando su canción' : `${n} dedicatorias esperando su canción`,
    tiposReaccion: { aplauso: 'Aplausos', fuego: 'Fuego', corazon: 'Corazones', risa: 'Risas' },
    karaoke: 'Karaoke',
    karaokeAyuda:
      'Tus invitados se apuntan desde la pestaña Karaoke de su teléfono. Cuando quieras, da paso al turno: suena la canción con la letra en pantalla y en su teléfono.',
    darPaso: (alias: string) => `Que cante ${alias}`,
    terminarTurno: 'Terminar el turno',
    cantandoAhora: (alias: string, titulo: string) => `Canta ${alias}: ${titulo}`,
    proximos: 'Próximos turnos',
    aCiegasAyuda:
      'Empieza una partida en A ciegas y tus invitados jugarán desde su teléfono. Tus aciertos suman con tu nombre.',
    abrirACiegas: 'Abrir A ciegas'
  },
  dj: {
    titulo: 'Habla con tu biblioteca',
    ayuda:
      'Pregunta o pide en tus palabras. Lo que suena sirve de referencia («como esta», «del mismo año»). Todo se resuelve en tu equipo.',
    ejemplo: '¿Qué canciones de salsa tengo que casi nunca escucho?',
    preguntar: 'Preguntar',
    error: 'No se pudo responder.',
    entendido: (r: string) => `Entendido: ${r}`,
    decada: (d: number) => `los ${String(d).slice(2)}`,
    mismoArtista: 'del mismo artista',
    masMovido: 'más movido',
    masTranquilo: 'más tranquilo',
    pocoEscuchadas: 'lo que casi nunca escuchas',
    favoritas: 'favoritas',
    arcoSube: 'de menos a más',
    arcoBaja: 'de más a menos',
    minutos: (n: number) => `${n} min`,
    faltaReferencia: 'Para «como esta» tiene que estar sonando una canción.',
    nada: 'No hay canciones en tu biblioteca que cumplan eso.',
    encontradas: (n: number) => (n === 1 ? '1 canción encontrada.' : `${n} canciones encontradas.`),
    sonando: (n: number) => (n === 1 ? 'Suena 1 canción.' : `Suenan ${n} canciones.`),
    reproducirTodas: 'Reproducir todas',
    alDj: 'Eso se lo paso al DJ: lo tienes escrito arriba para pedir la sesión.',
    locutor: 'Locutor en el DJ Privado',
    locutorAyuda:
      'Una frase breve al empezar y al terminar cada sesión, con la voz que tengas instalada para la radio.'
  }
} as const;

export type TextosRadio = typeof esRadio;
