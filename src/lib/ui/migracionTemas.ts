/** Migración determinista compartida con el runtime; sin escribir desde la caché. */
export const TEMA_DE_FABRICA = 'sound_terciopelo_borgona';
export async function migrarTema(id: string): Promise<string> {
  if (/^(?:sound|hub|books|selfcare|capital|vault|memory|personal)_/.test(id)) return id;
  const { default: migraciones } = await import('./migracion-temas.json');
  return (migraciones as Record<string, string>)[id] ?? id;
}
