import type { TextosVersos } from './es-versos';
import type { Forma } from './forma';

export const ptVersos: Forma<TextosVersos> = {
  pestanas: {
    todo: 'Tudo',
    canciones: 'Músicas',
    artistas: 'Artistas',
    albumes: 'Álbuns',
    playlists: 'Playlists',
    letras: 'Letras',
    temas: 'Temas'
  },
  queBuscar: 'O que buscar',
  enLasLetras: 'Nas letras',
  verTodas: 'Ver todas',
  loDice: 'A letra diz',
  hablanDeEso: 'Falam disso',
  desdeElVerso: (hora: string) => `Reproduzir a partir do verso (${hora})`,
  reproducir: 'Reproduzir a música',
  escribe: 'Busque pelo que a música diz',
  escribeSub:
    'Escreva acima um verso de que se lembre ou do que ela fala: “uma despedida”, “o mar”.',
  nada: 'Nenhuma letra diz isso',
  nadaSub: 'Tente com menos palavras ou retire algum filtro.',
  nadaAqui: 'Nada por aqui com essa busca',
  filtros: {
    tema: 'Tema',
    idioma: 'Idioma',
    decada: 'Década',
    animo: 'Clima',
    energia: 'Energia',
    energias: { baja: 'Baixa', media: 'Média', alta: 'Alta' },
    cualquiera: 'Qualquer',
    decadaDe: (d: number) => `Anos ${d}`,
    quitar: 'Limpar filtros'
  },
  oferta: {
    titulo: 'Busque pelo significado',
    texto:
      'Encontre músicas que falam de algo mesmo sem usar essas palavras e organize sua música por temas. As letras são lidas neste computador.',
    instalar: 'Adicionar'
  },
  leyendo: (hechas: number, total: number) =>
    `Lendo suas letras: ${hechas.toLocaleString('pt-BR')} de ${total.toLocaleString('pt-BR')}`,
  sinLetras: 'Suas músicas ainda não têm letra',
  sinLetrasSub: 'Assim que tiverem, você poderá buscá-las pelo que dizem.',
  temas: {
    titulo: 'Do que fala sua música',
    subtitulo: 'Cada música é agrupada pelo que diz sua letra.',
    volver: 'Todos os temas',
    cuenta: (n: number) => (n === 1 ? '1 música' : `${n.toLocaleString('pt-BR')} músicas`),
    guardar: 'Salvar como playlist',
    emisora: 'Transformar em emissora',
    guardada: (nombre: string) => `“${nombre}” está nas suas playlists`,
    noGuardada: 'Não foi possível salvar a playlist',
    listaDe: (tema: string) => `Letras: ${tema}`,
    nadaTema: 'Nenhuma música deste tema com esses filtros',
    nombres: {
      amor: 'Amor',
      desamor: 'Desamor',
      deseo: 'Desejo',
      fiesta: 'Festa',
      superacion: 'Superação',
      nostalgia: 'Saudade',
      soledad: 'Solidão',
      amistad: 'Amizade',
      familia: 'Família',
      fe: 'Fé',
      protesta: 'Protesto',
      viaje: 'Viagem',
      calle: 'Rua',
      duelo: 'Luto'
    }
  }
};
