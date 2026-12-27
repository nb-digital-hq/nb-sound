# ADR-022: Locutores con síntesis de voz local

**Fecha:** 2026-12-21
**Estado:** Aceptado

## Contexto

Las emisoras de Radio y el DJ Privado tienen locutor: presenta canciones, da la hora, lee dedicatorias de la
fiesta y efemérides de la propia biblioteca, y anuncia otras aplicaciones de la suite. Debe sonar en el equipo, sin
servicios externos, con voces de licencia compatible con Apache-2.0, y en español, inglés y portugués.

## Alternativas consideradas

1. **Un servicio de voz en la nube.** Rechazada: envía texto al exterior y necesita cuenta.
2. **eSpeak NG como fonemizador.** Rechazada: es GPL-3.0, incompatible con la licencia de la aplicación.
3. **Voces de sistema (SAPI, AVSpeech, speech-dispatcher).** Rechazada: calidad y voces distintas en cada sistema,
   sin control de ducking ni caché.
4. **Voces VITS (formato Piper) sobre ONNX Runtime, con fonemizador propio.** Aceptada: ONNX Runtime ya está en la
   aplicación; el modelo y su tabla de fonemas se descargan como agregados; la conversión de texto a fonemas es
   código propio (reglas para español y portugués, CMUdict con licencia BSD-2-Clause para inglés y reglas de reserva).

## Decisión

1. **Voces**: 17 agregados opcionales (`voz-*`), descargados a la carpeta compartida de modelos de la suite, con
   hash SHA-256 y tamaño fijos y la revisión del repositorio fijada. Solo voces cuyo conjunto de datos permite uso
   comercial; se descartan las de datos CC-BY-NC o sin licencia clara. Las licencias y atribuciones están en
   `docs/legal/model-licenses.md` y `THIRD-PARTY-NOTICES.md`.
2. **Síntesis** (`locutor/`): números en letra (`numeros.rs`), fonemas con acento (`fonemas.rs`), modelo y frases
   (`voces.rs`). Lo sintetizado se guarda en la caché (`cache/locutor`, como mucho 400 clips) por hash de voz y texto.
3. **Guiones** (`guiones.rs`): plantillas por personalidad (cercana, enérgica, nocturna, divertida, elegante) y por
   idioma, elegidas con la semilla de la emisión: la misma emisión dice lo mismo en dos equipos. Las cuñas solo
   anuncian aplicaciones de la suite NB Digital. Ningún dato sale del equipo.
4. **Mezcla**: el clip sale por su propia pista del motor; la música baja (ducking) mientras habla. La voz se
   normaliza a un nivel eficaz de unos −16 dBFS medido solo en los tramos con voz, con un limitador suave para los
   picos (antes se llevaba el pico a −3 dBFS y quedaba muy por debajo de la música a −14 LUFS); la música baja
   11 dB sobre una intro, 15 dB si habla sobre la parte cantada y 16 dB en los avisos sueltos (dedicatorias, DJ,
   probar una voz). Con «hablar
   encima de las intros» activo, se coloca sobre la intro si termina antes de que entre la voz cantada (de la
   inteligencia lírica); si no, entre canciones. Frecuencia: apagado, poca, normal o mucha; uno, dos o tres locutores
   alternándose.
5. **DJ Privado**: una frase opcional al empezar y al terminar cada sesión.
6. **Voces en Ajustes** (enmienda de la ronda de interfaz de la 1.1): las voces salen de Radio y tienen su
   sección en Ajustes › Voces, como tarjetas con un nombre de pila inventado (nunca el de quien grabó los datos),
   si es de mujer o de hombre y su acento; solo suena una prueba a la vez. La **voz principal**
   (`locutor.voz_principal`, `servicio::voz_principal`) lee las dedicatorias del Modo fiesta y los avisos, presenta
   el DJ Privado y va delante en las emisoras que no eligen voces propias; cada emisora puede elegir las suyas. Las
   voces del idioma de la interfaz se descargan solas al arrancar, al cambiar de idioma y al abrir la sección, solo
   si los agregados ya tienen permiso de red (no lo piden); las que el usuario quita no vuelven
   (`locutor.voces_quitadas`).
7. **Naturalidad** (enmienda de la ronda 2 de la 1.1): el fonemizador escribe lo que las voces aprendieron, que es
   la salida de eSpeak NG troceada **carácter a carácter** (así entrena Piper). Se corrigieron cuatro fallos que
   sonaban a robot: la «g» del español salía como la `g` ASCII (la tabla la trae, pero la voz no la aprendió:
   ahora `ɡ`); las vocales nasales del portugués iban precompuestas (`õ`) y la voz las omitía (ahora en NFD);
   los identificadores tomaban claves de varias letras (`aɪ`, `tʃ`) que la voz tampoco aprendió; y los signos
   llevaban un espacio delante (una pausa de más). Además: diptongos crecientes y decrecientes (`j w` / `ɪ ʊ`),
   aproximantes `β ð ɣ` también entre palabras (oclusivas tras pausa y nasal, y la «d» tras «l»), `n` velar y
   bilabial por asimilación, la «x» de «México»; en portugués, nasales en coda como eSpeak NG (`eɪŋ`, `ɐ̃ʊ̃`),
   átonas finales `y ʊ æ` en Brasil y `ɨ ʊ ɐ` en Portugal, la «l» de cierre `ʊ`, la «r» de grupo y final, el hiato
   de «dia, rua, sua»; en inglés, palabras gramaticales sin acento, la «i» final breve y el británico no rótico
   con `əʊ`. Entre frases se recorta el silencio de los bordes del modelo y se deja una pausa fija de 280 ms.
   Se conservan los `length_scale`, `noise_scale` y `noise_w` de cada voz.
   **Prueba de escucha objetiva** (`locutor/escucha.rs`, `cargo test escucha -- --ignored` con
   `NB_ESCUCHA_VOCES`, `NB_ESCUCHA_SALIDA` y `NB_ESCUCHA_ORT`): sintetiza frases de muestra en es/en/pt con cada
   voz, guarda los WAV y mide milisegundos por fonema, pausas internas, tono mediano y pendiente final del tono, y
   vuelca los fonemas para compararlos con la referencia. eSpeak NG se usa solo como referencia fuera del
   repositorio; no se incluye ni se enlaza.
8. **Los nombres en inglés se dicen en inglés, con los sonidos de la voz** (`locutor/extranjero.rs`, enmienda de la 1.1):
   una voz en español o en portugués leía «Dove Cameron» letra por letra. Una tabla de unas 8.300 palabras (un extracto del
   CMUdict más nombres artísticos y los de la suite) da la pronunciación, y se adapta a los fonemas que la voz aprendió. Una palabra que existe
   en los dos idiomas toma el de su vecina. Vale para todos los locutores: Radio, DJ, fiesta y conciertos.

## Consecuencias

- **Positivas:** locutor sin red ni cuenta, en tres idiomas, y reproducible.
- **Negativas:** la pronunciación de nombres extranjeros es aproximada; los modelos ocupan 20-75 MB cada uno.
- **Riesgos y cómo se vigilan:** pruebas del fonemizador, de los números, de los guiones (las cuñas solo nombran
  aplicaciones de la suite) y de la colocación; prueba manual con una voz instalada (`NS_VOZ_PRUEBA`).
