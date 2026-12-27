export const esVersos = {
  pestanas: {
    todo: 'Todo',
    canciones: 'Canciones',
    artistas: 'Artistas',
    albumes: 'Álbumes',
    playlists: 'Playlists',
    letras: 'Letras',
    temas: 'Temas'
  },
  queBuscar: 'Qué buscar',
  enLasLetras: 'En las letras',
  verTodas: 'Ver todas',
  loDice: 'Lo dice la letra',
  hablanDeEso: 'Hablan de eso',
  desdeElVerso: (hora: string) => `Reproducir desde el verso (${hora})`,
  reproducir: 'Reproducir la canción',
  escribe: 'Busca por lo que dice la canción',
  escribeSub: 'Escribe arriba un verso que recuerdes o de qué habla: «una despedida», «el mar».',
  nada: 'Ninguna letra dice eso',
  nadaSub: 'Prueba con menos palabras o quita algún filtro.',
  nadaAqui: 'Nada por aquí con esa búsqueda',
  filtros: {
    tema: 'Tema',
    idioma: 'Idioma',
    decada: 'Década',
    animo: 'Ánimo',
    energia: 'Energía',
    energias: { baja: 'Baja', media: 'Media', alta: 'Alta' },
    cualquiera: 'Cualquiera',
    decadaDe: (d: number) => `Años ${d}`,
    quitar: 'Quitar filtros'
  },
  oferta: {
    titulo: 'Busca por lo que significa',
    texto:
      'Encuentra canciones que hablan de algo aunque no usen esas palabras, y ordena tu música por temas. Las letras se leen en este equipo.',
    instalar: 'Añadir'
  },
  leyendo: (hechas: number, total: number) =>
    `Leyendo tus letras: ${hechas.toLocaleString('es')} de ${total.toLocaleString('es')}`,
  sinLetras: 'Tus canciones todavía no tienen letra',
  sinLetrasSub: 'En cuanto la tengan, podrás buscarlas por lo que dicen.',
  temas: {
    titulo: 'De qué habla tu música',
    subtitulo: 'Cada canción se agrupa por lo que dice su letra.',
    volver: 'Todos los temas',
    cuenta: (n: number) => (n === 1 ? '1 canción' : `${n.toLocaleString('es')} canciones`),
    guardar: 'Guardar como playlist',
    emisora: 'Convertir en emisora',
    guardada: (nombre: string) => `«${nombre}» está en tus playlists`,
    noGuardada: 'No se pudo guardar la playlist',
    listaDe: (tema: string) => `Letras: ${tema}`,
    nadaTema: 'Ninguna canción de este tema con esos filtros',
    nombres: {
      amor: 'Amor',
      desamor: 'Desamor',
      deseo: 'Deseo',
      fiesta: 'Fiesta',
      superacion: 'Superación',
      nostalgia: 'Nostalgia',
      soledad: 'Soledad',
      amistad: 'Amistad',
      familia: 'Familia',
      fe: 'Fe',
      protesta: 'Protesta',
      viaje: 'Viaje',
      calle: 'Calle',
      duelo: 'Duelo'
    }
  }
};

export type TextosVersos = typeof esVersos;
