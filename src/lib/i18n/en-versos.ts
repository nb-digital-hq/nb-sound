import type { TextosVersos } from './es-versos';
import type { Forma } from './forma';

export const enVersos: Forma<TextosVersos> = {
  pestanas: {
    todo: 'All',
    canciones: 'Songs',
    artistas: 'Artists',
    albumes: 'Albums',
    playlists: 'Playlists',
    letras: 'Lyrics',
    temas: 'Themes'
  },
  queBuscar: 'What to search',
  enLasLetras: 'In the lyrics',
  verTodas: 'See all',
  loDice: 'The lyrics say it',
  hablanDeEso: 'They are about it',
  desdeElVerso: (hora: string) => `Play from this line (${hora})`,
  reproducir: 'Play the song',
  escribe: 'Search by what the song says',
  escribeSub: 'Type a line you remember above, or what it is about: “a goodbye”, “the sea”.',
  nada: 'No lyrics say that',
  nadaSub: 'Try fewer words or remove a filter.',
  nadaAqui: 'Nothing here for that search',
  filtros: {
    tema: 'Theme',
    idioma: 'Language',
    decada: 'Decade',
    animo: 'Mood',
    energia: 'Energy',
    energias: { baja: 'Low', media: 'Medium', alta: 'High' },
    cualquiera: 'Any',
    decadaDe: (d: number) => `${d}s`,
    quitar: 'Clear filters'
  },
  oferta: {
    titulo: 'Search by meaning',
    texto:
      'Find songs that are about something even if they use other words, and sort your music by theme. Lyrics are read on this computer.',
    instalar: 'Add'
  },
  leyendo: (hechas: number, total: number) =>
    `Reading your lyrics: ${hechas.toLocaleString('en')} of ${total.toLocaleString('en')}`,
  sinLetras: 'Your songs have no lyrics yet',
  sinLetrasSub: 'Once they do, you can search them by what they say.',
  temas: {
    titulo: 'What your music is about',
    subtitulo: 'Each song is grouped by what its lyrics say.',
    volver: 'All themes',
    cuenta: (n: number) => (n === 1 ? '1 song' : `${n.toLocaleString('en')} songs`),
    guardar: 'Save as playlist',
    emisora: 'Turn into a station',
    guardada: (nombre: string) => `“${nombre}” is in your playlists`,
    noGuardada: 'The playlist could not be saved',
    listaDe: (tema: string) => `Lyrics: ${tema}`,
    nadaTema: 'No songs on this theme with those filters',
    nombres: {
      amor: 'Love',
      desamor: 'Heartbreak',
      deseo: 'Desire',
      fiesta: 'Party',
      superacion: 'Overcoming',
      nostalgia: 'Nostalgia',
      soledad: 'Loneliness',
      amistad: 'Friendship',
      familia: 'Family',
      fe: 'Faith',
      protesta: 'Protest',
      viaje: 'Travel',
      calle: 'Street life',
      duelo: 'Grief'
    }
  }
};
