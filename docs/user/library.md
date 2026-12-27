# Biblioteca

> **Estado:** Implementado.

## Las pestañas

- **Álbumes:** todos, solo álbumes, o sencillos y EP.
- **Artistas:** en círculos, con su número de álbumes y canciones.
- **Pistas:** la lista entera, con filtros de favoritas, sin verificar, listas para cantar, con letra a tiempo, traducidas y las que ya
  se sabe quién canta. Las consolas de Karaoke, Letras y ¿Quién canta? llegan aquí con **Ver en la biblioteca**.

Cada pestaña tiene su búsqueda, su orden y cuatro tamaños de vista (cuadrícula pequeña, mediana, grande o lista), y
recuerda los suyos.

## Cada canción

Al pasar el ratón (o con el foco del teclado) aparecen la favorita, "+" (añadir a una playlist) y **···**: reproducir a
continuación, añadir a la cola, crear una versión, ver sus acordes, ver sus créditos, abrir el álbum, abrir el artista,
completar datos, editar datos, mostrar en su carpeta y eliminar. Doble clic o Enter la reproducen.

**Eliminar** pregunta si quitarla solo de la biblioteca o también mandar su archivo a la papelera del sistema (nunca
se borra del todo). Desaparece al momento de todas las listas, de las playlists, de la cola y del teléfono en su
siguiente sincronización.

**Editar datos** cambia el título, el artista, el álbum, el número de pista, el año o el género, en la biblioteca y,
si se puede, en el archivo. Las playlists y el teléfono la siguen reconociendo.

## Créditos y quién canta

**Ver créditos**, en el menú **···** de una canción, enseña quién la canta, la toca, la escribió y la produjo. En el de
un álbum reúne a todas las personas y en cuántas canciones está cada una. Salen de las etiquetas del archivo y, con los
servicios en línea encendidos, de MusicBrainz; se buscan solos en segundo plano. Con **Corregir** añades o quitas a
quien quieras, y lo que corriges no se vuelve a cambiar solo.

**¿Quién canta?**, en la barra de arriba, te dice quién canta cada línea de lo que suena. Si según sus créditos solo
canta una persona, ya se sabe y no hay nada que averiguar. Con eso se pinta la letra ([Voces](playback.md)) y salen los invitados al escenario del concierto.

- **Averiguar quién canta** escucha la voz en tu equipo. Necesita el separador del karaoke y el agregado **Quién canta:
  distinguir las voces** (28 MB). Si la canción ya tiene karaoke, sale enseguida; si no, tarda lo mismo que prepararlo.
- **Averiguarlo de una vez** lo pide para **las que ya tienen karaoke**, tus favoritas, una playlist o toda la
  biblioteca, y empieza por las que ya tienen karaoke. Solo entran las canciones con
  varias voces. Se ve la cola y cuánto lleva; se puede pausar, quitar una canción o cerrar la ventana: continúa en
  segundo plano y te avisa de las que pediste una a una.
- **De quién es cada voz** se decide comparándola con otras canciones de tu biblioteca en las que esa persona canta sola,
  y con lo que hayas corregido en otras. Si no hay ninguna, el nombre es una suposición. Cambia el nombre de una voz y se
  corrige en toda la canción; las siguientes aprenden de ello. No se guarda cómo suena nadie.
- **Toca una línea** para escucharla y las iniciales de al lado para poner o quitar a alguien.
- **Marcarlo a mano** empieza sin averiguar nada, si la canción tiene letra a tiempo. **Empezar de cero** lo olvida
  todo.

## Álbum y artista

- **Álbum:** la cabecera con el color de la portada, reproducir, aleatorio, las canciones numeradas y más del mismo
  artista.
- **Artista:** su foto, reproducir, aleatorio, sus canciones más escuchadas, sus álbumes, sus sencillos y EP, y todas
  sus canciones.

## Buscar por la letra

En la pestaña **Letras** de Buscar, escribe un verso que recuerdes. Sale cada canción que lo dice, con lo que coincide
en color; pulsa el verso y suena desde ahí. También encuentra las traducciones que ya tengas.

Con el agregado **Letras: búsqueda por significado** (129 MB), además aparecen las canciones que hablan de eso con
otras palabras, aunque estén en otro idioma. La primera vez NB Sound lee tus letras en segundo plano, empezando por lo
que más escuchas; puedes buscar mientras tanto. Todo ocurre en tu equipo.

Los filtros de tema, ánimo, energía, idioma y década se combinan. La energía (baja, media o alta) se mide frente al
resto de tu biblioteca: cada nivel es un tercio de tus canciones ya analizadas.

La pestaña **Temas** agrupa tus canciones por lo que cuentan: amor, desamor, fiesta, nostalgia, familia, viaje… Un
tema se reproduce, se guarda como playlist o se convierte en una emisora de Radio (desde 20 canciones). Una canción
sin un tema claro no aparece en ninguno.

## Añadir música

En la consola **Añadir música**: añadir archivos, añadir una carpeta, o arrastrar a la ventana en cualquier momento.
La importación se puede cancelar sin perder lo ya añadido. Al terminar dice cuántas entraron y cuántas quedaron por
revisar.

Cada canción se identifica, se le ponen sus datos, su portada y su letra, y se organiza en tu carpeta de música
(`Artista / tipo / Álbum`). Lo que viene de fuera de la carpeta se copia; nunca se convierte de formato.

La misma consola enseña el estado de la biblioteca y las **canciones duplicadas**: las copias que NB Sound apartó
porque ya tenías la canción (no se ven ni van al teléfono), buscar más y limpiarlas.

## Por revisar

Lo que no entró solo, agrupado por lo que hay que decidir: **¿Es la versión correcta?**, **Sin confirmar**, **No las
encontramos**, **Ya las tienes**, **No se pudieron guardar** y **Archivos dañados**. Cada fila tiene la acción que
casi siempre se quiere (Es esta, Importar, Descartar o Reintentar) y el menú ··· el resto. Cada grupo tiene su acción
para todas; lo que es en lote se confirma antes.

Importar tal como está deja la canción **sin verificar**: entra con las etiquetas que trae y "Completar datos" la
vuelve a buscar cuando quieras. Lo descartado va a la papelera del sistema.

## Lo que se completa solo

Cinco minutos después de abrir, con los servicios en línea encendidos, NB Sound busca sin prisa la portada, la letra o
la foto del artista de las canciones que no las tienen. Lo que no encuentra lo vuelve a intentar al mes. También busca
los créditos de las canciones identificadas.

## Si la carpeta cambia de sitio

Si mueves la carpeta de la música, formateas o vienes de otro equipo, NB Sound la busca sola al abrir. Si no la
encuentra, pregunta "¿Dónde está tu música?" y basta con elegirla. Para llevar tu música a otra carpeta, en Ajustes,
Biblioteca, "Cambiar": si las canciones ya están allí solo apunta a la nueva; si no, las lleva con su avance y deshace
todo si algo falla.
