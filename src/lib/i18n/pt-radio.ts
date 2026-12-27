/**
 * Textos em português da rádio, do locutor e dos extras da 1.1.
 */
import type { TextosRadio } from './es-radio';
import type { Forma } from './forma';

export const ptRadio: Forma<TextosRadio> = {
  titulo: 'Rádio',
  subtitulo:
    'Suas rádios, feitas com a sua música, e as rádios do mundo ao vivo. Tudo toca no seu computador.',
  pestanas: {
    emisoras: 'Suas rádios',
    vivo: 'Ao vivo',
    alAire: 'No ar'
  },
  emisoras: {
    vacio: 'Ainda não há rádios. O NB Sound pode agrupá-las com a sua biblioteca.',
    generar: 'Criar minhas rádios',
    regenerar: 'Agrupar de novo',
    generando: 'Agrupando a sua música…',
    sintonizar: 'Sintonizar',
    sintonizada: 'Sintonizada',
    salir: 'Sair da rádio',
    ajustes: 'Ajustes da rádio',
    borrar: 'Apagar a rádio',
    confirmarBorrar: (nombre: string) =>
      `Apagar ${nombre}? Suas músicas não são tocadas; só a rádio desaparece.`,
    canciones: (n: number) => (n === 1 ? '1 música' : `${n.toLocaleString('pt')} músicas`),
    dial: (mhz: string) => `${mhz} FM`,
    automatica: 'Automática',
    tuya: 'Sua',
    barra: 'Dial de rádios',
    anterior: 'Rádio anterior',
    siguiente: 'Próxima rádio',
    error: 'Não foi possível sintonizar a rádio.',
    vistas: 'Como ver as suas rádios',
    vistaLista: 'Lista',
    vistaSintonizador: 'Sintonizador',
    megahercios: 'MHz',
    senal: 'Sinal',
    ayudaSintonizador: 'Gire o botão para afinar · Page Up e Page Down saltam de rádio',
    parar: 'Parar',
    continuar: 'Continuar',
    estatica: 'Som de estática',
    si: 'Sim',
    no: 'Não',
    sintonizador: 'Sintonizador',
    sinSenal: 'Sem sinal',
    girar: 'Gire o botão para encontrar as suas rádios',
    sonando: (titulo: string) => `Tocando: ${titulo}`,
    frecuencia: (mhz: string, nombre: string | null) =>
      nombre ? `${mhz} FM, ${nombre}` : `${mhz} FM, sem sinal`
  },
  personalidades: {
    cercana: 'Próxima',
    energica: 'Enérgica',
    nocturna: 'Noturna',
    divertida: 'Divertida',
    elegante: 'Elegante'
  },
  frecuencias: {
    apagado: 'Sem locutor',
    poca: 'Pouco',
    normal: 'Normal',
    mucha: 'Muito'
  },
  colores: {
    ninguno: 'Sem cor',
    calida: 'Quente',
    broadcast: 'Emissora',
    vinilo: 'Vinil'
  },
  ajustesEmisora: {
    hablarEncimaOpciones: {
      si: 'Sobre a música se precisar',
      no: 'Só nas introduções'
    },
    vozN: (n: number) => `Voz do locutor ${n}`,
    vozAutomatica: 'Automática',
    vozPrincipal: (nombre: string) => `Voz principal (${nombre})`,
    perfilAyuda:
      'O NB Sound escolheu estes ajustes pela música da rádio. O que você mudar é mantido ao reagrupar.',
    titulo: 'Ajustes da rádio',
    nombre: 'Nome',
    personalidad: 'Personalidade do locutor',
    locutores: 'Locutores',
    locutoresN: (n: number) => (n === 0 ? 'Nenhum' : n === 1 ? 'Um' : `${n} em conversa`),
    frecuencia: 'Quanto fala',
    hablarEncima: 'Pode falar sobre a música',
    hablarEncimaAyuda:
      'Se não, só fala nas introduções instrumentais e, quando não cabe, abaixa a música por completo.',
    color: 'Cor sonora',
    colorAyuda: 'Um caráter de som para a rádio. «Sem cor» deixa o áudio intacto.',
    voces: 'Vozes',
    vocesAyuda: 'Sem escolher, fala a primeira voz instalada no idioma do NB Sound.',
    guardar: 'Salvar',
    cancelar: 'Cancelar',
    error: 'Não foi possível salvar os ajustes.'
  },
  alAire: {
    titulo: 'No ar',
    sinEmisora: 'Sintonize uma rádio para vê-la no ar.',
    ahora: 'Tocando agora',
    siguen: 'Depois',
    sonaron: 'O que acabou de tocar?',
    locutor: 'O locutor diz',
    pantallaCompleta: 'Vista ambiente',
    salirPantallaCompleta: 'Sair da vista ambiente',
    tituloVivo: 'Tocando na rádio',
    guardarTitulo: 'Salvar o que está tocando',
    tituloGuardado: 'Salvo nos seus títulos de rádio.'
  },
  vivo: {
    sugerencias: 'Sugestões para agora',
    sugerenciasAyuda: 'Rádios no ar agora mesmo, escolhidas pelo seu idioma e pela sua música.',
    buscando: 'Procurando rádios…',
    sinSugerencias: 'Não há sugestões agora. Tente procurar uma rádio.',
    volverASugerencias: 'Voltar às sugestões',
    guardadas: 'Suas salvas',
    buscar: 'Pesquise uma rádio, uma cidade ou um estilo…',
    pais: 'País (ex.: BR)',
    estilo: 'Estilo',
    bandas: { todas: 'Todas', am: 'AM', fm: 'FM' },
    favoritas: 'Favoritas',
    sinFavoritas: 'Marque rádios como favoritas para tê-las aqui.',
    resultados: 'Resultados',
    sinResultados: 'Nenhuma rádio encontrada com essa pesquisa.',
    permiso:
      'A rádio ao vivo usa a internet: um diretório aberto para pesquisar e a rádio que você escolher para ouvi-la. Ative em «Privacidade e serviços on-line».',
    sintonizar: 'Ouvir',
    estados: {
      conectando: 'Conectando…',
      sonando: 'Ao vivo',
      reconectando: 'Reconectando…',
      caida: 'A rádio não responde'
    },
    favorita: 'Adicionar às favoritas',
    quitarFavorita: 'Remover das favoritas',
    kbps: (n: number) => `${n} kbps`,
    titulos: 'Títulos salvos',
    sinTitulos: 'Você ainda não salvou nada da rádio.',
    error: 'Não foi possível conectar à rádio.',
    errorBusqueda: 'Não foi possível pesquisar no diretório de rádios.'
  },
  locutores: {
    ayudaAjustes:
      'Falam na rádio, leem as dedicatórias do Modo festa e apresentam o DJ Privado. São baixadas uma vez para a pasta de modelos e falam sem conexão; todas têm uma licença que permite usá-las livremente.',
    autodescarga: 'As vozes do seu idioma são baixadas sozinhas.',
    permiso: 'Para baixar vozes, os complementos precisam usar a internet.',
    delIdioma: 'Seu idioma',
    otros: 'Outros idiomas',
    principal: 'Voz principal',
    usarPrincipal: 'Usar como voz principal',
    principalAyuda:
      'A voz principal lê as dedicatórias e os avisos, e fala nas rádios que não escolhem outra.',
    generos: { mujer: 'Mulher', hombre: 'Homem' },
    ficha: (genero: string, region: string) => `${genero} · ${region}`,
    hablando: 'Falando…',
    titulo: 'Locutores',
    ayuda:
      'As vozes são baixadas uma vez para a pasta de modelos e falam sem conexão. Todas têm uma licença que permite usá-las livremente.',
    idiomas: { es: 'Espanhol', en: 'Inglês', pt: 'Português' },
    regiones: {
      ES: 'Espanha',
      MX: 'México',
      US: 'Estados Unidos',
      GB: 'Reino Unido',
      BR: 'Brasil',
      PT: 'Portugal'
    },
    voz: (region: string, n: number) => `${region} · voz ${n}`,
    instalar: 'Baixar',
    instalada: 'Instalada',
    quitar: 'Remover',
    probar: 'Ouvir',
    descargando: (pct: number) => `Baixando ${pct} %`,
    sinVoces: 'Sem vozes instaladas, as rádios tocam sem locutor.',
    error: 'Não foi possível usar a voz.',
    enDj: 'Abertura e encerramento do locutor no DJ Privado',
    enDjAyuda: 'O locutor apresenta a sessão ao começar e se despede ao terminar.'
  },
  convertir: {
    accion: 'Transformar em rádio',
    faltan: (n: number) =>
      `Uma rádio precisa de pelo menos 20 músicas (há ${n.toLocaleString('pt')}).`,
    hecha: (nombre: string) => `${nombre} já está no dial.`,
    error: 'Não foi possível criar a rádio.'
  },
  sueno: {
    titulo: 'Timer para dormir',
    apagado: 'Desativado',
    minutos: (n: number) => `Em ${n} min`,
    finCancion: 'Ao terminar esta música',
    finPista: 'Ao terminar esta faixa (antes da mixagem)',
    finMashup: 'Ao terminar o mashup',
    finSesion: 'Ao terminar a sessão',
    despedida: 'Ao terminar a música, com despedida do locutor',
    trasCoro: 'Depois do próximo refrão',
    quedan: (texto: string) => `Desliga em ${texto}`,
    apagando: 'Desligando…',
    cancelar: 'Cancelar o timer'
  },
  karaoke: {
    tono: 'Tom',
    tonoValor: (n: number) => (n > 0 ? `+${n}` : `${n}`),
    tonoOriginal: 'Original',
    subir: 'Subir meio tom',
    bajar: 'Baixar meio tom',
    bucle: 'Praticar uma parte',
    quitarBucle: 'Tirar a repetição',
    enBucle: 'Repetindo',
    sinSecciones:
      'A estrutura desta música ainda não foi analisada. Ela é analisada ao preparar a música para o DJ.',
    secciones: {
      intro: 'Introdução',
      verso: 'Estrofe',
      coro: 'Refrão',
      puente: 'Ponte',
      final: 'Final'
    }
  },
  fiesta: {
    turnos: 'Vezes no karaokê',
    sinTurnos: 'Ninguém se inscreveu para cantar ainda.',
    siguienteTurno: 'Próxima vez',
    quitarTurno: 'Remover a vez',
    cantando: 'Cantando',
    espera: 'Esperando',
    hecho: 'Já cantou',
    duo: 'Dueto',
    reacciones: 'Reações ao que está tocando',
    aplausometro: 'Aplausômetro',
    batalla: (a: number, b: number) => `Batalha de refrões: ${a} contra ${b}`,
    marcador: 'Placar do Às cegas',
    sinMarcador: 'Ninguém pontuou ainda.',
    puntos: (n: number) => (n === 1 ? '1 ponto' : `${n} pontos`),
    dedicatorias: (n: number) =>
      n === 1 ? '1 dedicatória esperando a sua música' : `${n} dedicatórias esperando a sua música`,
    tiposReaccion: { aplauso: 'Aplausos', fuego: 'Fogo', corazon: 'Corações', risa: 'Risadas' },
    karaoke: 'Karaokê',
    karaokeAyuda:
      'Seus convidados se inscrevem pela aba Karaokê no telefone. Quando quiser, dê a vez: a música toca com a letra na tela e no telefone deles.',
    darPaso: (alias: string) => `Vez de ${alias} cantar`,
    terminarTurno: 'Encerrar a vez',
    cantandoAhora: (alias: string, titulo: string) => `${alias} está cantando: ${titulo}`,
    proximos: 'Próximas vezes',
    aCiegasAyuda:
      'Comece uma partida de Às Cegas e seus convidados vão jogar pelo telefone. Seus acertos contam com o seu nome.',
    abrirACiegas: 'Abrir Às Cegas'
  },
  dj: {
    titulo: 'Fale com a sua biblioteca',
    ayuda:
      'Pergunte ou peça com as suas palavras. O que está tocando serve de referência («como esta», «do mesmo ano»). Tudo é resolvido no seu computador.',
    ejemplo: 'Quais músicas de salsa eu tenho que quase nunca ouço?',
    preguntar: 'Perguntar',
    error: 'Não foi possível responder.',
    entendido: (r: string) => `Entendido: ${r}`,
    decada: (d: number) => `anos ${String(d).slice(2)}`,
    mismoArtista: 'do mesmo artista',
    masMovido: 'mais animado',
    masTranquilo: 'mais calmo',
    pocoEscuchadas: 'o que você quase nunca ouve',
    favoritas: 'favoritas',
    arcoSube: 'de menos a mais',
    arcoBaja: 'de mais a menos',
    minutos: (n: number) => `${n} min`,
    faltaReferencia: 'Para «como esta» precisa haver uma música tocando.',
    nada: 'Nenhuma música da sua biblioteca corresponde a isso.',
    encontradas: (n: number) => (n === 1 ? '1 música encontrada.' : `${n} músicas encontradas.`),
    sonando: (n: number) => (n === 1 ? 'Tocando 1 música.' : `Tocando ${n} músicas.`),
    reproducirTodas: 'Tocar todas',
    alDj: 'Isso vai para o DJ: está escrito acima, pronto para pedir a sessão.',
    locutor: 'Locutor no DJ Privado',
    locutorAyuda:
      'Uma frase curta ao começar e ao terminar cada sessão, com a voz que você instalou para a rádio.'
  }
};
