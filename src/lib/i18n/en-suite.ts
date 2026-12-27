/** English texts for Settings › NB Digital suite. */

import type { TextosSuite } from './es-suite';
import type { Forma } from './forma';

export const enSuite: Forma<TextosSuite> = {
  titulo: 'NB Digital suite',
  descripcion:
    'NB Sound works with NB Hub and the other NB apps without depending on them: everything is local files on this computer and nothing goes to the Internet.',
  contrato: (v: string) => `Integration contract ${v}`,
  hubPresente:
    'NB Hub is on this computer: it shows what is playing on its dashboard, controls it and searches your music with NB Spotlight.',
  hubAusente:
    'NB Hub is not installed. NB Sound works the same; once installed, its dashboard will show what is playing.',
  vinculo:
    'Devices are linked with the single NB Mesh QR shown by NB Hub, valid for the whole suite. Pairing with NB Sound Mobile stays the same.',
  ambitos: 'Permissions NB Sound asks for when linking',
  mando:
    'NB Hub Mobile can pause, skip and seek what is playing. If NB Sound Mobile already controls this computer, the same press is never applied twice.',
  copiaTitulo: 'Backups encrypted with the Sovereign Key',
  copiaDescripcion:
    'With the key set, automatic backups are saved as encrypted .nbbackup files in the backup folder. Restoring accepts both formats.',
  copiaActiva: 'Automatic backups are encrypted.',
  copiaNoDisponible: 'This build of NB Sound does not include encrypted backups.',
  frase: 'Sovereign Key phrase (the one from NB Hub)',
  ponerLlave: 'Use this key',
  quitarLlave: 'Stop encrypting',
  fraseInvalida: 'The phrase is not valid. Type the words separated by spaces.',
  sinLlavero: 'The system has no secure keyring: the key cannot be stored.',
  modelosTitulo: 'Single model store',
  modelosEnAlmacen:
    'Add-ons and voices live in the suite model store: they are downloaded once for every app.',
  modelosPropios: (n: number) =>
    n === 1
      ? 'There is 1 add-on in the NB Sound folder.'
      : `There are ${n} add-ons in the NB Sound folder.`,
  modelosMover: 'Move to the suite store',
  modelosCancelar: 'Do not move them',
  modelosPendiente:
    'They will be moved when NB Sound restarts. Nothing is overwritten or downloaded again.',
  reiniciar: 'Restart now',
  modelosUltima: (movidos: number, yaEstaban: number, fallidos: number) =>
    `Last move: ${movidos} moved, ${yaEstaban} were already there, ${fallidos} stayed in place.`,
  modelosSinRuta: 'The system does not provide the shared model folder: add-ons stay in NB Sound.',
  puentesTitulo: 'Features with other apps',
  puentesDescripcion:
    'All are off until you turn them on. Turning one off removes what it created.',
  falta: (apps: string) =>
    `Needs ${apps} on this computer. Install it and come back here to turn it on.`,
  o: ' or ',
  puentes: {
    sesiones: {
      titulo: 'Music for your NB SelfCare sessions',
      descripcion:
        'Creates a live playlist for each workout, breathing or active-break routine, matching the energy and length of the session.'
    },
    escucha: {
      titulo: 'Listening minutes for NB SelfCare',
      descripcion:
        'Shares how many minutes you listened today and your streak, for a music or relaxation habit.'
    },
    lectura: {
      titulo: 'Reading music for NB Books',
      descripcion:
        'Prepares “NB Books · Reading” with calm music; when NB Books asks for music and nothing is playing, it starts it.'
    },
    cunas: {
      titulo: 'Spots with your progress',
      descripcion:
        'Now and then the host of your stations mentions how your NB Books book or your NB SelfCare habits are going.'
    }
  },
  error: 'The change could not be applied.'
};
