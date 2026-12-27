/** Textos em português de Ajustes › Suíte NB Digital. */

import type { TextosSuite } from './es-suite';
import type { Forma } from './forma';

export const ptSuite: Forma<TextosSuite> = {
  titulo: 'Suíte NB Digital',
  descripcion:
    'O NB Sound se integra ao NB Hub e aos outros apps NB sem depender deles: tudo são arquivos locais neste computador e nada sai para a Internet.',
  contrato: (v: string) => `Contrato de integração ${v}`,
  hubPresente:
    'O NB Hub está neste computador: mostra o que toca no painel, controla e busca na sua música com o NB Spotlight.',
  hubAusente:
    'O NB Hub não está instalado. O NB Sound funciona igual; ao instalá-lo, o painel mostrará o que está tocando.',
  vinculo:
    'Os dispositivos são vinculados com o QR único do NB Mesh que o NB Hub mostra, válido para toda a suíte. O pareamento com o NB Sound Mobile continua igual.',
  ambitos: 'Permissões que o NB Sound pede ao vincular',
  mando:
    'O NB Hub Mobile pode pausar, pular e buscar no que está tocando. Se o NB Sound Mobile já controla este computador, o mesmo toque nunca é aplicado duas vezes.',
  copiaTitulo: 'Backups cifrados com a Chave Soberana',
  copiaDescripcion:
    'Com a chave definida, os backups automáticos são salvos como .nbbackup cifrado na pasta de backups. Restaurar aceita os dois formatos.',
  copiaActiva: 'Os backups automáticos são cifrados.',
  copiaNoDisponible: 'Esta compilação do NB Sound não inclui backups cifrados.',
  frase: 'Frase da Chave Soberana (a do NB Hub)',
  ponerLlave: 'Usar esta chave',
  quitarLlave: 'Parar de cifrar',
  fraseInvalida: 'A frase não é válida. Escreva as palavras separadas por espaços.',
  sinLlavero: 'O sistema não oferece um chaveiro seguro: a chave não pode ser guardada.',
  modelosTitulo: 'Armazém único de modelos',
  modelosEnAlmacen:
    'Os complementos e as vozes ficam no armazém de modelos da suíte: são baixados uma só vez para todos os apps.',
  modelosPropios: (n: number) =>
    n === 1
      ? 'Há 1 complemento na pasta própria do NB Sound.'
      : `Há ${n} complementos na pasta própria do NB Sound.`,
  modelosMover: 'Mover para o armazém da suíte',
  modelosCancelar: 'Não mover',
  modelosPendiente:
    'Serão movidos ao reiniciar o NB Sound. Nada é sobrescrito nem baixado de novo.',
  reiniciar: 'Reiniciar agora',
  modelosUltima: (movidos: number, yaEstaban: number, fallidos: number) =>
    `Última migração: ${movidos} movidos, ${yaEstaban} já estavam lá, ${fallidos} ficaram no lugar.`,
  modelosSinRuta:
    'O sistema não oferece a pasta compartilhada de modelos: os complementos continuam no NB Sound.',
  puentesTitulo: 'Funções com outros apps',
  puentesDescripcion:
    'Todas ficam desligadas até você ligá-las. Desligar uma apaga o que ela criou.',
  falta: (apps: string) =>
    `Precisa de ${apps} neste computador. Instale e volte aqui para ligá-la.`,
  o: ' ou ',
  puentes: {
    sesiones: {
      titulo: 'Música para suas sessões do NB SelfCare',
      descripcion:
        'Cria uma lista viva para cada rotina de treino, respiração ou pausa ativa, com a energia e a duração da sessão.'
    },
    escucha: {
      titulo: 'Minutos de música para o NB SelfCare',
      descripcion:
        'Compartilha quantos minutos você ouviu hoje e sua sequência de dias, para um hábito de música ou relaxamento.'
    },
    lectura: {
      titulo: 'Música de leitura para o NB Books',
      descripcion:
        'Prepara «NB Books · Leitura» com música tranquila; quando o NB Books pede música e nada está tocando, ela começa.'
    },
    cunas: {
      titulo: 'Vinhetas com o seu progresso',
      descripcion:
        'De vez em quando o locutor das suas estações lembra como vai o seu livro no NB Books ou os seus hábitos no NB SelfCare.'
    }
  },
  error: 'Não foi possível aplicar a mudança.'
};
