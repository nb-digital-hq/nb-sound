/** Unas gafas de sol, a la medida de la cara que las lleva. */
import { ExtrudeGeometry, type Group, MeshStandardMaterial, Shape, type Vector3 } from 'three';

import { MATERIAL } from '../colores';
import { bloque } from './instrumentos';
import { fundir, grupo, material, pieza } from './piezas';

const MEDIO = 0.029;

/** Una lente: más ancha arriba y con los cantos redondos. */
function lente(s: 1 | -1, k: number): Shape {
  const f = new Shape();
  const [w, h] = [MEDIO * k, 0.02 * k];
  f.moveTo(-s * w, h * 0.7);
  f.bezierCurveTo(-s * w, h * 1.05, s * w, h * 1.1, s * w * 1.04, h * 0.75);
  f.bezierCurveTo(s * w * 1.05, -h * 0.5, s * w * 0.6, -h * 1.1, 0, -h * 1.1);
  f.bezierCurveTo(-s * w * 0.75, -h * 1.1, -s * w, -h * 0.4, -s * w, h * 0.7);
  return f;
}

/** `ojo` es el izquierdo; `frente`, hasta dónde llega la cara a la altura de las cejas. */
export function gafasDeSol(ojo: Vector3, frente: number): Group {
  const montura = material(MATERIAL.negro, { brillo: 0.22 });
  const cristal = new MeshStandardMaterial({
    color: MATERIAL.negro,
    roughness: 0.04,
    metalness: 0.6
  });
  const g = grupo();
  const z = frente - ojo.z - 0.004;
  for (const s of [1, -1] as const) {
    const marco = lente(s, 1.12);
    marco.holes.push(lente(s, 0.95));
    const m = new ExtrudeGeometry(marco, {
      depth: 0.003,
      bevelSize: 0.0008,
      bevelThickness: 0.0008,
      bevelSegments: 2,
      curveSegments: 14
    });
    const c = new ExtrudeGeometry(lente(s, 0.98), {
      depth: 0.001,
      bevelEnabled: false,
      curveSegments: 14
    });
    const x = s * (ojo.x + 0.002);
    g.add(
      pieza(m, montura, 1, [x, 0, z], [0, s * 0.12, 0]),
      pieza(c, cristal, 1, [x, 0, z + 0.001], [0, s * 0.12, 0]),
      bloque(
        montura,
        [0.0035, 0.009, 0.125],
        [s * (ojo.x + 0.0385), 0.012, z - 0.065],
        [0.03, s * 0.03, 0],
        0.0015
      )
    );
  }
  g.add(bloque(montura, [0.02, 0.005, 0.004], [0, 0.007, z + 0.002], [0, 0, 0], 0.0015));
  fundir(g);
  g.position.set(0, ojo.y, ojo.z);
  return g;
}
