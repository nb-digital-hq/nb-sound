/**
 * De qué está hecha una persona: piel, pelo y ropa. Son los materiales de Three.js
 * con dos retoques: el mapa de zonas dice qué se tiñe y qué se queda como es, y la
 * piel deja pasar algo de luz en el borde de la sombra.
 */
import { Color, DoubleSide, FrontSide, MeshStandardMaterial, type Texture, Vector3 } from 'three';

import { MATERIAL } from '../colores';
import type { Persona, PersonaFicha } from './recursos';

/** El color que las luces de atrás dejan en los bordes: es el mismo para todos. */
export const CONTORNO = { value: new Color(MATERIAL.contorno) };

/** De qué colores va alguien; `null` deja el suyo. */
export interface Tintes {
  piel: string | null;
  pelo: string | null;
  arriba: string | null;
  abajo: string | null;
}

const luz = (c: { r: number; g: number; b: number }) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;

interface Uniformes {
  uPiel: { value: Vector3 };
  uPelo: { value: Vector3 };
  uPeloLuz: { value: number };
  uArriba: { value: Vector3 };
  uAbajo: { value: Vector3 };
  uTelaLuz: { value: Vector3 };
}

/** Por cuánto se multiplica la piel de la foto para llegar al tono pedido. */
function hacia(tono: string | null, f: PersonaFicha): Vector3 {
  if (!tono) return new Vector3(1, 1, 1);
  const c = new Color(tono);
  const [r, g, b] = f.piel;
  return new Vector3(c.r / r, c.g / g, c.b / b).clampScalar(0.08, 2.4);
}

/** Un negativo: la tela o el pelo se quedan como son. */
const NADA = -1;
const colorDe = (c: string | null): Vector3 => {
  if (!c) return new Vector3(NADA, 0, 0);
  const { r, g, b } = new Color(c);
  return new Vector3(r, g, b);
};

function uniformes(f: PersonaFicha, t: Tintes): Uniformes {
  const [r, g, b] = f.pelo;
  return {
    uPiel: { value: hacia(t.piel, f) },
    uPelo: { value: colorDe(f.gorro ? null : t.pelo) },
    uPeloLuz: { value: Math.max(0.004, luz({ r, g, b })) },
    uArriba: { value: colorDe(f.telas[0] ? t.arriba : null) },
    uAbajo: { value: colorDe(f.telas[1] ? t.abajo : null) },
    uTelaLuz: { value: new Vector3(f.telas[0] || 1, f.telas[1] || 1, 0) }
  };
}

const CABECERA = /* glsl */ `
#include <common>
uniform sampler2D uZonas;
uniform vec3 uContorno, uPiel, uPelo, uArriba, uAbajo, uTelaLuz;
uniform float uPeloLuz;
vec3 vZona;
float vBoca = 0.0;
float claridad(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
// El dibujo de la prenda —arrugas, costuras— con otro color.
vec3 tenir(vec3 c, vec3 color, float luz, float zona) {
  if (color.r < 0.0 || zona < 0.004) return c;
  float k = clamp(claridad(c) / luz, 0.0, 3.0);
  // Las telas claras no pueden pasar de blancas ni las negras perder el relieve.
  vec3 t = color * pow(k, 0.85) + vec3(0.006) * k;
  return mix(c, min(t, vec3(0.82)), zona);
}`;

const DE_CARA = /* glsl */ `
#include <map_fragment>
vZona = texture2D(uZonas, vMapUv).rgb;
diffuseColor.rgb = mix(diffuseColor.rgb, min(diffuseColor.rgb * uPiel, vec3(0.9)), vZona.r);
diffuseColor.rgb = tenir(diffuseColor.rgb, uPelo, uPeloLuz, vZona.g);
// Los dientes y la lengua, siempre en esa esquina: dentro de la boca apenas entra luz.
vBoca = step(vMapUv.x, 0.13) * step(0.6, vMapUv.y);`;

const DE_CUERPO = /* glsl */ `
#include <map_fragment>
vZona = texture2D(uZonas, vMapUv).rgb;
diffuseColor.rgb = mix(diffuseColor.rgb, min(diffuseColor.rgb * uPiel, vec3(0.9)), vZona.r);
diffuseColor.rgb = tenir(diffuseColor.rgb, uArriba, uTelaLuz.x, vZona.g);
diffuseColor.rgb = tenir(diffuseColor.rgb, uAbajo, uTelaLuz.y, vZona.b);`;

const DE_PELO = /* glsl */ `
#include <map_fragment>
vZona = vec3(0.0);
diffuseColor.rgb = tenir(diffuseColor.rgb, uPelo, uPeloLuz, 1.0);`;

/** Los ojos brillan; están siempre en el mismo sitio de la textura. */
const BRILLO_CARA = /* glsl */ `
float roughnessFactor = mix(0.62, clamp(vZona.b * 0.9, 0.34, 0.75), vZona.r);
roughnessFactor = mix(0.08, roughnessFactor, smoothstep(0.045, 0.06, distance(vMapUv, vec2(0.258, 0.925))));`;
const BRILLO_CUERPO = /* glsl */ `float roughnessFactor = mix(roughness, 0.5, vZona.r);`;
const BRILLO_PELO = /* glsl */ `float roughnessFactor = roughness;`;

const LUZ = /* glsl */ `
#include <lights_fragment_end>
{
  float l = claridad(reflectedLight.directDiffuse);
  float d = claridad(diffuseColor.rgb) + 0.02;
  float borde = (1.0 - smoothstep(0.0, 0.5, l / d)) * smoothstep(0.004, 0.12, l / d);
  reflectedLight.directDiffuse += vec3(0.24, 0.07, 0.04) * diffuseColor.rgb * borde * vZona.r;
}`;

const BORDE = /* glsl */ `
{
  float b = pow(1.0 - clamp(dot(normalize(vViewPosition), normal), 0.0, 1.0), 4.0);
  outgoingLight += uContorno * b * 0.16 * (0.25 + diffuseColor.rgb) * smoothstep(-0.3, 0.8, normal.y) * (1.0 - vBoca);
  outgoingLight *= 1.0 - 0.6 * vBoca;
  // Con foco y fuego a la vez, la luz de más se reparte en vez de quemar la cara.
  float fuerte = max(outgoingLight.r, max(outgoingLight.g, outgoingLight.b));
  if (fuerte > 0.8) outgoingLight *= (0.8 + (fuerte - 0.8) / (1.0 + (fuerte - 0.8) * 1.3)) / fuerte;
}
#include <opaque_fragment>`;

function retocar(
  m: MeshStandardMaterial,
  u: Uniformes,
  zonas: Texture | undefined,
  mapa: string,
  brillo: string,
  clave: string
) {
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, u, { uContorno: CONTORNO, uZonas: { value: zonas ?? null } });
    s.fragmentShader = s.fragmentShader
      .replace('#include <common>', CABECERA)
      .replace('#include <map_fragment>', mapa)
      .replace('#include <roughnessmap_fragment>', brillo)
      .replace('#include <lights_fragment_end>', LUZ)
      .replace('#include <opaque_fragment>', BORDE);
  };
  m.customProgramCacheKey = () => `persona ${clave}`;
  return m;
}

export interface MaterialesPersona {
  cara: MeshStandardMaterial;
  cuerpo: MeshStandardMaterial;
  pelo: MeshStandardMaterial;
  gafas: MeshStandardMaterial;
}

export function materialesDe(p: Persona, t: Tintes): MaterialesPersona {
  const x = (n: string) => p.texturas.get(n);
  const u = uniformes(p.ficha, t);
  const con = (mapa: string, relieve: string, roughness: number, fuerza: number) => {
    const m = new MeshStandardMaterial({ roughness, map: x(mapa) ?? null });
    const n = x(relieve);
    if (n) {
      m.normalMap = n;
      m.normalScale.setScalar(fuerza);
    }
    return m;
  };
  // El pelo son láminas con transparencia: se recorta en vez de mezclarse, que no
  // obliga a ordenar, y el suavizado de bordes le quita los dientes.
  const pelo = new MeshStandardMaterial({
    map: x('pelo') ?? null,
    roughness: 0.55,
    side: DoubleSide,
    alphaTest: 0.32,
    alphaToCoverage: true
  });
  return {
    cara: retocar(
      con('cara', 'cara-relieve', 0.5, 0.9),
      u,
      x('cara-zonas'),
      DE_CARA,
      BRILLO_CARA,
      'cara'
    ),
    cuerpo: retocar(
      con('cuerpo', 'cuerpo-relieve', 0.82, 1),
      u,
      x('cuerpo-zonas'),
      DE_CUERPO,
      BRILLO_CUERPO,
      'cuerpo'
    ),
    pelo: retocar(pelo, u, undefined, DE_PELO, BRILLO_PELO, 'pelo'),
    gafas: new MeshStandardMaterial({
      color: MATERIAL.negro,
      roughness: 0.25,
      metalness: 0.3,
      side: FrontSide
    })
  };
}
