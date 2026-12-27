# Contrato con NB Sound Mobile

> **Estado:** Implementado. Decisión: [ADR-005](../adr/005-mobile-contract.md).

## La fuente de verdad

1. **Las respuestas doradas**, grabadas en `src-tauri/tests/contrato_movil/respuestas.json`. Mandan sobre cualquier
   documento.
2. La descripción del protocolo `1` que mantiene NB Sound Mobile, que dice lo mismo con palabras.

Si los dos discrepan, gana la grabación: es lo que el teléfono recibe de verdad.

## Cómo se comprueba

- El escenario (`escenario.json`) son datos inventados: dos artistas, dos álbumes, cuatro pistas (una con
  instrumental y letras, una borrada), dos playlists (una oculta), un perfil y el estado de un reproductor.
- `src-tauri/tests/contrato_movil.rs` siembra ese escenario en la base de NB Sound, arranca el servidor y hace las
  mismas peticiones que el teléfono, con un cliente que confía en el certificado por su huella. Reglas:
  - mismo código de estado;
  - mismas cabeceras de las cinco que se graban (`content-type`, `content-length`, `content-range`,
    `accept-ranges`, `x-nb-sound-hash`);
  - mismo cuerpo, con dos tolerancias: los marcadores `<...>` aceptan cualquier valor del mismo tipo, y un campo
    **añadido** se admite. Un campo que falta, que cambia de tipo o de valor, rompe la prueba;
  - en el WebSocket, la misma secuencia de mensajes;
  - el `content-length` tiene que salir exacto al quitar lo añadido: es lo que prueba que el JSON se escribe igual
    que la implementación de referencia (separadores, `\uXXXX` para lo que no es ASCII, reales en su forma más
    corta).

Una segunda prueba cubre lo que la grabación no recorre: el estado y la cola que el equipo empuja cuando cambian, y
que quitar un teléfono cierra su control remoto y deja su token sin valor. También recorre los modos de la barra
(A ciegas, radio en vivo, radio propia, mashup, DJ Privado y normal) y comprueba que cada estado dice el suyo.

Con `NB_CONTRATO_CRUZADO=<carpeta>`, las dos pruebas guardan lo que el servidor respondió de verdad
(`respuestas.json`) y un estado por modo (`modos.json`). NB Sound Mobile los lee con sus propios modelos en su
prueba cruzada (`tool/contrato_cruzado.sh` de ese proyecto): las doradas prueban lo que dice el PC; la cruzada,
que el teléfono lo entiende.

## Órdenes añadidas

- `radio_sintonizar {clave, desfase_min, ids, indice, posicion_seg?}`: sintoniza la emisora propia con esa clave
  como lo hace la vista Radio (reloj, color acústico y locutor). Sin esa emisora, `ids` suena como una cola sin
  aleatorio desde `posicion_seg`.
- `radio_salir`: deja la radio (para el locutor) y vuelve la cola.
- `dj_reproducir {sesion_id, posicion, en_cancion_seg, reproducir?}`: toca la sesión del DJ como lo hace su vista
  (preparada en el director, mezclas en vivo) desde la canción `posicion` de la sesión. `en_cancion_seg` es lo que
  llevaba oyéndose en la actuación del teléfono; el PC le suma el punto de entrada de esa canción en su mezcla.
  Con `reproducir: false` queda en pausa.

## Detalles del protocolo que fija la grabación

- **Playlists:** además de `id`, `nombre`, `tipo`, `auto_key`, `sync_version` y `pista_ids`, se envían
  `descripcion`, `subtipo`, `origen`, `categoria`, `etiqueta`, `es_favoritos`, `es_anclada`, `num_pistas` y
  `cover_url`. El nombre de las playlists que crea NB Sound sigue al idioma de la interfaz; el teléfono las agrupa
  por `auto_key`, que no cambia.
- **Errores:** sin autenticación, `401 {"error": "no_autorizado"}`. Un id de pista no numérico da
  `404 {"error": "no_encontrado"}`; un tipo de recurso desconocido, también.
- **Acuse de las órdenes:** `{"ok": true, "encolado": true}`, incluso para una acción desconocida; el mensaje de error
  solo aparece con JSON inválido.

## Campos que añade NB Sound

| Campo        | Dónde                                           | Para qué                                                                                                                                                                                                                                                                                                |
| ------------ | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `verificada` | cada pista del manifiesto                       | `false` si se importó tal como estaba desde Por revisar. Cambiarla sube la versión de la pista                                                                                                                                                                                                          |
| `dj`         | solo las playlists de una sesión del DJ Privado | Su actuación: `sesion_id`, `revision`, `contenido_editable` (siempre `false`), `audio_url` (`null` mientras se renderiza), `hash_sha256`, `bytes`, `duracion_seg` y `capitulos` (`pista_id`, `posicion`, `inicio_seg`, `manda_seg` y `mapa`: pares `[segundo del audio, segundo de la canción]` para situar la letra; entre dos pares avanza en línea recta y tras el último, a velocidad nominal). Las demás playlists no llevan el campo y se envían igual que antes |

Los mashups que el usuario añade a la biblioteca son pistas normales (artista **DJ MashUps**, su álbum, su portada
y su letra compuesta): llegan, se buscan, se descargan y se reproducen por el mismo contrato, sin un campo propio.

| `timed_lyrics` | la respuesta de `lyrics_url`, si la pista tiene letra preparada ([ADR-020](../adr/020-lyrics-intelligence-safe-mode.md)) | `formato` (1), `granularidad` (`linea` o `palabra`), `lineas` como `[[inicio_ms, fin_ms, [[texto, inicio_ms, fin_ms], ...]], ...]` (un tiempo desconocido es `null`), `mascaras` (por palabra, los bits de las categorías del Modo seguro: groserías 1, insultos 2, sexual 4, drogas 8, violencia 16, religión 32, propias 64), `corregida` e `idioma`. Un formato distinto de 1 se ignora |
| `instrumental` | la respuesta de `lyrics_url` | `true` si se preparó y no tiene voz. Con él, la respuesta es 200 aunque no haya letra |
| `timed_lyrics` | cada pista del manifiesto | `linea`, `palabra` o `null`. Preparar o borrar la letra sube la versión de la pista |
| `karaoke_modo`, `modo_seguro`, `cobertura_segura` | el mensaje `estado` del control remoto, al final | Los botones de tres estados (`desactivado`, `cancion`, `persistente`) y la cobertura del Modo seguro de lo que suena (`completa`, `porLinea`, `parcial`, `limpia`, `sinPreparar`, `instrumental` o `null`) |
| `modo`, `modo_titulo`, `titulo_vivo` | el mensaje `estado` del control remoto, al final | Qué suena, como la barra contextual: `normal`, `radio`, `vivo`, `dj`, `mashup` o `ciego`; el nombre de la emisora, la sesión del DJ o el mashup (no viaja en `normal` ni `ciego`), y en vivo lo que la emisora anuncia. En `ciego` la `pista` va a `null`; un mashup sin pista propia en el reproductor la lleva de su pista en la biblioteca, con su portada asignada |
| `dj` | el mensaje `estado`, solo con el DJ Privado sonando | `{sesion_id, posicion, en_cancion_seg}`: la sesión, la posición de la canción que suena y lo que lleva oyéndose desde su entrada en la mezcla. El teléfono retoma con ello la actuación de esa sesión |
| acciones `karaoke_modo` y `modo_seguro` | control remoto | Con `estado`, lo fijan; sin él, pasan al siguiente del ciclo. `karaoke` sigue alternando la canción actual |
| `fiesta_url` | el mensaje `estado` del control remoto, al final; solo con el Modo fiesta encendido | El enlace de invitados `http://<IPv4 privada>:<puerto>/f/<token>` (ADR-012, [ADR-023](../adr/023-suite-integration.md)). El teléfono lo enseña como QR y lo abre; sin fiesta el campo no viaja. Se envía con el siguiente cambio del reproductor (como mucho, un segundo mientras suena) |
| `bilingual_source`, `romanized_lines`, `translated_lines` | la respuesta de `lyrics_url`, solo si hay algo que poner debajo | Modo bilingüe ([formato](mobile-radio.md#letras-bilingües)) |
| `radio` | el manifiesto, al final | `stations_url`, `version` y por emisora `id`, `clave`, `nombre`, `por_horario` y `automatica` ([formato](mobile-radio.md#resumen-de-la-radio-en-el-manifiesto)) |
| `vista` | el enlace de invitados de la fiesta (`?vista=`) y el esquema `nbsound://fiesta` | La pestaña con que se abre: `pedir`, `karaoke`, `letra` o `juego` |
| `GET /api/v1/radio/stations` | ruta nueva, autenticada como las demás | Las emisoras propias del PC resueltas para el reloj del teléfono, incluidas las de energía, calma, redescubrimiento y por horario ([formato](mobile-radio.md#emisoras-del-pc)) |

Todos los campos nuevos van detrás de los existentes y un cliente que no los conoce los ignora: el teléfono no incluye
modelos ni infiere nada, solo usa lo preparado en el equipo.

Una letra nueva o cambiada sube la versión de su pista (V14): el teléfono olvida lo que tenía de esa letra, también
que no la había, y la vuelve a pedir.

## Diferencias deliberadas con la grabación

| Qué                          | Grabación                       | NB Sound                                                                 | Por qué                          |
| ---------------------------- | ------------------------------- | ------------------------------------------------------------------------ | -------------------------------- |
| `cover_url` de las playlists | Solo con un mosaico ya generado | Siempre que alguna pista tiene portada; el mosaico se compone al pedirlo | El teléfono siempre tiene imagen |
| `indice` del mensaje `cola`  | `-1` cuando el índice era 0     | El índice                                                                | Era un defecto                   |

Y en el mismo sentido (no guardar ni enviar lo que no sirve): `perfil.foto` va vacío (la ruta del PC no le sirve al
teléfono); una escucha de una pista que el equipo no tiene no se apunta; `queue` responde con la cola solo a quien la
pidió; `stop` pausa; quitar un teléfono cierra al momento su control remoto; el `device_token` no se guarda, solo su
SHA-256.

## La huella del audio

`hash_sha256` y `x-nb-sound-hash` no son el SHA-256 del archivo entero: son el de sus primeros 512 KB y sus últimos
512 KB, la regla con la que el teléfono comprueba la descarga. Hasta 1 MB coincide con el SHA-256 del archivo.

## La actuación del DJ

`GET /api/v1/dj/{playlist_id}/audio` sirve el audio continuo de la actuación de una playlist del DJ en FLAC
(`audio/flac`), con `Range` y `x-nb-sound-hash` (la misma huella de 512 KB + 512 KB). Cada revisión es otro archivo:
una descarga a medias de la anterior se descarta al ver otra `revision` u otra huella. El teléfono la reproduce como
un solo audio y navega por sus capítulos; no cambia sus canciones (la sesión es del PC).

## El instrumental

`GET /api/v1/track/{id}/stems` sirve el instrumental del karaoke en FLAC (`audio/flac`), con `Range`. NB Sound
Mobile lo reproduce tal cual.
