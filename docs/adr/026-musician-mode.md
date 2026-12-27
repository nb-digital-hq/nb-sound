# ADR-026: Modo músico, acordes, partituras y tablaturas

**Fecha:** 2026-12-25
**Estado:** Aceptado

## Contexto

Quien toca un instrumento busca los acordes en páginas llenas de anuncios, con errores y sin la mitad de sus canciones,
y paga aparte por practicar más lento o sin la guitarra. NB Sound ya separa las canciones en pistas, conoce su pulso y
su estructura, tiene la letra a tiempo y sabe estirar sin cambiar el tono. Faltaba leer las notas y escribirlas.

## Alternativas consideradas

1. **Buscar acordes y partituras en internet.** Rechazada: son obras con derechos, no cubren toda la biblioteca y
   obligan a decir qué se escucha.
2. **Un modelo grande que transcriba la canción entera.** Rechazada: los que hay pesan cientos de megabytes, piden una
   tarjeta gráfica o no permiten uso comercial.
3. **Un modelo también para los acordes.** Rechazada: los que hay se entrenaron con anotaciones de licencia dudosa. La
   medida propia sobre las pistas separadas basta y se puede corregir.
4. **Dibujar la partitura desde cero.** Rechazada: la notación musical tiene demasiadas reglas. Se usa VexFlow (MIT).
5. **Prometer una transcripción perfecta.** Rechazada: ninguna lo es. Lo dudoso se marca y todo se corrige.
6. **Separar también la guitarra y el piano** con `htdemucs_6s` (MIT, 136 MB). Rechazada tras medirla: distingue bien
   los dos, pero cuesta lo mismo que la primera separación, que sin tarjeta gráfica ya tarda de 2 a 3,5 veces lo que
   dura la canción, y oye guitarras donde no las hay. «Acompañamiento» las lleva juntas.

## Decisión

1. **Un destino propio, Modo músico**, con tres pestañas: Acordes, Partitura y Tablatura, y una barra para practicar.
2. **Dos vueltas.** Los acordes salen de la mezcla en segundos. Las notas llegan cuando la canción está separada, y con
   las pistas los acordes se vuelven a calcular, más finos. Una cola persistente prepara álbumes y playlists de fondo;
   la canción abierta va primero.
3. **Los acordes** se miden pulso a pulso (croma de la armonía y del bajo) y un camino de Viterbi elige la sucesión más
   creíble. La interfaz subraya los que quedaron dudosos.
4. **Las notas** las oye Basic Pitch (Apache-2.0, 230 KB), un agregado aparte, sobre la voz, el acompañamiento y el
   bajo. Donde la voz o el bajo callan se descarta lo leído: son restos de los demás. La batería no lleva modelo: bombo, caja y platos se distinguen por dónde cae la energía de cada golpe.
5. **Cada pulso se parte en doce**, donde caben semicorcheas y tresillos. Cada pentagrama lleva una sola voz, que es
   como mejor se lee una transcripción.
6. **La tablatura** busca el camino más cómodo de la canción entera para guitarra, ukelele o bajo. Las posturas de los
   acordes también se calculan: no hay ninguna tabla copiada.
7. **Lo calculado es caché** (`musico/` en la caché, por la huella del audio) y se puede vaciar en Ajustes. **Lo
   corregido es de la persona**: vive en la base (`musico_correcciones`), viaja en la copia y se aplica al leer, así que
   un análisis nuevo no lo pierde.
8. **Practicar usa la mesa de Studio** ([ADR-025](025-studio.md)): velocidad de 25 a 150 %, metrónomo sobre los pulsos
   reales de la grabación, cuenta atrás, repetición por secciones o compases y silenciar una parte para tocarla.
9. **Se exporta** en PDF, MusicXML 4.0, MIDI y texto. El PDF es propio: una imagen por página. El MIDI sigue el tempo
   de la grabación.
10. **La tipografía musical (Bravura, OFL-1.1) viaja en `static/fuentes/`**, porque VexFlow la trae incrustada y la
    política de contenido no admite fuentes incrustadas. VexFlow solo se carga al abrir una partitura.
11. **Se ve algo cuanto antes.** Los acordes salen primero, sin esperar a las notas, y la partitura dibuja solo los renglones que están a la vista.
12. **La hoja es de quien la lee.** Se elige si acompaña a la música o se queda quieta, y el color del papel. El papel
    no sigue el tema: se lee igual en uno claro que en uno oscuro (`.papel` en `app.css`).
13. **Una sola barra.** Con una canción abierta, la de práctica ocupa el sitio de la de reproducción
    (`core/barraPropia.svelte.ts`), igual que la del editor de Estudio.

## Consecuencias

- **Positivas:** cualquier canción de la biblioteca tiene acordes, partitura y tablatura sin salir del equipo, y lo
  corregido se conserva.
- **Negativas:** separar una canción nueva sin tarjeta gráfica tarda minutos; mientras tanto solo están los acordes. Una
  mezcla muy densa se lee peor, y las voces dobladas quedan en una sola línea.
- **Riesgos y cómo se vigilan:** el compás se deduce del pulso y puede quedar corrido o al doble; «Ajustar» lo cambia y
  las pruebas de `musico/` lo comprueban con canciones sintéticas de notas conocidas.
