# Rendimiento

> **Estado:** Implementado. Los presupuestos y la prueba que mide cada uno están en
> [presupuestos de rendimiento](../architecture/performance-budgets.md).

## Equipo de medición

Linux x86-64, WebKitGTK 2.54, CPU sin GPU para la inferencia, compilación optimizada salvo que se diga lo contrario.

## Listas largas en WebKitGTK

Una lista con la forma de la biblioteca (portada, título, artista, álbum y duración, filas de 56 px) alimentada con
datos y portadas distintos por fila, desplazada 8 s a velocidad constante. Un fotograma largo pasa de 25 ms.

| Filas   | Velocidad   | Mediana | p95   | Fotogramas largos | Nodos |
| ------- | ----------- | ------- | ----- | ----------------- | ----- |
| 2.397   | 12.000 px/s | 17 ms   | 18 ms | 0 de 481          | 268   |
| 100.000 | 3.000 px/s  | 17 ms   | 18 ms | 0 de 480          | 268   |
| 100.000 | 12.000 px/s | 17 ms   | 18 ms | 0 de 481          | 268   |
| 100.000 | 30.000 px/s | 17 ms   | 18 ms | 1 de 480          | 268   |

El número de nodos no depende del total. Lo que costaba fotogramas eran las portadas nuevas a alta velocidad: en
WebKitGTK cada imagen nueva pasa por el proceso de red. Mientras la lista va a más de dos filas por fotograma no se
piden portadas y aparecen al frenar 120 ms.

## Motor de audio

- Reproducción normal: el motor (decodificar, mezclar, efectos) usa el 0,5 % de un núcleo; las campanas del
  ecualizador planas no se calculan. El hilo de salida ronda el 4 %, que es ALSA y PipeWire, fuera del motor.
- Cero vacíos de búfer en 10 minutos con todos los núcleos ocupados.

## Karaoke

- `htdemucs` en CPU separa a unas 0,4 veces el tiempo real. Más hilos no aceleran (2 y 4 hilos: 0,38× y 0,37×).
- Pico de memoria: 1,4 GB con una canción de 4:45, sin optimizar el grafo de ONNX Runtime (con el grafo optimizado
  llegaba a 6,7 GB y daba el mismo instrumental, un 30 % más rápido).

## DJ y mashups

- Pedir una sesión: los vectores de texto de cada canción se calculan una vez y se guardan; sin ellos, 73 s con una
  biblioteca de unas 2.400 canciones, con ellos por debajo de 3 s.
- Mashups: las mediciones de análisis, composición, separación y render están en
  [la arquitectura de los mashups](../architecture/mashups.md), sección 10.
- Interpretar una transición: 0,08 ms en compilación optimizada (antes no existía; la decisión por duración era
  inmediata). Una sesión de dos horas suma unos 3 ms al pedido, dentro de los 3 s.
- Análisis estructural compartido: 0,52 s de CPU por minuto de audio con 20 canciones reales (65 min), 215 MB de pico
  (antes 0,50 s): las frases, la métrica y el tempo multibanda reutilizan el espectrograma.
- Tempo en salsa (S11, exactitud al 4 %, mismos fragmentos): de 69,2 % a 79,5 % en los 39 de artistas retenidos y de
  45,9 % a 68,2 % en los 85 de desarrollo. En una biblioteca real de 200 canciones de muchos géneros el tempo cambia
  en el 16,5 %, siempre en la relación 4/3 o 3/2; sin una referencia para esos géneros, si acierta más ahí es una
  inferencia, no una medida.
- Render del teléfono: el mismo motor fuera de línea; una sesión de prueba de tres canciones se renderiza en una
  fracción de su duración (prueba `dj::actuacion`). La preferencia de escucha de las sesiones y los mashups nuevos
  no está medida: no hay prueba ciega.

## Búsqueda

Con 100.000 pistas simuladas (títulos, duraciones, portadas y formatos distintos), una búsqueda responde en menos de
30 ms (`pnpm test:rendimiento`).
