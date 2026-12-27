/**
 * Los textos de la interfaz, en portugués de Brasil.
 *
 * Tipado con la forma del español: una clave que falte aquí no compila.
 */
import type { Textos } from './es';
import type { Forma } from './forma';

const n = (v: number) => v.toLocaleString('pt-BR');

export const pt: Forma<Textos> = {
  app: {
    nombre: 'NB Sound'
  },
  comun: {
    cerrar: 'Fechar'
  },
  avisos: {
    region: 'Avisos',
    regionFallos: 'Falhas',
    cerrar: 'Fechar o aviso',
    ventanaNoVisible: 'Não foi possível mostrar a janela do NB Sound.',
    veces: (v: number) => (v === 1 ? '1 vez' : `${v} vezes`)
  },
  nav: {
    principal: 'Navegação principal',
    inicio: 'Início',
    biblioteca: 'Biblioteca',
    playlists: 'Playlists',
    dj: 'DJ Privado',
    radio: 'Rádio',
    estudio: 'Estúdio',
    musico: 'Modo músico',
    concierto: 'Show',
    aCiegas: 'Às Cegas',
    tuMusica: 'Sua Música',
    ajustes: 'Configurações',
    porRevisar: 'Para Revisar',
    pendientes: (v: number) => (v === 1 ? '1 pendente' : `${v} pendentes`),
    colapsarLateral: 'Recolher',
    expandirLateral: 'Expandir barra lateral',
    secciones: {
      explorar: 'Explorar',
      tuMusica: 'Sua Música',
      experiencias: 'Experiências'
    }
  },
  busqueda: {
    etiqueta: 'Pesquisar na sua música',
    marcador: 'Músicas, álbuns, artistas ou letras',
    ayudaAtajo: 'Pesquisar na sua música',
    borrar: 'Limpar pesquisa',
    titulo: 'Pesquisar',
    subtitulo: 'Encontre artistas, álbuns, faixas e letras em toda a sua biblioteca.',
    artistas: 'Artistas',
    albumes: 'Álbuns',
    pistas: 'Faixas',
    playlists: 'Playlists',
    sinResultados: (q: string) => `Nada na sua biblioteca corresponde a “${q}”.`,
    sinResultadosSub: 'Tente menos palavras, outra grafia ou um trecho da letra.',
    resultados: (q: string) => `Resultados de “${q}”`,
    mejor: 'Melhor resultado',
    canciones: 'Músicas',
    todas: 'Todas as músicas',
    tipoArtista: 'Artista',
    tipoAlbum: 'Álbum',
    tipoCancion: 'Música',
    escribe: 'Digite acima para pesquisar.',
    cerrarBusqueda: 'Fechar pesquisa'
  },
  reproductor: {
    region: 'Player',
    nadaSonando: 'Nada tocando',
    aCiegas: 'Às Cegas',
    adivina: 'Sabe qual é?',
    mashup: 'DJ Mashups',
    barra: {
      enVivo: 'Ao vivo',
      estadosVivo: {
        conectando: 'Conectando…',
        sonando: 'Tocando',
        reconectando: 'Reconectando…',
        caida: 'Sem sinal'
      },
      radioEnVivo: 'Rádio ao vivo',
      despues: (titulo: string) => `Depois: ${titulo}`,
      locutor: (texto: string) => `No ar: ${texto}`,
      alAire: 'Ver o que está no ar',
      volverAlDirecto: 'Voltar ao vivo',
      dejarRadio: 'Sair da rádio',
      favorita: 'Adicionar a rádio às favoritas',
      quitarFavorita: 'Tirar a rádio das favoritas',
      guardarTitulo: 'Salvar o que está tocando',
      tituloGuardado: 'Salvo nos seus títulos da rádio.',
      djPrivado: 'DJ Privado',
      djPista: (n: number, total: number) => `Faixa ${n} de ${total}`,
      mezclando: (pct: number) => `Mixando · ${pct}%`,
      verSesion: 'Ver a sessão',
      meGusta: 'Curtir nesta sessão',
      mezclarYa: 'Mixar já com a próxima',
      volverAnterior: 'Voltar à anterior',
      verMashup: 'Ver o mashup',
      verPartida: 'Voltar à partida',
      callarFragmento: 'Calar o trecho',
      atras10: 'Voltar 10 segundos',
      adelante10: 'Avançar 10 segundos',
      aBiblioteca: 'Adicionar à biblioteca',
      enBiblioteca: 'Adicionado à biblioteca.',
      mashupDatos: (bpm: number) => `Mashup · ${bpm} BPM`
    },
    eligeAlgo: 'Escolha uma música para começar',
    anterior: 'Anterior',
    siguiente: 'Próxima',
    reproducir: 'Tocar',
    pausar: 'Pausar',
    aleatorio: 'Aleatório',
    repetir: 'Repetir',
    marcarFavorita: 'Adicionar às favoritas',
    quitarFavorita: 'Remover das favoritas',
    karaoke: 'Modo karaokê',
    karaokeModo: {
      desactivado: 'Karaokê desativado. Toque para cantar esta música',
      cancion: 'Karaokê nesta música. Toque para mantê-lo em todas',
      persistente: 'Karaokê em todas as músicas. Toque para desativá-lo'
    },
    modoSeguro: 'Modo seguro',
    modoSeguroModo: {
      desactivado: 'Modo seguro desativado. Toque para filtrar esta música',
      cancion: 'Modo seguro nesta música. Toque para mantê-lo em todas',
      persistente: 'Modo seguro em todas as músicas. Toque para desativá-lo'
    },
    karaokeNoAplica:
      'Esta música não tem instrumental: o karaokê fica como você deixou e volta na próxima que tiver',
    cobertura: {
      completa: 'Filtrada palavra por palavra',
      porLinea: 'Filtrada por linhas: algumas palavras não têm tempo próprio',
      parcial: 'Filtrada em parte: alguma palavra não pôde ser situada e toca',
      limpia: 'A letra não tem nada a filtrar',
      sinPreparar: 'Toca sem filtro: a letra não está preparada',
      instrumental: 'Instrumental: não há nada a filtrar'
    },
    esperandoLetra: 'Em pausa enquanto se prepara o que falta. Continua sozinha ao terminar.',
    sinCancionesAptas:
      'Nenhuma música da fila pode ser filtrada ainda. Prepare as letras no console de Letras ou mude os ajustes do Modo seguro.',
    letras: 'Letras',
    cola: 'Fila',
    colaCon: (v: number) => (v === 1 ? 'Fila, 1 música' : `Fila, ${v} músicas`),
    volumen: 'Volume',
    silenciar: 'Silenciar',
    quitarSilencio: 'Ativar som',
    expandir: 'Reprodução ampliada',
    pantallaCompleta: 'Tela cheia',
    salirPantallaCompleta: 'Sair da tela cheia',
    mini: 'Miniplayer',
    progreso: 'Progresso da música',
    repeticion: {
      ninguno: 'Repetir',
      todo: 'Repetir a fila',
      uno: 'Repetir esta música'
    },
    masOpciones: 'Mais opções'
  },
  biblioteca: {
    titulo: 'Biblioteca',
    vistas: { albumes: 'Álbuns', artistas: 'Artistas', pistas: 'Faixas' },
    cuentaPistas: (v: number) => (v === 1 ? '1 faixa' : `${n(v)} faixas`),
    cuentaAlbumes: (v: number) => (v === 1 ? '1 álbum' : `${n(v)} álbuns`),
    cuentaArtistas: (v: number) => (v === 1 ? '1 artista' : `${n(v)} artistas`),
    densidad: {
      gridSm: 'Grade pequena',
      gridMd: 'Grade média',
      gridLg: 'Grade grande',
      lista: 'Lista'
    },
    buscar: 'Pesquisar por faixa, artista, álbum ou letra',
    favoritas: 'Favoritas',
    sinVerificar: 'Não verificadas',
    con: {
      cantar: 'Prontas para cantar',
      letra: 'Com letra pronta',
      traducida: 'Traduzidas',
      voces: 'Quem canta'
    },
    grupos: { todos: 'Todos', albumes: 'Álbuns', sencillos: 'Singles e EPs' },
    favoritasEnCola: (v: number) =>
      v === 0
        ? 'Suas favoritas já estão prontas ou a caminho.'
        : `${v === 1 ? '1 favorita' : `${v} favoritas`} em preparação. Você pode continuar ouvindo.`,
    orden: 'Ordem',
    ordenes: {
      tituloAsc: 'Título A-Z',
      tituloDesc: 'Título Z-A',
      artistaAsc: 'Artista A-Z',
      artistaDesc: 'Artista Z-A',
      albumAsc: 'Álbum A-Z',
      albumDesc: 'Álbum Z-A',
      anioDesc: 'Ano mais recente',
      anioAsc: 'Ano mais antigo',
      duracionDesc: 'Maior duração',
      duracionAsc: 'Menor duração',
      recientes: 'Recentes',
      antiguas: 'Antigas',
      masReproducidas: 'Mais tocadas',
      menosReproducidas: 'Menos tocadas',
      relevancia: 'Relevância',
      nombreAsc: 'Nome A-Z',
      nombreDesc: 'Nome Z-A',
      masPistas: 'Mais faixas'
    },
    reproducir: 'Tocar',
    anadirACola: 'Adicionar à fila',
    crearVersion: 'Criar uma versão',
    crearVersiones: 'Criar versões',
    verAcordes: 'Ver acordes e partitura',
    prepararAcordes: 'Preparar acordes e partituras',
    verEnConcierto: 'Ver em um show',
    hacerFestival: 'Fazer um festival',
    reproducirDespues: 'Tocar em seguida',
    anadidasACola: (v: number) =>
      v === 1 ? 'Adicionada à fila' : `${n(v)} músicas adicionadas à fila`,
    sonaraDespues: (v: number) =>
      v === 1 ? 'Tocará em seguida' : `${n(v)} músicas tocarão em seguida`,
    colaFallo: 'Não foi possível alterar a fila.',
    favoritaFallo: 'Não foi possível salvar a favorita.',
    explorarFallo: 'O arquivo desta música não está mais no disco.',
    abrirAlbum: 'Abrir álbum',
    abrirArtista: 'Abrir artista',
    marcarFavorita: 'Marcar como favorita',
    quitarFavorita: 'Remover das favoritas',
    convertirEnEmisora: 'Converter em emissora',
    masAcciones: 'Mais ações',
    sinVerificarInsignia: 'Não verificada',
    verCreditos: 'Ver créditos',
    completarDatos: 'Completar dados',
    editarDatos: 'Editar dados',
    mostrarEnExplorador: 'Mostrar na pasta',
    borrarCancion: 'Excluir música',
    cancelar: 'Cancelar',
    sonando: 'Tocando agora',
    completando: 'Buscando os dados',
    completado: (r: {
      identificada: boolean;
      portada: boolean;
      letra: boolean;
      creditos: boolean;
    }) => {
      const nuevas = [
        r.portada && 'a capa',
        r.letra && 'a letra',
        r.creditos && 'os créditos'
      ].filter(Boolean);
      const anadidas =
        nuevas.length === 0
          ? ''
          : `${nuevas.length > 1 || r.creditos ? 'Foram adicionados' : 'Foi adicionada'} ${nuevas.join(' e ')}.`;
      if (r.identificada) return `Identificada. ${anadidas}`.trim();
      return anadidas || 'Nada novo foi encontrado.';
    },
    completarSinArchivo: 'O arquivo desta música não foi encontrado.',
    completarFallo: 'Não foi possível completar. Tente novamente.',
    lista: 'Músicas',
    columnas: { titulo: 'Título', album: 'Álbum', duracion: 'Duração' },
    vacia: 'Nenhuma música corresponde.',
    vaciaBiblioteca: 'Sua biblioteca está vazia.',
    vaciaTexto: 'Adicione músicas ou uma pasta inteira: elas aparecerão aqui com capas e letras.',
    sinCoincidencias: 'Nada corresponde à sua pesquisa.',
    sinCoincidenciasTexto: 'Tente menos palavras ou remova algum filtro.',
    cargando: 'Carregando',
    tipos: { Album: 'Álbum', Single: 'Single', EP: 'EP', Compilation: 'Coletânea' },
    album: {
      volver: 'Voltar à biblioteca',
      pistas: (v: number, duracion: string) =>
        `${v === 1 ? '1 faixa' : `${v} faixas`} · ${duracion}`,
      aleatorio: 'Aleatório',
      noEncontrado: 'Este álbum não está mais na biblioteca.',
      masDe: (artista: string) => `Mais de ${artista}`
    }
  },
  inicio: {
    pistas: 'Faixas',
    artistas: 'Artistas',
    albumes: 'Álbuns',
    retomar: 'Retomar reprodução',
    continuar: 'Continuar',
    destacado: 'Álbum do dia',
    verAlbum: 'Ver álbum',
    reproducir: 'Tocar',
    vuelve: 'Volte à sua música',
    vuelveSub: 'Retome músicas, álbuns e playlists da sua biblioteca.',
    ultima: 'Última reprodução',
    reproducciones: (v: number) => (v === 1 ? '1 reprodução' : `${v} reproduções`),
    top: 'Suas 10 músicas mais tocadas',
    topSub: 'As que você mais repetiu.',
    podio: {
      lugar1: '1.º lugar',
      lugar2: '2.º lugar',
      lugar3: '3.º lugar'
    },
    playlists: 'Suas playlists em destaque',
    playlistsSub: 'Listas que você criou ou mais ouviu.',
    queGustan: 'Álbuns que sempre voltam',
    queGustanSub: 'Discos com músicas favoritas ou escutas frequentes.',
    artistas10: 'Artistas que mais tocam',
    artistasSub: 'Os nomes que mais aparecem no seu histórico.',
    anadidos: 'Adicionados recentemente',
    anadidosSub: 'O que entrou por último na sua biblioteca.',
    anterior: 'Anterior',
    siguiente: 'Próximo',
    masEscuchados: 'Seus 10 álbuns mais ouvidos',
    masEscuchadosSub: 'Os discos que mais tocaram.',
    sorprendeme: (titulo: string, artista: string) => `Surpreenda-me: “${titulo}” de ${artista}`
  },
  playlists: {
    titulo: 'Playlists',
    subtitulo: 'Listas manuais, favoritas e mixes locais feitos com a sua biblioteca.',
    vaciasTitulo: 'Ainda não há playlists',
    vaciasTexto:
      'Crie a sua, ou toque em “Criar para mim” quando tiver música e o NB Sound montará algumas com o que você ouve.',
    nueva: 'Nova playlist',
    densidad: {
      gridSm: 'Grade pequena',
      gridMd: 'Grade média',
      gridLg: 'Grade grande',
      lista: 'Lista'
    },
    buscar: 'Pesquisar por nome ou tipo',
    cuenta: (v: number) => (v === 1 ? '1 playlist' : `${v} playlists`),
    categoria: 'Categoria',
    categorias: {
      todo: 'Tudo',
      meGusta: 'Curtidas',
      creada: 'Criadas por mim',
      inteligente: 'Feitas para você',
      thisIs: 'This is...',
      sistema: 'Sistema'
    },
    ordenes: {
      recientes: 'Recentes',
      antiguas: 'Antigas',
      nombreAsc: 'A → Z',
      nombreDesc: 'Z → A',
      masCanciones: 'Músicas ↓',
      menosCanciones: 'Músicas ↑'
    },
    resumen: (v: number, duracion: string) =>
      `${v === 1 ? '1 faixa' : `${v} faixas`} · ${duracion}`,
    abrir: 'Abrir',
    anclar: 'Fixar',
    desanclar: 'Desafixar',
    anclada: 'Fixada',
    reproducir: 'Tocar',
    aleatorio: 'Aleatório',
    renombrar: 'Renomear',
    borrar: 'Excluir',
    encolar: 'Adicionar à fila',
    duplicar: 'Duplicar',
    duplicada: (nombre: string) => `Cópia criada: “${nombre}”`,
    vaciar: 'Esvaziar',
    confirmarVaciarTitulo: 'Esvaziar a playlist?',
    confirmarVaciar: (nombre: string) =>
      `Todas as músicas de “${nombre}” serão removidas. Elas continuam na sua biblioteca.`,
    vaciada: 'Playlist esvaziada',
    anadirCanciones: 'Adicionar músicas',
    buscarParaAnadir: 'Pesquise na sua biblioteca para adicionar',
    yaEnLista: 'Já está na playlist',
    confirmarBorrar: (nombre: string) =>
      `Excluir “${nombre}”? As músicas continuam na sua biblioteca.`,
    quitar: 'Remover da playlist',
    subir: 'Subir',
    bajar: 'Descer',
    vacia: 'Esta playlist ainda não tem músicas.',
    verMasCanciones: (v: number) => `Ver mais ${n(v)} músicas...`,
    noEncontrada: 'Esta playlist não existe mais.',
    volver: 'Voltar a Playlists',
    nombre: 'Nome',
    descripcion: 'Descrição (opcional)',
    crear: 'Criar',
    guardar: 'Salvar',
    cancelar: 'Cancelar',
    anadirA: 'Adicionar à playlist',
    anadida: (nombre: string) => `Adicionada a “${nombre}”`,
    quitada: (nombre: string) => `Removida de “${nombre}”`,
    yaEstaba: (nombre: string) => `Já estava em “${nombre}”`,
    errores: {
      INVALID_INPUT: 'O nome não pode ficar vazio nem passar de 120 caracteres.',
      NAME_TAKEN: 'Você já tem uma playlist com esse nome.'
    } as Record<string, string>
  },
  ajustes: {
    atajos: 'Atalhos',
    listaAtajos: [
      { tecla: 'F11', accion: 'Tela cheia' },
      { tecla: 'Ctrl + K', accion: 'Pesquisar' },
      { tecla: 'Ctrl + Q', accion: 'Fila de reprodução' },
      { tecla: 'Ctrl + M', accion: 'Minirreprodutor' },
      { tecla: 'S', accion: 'Aleatório' },
      { tecla: 'R', accion: 'Repetição' },
      { tecla: 'L', accion: 'Letras' },
      { tecla: 'F', accion: 'Reprodução ampliada' },
      { tecla: 'K', accion: 'Karaokê' },
      { tecla: 'D', accion: 'Surpreenda-me' },
      { tecla: '+ / -', accion: 'Aumentar / diminuir volume' },
      { tecla: 'Escape', accion: 'Sair da reprodução ampliada' }
    ],
    lenguajeDiseno: 'Linguagem de design',
    gruposTemas: {
      nb_sound: 'NB Sound',
      nb_hub: 'NB Hub',
      nb_books: 'NB Books',
      nb_selfcare: 'NB SelfCare',
      nb_capital: 'NB Capital',
      nb_vault: 'NB Vault',
      nb_memory: 'NB Memory',
      personal: 'Estilos pessoais'
    },
    titulo: 'Configurações',
    secciones: 'Seções das Configurações',
    biblioteca: 'Biblioteca',
    reproduccion: 'Reprodução',
    apariencia: 'Aparência',
    almacenamiento: 'Armazenamento',
    acercaDe: 'Sobre',
    producto: 'NB Sound',
    dispositivos: 'Dispositivos',
    dispositivosSub: 'Sua música no celular, num cartão ou na festa.',
    telefonos: 'Seus celulares',
    permitirTelefonos: 'Permitir que seus celulares se conectem',
    permitirAyuda:
      'O NB Sound Mobile sincroniza sua música e controla este computador na mesma rede Wi-Fi.',
    escuchandoEn: (d: string) => `Disponível em ${d}`,
    conectarTelefono: 'Conectar um celular',
    sinTelefonos: 'Você ainda não conectou nenhum celular.',
    conectadoAhora: 'Conectado agora',
    controlando: 'Controlando este computador',
    ultimaConexion: (fecha: string) => `Última conexão: ${fecha}`,
    sinConexiones: 'Ainda não se conectou',
    quitar: 'Remover',
    quitarTelefono: (nombre: string) => `Remover ${nombre}`,
    quitarAyuda: (nombre: string) =>
      `${nombre} deixará de sincronizar e de controlar este computador. Para usá-lo de novo, será preciso conectá-lo outra vez.`,
    cancelar: 'Cancelar',
    tituloQr: 'Conectar um celular',
    instruccionesQr:
      'Abra o NB Sound Mobile e escaneie este código. O celular precisa estar na mesma rede Wi-Fi que este computador.',
    codigoManual: 'Se não conseguir escanear, digite este código:',
    caduca: (s: number) => `Expira em ${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`,
    caducado: 'O código expirou.',
    otroCodigo: 'Gerar outro código',
    cerrar: 'Fechar',
    qr: 'Código QR para conectar um celular',
    emparejado: (nombre: string) => `${nombre} já está conectado.`,
    sinServidor:
      'Não foi possível abrir a conexão com os celulares. Verifique se este computador está conectado a uma rede.',
    carpeta: 'Pasta da sua música',
    sinCarpeta: 'Ainda não há pasta. Você a escolhe ao importar música.',
    nombre: 'Seu nome',
    fotoPerfil: 'Foto de perfil',
    cambiarFoto: 'Mudar imagem',
    normalizar: 'Igualar o volume entre músicas',
    normalizarAyuda: 'Leva todas as músicas ao mesmo nível (EBU R128). Vale a partir da próxima.',
    seguirEnBandeja: 'Continuar na bandeja ao fechar',
    seguirEnBandejaAyuda:
      'Fechar a janela a esconde e a música continua; volte ou saia pelo ícone do NB Sound na bandeja. Sem bandeja, fechar encerra o NB Sound.',
    tema: 'Tema',
    tipografia: 'Tipografia',
    escala: 'Tamanho da interface',
    porcentaje: (v: number) => `${v}%`,
    colorPortada: 'A reprodução, os álbuns, os artistas e as playlists usam a cor da capa',
    muestra: 'NB Sound, sua música',
    version: (v: string) => `NB Sound ${v}`,
    licencia:
      'Software livre sob a licença Apache 2.0. Os modelos dos complementos têm suas próprias licenças.',
    terceros: 'Inclui componentes de terceiros com suas licenças (THIRD-PARTY-NOTICES.md).',
    modelos:
      'Os complementos usam o htdemucs da Meta (MIT) para o karaokê, os modelos do Essentia do MTG da Universitat Pompeu Fabra (CC BY-NC, uso não comercial) para a análise e o all-MiniLM-L6-v2 (Apache-2.0) para os pedidos ao DJ.',
    agregados: 'Complementos',
    modoSeguro: 'Modo seguro',
    karaoke: 'Karaokê',
    voces: 'Vozes',
    privacidad: 'Privacidade e serviços on-line',
    irAPrivacidad: 'Ir para privacidade',
    ia: 'Inteligência artificial'
  },
  importacion: {
    cancelar: 'Cancelar a importação: o que já foi adicionado fica',
    soltar: 'Solte para adicionar à sua biblioteca',
    soltarAyuda:
      'Músicas ou pastas inteiras. O que não puder ser identificado fica em Para Revisar.',
    anadir: 'Adicionar música',
    anadirArchivos: 'Adicionar arquivos',
    anadirCarpeta: 'Adicionar pasta',
    catalogando: (v: number) => (v === 1 ? 'Catalogando 1 música' : `Catalogando ${v} músicas`),
    deTotal: (hechos: number, total: number) => `${hechos} de ${total}`,
    deTotalCon: (hechos: number, total: number, archivo: string) =>
      `${hechos} de ${total} · ${archivo}`,
    resumen: (anadidas: number, revisar: number) =>
      revisar > 0
        ? `${anadidas === 1 ? '1 adicionada' : `${anadidas} adicionadas`}. ${revisar} para revisar`
        : anadidas === 1
          ? '1 adicionada'
          : `${anadidas} adicionadas`,
    sinVerificar: (v: number) => (v === 1 ? '1 não verificada' : `${v} não verificadas`),
    verPorRevisar: 'Ver Para Revisar',
    cerrar: 'Fechar',
    subtitulo: 'Importe faixas avulsas ou pastas para a sua biblioteca local',
    archivosDesc: 'Selecione faixas de áudio (.mp3, .flac, .m4a, .wav)',
    carpetaDesc: 'Varre um diretório inteiro com subpastas e capas',
    arrastrarTitulo: 'Arrastar e soltar',
    arrastrarDesc: 'Você pode arrastar arquivos ou pastas para a janela a qualquer momento',
    arrastrarActivo: 'Solte os arquivos aqui para começar a importar',
    estadoBiblioteca: 'Estado da biblioteca',
    archivosPorRevisar: (v: number) =>
      v === 1 ? '1 arquivo pendente para revisar' : `${v} arquivos pendentes para revisar`,
    sinPendientes: 'Todo o conteúdo catalogado sem problemas'
  },
  permisos: {
    titulo: 'Permissões',
    ayuda:
      'O que o NB Sound precisa do sistema. É verificado automaticamente e, se faltar algo, é pedido daqui com a janela do seu sistema.',
    servicios: { telefono: 'Seu celular', fiesta: 'O Modo Festa' },
    para: {
      telefono: 'Que o NB Sound Mobile encontre este computador e se conecte na sua rede.',
      fiesta: 'Que seus convidados abram a página da festa pelo celular.'
    },
    estados: {
      abierto: 'Permitido',
      bloqueado: 'Bloqueado pelo firewall',
      sinCortafuegos: 'Permitido',
      desconocido: 'Não é possível verificar'
    },
    comprobando: 'Verificando',
    permitir: 'Permitir',
    pidiendo: 'Aguardando o sistema',
    cortafuegos: (nombre: string) =>
      `Firewall do sistema: ${({ ufw: 'ufw', firewalld: 'firewalld', windows: 'firewall', macos: 'firewall' } as Record<string, string>)[nombre] ?? nombre}.`,
    nadaMas:
      'O NB Sound não usa o microfone, a câmera nem sua localização, e só lê a pasta de música que você escolhe.',
    bloqueadoTitulo: 'O firewall está bloqueando',
    avisoAlAbrir: 'Seu celular não consegue se conectar. Permita em Configurações > Permissões.',
    bloqueadoTelefono:
      'Seu celular não consegue chegar a este computador. Permita e o sistema pedirá sua confirmação.',
    bloqueadoFiesta:
      'Os celulares dos seus convidados não conseguem abrir a página. Permita e o sistema pedirá sua confirmação.'
  },
  karaokeConsola: {
    titulo: 'Karaokê',
    abrir: 'Abrir o console de karaokê'
  },
  vocesConsola: {
    titulo: 'Quem canta?',
    abrir: 'Descobrir quem canta cada verso'
  },
  letrasConsola: {
    titulo: 'Letras',
    abrir: 'Abrir o console de letras'
  }
};
