# DJ Privado

> **Estado:** Implementado. Decisión: [ADR-019](../adr/019-musical-intelligence.md). Lo que ve la persona: [DJ](../user/dj.md).

Una sesión mezclada a partir de una frase ("algo tranquilo para trabajar de noche, sin reguetón"), con las
canciones de la biblioteca y transiciones de DJ.

## De la frase a la intención (`dj/intencion.rs`, `dj/ontologia.rs`)

* La frase se normaliza (minúsculas, sin diacríticos) y se buscan **conceptos** de una ontología perceptual: géneros,
  ánimos, energía, voces, momentos y estilos de transición. Cada concepto tiene alias en español, inglés y portugués
  y se traduce a votos sobre 24 ejes (energía, bailabilidad, melancolía, presencia vocal…).
* Las **negaciones** ("sin", "no", "without", "sem") excluyen lo que viene detrás hasta un conector ("pero", "but",
  "com").
* Con el agregado "Pedidos al DJ en tus palabras", la frase se lleva además a un vector con `all-MiniLM-L6-v2` y se
  compara con el de cada canción; esos vectores se calculan una vez y se guardan junto al agregado.
* La curva de energía de la sesión (subida progresiva, olas, bajada, pico) sale de la frase o de la duración.

## De la intención a la sesión (`dj/planificador.rs`, `dj/constructor.rs`)

Cada canción candidata se lleva a los ejes del DJ (con el análisis musical si está, o con los rasgos básicos si no),
se puntúa contra la intención y la fase de la curva en que caería, y se encadena teniendo en cuenta la compatibilidad
armónica (rueda de Camelot), el tempo y la variedad de artistas. Con la misma semilla, la sesión es la misma: el azar
es un MT19937 propio (`dj/azar.rs`).

## La interpretación (`dj/interprete.rs`, `inteligencia_musical/`)

El planificador decide qué suena y en qué orden; el **intérprete** decide cómo pasa una canción a la siguiente. Para
cada transición genera alternativas y las compara con una utilidad de términos con nombre y procedencia
(`inteligencia_musical/utilidad.rs`):

* **Candidatos de salida y de entrada** a partir de la estructura de cada pista (`inteligencia_musical/puntos.rs`):
  las fronteras de sección y de frase, con un prior que sale de la práctica real de DJ (los cues caen cerca de una
  frontera unas 2,7 veces más que al azar, F0003), y el riesgo de cortar una frase cantada en ese compás. Los
  expertos discrepan en el compás exacto (F0004): se puntúan regiones, no un instante.
* **Cada técnica** con sus condiciones: corte en un primer tiempo, fundido, quitar graves, barrido de filtros, capas
  con el instrumental y **mezcla larga sincronizada**.
* **Términos de la utilidad**: frontera, frase cortada, dos voces a la vez (el defecto que más penaliza la escucha,
  F0006), lo que se pierde de cada canción, tempo y armonía (más cuanto más largo el solape), la fase de la sesión, el
  solape típico del subgénero, la incertidumbre del pulso y la repetición del mismo gesto en las transiciones
  recientes. Los pesos son valores de partida conservadores, recalibrables; ninguno se presenta como medida de
  preferencia.

Sin estructura fiable no se inventa nada: queda la **reserva** por duración y pulsos (`dj/mezcla.rs`), que no
necesita rejilla. Si ninguna alternativa supera a la reserva, se usa la reserva: no intervenir de más también es una
decisión.

Lo decidido se guarda como una **partitura** (`dj_sesion_pistas.interpretacion`): la técnica, los puntos, el solape,
la sincronía y los eventos en el tiempo de cada pista (mantener, preparar, entrar, mezclar, intercambiar graves,
salir, volver a tempo), con sus motivos y una alternativa segura para cuando el plan no se pueda hacer al sonar (las
capas sin instrumental, un perfil de equipo sin la técnica). Sonar no vuelve a decidir: la misma sesión suena igual
en el equipo y en el render del teléfono.

### La mezcla larga

Los DJ de música electrónica solapan mucho más que unos segundos (medianas de 16 s en progressive house a 46 s en
techno, F0012; `inteligencia_musical/priors.rs`). Un solape largo solo funciona con los pulsos en fase de principio a
fin, así que la mezcla larga exige:

* rejillas fiables en las dos pistas (pulso, primer tiempo y métrica) y un tempo sin abstención;
* una diferencia de tempo de un 4 % como mucho, que se corrige con la **velocidad del plato** entrante, como el pitch
  de un plato real;
* entrar con la frase que termina cuando termina la mezcla: la entrante llega a su sección justo al quedarse sola.

El ejecutor (`dj/ejecutor.rs`) lleva la entrante a la velocidad que iguala los tempos y corrige su fase de compás
con un lazo proporcional acotado a ±2 %; por debajo de 20 ms no corrige (es la desviación humana de un pulso,
F0008). La mezcla no empieza a oírse hasta cerrar la fase o pasados ocho segundos. Los graves se intercambian en la
frontera de frase más cercana a la mitad: nunca suenan dos bajos a la vez. Al terminar, la pista que queda vuelve a
su velocidad nominal a un 0,15 % por segundo, por debajo de lo que se oye como un cambio de tono.

## La mezcla (`dj/mezcla.rs`, `dj/ejecutor.rs`)

Dos platos en el motor de audio, cada uno con sus bandas y su velocidad. Seis técnicas: **corte en el beat**,
**fundido largo**, **ecualización** (quitar graves de la saliente), **barrido de filtros**, **capas** (con los stems
del karaoke si están) y **mezcla larga sincronizada**. Los fundidos son de igual potencia y sin clics ni huecos; las
mezclas con filtros bajan algo de sonoridad a mitad de la transición, y compensarlo empujaría la suma contra el
limitador.

## Títulos, playlists y teléfono

* **Lo pedido, lo entendido y lo visible.** El pedido (`peticion`) no cambia nunca; la intención es cómo se
  entendió; el **título** se genera de la intención (actividad, género, curva, `titulos.rs`) y el usuario lo cambia,
  con una descripción, sin regenerar nada. Las sesiones de antes reciben un título de compatibilidad sin que se
  reescriba su registro.
* **La playlist de una sesión es su actuación.** "Guardar como playlist" crea una sola playlist enlazada a la sesión
  (`playlists.dj_sesion_id`): suena mezclada como la sesión, sus canciones las mantiene el DJ y el usuario solo cambia
  su nombre y su descripción. La protección está en el puente y en la base: unos disparadores rechazan añadir,
  quitar o reordenar sus canciones salvo dentro de la transacción del DJ, que abre su permiso (`dj_escritura`) y lo
  cierra.
* **En el teléfono** (`dj/actuacion.rs`), la actuación se renderiza entera con el mismo motor fuera de línea, las
  mismas partituras y el mismo ejecutor, y se codifica a FLAC por bloques, con los capítulos de cada canción (dónde
  empieza y dónde pasa a mandar). Cada cambio de contenido sube la revisión de la sesión; un hilo de prioridad baja
  vuelve a renderizar, publica el archivo nuevo con otro nombre en una transacción y borra el anterior después.

## Una canción borrada (`dj/replanificacion.rs`)

Al borrar una pista de la biblioteca, la base la saca de las sesiones por la cascada y un disparador apunta el
hueco (`dj_replanificar`); que la fila de la pista ya no exista es lo que distingue un borrado de un archivo que no
se puede abrir un rato, que solo se salta al sonar. Cada hueco se rellena con la candidata que mejor pase desde la
anterior y hacia la siguiente, sin repetir canciones ni artistas vecinos; si ninguna llega al mínimo, el hueco se
queda y se apunta la degradación (llenarlo con cualquier canción estropearía más la sesión). Lo ya escuchado no se
rellena. Después se reinterpretan las transiciones afectadas, la playlist se pone al día, sube la revisión y el
teléfono recibe la actuación nueva. Si la canción borrada estaba sonando, sigue sonando hasta su mezcla.

## Lo que queda

La sesión se guarda con sus canciones, su partitura y sus eventos; "Me gusta" y "No me gusta" ajustan las
preferencias del DJ. Escuchar dentro de una sesión cuenta en el historial.

## Lo que no está demostrado

La investigación justifica las decisiones (dónde mezclan los DJ, cuánto solapan, qué defectos castiga la escucha),
pero la mejora de las sesiones no se ha medido con una prueba de escucha ciega con sonoridad igualada; las
reglas se justifican por la investigación, no por esa escucha. Lo medido está en
[rendimiento](performance-budgets.md) y en [la auditoría de rendimiento](../audit/performance.md).
