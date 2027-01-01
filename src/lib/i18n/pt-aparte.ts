/**
 * Textos en portugués de Brasil de las pantallas que se cargan aparte del arranque.
 */
import type { TextosAparte } from './es-aparte';
import type { Forma } from './forma';

const n = (v: number) => v.toLocaleString('pt-BR');
const musicas = (v: number) => (v === 1 ? '1 música' : `${n(v)} músicas`);

export const ptAparte: Forma<TextosAparte> = {
  cola: {
    titulo: 'Fila de reprodução',
    vaciar: 'Esvaziar',
    vaciarDetalle: 'Remove todas menos a que está tocando',
    quitarFiesta: (n: number) => `Remover as da festa (${n})`,
    quitarFiestaDetalle: 'Remove as músicas pedidas pelos convidados do Modo festa',
    deFiesta: 'Festa',
    vacia: 'A fila está vazia. Toque algo ou adicione da sua biblioteca.',
    sonando: 'Tocando',
    pausada: 'Pausada',
    reproducir: (t: string) => `Tocar ${t}`,
    quitar: (t: string) => `Remover ${t} da fila`,
    moverConTeclado: 'Alt+Cima e Alt+Baixo para mover'
  },
  reproduciendo: {
    titulo: 'Tocando Agora',
    volver: 'Voltar',
    karaoke: 'Karaokê: cante você',
    album: (a: string) => `Álbum · ${a}`,
    anio: (a: number) => `Ano · ${a}`,
    duracion: (d: string) => `Duração · ${d}`,
    letras: 'Letras',
    sinLetra: 'Esta música não tem letra salva.',
    nadaSonando: 'Nada está tocando. Escolha uma música na sua biblioteca.',
    irA: (t: string) => `Ir para ${t}`,
    verLetras: 'Ver letras',
    cantan: 'Quem canta',
    losDos: 'Os dois',
    verPortada: 'Ver capa'
  },
  mini: {
    cerrarMini: 'Fechar o miniplayer',
    volverDeMini: 'Voltar à janela do NB Sound'
  },
  menuBarra: {
    sorprendeme: 'Surpreenda-me',
    destino: 'Onde toca',
    esteEquipo: 'Este computador',
    sonandoAqui: 'Tocando aqui',
    controlandoDesde: (nombre: string) => `${nombre} está no controle`,
    escucharEnElTelefono: 'Para ouvir no celular, escolha-o no NB Sound Mobile.',
    conectarTelefono: 'Conectar um celular',
    anadirAPlaylist: 'Adicionar a uma playlist'
  },
  tuMusica: {
    fotoInvalida: 'Não foi possível usar essa imagem. Escolha um PNG ou um JPG.',
    identidad: 'Sua identidade musical',
    anonimo: 'Sua Música',
    cambiarNombre: 'Mudar seu nome',
    nombreMarcador: 'Como você quer ser chamado',
    resumen: (r: number, d: number, b: number) =>
      `${n(r)} reproduções · ${n(d)} faixas diferentes de ${n(b)} na biblioteca.`,
    anioFavorito: (a: number) => `Ano favorito: ${a}`,
    horaPico: (h: string) => `Horário de pico: ${h}`,
    diasActivos: (v: number) => (v === 1 ? '1 dia ativo este mês' : `${v} dias ativos este mês`),
    esencia: 'Tocar sua essência',
    actualizar: 'Atualizar',
    actividad: 'Sua atividade',
    actividadSub: 'O que seu histórico local diz sobre você.',
    escuchadas: 'Faixas ouvidas',
    artistas: 'Artistas diferentes',
    albumes: 'Álbuns diferentes',
    tiempo: 'Tempo ouvido',
    animo: 'Humor do dia',
    sinEscuchasHoy: 'Você ainda não ouviu nada hoje.',
    escuchasHoy: (v: number) => (v === 1 ? '1 faixa tocada hoje.' : `${v} faixas tocadas hoje.`),
    mes: 'Atividade do mês',
    leyenda: { nada: 'Sem escutas', poco: '1–5', medio: '6–15', mucho: '16+' },
    dia: (d: number, v: number) => `Dia ${d}: ${v === 1 ? '1 escuta' : `${v} escutas`}`,
    querido: 'O que você mais amou',
    queridoSub: 'Seus tops pelo histórico. Álbum ou artista levam à sua página na biblioteca.',
    topCanciones: 'Top músicas',
    topAlbumes: 'Top álbuns',
    topArtistas: 'Top artistas',
    vacio: 'Ouça música e aqui aparecerá o que seu histórico diz sobre você.'
  },
  artista: {
    tipo: 'Artista',
    populares: 'Populares',
    mostrarMas: 'Mostrar mais',
    mostrarMenos: 'Mostrar menos',
    albumes: 'Álbuns',
    sencillos: 'Singles e EPs',
    canciones: 'Todas as músicas',
    aleatorio: 'Aleatório',
    resumen: (albumes: number, pistas: number) =>
      `${albumes === 1 ? '1 álbum' : `${albumes} álbuns`} · ${pistas === 1 ? '1 faixa' : `${pistas} faixas`}`,
    noEncontrado: 'Este artista não está mais na biblioteca.'
  },
  borrarPista: {
    titulo: 'Excluir música?',
    detalle: (titulo: string) =>
      `“${titulo}” sairá da biblioteca, das suas playlists e do celular. O arquivo pode ficar onde está ou ir para a lixeira, de onde pode ser recuperado.`,
    soloBiblioteca: 'Remover da biblioteca',
    tambienArchivo: 'Remover e mover o arquivo para a lixeira',
    borrada: (titulo: string) => `“${titulo}” não está mais na biblioteca`,
    fallo: 'Não foi possível remover a música. O arquivo não foi tocado.'
  },
  porRevisar: {
    titulo: 'Para Revisar',
    subtitulo:
      'Músicas que o NB Sound não conseguiu confirmar sozinho. Estão agrupadas pelo problema, com a solução mais comum à mão.',
    resumen: 'O que acontece',
    vacioTitulo: 'Nada para revisar',
    vacio: 'Tudo o que você importou está na sua biblioteca.',
    cuenta: (v: number) =>
      v === 1 ? '1 música aguarda sua decisão' : `${v} músicas aguardam sua decisão`,
    enCurso: (hechas: number, total: number) => `Trabalhando… ${n(hechas)} de ${n(total)}`,
    grupos: {
      elegir: {
        titulo: 'É a versão certa?',
        ayuda: 'Encontramos os nomes, mas não temos certeza. Confirme a correta.'
      },
      sinConfirmar: {
        titulo: 'Sem confirmação',
        ayuda: 'Trazem seus dados, mas nenhuma fonte os confirma.'
      },
      noEncontradas: {
        titulo: 'Não encontradas',
        ayuda: 'Nenhuma fonte as conhece. Você pode importá-las com o que trazem.'
      },
      repetidas: {
        titulo: 'Você já tem',
        ayuda: 'São cópias de músicas que já estão na sua biblioteca.'
      },
      fallidas: {
        titulo: 'Não foi possível salvar',
        ayuda: 'Algo falhou ao gravar os dados no arquivo.'
      },
      danadas: {
        titulo: 'Arquivos danificados',
        ayuda: 'Estão incompletos ou não podem ser lidos.'
      }
    },
    sonido: {
      falta:
        'Conecte sua conta gratuita do AcoustID e o NB Sound poderá reconhecer músicas pelo som. Depois, use “Buscar de novo”.',
      rechazada:
        'O AcoustID não aceita mais sua conexão, então o NB Sound não está reconhecendo músicas pelo som. Conecte-a de novo.'
    },
    esEsta: 'É esta',
    verMas: (v: number) => (v === 1 ? 'Outra versão' : `Outras ${v} versões`),
    verMenos: 'Menos versões',
    importar: 'Importar',
    importarTalCual: 'Importar como está',
    importarGrupo: (v: number) => (v === 1 ? 'Importar' : `Importar as ${v}`),
    importarTodas: 'Importar todas como estão',
    descartar: 'Descartar',
    descartarGrupo: (v: number) => (v === 1 ? 'Descartar' : `Descartar as ${v}`),
    descartarTodas: 'Descartar todas',
    reintentar: 'Tentar de novo',
    reintentarGrupo: (v: number) => (v === 1 ? 'Tentar de novo' : `Tentar de novo as ${v}`),
    buscarDeNuevo: 'Buscar de novo',
    masAcciones: 'Mais ações',
    sinEtiquetas: 'Sem etiquetas',
    yaEsta: (cual: string) => `Já está como ${cual}`,
    importada: 'Importada sem verificação.',
    importadas: (v: number) => (v === 1 ? '1 música importada.' : `${v} músicas importadas.`),
    elegida: 'Importada com seus dados.',
    descartadas: (v: number) =>
      v === 1 ? 'Enviada para a lixeira.' : `${v} arquivos enviados para a lixeira.`,
    reintentando: 'Buscando de novo.',
    confirmarImportar: (v: number) =>
      v === 1 ? 'Importar 1 música sem verificação?' : `Importar ${v} músicas sem verificação?`,
    faltara: 'Entrarão com os dados que trazem. Vai faltar:',
    falta: { portada: 'capa', letra: 'letra', album: 'álbum', anio: 'ano' } as Record<
      string,
      string
    >,
    nadaFalta: 'Entrarão com os dados que trazem.',
    confirmarDescartar: (v: number) =>
      v === 1 ? 'Descartar 1 arquivo?' : `Descartar ${v} arquivos?`,
    papelera: 'Irão para a lixeira do sistema: você pode recuperá-los de lá.',
    confirmar: 'Importar',
    confirmarDescarte: 'Descartar',
    cancelar: 'Cancelar',
    error: 'Não foi possível completar. Tente novamente.'
  },
  playlistDj: { actuacion: 'Apresentação do DJ: toca com as mixagens.' },
  comun: {
    error: 'Não foi possível completar. Tente novamente.'
  },
  apariencia: {
    idioma: 'Idioma',
    idiomaAyuda: 'Muda toda a interface na hora, sem reiniciar.',
    preseleccionesEq: [
      'Plano',
      'Clássica',
      'Club',
      'Dance',
      'Graves',
      'Graves e agudos',
      'Agudos',
      'Fones de ouvido',
      'Salão grande',
      'Ao vivo',
      'Festa',
      'Pop',
      'Reggae',
      'Rock',
      'Ska',
      'Suave',
      'Soft rock',
      'Techno'
    ],
    nombresTemas: {
      hub_forja_nocturna: 'Forja Noturna',
      hub_arcilla_nocturna: 'Argila Noturna',
      hub_carbono_frio: 'Carbono Frio',
      hub_titanio_industrial: 'Titânio Industrial',
      hub_cobre_oxidado: 'Cobre Oxidado',
      hub_terracota_solar: 'Terracota Solar',
      hub_arcilla_calida: 'Argila Quente',
      hub_marfil_grafito: 'Marfim Grafite',
      hub_piedra_arena: 'Arenito',
      hub_blanco_editorial: 'Branco Editorial',
      books_gabinete: 'Gabinete',
      books_oro_negro: 'Ouro Negro',
      books_cafe_nocturno: 'Café Noturno',
      books_tinta_nocturna: 'Tinta Noturna',
      books_vigilia: 'Vigília',
      books_marfil_dorado: 'Marfim Dourado',
      books_sepia_imperial: 'Sépia Imperial',
      books_pergamino: 'Pergaminho',
      books_papel_claro: 'Papel Claro',
      books_papel_sepia: 'Papel Sépia',
      selfcare_pulso_nocturno: 'Pulso Noturno',
      selfcare_esmeralda_nocturna: 'Esmeralda Noturna',
      selfcare_bosque_boreal: 'Floresta Boreal',
      selfcare_amatista_zen: 'Ametista Zen',
      selfcare_coral_abisal: 'Coral Abissal',
      selfcare_lino_carmesi: 'Linho Carmesim',
      selfcare_salvia_lino: 'Sálvia e Linho',
      selfcare_menta_cristalina: 'Menta Cristalina',
      selfcare_lavanda_calma: 'Lavanda Calma',
      selfcare_coral_amanecer: 'Coral Amanhecer',
      sound_terciopelo_borgona: 'Veludo Borgonha',
      sound_carmesi_nocturno: 'Carmesim Noturno',
      sound_crepusculo_violeta: 'Crepúsculo Violeta',
      sound_aurora_boreal: 'Aurora Boreal',
      sound_ocean_abisal: 'Oceano Abissal',
      sound_marfil_borgona: 'Marfim Borgonha',
      sound_rosa_polar: 'Rosa Polar',
      sound_glacial_azul: 'Geleira Azul',
      sound_menta_fresh: 'Menta Fresca',
      sound_cielo_coral: 'Céu Coral',
      capital_boveda_esmeralda: 'Cofre Esmeralda',
      capital_jade_nocturno: 'Jade Noturno',
      capital_oro_liquido: 'Ouro Líquido',
      capital_acero_azul: 'Aço Azul',
      capital_bronce_antiguo: 'Bronze Antigo',
      capital_papel_moneda: 'Papel Moeda',
      capital_lino_oliva: 'Linho Oliva',
      capital_banca_clara: 'Banco Claro',
      capital_arena_fiscal: 'Areia Fiscal',
      capital_perla_neutra: 'Pérola Neutra',
      vault_tinta_zafiro: 'Tinta Safira',
      vault_cobalto_nocturno: 'Cobalto Noturno',
      vault_medianoche_azul: 'Azul Meia-noite',
      vault_zafiro_profundo: 'Safira Profunda',
      vault_indigo_profundo: 'Índigo Profundo',
      vault_folio_marino: 'Fólio Marinho',
      vault_nieve_zafiro: 'Neve Safira',
      vault_papel_color: 'Papel Colorido',
      vault_bruma_clara: 'Bruma Clara',
      vault_tinta_fria: 'Tinta Fria',
      memory_cuarto_oscuro: 'Câmara Escura',
      memory_vampiro_royal: 'Vampiro Real',
      memory_sakura_nocturno: 'Sakura Noturna',
      memory_latte_cosmico: 'Latte Cósmico',
      memory_ambar_calido: 'Âmbar Quente',
      memory_album_ciruela: 'Álbum Ameixa',
      memory_rosa_polvo: 'Rosa Antigo',
      memory_violeta_suave: 'Violeta Suave',
      memory_crema_revelado: 'Creme Revelação',
      memory_malva_clara: 'Malva Clara',
      personal_oled_cian: 'Preto Puro (OLED)',
      personal_oled_hielo: 'Gelo OLED',
      personal_oled_esmeralda: 'Esmeralda OLED',
      personal_oled_amatista: 'Ametista OLED',
      personal_voltaje_azul: 'Voltagem Azul',
      personal_lima_laser: 'Lima Laser',
      personal_selva_neon: 'Selva Neon',
      personal_cyberpunk_neon: 'Cyberpunk Neon',
      personal_terminal_verde: 'Terminal Verde',
      personal_plasma_morado: 'Plasma Roxo',
      personal_neon_citrico: 'Neon Cítrico',
      personal_obsidiana_neon: 'Obsidiana Neon',
      personal_sangre_dragon: 'Sangue de Dragão',
      personal_lava_negra: 'Lava Negra',
      personal_fuego_solar: 'Fogo Solar',
      personal_magma_violeta: 'Magma Violeta',
      personal_grafito_radioactivo: 'Grafite Radioativo',
      personal_papel_oscuro: 'Papel Escuro',
      personal_eink_alto_claro: 'Tinta Alto Contraste Claro',
      personal_eink_alto_oscuro: 'Tinta Alto Contraste Escuro',
      personal_synthwave_atardecer: 'Pôr do Sol Synthwave',
      personal_oled_rubi: 'Rubi OLED',
      personal_abismo_turquesa: 'Abismo Turquesa',
      personal_fiordo_nordico: 'Fiorde Nórdico',
      personal_espresso_tostado: 'Espresso Torrado',
      personal_matcha_suave: 'Matcha Suave',
      personal_amanecer_coral: 'Amanhecer Coral',
      personal_niebla_nordica: 'Névoa Nórdica',
      personal_lavanda_editorial: 'Lavanda Editorial',
      personal_papel_perla: 'Papel Pérola'
    } as Record<string, string>
  },
  bienvenida: {
    titulo: 'Sua música, na sua melhor versão',
    subtitulo:
      'O NB Sound organiza sua biblioteca, completa capas e letras e a faz soar como merece. Tudo neste computador.',
    nombre: 'Como devemos chamar você?',
    nombreMarcador: 'Seu nome',
    carpetaTitulo: 'Tenho uma pasta com minhas músicas',
    carpetaTexto: 'O NB Sound importa a pasta inteira e acompanha o que você copiar nela depois.',
    carpetaBoton: 'Escolher a pasta',
    sueltaTitulo: 'Quero adicionar músicas avulsas',
    sueltaTexto: 'Escolha arquivos ou arraste-os para a janela quando quiser.',
    sueltaBoton: 'Adicionar músicas',
    copiaTitulo: 'Venho de outro computador',
    copiaTexto: 'Restaure um backup do NB Sound: biblioteca, playlists e histórico.',
    copiaBoton: 'Restaurar um backup',
    buscando:
      'Procurando músicas na sua pasta. Você pode continuar usando o NB Sound enquanto isso.',
    restaurada: 'Backup restaurado. O NB Sound reinicia para aplicá-lo.'
  },
  dondeVive: {
    titulo: 'Onde sua música mora',
    ayuda:
      'Se você mover a pasta, formatar ou vier de outro computador, o NB Sound a procura sozinho ao abrir. Se não encontrar, pergunta onde ela está.',
    sinCarpeta: 'Você ainda não tem pasta de música: ela é escolhida ao importar.',
    todas: (v: number) => (v === 1 ? 'Sua música está aqui.' : `Suas ${n(v)} músicas estão aqui.`),
    faltan: (faltan: number, total: number) =>
      faltan === 1
        ? `Falta 1 das suas ${n(total)} músicas.`
        : `Faltam ${n(faltan)} das suas ${n(total)} músicas.`,
    perdida: 'Sua música não está nesta pasta. Escolha onde ela está agora.',
    vacia: 'Sua biblioteca ainda não tem músicas.',
    comprobar: 'Verificar',
    elegir: 'Escolher',
    comprobado: 'Verificado: tudo está no lugar.',
    preguntaTitulo: 'Onde está sua música?',
    pregunta: (total: number) =>
      `Suas ${n(total)} músicas estavam nesta pasta, mas não estão mais lá. Se você a moveu, formatou ou veio de outro computador, diga onde ela está agora e tudo continuará como você deixou.`,
    buscar: 'Procurar minha música',
    ahoraNo: 'Agora não',
    recuperada: 'Sua música mudou de lugar e o NB Sound a encontrou sozinho.',
    ninguna: 'Nenhuma das suas músicas está lá. Tente outra pasta.'
  },
  carpetaMusica: {
    cambiar: 'Mudar',
    titulo: 'Mudar a pasta da sua música',
    misma: 'Essa já é a pasta da sua música.',
    yaEsta: (v: number) =>
      v === 1
        ? 'Sua música já está lá: o NB Sound só precisa apontar para a nova pasta.'
        : `Suas ${n(v)} músicas já estão lá: o NB Sound só precisa apontar para a nova pasta.`,
    faltan: (encontradas: number, total: number) =>
      encontradas === 0
        ? `Nenhuma das suas ${n(total)} músicas está lá. O NB Sound pode levá-las: cada uma para a mesma subpasta, e as originais são removidas ao terminar.`
        : `Estão lá ${n(encontradas)} das suas ${n(total)} músicas. O NB Sound pode levar as demais: cada uma para a mesma subpasta.`,
    mover: 'Levar minha música',
    usar: 'Usar esta pasta',
    otra: 'Escolher outra',
    parcial: (encontradas: number, total: number) =>
      `Estão lá ${n(encontradas)} das suas ${n(total)} músicas. As demais não poderão tocar até estarem nessa pasta.`,
    usarSinMover: 'Usar sem mover',
    usarSinMoverAviso:
      'Se você não mover a música, as que não estiverem na nova pasta não poderão tocar até que você as leve.',
    moviendo: (hechas: number, total: number) => `Levando sua música… ${n(hechas)} de ${n(total)}`,
    hecho: 'A pasta da sua música agora é a nova.',
    movidas: (v: number) =>
      v === 1
        ? 'Uma música movida para a nova pasta.'
        : `${n(v)} músicas movidas para a nova pasta.`,
    fallo:
      'Não foi possível levar sua música (espaço, permissões?). Tudo voltou ao lugar e a pasta não mudou.',
    dentro: 'A nova pasta não pode estar dentro da atual, nem o contrário.'
  },
  descubrir: {
    titulo: (que: string) => `Para o que você pediu: ${que}`,
    sinAnalisis:
      'Ainda não há músicas analisadas. Elas são analisadas sozinhas em segundo plano depois de importadas.',
    nada: 'Nenhuma música combina o suficiente com o que você pediu.',
    intenciones: {
      triste: 'triste',
      alegre: 'alegre',
      fiesta: 'para festa',
      entrenar: 'para treinar',
      concentrarse: 'para se concentrar',
      tranquila: 'tranquila',
      nocturna: 'noturna',
      intensa: 'intensa',
      suave: 'suave',
      rapida: 'rápida',
      lenta: 'lenta'
    },
    secciones: {
      masFiesteras: 'Mais festeiras',
      masBailables: 'Mais dançantes',
      masRapidas: 'Mais rápidas',
      energiaAlta: 'Energia alta',
      masMelancolicas: 'Mais melancólicas',
      tristesSuaves: 'Tristes mas suaves',
      tristesConEnergia: 'Tristes com mais energia',
      masIntensas: 'Mais intensas',
      ritmoAlto: 'Ritmo alto',
      energiaParaMoverse: 'Energia para se mexer',
      masEnfocadas: 'Mais focadas',
      tranquilasParaTrabajar: 'Tranquilas para trabalhar',
      bajaDistraccion: 'Pouca distração',
      masNocturnas: 'Mais noturnas',
      oscurasYCalmadas: 'Escuras e calmas',
      suavesDeNoche: 'Suaves à noite',
      masTranquilas: 'Mais tranquilas',
      suavesParaBajarRitmo: 'Suaves para desacelerar',
      paraLevantarAnimo: 'Para levantar o ânimo',
      alegresYLigeras: 'Alegres e leves',
      masSuaves: 'Mais suaves',
      bajaEnergia: 'Pouca energia',
      masLentas: 'Mais lentas',
      bajaVelocidad: 'Andamento baixo',
      seleccionSugerida: 'Seleção sugerida'
    } as Record<string, string>
  },
  agregados: {
    ayuda:
      'Funções grandes e opcionais. São baixadas com um clique das publicações do NB Sound (os modelos de letras, do seu repositório público numa versão fixa e verificada), e removê-las libera o espaço na hora.',
    nombres: {
      karaoke: 'Karaokê',
      analisis: 'Análise musical',
      textoDj: 'Pedidos ao DJ com suas palavras',
      aceleracion: 'Aceleração por GPU',
      whisperTiny: 'Letras: modelo Tiny',
      whisperBase: 'Letras: modelo Base',
      whisperSmall: 'Letras: modelo Small',
      whisperMedium: 'Letras: modelo Medium',
      whisperLargeV3Turbo: 'Letras: modelo Large v3 Turbo',
      vozEsEs1: 'Locutor: espanhol da Espanha 1',
      vozEsEs2: 'Locutor: espanhol da Espanha 2',
      vozEsEs3: 'Locutor: espanhol da Espanha 3',
      vozEsMx1: 'Locutor: espanhol do México 1',
      vozEsMx2: 'Locutor: espanhol do México 2',
      vozEnUs1: 'Locutor: inglês dos Estados Unidos 1',
      vozEnUs2: 'Locutor: inglês dos Estados Unidos 2',
      vozEnUs3: 'Locutor: inglês dos Estados Unidos 3',
      vozEnUs4: 'Locutor: inglês dos Estados Unidos 4',
      vozEnUs5: 'Locutor: inglês dos Estados Unidos 5',
      vozEnGb1: 'Locutor: inglês do Reino Unido 1',
      vozEnGb2: 'Locutor: inglês do Reino Unido 2',
      vozEnGb3: 'Locutor: inglês do Reino Unido 3',
      vozPtBr1: 'Locutor: português do Brasil 1',
      vozPtBr2: 'Locutor: português do Brasil 2',
      vozPtBr3: 'Locutor: português do Brasil 3',
      vozPtPt1: 'Locutor: português de Portugal 1',
      traduccionBasica: 'Tradução de letras: básica',
      traduccionAmplia: 'Tradução de letras: mais idiomas',
      traduccionMadlad: 'Tradução de letras: MADLAD-400',
      significado: 'Letras: busca por significado',
      notas: 'Modo músico: leitura de notas',
      voces: 'Quem canta: distinguir as vozes'
    },
    descripciones: {
      karaoke:
        'Separa a voz de qualquer música para cantá-la e prepara os instrumentais para o celular e o DJ.',
      analisis:
        'Reconhece o humor, a dançabilidade e o estilo de cada música para as playlists inteligentes e o DJ.',
      textoDj: 'Entende o que você pede ao DJ com suas próprias palavras.',
      aceleracion:
        'Deixa o karaokê e a análise várias vezes mais rápidos com a placa de vídeo NVIDIA. Vale ao abrir o NB Sound de novo.',
      whisperTiny:
        'Sincroniza e escreve letras palavra por palavra neste computador. O mais rápido e o menos preciso: para computadores modestos.',
      whisperBase:
        'Sincroniza e escreve letras palavra por palavra. Rápido, um pouco mais preciso.',
      whisperSmall:
        'Sincroniza e escreve letras palavra por palavra. O equilíbrio recomendado entre precisão e tempo.',
      whisperMedium:
        'Sincroniza e escreve letras palavra por palavra com muita precisão. Lento e pesado: para computadores potentes.',
      whisperLargeV3Turbo:
        'Sincroniza e escreve letras palavra por palavra com a maior precisão. Ocupa cerca de 3 GB e precisa de muita memória: para computadores potentes.',
      vozEsEs1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEsEs2: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEsEs3: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEsMx1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEsMx2: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnUs1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnUs2: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnUs3: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnUs4: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnUs5: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnGb1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnGb2: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozEnGb3: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozPtBr1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozPtBr2: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozPtBr3: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      vozPtPt1: 'Uma voz local para o locutor da rádio. É baixada uma vez e fala sem conexão.',
      traduccionBasica:
        'Traduz as letras entre espanhol, inglês, português e outras línguas românicas.',
      traduccionAmplia: 'Adiciona a tradução de muitos outros idiomas (alemão, russo, japonês…).',
      traduccionMadlad: 'Um único modelo grande para mais de 400 idiomas. Mais lento e pesado.',
      significado:
        'Encontra músicas pelo que contam suas letras e as agrupa por temas, em mais de 50 idiomas.',
      notas: 'Escreve a partitura e a tablatura de cada instrumento das suas músicas.',
      voces:
        'Distingue as vozes de cada canção para saber quem canta cada parte, nos créditos e no Show.'
    },
    tamano: (megas: number) => `${megas} MB`,
    instalar: (megas: number) => `Instalar (${megas} MB)`,
    descargando: (porcentaje: number) => `Baixando ${porcentaje}%`,
    instalado: 'Instalado',
    actualizar: 'Atualizar',
    quitar: 'Remover',
    noDisponible: 'Não disponível neste computador',
    ofertaNecesita: (megas: number) =>
      `Precisa de um complemento de ${megas} MB. É baixado uma vez e você pode continuar ouvindo enquanto isso.`,
    ofertaSigue: 'você pode continuar ouvindo',
    ofertaLista: 'Instalado. Toque no microfone para preparar esta música.',
    cerrar: 'Fechar',
    recomendado: (gpu: string) => `Recomendado: seu computador tem ${gpu}.`,
    gpus: {
      cuda: 'uma placa NVIDIA'
    },
    sinConexion: 'Ative os serviços on-line em «Privacidade e serviços on-line» para baixá-lo.',
    errores: {
      NETWORK_FAILURE:
        'O download foi interrompido. Ao tocar em Instalar de novo, ele continua de onde parou.',
      INTEGRITY_MISMATCH: 'O arquivo baixado não é o esperado e foi descartado. Tente novamente.',
      STORAGE_FAILURE: 'Não há espaço ou não foi possível gravar no disco.',
      NETWORK_DISABLED:
        'Ative os serviços on-line em «Privacidade e serviços on-line» para baixá-lo.'
    } as Record<string, string>,
    error: 'Não foi possível instalar. Tente novamente.'
  },
  actualizacion: {
    buscar: 'Procurar atualizações',
    buscando: 'Procurando',
    alDia: 'Você tem a versão mais recente.',
    disponible: (v: string) => `O NB Sound ${v} está disponível.`,
    instalar: 'Instalar e reiniciar',
    instalando: 'Instalando. O NB Sound vai fechar e abrir sozinho; pode levar alguns minutos.',
    descargando: (n: number) => `Baixando: ${n}%. O NB Sound vai reiniciar sozinho.`,
    sinConexion:
      'Ative os serviços on-line em «Privacidade e serviços on-line» para procurar atualizações.',
    noDisponible:
      'Esta instalação é atualizada pelo gerenciador de pacotes do sistema ou baixando a nova versão.',
    firma: 'O download não traz a assinatura do NB Sound, então não foi instalado.',
    administrada: 'Esta instalação é atualizada pelo NB Hub.',
    error: 'Não foi possível conectar. Tente novamente mais tarde.'
  },
  copia: {
    titulo: 'Backup',
    ayuda:
      'Guarda sua biblioteca, playlists, histórico, capas e sua foto em um único arquivo. Não inclui a música nem suas chaves.',
    crear: 'Criar um backup agora',
    creando: 'Criando o backup',
    creada: (megas: string, portadas: number) =>
      `Backup salvo: ${megas} MB, com ${portadas === 1 ? '1 capa' : `${portadas} capas`}.`,
    restaurar: 'Restaurar um backup',
    confirmarTitulo: 'Restaurar um backup?',
    confirmarTexto:
      'Sua biblioteca atual será substituída pela do backup ao reiniciar o NB Sound. A atual fica guardada, caso seja preciso voltar. Sua música não é tocada.',
    elegirCopia: 'Escolher o backup',
    cancelar: 'Cancelar',
    pendiente: 'O backup está pronto. Será aplicado ao reiniciar o NB Sound.',
    reiniciar: 'Reiniciar agora',
    errorFormato: 'Este arquivo não é um backup desta versão do NB Sound.',
    errorNueva:
      'O backup é de uma versão mais nova do NB Sound. Atualize o aplicativo para restaurá-lo.',
    errorDanada: 'O backup está danificado ou incompleto.',
    error: 'Não foi possível completar. Tente novamente.',
    automaticas: 'Backups automáticos',
    conflicto:
      'A frequência foi alterada em outro controle. Mostramos o valor salvo; escolha de novo se quiser mudar.',
    frecuencias: { 0: 'Nunca', 1: 'Todo dia', 7: 'Toda semana', 30: 'Todo mês' } as Record<
      number,
      string
    >,
    carpeta: 'Pasta dos backups',
    sinCarpeta: 'Escolha uma pasta para que sejam feitos.',
    elegirCarpeta: 'Escolher pasta',
    ultima: (fecha: string) => `Último backup: ${fecha}`,
    ninguna: 'Nenhum backup foi feito ainda.'
  },
  edicion: {
    tituloPista: 'Editar dados da música',
    tituloAlbum: 'Editar dados do álbum',
    ayuda:
      'São salvos na sua biblioteca e, se possível, no arquivo. As playlists e o celular continuam reconhecendo a música.',
    titulo: 'Título',
    artista: 'Artista',
    album: 'Álbum',
    albumAyuda: 'Vazio se não pertence a nenhum álbum.',
    numero: 'Número da faixa',
    anio: 'Ano',
    genero: 'Gênero',
    guardar: 'Salvar',
    cancelar: 'Cancelar',
    invalido:
      'Revise os dados: título e artista não podem ficar vazios, o número da faixa vai de 1 a 999 e o ano de 1000 a 9999.',
    sinArchivo: 'O arquivo desta música não foi encontrado.',
    fallo: 'Não foi possível salvar. Tente novamente.'
  },
  privacidad: {
    privacidadAyuda:
      'O NB Sound funciona sem conexão. Cada serviço só é usado se você o ativar, e só recebe o que está indicado.',
    conexion: 'Usar serviços on-line',
    conexionAyuda: 'Desativado, nada sai deste computador, seja qual for o ajuste de cada serviço.',
    servicios: {
      acoustId: {
        nombre: 'Reconhecimento por impressão acústica',
        envia:
          'A impressão acústica de cada música e sua duração, para reconhecê-la. Nunca o áudio.'
      },
      musicBrainz: {
        nombre: 'Catálogo musical aberto',
        envia:
          'Título, artista e álbum, ou o identificador que o reconhecimento acústico devolveu, para completar os dados.'
      },
      coverArtArchive: {
        nombre: 'Arquivo aberto de capas',
        envia: 'O identificador do álbum no catálogo musical, para baixar a capa.'
      },
      itunes: {
        nombre: 'Loja de música online',
        envia: 'Título e artista, para confirmar a música e procurar capas.'
      },
      lrclib: {
        nombre: 'Letras sincronizadas online',
        envia: 'Título, artista, álbum e duração, para procurar a letra sincronizada.'
      },
      lyricsOvh: {
        nombre: 'Letras online (alternativa)',
        envia:
          'Título e artista, para procurar a letra se o serviço de letras sincronizadas não tiver.'
      },
      wikipedia: {
        nombre: 'Enciclopédia livre',
        envia: 'O nome do artista, para procurar a foto dele.'
      },
      theAudioDb: {
        nombre: 'Base de dados musical comunitária',
        envia: 'O nome do artista e do álbum, para procurar capas e imagens do artista.'
      },
      radioBrowser: {
        nombre: 'Diretório aberto de rádios',
        envia:
          'O que você pesquisa em Rádio ao vivo (texto, país ou estilo), para listar rádios AM, FM e de internet.'
      },
      radioEnVivo: {
        nombre: 'Rádios ao vivo',
        envia:
          'A conexão com a rádio que você escolhe, para ouvi-la. Cada rádio é um servidor diferente e vê o seu endereço IP.'
      },
      actualizaciones: {
        nombre: 'Atualizações do NB Sound',
        envia:
          'A versão instalada e o sistema, ao servidor de versões, só quando você procura uma versão nova em Sobre.'
      }
    },
    iaAyuda:
      'Opcional. Quando duas versões de uma música empatam, um modelo de linguagem escolhe entre elas usando sua própria conta. Só recebe os dados da música e dos candidatos, nunca o áudio.',
    iaActiva: 'Desempatar com IA',
    iaSinConexion: 'Ative antes os serviços on-line em «Privacidade e serviços on-line».',
    proveedor: 'Provedor',
    proveedores: { anthropic: 'Anthropic (Claude)', openai: 'OpenAI' },
    modelo: 'Modelo',
    modeloAyuda: 'Deixe vazio para usar o padrão.',
    clave: 'Chave de API',
    claveGuardada: 'Salva no chaveiro do sistema.',
    claveNueva: 'Cole sua chave aqui',
    guardarClave: 'Salvar chave',
    olvidarClave: 'Esquecer chave',
    sinLlavero:
      'Este sistema não tem chaveiro de senhas, então nenhuma chave pode ser salva. O NB Sound nunca a guarda em um arquivo.',
    noGuardado: 'Não foi possível salvar. Tente novamente.',
    acoustId: {
      titulo: 'Conta do AcoustID',
      sinConectar:
        'Conecte-a para reconhecer músicas pelo som. É gratuita e você aprova em acoustid.org.',
      conectada: 'Conectada. As músicas sem dados são reconhecidas pelo som.',
      rechazada: 'O AcoustID não aceita mais esta conexão. Conecte-a de novo.',
      apagado: 'Ative este serviço para conectar sua conta.',
      conectar: 'Conectar',
      reconectar: 'Conectar de novo',
      desconectar: 'Desconectar',
      cancelar: 'Cancelar',
      esperando: (codigo: string) =>
        `Aprove a conexão no seu navegador. Confira se o código é ${codigo}.`,
      siNoAbre: 'Se não abriu, acesse:',
      noSalio: {
        rechazado: 'A conexão não foi aprovada.',
        caducado: 'O código expirou. Tente de novo.',
        error: 'Não foi possível falar com o AcoustID. Tente de novo.'
      }
    }
  },
  inteligentes: {
    nueva: 'Nova inteligente',
    editar: 'Editar regra',
    crearParaMi: 'Criar para mim',
    creadasParaTi: (v: number) =>
      v === 0
        ? 'Suas playlists já estavam em dia com sua música'
        : v === 1
          ? '1 playlist nova ou atualizada com sua música'
          : `${n(v)} playlists novas ou atualizadas com sua música`,
    creandoParaMi: 'Preparando playlists',
    ayuda:
      'Atualiza-se sozinha sempre que você importa música, marca favoritas ou ouve músicas que cumprem estas condições.',
    animo: 'Humor',
    cualquierAnimo: 'Qualquer',
    animos: {
      energetica: 'Energética',
      tranquila: 'Tranquila',
      bailable: 'Dançante',
      triste: 'Triste',
      nocturna: 'Noturna',
      entrenamiento: 'Para treinar',
      concentracion: 'Para se concentrar',
      fiesta: 'Para festa',
      feliz: 'Alegre',
      relajada: 'Relaxada',
      intensa: 'Intensa'
    } as Record<string, string>,
    bpmMin: 'BPM mínimo',
    bpmMax: 'BPM máximo',
    energiaMin: 'Energia mínima (0 a 100%)',
    energiaMax: 'Energia máxima (0 a 100%)',
    instrumental: 'Instrumental de karaokê',
    instrumentalOpciones: {
      cualquiera: 'Qualquer',
      con: 'Só com instrumental pronto',
      sin: 'Só sem instrumental'
    },
    soloFavoritas: 'Só músicas favoritas',
    reproduccionesMin: 'Mínimo de reproduções',
    reproduccionesMax: 'Máximo de reproduções',
    frecuencia: 'Última escuta',
    frecuenciaOpciones: {
      cualquiera: 'A qualquer momento',
      reciente: 'Ouvidas nos últimos dias',
      olvidada: 'Sem ouvir há dias'
    },
    dias: 'Dias',
    anioMin: 'Ano de',
    anioMax: 'Ano até',
    genero: 'Gênero contém',
    orden: 'Ordenar por',
    ordenes: {
      recientes: 'Adicionadas mais recentes',
      masEscuchadas: 'Mais ouvidas',
      menosEscuchadas: 'Menos ouvidas',
      ultimaEscuchaAsc: 'Há mais tempo sem tocar',
      bpmAsc: 'BPM do menor ao maior',
      bpmDesc: 'BPM do maior ao menor',
      energiaDesc: 'Maior energia',
      tituloAsc: 'Título (A a Z)'
    },
    limite: 'Máximo de músicas',
    invalida: 'Revise os intervalos: o mínimo não pode passar do máximo.'
  },

  resumenEscucha: {
    titulo: 'Resumo local de escuta',
    sub: 'Sua atividade por mês, por ano ou em todo o histórico, sem sair do computador.',
    todo: 'Todo o histórico',
    exportar: 'Exportar cartão SVG',
    exportando: 'Exportando…',
    exportada: 'Cartão salvo.',
    radarTitulo: 'Radar de humores',
    radarSub: 'Média das músicas ouvidas no período.',
    ejes: {
      energia: 'Energia',
      bailable: 'Dançante',
      alegre: 'Alegre',
      calma: 'Calma',
      nocturna: 'Noturna',
      melancolica: 'Melancólica'
    },
    diasSemana: ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom'],
    mesesTitulo: 'Mês a mês',
    mesesSub: 'Quanta música você ouviu em cada mês. Toque em um para vê-lo dia a dia.',
    celdaMes: (mes: string, escuchas: number) =>
      `${mes} · ${escuchas} ${escuchas === 1 ? 'escuta' : 'escutas'}`,
    calendarioTitulo: 'Seu mês, dia a dia',
    calendarioSub: 'Quanta música você ouviu em cada dia do mês.',
    celdaDia: (dia: number, escuchas: number) =>
      `Dia ${dia} · ${escuchas} ${escuchas === 1 ? 'escuta' : 'escutas'}`,
    reproduccionesPeriodo: (v: number) => `${n(v)} ${v === 1 ? 'reprodução' : 'reproduções'}`,
    meses: {
      '01': 'Jan',
      '02': 'Fev',
      '03': 'Mar',
      '04': 'Abr',
      '05': 'Mai',
      '06': 'Jun',
      '07': 'Jul',
      '08': 'Ago',
      '09': 'Set',
      '10': 'Out',
      '11': 'Nov',
      '12': 'Dez'
    } as Record<string, string>
  },

  copiaDispositivo: {
    titulo: 'Copiar para um cartão ou pendrive',
    ayuda:
      'Exporta sua música com nomes válidos para FAT32/exFAT, capa incorporada e arquivo de lista .m3u8.',
    origen: 'O que copiar',
    origenes: {
      biblioteca: 'A biblioteca inteira',
      favoritas: 'Minhas músicas favoritas',
      playlist: 'Uma playlist'
    },
    playlist: 'Playlist a copiar',
    sinPlaylists: 'Ainda não há playlists criadas.',
    estructura: 'Estrutura de pastas',
    estructuras: {
      artistaAlbum: 'Artista / Álbum / 01 - Música',
      artista: 'Artista / 01 - Música',
      plana: 'Tudo em uma pasta (Artista - Música)'
    },
    incrustarPortada: 'Incorporar capa e etiquetas nas cópias',
    convertirWav: 'Converter para WAV PCM (16 bits, 44,1 kHz) para máxima compatibilidade',
    botonCopiar: 'Escolher pasta e copiar',
    copiando: 'Copiando para o dispositivo…',
    resumen: (copiadas: number, omitidas: number, mb: string, m3u: string | null) =>
      `${n(copiadas)} ${copiadas === 1 ? 'faixa copiada' : 'faixas copiadas'}${omitidas > 0 ? `, ${n(omitidas)} já existentes` : ''} (${mb} MB)${m3u ? ` · ${m3u}` : ''}.`,
    error: 'Não foi possível completar a cópia para o dispositivo.'
  },

  modoFiesta: {
    titulo: 'Modo Festa',
    ayuda:
      'Seus convidados escaneiam um código e sugerem músicas pelo navegador, sem instalar nada.',
    interruptor: 'Ativar o Modo Festa',
    interruptorAyuda:
      'Só funciona enquanto está ativado. Ao desativar, a porta é fechada e as sessões são apagadas.',
    qrEtiqueta: 'Código QR para entrar no Modo Festa',
    urlEtiqueta: 'Link para convidados na mesma rede:',
    copiarEnlace: 'Copiar link',
    enlaceCopiado: 'Link copiado',
    regenerarQr: 'Trocar QR',
    automatico: 'Pôr sugestões na fila automaticamente',
    automaticoAyuda:
      'Se estiver desativado, você aprova ou descarta cada sugestão antes que ela vá para a fila.',
    sugerenciasTitulo: 'Sugestões dos convidados',
    sinSugerencias: 'Ainda não enviaram sugestões.',
    porInvitado: (alias: string) => `Sugerida por ${alias}`,
    enCola: 'Na fila',
    aceptar: 'Aceitar',
    descartar: 'Descartar',
    bloquear: 'Bloquear convidado',
    bloqueados: (v: number) =>
      `${v} ${v === 1 ? 'convidado bloqueado' : 'convidados bloqueados'} nesta sessão`
  },

  duplicados: {
    titulo: 'Músicas duplicadas',
    descripcion:
      'Cópias que o NB Sound separou porque você já tinha a música. Não aparecem nem vão para o celular, e o arquivo continua no lugar.',
    sinDuplicados: 'Não há cópias separadas.',
    encontrados: (v: number, megas: number) =>
      v === 1 ? `1 cópia separada (${n(megas)} MB)` : `${n(v)} cópias separadas (${n(megas)} MB)`,
    limpiar: 'Limpar duplicadas',
    buscar: 'Procurar duplicadas',
    buscando: 'Procurando cópias…',
    apartadas: (v: number) =>
      v === 0
        ? 'Não há cópias novas na sua biblioteca.'
        : v === 1
          ? '1 cópia separada: já não aparece na sua biblioteca.'
          : `${n(v)} cópias separadas: já não aparecem na sua biblioteca.`,
    confirmarTitulo: 'Limpar músicas duplicadas?',
    confirmarPregunta: (v: number) =>
      v === 1
        ? '1 cópia será removida da biblioteca. A música original não é tocada.'
        : `${n(v)} cópias serão removidas da biblioteca. A música original não é tocada.`,
    borrarArchivos: 'Mover também os arquivos para a lixeira',
    purgarBtn: 'Limpar',
    cancelar: 'Cancelar',
    purgadas: (v: number) =>
      v === 1 ? '1 cópia removida da biblioteca' : `${n(v)} cópias removidas da biblioteca`,
    error: 'Não foi possível limpar as cópias.'
  },

  buscar: {
    bienvenida: {
      titulo: 'Peça à sua biblioteca',
      descripcion:
        'Digite um título, um artista, um trecho da letra ou o que você está com vontade de ouvir. Experimente uma destas:'
    },
    ideas: [
      'Músicas alegres para começar o dia',
      'Algo tranquilo para cozinhar',
      'Música para me concentrar',
      'Faixas enérgicas para a academia',
      'Algo triste para uma noite de chuva',
      'Música para festa',
      'Músicas suaves para ler',
      'Para dirigir à noite',
      'Algo chill para relaxar',
      'Faixas intensas e potentes',
      'Dançantes para limpar a casa',
      'Músicas lentas e românticas',
      'Música escura e noturna',
      'Rápidas para correr',
      'Nostalgia para a tarde',
      'Para estudar sem distrações'
    ]
  },
  karaokeConsola: {
    noPreparado: 'Preparar o karaokê desta música',
    titulo: 'Karaokê',
    subtitulo:
      'Cante qualquer música da sua biblioteca. A voz é separada neste computador, sem internet.',
    abrir: 'Abrir o console de karaokê',
    motorNoInstalado: 'Falta o complemento de karaokê',
    motorExplicacion: 'É o que tira a voz das músicas. É baixado uma vez e funciona sem conexão.',
    instalar: 'Instalar o complemento',
    ahora: 'Tocando agora',
    nadaSonando: 'Toque uma música para cantá-la.',
    lista: 'Pronta para cantar',
    noLista: 'Não preparada',
    preparandoEsta: (pct: number) => `Preparando · ${pct}%`,
    cantar: 'Cantar agora',
    dejarDeCantar: 'Voltar à original',
    prepararPistaActual: 'Preparar esta música',
    enPreparacion: 'Em preparação',
    enEspera: 'Na espera',
    fallidas: (v: number) =>
      v === 1 ? '1 música não pôde ser preparada.' : `${v} músicas não puderam ser preparadas.`,
    yMas: (v: number) => (v === 1 ? 'E mais 1 depois.' : `E mais ${v} depois.`),
    siguePorSuCuenta:
      'São preparadas uma após a outra enquanto você ouve. Se você fechar o NB Sound, ele continua de onde parou ao abrir de novo.',
    sinPendientes: 'Nada em preparação. Você pode continuar ouvindo enquanto são preparadas.',
    repertorio: 'Seu repertório',
    listas: (v: number) =>
      v === 1 ? '1 música pronta para cantar' : `${n(v)} músicas prontas para cantar`,
    verListas: 'Ver na biblioteca',
    prepararFavoritas: 'Preparar minhas favoritas',
    prepararPlaylist: 'Preparar uma playlist',
    elegirPlaylist: 'Playlist a preparar',
    prepararBiblioteca: 'Preparar toda a biblioteca',
    confirmarBiblioteca:
      'Preparar o karaokê de toda a biblioteca pode levar horas ou dias e ocupar bastante espaço em disco. Continua em segundo plano e pode ser pausado ou cancelado. Começar?',
    bibliotecaEnCola: (v: number) =>
      v === 0
        ? 'Toda a biblioteca já está pronta ou a caminho.'
        : `${musicas(v)} em preparação. Você pode continuar ouvindo.`,
    pausar: 'Pausar',
    reanudar: 'Retomar',
    pausada: 'Em pausa. O pendente continua na fila.',
    cancelarTodo: 'Cancelar a preparação',
    reintentar: 'Tentar de novo',
    playlistEnCola: (v: number) =>
      v === 0
        ? 'Essa playlist já está pronta ou a caminho.'
        : `${musicas(v)} em preparação. Você pode continuar ouvindo.`
  },
  letrasConsola: {
    titulo: 'Letras',
    subtitulo:
      'Sincroniza as letras palavra por palavra, ou as escreve a partir da música se não houver. Tudo acontece neste computador, com a música original.',
    abrir: 'Abrir o console de letras',
    sinModelo: 'Falta um modelo de letras',
    sinModeloExplicacion:
      'É o que escuta a música para situar cada palavra. É baixado uma vez e funciona sem conexão.',
    instalarModelo: 'Escolher um modelo',
    modelo: 'Modelo ativo',
    modelos: {
      tiny: 'Tiny: o mais rápido',
      base: 'Base: rápido',
      small: 'Small: equilibrado',
      medium: 'Medium: muito preciso',
      largeV3Turbo: 'Large v3 Turbo: o mais preciso'
    },
    cambiarModeloNota: 'Trocar de modelo não refaz o que já está preparado. Para isso, "Refazer".',
    ahora: 'Tocando agora',
    nadaSonando: 'Toque uma música para preparar a letra.',
    estados: {
      palabra: 'Sincronizada por palavra',
      linea: 'Sincronizada por linha',
      sinPreparar: 'Não preparada',
      instrumental: 'Instrumental: sem letra',
      corregida: 'Corrigida por você'
    },
    origen: {
      proveedor: 'Letra de um serviço de letras',
      transcripcion: 'Letra escrita a partir da música',
      usuario: 'Letra escrita por você'
    },
    preparandoEsta: (pct: number) => `Preparando · ${pct} %`,
    preparar: 'Preparar esta letra',
    rehacer: 'Refazer com o modelo ativo',
    refinar: 'Afinar os tempos por palavra',
    corregir: 'Corrigir a letra',
    corregirAyuda:
      'Uma linha por linha, na mesma ordem. Cada linha mantém seu momento; as palavras que você mudar perdem o tempo próprio.',
    guardarCorreccion: 'Salvar a correção',
    cancelarCorreccion: 'Cancelar',
    corregidaGuardada: 'Correção salva. Nenhuma preparação automática a substitui.',
    borrar: 'Apagar o que foi preparado',
    borrada: 'O que foi preparado foi apagado. A letra original continua.',
    pegar: 'Colar a letra',
    pegarAyuda:
      'Cole a letra encontrada em outro lugar, em texto simples ou LRC. Ela é salva como está e o modelo ativo situa cada palavra no áudio sem mudar o seu texto.',
    formato: 'Formato',
    formatoPlana: 'Texto simples',
    formatoLrc: 'LRC',
    guardarPegada: 'Salvar e sincronizar',
    pegadaGuardada: 'Letra salva. Sincronizando palavra por palavra.',
    pegadaLrcInvalida: 'Nenhuma linha com tempo [mm:ss] foi encontrada. Tente como texto simples.',
    confirmarRehacerTuyo:
      'Esta letra é sua. Refazê-la volta a situar suas palavras no áudio e mantém o seu texto; os tempos que você ajustou são recalculados. Continuar?',
    confirmarRehacerCorregida:
      'Você corrigiu esta letra. Refazê-la substitui sua correção pelo que o modelo preparar. Continuar?',
    enPreparacion: 'Em preparação',
    enEspera: 'Na fila',
    operaciones: {
      auto: 'Preparar',
      generar: 'Escrever',
      sincronizar: 'Sincronizar',
      refinar: 'Afinar',
      regenerar: 'Refazer'
    },
    yMas: (v: number) => (v === 1 ? 'E mais 1 depois.' : `E mais ${n(v)} depois.`),
    siguePorSuCuenta:
      'São preparadas uma de cada vez com prioridade baixa. Se você fechar o NB Sound, continua de onde parou.',
    sinPendientes: 'Nada em preparação.',
    pausar: 'Pausar',
    reanudar: 'Retomar',
    pausada: 'Em pausa. O pendente continua na fila.',
    nombresModelo: {
      tiny: 'Tiny',
      base: 'Base',
      small: 'Small',
      medium: 'Medium',
      largeV3Turbo: 'Large v3 Turbo'
    },
    hechaCon: (modelo: string) => `Feita com ${modelo}`,
    porModelo: 'Por modelo',
    deModelo: (modelo: string, v: number) =>
      `${modelo}: ${v === 1 ? '1 letra' : `${v.toLocaleString('pt')} letras`}`,
    rehacerModelo: 'Refazer as deste modelo',
    elegirModeloRehacer: 'Modelo cujas letras refazer',
    confirmarRehacerModelo: (modelo: string, v: number, activo: string) =>
      `${v === 1 ? 'A letra feita' : `As ${v.toLocaleString('pt')} letras feitas`} com ${modelo} serão refeitas com ${activo}, inclusive as sincronizadas palavra por palavra. As que você corrigiu não mudam. Continuar?`,
    cancelarTodo: 'Esvaziar a fila',
    cancelar: 'Tirar da fila',
    fallidas: (v: number) =>
      v === 1 ? '1 música não pôde ser preparada.' : `${n(v)} músicas não puderam ser preparadas.`,
    reintentar: 'Tentar de novo',
    preparadas: 'Preparadas',
    listas: (v: number) => (v === 1 ? '1 letra preparada' : `${n(v)} letras preparadas`),
    instrumentales: (v: number) => (v === 1 ? '1 instrumental' : `${n(v)} instrumentais`),
    prepararFavoritas: 'Preparar minhas favoritas',
    prepararPlaylist: 'Preparar uma playlist',
    elegirPlaylist: 'Playlist a preparar',
    prepararBiblioteca: 'Preparar toda a biblioteca',
    confirmarBiblioteca:
      'Preparar toda a biblioteca pode levar horas ou dias conforme o modelo. Continua em segundo plano e pode ser pausado. Começar?',
    enCola: (v: number) =>
      v === 0
        ? 'Já estavam preparadas ou a caminho.'
        : `${v === 1 ? '1 música' : `${n(v)} músicas`} em preparação.`,
    error: 'Não foi possível concluir. Tente de novo.'
  },
  modoSeguroAjustes: {
    titulo: 'Modo seguro',
    ayuda:
      'Cobre as palavras que você escolher enquanto tocam, com a letra sincronizada de cada música. É decidido neste computador com regras fixas: nada é enviado a lugar nenhum.',
    categoriasTitulo: 'O que cobrir',
    categorias: {
      groserias: 'Palavrões',
      insultos: 'Insultos',
      sexual: 'Conteúdo sexual',
      drogas: 'Drogas',
      violencia: 'Violência',
      religion: 'Expressões religiosas',
      personalizada: 'Minhas palavras'
    },
    ocultarEnLetras: 'Ocultar também na letra',
    ocultarEnLetrasAyuda: 'As palavras cobertas aparecem como pontos na vista da letra.',
    suaves: 'Incluir palavras leves',
    suavesAyuda: 'Insultos e palavrões leves, das categorias escolhidas.',
    formasAyuda: 'O singular e o plural de cada palavra são cobertos igual.',
    regionesTitulo: 'Gíria regional',
    regionesAyuda:
      'Palavras ofensivas em um país e comuns em outro. Ative as de onde vem a sua música.',
    regionesTodas: 'Todas',
    regionesNinguna: 'Nenhuma',
    regiones: {
      mexico: 'México',
      centroamerica: 'América Central',
      caribe: 'Caribe (Porto Rico, República Dominicana, Cuba)',
      colombia: 'Colômbia',
      venezuela: 'Venezuela',
      peru: 'Peru',
      chile: 'Chile',
      rioplatense: 'Rio da Prata (Argentina, Uruguai)',
      espana: 'Espanha',
      brasil: 'Brasil',
      portugal: 'Portugal',
      anglosajona: 'Inglês britânico e americano'
    },
    propias: 'Minhas palavras ou expressões',
    propiasAyuda: 'Uma por linha. Um asterisco no final cobre também o que começa igual.',
    excepciones: 'Nunca cobrir',
    excepcionesAyuda: 'Uma por linha. Vence as categorias e as suas palavras.',
    efecto: 'Como cobrir',
    efectos: {
      silencio: 'Silêncio',
      atenuar: 'Baixar o volume',
      pitido: 'Bipe'
    },
    atenuacion: 'Quanto baixa',
    atenuacionValor: (db: number) => `${db} dB`,
    usarInstrumental: 'Se houver instrumental preparado, tocá-lo em vez de cobrir',
    usarInstrumentalAyuda: 'Durante a palavra coberta toca a música sem voz, em vez de um vazio.',
    estricto: 'Com o karaokê, cobrir também o instrumental',
    estrictoAyuda: 'Caso fiquem restos de voz ao separar. Recomenda-se deixar ativado.',
    lineaCompleta: 'Se uma palavra não tiver tempo próprio, cobrir a linha inteira',
    sinPreparar: 'Músicas sem letra preparada',
    sinPrepararOpciones: {
      omitir: 'Pular',
      originalConAviso: 'Tocar sem filtro, avisando',
      pausarYPreparar: 'Pausar e preparar a letra'
    },
    sinPrepararAyuda: 'Pular é o mais seguro: nada toca sem filtro sem você saber.',
    recordar: 'Lembrar "em todas as músicas" ao abrir o NB Sound de novo',
    limite:
      'O filtro depende da letra e dos tempos: se uma palavra não está na letra ou não pôde ser situada, ela toca. A cobertura de cada música aparece no escudo da barra.',
    guardado: 'Salvo'
  },
  karaokeAjustes: {
    titulo: 'Karaokê',
    ayuda: 'Como o karaokê se comporta quando você o deixa ativado para todas as músicas.',
    sinInstrumental: 'Músicas sem instrumental preparado',
    sinInstrumentalOpciones: {
      original: 'Tocar com a voz original',
      omitir: 'Pular',
      pausarYPreparar: 'Pausar e preparar o instrumental'
    },
    transicion: 'Passagem entre original e instrumental',
    transicionValor: (ms: number) => `${ms} ms`,
    recordar: 'Lembrar "em todas as músicas" ao abrir o NB Sound de novo',
    guardado: 'Salvo'
  },
  almacenamiento: {
    titulo: 'Armazenamento',
    subtitulo:
      'O que o NB Sound guarda neste computador. O que pode ser refeito tem seu próprio limite: encher uma categoria nunca apaga outra.',
    categorias: {
      portadas: 'Capas e fotos de artistas',
      miniaturas: 'Miniaturas de capas',
      separaciones: 'Separações de voz e instrumentos',
      karaoke: 'Instrumentais do karaokê',
      mashups: 'Mashups criados',
      estudio: 'Versões do Estúdio',
      musico: 'Acordes e partituras',
      concierto: 'Shows preparados',
      base_de_datos: 'Biblioteca, histórico e configurações'
    },
    ayudas: {
      portadas:
        'As originais. Não são apagadas: algumas vieram de serviços que talvez não as forneçam mais.',
      miniaturas: 'São refeitas sozinhas ao ver cada capa.',
      separaciones:
        'A voz, a bateria, o baixo e o resto de cada música, para o karaokê e os mashups. Com cada música separada, o próximo mashup ou karaokê com ela leva segundos.',
      karaoke: 'O que toca ao cantar e o que o celular baixa.',
      mashups: 'Os que você criou. Só são apagados se você os apagar.',
      estudio: 'As que você criou no Estúdio. Só são apagadas se você apagar.',
      musico: 'As do Modo músico. São refeitas ao abrir a música; suas correções não são apagadas.',
      concierto:
        'O roteiro de cada música para o show virtual. É refeito sozinho quando ela toca de novo.',
      base_de_datos:
        'Sua biblioteca, playlists, histórico e configurações, com os backups de cada atualização.'
    },
    usado: 'Ocupa',
    todaLaBiblioteca: (s: string) => `Com toda a sua biblioteca: cerca de ${s}`,
    limite: 'Limite',
    liberar: 'Liberar',
    liberado: (s: string) => `${s} liberados.`,
    confirmarLiberar: (cat: string, s: string) => `Esvaziar ${cat}? Serão liberados ${s}.`,
    rehacer: (t: string) => `Refazer levaria cerca de ${t} de trabalho do computador.`,
    rehacerSolo: 'São refeitas sozinhas ao usar.',
    total: (s: string) => `O NB Sound ocupa ${s} no total`,
    libre: (s: string) => `${s} livres no disco`,
    noCabe: (s: string) =>
      `Com estes limites, o NB Sound poderia ocupar ${s} a mais do que o espaço livre no disco. Diminua algum limite ou libere espaço.`,
    cancelar: 'Cancelar'
  }
};
