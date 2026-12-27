# ADR-023: Integración con el ecosistema de NB Hub 1.1

**Fecha:** 2026-12-22
**Estado:** Aceptado

## Contexto

NB Hub 1.1 publica módulos removibles para toda la suite (`nb-suite` con `mesh`, `copias`, `modelos` y
`continuidad`), el buzón del tablero, Spotlight NB, NB Mesh 1.1 con un único QR y la continuidad con NB Hub Mobile.
Los contratos son `integracion-suite.md`, `mesh.md`, `continuidad.md`, `respaldos.md` y `modelos-ia.md` de NB Hub.

## Decisión

1. **Dependencia sellada.** `nb-suite` 1.1, `nb-backup` y `nb-protocol`/`nb-capability` 1.1 viajan en
   `src-tauri/vendor/nb-shared` (exportados con `scripts/shared-export.mjs --perfil copias` de NB Hub, bundle `c9bb3541…`, con las características `copias` y `hub`, comprobados por
   `check-shared`; `scripts/vendorizar-nb-shared.mjs` produce el mismo perfil).
   `nb-suite` se exporta solo con `copias`. La feature `suite-copias` de NB Sound (por defecto) se quita con
   `--no-default-features` y la app compila y funciona igual.
2. **Sin nodo propio de NB Mesh.** El vínculo de dispositivos y la confianza son de NB Hub y su QR único. NB Sound
   pide `nb.hub/mesh.presence`, `nb.sound/playback.remote` y `nb.sound/library.sync` (`nb_suite::ambitos_de`).
   NB Hub ya ofrece `mesh_send`/`mesh_receive` en su canal local de apps, pero NB Sound no los usa todavía: el
   mando remoto ya llega por dos caminos (buzón del tablero desde NB Hub Mobile y NB Sound Mobile Connect en la red
   local), la radio es un reloj determinista que el teléfono calcula solo con `/api/v1/radio/stations`.
   Un tercer camino (`acceso::enviar_mesh`/`recibir_mesh`) solo añadiría ecos; queda para cuando haya un dato
   que no viaje ya por esos caminos.
3. **Tablero** (`suite/tablero.rs`): publica `nb.sound.json` con el esquema del contrato y los campos aditivos
   `mando`, `radio` y `escuchaHoyMin`, como mucho una vez por segundo; anuncia `alternar`, `siguiente`, `anterior`,
   `buscar {ms}` y `abrir {ruta?}`, sondea órdenes cada 500 ms y las valida. Sin cambios republica cada 5 minutos
   para que NB Hub la considere activa (ventana de 15 min). Responde Spotlight NB con canciones
   (`nb-sound://pista/<id>`, prefijo de `spotlight::prefijo_accion`, filtradas con `spotlight::valido`); `abrir`
   acepta ese mismo enlace (`{ruta: "nb-sound://pista/12"}`) o la ruta sin esquema. En A ciegas no publica el título.
   `media_control` de NB Hub encaja: `alternar` (también `reproducir`/`pausar`/`detener` cuando cambian el
   estado según `datos.reproduciendo`), `siguiente`, `anterior`, `buscar {ms}` y `abrir`; el volumen va por MPRIS.
4. **Continuidad sin choques** (`suite/mando.rs`): NB Hub Mobile (`continuity.media` → NB Hub → buzón) y NB Sound
   Mobile Connect acaban en el mismo buzón del reproductor. Un gesto que conmuta repetido por el otro camino en
   menos de 900 ms es el eco de una misma pulsación y se descarta; `buscar` gana el último; el escritorio nunca se
   descarta. `datos.mando` dice quién mandó en los últimos 30 s. En el teléfono, NB Sound Mobile expone `destino`
   para que NB Hub Mobile no publique su sesión cuando ya es el mando del PC.
5. **Copias `.nbbackup`** (`suite/copias.rs`): la copia automática es la exportación ZIP de siempre cifrada con
   `nb_backup::automatico` (`nb.sound-AAAAMMDDTHHMMSSZ.nbbackup`, rotación de 3). Llave preferida: la **clave de
   app** que NB Hub sirve con `backup_app_key {app: "nb.sound"}` (`copias::pedir_a_hub` sobre un
   `nb_protocol::client::Client` autenticado; se custodia con `ClaveApp::guardar("nb.sound")`, servicio
   `NB Backup App v1`, y no hace falta la frase). Respaldo manual: la frase escrita en Ajustes (cuenta `nb.sound`).
   Restaurar prueba la clave de app y luego la frase; NB Hub abre ambas con la frase. El canal es
   `nb_suite::acceso::conectar("nb.sound")` (acceso que NB Hub deja en el llavero, servicio
   `NB Hub App Access v1`): `copias::obtener_de_hub_si_falta` se llama en el hilo de la copia automática (nunca
   en el de la ventana) mientras no haya clave guardada; si NB Hub no vinculó NB Sound, está apagado o su Llave
   está bloqueada, se reintenta en la siguiente copia y rige la frase manual. Los perfiles de prueba aislados no
   piden la clave real.
6. **Almacén único de modelos** (`suite/modelos.rs`): los agregados y las voces viven en
   `<ruta compartida>/nb.sound`. La ruta se resuelve con las reglas del contrato (incluido `NB_MODELS_DIR`) sin
   compilar `nb-models`, que trae su propio cliente HTTP y rompería la puerta única de red. Una instalación sin
   agregados adopta el almacén desde el arranque; si ya hay agregados, siguen funcionando y Ajustes ofrece
   moverlos: se aplica al reiniciar, sin sobrescribir y sin borrar el original si la copia no se comprueba. Nada se
   migra en silencio (`modelos-ia.md`). Whisper, las voces de Piper y los traductores (Opus-MT, MADLAD) son
   agregados como los demás y siguen esta misma regla.
   **ResolveModel.** Antes de descargar cada archivo de un agregado, NB Sound pregunta a NB Hub por el canal
   local de apps (`Operation::ResolveModel`, id `nb.sound/<agregado>/<archivo>`, o `nb.sound/<agregado>` para un
   paquete). Solo acepta la referencia si coinciden id, tamaño y SHA-256 con los fijados en su catálogo; entonces
   copia esos bytes (NB Hub sigue siendo su dueño) y los vuelve a verificar como una descarga. Sin NB Hub, sin
   permiso o con otros bytes, el gestor local descarga como siempre, detrás de la puerta de privacidad. Pedir a
   NB Hub no sale del equipo, así que no la necesita. Un perfil de pruebas (`NB_SOUND_TEST_DIR`) nunca pregunta.
7. **Funciones entre apps** (`suite/puentes.rs`), apagadas de fábrica y deshabilitadas con explicación ES/EN/PT si
   la otra app no está: listas por sesión de NB SelfCare, minutos de música para NB SelfCare, música de lectura para
   NB Books y cuñas del locutor con el avance de NB Books y NB SelfCare. Archivos en `nb-digital/puentes/nb.sound/`.
8. **NB Sound Mobile**: `fiesta_url` en el estado remoto, `GET /api/v1/radio/stations` y las letras bilingües
   (traducciones en la base del escritorio; romanización en `romanizar.rs`, idéntica a la de la interfaz). Formatos en
   [mobile-radio.md](../architecture/mobile-radio.md).

## Qué deben hacer las otras apps

| App             | Qué hace falta                                                                                                                                                                      |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| NB Hub          | Nada pendiente: acceso del canal de apps entregado; `media_a_sound` verificado                                                                                                      |
| NB Hub Mobile   | Consultar `destino` de NB Sound Mobile y no competir cuando vale `pc`; mostrar `datos.mando` si quiere                                                                              |
| NB SelfCare     | Ya publica `sesiones-v1.json`. Leer `puentes/nb.sound/escucha-v1.json` (`esquema` 1, `propietario`, `minutosHoy`, `rachaDias`, `actualizado`) para su hábito de música o relajación |
| NB Books        | Ya manda `alternar` y publica `libro`/`progreso` en su instantánea                                                                                                                  |
| NB Sound Mobile | Consumir `fiesta_url`, `/api/v1/radio/stations`, `romanized_lines` y `translated_lines`                                                                                             |

## Consecuencias

- El binario suma `nb-backup` (XChaCha20-Poly1305, BIP-39, HKDF y llavero del sistema), todo Apache-2.0/MIT/CC0.
- Si NB Hub no está, el tablero escribe en una carpeta que nadie lee: unos pocos KB, sin red.
