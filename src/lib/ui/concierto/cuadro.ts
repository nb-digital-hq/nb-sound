/**
 * Lo que pasa en un fotograma, ya leído: lo comparten la escena en 2D y la de 3D,
 * que solo deciden cómo se ve.
 */
import type { Caracter, FaseConcierto, PapelCancion, TipoMomento } from '#lib/bindings/index.ts';

import { soloVoces } from './formacion';
import { type Lector, pulsoLibre } from './lector';

export interface Cuadro {
  /** Reloj de la escena, en segundos: sigue también entre canciones. */
  reloj: number;
  dt: number;
  /** Segundo de la canción. */
  t: number;
  fase: FaseConcierto;
  /** Segundos que quedan de una fase sin canción. */
  restan: number;
  /** Suena una canción. */
  toca: boolean;
  /** Se toca despacio y con las luces bajas. */
  balada: boolean;
  /** Una canción de las que se escuchan callados: ni saltos, ni palmas, ni fuego. */
  silencio: boolean;
  /** Se aplaude una de esas: sin gritos. */
  ovacion: boolean;
  /** Solo hay voces: el coro canta de principio a fin. */
  soloVoces: boolean;
  voz: number;
  bajo: number;
  otros: number;
  bateria: number;
  energia: number;
  /** De 0 a 1: el brillo que deja cada golpe al caer. */
  bombo: number;
  caja: number;
  /** Segundos hasta y desde el golpe, para que la baqueta llegue a tiempo. */
  proximo: { bombo: number; caja: number; platos: number };
  desde: { bombo: number; caja: number; platos: number };
  pulso: number;
  numeroPulso: number;
  duraPulso: number;
  compas: number;
  momento: TipoMomento;
  indiceMomento: number;
  /** Segundos dentro del momento. */
  dentro: number;
  climax: boolean;
  /** Queda poco para que acabe la canción. */
  acaba: boolean;
  /** Los sitios de quienes cantan ahora; `null` si no se sabe quién canta qué. */
  cantan: readonly number[] | null;
}

export interface Entrada {
  reloj: number;
  dt: number;
  t: number;
  fase: FaseConcierto;
  restan: number;
  duracion: number;
  papel: PapelCancion;
  caracter: Caracter;
  /** El de la canción de antes, que es a la que se aplaude; `null` si no la hay. */
  antes: Caracter | null;
  energiaCancion: number;
}

const TRANQUILAS: readonly Caracter[] = ['solemne', 'intima'];
const LEJOS = { desde: Number.POSITIVE_INFINITY, hasta: Number.POSITIVE_INFINITY };

/** Cómo se recibe la canción que suena, o la que acaba de sonar. */
const recibida = (e: Entrada) => ({
  balada: e.papel === 'balada' || TRANQUILAS.includes(e.caracter),
  silencio: e.fase === 'cancion' && e.caracter === 'solemne',
  ovacion: e.fase === 'entre' && e.antes === 'solemne'
});

export function leerCuadro(e: Entrada, lector: Lector | null): Cuadro {
  const toca = e.fase === 'cancion';
  const l = toca ? lector : null;
  const t = e.t;
  const p = l ? l.pulso(t) : pulsoLibre(e.reloj, null);
  const bombo = l?.golpe('bombo', t) ?? LEJOS;
  const caja = l?.golpe('caja', t) ?? LEJOS;
  const platos = l?.golpe('platos', t) ?? LEJOS;
  const m = l?.momento(t) ?? null;
  const v = (k: Parameters<Lector['valor']>[0]) => {
    if (l) return l.valor(k, t);
    // Mientras se prepara la canción, la banda toca con lo que se sabe de ella.
    return toca ? e.energiaCancion * (0.6 + 0.3 * Math.sin(e.reloj * 2.1)) : 0;
  };
  return {
    reloj: e.reloj,
    dt: e.dt,
    t,
    fase: e.fase,
    restan: e.restan,
    toca,
    ...recibida(e),
    soloVoces: soloVoces(l?.guion),
    voz: l ? v('voz') : 0,
    bajo: v('bajo'),
    otros: v('otros'),
    bateria: v('bateria'),
    energia: v('energia'),
    bombo: Math.exp(-bombo.desde * 9),
    caja: Math.exp(-caja.desde * 10),
    proximo: { bombo: bombo.hasta, caja: caja.hasta, platos: platos.hasta },
    desde: { bombo: bombo.desde, caja: caja.desde, platos: platos.desde },
    pulso: p.fase,
    numeroPulso: p.numero,
    duraPulso: p.dura,
    compas: l ? l.compas(t) : Math.floor(p.numero / 4),
    momento: m?.momento.tipo ?? 'verso',
    indiceMomento: m?.indice ?? -1,
    dentro: m ? t - m.momento.desde : t,
    climax: e.caracter !== 'solemne' && (m?.momento.climax ?? false),
    // Lo que se escucha en silencio no se aplaude hasta que ha terminado.
    acaba: toca && e.caracter !== 'solemne' && e.duracion - t < 5,
    cantan: null
  };
}

/** Cuánto empuja la canción ahora: lo más alto, el estribillo o lo demás. */
export function empuje(c: Cuadro, coro: number, resto: number): number {
  if (c.climax) return 1;
  return c.momento === 'coro' ? coro : resto;
}

/** Cuánto canta quien ocupa un sitio. Sin saberlo, los demás entran en el coro. */
export function cantaEl(c: Cuadro, sitio: number): number {
  if (c.cantan) return c.cantan.includes(sitio) ? c.voz : 0;
  return sitio === 0 || c.momento === 'coro' || c.climax ? c.voz : 0;
}

/** Cuánto cantan los coros. */
export const cantanCoros = (c: Cuadro): number =>
  c.soloVoces || c.momento === 'coro' || c.climax ? c.voz : 0;

/** Hay canción y es para bailar. */
export const deFiesta = (c: Cuadro): boolean => c.toca && !c.balada;

/** Un compás inventado, para ver a alguien tocar mientras se viste. */
export function cuadroDePrueba(t: number, dt: number, quieto: boolean): Cuadro {
  const c = leerCuadro(
    {
      reloj: t,
      dt,
      t,
      fase: quieto ? 'apertura' : 'cancion',
      restan: 0,
      duracion: 999,
      papel: 'cuerpo',
      caracter: 'animada',
      antes: null,
      energiaCancion: 0.55
    },
    null
  );
  const n = c.numeroPulso + c.pulso;
  const golpe = (cada: number, en: number) => {
    const f = (((n - en) % cada) + cada) % cada;
    return { desde: f * c.duraPulso, hasta: (cada - f) * c.duraPulso };
  };
  const [bombo, caja, platos] = [golpe(2, 0), golpe(2, 1), golpe(0.5, 0)];
  c.voz = quieto ? 0 : Math.max(0, Math.sin(t * 3.1)) * 0.8;
  c.bombo = Math.exp(-bombo.desde * 9);
  c.caja = Math.exp(-caja.desde * 10);
  c.desde = { bombo: bombo.desde, caja: caja.desde, platos: platos.desde };
  c.proximo = { bombo: bombo.hasta, caja: caja.hasta, platos: platos.hasta };
  return c;
}
