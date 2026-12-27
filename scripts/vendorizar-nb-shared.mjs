#!/usr/bin/env node
/**
 * Exporta desde el espacio de trabajo de NB Hub las bibliotecas compartidas que usa
 * NB Sound y las deja en `src-tauri/vendor/nb-shared`, con el mismo formato de
 * manifiesto que `scripts/shared-export.mjs` de NB Hub (lo comprueba `verify.mjs`).
 *
 * Desde la v1.1.0 el paquete lleva, además de `nb-protocol` y `nb-capability`, la
 * fachada `nb-suite` (contrato de integración 1.1) y `nb-backup` (copias `.nbbackup`).
 * `nb-suite` se exporta solo con la característica `copias`: NB Sound no abre su propio
 * nodo de NB Mesh (habla con NB Hub), resuelve sus modelos por la ruta compartida y `ResolveModel` (sin arrastrar el cliente HTTP de `nb-models`) y no controla la entrada
 * del sistema. Sus `#[cfg(feature = …)]` de los módulos no exportados quedan declarados
 * para `check-cfg` y nunca se compilan.
 *
 * Uso: node scripts/vendorizar-nb-shared.mjs <ruta-de-NB_Hub> [--check]
 */

import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(fileURLToPath(new URL('../', import.meta.url)));
const DESTINO = resolve(ROOT, 'src-tauri/vendor/nb-shared');
const CRATES = ['nb-protocol', 'nb-capability', 'nb-backup', 'nb-suite'];

const [hubArg, modo] = process.argv.slice(2);
if (!hubArg || (modo && modo !== '--check')) {
  console.error('USO: vendorizar-nb-shared.mjs <ruta-de-NB_Hub> [--check]');
  process.exit(1);
}
const HUB = resolve(hubArg);
const { digest, inventoryId, manifestName, verifyBundle } = await import(
  resolve(HUB, 'scripts/verify-shared.mjs')
);

async function texto(ruta) {
  return Buffer.from((await readFile(ruta, 'utf8')).replace(/\r\n/g, '\n'));
}

async function fuentes(dir, prefijo) {
  const r = [];
  for (const e of await readdir(dir, { withFileTypes: true })) {
    if (e.isSymbolicLink()) throw new Error('SOURCE_SYMLINK_REJECTED');
    if (e.isDirectory()) r.push(...(await fuentes(resolve(dir, e.name), `${prefijo + e.name}/`)));
    else if (e.isFile() && e.name.endsWith('.rs')) r.push(prefijo + e.name);
    else throw new Error('UNEXPECTED_SHARED_SOURCE');
  }
  return r;
}

/** nb-suite exportada solo con `copias`; el resto de módulos no viajan en el paquete. */
function suiteSoloCopias(toml) {
  const nuevo = toml
    .replace(/^nb-mesh = .*\n/m, '')
    .replace(/^nb-models = .*\n/m, '')
    .replace(/^nb-continuity = .*\n/m, '')
    .replace(
      /\[features\][\s\S]*?\n\n/,
      '[features]\n' +
        '# Exportación para NB Sound: solo `copias`. Los demás módulos removibles viven en\n' +
        '# NB Hub y no se incluyen en este paquete.\n' +
        'default = []\ncopias = ["dep:nb-backup"]\n\n'
    )
    .replace(
      /\[lints\]\nworkspace = true\n?$/,
      '[lints.rust]\nunsafe_code = "forbid"\n' +
        'unexpected_cfgs = { level = "warn", check-cfg = [\'cfg(feature, values("mesh", "modelos", "continuidad", "entrada", "completo"))\'] }\n\n' +
        '[lints.clippy]\nall = { level = "warn", priority = -1 }\n'
    );
  if (nuevo === toml || /nb-mesh|nb-models|nb-continuity/.test(nuevo)) {
    throw new Error('NB_SUITE_MANIFEST_FORMAT_CHANGED');
  }
  return Buffer.from(nuevo);
}

async function esperado() {
  const files = new Map();
  const ws = (await texto(resolve(HUB, 'Cargo.toml'))).toString('utf8');
  if (!/^members = \[[^\n]+\]$/m.test(ws)) throw new Error('WORKSPACE_MEMBERS_FORMAT_CHANGED');
  files.set(
    'Cargo.toml',
    Buffer.from(
      ws.replace(
        /^members = \[[^\n]+\]$/m,
        `members = [${CRATES.map((c) => `"crates/${c}"`).join(', ')}]`
      )
    )
  );
  files.set('LICENSE', await texto(resolve(HUB, 'LICENSE')));
  files.set('verify.mjs', await texto(resolve(HUB, 'scripts/verify-shared.mjs')));
  files.set('.gitignore', Buffer.from('/target/\n/Cargo.lock\n'));
  files.set('.gitattributes', Buffer.from('* text eol=lf\n'));
  files.set('rustfmt.toml', Buffer.from('edition = "2024"\nmax_width = 100\n'));
  files.set(
    'README.md',
    Buffer.from(
      '# Bibliotecas NB compartidas\n\n' +
        'Exportación reproducible de nb-protocol, nb-capability, nb-backup y nb-suite desde NB Hub.\n' +
        'Fuente canónica: nb-hub-workspace. Licencia: Apache 2.0, incluida en LICENSE.\n\n' +
        'nb-suite viaja solo con la característica `copias` (contrato de integración 1.1).\n\n' +
        'No editar estos archivos manualmente. Regenerar con scripts/vendorizar-nb-shared.mjs\n' +
        'de NB Sound a partir del proyecto canónico y revisar el cambio del bundle_id.\n\n' +
        'Verificar desde cualquier carpeta con node <ruta-del-bundle>/verify.mjs.\n' +
        'No requiere el checkout de Hub para verificar o compilar sus dependencias.\n' +
        'La aplicación consumidora fija sus versiones resueltas en su propio Cargo.lock.\n' +
        'Cargo.lock y target locales son salidas de desarrollo excluidas del sello.\n\n' +
        'El manifiesto detecta deriva y corrupción; no es una firma ni prueba de procedencia.\n'
    )
  );
  for (const c of CRATES) {
    const base = `crates/${c}/`;
    const toml = await texto(resolve(HUB, base, 'Cargo.toml'));
    files.set(base + 'Cargo.toml', c === 'nb-suite' ? suiteSoloCopias(toml.toString('utf8')) : toml);
    for (const f of await fuentes(resolve(HUB, base, 'src'), `${base}src/`)) {
      files.set(f, await texto(resolve(HUB, f)));
    }
  }
  const hashes = Object.fromEntries(
    [...files].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)).map(([f, b]) => [f, digest(b)])
  );
  const manifest = {
    format: 1,
    source: 'nb-hub-workspace',
    license: 'Apache-2.0',
    bundle_id: inventoryId(hashes),
    files: hashes
  };
  files.set(manifestName, Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`));
  return { files, manifest };
}

try {
  const { files, manifest } = await esperado();
  if (modo === '--check') {
    const actual = await verifyBundle(DESTINO);
    if (actual.bundle_id !== manifest.bundle_id) throw new Error('BUNDLE_DIFFERS_FROM_CANONICAL_SOURCE');
  } else {
    await rm(resolve(DESTINO, 'crates'), { recursive: true, force: true });
    for (const [f, b] of files) {
      const ruta = resolve(DESTINO, f);
      await mkdir(dirname(ruta), { recursive: true });
      await writeFile(ruta, b);
    }
    await verifyBundle(DESTINO);
  }
  console.log(`Bibliotecas compartidas: ${manifest.bundle_id}`);
} catch (e) {
  console.error(e instanceof Error ? e.message : 'BUNDLE_EXPORT_ERROR');
  process.exitCode = 1;
}
