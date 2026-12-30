# Contratos del puente

> **Estado:** Implementado.

La interfaz y el runtime se hablan por el puente de Tauri: comandos que la interfaz invoca y eventos que el runtime
emite. Estas son sus reglas, todas comprobadas por un guardián.

## Reglas

1. **Un solo punto de acceso.** Solo `src/lib/core/ipc/` importa la API de Tauri; cualquier otro componente que lo
   intente falla el lint (`noRestrictedImports` en `biome.json`).
2. **Los tipos se generan.** Todo tipo que cruza el puente se declara en Rust con `ts-rs` y se escribe en
   `src/lib/bindings/` al ejecutar `cargo test`. `check-bindings` regenera y compara: un tipo que cambió sin
   regenerarse rompe la verificación.
3. **Ningún comando es síncrono.** Todos son `async` y lo pesado se hace en un hilo de trabajo
   (`en_segundo_plano`); ninguno corre en el hilo de la ventana (`check-comandos`). Las excepciones (abrir ventanas,
   selectores nativos) están declaradas.
4. **Toda colección está acotada.** Un comando que devuelve una lista lleva un `limit` o declara por qué su tamaño
   no depende de la biblioteca (`Cota: …` en su documentación); lo vigila `check-listas`.
5. **Toda ruta que llega de fuera se canonicaliza** y se acota a su ámbito (`security::resolve_within`,
   `check-rutas`). Los selectores de archivos se abren desde Rust: ninguna ruta elegida cruza el puente desde el
   webview.
6. **Cada comando tiene interfaz.** Un comando registrado que nadie llama desde la interfaz es un defecto
   (`check-puente`).
7. **Ningún error viaja como cadena** (abajo).

## El contrato de errores

`NsError` (`src-tauri/src/error.rs`) tiene un código canónico estable por variante, que la interfaz traduce en su
idioma. Renombrar un código es un cambio incompatible. `check-error-contract` rechaza cualquier `Result<_, String>`
en la superficie pública.

| Código                  | Significado                                                    |
| ----------------------- | -------------------------------------------------------------- |
| `FILE_NOT_FOUND`        | El archivo pedido no existe                                    |
| `PATH_NOT_ALLOWED`      | La ruta, o la clave de preferencia, está fuera de lo permitido |
| `FORMAT_UNSUPPORTED`    | Un formato que el motor no decodifica                          |
| `AUDIO_CORRUPTED`       | El audio no se puede leer                                      |
| `STORAGE_FAILURE`       | La base o el disco fallaron                                    |
| `SCHEMA_MISMATCH`       | La base es de una versión más nueva                            |
| `COMPONENT_UNAVAILABLE` | Falta un componente (un modelo, ONNX Runtime)                  |
| `INSTALLATION_MANAGED`  | La instalación la actualiza NB Hub                             |
| `NETWORK_DISABLED`      | Los servicios en línea están apagados                          |
| `CONSENT_REQUIRED`      | El servicio no tiene consentimiento                            |
| `NETWORK_FAILURE`       | La red falló                                                   |
| `INTEGRITY_MISMATCH`    | Una descarga no coincide con su huella o su firma              |
| `ADDON_REQUIRED`        | Hace falta un agregado                                         |
| `CANCELLED`             | La persona canceló                                             |
| `INVALID_INPUT`         | Un valor fuera de rango                                        |
| `NAME_TAKEN`            | Ya existe una playlist con ese nombre                          |
| `INTERNAL`              | Un fallo que no debería ocurrir                                |

## Eventos

| Evento                                         | Qué avisa                                                                                                                |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `reproductor:instantanea`                      | El estado del reproductor cambió (canción, cola, pausa, volumen)                                                         |
| `reproductor:aviso`                            | Algo que decir: un archivo que falta, una pista que ya no está                                                           |
| `biblioteca:cambio`                            | La biblioteca cambió por algo que no inició la interfaz                                                                  |
| `importacion:progreso`, `importacion:arrastre` | El avance de una importación; archivos soltados en la ventana                                                            |
| `carpeta:avance`                               | El avance de llevar la música a otra carpeta                                                                             |
| `karaoke:cambio`                               | La cola de preparación del karaoke cambió                                                                                |
| `letras:cambio`                                | La cola de preparación de letras cambió o una letra quedó lista ([ADR-020](../adr/020-lyrics-intelligence-safe-mode.md)) |
| `actualizacion:avance`                         | Cuánto lleva descargado la actualización, de 0 a 100, al cambiar de unidad                                               |
| `agregados:cambio`                             | El estado o el progreso de un agregado                                                                                   |
| `quien-canta:cambio`                           | La canción que avanza en la cola de «¿Quién canta?» y si ya acabó ([ADR-028](../adr/028-credits-and-voices.md))          |
| `traduccion:cambio`                            | La canción que avanza en la cola de traducción, o 0 si cambió el traductor o el idioma                                   |
| `dj:cambio`                                    | La sesión del DJ cambió                                                                                                  |
| `mashup:progreso`, `mashup:terminado`          | El avance y el final de un mashup                                                                                        |
| `movil:cambio`                                 | Los teléfonos o su conexión cambiaron                                                                                    |
| `fiesta:cambio`                                | Las sugerencias del Modo fiesta                                                                                          |
| `fiesta:reaccion`                              | Una reacción de un invitado (0 aplauso, 1 fuego, 2 corazón, 3 risa): flota unos segundos sobre la pantalla               |
| `copia:frecuencia`                             | La frecuencia de las copias cambió desde otro control                                                                    |
| `hub:cambio`                                   | Una solicitud o un cambio de autorización de NB Hub                                                                      |

La posición de la canción no marca el ritmo de los eventos. Una instantánea en la que solo avanzó la posición sale
como mucho una vez por segundo. Un salto (buscar) o cualquier otro cambio sale al momento. La interfaz interpola la
posición con `requestAnimationFrame` a partir del último estado ([ADR-008](../adr/008-design-system.md)). Antes, la
instantánea entera (cola incluida) salía en cada vuelta del servicio (40 ms) y tenía ocupados la ventana y WebKit.

El portapapeles se escribe desde el proceso (`portapapeles_copiar`, texto de hasta 64 KiB): WebKitGTK no deja usar
`navigator.clipboard`.

## Versiones, créditos y quién canta

| Comando                                                                | Qué hace                                                                                                                            |
| ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `versiones_pedir`                                                      | Pone versiones en la cola. Devuelve cuántas son `nuevas` y cuántas `repetidas`                                                      |
| `versiones_canciones`                                                  | Las canciones que tienen versiones, con cuántas hay listas, en camino y sin crear                                                   |
| `versiones_original`                                                   | La canción de la que sale una pista: ella misma si no es una versión, `null` si su original ya no está                              |
| `creditos_pista`, `creditos_album`                                     | Quién hizo una canción o un álbum; en un álbum, en cuántas canciones está cada persona                                              |
| `creditos_corregir`                                                    | Guarda los créditos que pone la persona; nada automático los cambia después                                                         |
| `creditos_buscar`                                                      | Los busca ahora en MusicBrainz y dice si encontró algo                                                                              |
| `quien_canta`                                                          | Quién canta cada parte, o `null` si no se sabe; con una sola voz en los créditos, toda es suya                                      |
| `quien_canta_pedir`                                                    | Pone una canción, las favoritas, una playlist o la biblioteca en la cola. Devuelve cuántas `entraron`, `yaEstaban` o son `deUnaVoz` |
| `quien_canta_cola`                                                     | Lo que se averigua ahora, lo que sigue y de cuántas canciones se sabe                                                               |
| `quien_canta_pausar`, `quien_canta_cancelar`, `quien_canta_reintentar` | Pausar o seguir; quitar una canción o todas; volver a pedir las fallidas                                                            |
| `quien_canta_corregir`                                                 | Guarda lo que marca la persona; sin personas, lo olvida                                                                             |

`ConsultaPistas.sinVersiones` deja fuera de una consulta las versiones creadas en Estudio. `EstadoReglas.salidas` trae
las salidas de sonido que se pueden preparar, con `conectada`. Un nombre vacío en `QuienCanta.personas` es una voz sin
identificar.

## Traducción de letras

`idioma` es un código de dos letras; `null`, el de Ajustes. Uno que no se traduce es `INVALID_INPUT`.

| Comando                                                                                                            | Qué hace                                                                                                                   |
| ------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| `letras_traduccion_auto`                                                                                           | El estado de una letra en un idioma; con `pedir`, la pone la primera de la cola si falta                                   |
| `traduccion_pedir`                                                                                                 | Pide una canción, las favoritas, una playlist o la biblioteca. Devuelve cuántas `entraron`, `yaEstaban` o están `sinLetra` |
| `traduccion_cola`, `traduccion_pausar`, `traduccion_vaciar`, `traduccion_reintentar`, `letras_traduccion_cancelar` | La cola: verla, pausarla, vaciarla, volver a pedir las fallidas y quitar una canción                                       |
| `traduccion_idiomas`                                                                                               | De qué idiomas viene una letra y a cuáles está traducida                                                                   |
| `traduccion_borrar`                                                                                                | Olvida una traducción                                                                                                      |
| `traduccion_motores`, `traduccion_elegir_motor`, `traduccion_elegir_destino`                                       | El traductor y el idioma en uso, los que hay, y cambiarlos                                                                 |

## Concierto

| Comando                                                                             | Qué hace                                                                                                                                                                 |
| ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `concierto_artistas`                                                                | Artistas con música para un concierto; 1.000 como mucho                                                                                                                  |
| `concierto_duraciones`                                                              | Cuánto puede durar un concierto de esos artistas, en minutos; lo último es todo                                                                                          |
| `concierto_armar`                                                                   | Propone el cartel: qué canciones, en qué orden y en qué escenario; sin escenario, lo sortea con `semilla`                                                                |
| `concierto_empezar`, `concierto_ir`, `concierto_salir`                              | Lo empieza en 2D o en 3D (con uno en marcha, lo termina y conserva la cola de antes), salta a una canción y sale sin parar la música                                     |
| `concierto_cartel`                                                                  | El cartel del concierto en marcha, o `null`                                                                                                                              |
| `concierto_guion`                                                                   | Lo que pasa en una canción; `null` si aún no se ha escuchado entera                                                                                                      |
| `concierto_publico`                                                                 | El volumen del público, de 0 a 1                                                                                                                                         |
| `concierto_listas`, `concierto_preparar`, `concierto_parar`, `concierto_preparando` | Cuántas canciones están separadas, separarlas todas, dejarlo y por dónde va                                                                                              |
| `concierto_banda`, `concierto_guardar_banda`                                        | La banda que la persona dejó hecha; guardar sin banda vuelve a la propuesta                                                                                              |
| `concierto_aire`                                                                    | Los rasgos para vestir a quien canta, esté o no en la biblioteca. La primera vez puede buscar una foto; un rasgo `null` es que no se sabe, y la interfaz pone uno neutro |

## Apariencia y enlace local

`Apariencia.lenguajeDiseno` admite `material`, `cupertino` y `fluent`, con Material de fábrica; se guarda en
`preferencias.lenguaje_diseno`. La apariencia conserva el color por portada como opción independiente.
`mostrarVersiones`, encendido de fábrica, enseña las versiones de Estudio en toda la aplicación o solo en Estudio. El
catálogo, la migración de temas y los roles visuales se definen en el [sistema de diseño](../adr/008-design-system.md).

La revisión confirmada de `copia:frecuencia` permite ignorar respuestas obsoletas sin emitir otra escritura. El ciclo
de vida, los transportes y la exclusión del canal administrativo de NB Cloud y NB Turbo están en la
[integración con NB Hub](hub-integration.md).
