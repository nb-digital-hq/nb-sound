import { GRUPOS_TEMAS } from './ordenTemas';
export { GRUPOS_TEMAS };
/** Catálogo maestro de la suite; se carga a demanda. */
import catalogo from './temas_suite.json';
export interface ColoresV1 {
  readonly fondo: string;
  readonly fondoElevado: string;
  readonly superficie: string;
  readonly superficieAlt: string;
  readonly borde: string;
  readonly texto: string;
  readonly textoSec: string;
  readonly textoMuted: string;
  readonly acento: string;
  readonly acentoFuerte: string;
  readonly hover: string;
  readonly seleccion: string;
  readonly exito: string;
  readonly peligro: string;
  readonly advertencia: string;
}

export interface TemaDelCatalogo {
  readonly id: string;
  readonly nombre: string;
  readonly colores: ColoresV1;
  readonly grupo: string;
  readonly modo: string;
  readonly papel: boolean;
  readonly semillaMarca: string;
}

export const TEMAS: readonly TemaDelCatalogo[] = GRUPOS_TEMAS.flatMap((grupo) =>
  catalogo.temas
    .filter((t) => t.grupo === grupo)
    .map((t) => ({
      ...t,
      colores: { ...t.colores, hover: t.colores.superficieAlt, seleccion: t.colores.superficieAlt }
    }))
);
