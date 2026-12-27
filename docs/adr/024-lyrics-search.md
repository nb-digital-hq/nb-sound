# ADR-024: Buscar por lo que dicen las letras

**Fecha:** 2026-12-25
**Estado:** Aceptado

## Contexto

El índice de la biblioteca (V7) encuentra una canción si su letra contiene las palabras escritas, pero no dice en qué
verso ni desde qué segundo, y no sirve para «canciones que hablen de una despedida». La biblioteca ya tiene casi todas
sus letras, muchas con tiempos. Hacía falta buscar por verso, por significado y por temas, en varios idiomas y sin que
ninguna letra salga del equipo.

## Alternativas consideradas

1. **Ampliar el índice de la base principal.** Rechazada: los versos y sus vectores se rehacen solos, ocuparían sitio en
   cada copia de seguridad y obligarían a una migración por cada ajuste.
2. **Un servicio de letras o un modelo de lenguaje en línea.** Rechazada: envía al exterior lo que se escucha.
3. **`multilingual-e5-small`.** Rechazada tras medirla. Con 122 canciones y 16 peticiones redactadas sin las palabras
   de la letra, acertó 0,35 de las diez primeras frente a 0,52 de `paraphrase-multilingual-MiniLM-L12-v2`, al mismo
   tamaño y velocidad.
4. **Temas solo por significado o solo por palabras.** Rechazada: por separado, el significado confunde el duelo con el
   desamor y las palabras confunden «el cielo de tu boca» con la fe.
5. **Una biblioteca de búsqueda vectorial.** Rechazada: con decenas de miles de estrofas, recorrerlas todas cuesta
   milisegundos.

## Decisión

1. **Un índice propio en la caché** (`versos.sqlite`, módulo `versos/`): una fila FTS5 por verso con su tiempo, el
   principio del verso siguiente (para una frase partida en dos líneas) y su traducción si ya está hecha. Si falta, es
   de otra versión o está dañado, se rehace.
2. **Los versos se indexan siempre**, sin ningún agregado, en un hilo de prioridad baja que solo relee las canciones
   cuya `sync_version` cambió.
3. **El significado es un agregado** ([ADR-006](006-add-ons.md)): MiniLM multilingüe en ONNX int8 (129 MB). Cada estrofa
   de cuatro versos, solapada en uno, se guarda como un vector de 384 bytes. Se empieza por lo más escuchado y se puede
   buscar mientras tanto. Una búsqueda pasa por delante del trabajo de fondo y el modelo deja la memoria tras dos
   minutos sin uso.
4. **Los resultados se enseñan en dos grupos**: lo que la letra dice y lo que habla de ello. El corte del segundo es
   relativo a las demás canciones, con un suelo, porque cada petición se parece más o menos a todo.
5. **Catorce temas** que suman lo que la canción significa y cuántos versos lo nombran. La referencia de cada tema es
   fija (medida con 220 canciones en varios idiomas): el tema de una canción no depende del resto de la biblioteca.
   Los temas que se confunden con facilidad (amistad, familia, fe, protesta, viaje, duelo y superación) exigen además que
   la letra los nombre. Los mashups se buscan por verso, pero no entran en los temas.
6. **La energía se filtra por tercios de la biblioteca**, no por un valor fijo: así cada nivel devuelve algo, sea la
   colección de baladas o de fiesta (`descubrir::con_energia`).

## Consecuencias

- **Positivas:** se reproduce desde el verso exacto; los temas se guardan como playlist o emisora; nada sale del equipo.
- **Negativas:** leer por primera vez una biblioteca de 2.300 canciones lleva decenas de minutos en segundo plano.
- **Riesgos y cómo se vigilan:** un tema puede equivocarse con letras irónicas o muy cortas; las canciones sin un tema
  claro se quedan sin tema. `banco_de_modelos` (prueba ignorada) repite la medida con letras propias.
