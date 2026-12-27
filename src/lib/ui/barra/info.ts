/**
 * Lo que cada barra contextual enseña además de lo de la instantánea: el nombre
 * de la emisora y lo que viene, el título de la sesión del DJ o el del mashup, y
 * las acciones propias de cada modo. Se carga a demanda: no entra en el arranque.
 */

import type { Instantanea } from '#lib/bindings/Instantanea.ts';
import { djSesion, djValorar } from '#lib/core/ipc/dj.ts';
import { pistasResumen } from '#lib/core/ipc/index.ts';
import { mashupABiblioteca as anadirMashup, mashupVista } from '#lib/core/ipc/mashups.ts';
import {
  radioEmisoras,
  radioGuardarTitulo,
  radioParrilla,
  radioSalir,
  radioVivoFavorita,
  radioVivoFavoritas
} from '#lib/core/ipc/radio.ts';
import { notificar } from '#lib/core/notificaciones.svelte.ts';
import { textos } from '#lib/i18n/index.ts';
import { goto } from '$app/navigation';
import type { ModoBarra } from './modos.ts';

export interface InfoModo {
  /** La línea pequeña sobre el título (emisora, sesión, mashup). */
  etiqueta: string | null;
  /** El título, si no es el de la pista que suena. */
  titulo: string | null;
  /** La segunda línea, si no es el artista de la pista. */
  detalle: string | null;
  /** Lo que viene después (radio propia). */
  despues: string | null;
  /** La emisora en vivo es favorita. */
  favorita: boolean;
  /** La portada propia del modo (la del mashup en la biblioteca), si la hay. */
  portadaPista: number | null;
}

/** La emisora en vivo que se sintonizó por última vez desde la vista de Radio:
 * da su nombre a la barra sin otra consulta a la red. */
let ultimaVivo: { uuid: string; nombre: string; favorita: boolean } | null = null;

export function recordarVivo(uuid: string, nombre: string, favorita: boolean) {
  ultimaVivo = { uuid, nombre, favorita };
}

const vacia = (): InfoModo => ({
  portadaPista: null,
  etiqueta: null,
  titulo: null,
  detalle: null,
  despues: null,
  favorita: false
});

async function infoRadio(id: number): Promise<InfoModo> {
  const info = vacia();
  const [emisoras, parrilla] = await Promise.all([
    radioEmisoras().catch(() => []),
    radioParrilla(id, 0, 1).catch(() => null)
  ]);
  const e = emisoras.find((x) => x.id === id);
  if (e) info.etiqueta = `${e.dial.toFixed(1)} · ${e.nombre}`;
  const sig = parrilla?.siguientes[0];
  if (sig) {
    const [r] = await pistasResumen([sig.pistaId]).catch(() => []);
    if (r) info.despues = `${r.titulo} · ${r.artista}`;
  }
  return info;
}

async function infoVivo(uuid: string): Promise<InfoModo> {
  const info = vacia();
  const fav = (await radioVivoFavoritas().catch(() => [])).find((x) => x.uuid === uuid);
  const recordada = ultimaVivo?.uuid === uuid ? ultimaVivo.nombre : null;
  info.etiqueta = textos.reproductor.barra.radioEnVivo;
  info.titulo = fav?.nombre ?? recordada;
  info.favorita = fav !== undefined;
  return info;
}

async function infoDj(sesionId: number): Promise<InfoModo> {
  const info = vacia();
  const s = await djSesion(sesionId).catch(() => null);
  const dj = textos.reproductor.barra.djPrivado;
  info.etiqueta = s?.titulo ? `${dj} · ${s.titulo}` : dj;
  return info;
}

async function infoMashup(id: number): Promise<InfoModo> {
  const info = vacia();
  const m = await mashupVista(id).catch(() => null);
  info.etiqueta = m?.plan
    ? textos.reproductor.barra.mashupDatos(Math.round(m.plan.bpm))
    : textos.reproductor.mashup;
  info.titulo = m?.titulo ?? textos.reproductor.mashup;
  info.portadaPista = m?.pistaId ?? null;
  info.detalle = m ? [...new Set(m.pistas.map((p) => p.artista))].join(', ') : null;
  return info;
}

export function cargarInfo(modo: ModoBarra, i: Instantanea): Promise<InfoModo> {
  if (modo === 'radio' && i.radio?.emisoraId != null) return infoRadio(i.radio.emisoraId);
  if (modo === 'vivo' && i.radio?.vivo) return infoVivo(i.radio.vivo);
  if (modo === 'dj' && i.dj) return infoDj(i.dj.sesionId);
  if (modo === 'mashup' && i.mashupId != null) return infoMashup(i.mashupId);
  return Promise.resolve(vacia());
}

// --- Acciones propias de cada barra ----------------------------------------

export async function dejarRadio() {
  await radioSalir().catch(() => undefined);
}

export async function alternarFavoritaVivo(uuid: string, favorita: boolean): Promise<boolean> {
  await radioVivoFavorita(uuid, !favorita);
  if (ultimaVivo?.uuid === uuid) ultimaVivo.favorita = !favorita;
  return !favorita;
}

export async function guardarTituloVivo(titulo: string, emisora: string) {
  await radioGuardarTitulo(titulo, emisora)
    .then(() => notificar.exito(textos.reproductor.barra.tituloGuardado))
    .catch(() => undefined);
}

export function verAlAire() {
  void goto('/radio?pestana=alAire');
}

export async function verDj(modo: 'privado' | 'mashups', id: number) {
  const { estadoDj } = await import('#lib/ui/dj/estadoDj.svelte.ts');
  estadoDj.iniciar();
  estadoDj.cambiar(modo);
  if (modo === 'privado') estadoDj.abrirSesion(id);
  else estadoDj.abrirMashup(id);
  void goto('/dj');
}

export async function meGustaDj(sesionId: number, posicion: number, pistaId: number) {
  await djValorar(sesionId, posicion, pistaId, true).catch(() => undefined);
}

export async function mashupABiblioteca(id: number) {
  await anadirMashup(id)
    .then(() => notificar.exito(textos.reproductor.barra.enBiblioteca))
    .catch(() => undefined);
}
