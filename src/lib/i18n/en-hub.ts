/** Textos en inglés del consentimiento y los permisos de NB Hub. */

import type { TextosHub } from './es-hub';
import type { Forma } from './forma';

export const enHub: Forma<TextosHub> = {
  titulo: 'NB Hub',
  descripcion: 'Remembered authorizations for the frequency of your backups.',
  solicitud: 'Allow access from NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `The local request lets it read the frequency${cambiar ? ', change it' : ''}${observar ? ' and receive its changes' : ''}. NB Sound will remember this permission on this computer. You can revoke it in Settings → NB Hub.`,
  permitir: 'Allow and remember',
  recordadas: (n: number) =>
    n === 1 ? '1 remembered authorization' : `${n} remembered authorizations`,
  ninguna: 'There are no remembered authorizations.',
  revocadas: 'Some authorizations were revoked. Those identities cannot connect again.',
  revocar: 'Revoke remembered authorizations',
  efectoRevocar: 'Sessions opened with these authorizations will be closed.',
  permitirSolicitudes: 'Allow requests again',
  efectoPermitir: 'It will ask for your confirmation again; this does not grant access.',
  noDisponible: 'New authorizations cannot be requested in this session.',
  fallo: 'The NB Hub permission could not be confirmed.',
  trabajando: 'Saving…',
  gestionadoTitulo: 'Managed in NB Hub',
  gestionadoCopia:
    'NB Hub protects the NB Sound backups. Your library still belongs to NB Sound and does not change.',
  gestionadoAgregados:
    'NB Hub installs and updates the NB Sound add-ons and models on this computer.',
  gestionadoActualizaciones: 'This installation is updated from NB Hub.',
  abrirHub: 'Go to the NB Hub section'
};
