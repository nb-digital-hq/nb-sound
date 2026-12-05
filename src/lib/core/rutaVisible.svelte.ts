/**
 * La ruta que se ve. Reproduciendo se abre como navegación superficial
 * (`goto(..., { shallow: true })`): la vista de debajo sigue montada, con su
 * desplazamiento y su estado, y al cerrar se vuelve a ella tal cual. Por eso la
 * ruta visible puede no ser la de la página montada.
 */

import { page } from '$app/state';

export function urlVisible(): typeof page.url {
  return page.shallow?.url ?? page.url;
}

export function enReproduciendo(): boolean {
  return urlVisible().pathname === '/reproduciendo';
}
