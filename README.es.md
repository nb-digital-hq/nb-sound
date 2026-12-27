# NB Sound

<p align="center">
  <img src="docs/assets/branding/NB_Sound.svg" alt="NB Sound" width="112" height="112">
</p>

<p align="center">
  <strong>Tu propia música, reproducida, ordenada y remezclada. En tu equipo, y en ningún otro sitio.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong>
</p>

---

## En pocas palabras

NB Sound es un reproductor de escritorio gratuito y de código abierto para la música que ya tienes. Cataloga tus
archivos solo, completa portadas y letras, los hace sonar sin cortes y con el volumen igualado, y te da lo que ningún
servicio de streaming te da con tu propia biblioteca: un DJ privado que mezcla de verdad, karaoke de cualquier
canción, un compositor de mashups, un juego para redescubrir tu música, emisoras de radio hechas con tu biblioteca, un
estudio, acordes y partituras, un concierto en 3D y una aplicación de teléfono que se lo lleva todo sin internet. Funciona **sin conexión**, **sin cuenta**, y **no envía nada** a ningún sitio salvo que enciendas
un servicio concreto. Forma parte de la suite NB Digital.

## Funciones

| Área | Qué tienes |
|---|---|
| **Reproducción** | Motor de audio propio: sin cortes, sonoridad EBU R128, forma de onda como barra de progreso, letras sincronizadas con diez formas de verlas y traducción en tu equipo, pantalla completa, minirreproductor y controles del sistema |
| **Biblioteca** | MP3, FLAC, M4A, OGG Vorbis, Opus y WAV; identificación, etiquetas y organización automáticas sin convertir nunca un archivo; portadas, letras e imágenes de artista; duplicados apartados; carpeta vigilada; Por revisar para lo dudoso |
| **Buscar por la letra** | Encuentra una canción por un verso y escúchala desde ese segundo; un agregado opcional la encuentra por lo que cuenta y agrupa la biblioteca en temas |
| **Créditos** | Quién canta, toca, escribió y produjo cada canción, de las etiquetas del archivo y MusicBrainz; un agregado opcional averigua quién canta cada línea, en tu equipo |
| **Playlists** | Manuales, inteligentes por regla y creadas para ti con lo que escuchas |
| **Tu música** | Tu identidad musical, tu actividad, tus tops y un resumen local de escucha exportable |
| **DJ Privado** | Una sesión mezclada a partir de una frase ("algo tranquilo para concentrarme, sin reguetón"), en español, inglés o portugués, con seis técnicas de transición |
| **DJ Mashups** | Un compositor fuera de línea que crea piezas nuevas con fragmentos de tus canciones, a tempo y en tonalidad, reproducibles y exportables a WAV |
| **Radio** | Emisoras hechas con tu música, siempre al aire, con sintonizador y locutores cuyas voces funcionan en tu equipo; radio AM, FM y web en vivo, apagada de fábrica |
| **Estudio** | Mejora del sonido o ecualizador de diez bandas con 18 preselecciones, con un sonido por salida y género; versiones como slowed + reverb, nightcore o a cappella; editor por pistas que exporta a FLAC, WAV y Opus |
| **Modo músico** | Acordes, partitura y tablatura calculados en tu equipo, correcciones, barra de práctica y exportación a PDF, MusicXML, MIDI y texto |
| **Concierto** | Tu música tocada por una banda en 3D que sigue la grabación, con un artista o un festival entero |
| **Karaoke** | Separación de la voz de cualquier canción en tu propio equipo, con tres estados: apagado, esta canción o siempre |
| **Letras por palabra** | Whisper en tu equipo, a partir del audio de la canción: la palabra que suena se resalta y se pulsa para saltar a ella. Consola de Letras para preparar, afinar, corregir o pegar la letra en texto plano o LRC |
| **Modo seguro** | Silencia, atenúa, tapa con un pitido o pone el instrumental sobre las palabras de las categorías que elijas, con jerga regional, palabras suaves, tus propias palabras y excepciones; puede ocultarlas también en la letra. Tres estados, como el karaoke |
| **A ciegas** | Adivina tus canciones por la portada o por unos segundos de sonido |
| **Dispositivos** | Sincronización y control remoto con NB Sound Mobile por tu red local; copia a una tarjeta o un USB; Modo fiesta: desde su navegador, los invitados piden canciones, se apuntan al karaoke, reaccionan y juegan a A ciegas |
| **Agregados** | Descargas de un clic desde Ajustes: karaoke, análisis musical, pedidos al DJ en tus palabras, modelos de letras Whisper (Tiny, Base, Small, Medium y Large v3 Turbo), traducción de letras, búsqueda por significado, notas musicales, distinguir quién canta, voces de locutor y aceleración por GPU (Linux con NVIDIA) |
| **Interfaz** | Español, inglés y portugués, con cambio al momento; 100 temas, lenguajes Tonal, Suave y Nítido, cinco tipografías y seis tamaños |

En Linux, el enlace local con NB Hub funciona mediante sockets Unix (en Windows y macOS la aplicación funciona sin enlace), con autorización persistente y
cambios bidireccionales confirmados de la frecuencia de copias. Con NB Hub, NB Sound enseña además lo que suena en su
tablero, responde a NB Spotlight, cifra sus copias automáticas y comparte el almacén de modelos de la suite. Las
funciones con NB Books y NB SelfCare vienen apagadas. NB Cloud y NB Turbo se administran exclusivamente
desde NB Hub.

## Garantías de privacidad

Las hacen cumplir el código y comprobaciones automáticas, no promesas. El detalle está en
[privacidad](docs/audit/privacy.md).

* **Sin telemetría.** Ni analítica, ni informes de fallos, ni medición de uso. El registro se queda en tu disco y
  nunca contiene rutas, títulos, artistas ni claves.
* **Una sola puerta de red.** Toda conexión saliente pasa por un único módulo con un interruptor general y
  consentimiento por servicio; cualquier cliente de red fuera de él rompe la verificación.
* **Sin cuenta.** Todo funciona sin iniciar sesión.
* **Tus claves en tu llavero.** Las claves opcionales viven en el llavero del sistema.

## Capturas y video

[![NB Sound en menos de un minuto](docs/assets/screenshots/es/demo-poster.webp)](docs/assets/video/nb-sound-demo-es.mp4)

*Un recorrido corto grabado de la aplicación real ([MP4](docs/assets/video/nb-sound-demo-es.mp4)).*

| Inicio | Biblioteca | Álbum |
|---|---|---|
| ![Inicio: retomar y playlists destacadas](docs/assets/screenshots/es/inicio.webp) | ![Biblioteca con orden y filtros](docs/assets/screenshots/es/biblioteca.webp) | ![Un álbum con sus canciones](docs/assets/screenshots/es/album.webp) |

| Reproduciendo | Playlists | DJ Privado |
|---|---|---|
| ![Reproducción ampliada sobre el color de la portada](docs/assets/screenshots/es/reproduciendo.webp) | ![Las playlists con la elegida al lado](docs/assets/screenshots/es/playlists.webp) | ![DJ Privado: una sesión mezclada a partir de una frase](docs/assets/screenshots/es/dj.webp) |

| DJ Mashups | Tu música | Karaoke |
|---|---|---|
| ![DJ Mashups: canciones, duración y estilo](docs/assets/screenshots/es/mashups.webp) | ![Tu identidad musical y tu actividad](docs/assets/screenshots/es/tu-musica.webp) | ![El panel de karaoke](docs/assets/screenshots/es/karaoke.webp) |

| Ajustes | A ciegas | Letras |
|---|---|---|
| ![Apariencia: idioma y temas](docs/assets/screenshots/es/ajustes.webp) | ![Los modos del juego](docs/assets/screenshots/es/a-ciegas.webp) | ![La letra, línea a línea sobre el color de la portada](docs/assets/screenshots/es/letras.webp) |

| Radio | Estudio | Modo músico |
|---|---|---|
| ![Radio: el sintonizador y una emisora hecha con la biblioteca](docs/assets/screenshots/es/radio.webp) | ![Estudio: el ecualizador sobre el espectro en vivo](docs/assets/screenshots/es/estudio.webp) | ![Modo músico: acordes y partitura que siguen la canción](docs/assets/screenshots/es/modo-musico.webp) |

| Concierto | Concierto en 3D |
|---|---|
| ![Concierto: la banda en el escenario y el público](docs/assets/screenshots/es/concierto.webp) | ![El mismo concierto en 3D](docs/assets/screenshots/es/concierto-3d.webp) |

| ¿Quién canta? | Modo fiesta | Cartel del concierto |
|---|---|---|
| ![¿Quién canta?: cada verso con su voz](docs/assets/screenshots/es/quien-canta.webp) | ![Modo fiesta: el código que escanean tus invitados](docs/assets/screenshots/es/fiesta.webp) | ![El cartel del concierto con tres artistas](docs/assets/screenshots/es/concierto-cartel.webp) |

| Versiones de Estudio | Editor de Estudio | Panel de letras |
|---|---|---|
| ![Estudio: versiones de una canción en un toque](docs/assets/screenshots/es/estudio-versiones.webp) | ![Estudio: el editor multipista](docs/assets/screenshots/es/estudio-editor.webp) | ![El panel que prepara las letras](docs/assets/screenshots/es/letras-panel.webp) |

| Acordes | Tablatura | Emisoras |
|---|---|---|
| ![Modo músico: acordes sobre la letra](docs/assets/screenshots/es/modo-musico-acordes.webp) | ![Modo músico: tablatura para guitarra](docs/assets/screenshots/es/modo-musico-tablatura.webp) | ![Radio: tus emisoras](docs/assets/screenshots/es/radio-emisoras.webp) |

| Al aire | Buscar | Artista |
|---|---|---|
| ![Radio: lo que suena, lo que sigue y lo que acaba de sonar](docs/assets/screenshots/es/radio-al-aire.webp) | ![Buscar por título o por un verso de la letra](docs/assets/screenshots/es/buscar.webp) | ![Un artista con sus canciones y álbumes](docs/assets/screenshots/es/artista.webp) |

La música, las portadas y los nombres de estas imágenes se generaron para la demostración; no son de nadie.

## Instalación

Descarga el paquete de tu sistema desde la [página de publicaciones](https://github.com/nb-digital-hq/nb-sound/releases)
y verifícalo con `SHA256SUMS` y su firma Ed25519 `SHA256SUMS.sig` ([cómo](docs/developer/releases.md#verificar-una-descarga)).
Los detalles por sistema están en [instalación](docs/user/installation.md).

Linux es la plataforma verificada. Windows y macOS se publican **sin haberse probado en un equipo real**. No llevan
firma de Microsoft ni de Apple: Windows muestra el aviso de SmartScreen y macOS pide autorizar la aplicación la
primera vez. Los informes desde esas plataformas son bienvenidos.

Para compilarlo: [puesta en marcha](docs/developer/setup.md).

## Documentación

| Si quieres... | Lee |
|---|---|
| Usar la aplicación | [Guía de uso](docs/user/README.md) |
| Entender cómo está hecha | [Arquitectura](docs/architecture/README.md) |
| Saber por qué está hecha así | [ADR](docs/adr/README.md) |
| Evaluarla para una institución | [Instituciones](docs/institution/README.md) |
| Contribuir | [CONTRIBUTING.md](CONTRIBUTING.md) y la [guía de desarrollo](docs/developer/README.md) |
| Trabajar en ella con un agente de IA | [AGENTS.md](AGENTS.md) |

## Licencia

NB Sound se publica bajo la licencia Apache 2.0. Ver [LICENSE](LICENSE), [NOTICE](NOTICE) y
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Los modelos que se
descargan como agregados conservan sus propias licencias ([licencias de los modelos](docs/legal/model-licenses.md)).
"NB", "NB Digital" y "NB Sound" son marcas de NB Digital ([marcas](docs/legal/trademark.md)).
