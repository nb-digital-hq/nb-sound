/** La pantalla gigante del fondo del escenario. */
import {
  CanvasTexture,
  Color,
  Group,
  Mesh,
  MeshBasicMaterial,
  PlaneGeometry,
  SRGBColorSpace
} from 'three';

import type { Cuadro } from '../cuadro';
import { type Cartelera, LienzoPantalla } from '../lienzo';
import type { Recinto } from './recintos';

export class PantallaGigante {
  readonly grupo = new Group();
  #lienzo: LienzoPantalla;
  #textura: CanvasTexture;
  #mat: MeshBasicMaterial;
  #colores: [string, string];

  constructor(r: Recinto, colores: readonly [Color, Color]) {
    const { centro, ancho, alto } = r.pantalla;
    const claro = new Color(1, 1, 1);
    this.#colores = colores.map((c) => c.clone().lerp(claro, 0.12).getStyle()) as [string, string];
    this.#lienzo = new LienzoPantalla(ancho / alto);
    this.#textura = new CanvasTexture(this.#lienzo.lienzo);
    this.#textura.colorSpace = SRGBColorSpace;
    this.#mat = new MeshBasicMaterial({ map: this.#textura, fog: false, toneMapped: false });
    const m = new Mesh(new PlaneGeometry(ancho, alto), this.#mat);
    m.position.set(...centro);
    this.grupo.add(m);
  }

  mover(c: Cuadro, que: Cartelera, familia: string) {
    // La luz de la pantalla late un poco con el bombo.
    this.#mat.color.setScalar((c.toca ? 0.84 + 0.16 * c.bombo : 0.85) * 1.35);
    if (this.#lienzo.mover(c, que, this.#colores, familia)) this.#textura.needsUpdate = true;
  }

  soltar() {
    this.#textura.dispose();
  }
}
