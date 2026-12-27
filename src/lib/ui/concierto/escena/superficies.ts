/**
 * Las superficies grandes del escenario: madera, ladrillo, hormigón y losetas de
 * goma, con fotos de dominio público (Poly Haven, CC0). Mientras llegan se ve su
 * color liso.
 */
import {
  type Color,
  LinearSRGBColorSpace,
  MeshStandardMaterial,
  RepeatWrapping,
  SRGBColorSpace,
  type Texture,
  TextureLoader,
  Vector2
} from 'three';

const fotos = import.meta.glob<string>('../recursos/escenario/*.webp', {
  eager: true,
  query: '?url',
  import: 'default'
});

export type Superficie = 'tablas' | 'tablas-negras' | 'ladrillo' | 'cemento' | 'losetas';

/** Cuántos metros abarca cada foto. */
const METROS: Record<Superficie, number> = {
  tablas: 1.9,
  'tablas-negras': 1.6,
  ladrillo: 1.25,
  cemento: 3.4,
  losetas: 2.4
};

/** `medidas`: el ancho y el largo de la pieza, en metros. */
export function superficie(
  cual: Superficie,
  medidas: readonly [number, number],
  tinte: string | Color,
  { relieve = 1, brillo = 1 }: { relieve?: number; brillo?: number } = {}
): MeshStandardMaterial {
  const m = new MeshStandardMaterial({ color: tinte, roughness: brillo });
  m.normalScale = new Vector2(relieve, relieve);
  // Se dibuja aparte: lo que lleva foto no se puede fundir con lo demás.
  m.userData.suelta = true;
  const poner = (t: Texture, clave: 'map' | 'normalMap' | 'roughnessMap') => {
    t.colorSpace = clave === 'map' ? SRGBColorSpace : LinearSRGBColorSpace;
    t.wrapS = t.wrapT = RepeatWrapping;
    t.repeat.set(medidas[0] / METROS[cual], medidas[1] / METROS[cual]);
    t.anisotropy = 8;
    m[clave] = t;
  };
  const cargar = (sufijo: string) =>
    new TextureLoader().loadAsync(fotos[`../recursos/escenario/${cual}${sufijo}.webp`] ?? '');
  let soltada = false;
  m.addEventListener('dispose', () => {
    soltada = true;
    for (const t of [m.map, m.normalMap, m.roughnessMap]) t?.dispose();
  });
  void Promise.all([cargar(''), cargar('-relieve'), cargar('-brillo')])
    .then(([color, normal, aspereza]) => {
      if (soltada) {
        for (const t of [color, normal, aspereza]) t.dispose();
        return;
      }
      poner(color, 'map');
      poner(normal, 'normalMap');
      poner(aspereza, 'roughnessMap');
      m.needsUpdate = true;
    })
    // Sin la foto queda su color: el concierto sigue.
    .catch(() => undefined);
  return m;
}
