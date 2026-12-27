# ADR-025: Studio, mejora de sonido, versiones y editor por pistas

**Fecha:** 2026-12-25
**Estado:** Aceptado

## Contexto

Quien cuida cómo suena su música usa hoy varias herramientas: una mejora de sonido del sistema, un editor y páginas que
hacen versiones «slowed» o «8D» subiendo la canción a un servidor. NB Sound ya decodifica, separa en pistas, conoce la
estructura y el pulso de cada canción y sabe estirar sin cambiar el tono. Faltaba reunirlo, sin complicar a quien solo
quiere escuchar.

## Alternativas consideradas

1. **Procesar todo el sonido del equipo.** Rechazada: exige controladores o dispositivos virtuales, es invasivo y se
   sale de lo que hace NB Sound. Studio solo trata el audio de NB Sound.
2. **Partir del código de otra mejora de sonido.** Rechazada: las conocidas tienen licencias incompatibles con
   Apache-2.0. Todo el procesado es propio y sigue publicaciones abiertas.
3. **Mediciones de cabezas y respuestas de salas grabadas.** Rechazada: pesan, y muchas no permiten uso comercial. La
   cabeza es un modelo esférico y las salas, una red de retardos: no hay grabaciones de nadie.
4. **Repartir correcciones de auriculares.** Rechazada: las mediciones publicadas tienen condiciones distintas según su
   autor. Se importa el archivo de corrección paramétrica que traiga la persona.
5. **Un motor para escuchar y otro para guardar.** Rechazada: lo guardado no sonaría como lo probado.

## Decisión

1. **Un destino propio, Estudio**, con tres partes: Sonido, Versiones y Editor. El ecualizador de diez bandas está
   en Sonido y suena en lugar de la cadena: los dos van en la pista maestra y juntos se sumarían. Con uno encendido, el
   otro no se enciende, ni en la pantalla ni en el motor; si una versión anterior los dejó a la vez, sigue la cadena.
2. **Una sola cadena de efectos** (`estudio/cadena.rs`): ecualizador paramétrico de 32 bandas, graves, claridad, fuerza
   en tres bandas, amplitud, espacio para auriculares, sala, carácter y un limitador de picos verdaderos a −1 dB. La
   usan el directo, cada pista del editor y lo que se guarda.
3. **En directo** va en la pista maestra, antes del limitador del motor. Apagada no toca ninguna muestra
   ([ADR-003](003-audio-engine.md)). «Con mejora» y «Original» eligen qué suena para comparar, y se
   puede igualar el volumen; la elección no se guarda.
4. **Una versión es una receta** (velocidad, tempo, tono, pistas, cortes, fundidos, público y cadena). Los catorce
   estilos son recetas de fábrica; las propias se guardan con nombre y sirven para un álbum o una playlist.
5. **Las versiones entran en la biblioteca** como FLAC en `estudio/`, con la portada y la letra de la original ajustada
   a su nuevo tiempo. La cola se guarda en la base y sigue tras reiniciar. Borrar una versión manda su archivo a la
   papelera; la original nunca se modifica.
   - **No se repiten.** Un estilo de fábrica, o la misma receta propia, solo se crea una vez por canción: pedirlo otra
     vez reproduce lo que hay. Lo que falló se vuelve a intentar.
   - **De una versión no se saca otra.** Cada vuelta estropearía el sonido. Los buscadores de Versiones y Editor no las
     ofrecen (`sinVersiones`) y el motor lo asegura: un estilo pedido sobre una versión sale de su original
     (`versiones_original`) y una receta propia, que está hecha para otro audio, no se aplica.
   - **Se pueden ocultar.** Un ajuste, encendido de fábrica, las enseña en toda la aplicación o solo en Estudio. Ocultas,
     sus pistas pasan al estado `oculta`, y como todo lo demás pide `biblioteca`, ninguna vista tiene que saberlo.
     Tampoco van al teléfono: al ocultarlas se le avisa de que ya no están, y al mostrarlas vuelven.
6. **El editor se oye mientras se cambia**: la canción y sus cuatro pistas quedan en memoria a 16 bits y una fuente de
   Kira las mezcla en directo. Solo el tempo y el tono suenan distinto de lo guardado: en directo usan la transposición
   sin latencia del karaoke y al guardar, el vocoder. Con una canción abierta, su barra ocupa el sitio de la de
   reproducción (`core/barraPropia.svelte.ts`), porque suena la edición y no la biblioteca; al salir vuelve la normal.
   «Oír sin efectos» deja los mismos cortes y el mismo tempo, sin mezcla ni efectos.
7. **El sonido se puede poner solo** por salida y por género (`estudio/reglas.rs`): manda el género, luego la salida y,
   sin regla, el elegido. Lo que se ajusta a mano se queda hasta que toque otra regla. En Linux la salida la dice el
   servidor de sonido por su socket local, porque cpal solo ve «default»; en los demás sistemas, cpal. Se
   prepara cualquier salida conocida, conectada o no: las del equipo, las que ya se usaron (`estudio_salidas`) y las que
   tienen regla.
8. **Se exporta en FLAC, WAV y Opus**, con etiquetas y portada. Opus es el único formato con pérdida: libopus
   (BSD-3-Clause) se compila y se enlaza dentro del programa con `opusic-c`, así que no hay agregado ni ejecutable
   externo; el contenedor Ogg es propio (`audio/opus.rs`). MP3 queda fuera porque su codificador habitual, LAME, es LGPL.

## Consecuencias

- **Positivas:** todo ocurre en el equipo; lo que se prueba es lo que se guarda; un mashup se retoca como otra canción.
- **Negativas:** una canción de cuatro minutos abierta en el editor ocupa unos 210 MB, que se sueltan al salir; no se
  abren canciones de más de veinte minutos.
- **Riesgos y cómo se vigilan:** el coste en el hilo de audio lo mide `coste_de_la_cadena` (prueba ignorada). Separar en
  pistas necesita el agregado del karaoke; sin él se edita la canción entera y se dice.
