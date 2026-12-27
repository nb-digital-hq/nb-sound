# Motor de audio

> **Estado:** Implementado. Decisión: [ADR-003](../adr/003-audio-engine.md).

Todo el audio de NB Sound vive en el proceso de Rust. El webview nunca reproduce nada: pide órdenes al reproductor
por el puente y recibe su estado por eventos.

## Recorrido de una canción

1. **Decodificar.** Symphonia abre el archivo (MP3, FLAC, AAC-LC, ALAC, Vorbis, Opus, WAV) y entrega muestras en coma
   flotante; si la tasa no es la de salida, `rubato` remuestrea. La búsqueda descarta los marcos sobrantes para
   caer en la muestra pedida (error menor de 10 ms en MP3 con VBR).
2. **Sonoridad.** Si "Igualar el volumen entre canciones" está activo, la ganancia EBU R128 medida para la pista se
   aplica al decodificar. La medición (`medicion.rs`) corre en segundo plano, a prioridad baja, y deja también la
   forma de onda que dibuja la barra de progreso.
3. **La fuente de la cola.** Una fuente propia de Kira entrega la pista y la siguiente en el mismo bloque: no hay
   silencio entre canciones que no esté en los archivos. Con el karaoke activo, lee original e instrumental con el
   mismo índice y conmuta con una transición de 20 ms, sin clic y sin deriva. Si las tasas difieren,
   el alimentador interpola el instrumental por bloques en la cuadrícula del original y alinea las búsquedas
   por tiempo. A tasas iguales se conserva la lectura directa.
4. **Modo seguro.** Con el modo activo y la letra preparada, la fuente aplica una envolvente de ganancia sobre los
   intervalos marcados (80 ms antes, 120 ms después, unidos si distan menos de 150 ms): silencio, atenuación o pitido,
   o el instrumental durante la palabra si existe. Las reglas son deterministas y viven en `modo_seguro/`
   ([ADR-020](../adr/020-lyrics-intelligence-safe-mode.md)).
5. **Ecualizador.** Diez campanas en la pista maestra con las 18 preselecciones de libVLC, corregidas para que la
   respuesta en cada centro sea la de la tabla. Mientras están planas no se calculan (`audio/banco.rs`).
   Nunca suena a la vez que la cadena de Studio ([ADR-025](../adr/025-studio.md)).
6. **Limitador.** Kira recorta a ±1,0; el motor deja margen y un limitador suave de pico al final.
7. **Salida.** `cpal` sobre el dispositivo por defecto del sistema.

## La sesión de reproducción

`reproductor/` mantiene la cola, el aleatorio, la repetición, el volumen y la posición, y lo guarda en la base cada
vez que cambia y al cerrar: al volver a abrir, todo está como se dejó, en pausa en el segundo exacto. El guardado no
ocurre en el hilo que atiende las órdenes (`reproductor/guardado.rs`): ese hilo deja la última foto de la sesión y
sigue, y un hilo aparte la escribe tras 400 ms sin cambios, juntando las que lleguen entre medias. La cola (hasta
5.000 filas) solo se reescribe cuando cambió; pasar de canción o pausar escribe una sola fila. Al cerrar se espera
a que lo pendiente esté escrito. Una escucha
cuenta desde los 30 segundos, o la mitad en canciones de menos de un minuto.

El DJ Privado usa dos platos con sus propias bandas de ecualización para mezclar ([DJ](dj.md)); un mashup suena como
un WAV más; el fragmento de A ciegas suena sin decir qué es. En los tres casos la cola de la persona espera en pausa
y vuelve al terminar.

Cada plato tiene además una **velocidad** (`fuente.rs`): una desviación en partes por millón, acotada a ±8 %, que la
fuente aplica con el mismo interpolador de Hermite que usa para cambiar de tasa. A velocidad nominal se vuelve al
camino exacto, muestra a muestra. La usa la mezcla larga del DJ para igualar tempos y fases, como el pitch de un
plato; una pista nueva o una búsqueda empiezan siempre a la velocidad nominal.

El mismo motor corre **fuera de línea** (`audio/offline.rs`), sin tarjeta de sonido: lo usan las pruebas, que lo
comprueban muestra a muestra, y el render de las actuaciones del DJ para el teléfono, que así suenan con los mismos
platos, curvas y ejecutor que en el equipo. `audio/flac.rs` codifica FLAC marco a marco según sale el audio, sin
tenerlo entero en memoria.

## Controles del sistema

- **Linux:** MPRIS (`mpris-server`), con reproducir, pausar, anterior, siguiente, aleatorio, repetición, volumen y
  metadatos con portada.
- **Windows:** System Media Transport Controls (`souvlaki`).
- **macOS:** `MPNowPlayingInfoCenter` (`souvlaki`).
- **Bandeja:** reproducir o pausar, anterior, siguiente, mostrar la ventana y salir, en el idioma de la interfaz.

Las teclas multimedia llegan por esos controles; los atajos de teclado son de la ventana.

## Lo que se mide

| Propiedad                                      | Límite                                     | Prueba                           |
| ---------------------------------------------- | ------------------------------------------ | -------------------------------- |
| Coste en reproducción normal                   | Menos del 2 % de un núcleo (medido: 0,5 %) | `audio::pruebas`, en `--release` |
| Vacíos de búfer con todos los núcleos al 100 % | Cero en 10 minutos                         | `qa_audio`                       |
| Deriva del karaoke                             | 0 muestras tras 5 minutos                  | `audio::pruebas`                 |
| Ecualizador                                    | ±0,5 dB de la tabla                        | `audio::pruebas`                 |
