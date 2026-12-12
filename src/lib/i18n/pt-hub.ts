/** Textos en portugués de Brasil del consentimiento y los permisos de NB Hub. */

import type { TextosHub } from './es-hub';
import type { Forma } from './forma';

export const ptHub: Forma<TextosHub> = {
  titulo: 'NB Hub',
  descripcion: 'Autorizações lembradas para a frequência dos seus backups.',
  solicitud: 'Permitir acesso pelo NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `A solicitação local permite consultar a frequência${cambiar ? ', alterá-la' : ''}${observar ? ' e receber suas mudanças' : ''}. O NB Sound vai lembrar esta permissão neste computador. Você pode revogá-la em Configurações → NB Hub.`,
  permitir: 'Permitir e lembrar',
  recordadas: (n: number) => (n === 1 ? '1 autorização lembrada' : `${n} autorizações lembradas`),
  ninguna: 'Não há autorizações lembradas.',
  revocadas: 'Há autorizações revogadas. Essas identidades não podem se conectar de novo.',
  revocar: 'Revogar autorizações lembradas',
  efectoRevocar: 'As sessões abertas com essas autorizações serão fechadas.',
  permitirSolicitudes: 'Permitir solicitações de novo',
  efectoPermitir: 'Vai pedir sua confirmação de novo; isso não concede acesso.',
  noDisponible: 'Não é possível solicitar novas autorizações nesta sessão.',
  fallo: 'Não foi possível confirmar a permissão do NB Hub.',
  trabajando: 'Salvando…',
  gestionadoTitulo: 'Gerenciado no NB Hub',
  gestionadoCopia:
    'O NB Hub protege os backups do NB Sound. Sua biblioteca continua sendo do NB Sound e não muda.',
  gestionadoAgregados:
    'O NB Hub instala e atualiza os complementos e os modelos do NB Sound neste computador.',
  gestionadoActualizaciones: 'Esta instalação é atualizada pelo NB Hub.',
  abrirHub: 'Ver a seção NB Hub'
};
