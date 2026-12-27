/**
 * Los textos de la vista de Letras: sus modos, el buscador de versos, la tarjeta
 * del verso, la traducción local y el temporizador de sueño. Solo los importan
 * vistas diferidas.
 */
export const esLetras = {
  controles: 'Herramientas de la letra',
  modo: 'Cómo ver la letra',
  modos: {
    actual: 'Clásica',
    enfasis: 'Énfasis',
    soloLinea: 'Solo la línea',
    progresivo: 'Karaoke progresivo',
    dobleLinea: 'Doble línea',
    escenario: 'Escenario',
    teleprompter: 'Teleprompter',
    bilingue: 'Bilingüe',
    pulso: 'Pulso',
    sinLetra: 'Sin letra'
  },
  cuenta: 'Prepárate',
  buscar: {
    campo: 'Buscar un verso',
    resultados: 'Versos que coinciden',
    sinCoincidencias: 'Ningún verso coincide.',
    irAlVerso: (tiempo: string) => `Ir a ${tiempo}`,
    sinTiempo: 'Sin momento en la canción',
    borrar: 'Borrar la búsqueda'
  },
  traduccion: {
    traduciendo: (pct: number) => `Traduciendo la letra en tu equipo… ${pct} %`,
    enCola: 'La traducción empieza enseguida.',
    transcribiendo: 'Sacando la letra del audio para poder traducirla…',
    sinMotor:
      'Para traducir la letra sin conexión hace falta el traductor. Se descarga una vez y funciona en tu equipo.',
    descargar: (mb: number) => `Descargar el traductor (${mb} MB)`,
    descargando: (pct: number) => `Descargando el traductor… ${pct} %`,
    sinLetra:
      'Esta canción no tiene letra con tiempos. Instala un modelo de letras en la consola de Letras para sacarla del audio.',
    mismoIdioma: 'La letra ya está en este idioma. Pasa por «Bilingüe», en el menú, para ver otro.',
    error: 'No se pudo traducir la letra.'
  },
  /** Los idiomas que se reconocen y a los que se traduce. */
  idiomas: {
    es: 'Español',
    en: 'Inglés',
    pt: 'Portugués',
    fr: 'Francés',
    it: 'Italiano',
    ca: 'Catalán',
    de: 'Alemán',
    nl: 'Neerlandés',
    ru: 'Ruso',
    ja: 'Japonés',
    ko: 'Coreano',
    zh: 'Chino'
  } as Readonly<Record<string, string>>,
  voces: {
    boton: 'Voces',
    poner: 'Pintar cada verso del color de quien lo canta',
    quitar: 'Quitar el color de cada voz',
    una: 'Según sus créditos, solo canta una persona',
    voz: (n: number) => `Voz ${n}`,
    sinSaber: 'Aún no se sabe quién canta cada verso.',
    averiguar: 'Averiguarlo',
    escuchando: (pct: number) => `Averiguando quién canta… ${pct} %`,
    enCola: 'En espera para averiguar quién canta.',
    falta: 'Instala lo que falta en la consola «¿Quién canta?», arriba.'
  },
  bilingue: {
    idiomas: 'Idiomas de esta letra',
    traducir: (l: string) => `Traducir al ${l.toLowerCase()}`
  },
  cola: {
    titulo: 'En marcha',
    enEspera: 'En espera',
    yMas: (n: number) => (n === 1 ? 'Y 1 más después.' : `Y ${n} más después.`),
    sigue: 'Van de una en una y sin estorbar. Si cierras NB Sound, sigue donde lo dejó al volver.',
    nada: 'Nada pendiente.',
    pausar: 'Pausar',
    reanudar: 'Reanudar',
    pausada: 'En pausa. Lo pendiente sigue en la cola.',
    quitar: 'Quitar de la cola',
    vaciar: 'Vaciar la cola',
    fallidas: (n: number) => (n === 1 ? '1 canción falló.' : `${n} canciones fallaron.`),
    reintentar: 'Volver a intentarlo',
    conKaraoke: (n: number) => `Las que ya tienen karaoke (${n})`,
    favoritas: 'Mis favoritas',
    playlist: 'Una playlist',
    biblioteca: 'Toda la biblioteca'
  },
  traducir: {
    titulo: 'Traducir',
    ayuda:
      'El idioma de la letra se reconoce solo, verso a verso. Cada canción guarda todas las traducciones que le hagas.',
    con: 'Traductor',
    a: 'Traducir a',
    sinInstalar: (nombre: string) => `${nombre} · instalar`,
    instalando: (pct: number) => `Instalando el traductor… ${pct} %`,
    sinTraductor:
      'Elige un traductor para instalarlo. Se descarga una vez y funciona sin conexión.',
    viene: (l: string) => `Letra en: ${l}`,
    sinReconocer: 'No se reconoce el idioma de esta letra.',
    sinLetra: 'Esta canción aún no tiene letra con tiempos.',
    estaEn: 'Traducida a',
    ninguna: 'Aún sin traducir.',
    esta: 'Traducir esta canción',
    yaEn: (l: string) => `La letra ya está en ${l.toLowerCase()}`,
    traduciendo: (l: string, pct: number) => `Traduciendo al ${l.toLowerCase()}… ${pct} %`,
    lote: 'Traducir de una vez',
    confirmarBiblioteca: (l: string) =>
      `Se traducirá al ${l.toLowerCase()} cada canción con letra. Puede llevar horas; sigue en segundo plano y se puede pausar. ¿Empezar?`,
    entraron: (n: number) =>
      n === 0
        ? 'Nada nuevo que traducir'
        : n === 1
          ? '1 canción en la cola'
          : `${n} canciones en la cola`,
    yaEstaban: (n: number) => (n === 1 ? '1 ya estaba traducida.' : `${n} ya estaban traducidas.`),
    faltaLetra: (n: number) =>
      n === 1 ? '1 no tiene letra: prepárala antes.' : `${n} no tienen letra: prepáralas antes.`,
    borrar: (l: string) => `Borrar la traducción al ${l.toLowerCase()}`,
    error: 'No se pudo completar.'
  },
  tarjeta: {
    abrir: 'Tarjeta del verso',
    cerrar: 'Cerrar la tarjeta',
    titulo: 'Tarjeta del verso',
    ayuda: 'Toca en la letra los versos que quieras en la tarjeta.',
    elegidos: (n: number) => (n === 1 ? '1 verso elegido' : `${n} versos elegidos`),
    ninguno: 'Ningún verso elegido todavía.',
    vistaPrevia: 'Vista previa de la tarjeta',
    fondo: 'Fondo',
    fondos: {
      portada: 'Portada del álbum',
      artista: 'Foto del artista',
      color: 'Color sólido'
    },
    color: 'Color del fondo',
    colores: {
      primario: 'Principal',
      secundario: 'Secundario',
      terciario: 'Terciario',
      oscuro: 'Oscuro',
      claro: 'Claro'
    },
    campos: 'Qué mostrar',
    camposNombres: {
      momento: 'Minuto y segundo',
      titulo: 'Título',
      artista: 'Artista',
      album: 'Álbum',
      anio: 'Año'
    },
    tamano: 'Tamaño',
    tamanos: {
      cuadrada: 'Cuadrada · 1080 × 1080',
      vertical: 'Vertical · 1080 × 1350',
      historia: 'Historia · 1080 × 1920'
    },
    guardar: 'Guardar en Descargas',
    guardada: (nombre: string) => `Tarjeta guardada en Descargas: ${nombre}`,
    error: 'No se pudo guardar la tarjeta.'
  },
  traductor: {
    titulo: 'Traducción de letras',
    ayuda:
      'La letra se traduce en tu equipo, verso a verso y desde el idioma de cada verso. Nada sale de tu equipo.',
    motor: 'Traductor en uso',
    destino: 'Idioma al que se traduce',
    destinoAyuda:
      'Es el que usa el modo Bilingüe si no eliges otro. En cada canción puedes tener varios.',
    auto: (l: string) => `El de la aplicación (${l})`,
    motores: {
      basico: 'Básico: español, inglés y portugués',
      amplio: 'Muchos idiomas (más ligero)',
      madlad: 'MADLAD-400: más de 400 idiomas (mejor calidad)'
    },
    descripciones: {
      basico:
        'Opus-MT. Traduce entre español, inglés, portugués, francés, italiano y catalán. Se descarga solo.',
      amplio:
        'Opus-MT multilingüe. Añade un centenar de idiomas de origen pasando por el inglés. Para equipos modestos.',
      madlad:
        'MADLAD-400 3B. Traduce directamente entre más de 400 idiomas con mejor calidad. Pide unos 4 GB de memoria y es más lento.'
    },
    instalar: (mb: number) => `Instalar (${mb} MB)`,
    descargando: (pct: number) => `Descargando… ${pct} %`,
    instalado: 'Instalado',
    necesitaBasico: 'Necesita también el traductor básico.'
  }
};

export type TextosLetras = typeof esLetras;
