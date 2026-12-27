export const esCreditos = {
  titulo: 'Créditos',
  buscando: 'Buscando los créditos…',
  ninguno: 'No se encontraron créditos de esta canción.',
  ningunoAlbum: 'Aún no hay créditos de este álbum. Se buscan solos en segundo plano.',
  buscar: 'Buscar en MusicBrainz',
  nada: 'No se encontró nada nuevo',
  falloBuscar: 'No se pudieron buscar. Revisa la conexión.',
  editar: 'Corregir',
  listo: 'Listo',
  anadir: 'Añadir',
  quitar: 'Quitar',
  nombre: 'Nombre',
  papel: 'Papel',
  errorGuardar: 'No se pudo guardar el cambio',
  corregidos: 'Corregidos por ti',
  quienAyuda:
    'Toca una línea para escucharla. Si algo no cuadra, cambia el nombre de la voz o quién canta cada línea.',
  supuesto:
    'Los nombres salen de comparar cada voz con otras canciones de tu biblioteca. Pueden fallar: compruébalos.',
  deLaLetra: 'Lo dice la propia letra.',
  tuyo: 'Marcado por ti.',
  averiguar: 'Averiguar quién canta',
  marcar: 'Marcarlo a mano',
  olvidar: 'Empezar de cero',
  una: 'Según los créditos, solo canta una persona. Si no es así, añade a quien falta como «Voz».',
  nadie: 'Los créditos no dicen quién canta. Añade a quien cante como «Voz».',
  falloVoces: 'No se pudieron distinguir las voces',
  sinMusica: 'No se pudo escuchar la canción',
  lineas: 'Líneas de la canción',
  sinLetra: 'Sin letra a tiempo',
  enCola: 'En espera de otra canción',
  sigueSolo:
    'Puedes cerrar esto y seguir a lo tuyo: continúa en segundo plano y te avisa al terminar.',
  averiguado: (titulo: string) => `Ya se sabe quién canta «${titulo}»`,
  averiguadoAyuda: 'Míralo en «¿Quién canta?» o en su letra',
  noAveriguado: (titulo: string) => `No se distinguió quién canta «${titulo}»`,
  separando: (p: number) => `Separando la voz: ${p} %`,
  voz: (n: number) => `Voz ${n}`,
  de: (voz: string) => `Quién es ${voz}`,
  canta: (quien: string, linea: string) => `${quien} canta «${linea}»`,
  canciones: (n: number) => (n === 1 ? '1 canción' : `${n} canciones`),
  consola: {
    titulo: '¿Quién canta?',
    subtitulo:
      'Escucha las voces de cada canción y pinta la letra, la fiesta y el concierto con quien canta cada verso.',
    falta: 'Falta algo para distinguir las voces',
    faltaKaraoke: 'El separador de karaoke aísla la voz de la música.',
    faltaVoces: 'El modelo de voces distingue a una persona de otra.',
    ahora: 'Ahora suena',
    nada: 'Pon una canción para saber quién la canta.',
    lote: 'Averiguarlo de una vez',
    loteAyuda:
      'Solo entran las canciones en las que canta más de una persona, según sus créditos: de las demás ya se sabe. Si ya tienen karaoke, sale enseguida; si no, separar cada una tarda unos minutos y ocupa espacio en disco.',
    sabidas: (n: number) =>
      n === 0
        ? 'Aún no se sabe de ninguna canción'
        : n === 1
          ? 'Se sabe de 1 canción'
          : `Se sabe de ${n} canciones`,
    confirmar:
      'Averiguar quién canta en toda la biblioteca puede llevar horas o días y ocupar bastante disco. Sigue en segundo plano y se puede pausar. ¿Empezar?',
    entraron: (n: number) =>
      n === 0
        ? 'Nada nuevo que averiguar'
        : n === 1
          ? '1 canción en la cola'
          : `${n} canciones en la cola`,
    yaEstaban: (n: number) => (n === 1 ? '1 ya se sabía.' : `${n} ya se sabían.`),
    deUnaVoz: (n: number) => (n === 1 ? '1 es de una sola voz.' : `${n} son de una sola voz.`),
    error: 'No se pudo completar.'
  },
  papeles: {
    interprete: 'Artistas',
    voz: 'Voz',
    coros: 'Coros',
    instrumento: 'Instrumentos',
    composicion: 'Composición',
    letra: 'Letra',
    produccion: 'Producción',
    arreglos: 'Arreglos',
    grabacion: 'Grabación',
    mezcla: 'Mezcla',
    masterizacion: 'Masterización',
    remezcla: 'Remezcla'
  },
  /** Los nombres que da MusicBrainz; lo que no está se enseña tal cual. */
  instrumentos: {
    guitar: 'guitarra',
    'acoustic guitar': 'guitarra acústica',
    'electric guitar': 'guitarra eléctrica',
    bass: 'bajo',
    'bass guitar': 'bajo',
    'electric bass guitar': 'bajo eléctrico',
    'drums (drum set)': 'batería',
    drums: 'batería',
    percussion: 'percusión',
    piano: 'piano',
    keyboard: 'teclado',
    synthesizer: 'sintetizador',
    violin: 'violín',
    cello: 'chelo',
    trumpet: 'trompeta',
    trombone: 'trombón',
    saxophone: 'saxofón',
    strings: 'cuerdas',
    orchestra: 'orquesta',
    programming: 'programación',
    accordion: 'acordeón',
    organ: 'órgano',
    flute: 'flauta'
  } as Readonly<Record<string, string>>
};

export type TextosCreditos = typeof esCreditos;
