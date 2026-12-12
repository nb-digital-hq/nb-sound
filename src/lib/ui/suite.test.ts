import './generadorM3';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { aplicarLenguaje } from './lenguajes/aplicar';
import { DESIGN_STYLES, parseDesignStyle } from './lenguajes/base/contrato';
import migraciones from './migracion-temas.json';
import { migrarTema, TEMA_DE_FABRICA } from './migracionTemas';
import { popupPosition } from './popup';
import { aplicarTema, variablesDeTema } from './tema';
import { GRUPOS_TEMAS, TEMAS } from './temas';

function luminancia(hex: string) {
  const c = [1, 3, 5]
    .map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * (c[0] ?? 0) + 0.7152 * (c[1] ?? 0) + 0.0722 * (c[2] ?? 0);
}
function contraste(a: string, b: string) {
  const x = luminancia(a),
    y = luminancia(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
const fuente = (p: string) => readFileSync(resolve('src', p), 'utf8');

describe('contrato visual V1 de la suite', () => {
  it('ofrece exactamente los 100 temas oficiales ordenados por aplicación y al final los personales', () => {
    expect(TEMAS).toHaveLength(100);
    expect(new Set(TEMAS.map((t) => t.id)).size).toBe(100);
    expect([...new Set(TEMAS.map((t) => t.grupo))]).toEqual(GRUPOS_TEMAS);
    for (const grupo of GRUPOS_TEMAS)
      expect(TEMAS.filter((t) => t.grupo === grupo)).toHaveLength(grupo === 'personal' ? 30 : 10);
    expect(TEMAS[0]?.id).toBe(TEMA_DE_FABRICA);
  });
  it('migra todos los IDs anteriores hacia temas existentes, de forma idempotente', async () => {
    expect(Object.keys(migraciones)).toHaveLength(63);
    expect(await migrarTema('negro_puro')).toBe(TEMA_DE_FABRICA);
    for (const id of Object.keys(migraciones)) {
      const nuevo = await migrarTema(id);
      expect(TEMAS.some((t) => t.id === nuevo)).toBe(true);
      expect(await migrarTema(nuevo)).toBe(nuevo);
    }
  });
  it.each(TEMAS)(
    'cada rol de texto calculado conserva contraste legible sobre su fondo ($id)',
    async (tema) => {
      const v = await variablesDeTema(tema);
      for (const rol of [
        'primary',
        'primary-container',
        'secondary-container',
        'error',
        'inverse-surface'
      ]) {
        const on = rol === 'inverse-surface' ? 'inverse-on-surface' : `on-${rol}`;
        expect(
          contraste(v[`--m3c-${rol}`] ?? '', v[`--m3c-${on}`] ?? ''),
          `${tema.id}: ${rol}`
        ).toBeGreaterThanOrEqual(4.5);
      }
    }
  );
  it.each(TEMAS)(
    'el texto y los enlaces son legibles también en superficies elevadas ($id)',
    async (tema) => {
      const v = await variablesDeTema(tema);
      for (const superficie of [
        'surface',
        'surface-container-low',
        'surface-container',
        'surface-container-high',
        'surface-container-highest'
      ]) {
        for (const texto of ['on-surface', 'on-surface-variant', 'primary'])
          expect(
            contraste(v[`--m3c-${superficie}`] ?? '', v[`--m3c-${texto}`] ?? ''),
            `${tema.id}: ${texto}/${superficie}`
          ).toBeGreaterThanOrEqual(4.5);
      }
    }
  );
  it.each(TEMAS)('propaga papel al DOM ($id)', async (tema) => {
    const propiedades = new Map<string, string>();
    const raiz = {
      dataset: {},
      style: {
        [Symbol.iterator]: () => propiedades.keys(),
        setProperty: (k: string, v: string) => propiedades.set(k, v),
        removeProperty: (k: string) => propiedades.delete(k)
      }
    } as unknown as HTMLElement;
    await aplicarTema(raiz, tema.id);
    expect(raiz.dataset.paper).toBe(String(tema.papel));
  });
  it('el color por portada sigue siendo una preferencia independiente', () => {
    expect(fuente('lib/core/apariencia.svelte.ts')).toContain('colorPorPortada: true');
    expect(fuente('lib/ui/ajustes/SeccionesEscucha.svelte')).toContain("cambiar('colorPorPortada'");
  });
  it('admite tres lenguajes, recupera preferencias inválidas y restaura atributos desde la caché', () => {
    expect(DESIGN_STYLES).toEqual(['material', 'cupertino', 'fluent']);
    for (const estilo of DESIGN_STYLES) expect(parseDesignStyle(estilo)).toBe(estilo);
    for (const estilo of [null, '', {}, 'otro']) expect(parseDesignStyle(estilo)).toBe('material');
    const estado = fuente('lib/core/apariencia.svelte.ts');
    const raiz = { dataset: {} } as HTMLElement;
    for (const estilo of DESIGN_STYLES) {
      const cache = JSON.parse(JSON.stringify({ lenguajeDiseno: estilo, papel: true }));
      aplicarLenguaje(raiz, cache.lenguajeDiseno, cache.papel);
      expect(raiz.dataset.style).toBe(estilo);
      expect(raiz.dataset.paper).toBe('true');
    }
    aplicarLenguaje(raiz, 'invalido', false);
    expect(raiz.dataset.style).toBe('material');
    expect(raiz.dataset.paper).toBe('false');
    expect(estado).toContain('aplicarLenguaje(raiz, c.lenguajeDiseno, c.papel)');
    expect(estado).toContain('localStorage.setItem(CACHE, JSON.stringify(c))');
    const css = readFileSync(resolve('src/app.css'), 'utf8');
    const finFluent = css.indexOf(":root[data-style='fluent']");
    expect(finFluent).toBeGreaterThan(-1);
    expect(css.lastIndexOf(":root[data-style][data-movimiento='reducido']")).toBeGreaterThan(
      finFluent
    );
    expect(css.lastIndexOf('@media (prefers-reduced-motion: reduce)')).toBeGreaterThan(finFluent);
  });
  const PROHIBIDOS_TERCEROS =
    /\b(?:Apple|Microsoft|Google|Windows|macOS|iOS|Android|Tahoe|WinUI)\b/;
  const SIN_PREFIJO_NB = /(?<!NB )\b(?:Sound|Books|SelfCare|Capital|Vault|Memory|Hub)\b/;

  function validarDiccionarioI18n(archivo: string): void {
    const texto = fuente(`lib/i18n/${archivo}`);
    expect(texto, archivo).not.toMatch(PROHIBIDOS_TERCEROS);
    for (const linea of texto.split('\n')) {
      const limpia = linea.trimStart();
      if (limpia.startsWith('//') || limpia.startsWith('*') || linea.includes('Emerald Vault')) {
        continue;
      }
      expect(linea, `${archivo}: ${linea}`).not.toMatch(SIN_PREFIJO_NB);
    }
  }

  it('los textos y catálogos no mencionan empresas ni sistemas externos y nombran las apps con NB', () => {
    for (const archivo of readdirSync('src/lib/i18n').filter(
      (f) => f.endsWith('.ts') && !f.endsWith('.test.ts')
    )) {
      validarDiccionarioI18n(archivo);
    }
    expect(JSON.stringify(TEMAS)).not.toMatch(PROHIBIDOS_TERCEROS);
    for (const idioma of ['es', 'en', 'pt']) {
      const texto = fuente(`lib/i18n/${idioma}-aparte.ts`);
      for (const tema of TEMAS) expect(texto).toContain(`${tema.id}:`);
    }
    expect(fuente('lib/ui/lenguajes/base/contrato.ts')).not.toMatch(PROHIBIDOS_TERCEROS);
  });
  it('mantiene la marca estática, pantalla completa global, búsqueda limpia e identidad fuera de Ajustes', () => {
    const nav = fuente('lib/ui/NavLateral.svelte');
    expect(nav).toContain('<div class="marca"');
    expect(nav).not.toContain('href="/"');
    expect(nav).toContain('pantalla.alternar()');
    expect(fuente('lib/ui/BarraSuperior.svelte')).not.toContain('title={t.ayudaAtajo}');
    const ajustes = fuente('lib/ui/ajustes/VistaAjustes.svelte');
    expect(ajustes).not.toMatch(/nombreUsuario|fotoPerfil|perfilCambiarFoto|urlFotoPerfil/);
    expect(ajustes).toContain("id: 'hub'");
    expect(ajustes).toContain("seccionActiva === 'hub'");
  });
});

describe('menús dentro de los límites del viewport', () => {
  it('abre debajo cuando cabe y encima cerca del borde inferior', () => {
    expect(
      popupPosition(
        { left: 100, right: 200, width: 100, top: 100, bottom: 130 },
        200,
        250,
        800,
        600
      ).top
    ).toBe(134);
    const p = popupPosition(
      { left: 100, right: 200, width: 100, top: 550, bottom: 580 },
      200,
      250,
      800,
      600
    );
    expect(p.top + p.height).toBe(546);
  });
  it('ajusta los lados y limita altura y anchura aun con zoom o ventanas pequeñas', () => {
    for (const vw of [80, 300, 800])
      for (const vh of [40, 200, 600]) {
        const p = popupPosition(
          { left: vw - 20, right: vw, width: 100, top: vh / 2, bottom: vh / 2 + 10 },
          400,
          900,
          vw,
          vh
        );
        expect(p.left).toBeGreaterThanOrEqual(8);
        expect(p.left + p.width).toBeLessThanOrEqual(vw - 8);
        expect(p.top).toBeGreaterThanOrEqual(8);
        expect(p.top + p.height).toBeLessThanOrEqual(vh - 8);
      }
  });
});
