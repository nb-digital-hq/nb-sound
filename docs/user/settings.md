# Ajustes

> **Estado:** Implementado.

| Sección                             | Qué hay                                                                                                                                                                                                                                                             |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Biblioteca**                      | Dónde vive tu música (comprobar y cambiar la carpeta), la copia de seguridad: crear, restaurar y cada cuánto (de las automáticas se guardan las tres últimas)                                                                                                       |
| **Almacenamiento**                  | Lo que ocupa cada categoría (portadas, miniaturas, separaciones, instrumentales, mashups y la biblioteca), cuánto ocuparía con toda tu biblioteca, el total y lo libre en el disco; el límite de las separaciones; liberar lo que se puede rehacer                  |
| **Reproducción**                    | Igualar el volumen entre canciones y seguir en la bandeja al cerrar la ventana                                                                                                                                                                                      |
| **Apariencia**                      | El idioma (español, English, Português), 100 temas, lenguajes Tonal, Suave y Nítido, cinco tipografías, el tamaño de la interfaz y el color por portada                                                                                                             |
| **NB Hub**                          | Estado del enlace local, autorizaciones y revocación, y las funciones con otras apps de NB Digital, apagadas de fábrica                                                                                                                                             |
| **Atajos**                          | Referencia de teclado: búsqueda, pantalla completa y controles de reproducción                                                                                                                                                                                      |
| **Agregados**                       | Karaoke, análisis musical, pedidos al DJ, modelos de letras, traducción de letras, búsqueda por significado, notas del Modo músico, distinguir quién canta y, con una NVIDIA en Linux, la aceleración por GPU: qué hace cada uno, su tamaño, instalar y quitar      |
| **Voces**                           | Las voces del locutor de Radio como tarjetas (nombre, mujer u hombre, acento): escuchar una a la vez, descargar, quitar y elegir la voz principal, que lee las dedicatorias y los avisos. Las de tu idioma se descargan solas si los agregados pueden usar internet |
| **Permisos**                        | Si el cortafuegos deja conectar al teléfono y a los invitados del Modo fiesta, y pedir permiso con la ventana del sistema                                                                                                                                           |
| **Privacidad y servicios en línea** | El interruptor general y uno por servicio, cada uno diciendo qué recibe; la cuenta de AcoustID                                                                                                                                                                       |
| **Inteligencia artificial**         | Desempatar con IA cuando dos versiones de una canción empatan, con tu propia cuenta (Anthropic u OpenAI); la clave va al llavero del sistema                                                                                                                        |
| **Acerca de**                       | La versión, buscar e instalar actualizaciones, la licencia y los componentes de terceros                                                                                                                                                                            |

El nombre y la foto se cambian únicamente en Tu música. La marca lateral es estática; el pie permite entrar o salir de pantalla completa.

Con NB Hub, lo que NB Hub gestiona deja de tener mando propio en Ajustes y en su lugar aparece **Gestionado en
NB Hub**, con un acceso a la sección NB Hub: las copias de seguridad cuando NB Hub tiene una autorización
recordada; las actualizaciones cuando NB Hub instaló NB Sound; y los agregados cuando se dan las dos cosas. Sin
NB Hub, todo sigue en NB Sound.

Todo se aplica al momento, también el idioma. La única excepción es restaurar una copia de seguridad, que se aplica al
reiniciar.

## La copia de seguridad

Guarda en un solo archivo `.nbsound-backup` tu biblioteca, playlists, historial, portadas y tu foto. No incluye la
música ni tus claves. Restaurarla en otro equipo y elegir dónde está la música deja todo como estaba.

## Los servicios en línea

Apagados, nada sale de tu equipo. Encendidos, cada servicio solo se usa si lo activas, y solo recibe lo que dice:
AcoustID para reconocer canciones; MusicBrainz e iTunes para sus datos, y MusicBrainz para sus créditos; Cover Art Archive, Wikipedia y
TheAudioDB para imágenes; LRCLIB y lyrics.ovh para letras; Radio
Browser para buscar emisoras y la radio en vivo para escucharlas; los agregados; y las actualizaciones. Para reconocer canciones por su
sonido, pulsa **Conectar** debajo de AcoustID y aprueba la conexión en tu navegador con una cuenta gratuita de acoustid.org.
