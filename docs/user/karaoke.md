# Karaoke

> **Estado:** Implementado. Necesita el agregado de karaoke.

NB Sound separa la voz de cualquier canción de tu biblioteca, en tu equipo y sin internet, para que la cantes.

## La consola de karaoke

Desde el micrófono de la barra superior.

* **Ahora suena:** la canción, si está lista, y "Cantar ahora" o "Volver a la original"; si no, "Preparar esta
  canción".
* **En preparación:** la que se está preparando con su porcentaje real y las que esperan detrás.
* **Tu repertorio:** cuántas están listas, verlas en la biblioteca, **preparar tus favoritas** y **preparar una
  playlist**.

La preparación sigue sola en segundo plano, a la prioridad más baja: la música no se corta. Si cierras NB Sound,
continúa donde iba al volver a abrirlo.

## Cantar

Con una canción lista, el micrófono de la barra de reproducción (o la tecla K) cambia entre la original y el
instrumental sin cortar. Las letras sincronizadas (L) acompañan.

## Los tres estados

El micrófono pasa por tres estados: apagado, **esta canción** (se apaga al cambiar de canción) y **siempre** (sigue
activo y se recuerda al volver a abrir). Ajustes, Karaoke, decide qué hacer con una canción sin instrumental:
sonar la original, saltarla o pausar y prepararla, y la duración de la transición.

## Letras por palabra y Modo seguro
En Reproduciendo, «Sin letra» aparece cuando terminan las consultas de letra y letra preparada para la canción actual.

La consola de Letras de la barra superior prepara letras sincronizadas palabra a palabra a partir del propio audio,
con el agregado de Whisper que elijas (tiny, base, small, medium o large v3 turbo), sin internet. Mientras suena, la palabra activa
se resalta y pulsar una palabra salta a ese momento; la letra se puede corregir a mano. Si el modelo no la entiende
bien, busca la letra en otro sitio y usa "Pegar la letra", en texto plano o LRC: se conserva tal cual y el modelo
sitúa cada palabra en el audio. Rehacerla después vuelve a situar tu texto, nunca lo sustituye.

El escudo de la barra activa el **Modo seguro**, con los mismos tres estados: silencia, atenúa o tapa con un pitido
las palabras de las categorías elegidas y las tuyas, en Ajustes, Modo seguro. Solo actúa sobre canciones con letra
preparada; para las demás elige saltarlas, sonar con aviso o pausar y prepararlas. Cada palabra se tapa también en
singular y plural, y en Ajustes puedes añadir las palabras suaves ("desgraciado", "maldito") y la jerga de las
regiones de donde viene tu música. El teléfono aplica lo que el equipo preparó.

Si la canción que suena no tiene instrumental o letra preparada, el micrófono o el escudo se ven atenuados en el
estado que elegiste y no cambian hasta la siguiente canción que sí lo tenga.

## Lo que hay que saber

* Preparar una canción tarda unas dos veces y media lo que dura la canción en un procesador actual; con una
  NVIDIA en Linux y el agregado de aceleración, varias veces menos.
* Los instrumentales se guardan en FLAC y llegan también al teléfono con NB Sound Mobile.
* Ajustes, Almacenamiento, dice lo que ocupan y deja liberarlos.
