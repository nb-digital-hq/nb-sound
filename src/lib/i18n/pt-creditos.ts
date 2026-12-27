import type { TextosCreditos } from './es-creditos';

export const ptCreditos: TextosCreditos = {
  titulo: 'Créditos',
  buscando: 'Buscando os créditos…',
  ninguno: 'Não foram encontrados créditos desta canção.',
  ningunoAlbum: 'Ainda não há créditos deste álbum. São buscados em segundo plano.',
  buscar: 'Buscar no MusicBrainz',
  nada: 'Nada de novo foi encontrado',
  falloBuscar: 'Não foi possível buscar. Verifique a conexão.',
  editar: 'Corrigir',
  listo: 'Pronto',
  anadir: 'Adicionar',
  quitar: 'Remover',
  nombre: 'Nome',
  papel: 'Papel',
  errorGuardar: 'Não foi possível salvar a mudança',
  corregidos: 'Corrigidos por você',
  quienAyuda:
    'Toque numa linha para ouvi-la. Se algo não bate, mude o nome da voz ou quem canta cada linha.',
  supuesto:
    'Os nomes vêm de comparar cada voz com outras músicas da sua biblioteca. Podem falhar: confira.',
  deLaLetra: 'A própria letra diz.',
  tuyo: 'Marcado por você.',
  averiguar: 'Descobrir quem canta',
  marcar: 'Marcar à mão',
  olvidar: 'Começar do zero',
  una: 'Segundo os créditos, só uma pessoa canta. Se não for assim, adicione quem falta como «Voz».',
  nadie: 'Os créditos não dizem quem canta. Adicione quem canta como «Voz».',
  falloVoces: 'Não foi possível distinguir as vozes',
  sinMusica: 'Não foi possível ouvir a canção',
  lineas: 'Linhas da canção',
  sinLetra: 'Sem letra sincronizada',
  enCola: 'Esperando outra música',
  sigueSolo: 'Você pode fechar isto e continuar: segue em segundo plano e avisa ao terminar.',
  averiguado: (titulo: string) => `Já se sabe quem canta “${titulo}”`,
  averiguadoAyuda: 'Veja em «Quem canta?» ou na letra',
  noAveriguado: (titulo: string) => `Não foi possível distinguir quem canta “${titulo}”`,
  separando: (p) => `Separando a voz: ${p} %`,
  voz: (n) => `Voz ${n}`,
  de: (voz) => `Quem é ${voz}`,
  canta: (quien, linea) => `${quien} canta «${linea}»`,
  canciones: (n) => (n === 1 ? '1 canção' : `${n} canções`),
  consola: {
    titulo: 'Quem canta?',
    subtitulo:
      'Escuta as vozes de cada música e pinta a letra, a festa e o show com quem canta cada verso.',
    falta: 'Falta algo para distinguir as vozes',
    faltaKaraoke: 'O separador de karaokê isola a voz da música.',
    faltaVoces: 'O modelo de vozes distingue uma pessoa de outra.',
    ahora: 'Tocando agora',
    nada: 'Coloque uma música para saber quem canta.',
    lote: 'Descobrir de uma vez',
    loteAyuda:
      'Só entram as músicas em que mais de uma pessoa canta, segundo os créditos: das demais já se sabe. Com o karaokê pronto é rápido; sem ele, separar cada uma leva alguns minutos e ocupa espaço em disco.',
    sabidas: (n) =>
      n === 0
        ? 'Ainda não se sabe de nenhuma música'
        : n === 1
          ? 'Já se sabe de 1 música'
          : `Já se sabe de ${n} músicas`,
    confirmar:
      'Descobrir quem canta em toda a biblioteca pode levar horas ou dias e ocupar bastante disco. Continua em segundo plano e dá para pausar. Começar?',
    entraron: (n) =>
      n === 0 ? 'Nada novo para descobrir' : n === 1 ? '1 música na fila' : `${n} músicas na fila`,
    yaEstaban: (n) => (n === 1 ? '1 já se sabia.' : `${n} já se sabiam.`),
    deUnaVoz: (n) => (n === 1 ? '1 é de uma só voz.' : `${n} são de uma só voz.`),
    error: 'Não foi possível concluir.'
  },
  papeles: {
    interprete: 'Artistas',
    voz: 'Voz',
    coros: 'Coros',
    instrumento: 'Instrumentos',
    composicion: 'Composição',
    letra: 'Letra',
    produccion: 'Produção',
    arreglos: 'Arranjos',
    grabacion: 'Gravação',
    mezcla: 'Mixagem',
    masterizacion: 'Masterização',
    remezcla: 'Remix'
  },
  /** Los nombres que da MusicBrainz; lo que no está se enseña tal cual. */
  instrumentos: {
    guitar: 'guitarra',
    'acoustic guitar': 'violão',
    'electric guitar': 'guitarra elétrica',
    bass: 'baixo',
    'bass guitar': 'baixo',
    'electric bass guitar': 'baixo elétrico',
    'drums (drum set)': 'bateria',
    drums: 'bateria',
    percussion: 'percussão',
    piano: 'piano',
    keyboard: 'teclado',
    synthesizer: 'sintetizador',
    violin: 'violino',
    cello: 'violoncelo',
    trumpet: 'trompete',
    trombone: 'trombone',
    saxophone: 'saxofone',
    strings: 'cordas',
    orchestra: 'orquestra',
    programming: 'programação',
    accordion: 'acordeão',
    organ: 'órgão',
    flute: 'flauta'
  }
};
