/**
 * La cámara: la lleva la música (cambia de plano donde cambia la canción) o la
 * lleva quien mira, que la gira y la acerca sin salirse del recinto.
 */
import { MathUtils, PerspectiveCamera, Vector3 } from 'three';

import type { PapelBanda } from '#lib/bindings/index.ts';

import { type ModoCamara, PASEO_SEG, Reloj, Resorte } from '../camaras';
import type { Cuadro } from '../cuadro';
import { semilla } from '../propuesta';
import type { Personaje } from './personaje';
import type { Recinto } from './recintos';

export type Plano =
  | 'general'
  | 'publico'
  | 'voz'
  | 'grua'
  | 'lateral'
  | 'detras'
  | Exclude<PapelBanda, 'voz' | 'coros'>;

const CORTO: readonly Plano[] = ['guitarra', 'bajo', 'bateria', 'teclado'];

/** El próximo plano: nunca el mismo, y según lo que pasa en la canción. */
export function elegirPlano(c: Cuadro, anterior: Plano, azar: number): Plano {
  let de: readonly Plano[];
  if (c.fase === 'apertura') de = ['publico', 'general'];
  else if (c.fase === 'final') de = ['detras', 'general', 'grua'];
  else if (!c.toca) de = ['publico', 'general', 'voz'];
  else if (c.climax) de = ['general', 'grua', 'publico', 'voz', 'detras'];
  else if (c.balada) de = ['voz', 'voz', 'grua', 'publico', 'teclado', 'lateral'];
  else if (c.momento === 'coro') de = ['general', 'voz', 'grua', 'publico', 'guitarra', 'bateria'];
  else if (c.voz > 0.25) de = ['voz', 'voz', 'lateral', 'general', ...CORTO];
  else de = [...CORTO, 'lateral', 'grua'];
  const v = de.filter((p) => p !== anterior);
  return v[Math.min(v.length - 1, Math.floor(azar * v.length))] ?? 'general';
}

/** Por donde pasea la cámara suave: todo desde delante, para no cruzar nada. */
const PASEO: readonly Plano[] = ['general', 'voz', 'grua', 'publico'];

/** Lo mínimo que dura un plano. */
function dura(c: Cuadro, calma: boolean): number {
  if (calma) return 14;
  if (c.balada) return 9;
  return c.climax ? 3.4 : 5;
}

/** Lo más cerca que se puede estar de quien canta, en metros. */
const CERCA = 2.6;

const ojo = new Vector3();
const punto = new Vector3();

export class Camara {
  readonly camara = new PerspectiveCamera(42, 16 / 9, 0.1, 400);
  plano: Plano = 'publico';
  readonly #r: Recinto;
  readonly #azar = semilla('camara');
  readonly #reloj = new Reloj();
  /** Dónde está (x, y, z), a dónde mira (x, y, z) y su abertura. */
  readonly #va = Array.from({ length: 7 }, () => new Resorte());
  #modo: ModoCamara = 'suave';
  /** Aún no ha pintado nada: no hay sitio del que partir. */
  #nueva = true;
  #cambia = true;
  #desde = 0;
  #momento = -2;
  #compas = 0;
  #fase = '';
  #lado = 1;
  /** Libre: ángulo, altura y distancia (de 0 a 1). */
  #giro = 0;
  #alza = 0.25;
  #dista = 0.62;

  constructor(r: Recinto) {
    this.#r = r;
  }

  get modo(): ModoCamara {
    return this.#modo;
  }

  /** Quien la coge la encuentra donde estaba, no en un sitio de partida. */
  set modo(m: ModoCamara) {
    if (m === this.#modo) return;
    if (m === 'libre' && !this.#nueva) this.#desdeAqui();
    this.#modo = m;
    this.#cambia = true;
  }

  /** Al volver a montar la misma escena, sigue donde estaba. */
  heredar(otra: Camara) {
    this.#modo = otra.#modo;
    if (otra.#r !== this.#r || otra.#nueva) return;
    otra.#va.forEach((r, i) => {
      this.#va[i]?.poner(r.v);
    });
    [this.#giro, this.#alza, this.#dista] = [otra.#giro, otra.#alza, otra.#dista];
    this.#nueva = false;
    this.#colocar();
  }

  #techo(d: number): number {
    return this.#r.tipo === 'estadio' ? d * 0.75 : Math.min(d * 0.6, this.#r.puentes[0]?.y ?? 4);
  }

  #desdeAqui() {
    const { x, y, z } = this.camara.position;
    const hondo = z - this.#r.sitios.voz[2];
    const d = Math.max(CERCA, Math.hypot(x, hondo));
    this.#dista = this.#giro = this.#alza = 0;
    this.acercar(((d - CERCA) / (this.#r.lejos - CERCA)) ** (1 / 1.5));
    this.girar(-Math.atan2(x, hondo), (y - this.#r.tarima[0] - 1.05) / this.#techo(d));
  }

  girar(dx: number, dy: number) {
    this.#giro = MathUtils.clamp(this.#giro - dx, -1.25, 1.25);
    this.#alza = MathUtils.clamp(this.#alza + dy, 0.02, 1);
  }

  arrastrar(px: number, py: number) {
    this.girar(px * 0.004, py * 0.003);
  }

  empujar(x: number, y: number) {
    this.girar(x * 0.12, y * -0.08);
  }

  acercar(d: number) {
    this.#dista = MathUtils.clamp(this.#dista + d, 0.08, 1);
  }

  mover(c: Cuadro, banda: readonly Personaje[], calma: boolean) {
    const dt = this.#reloj.paso();
    let fov: number;
    let tiempo: number;
    if (this.#modo === 'libre') {
      fov = this.#libre();
      tiempo = 0.22;
    } else if (this.#modo === 'suave' || this.#modo === 'cine') {
      const corta = this.#elegir(c, banda, calma);
      fov = this.#encuadrar(banda);
      // Un corte es un corte; dentro del plano, la cámara sigue con suavidad.
      if (this.#modo === 'suave') tiempo = 2.8;
      else tiempo = corta ? 0 : 0.5;
    } else {
      fov = this.#fija(this.#modo, banda);
      tiempo = 0.6;
    }
    [ojo.x, ojo.y, ojo.z, punto.x, punto.y, punto.z, fov].forEach((v, i) => {
      this.#va[i]?.ir(v, this.#nueva ? 0 : tiempo, dt);
    });
    this.#nueva = false;
    this.#colocar();
    if (this.#modo === 'cine' && !calma && c.toca && !c.balada) {
      this.camara.rotation.z += 0.0035 * c.bombo * c.energia;
    }
  }

  #colocar() {
    const [x, y, z, mx, my, mz, fov] = this.#va.map((r) => r.v) as [
      number,
      number,
      number,
      number,
      number,
      number,
      number
    ];
    this.camara.position.set(x, y, z);
    this.camara.fov = fov;
    this.camara.lookAt(mx, my, mz);
    this.camara.updateProjectionMatrix();
  }

  #libre(): number {
    const { tarima, lejos, sitios } = this.#r;
    const d = MathUtils.lerp(CERCA, lejos, this.#dista ** 1.5);
    const alto = tarima[0] + 1.35;
    punto.set(0, alto + this.#dista * 0.6, sitios.voz[2]);
    ojo.set(
      Math.sin(this.#giro) * d,
      Math.max(1.55, alto - 0.3 + this.#alza * this.#techo(d)),
      Math.cos(this.#giro) * d + punto.z
    );
    const pared = this.#r.publico.ancho * 0.62 + 1;
    ojo.x = MathUtils.clamp(ojo.x, -pared, pared);
    // Junto al escenario se queda bajo los focos; hacia atrás puede subir, sin salirse del techo.
    const focos = this.#r.puentes[0]?.y ?? 4;
    const bajo = focos - 1.3 + Math.max(0, ojo.z - 2) * 0.8;
    ojo.y = Math.min(ojo.y, this.#r.tipo === 'estadio' ? bajo : Math.min(bajo, focos + 0.5));
    return 44;
  }

  /** Las que no se mueven de su sitio: a quien canta, a todo o a la letra. */
  #fija(modo: ModoCamara, banda: readonly Personaje[]): number {
    const { tarima, lejos, publico, puentes, tipo, pantalla } = this.#r;
    const { aspect } = this.camara;
    const estrecho = Math.max(1, 1.5 / aspect);
    if (modo === 'artista') {
      this.plano = 'voz';
      this.#lado = 1;
      this.#desde = 6;
      return this.#retrato(banda, estrecho);
    }
    if (modo === 'letra') {
      const [x, y, z] = pantalla.centro;
      const media = Math.tan(MathUtils.degToRad(20));
      const d = Math.max(pantalla.alto, pantalla.ancho / aspect) / 2 / media;
      ojo.set(x, y, z + d * 1.12);
      punto.set(x, y, z);
      return 40;
    }
    const techo = (puentes[0]?.y ?? 4) - 0.5;
    ojo.set(
      0,
      tarima[0] + techo * (tipo === 'club' ? 0.55 : 0.42),
      Math.min(publico.hasta, lejos * 0.72 * estrecho)
    );
    punto.set(0, tarima[0] + techo * 0.28, -tarima[2] * 0.4);
    return 46;
  }

  /** Si toca otro plano. La suave cambia menos, y nunca a mitad de compás. */
  #toca(c: Cuadro, calma: boolean): boolean {
    if (this.#cambia || c.fase !== this.#fase) return true;
    const suave = this.#modo === 'suave';
    if (!suave && c.indiceMomento !== this.#momento && this.#desde > 2) return true;
    const minimo = suave ? PASEO_SEG : dura(c, calma);
    return this.#desde > minimo && (!c.toca || c.compas !== this.#compas);
  }

  /** Cambia de plano si toca, y dice si lo ha hecho. */
  #elegir(c: Cuadro, banda: readonly Personaje[], calma: boolean): boolean {
    this.#desde += c.dt;
    const toca = this.#toca(c, calma);
    if (toca) {
      const falta = (p: Plano) => CORTO.includes(p) && !banda.some((m) => m.papel === p);
      const azar = this.#azar();
      const otros = PASEO.filter((p) => p !== this.plano);
      const p =
        this.#modo === 'suave'
          ? (otros[Math.floor(azar * otros.length)] ?? 'general')
          : elegirPlano(c, this.plano, azar);
      this.plano = falta(p) ? 'general' : p;
      this.#lado = this.#azar() > 0.5 ? 1 : -1;
      this.#desde = 0;
      this.#cambia = false;
      this.#momento = c.indiceMomento;
      this.#fase = c.fase;
    }
    this.#compas = c.compas;
    return toca;
  }

  /** Deja en `ojo` y `punto` el plano actual y devuelve su abertura. */
  #encuadrar(banda: readonly Personaje[]): number {
    const { tarima, lejos, publico, puentes, tipo } = this.#r;
    const [alto, ancho, fondo] = tarima;
    const s = this.#lado;
    const t = Math.min(1, this.#desde / 9);
    const techo = (puentes[0]?.y ?? 4) - 0.5;
    // Un formato estrecho necesita alejarse para que quepa lo mismo.
    const estrecho = Math.max(1, 1.5 / this.camara.aspect);
    switch (this.plano) {
      case 'general':
        ojo.set(
          s * (1 - t) * ancho * 0.12,
          alto + techo * (tipo === 'club' ? 0.55 : 0.34),
          Math.min(publico.hasta, lejos * 0.6 * estrecho) - t * lejos * 0.05
        );
        punto.set(0, alto + techo * 0.3, -fondo * 0.4);
        return 44;
      case 'publico':
        ojo.set(
          s * ancho * 0.16,
          2.35,
          publico.desde + (publico.hasta - publico.desde) * (tipo === 'estadio' ? 0.33 : 0.55) - t
        );
        punto.set(0, alto + techo * 0.33, -fondo * 0.4);
        return 50;
      case 'grua':
        ojo.set(
          s * (0.62 - t * 0.7) * ancho * 0.6,
          alto + techo * (0.72 - t * 0.2),
          lejos * 0.3 + 1.5
        );
        punto.set(0, alto + 0.9, -fondo * 0.35);
        return 46;
      case 'lateral':
        ojo.set(s * ancho * (tipo === 'teatro' ? 0.34 : 0.46), alto + 1.75, 0.9 - t * 0.5);
        punto.set(-s * ancho * 0.12, alto + 1.05, -fondo * 0.42);
        return 46;
      case 'detras':
        ojo.set(s * (0.9 + t * 0.7), alto + 2.5 + fondo * 0.12, -fondo * 0.62);
        punto.set(0, alto + 0.4, publico.desde + 5);
        return 58;
      default:
        return this.#retrato(banda, estrecho);
    }
  }

  /** De cerca, a quien toca el plano; si no está, a quien canta. */
  #retrato(banda: readonly Personaje[], estrecho: number): number {
    const quien =
      banda.find((m) => m.papel === this.plano) ?? banda.find((m) => m.papel === 'voz') ?? banda[0];
    if (!quien) {
      this.plano = 'general';
      return this.#encuadrar(banda);
    }
    quien.cara(punto);
    const s = this.#lado;
    const t = Math.min(1, this.#desde / 9);
    const canta = quien.papel === 'voz';
    const sentado = quien.papel === 'bateria';
    const cerca = canta ? 2.5 : sentado ? 3 : 2.7;
    const giro = s * (0.55 - t * 0.35) + (canta ? 0 : -Math.sign(quien.sitio.x) * 0.25);
    ojo.set(
      punto.x + Math.sin(giro) * cerca * estrecho,
      punto.y + (sentado ? 0.85 : 0.12 - t * 0.2),
      punto.z + Math.cos(giro) * cerca * estrecho
    );
    punto.y -= canta ? 0.22 : 0.36;
    return 40;
  }
}
