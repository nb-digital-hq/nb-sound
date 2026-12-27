/**
 * El dibujo de la partitura, con VexFlow. El mismo código dibuja en la pantalla
 * (SVG, que hereda el color del tema) y en las páginas del PDF (lienzo).
 */

import {
  Accidental,
  Barline,
  Beam,
  Dot,
  Font,
  Formatter,
  Fraction,
  GhostNote,
  type RenderContext,
  Stave,
  StaveConnector,
  StaveNote,
  StaveTie,
  Stem,
  TabNote,
  TabStave,
  Tuplet,
  VexFlow,
  Voice
} from 'vexflow/core';

import type { CompasNotado, Figura, Parte } from '#lib/core/ipc/musico.ts';

import { PULSO } from './compas.ts';

let fuentes: Promise<unknown> | undefined;

/** La fuente musical, que viaja con la aplicación. */
export function cargarFuente(): Promise<unknown> {
  fuentes ??= Font.load('Bravura', '/fuentes/bravura.woff2', { display: 'block' }).then(() =>
    VexFlow.setFonts('Bravura', getComputedStyle(document.body).fontFamily)
  );
  return fuentes;
}

export interface AcordeEscrito {
  paso: number;
  nombre: string;
}

export interface Obra {
  compases: readonly CompasNotado[];
  parte: Parte;
  /** Cuántas cuerdas tiene la tablatura; sin ella, solo pentagrama. */
  cuerdas: number | null;
  quintas: number;
  porCompas: number;
  /** Los de cada compás. */
  acordes: readonly (readonly AcordeEscrito[])[];
}

/** Dónde quedó cada compás, para tocarlo con el ratón y seguir la música. */
export interface Caja {
  compas: number;
  x: number;
  ancho: number;
}

export interface Dibujado {
  alto: number;
  cajas: Caja[];
}

const TONALIDADES = 'Cb Gb Db Ab Eb Bb F C G D A E B F# C#'.split(' ');
const VALORES: Record<number, string> = { 1: 'w', 2: 'h', 4: 'q', 8: '8', 16: '16' };
const LETRAS = 'cdefgab';
const TAMBOR: Record<number, { key: string; alto: number }> = {
  36: { key: 'f/4', alto: 31 },
  38: { key: 'c/5', alto: 35 },
  42: { key: 'g/5/x2', alto: 39 }
};
/** Entre líneas del pentagrama y de la tablatura. */
const LINEA = 10;
const CUERDA = 13;
/** Líneas que VexFlow deja libres sobre un pentagrama. */
const AIRE = 4;
const LETRA = 12;
const ACORDE = 15;
const MARGEN = 14;

type Clave = 'treble' | 'bass' | 'percussion';

/** La línea de arriba y la de abajo de cada clave, contando notas desde do0. */
const EXTREMOS: Record<Clave, readonly [number, number]> = {
  treble: [38, 30],
  bass: [26, 18],
  percussion: [38, 30]
};

function clavesDe(o: Obra): Clave[] {
  if (o.parte === 'bateria') return ['percussion'];
  if (o.parte === 'bajo') return ['bass'];
  return o.cuerdas === null && o.parte === 'armonia' ? ['treble', 'bass'] : ['treble'];
}

const altura = (t: Figura['tonos'][number], clave: Clave) =>
  clave === 'percussion' ? (TAMBOR[t.midi]?.alto ?? 34) : t.octava * 7 + t.letra;

/** Lo que necesita un compás para leerse sin apreturas. */
export function anchoDe(c: CompasNotado, acordes: readonly AcordeEscrito[]): number {
  const mayor = Math.max(
    0,
    ...c.pentagramas.map((p) =>
      p.reduce(
        (s, f) =>
          s +
          Math.max(
            21 +
              (f.tonos.some((t) => t.alteracion !== 0) ? 9 : 0) +
              (f.puntillo ? 6 : 0) +
              (f.valor <= 2 ? 10 : 0),
            f.palabra ? f.palabra.length * LETRA * 0.55 + 9 : 0
          ),
        0
      )
    )
  );
  const nombres = acordes.reduce((s, a) => s + a.nombre.length * ACORDE * 0.6 + 12, 0);
  return Math.max(84, mayor + 24, nombres + 12);
}

/** Lo que ocupan la clave, la armadura y el compás al empezar la línea. */
const cabecera = (o: Obra, primera: boolean) =>
  44 + (o.parte === 'bateria' ? 0 : Math.abs(o.quintas) * 10) + (primera ? 26 : 0);

/** Reparte los compases en líneas: cada una, desde dónde y hasta dónde. */
export function repartir(o: Obra, ancho: number): [number, number][] {
  const lineas: [number, number][] = [];
  let desde = 0;
  let lleva = cabecera(o, true);
  o.compases.forEach((c, i) => {
    const suyo = anchoDe(c, o.acordes[i] ?? []);
    if (i > desde && lleva + suyo > ancho - 2) {
      lineas.push([desde, i]);
      desde = i;
      lleva = cabecera(o, false);
    }
    lleva += suyo;
  });
  if (o.compases.length > desde) lineas.push([desde, o.compases.length]);
  return lineas;
}

const TINTA = { fillStyle: 'currentColor', strokeStyle: 'currentColor' };

interface Escrita {
  figura: Figura;
  nota: StaveNote;
}

function escribir(f: Figura, clave: Clave, total: number, sola: boolean): StaveNote {
  const silencio = f.tonos.length === 0;
  const entera = silencio && sola && f.dura === total;
  const puntos = f.puntillo && !entera ? 'd' : '';
  const nota = new StaveNote({
    clef: clave,
    keys: silencio
      ? [clave === 'bass' ? 'd/3' : 'b/4']
      : f.tonos.map((t) =>
          clave === 'percussion'
            ? (TAMBOR[t.midi]?.key ?? 'e/5')
            : `${LETRAS[t.letra]}${t.alteracion > 0 ? '#'.repeat(t.alteracion) : 'b'.repeat(-t.alteracion)}/${t.octava}`
        ),
    duration: `${entera ? 'w' : (VALORES[f.valor] ?? 'q')}${puntos}${silencio ? 'r' : ''}`,
    ...(entera ? { alignCenter: true } : {}),
    ...(clave === 'percussion' ? { stemDirection: Stem.UP } : { autoStem: true })
  });
  // Cada pieza de la nota trae su propio color: sin esto, las plicas salen negras en oscuro.
  nota.setStyle(TINTA).setStemStyle(TINTA);
  nota.setFlagStyle(TINTA);
  nota.setLedgerLineStyle(TINTA);
  if (puntos) Dot.buildAndAttach([nota], { all: true });
  return nota;
}

/** Los tresillos, de pulso en pulso. */
type Tocable = StaveNote | TabNote | GhostNote;

function tresillos<T extends { figura: Figura; nota: Tocable }>(v: readonly T[]) {
  const grupos: T[][] = [];
  let pulso = -1;
  for (const x of v) {
    if (!x.figura.tresillo) {
      pulso = -1;
      continue;
    }
    const suyo = Math.floor(x.figura.paso / PULSO);
    if (suyo !== pulso) grupos.push([]);
    pulso = suyo;
    grupos.at(-1)?.push(x);
  }
  return grupos.map(
    (g) =>
      new Tuplet(
        g.map((x) => x.nota),
        { numNotes: 3, notesOccupied: 2, location: Tuplet.LOCATION_TOP }
      )
  );
}

function voz(notas: Tocable[], pulsos: number): Voice {
  const v = new Voice({ numBeats: pulsos, beatValue: 4 });
  v.setMode(Voice.Mode.SOFT);
  v.addTickables(notas);
  return v;
}

interface Alturas {
  /** La línea de arriba de cada pentagrama. */
  techos: number[];
  letra: number;
  tab: number;
  alto: number;
}

/** La altura de cada pentagrama sale de sus notas más extremas. */
function alturas(o: Obra, claves: readonly Clave[], suyos: readonly CompasNotado[]): Alturas {
  let y = ACORDE + 10;
  const techos = claves.map((clave, k) => {
    const [arriba, abajo] = EXTREMOS[clave];
    const notas = suyos.flatMap((c) =>
      (c.pentagramas[k] ?? []).flatMap((f) => f.tonos.map((t) => altura(t, clave)))
    );
    const techo =
      y + (Math.max(arriba, ...notas) - arriba) * (LINEA / 2) + (clave === 'percussion' ? 36 : 20);
    y = techo + 4 * LINEA + (abajo - Math.min(abajo, ...notas)) * (LINEA / 2) + 24;
    return techo;
  });
  const letra = y - 2;
  if (suyos.some((c) => c.pentagramas[0]?.some((f) => f.palabra))) y += LETRA + 6;
  const tab = y + 16;
  if (o.cuerdas !== null) y = tab + (o.cuerdas - 1) * CUERDA + 18;
  return { techos, letra, tab, alto: y };
}

/** Las notas que siguen sonando de una figura a la siguiente. */
function ligar(antes: Escrita | null | undefined, e: Escrita): StaveTie[] {
  if (!antes?.figura.ligada) return [];
  const pares = antes.figura.tonos.flatMap((t, a) => {
    const b = e.figura.tonos.findIndex((z) => z.midi === t.midi);
    return b < 0 ? [] : [[a, b] as const];
  });
  if (pares.length === 0) return [];
  return [
    new StaveTie({
      firstNote: antes.nota,
      lastNote: e.nota,
      firstIndexes: pares.map((p) => p[0]),
      lastIndexes: pares.map((p) => p[1])
    })
  ];
}

/** Dónde cae cada paso de un compás ya colocado. */
function lugares(guia: readonly Escrita[], desde: number, hasta: number, total: number) {
  return (paso: number) => {
    const j = guia.findLastIndex((e) => e.figura.paso <= paso);
    const e = guia[j];
    if (!e || (guia.length === 1 && e.figura.tonos.length === 0)) {
      return desde + ((hasta - desde) * paso) / total;
    }
    const a = e.nota.getAbsoluteX();
    const b = guia[j + 1]?.nota.getAbsoluteX() ?? hasta;
    return a + ((b - a) * (paso - e.figura.paso)) / e.figura.dura;
  };
}

/** Una línea a medio dibujar. */
class Linea {
  #ctx: RenderContext;
  #o: Obra;
  #claves: Clave[];
  #y: Alturas;
  #y0: number;
  #total: number;
  #tono: string;
  #familia: string;
  /** La última figura de cada pentagrama, para ligarla con la que venga. */
  #ultimas: (Escrita | null)[];
  #ligaduras: StaveTie[] = [];

  constructor(ctx: RenderContext, o: Obra, suyos: readonly CompasNotado[], y0: number) {
    this.#ctx = ctx;
    this.#o = o;
    this.#claves = clavesDe(o);
    this.#y = alturas(o, this.#claves, suyos);
    this.#y0 = y0;
    this.#total = o.porCompas * PULSO;
    this.#tono = TONALIDADES[o.quintas + 7] ?? 'C';
    this.#familia = VexFlow.getFonts().at(-1) ?? 'sans-serif';
    this.#ultimas = this.#claves.map(() => null);
    ctx.setFillStyle(TINTA.fillStyle);
    ctx.setStrokeStyle(TINTA.strokeStyle);
  }

  get alto() {
    return this.#y.alto;
  }

  #vestir(s: Stave, n: number) {
    s.setStyle(TINTA);
    s.setBegBarType(Barline.type.NONE);
    if (n === this.#o.compases.length - 1) s.setEndBarType(Barline.type.END);
  }

  #encabezar(s: Stave, clave: Clave, n: number) {
    // La guitarra y el bajo se escriben una octava por encima de lo que suenan.
    const octava = this.#o.parte === 'bajo' || this.#o.cuerdas !== null;
    if (clave === 'percussion') s.addClef(clave);
    else {
      s.addClef(clave, 'default', octava ? '8vb' : undefined);
      s.addKeySignature(this.#tono);
    }
    if (n === 0) s.addTimeSignature(`${this.#o.porCompas}/4`);
  }

  /** Las pautas del compás `n`; la última es la tablatura si la hay. */
  #pautas(n: number, x: number, ancho: number, primero: boolean): Stave[] {
    const pautas = this.#y.techos.map((techo, k) => {
      const s = new Stave(x, this.#y0 + techo - AIRE * LINEA, ancho);
      this.#vestir(s, n);
      if (primero) this.#encabezar(s, this.#claves[k] ?? 'treble', n);
      return s;
    });
    if (this.#o.cuerdas !== null) {
      const tab = new TabStave(x, this.#y0 + this.#y.tab - AIRE * CUERDA, ancho, {
        numLines: this.#o.cuerdas,
        spacingBetweenLinesPx: CUERDA
      });
      this.#vestir(tab, n);
      if (primero) tab.addTabGlyph();
      pautas.push(tab);
    }
    if (primero) Stave.formatBegModifiers(pautas);
    const empieza = Math.max(...pautas.map((s) => s.getNoteStartX()));
    for (const s of pautas) s.setNoteStartX(empieza).setContext(this.#ctx).draw();
    const [a, b] = [pautas[0], pautas.at(-1)];
    if (primero && a && b && a !== b) {
      new StaveConnector(a, b).setType('singleLeft').setContext(this.#ctx).draw();
    }
    return pautas;
  }

  /** Los trastes de cada figura; una nota ligada no se vuelve a pisar. */
  #trastes(v: readonly Escrita[]): { figura: Figura; nota: TabNote | GhostNote }[] {
    return v.map(({ figura }, j) => {
      const anterior = (j > 0 ? v[j - 1] : this.#ultimas[0])?.figura;
      const sitios = figura.tonos.flatMap((t) =>
        anterior?.ligada || t.cuerda === null || t.traste === null
          ? []
          : [{ str: t.cuerda, fret: t.traste }]
      );
      const duration = `${VALORES[figura.valor] ?? 'q'}${figura.puntillo ? 'd' : ''}`;
      if (sitios.length === 0) return { figura, nota: new GhostNote({ duration }) };
      const nota = new TabNote({ positions: sitios, duration });
      nota.setStyle(TINTA);
      return { figura, nota };
    });
  }

  compas(c: CompasNotado, n: number, x: number, ancho: number, primero: boolean) {
    const pautas = this.#pautas(n, x, ancho, primero);
    const empieza = pautas[0]?.getNoteStartX() ?? x;
    const escritas = this.#claves.map((clave, k) => {
      const figuras = c.pentagramas[k] ?? [];
      return figuras.map((figura) => ({
        figura,
        nota: escribir(figura, clave, this.#total, figuras.length === 1)
      }));
    });
    const bateria = this.#o.parte === 'bateria';
    const grupos = escritas.flatMap((v) => tresillos(v));
    const voces = escritas.map((v) =>
      voz(
        v.map((e) => e.nota),
        this.#o.porCompas
      )
    );
    if (!bateria) for (const v of voces) Accidental.applyAccidentals([v], this.#tono);
    const barras = escritas.flatMap((v) =>
      Beam.generateBeams(
        v.map((e) => e.nota),
        { groups: [new Fraction(1, 4)], ...(bateria ? { stemDirection: Stem.UP } : {}) }
      )
    );
    // Al unir corcheas, VexFlow baja los tresillos que empiezan en un silencio.
    for (const g of grupos) g.setTupletLocation(Tuplet.LOCATION_TOP);
    if (this.#o.cuerdas !== null) {
      const pisadas = this.#trastes(escritas[0] ?? []);
      tresillos(pisadas);
      voces.push(
        voz(
          pisadas.map((e) => e.nota),
          this.#o.porCompas
        )
      );
    }
    const formato = new Formatter();
    for (const v of voces) formato.joinVoices([v]);
    formato.format(voces, Math.max(30, x + ancho - empieza - MARGEN));
    voces.forEach((v, k) => {
      const s = pautas[k];
      if (s) v.draw(this.#ctx, s);
    });
    for (const b of barras) b.setStyle(TINTA);
    for (const d of [...barras, ...grupos]) d.setContext(this.#ctx).draw();

    escritas.forEach((v, k) => {
      for (const e of v) {
        if (!bateria) this.#ligaduras.push(...ligar(this.#ultimas[k], e));
        this.#ultimas[k] = e;
      }
    });
    const guia = escritas.reduce((a, b) => (b.length > a.length ? b : a), escritas[0] ?? []);
    this.#textos(
      n,
      escritas[0] ?? [],
      lugares(guia, empieza, x + ancho, this.#total),
      primero && n > 0 ? x : null
    );
  }

  /** Los acordes encima, la letra debajo y el número al empezar la línea. */
  #textos(
    n: number,
    voz1: readonly Escrita[],
    lugar: (paso: number) => number,
    numero: number | null
  ) {
    const ctx = this.#ctx;
    ctx.save();
    ctx.setFont(this.#familia, `${ACORDE}px`, '700');
    // Fuera de la página, WebKit mide cero: nunca menos de lo que ocupa a ojo.
    const mide = (texto: string, tam: number) =>
      Math.max(ctx.measureText(texto).width, texto.length * tam * 0.55);
    let libre = 0;
    for (const a of this.#o.acordes[n] ?? []) {
      const en = Math.max(lugar(a.paso), libre);
      ctx.fillText(a.nombre, en, this.#y0 + ACORDE);
      libre = en + mide(a.nombre, ACORDE) + 6;
    }
    ctx.setFont(this.#familia, `${LETRA}px`, '400');
    libre = 0;
    for (const { figura, nota } of voz1) {
      if (!figura.palabra) continue;
      const largo = mide(figura.palabra, LETRA);
      const en = Math.max(nota.getAbsoluteX() + 5 - largo / 2, libre);
      libre = en + largo + 5;
      ctx.fillText(figura.palabra, en, this.#y0 + this.#y.letra + LETRA);
    }
    if (numero !== null) {
      ctx.setFont(this.#familia, '10px', '400');
      ctx.fillText(String(n + 1), numero, this.#y0 + (this.#y.techos[0] ?? 0) - 6);
    }
    ctx.restore();
  }

  /** Las ligaduras van al final: algunas pasan a la línea de abajo. */
  acabar(sigue: boolean) {
    for (const u of this.#ultimas) {
      if (!sigue || !u?.figura.ligada || u.figura.tonos.length === 0) continue;
      const todas = u.figura.tonos.map((_, i) => i);
      this.#ligaduras.push(
        new StaveTie({ firstNote: u.nota, firstIndexes: todas, lastIndexes: todas })
      );
    }
    for (const l of this.#ligaduras) l.setContext(this.#ctx).draw();
  }
}

/** Dibuja los compases `[desde, hasta)` en una línea que empieza en `(x0, y0)`. */
export function dibujar(
  ctx: RenderContext,
  o: Obra,
  [desde, hasta]: readonly [number, number],
  ancho: number,
  x0 = 0,
  y0 = 0
): Dibujado {
  const suyos = o.compases.slice(desde, hasta);
  const linea = new Linea(ctx, o, suyos, y0);
  const naturales = suyos.map((c, i) => anchoDe(c, o.acordes[desde + i] ?? []));
  const inicial = cabecera(o, desde === 0);
  const suma = naturales.reduce((a, b) => a + b, 0);
  // La última línea no se estira hasta el margen si le falta mucho.
  const cabe = (ancho - inicial - 2) / suma;
  const estira = hasta === o.compases.length ? Math.min(cabe, 1.35) : cabe;
  const cajas: Caja[] = [];
  let x = x0 + 1;
  suyos.forEach((c, i) => {
    const suyo = (naturales[i] ?? 0) * estira + (i === 0 ? inicial : 0);
    linea.compas(c, desde + i, x, suyo, i === 0);
    cajas.push({ compas: desde + i, x, ancho: suyo });
    x += suyo;
  });
  linea.acabar(hasta < o.compases.length);
  return { alto: linea.alto, cajas };
}
