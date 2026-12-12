/** Textos del consentimiento y los permisos locales, cargados bajo demanda. */
export const esHub = {
  titulo: 'NB Hub',
  descripcion: 'Autorizaciones recordadas para la frecuencia de tus copias de seguridad.',
  solicitud: 'Permitir acceso desde NB Hub',
  alcance: (cambiar: boolean, observar: boolean) =>
    `La solicitud local permite consultar la frecuencia${cambiar ? ', cambiarla' : ''}${observar ? ' y recibir sus cambios' : ''}. NB Sound recordará este permiso en este equipo. Puedes revocarlo en Ajustes → NB Hub.`,
  permitir: 'Permitir y recordar',
  recordadas: (n: number) =>
    n === 1 ? '1 autorización recordada' : `${n} autorizaciones recordadas`,
  ninguna: 'No hay autorizaciones recordadas.',
  revocadas: 'Hay autorizaciones revocadas. Esas identidades no pueden volver a conectarse.',
  revocar: 'Revocar autorizaciones recordadas',
  efectoRevocar: 'Las sesiones abiertas con estas autorizaciones se cerrarán.',
  permitirSolicitudes: 'Permitir solicitudes de nuevo',
  efectoPermitir: 'Volverá a pedir tu confirmación; esto no concede acceso.',
  noDisponible: 'No se pueden solicitar nuevas autorizaciones en esta sesión.',
  fallo: 'No se pudo confirmar el permiso de NB Hub.',
  trabajando: 'Guardando…',
  gestionadoTitulo: 'Gestionado en NB Hub',
  gestionadoCopia:
    'NB Hub protege las copias de seguridad de NB Sound. Tu biblioteca sigue siendo de NB Sound y no cambia.',
  gestionadoAgregados:
    'NB Hub instala y actualiza los agregados y los modelos de NB Sound en este equipo.',
  gestionadoActualizaciones: 'Esta instalación se actualiza desde NB Hub.',
  abrirHub: 'Ver la sección NB Hub'
} as const;
export type TextosHub = typeof esHub;
