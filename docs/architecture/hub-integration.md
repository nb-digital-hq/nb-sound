# Integración con NB Hub

> **Estado:** Implementado. Verificado en Linux; en Windows y macOS se compila y se prueba en la CI sin ejecutarse
> en un equipo real. Decisiones: [ADR-013](../adr/013-hub-shared-frequency.md) a
> [ADR-017](../adr/017-hub-persistent-authorization.md).

NB Hub es el instalador y centro de mando de la suite NB Digital. NB Sound funciona igual sin él; con él,
comparte la frecuencia de las copias, se deja instalar y actualizar y se integra con el resto de la suite.

## Lo que comparte: la frecuencia de las copias

NB Hub puede leer y cambiar cada cuánto NB Sound hace copias de seguridad, y recibir los cambios. NB Sound
sigue siendo el dueño: valida, guarda la preferencia y su revisión en una sola transacción y resuelve los conflictos
diciendo que el valor cambió desde otro control. Ninguna otra preferencia, archivo, reproducción ni restauración es
accesible por ese enlace.

## Lo que añade la 1.1

Va por canales locales distintos del enlace anterior. La decisión y el detalle están en
[ADR-023](../adr/023-suite-integration.md).

- **Tablero:** NB Sound publica lo que suena y atiende pausar, siguiente, anterior, buscar y abrir. Un gesto repetido por
  dos caminos en menos de 900 ms cuenta una vez.
- **NB Spotlight:** responde con canciones de la biblioteca.
- **Copias `.nbbackup`:** las automáticas van cifradas, con la clave que sirve NB Hub o con la frase escrita a mano.
- **Modelos:** un solo almacén para la suite. Antes de descargar, NB Sound pregunta a NB Hub (`ResolveModel`) si ya tiene
  el archivo, y comprueba su huella.
- **Funciones con NB Books y NB SelfCare,** apagadas de fábrica.

## El enlace

- **Iniciado por NB Hub.** Las credenciales llegan por un canal privado heredado del supervisor, nunca por
  argumentos, entorno ni disco. El enlace caduca a los 15 minutos y se renueva por ese mismo canal
  ([ADR-014](../adr/014-hub-link-renewal.md)).
- **NB Sound abierto por separado.** NB Sound publica un anuncio local con su aplicación, su PID, su protocolo
  y su punto de conexión, sin rutas ni datos de la biblioteca. NB Hub demuestra su identidad Ed25519 con un
  desafío de un solo uso y NB Sound pide consentimiento en su propia ventana.
- **Autorizaciones recordadas** en `autorizaciones-hub.sqlite3`, fuera de la biblioteca y de la copia de
  seguridad. Se revocan en Ajustes, NB Hub; revocar cierra al momento las sesiones de esa concesión.
- **Una sola instancia.** Una segunda apertura activa la ventana existente en lugar de abrir otra autoridad.

El transporte local en `nb_protocol::local` ofrece sockets Unix y Named Pipes en Windows. El identificador de
perfil conserva los bytes de la ruta canónica en Unix y utiliza UTF-16LE en Windows, y el bloqueo de instancia
se adquiere antes de abrir la biblioteca. El anuncio `rendezvous` local opera en Linux mientras se extiende el
descubrimiento nativo al resto de plataformas; las pruebas locales no sustituyen una ejecución en cada sistema.

## Propiedad, revisiones y extensibilidad

`capacidades_compartidas.rs` registra y resuelve únicamente adaptadores implementados: `backup.frequency` v1,
recurso `schedule`. Cada adaptación conserva su propietario y su permiso; los ámbitos desconocidos se rechazan.
No se anuncian capacidades futuras como disponibles.

Sound confirma valor y secuencia monotónica dentro de `BEGIN IMMEDIATE`; publica después del commit. La interfaz
se suscribe antes de consultar y descarta respuestas atrasadas de la misma época. La observación local se despierta
al confirmar un cambio en cualquiera de los dos controles. Repetir el valor confirmado no incrementa la revisión
ni produce eco. Tras desconexión se consulta una instantánea; una revisión de otra época entra en conflicto y no se
reintenta una escritura cuyo resultado se desconoce. Las autorizaciones usan revisión y generación propias para
invalidar sesiones y diálogos al revocar. Un registro corrupto falla cerrado; revocar y permitir nuevas solicitudes
recupera permisos dañados sin conceder acceso automáticamente.

**NB Cloud y NB Turbo son exclusivos de NB Hub.** Ninguna app pilar administra, muta ni inicia por su cuenta
sincronizaciones de nube o tareas Turbo. Sound no expone su canal administrativo ni incluye esos servicios en su
registro de capacidades compartidas.

## La instalación administrada (Linux)

Una copia instalada por NB Hub lleva la marca `.nb-hub-managed` junto al ejecutable y mantiene un bloqueo
compartido mientras corre; el actualizador propio de NB Sound se aparta y Ajustes dice que esa instalación se
actualiza desde NB Hub ([ADR-015](../adr/015-hub-managed-install.md)).

## Lo que Ajustes delega

`hub_estado` informa `gestionada` (la instalación administrada) y `vinculada` (al menos una autorización recordada
y vigente). Con `vinculada`, la copia de seguridad de Ajustes, Biblioteca, se sustituye por el aviso **Gestionado en
NB Hub**; con `gestionada`, la búsqueda de actualizaciones; con las dos, la sección Agregados. Ante un fallo al
consultar, los dos valen `false`: nunca se esconde un control por una duda. Inteligencia artificial no se delega:
es el consentimiento de un servicio en línea de NB Sound, no una descarga de modelos. El aviso lleva a la sección
NB Hub de Ajustes; abrir la aplicación NB Hub desde NB Sound no existe todavía y requiere su propia decisión.

## El catálogo firmado

Cada publicación lleva `hub-catalog.json` y su firma, con los siete artefactos de la versión, su tamaño, su huella
y su caducidad ([ADR-016](../adr/016-hub-catalog.md)). Lo produce `src-tauri/tools/publicar_catalogo.rs` y lo
firma la CI con la clave editorial ([publicación](../developer/releases.md)).

## Bibliotecas compartidas

`nb-protocol` y `nb-capability` (Apache-2.0) llegan como una exportación sellada en `src-tauri/vendor/nb-shared`, con
su manifiesto de huellas. `check-shared` comprueba el inventario sin necesitar el repositorio de NB Hub.

## NB Hub en segundo plano

Mientras NB Sound está abierta, `vigia_hub` mantiene NB Hub en marcha sin ventana, como un lanzador: si Hub está
instalado y no corre, lo arranca con `--segundo-plano`, y si se cierra a la fuerza lo vuelve a arrancar. Solo respeta
el cierre hecho desde «Salir de NB Hub» y espera mientras Hub se actualiza. Sin Hub instalado no hace nada: NB Sound
funciona completa por su cuenta. El acuerdo entre ambos (carpeta compartida, cerrojo y marcas) está descrito en el
contrato de residencia de NB Hub.
