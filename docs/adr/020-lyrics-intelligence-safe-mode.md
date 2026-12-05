# ADR-020: Inteligencia lírica, Modo seguro y karaoke persistente

**Fecha:** 2026-12-03
**Estado:** Aceptado

## Contexto

Las letras llegaban de los proveedores como LRC por línea o como texto plano, y muchas canciones no tenían ninguna.
El karaoke solo existía para la canción que sonaba y se apagaba al cambiar de pista. Hacía falta, con el mismo
reproductor y en el equipo:

* letras sincronizadas palabra por palabra, también para canciones sin letra publicada;
* un Modo seguro que tape palabras concretas mientras suenan, decidido sin servicios externos;
* que el karaoke y el Modo seguro se puedan dejar activos para las canciones siguientes;
* que el teléfono los use sin inferir nada, con lo que preparó el equipo.

## Alternativas consideradas

1. **Un servicio de letras sincronizadas por palabra.** Rechazada: envía al exterior qué escucha la persona, cubre
   poco catálogo en español y portugués y no sirve sin conexión.
2. **Transcribir sobre la voz separada por el karaoke.** Rechazada: obliga a tener el agregado de karaoke y a separar
   cada canción antes, y los restos de la separación empeoran la alineación. Se trabaja siempre sobre el audio
   original.
3. **Un clasificador de contenido con un modelo de lenguaje.** Rechazada: no es determinista, no se puede auditar
   por qué tapó una palabra y su coste no cabe en el presupuesto de CPU. El Modo seguro usa reglas fijas y listas
   conservadoras.
4. **Filtrar en la interfaz bajando el volumen.** Rechazada en el equipo: la interfaz no toca el audio
   ([ADR-003](003-audio-engine.md)) y su reloj no es el de las muestras. En el teléfono es la única vía y se documenta
   su precisión.
5. **Una biblioteca de tokenización externa.** Rechazada: el BPE por bytes de Whisper es pequeño y se implementa en
   `tokenizador.rs` sin añadir una dependencia.

## Decisión

1. **Un módulo propio,** `inteligencia_lirica/`, con Whisper exportado a ONNX (codificador en fp32, decodificador
   unificado cuantizado en int8) sobre ONNX Runtime, que ya forma parte de la aplicación. El codificador cuantizado se
   descartó porque cambiaba palabras e idioma en las pruebas. Las características log-mel coinciden con las del
   extractor de referencia; los tiempos por palabra salen de la atención cruzada de las cabezas de alineación con
   DTW. Tres operaciones: **sincronizar** una letra existente (alineación forzada por tramos de hasta 28 s anclados en
   la transcripción), **generar** una letra si no hay, y **refinar** a palabra una letra por línea. Una palabra que no
   se puede situar con fiabilidad se queda sin tiempo: nunca se reparte el tiempo a partes iguales.
2. **Cinco modelos como agregados** (Tiny, Base, Small, Medium y Large v3 Turbo) con un solo modelo activo. Se descargan de Hugging
   Face en una revisión fija, archivo por archivo, con su tamaño y su SHA-256 comprobados y descarga reanudable
   ([ADR-006](006-add-ons.md)). Cambiar de modelo no rehace lo preparado.
3. **Nada se prepara solo.** Una cola persistente (`letras_preparacion`, V15) prepara de una en una con prioridad baja
   lo que la persona pide en la consola de Letras, o lo que pide el reproductor con la política "pausar y preparar".
   El modelo se libera tras un minuto sin trabajo. Lo corregido a mano no lo pisa ninguna preparación automática.
   El texto que la persona corrige o pega (en texto plano o LRC) manda sobre el del proveedor y el transcrito:
   prepararlo o rehacerlo sitúa sus palabras en el audio sin cambiarlo; con LRC se parte de sus tiempos por línea.
4. **El Modo seguro** compila categorías elegidas, palabras propias (con prefijos `*`) y excepciones en reglas sobre
   palabras normalizadas, con expresiones de varias palabras y sus formas pegadas. Los tramos se calculan con
   márgenes de 80 ms antes y 120 ms después y se unen si distan menos de 150 ms. El motor aplica la envolvente en la
   fuente, en el hilo de audio, por número de muestra y con rampas de 8 ms: silencio, atenuación o pitido, y
   opcionalmente el instrumental durante la palabra tapada. Cada palabra suelta se busca también en su singular o su
   plural ("teta" y "tetas"), sin crear palabras corrientes al quitar la s. Encima de los diccionarios de fábrica
   hay dos ampliaciones opcionales: las **palabras suaves** de cada categoría ("desgraciado", "maldito") y doce
   **paquetes de jerga regional**, porque una misma palabra es ofensiva en un país y corriente en otro ("concha",
   "pico", "bicho"). Las listas se redactaron para el producto y se revisaron una a una; no se importan listas de
   terceros, que arrastrarían sus licencias y términos ambiguos sin revisar.
5. **Tres estados** para karaoke y Modo seguro: desactivado, solo esta canción y todas las canciones. El reproductor
   los resuelve juntos al empezar cada canción con una política para lo no preparado (omitir, sonar avisando o pausar
   y preparar) y se detiene en lugar de girar si ninguna canción de la cola es apta.
6. **El teléfono solo consume.** El protocolo 1 se amplía de forma aditiva: la letra lleva `timed_lyrics` (líneas,
   palabras, tiempos y una máscara de categorías por palabra) e `instrumental`; el manifiesto marca qué pistas tienen
   letra preparada; el estado del control remoto informa de los dos modos. El teléfono no incluye modelos ni infiere.

## Consecuencias

* Lo que se gana: letra por palabra pulsable en la vista de reproducción, letras para canciones que no tenían, un
  Modo seguro que se explica (cobertura por canción) y karaoke que sigue entre canciones; todo sin conexión una vez
  instalado el modelo.
* Lo que cuesta: de unos 66 MB (Tiny) a 3 GB (Large v3 Turbo) de modelo según el elegido, y minutos de CPU por canción con los modelos
  grandes. Una tabla nueva por pista y otra para la cola.
* Lo que queda abierto: la calidad de la alineación en canto con mucha instrumentación depende del modelo; el
  filtrado nunca es mejor que la letra y sus tiempos, y la interfaz lo dice. En el teléfono la precisión es la de su
  reproductor (decenas de milisegundos), con márgenes mayores y sin pitido.
