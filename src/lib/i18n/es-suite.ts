/** Textos de Ajustes › Suite NB Digital (ADR-023), cargados bajo demanda. */
export const esSuite = {
  titulo: 'Suite NB Digital',
  descripcion:
    'NB Sound se integra con NB Hub y las demás apps NB sin depender de ellas: todo son archivos locales en este equipo y nada sale a Internet.',
  contrato: (v: string) => `Contrato de integración ${v}`,
  hubPresente:
    'NB Hub está en este equipo: ve lo que suena en su tablero, lo controla y busca en tu música con Spotlight NB.',
  hubAusente:
    'NB Hub no está instalado. NB Sound funciona igual; al instalarlo, su tablero mostrará lo que suena.',
  vinculo:
    'Los dispositivos se vinculan con el único QR de NB Mesh que muestra NB Hub, válido para toda la suite. El emparejamiento propio con NB Sound Mobile sigue igual.',
  ambitos: 'Permisos que pide NB Sound al vincular',
  mando:
    'NB Hub Mobile puede pausar, saltar y buscar en lo que suena. Si NB Sound Mobile ya controla este equipo, una misma pulsación nunca se aplica dos veces.',
  copiaTitulo: 'Copias cifradas con la Llave Soberana',
  copiaDescripcion:
    'Con la llave puesta, las copias automáticas se guardan como .nbbackup cifrado en la carpeta de copias. Restaurar acepta los dos formatos.',
  copiaActiva: 'Las copias automáticas se cifran.',
  copiaNoDisponible: 'Esta compilación de NB Sound no incluye las copias cifradas.',
  frase: 'Frase de la Llave Soberana (la de NB Hub)',
  ponerLlave: 'Usar esta llave',
  quitarLlave: 'Dejar de cifrar',
  fraseInvalida: 'La frase no es válida. Escríbela con las palabras separadas por espacios.',
  sinLlavero: 'El sistema no ofrece un llavero seguro: la llave no se puede guardar.',
  modelosTitulo: 'Almacén único de modelos',
  modelosEnAlmacen:
    'Los agregados y las voces viven en el almacén de modelos de la suite: se descargan una sola vez para todas las apps.',
  modelosPropios: (n: number) =>
    n === 1
      ? 'Hay 1 agregado en la carpeta propia de NB Sound.'
      : `Hay ${n} agregados en la carpeta propia de NB Sound.`,
  modelosMover: 'Mover al almacén de la suite',
  modelosCancelar: 'No moverlos',
  modelosPendiente:
    'Se moverán al reiniciar NB Sound. Nada se sobrescribe ni se descarga de nuevo.',
  reiniciar: 'Reiniciar ahora',
  modelosUltima: (movidos: number, yaEstaban: number, fallidos: number) =>
    `Última migración: ${movidos} movidos, ${yaEstaban} ya estaban, ${fallidos} se quedaron en su sitio.`,
  modelosSinRuta:
    'El sistema no ofrece la carpeta compartida de modelos: los agregados siguen en NB Sound.',
  puentesTitulo: 'Funciones con otras apps',
  puentesDescripcion:
    'Todas están apagadas hasta que las enciendas. Apagar una borra lo que generó.',
  falta: (apps: string) =>
    `Necesita ${apps} en este equipo. Instálala y vuelve aquí para encenderla.`,
  o: ' o ',
  puentes: {
    sesiones: {
      titulo: 'Música para tus sesiones de NB SelfCare',
      descripcion:
        'Crea una lista viva por cada rutina de entrenamiento, respiración o pausa activa, con la energía y la duración de la sesión.'
    },
    escucha: {
      titulo: 'Minutos de música para NB SelfCare',
      descripcion:
        'Comparte cuántos minutos escuchaste hoy y tu racha de días, para un hábito de música o relajación.'
    },
    lectura: {
      titulo: 'Música de lectura para NB Books',
      descripcion:
        'Prepara «NB Books · Lectura» con música tranquila; cuando NB Books pide música y no suena nada, la pone.'
    },
    cunas: {
      titulo: 'Cuñas con tu avance',
      descripcion:
        'El locutor de tus emisoras recuerda de vez en cuando cómo vas con tu libro en NB Books o tus hábitos de NB SelfCare.'
    }
  },
  error: 'No se pudo aplicar el cambio.'
} as const;
export type TextosSuite = typeof esSuite;
