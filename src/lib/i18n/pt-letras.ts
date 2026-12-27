/** Os textos da vista de Letras, em português. */

import type { TextosLetras } from './es-letras';
import type { Forma } from './forma';

export const ptLetras: Forma<TextosLetras> = {
  controles: 'Ferramentas da letra',
  modo: 'Como ver a letra',
  modos: {
    actual: 'Clássica',
    enfasis: 'Ênfase',
    soloLinea: 'Só a linha',
    progresivo: 'Karaokê progressivo',
    dobleLinea: 'Linha dupla',
    escenario: 'Palco',
    teleprompter: 'Teleprompter',
    bilingue: 'Bilíngue',
    pulso: 'Pulso',
    sinLetra: 'Sem letra'
  },
  cuenta: 'Prepare-se',
  buscar: {
    campo: 'Buscar um verso',
    resultados: 'Versos que coincidem',
    sinCoincidencias: 'Nenhum verso coincide.',
    irAlVerso: (tiempo: string) => `Ir para ${tiempo}`,
    sinTiempo: 'Sem momento na música',
    borrar: 'Limpar a busca'
  },
  traduccion: {
    traduciendo: (pct: number) => `Traduzindo a letra no seu computador… ${pct} %`,
    enCola: 'A tradução começa em instantes.',
    transcribiendo: 'Tirando a letra do áudio para poder traduzi-la…',
    sinMotor:
      'Para traduzir a letra sem conexão é preciso o tradutor. Ele é baixado uma vez e funciona no seu computador.',
    descargar: (mb: number) => `Baixar o tradutor (${mb} MB)`,
    descargando: (pct: number) => `Baixando o tradutor… ${pct} %`,
    sinLetra:
      'Esta música não tem letra sincronizada. Instale um modelo de letras no console de Letras para tirá-la do áudio.',
    mismoIdioma: 'A letra já está neste idioma. Passe por «Bilíngue», no menu, para ver outro.',
    error: 'Não foi possível traduzir a letra.'
  },
  idiomas: {
    es: 'Espanhol',
    en: 'Inglês',
    pt: 'Português',
    fr: 'Francês',
    it: 'Italiano',
    ca: 'Catalão',
    de: 'Alemão',
    nl: 'Holandês',
    ru: 'Russo',
    ja: 'Japonês',
    ko: 'Coreano',
    zh: 'Chinês'
  },
  voces: {
    boton: 'Vozes',
    poner: 'Pintar cada verso com a cor de quem canta',
    quitar: 'Tirar a cor de cada voz',
    una: 'Segundo os créditos, só uma pessoa canta',
    voz: (n) => `Voz ${n}`,
    sinSaber: 'Ainda não se sabe quem canta cada verso.',
    averiguar: 'Descobrir',
    escuchando: (pct) => `Descobrindo quem canta… ${pct}%`,
    enCola: 'Na fila para descobrir quem canta.',
    falta: 'Instale o que falta no console «Quem canta?», acima.'
  },
  bilingue: {
    idiomas: 'Idiomas desta letra',
    traducir: (l) => `Traduzir para ${l.toLowerCase()}`
  },
  cola: {
    titulo: 'Em andamento',
    enEspera: 'Na fila',
    yMas: (n) => (n === 1 ? 'E mais 1 depois.' : `E mais ${n} depois.`),
    sigue: 'Uma de cada vez e sem atrapalhar. Se você fechar o NB Sound, continua de onde parou.',
    nada: 'Nada pendente.',
    pausar: 'Pausar',
    reanudar: 'Retomar',
    pausada: 'Em pausa. O que falta continua na fila.',
    quitar: 'Tirar da fila',
    vaciar: 'Esvaziar a fila',
    fallidas: (n) => (n === 1 ? '1 música falhou.' : `${n} músicas falharam.`),
    reintentar: 'Tentar de novo',
    conKaraoke: (n) => `As que já têm karaokê (${n})`,
    favoritas: 'Minhas favoritas',
    playlist: 'Uma playlist',
    biblioteca: 'Toda a biblioteca'
  },
  traducir: {
    titulo: 'Traduzir',
    ayuda:
      'O idioma da letra é reconhecido sozinho, verso a verso. Cada música guarda todas as traduções que você fizer.',
    con: 'Tradutor',
    a: 'Traduzir para',
    sinInstalar: (nombre) => `${nombre} · instalar`,
    instalando: (pct) => `Instalando o tradutor… ${pct}%`,
    sinTraductor: 'Escolha um tradutor para instalar. É baixado uma vez e funciona sem conexão.',
    viene: (l) => `Letra em: ${l}`,
    sinReconocer: 'O idioma desta letra não foi reconhecido.',
    sinLetra: 'Esta música ainda não tem letra com tempos.',
    estaEn: 'Traduzida para',
    ninguna: 'Ainda sem tradução.',
    esta: 'Traduzir esta música',
    yaEn: (l) => `A letra já está em ${l.toLowerCase()}`,
    traduciendo: (l, pct) => `Traduzindo para ${l.toLowerCase()}… ${pct}%`,
    lote: 'Traduzir de uma vez',
    confirmarBiblioteca: (l) =>
      `Cada música com letra será traduzida para ${l.toLowerCase()}. Pode levar horas; continua em segundo plano e dá para pausar. Começar?`,
    entraron: (n) =>
      n === 0 ? 'Nada novo para traduzir' : n === 1 ? '1 música na fila' : `${n} músicas na fila`,
    yaEstaban: (n) => (n === 1 ? '1 já estava traduzida.' : `${n} já estavam traduzidas.`),
    faltaLetra: (n) =>
      n === 1 ? '1 não tem letra: prepare antes.' : `${n} não têm letra: prepare antes.`,
    borrar: (l) => `Apagar a tradução para ${l.toLowerCase()}`,
    error: 'Não foi possível concluir.'
  },
  tarjeta: {
    abrir: 'Cartão do verso',
    cerrar: 'Fechar o cartão',
    titulo: 'Cartão do verso',
    ayuda: 'Toque na letra os versos que quiser no cartão.',
    elegidos: (n: number) => (n === 1 ? '1 verso escolhido' : `${n} versos escolhidos`),
    ninguno: 'Nenhum verso escolhido ainda.',
    vistaPrevia: 'Prévia do cartão',
    fondo: 'Fundo',
    fondos: {
      portada: 'Capa do álbum',
      artista: 'Foto do artista',
      color: 'Cor sólida'
    },
    color: 'Cor do fundo',
    colores: {
      primario: 'Principal',
      secundario: 'Secundária',
      terciario: 'Terciária',
      oscuro: 'Escura',
      claro: 'Clara'
    },
    campos: 'O que mostrar',
    camposNombres: {
      momento: 'Minuto e segundo',
      titulo: 'Título',
      artista: 'Artista',
      album: 'Álbum',
      anio: 'Ano'
    },
    tamano: 'Tamanho',
    tamanos: {
      cuadrada: 'Quadrado · 1080 × 1080',
      vertical: 'Vertical · 1080 × 1350',
      historia: 'Story · 1080 × 1920'
    },
    guardar: 'Salvar em Downloads',
    guardada: (nombre: string) => `Cartão salvo em Downloads: ${nombre}`,
    error: 'Não foi possível salvar o cartão.'
  },
  traductor: {
    titulo: 'Tradução de letras',
    ayuda:
      'A letra é traduzida no seu computador, verso a verso e a partir do idioma de cada verso. Nada sai do seu computador.',
    motor: 'Tradutor em uso',
    destino: 'Idioma para o qual se traduz',
    destinoAyuda:
      'É o que o modo Bilíngue usa se você não escolher outro. Cada música pode ter vários.',
    auto: (l) => `O do aplicativo (${l})`,
    motores: {
      basico: 'Básico: espanhol, inglês e português',
      amplio: 'Muitos idiomas (mais leve)',
      madlad: 'MADLAD-400: mais de 400 idiomas (melhor qualidade)'
    },
    descripciones: {
      basico:
        'Opus-MT. Traduz entre espanhol, inglês, português, francês, italiano e catalão. É baixado sozinho.',
      amplio:
        'Opus-MT multilíngue. Acrescenta cerca de cem idiomas de origem passando pelo inglês. Para computadores modestos.',
      madlad:
        'MADLAD-400 3B. Traduz diretamente entre mais de 400 idiomas com melhor qualidade. Precisa de uns 4 GB de memória e é mais lento.'
    },
    instalar: (mb: number) => `Instalar (${mb} MB)`,
    descargando: (pct: number) => `Baixando… ${pct} %`,
    instalado: 'Instalado',
    necesitaBasico: 'Precisa também do tradutor básico.'
  }
};
