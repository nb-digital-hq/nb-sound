# Escuchar

> **Estado:** Implementado.

## La barra de reproducción

- **A la izquierda:** la portada, el título, el artista y el álbum. La portada y el título abren la reproducción
  ampliada; el artista y el álbum llevan a sus páginas.
- **En el centro, siempre centrados en la barra:** aleatorio, anterior, reproducir o pausar, siguiente y repetir (la
  cola o una canción). Debajo, el tiempo y la forma de onda de la canción, que es también la barra de progreso.
- **A la derecha:** letras, karaoke, la cola con su número, el volumen y el menú **···**: favorita, añadir a una
  playlist, **Sorpréndeme**, **Ver créditos**, **Volver a la sala** si hay un concierto en marcha, pantalla completa, minirreproductor, el **temporizador de sueño** (15 a 90 minutos y, según lo que
  suene: al acabar la canción, tras el próximo estribillo, al acabar la pista o la sesión del DJ, o con la
  despedida del locutor en tu radio) y **dónde suena** (este equipo o el teléfono que lo controla).

La cola, el volumen y el menú ··· no abren ventanas sueltas: la barra crece en ese punto y muestra su contenido; pulsar
fuera, Escape o el mismo botón la recoge. El volumen se ajusta con un deslizador vertical, con la rueda del ratón sobre
el altavoz o con las flechas arriba y abajo con el altavoz enfocado.

Cuando la ventana es estrecha, lo que no cabe pasa a una fila arriba del menú ···; nada se pierde.

La barra cambia con lo que suena y solo ofrece lo que se puede hacer:

- **Tu radio:** la emisora y lo que viene; reproducir vuelve al directo. No se adelanta ni se salta.
- **Radio en vivo:** la emisora y lo que anuncia, guardarla como favorita y guardar el título.
- **DJ Privado:** la sesión, mezclar ya y me gusta.
- **DJ MashUps:** 10 segundos atrás o adelante y añadirlo a la biblioteca.
- **A ciegas:** callar el fragmento y volver a la partida, sin decir qué suena.

El editor de [Estudio](studio.md) tiene su propia barra, que reproduce lo que estás editando.

## La reproducción ampliada

Desde la portada de la barra o con F. Dos modos: **portada** (grande, sobre el color de la canción, con sus datos) y
**letras** (sincronizadas, con la línea que suena destacada). **Pantalla completa** con F11: si el ratón se queda
quieto 3,5 segundos, desaparecen los controles.

En **letras**, la cabecera lleva, a la izquierda de «Ver portada», cuatro herramientas que se esconden a los pocos
segundos sin mover el ratón y vuelven al moverlo:

- **Buscar un verso:** se escribe en el campo y los versos que coinciden salen en una lista; elegir uno lleva la
  canción a ese momento.
- **Voces:** pinta cada verso del color de quien lo canta, en cualquier modo de letra, con una leyenda de nombres. Se
  pone y se quita con un toque. Si aún no se sabe quién canta, ofrece averiguarlo
  ([¿Quién canta?](library.md#créditos-y-quién-canta)). En el karaoke de la fiesta mandan los colores de los participantes.
- **Tarjeta del verso:** la letra deja de seguir la canción y se eligen uno o varios versos tocándolos. Al lado se ve la
  tarjeta y sus opciones: fondo (portada del álbum, foto del artista o un color), qué datos mostrar (momento, título,
  artista, álbum, año; solo los que se conocen) y tamaño (cuadrada, vertical o historia). **Guardar** la deja como PNG
  en la carpeta Descargas del sistema.
- **Modo de la letra:** énfasis, una línea, progresiva, doble línea, escenario, teleprompter, bilingüe, pulso o sin
  letra.

Durante un concierto, el botón **Concierto** lleva a la sala.

## La letra en otro idioma

El modo **bilingüe** pone debajo de cada verso, en pequeño, su traducción. La hace el equipo, sin conexión: se detecta
el idioma de cada verso (una canción puede mezclar varios) y se traduce con un modelo local. Al elegirlo se usa el idioma
de **Ajustes > Agregados > Traducción de letras**, que de fábrica es el de la aplicación; si falta, se traduce en ese
momento y antes que lo que haya en la cola. Al pasar por **Bilingüe** en el menú salen los idiomas en los que ya está esa
letra: un clic pone el que quieras.

En la barra de arriba, **Letras** tiene al final la sección **Traducir**:

- **Traductor:** el básico (español, inglés, portugués y otras lenguas romances) se descarga solo la primera vez si los
  servicios en línea están permitidos. Hay otro para muchos más idiomas y MADLAD-400, más pesado y de más de 400.
- **Traducir a:** los idiomas que sabe el traductor en uso.
- La canción que suena, con el idioma de su letra y los idiomas en los que ya está. Cada una guarda todas sus
  traducciones, y cada una se puede borrar.
- **Traducir de una vez** tus favoritas, una playlist o toda la biblioteca. Va en segundo plano, se puede pausar y sigue
  donde lo dejó al volver a abrir NB Sound.
- Cuántas canciones tienes traducidas, y **Ver en la biblioteca** para verlas todas.

Si la canción que miras no tiene letra, se transcribe primero con el modelo de letras y luego se traduce. En los grupos
entran solo las que ya la tienen.

## La cola

Desde la barra o con Ctrl+Q: las canciones que vienen, aunque sean miles, con la que suena marcada; reproducir o
quitar cada una, reordenar arrastrando o con Alt+flechas, y vaciarla.

## El minirreproductor

Ctrl+M o el menú ···: una ventana pequeña con la portada, la canción, los controles y el progreso. Pide quedarse
encima de las demás (en Wayland lo decide el escritorio). Cerrarla solo la esconde: volver a abrirla es instantáneo.

## El sonido

- **Sin cortes entre canciones:** lo que suena es exactamente lo que hay en los archivos.
- **Igualar el volumen entre canciones** (EBU R128), en Ajustes, Reproducción.
- **Ecualizador** de diez bandas con 18 preselecciones, en [Estudio](studio.md), Sonido.
- Formatos (los que decodifica el reproductor): MP3 (`.mp3`), FLAC (`.flac`), AAC y ALAC en MP4 (`.m4a`, `.mp4`), AAC suelto (`.aac`), Ogg Vorbis y Ogg Opus (`.ogg`, `.opus`) y WAV (`.wav`).

## Controles del sistema

Las teclas multimedia, los controles del escritorio (MPRIS en Linux, el panel de multimedia de Windows y el Centro de
control de macOS) y el icono de la bandeja manejan NB Sound sin abrir la ventana. Cerrar la ventana cierra la
aplicación, salvo que actives **Seguir en la bandeja al cerrar** en Ajustes, Reproducción: entonces la ventana se
esconde y la música sigue; un clic en el icono la devuelve y su menú tiene **Salir**. Si el escritorio no tiene
bandeja, cerrar siempre cierra NB Sound.

## Lo que recuerda

Al volver a abrir: la canción, el segundo exacto (en pausa), la cola, el aleatorio, la repetición y el volumen. La
ventana vuelve con su tamaño, su posición, maximizada o en pantalla completa, siempre dentro de una pantalla
conectada; y cada vista, con su pestaña, sus filtros, la sección de Ajustes, el periodo de Tu música y hasta donde
la habías desplazado. Una
escucha cuenta en tu historial desde los 30 segundos (o la mitad, en canciones de menos de un minuto).
