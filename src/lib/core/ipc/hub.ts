import type { EstadoEnlaceHub } from '#lib/bindings/index.ts';
import { call, escuchar } from './index.ts';

export function estadoEnlaceHub(): Promise<EstadoEnlaceHub> {
  return call<EstadoEnlaceHub>('hub_estado');
}
export function responderHub(id: string, permitir: boolean): Promise<void> {
  return call<void>('hub_responder', { id, permitir });
}
export function revocarHub(): Promise<void> {
  return call<void>('hub_revocar');
}
export function permitirSolicitudesHub(): Promise<void> {
  return call<void>('hub_permitir_solicitudes');
}
export function alCambiarEnlaceHub(cada: () => void) {
  return escuchar<void>('hub:cambio', cada);
}
export type { EstadoEnlaceHub };
