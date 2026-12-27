/**
 * Lo que se refleja en los platillos, los tambores y el barniz de las guitarras: una
 * caja oscura con tiras de luz de los colores del concierto.
 */
import {
  BackSide,
  BoxGeometry,
  Color,
  Mesh,
  MeshBasicMaterial,
  PMREMGenerator,
  Scene,
  type Texture,
  type WebGLRenderer
} from 'three';

import { MATERIAL } from '../colores';

export function entorno(
  r: WebGLRenderer,
  colores: readonly Color[]
): { textura: Texture; soltar: () => void } {
  const e = new Scene();
  const caja = new BoxGeometry();
  const poner = (c: Color, fuerza: number, s: number[], p: number[], dentro = false) => {
    const m = new Mesh(
      caja,
      new MeshBasicMaterial({
        color: c.clone().multiplyScalar(fuerza),
        ...(dentro ? { side: BackSide } : {})
      })
    );
    m.scale.fromArray(s);
    m.position.fromArray(p);
    e.add(m);
  };
  const blanco = new Color(MATERIAL.foco);
  poner(blanco, 0.05, [20, 10, 20], [0, 4, 0], true);
  const [a, b, c] = [0, 1, 2].map((i) => colores[i] ?? blanco) as [Color, Color, Color];
  poner(blanco, 9, [5, 0.1, 1], [0, 8, 5]);
  poner(a, 6, [0.2, 5, 2], [-9, 4, 1]);
  poner(b, 6, [0.2, 5, 2], [9, 4, 1]);
  poner(c, 5, [8, 2, 0.2], [0, 5, -9]);
  poner(a, 5, [1, 0.1, 6], [-4, 8.5, 0]);
  poner(b, 5, [1, 0.1, 6], [4, 8.5, 0]);
  const g = new PMREMGenerator(r);
  const t = g.fromScene(e, 0.03);
  g.dispose();
  caja.dispose();
  e.traverse((o) => {
    if (o instanceof Mesh) (o.material as MeshBasicMaterial).dispose();
  });
  return { textura: t.texture, soltar: () => t.dispose() };
}
