/**
 * La galería: las cuarenta personas que pueden subir al escenario, con lo que hace
 * falta para elegir entre ellas sin cargarlas. Son personas inventadas, de Microsoft
 * Rocketbox (`scripts/gente.mjs`, ADR-027): ninguna es nadie de verdad.
 */
export type Estilo = 'rock' | 'urbano' | 'elegante' | 'libre';

export interface Rasgos {
  id: string;
  /** Cuerpo de mujer. */
  mujer: boolean;
  /** Largo del pelo, como en la foto: 0 sin él, 1 corto o recogido, 2 media melena, 3 largo. */
  largo: 0 | 1 | 2 | 3;
  /** 0 sin barba, 1 de pocos días, 2 poblada. */
  barba: 0 | 1 | 2;
  piel: string;
  pelo: string;
  estilos: readonly Estilo[];
  /** Lo que lleva en la cabeza tapa el pelo y no se tiñe. */
  cubre: boolean;
  /** Ya lleva gafas puestas. */
  gafas: boolean;
}

type Fila = readonly [
  id: string,
  largo: Rasgos['largo'],
  barba: Rasgos['barba'],
  piel: string,
  pelo: string,
  estilos: string,
  extra?: 'cubre' | 'gafas'
];

const FILAS: readonly Fila[] = [
  ['m01', 1, 0, '#ac744a', '#2d1f13', 'elegante'],
  ['m02', 2, 0, '#c88d6f', '#785c43', 'elegante', 'gafas'],
  ['m03', 1, 0, '#ce9576', '#432e23', 'elegante'],
  ['m04', 1, 0, '#c89273', '#96714d', 'libre'],
  ['m05', 1, 0, '#cb9073', '#442e23', 'elegante'],
  ['m06', 2, 0, '#c3876b', '#201812', 'urbano libre'],
  ['m07', 1, 0, '#cb9173', '#b38f65', 'rock urbano'],
  ['m08', 2, 0, '#c98d6d', '#301f18', 'libre elegante'],
  ['m09', 0, 0, '#bd8763', '#c6c2bf', 'libre', 'cubre'],
  ['m10', 1, 0, '#cb9575', '#513727', 'rock elegante'],
  ['m11', 3, 0, '#c28f6f', '#3a281c', 'rock libre'],
  ['m12', 1, 0, '#c68c65', '#432e1b', 'elegante libre'],
  ['m13', 2, 0, '#c28969', '#402a1f', 'urbano rock'],
  ['m14', 1, 0, '#c68b69', '#b18d65', 'rock libre'],
  ['m15', 3, 0, '#c38668', '#67432d', 'elegante libre'],
  ['m16', 1, 0, '#ce9371', '#97714f', 'libre'],
  ['m17', 2, 0, '#c38b6a', '#c19e71', 'urbano libre'],
  ['m18', 2, 0, '#c78a5b', '#3a2516', 'urbano elegante'],
  ['m19', 1, 0, '#bf8c6b', '#35261c', 'rock urbano'],
  ['h01', 1, 0, '#c58e72', '#412b21', 'elegante'],
  ['h02', 0, 0, '#b47a62', '#a86b52', 'elegante rock'],
  ['h03', 1, 0, '#9e6b4d', '#4f3625', 'elegante urbano'],
  ['h04', 1, 0, '#bf8e73', '#442e22', 'libre'],
  ['h05', 1, 0, '#c89677', '#483427', 'libre elegante'],
  ['h06', 1, 1, '#b87c64', '#8a6858', 'elegante'],
  ['h07', 2, 0, '#775039', '#352419', 'urbano rock'],
  ['h08', 1, 2, '#c28d75', '#5a4235', 'libre'],
  ['h09', 2, 0, '#cb9374', '#563b2a', 'libre rock'],
  ['h10', 1, 1, '#b67d5b', '#513424', 'rock elegante'],
  ['h11', 1, 0, '#c68c6c', '#654531', 'libre elegante'],
  ['h12', 3, 0, '#c4916f', '#433327', 'rock'],
  ['h13', 1, 0, '#ca8f5d', '#3a2514', 'urbano'],
  ['h14', 1, 0, '#e39f80', '#7a523c', 'rock libre'],
  ['h15', 0, 0, '#65422f', '#231811', 'rock urbano libre'],
  ['h16', 1, 0, '#cf9b7d', '#ac8965', 'libre rock'],
  ['h17', 0, 1, '#8e603d', '#291f15', 'urbano', 'cubre'],
  ['h18', 0, 0, '#533122', '#58514e', 'urbano', 'cubre'],
  ['h19', 1, 0, '#b98370', '#51352a', 'rock urbano'],
  ['h20', 0, 2, '#6e4839', '#654635', 'rock libre', 'cubre'],
  ['h21', 0, 1, '#8f603d', '#806f5a', 'libre', 'cubre']
];

export const GENTE: readonly Rasgos[] = FILAS.map(
  ([id, largo, barba, piel, pelo, estilos, extra]) => ({
    id,
    mujer: id.startsWith('m'),
    largo,
    barba,
    piel,
    pelo,
    estilos: estilos.split(' ') as Estilo[],
    cubre: extra === 'cubre',
    gafas: extra === 'gafas'
  })
);

const DE = new Map(GENTE.map((p) => [p.id, p]));

export const rasgosDe = (id: string): Rasgos => DE.get(id) ?? (GENTE[0] as Rasgos);
/** Quien se pide o, si ya no está en la galería, alguien que sí. */
export const existe = (id: string): string => rasgosDe(id).id;
