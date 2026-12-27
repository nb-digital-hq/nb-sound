import type { CompasNotado, Hoja, Parte } from '#lib/core/ipc/musico.ts';

import { PULSO } from './compas.ts';
import type { Obra } from './grabado.ts';
import { rejilla } from './hoja.ts';
import { conBemoles, type Notacion, nombreAcorde, quintas } from './teoria.ts';

/** Lo que se dibuja: una parte con los acordes encima. */
export function obraDe(
  h: Hoja,
  compases: readonly CompasNotado[],
  parte: Parte,
  cuerdas: number | null,
  notacion: Notacion
): Obra {
  const bemoles = conBemoles(h.tonalidad);
  let antes: number | null = null;
  const acordes = rejilla(h).map((c) =>
    c.pulsos.flatMap((i, pulso) => {
      const a = i === null ? null : h.acordes[i]?.acorde;
      const nuevo = i !== antes;
      antes = i;
      return a && nuevo
        ? [{ paso: pulso * PULSO, nombre: nombreAcorde(a, bemoles, notacion) }]
        : [];
    })
  );
  return {
    compases,
    parte,
    cuerdas: parte === 'bateria' ? null : cuerdas,
    quintas: quintas(h.tonalidad),
    porCompas: h.metrica.porCompas,
    acordes
  };
}
