# ADR-028: Créditos y quién canta cada parte

**Fecha:** 2026-12-26
**Estado:** Aceptado

## Contexto

De cada canción se guardaba un solo artista. En una colaboración faltaba el resto, y no se sabía quién la escribió, la
tocó o la produjo. Tampoco qué canta cada persona, que es lo que da sentido a un dúo cuando se lee la letra o se ve en
[Concierto](027-virtual-concert.md). Los créditos existen en las etiquetas de algunos archivos y en MusicBrainz, que ya
se consulta; quién canta cada línea no lo publica casi nadie.

## Alternativas consideradas

1. **Leer los créditos de páginas de letras.** Rechazada: sus condiciones no lo permiten y habría que decirles qué se
   escucha. MusicBrainz es abierto y ya tiene su consentimiento.
2. **Reconocer a cada persona con una colección de voces con nombre**, propia o ajena. Rechazada: es un dato biométrico
   de gente que no lo ha autorizado, y no hay ninguna pública de artistas comerciales. Se compara solo con las canciones
   que ya están en la biblioteca, en el momento y sin guardarlo (punto 6).
3. **Contar las voces por el sonido.** Rechazada: la misma persona a media voz y a pleno pulmón parece dos. Cuántas hay
   lo dicen los créditos.
4. **Distinguirlas sin modelo, por el timbre.** Rechazada: confunde la forma de cantar con quien canta.
5. **Un modelo que separe la mezcla por personas.** Rechazada: pesa mucho más y NB Sound ya aísla la voz con el
   separador del karaoke.
6. **Dar el resultado por seguro.** Rechazada: es una estimación. Se dice y todo se corrige.

## Decisión

1. **Doce papeles** (`catalogo/creditos.rs`): artistas, voz, coros, instrumentos, composición, letra, producción,
   arreglos, grabación, mezcla, masterización y remezcla.
2. **Tres fuentes.** Las etiquetas del archivo, al importar y sin red; MusicBrainz, con una petición por canción
   identificada; y la persona. Lo que corrige la persona manda: después nada automático lo cambia.
3. **Se buscan solos** a prioridad baja, primero lo que más se escucha, y también al abrir los créditos de una canción o
   completar sus datos. La importación y el fondo comparten el turno de MusicBrainz. Lo que no da nada se vuelve a
   preguntar al mes; un fallo de la red no cuenta como intento.
4. **Quién canta** (`quien_canta/`) sale, de más a menos seguro, de lo que marca la persona, de las cabeceras con nombre
   de la propia letra («[Coro: …]») y del sonido. Con menos de dos cantantes en los créditos no se escucha nada:
   si es una sola persona, ya se sabe que toda la canción es suya (`quien_canta::saber`) y cuenta como sabida, sin
   guardarlo, para que una corrección de los créditos valga al momento.
5. **Por el sonido:** CAM++ (Apache-2.0, 28 MB), un agregado aparte, da una huella de cada segundo de la voz separada.
   Las parecidas se agrupan en tantas voces como cantantes hay en los créditos, hasta seis, y un camino de Viterbi evita
   saltar de una a otra por poca cosa. Con letra a tiempo, el resultado se reparte por líneas; una línea puede ser de
   varias personas.
6. **De quién es cada voz** (`quien_canta/referencias.rs`). El modelo solo da «voz 1» y «voz 2». Para ponerles nombre se
   comparan, solo entre quienes figuran en los créditos, con hasta tres canciones de la biblioteca en las que cada
   persona canta sola, o con los trozos suyos que ya se corrigieron en otras. Se escuchan 16 segundos de cada una, donde
   la letra dice que se canta y sin separarla. Medido el 2026-12-27 con 30 canciones y 16 voces: la propia se parece más
   que otra en el 98,9 % de los pares. Si dos voces se parecen mucho a la misma persona, son una. De quien no hay
   ninguna canción sigue siendo una suposición: a la que más canta, el primer nombre que quede. La interfaz dice que hay
   que comprobarlo y deja cambiar el nombre de cada voz y quién canta cada línea.
7. **Las huellas no se guardan.** Las de las canciones de referencia viven en memoria mientras hay cola y se olvidan al
   vaciarse, o al corregir algo. Quedan los nombres, los tiempos y el origen, en la base (`quien_canta`). Lo reconocido
   por el sonido se rehace solo al arrancar si cambió el método, y mientras tanto vale lo que había; lo marcado a mano no
   se toca.
8. **Tiene su propia consola**, «¿Quién canta?», junto a Letras y Karaoke, y una cola en la base (`cola_de_letra.rs`, la
   misma que usa la traducción): de una canción, las favoritas, una playlist o toda la biblioteca. Sigue tras cerrar la
   ventana o la aplicación. Lo pedido para una canción suelta va primero, y solo eso avisa al terminar.
9. **La letra se pinta con el resultado** en cualquiera de sus modos (`reproduciendo/cantantes.ts`), con los mismos
   colores que la consola. En el karaoke de la fiesta mandan los de los participantes.
10. **No se separa dos veces.** Si las pistas siguen en la caché se usan; si no, pero el karaoke está hecho, la voz es la
    mezcla menos el instrumental (`quien_canta/resta.rs`), que antes se alinea porque los karaokes antiguos, en MP3,
    empiezan un poco tarde. Solo si no hay ninguno de los dos se separa. En la cola van delante las que ya lo tienen.
    Al revés también: si hay que separarla y la cola del karaoke la esperaba, su karaoke queda hecho; y si el karaoke
    está con esa misma, se espera a que acabe y se usa la suya.
11. **Concierto lo averigua de paso** cuando ya tiene la voz separada o el karaoke hecho, y saca al escenario a quienes cantan
    ([ADR-027](027-virtual-concert.md)). Sin el agregado salen las voces de los créditos y entran juntas en el estribillo.

## Consecuencias

- **Positivas:** una colaboración enseña a todas las personas que la hicieron; quién canta cada línea se sabe sin que el
  audio salga del equipo y lo corregido se conserva.
- **Negativas:** si la canción no está separada ni tiene karaoke, averiguar quién canta tarda lo que tarda separarla. Sin identificar en
  MusicBrainz solo hay lo que digan las etiquetas o ponga la persona.
- **Riesgos y cómo se vigilan:** dos voces parecidas, los coros o las voces dobladas se confunden, y los créditos
  incompletos dan menos voces de las que hay. De quien no hay otra canción en la biblioteca, el nombre se supone. Por eso el resultado se enseña como suposición y se corrige con un toque.
  Las pruebas de `quien_canta/` comprueban el reparto con datos sintéticos.
