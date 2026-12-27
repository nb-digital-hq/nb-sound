# Bibliotecas NB compartidas

Exportación reproducible de nb-protocol, nb-capability, nb-backup y nb-suite desde NB Hub.
Fuente canónica: nb-hub-workspace. Licencia: Apache 2.0, incluida en LICENSE.

nb-suite viaja con las características `copias` y `hub` (contrato de integración 1.1).

No editar estos archivos manualmente. Regenerar con scripts/vendorizar-nb-shared.mjs
de NB Capital a partir del proyecto canónico y revisar el cambio del bundle_id.

Verificar desde cualquier carpeta con node <ruta-del-bundle>/verify.mjs.
No requiere el checkout de Hub para verificar o compilar sus dependencias.
La aplicación consumidora fija sus versiones resueltas en su propio Cargo.lock.
Cargo.lock y target locales son salidas de desarrollo excluidas del sello.

El manifiesto detecta deriva y corrupción; no es una firma ni prueba de procedencia.
