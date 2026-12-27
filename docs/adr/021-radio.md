# ADR-021: Radio, emisoras propias con reloj determinista y radio en vivo opcional

**Fecha:** 2026-12-21
**Estado:** Aceptado

## Contexto

La 1.1 añade una radio: emisoras hechas con la música de la biblioteca, que suenan «como una radio» (se entra a mitad
de canción, todas las personas que sintonizan la misma emisora oyen lo mismo a la misma hora) y, además, las emisoras
AM/FM del mundo por internet. Las condiciones de la suite siguen: todo en el equipo, sin cuenta, sin servidor central,
red solo con permiso y por la puerta única de red ([ADR-009](009-settings-and-network.md)).

## Alternativas consideradas

1. **Una cola aleatoria que empieza al sintonizar.** Rechazada: no es una radio; cada sintonía empieza desde el
   principio y el equipo y el teléfono no coinciden.
2. **Un servidor que emite la programación.** Rechazada: contradice «sin servidor central» y obliga a tener uno
   encendido.
3. **Un reloj virtual determinista.** Aceptada: la parrilla es una función pura de (emisora, semilla, hora UTC). Con
   la misma biblioteca, dos equipos calculan la misma canción y el mismo segundo sin hablar entre sí.
4. **Un catálogo propio de emisoras en vivo.** Rechazada: habría que mantenerlo. Se usa el directorio abierto Radio
   Browser, solo si la persona lo activa, y se guarda en local lo que marca como favorito.
5. **Seguir cualquier URL de emisora desde la interfaz.** Rechazada: la interfaz no abre conexiones. El núcleo solo
   abre URLs que salieron del directorio en esta sesión o de las favoritas, y las admite una a una en la puerta de
   red (`Red::admitir_emisora`).

## Decisión

1. **Reloj** (`radio/reloj.rs`): época fija 2026-01-01T00:00Z; la emisora recorre ciclos de su lista mezclada con
   SplitMix64 sembrado por FNV-1a de su clave y el número de ciclo. `en(t)` devuelve la emisión y el segundo exacto;
   `siguientes`/`anteriores` dan la parrilla («¿Qué acaba de sonar?»). Con programación por horario, el ciclo
   prefiere en cada franja (madrugada, mañana, tarde, noche) las canciones cuya energía encaja.
2. **Emisoras** (`radio/emisoras.rs`, migración V16): automáticas o convertidas desde una playlist o un artista con
   **al menos 20 canciones**. Cada una tiene un dial ficticio, una forma y un color (de su clave, siempre los
   mismos). El dial sigue el plan de FM de América: canales de 88,1 a 107,9 MHz en décimas impares, separados
   0,6 MHz (tercer adyacente) y, si no caben, 0,4 MHz; se evitan las parejas a 10,6 y 10,8 MHz (frecuencia
   imagen). Las emisoras que se pisaban se mudan una vez al listarlas.
   Cada una tiene además su color acústico (cálida, broadcast, vinilo) y sus ajustes de locutor
   ([ADR-022](022-radio-hosts.md)).
   _Enmienda de la ronda de interfaz de la 1.1:_ las automáticas son **emisoras de perfil** (`radio/perfiles.rs`)
   más «Tus favoritas» y «Redescubrimiento». La biblioteca se parte como un árbol: se divide siempre el grupo mayor
   por la dimensión que lo reparte de forma más equilibrada (familia de estilo —de la etiqueta del archivo o del
   análisis profundo—, idioma de la letra —por sus palabras más frecuentes, completado por artista—, época por
   décadas y lustros, y ánimo por percentiles de la propia biblioteca) hasta una emisora por cada ~110 canciones,
   entre 4 y 22, ninguna por debajo de 20 canciones ni del 2 % de la biblioteca. Las emisoras son disjuntas y su
   clave (`perfil:g=urbano;l=es;e=2020-2029;m=energia`) es estable mientras la división no cambie. El nombre se
   compone de la clave en el idioma de la interfaz («Urbano en español · Años 2020 · Energía»). Al crearse, cada
   emisora recibe una configuración de partida según su perfil (personalidad, color, cuánto habla, cuántos
   locutores, si habla sobre la música y la programación por horario, que es interna); lo que el usuario cambie se
   respeta al reagrupar. Las automáticas del reparto anterior se reagrupan solas la primera vez que se listan. Con
   la biblioteca real (2.410 canciones) el reparto anterior daba 7 emisoras de 40 a 1.466 canciones.
3. **Reproducción:** el reproductor aparta la cola, entra en la emisión al segundo que toca y encadena por el reloj;
   cualquier orden ajena a la radio la deja. La transición entre canciones es la del reproductor; el efecto de
   estática al cambiar de emisora suena siempre (no es un ajuste) y lo sintetiza la interfaz (WebAudio, sin
   archivos). «Al aire» solo aparece mientras suena una emisora. «En vivo» se divide en dos lados: sugerencias
   buscadas al entrar (lo más escuchado del país del equipo y del estilo que más pesa en la biblioteca) y lo
   guardado (favoritas y títulos).
   _Enmienda de la ronda de interfaz de la 1.1:_ Tus emisoras se ven de dos formas, a elegir con un selector que
   se recuerda: **Lista** (el dial horizontal y la lista) y **Sintonizador** (una radio con escala de FM, aguja y
   perilla sin tope: una vuelta son 2 MHz). En el sintonizador siempre suena algo mientras está a la vista: la
   emisora en la que cae la aguja o, entre emisoras, estática continua (WebAudio, sin archivos). La recepción
   imita la FM real: la sintonía es continua, una emisora se oye limpia a ±0,025 MHz de su centro, con estática
   creciente hasta el borde del canal y nada desde ±0,1 MHz; quieta a ±0,05 MHz (la tolerancia de un receptor), la
   aguja cae en el centro. Fuera de todo canal, lo que sonaba se pausa. Al salir de la vista la estática se apaga y lo que suene
   sigue. «Parar» calla emisora y estática (pausar desde la barra cuenta como parar) y «Sonido de estática» (sí o
   no) la quita sin cambiar lo demás; en ese modo no suena el barrido al cambiar de emisora.
4. **En vivo** (`radio/directorio.rs`, `audio/flujo.rs`): dos servicios de red nuevos, apagados por defecto:
   `radioBrowser` (buscar en el directorio) y `radioEnVivo` (abrir el audio). El flujo se decodifica con Symphonia
   (MP3, AAC, Ogg) desde un búfer acotado; los metadatos ICY dan el título, que se puede guardar. Las redirecciones
   se siguen a mano, con un tope, y cada destino pasa otra vez por la puerta.
5. **Navegación:** Radio es un destino fijo de la barra lateral después de DJ (modifica
   [ADR-007](007-information-architecture.md)).
6. **Teléfono:** el protocolo móvil sigue siendo el `1`, con añadidos: `/api/v1/radio/stations`, `radio` en el manifiesto
   y las órdenes `radio_sintonizar` y `radio_salir` ([formatos](../architecture/mobile-radio.md)). El teléfono calcula la
   misma canción y el mismo segundo que el PC porque el reloj es determinista.

## Consecuencias

- **Positivas:** radio real sin servidor; la misma emisora suena igual en dos equipos con la misma biblioteca; la red
  solo se usa si la persona activa los dos servicios.
- **Negativas:** si la biblioteca cambia, la parrilla de una emisora cambia (la lista de la emisora es otra). Se
  acepta: la emisora sigue la música que hay.
- **Riesgos y cómo se vigilan:** emisoras en vivo con códecs no soportados (HLS, por ejemplo) se marcan como error y
  no se reintentan; pruebas del reloj (`radio/reloj.rs`), de la puerta (`net.rs`) y del decodificador de flujo.
