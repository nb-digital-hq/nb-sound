import { iniciarIdioma } from '#lib/i18n/index.ts';

// Aplicación de página única dentro de Tauri: sin renderizado en servidor, y
// el adaptador estático genera una única entrada de respaldo, sin HTML duplicado por ruta.
export const ssr = false;
export const prerender = false;

// SvelteKit no pinta nada hasta que `load` termina: así el primer fotograma ya
// sale en el idioma elegido, sin pasar por el español.
export async function load(): Promise<void> {
  await iniciarIdioma();
}
