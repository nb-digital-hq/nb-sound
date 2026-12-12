# ADR-019: Inteligencia musical compartida y la partitura de una actuación

**Fecha:** 2026-11-21
**Estado:** Aceptado

## Contexto

Los dos DJ entendían la música por separado y de forma limitada. El DJ Privado mezclaba con puntos de entrada y
salida calculados por duración y pulsos y solapes de 3 a 10 segundos, sin saber dónde terminaba una sección ni si
alguien cantaba en el corte. DJ Mashups tenía estructura por compases, pero forzaba las fronteras a frases de cuatro y
confiaba en un tempo que, en salsa, acertaba menos de la mitad de las veces con una confianza alta (F0001,
INC-001). La investigación (NB Music Intelligence, F0001 a F0012) midió en corpus públicos lo que hacen los DJ
reales: mezclan cerca de las fronteras estructurales (F0003), solapan de 16 a 46 segundos según el subgénero
(F0012), la estructura no se reduce a 4, 8 y 16 compases (F0002), la armonía cambia dentro de una canción (F0010) y
lo técnico explica poco de la preferencia humana (F0006).

Hacía falta que los dos DJ compartieran una comprensión de la música con su incertidumbre, sin que el DJ dependiera
de los mashups ni al revés, y que lo que decide el DJ se pudiera guardar, reproducir y renderizar igual en el
equipo y en el teléfono.

## Alternativas consideradas

1. **Un modelo de inteligencia artificial generativa o de seguimiento de pulsos por red neuronal.** Rechazada: un
   modelo grande no cabe en el presupuesto del instalador ni en el de CPU, no es reproducible por semilla y no
   explica sus decisiones; el estimador multibanda determinista de F0005 corrige el error medido con milisegundos de
   CPU.
2. **Que el DJ use la estructura de los mashups desde `mashup/`.** Rechazada: el DJ dependería de un módulo que no es
   suyo, y la estructura acabaría con dos dueños.
3. **Decidir cada transición al sonar, como antes.** Rechazada: la misma sesión podría sonar distinta en el equipo y
   en el teléfono, y no habría nada que guardar ni que explicar.
4. **Mezclas largas alargando el fundido.** Rechazada: sin los pulsos en fase, un solape largo suena a dos canciones
   descoordinadas; hace falta corregir la velocidad del plato.
5. **Sincronizar las playlists del DJ como listas de canciones.** Rechazada: el teléfono no tiene los platos ni el
   ejecutor; sonaría a canciones enteras sin mezcla.

## Decisión

1. **Un núcleo común,** `inteligencia_musical/`, que no depende de ninguno de los dos DJ: el tempo como hipótesis con
   su confianza y su abstención (`tempo.rs`, el estimador de F0005), la estructura con las confianzas de tempo,
   pulso, compás y métrica y secciones de longitud real con sus frases (`estructura.rs`), los candidatos de entrada y
   salida con el prior de F0003 (`puntos.rs`), las referencias observadas con su procedencia (`priors.rs`) y una
   utilidad de términos explicados (`utilidad.rs`). La estructura se calcula una vez por archivo y versión y la usan
   la biblioteca, el DJ y los mashups.
2. **Dos planificadores.** El intérprete del DJ (`dj/interprete.rs`) compara alternativas de técnica y puntos con la
   utilidad y escribe una **partitura** por transición, que se guarda con la sesión; el compositor de mashups planifica
   la forma de la obra (papeles por frase) antes de su búsqueda por haces y recuerda los motivos. El compositor nunca
   corre en el hilo de la reproducción.
3. **La velocidad del plato.** El motor admite una velocidad por plato (±8 %) con el interpolador que ya usaba; la
   mezcla larga iguala tempos y fases con ella.
4. **La actuación para el teléfono** es un render de la sesión con el mismo motor fuera de línea, en FLAC por
   bloques, con capítulos, servido por una ruta nueva y anunciado en un campo nuevo de la playlist. El contrato sigue
   siendo el protocolo 1: solo se añade.
5. **Los parámetros no son resultados.** Los pesos son valores de partida conservadores con su procedencia; ninguno se
   presenta como medida de calidad ni de preferencia. La mejora perceptual queda como hipótesis hasta una evaluación
   ciega.

## Consecuencias

* Lo que se gana: un tempo que no cae en el 4/3 de la salsa y que sabe cuándo no sabe; transiciones por frases, con
  mezclas largas sincronizadas donde el estilo lo pide; mashups con forma, papeles y retornos de motivo; la misma
  actuación en el equipo y en el teléfono.
* Lo que cuesta: un análisis estructural de fondo de toda la biblioteca, un render de cada playlist del DJ (en
  prioridad baja) y una columna de partitura por pista de sesión.
* Lo que queda abierto: la preferencia humana. Sin una prueba ciega con sonoridad igualada no se puede decir cuánto
  mejor suena; los pesos se recalibrarán con ella.
