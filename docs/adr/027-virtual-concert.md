# ADR-027: Concierto, la música tocada por una banda en 2D o en 3D

**Fecha:** 2026-12-25
**Estado:** Aceptado

## Contexto

Escuchar una lista no se parece a ir a un concierto: faltan el orden pensado, la espera, el público y ver tocar. NB Sound
ya sabe lo que hace falta para montar uno con la música de cada quien: separa las pistas, conoce los pulsos, los golpes
de la batería y la estructura, tiene la letra a tiempo, un locutor y una fiesta con los teléfonos de los invitados.

## Alternativas consideradas

1. **Un visualizador de barras o partículas.** Rechazada: no cuenta nada de la canción ni de quién la toca.
2. **Réplicas de los artistas reales**, con su cara o con modelos hechos a partir de fotos. Rechazada: es usar la imagen
   de una persona sin su permiso. Los músicos son personajes inventados.
3. **Un motor de videojuegos.** Rechazada: pesa más que toda la aplicación y queda fuera de su ventana.
4. **Calcular la animación mientras suena, a partir del sonido.** Rechazada: llega tarde a cada golpe y no distingue
   quién toca. Con un guion preparado, la baqueta baja antes de que suene la caja.
5. **Solo la escena en 3D.** Rechazada: pide tarjeta gráfica, tarda en montarse y los personajes de una galería cerrada
   se parecen poco a cada artista. Un dibujo hecho punto a punto sí toma el peinado, la barba, las gafas y la ropa.
6. **Grabaciones de público.** Rechazada: su licencia no siempre es clara y se nota cuando se repiten.
7. **Exportar el concierto en vídeo.** Rechazada: sería distribuir la grabación original.

## Decisión

1. **Un destino propio, Concierto.** Con un artista es un concierto; con dos a cinco, un festival con sus horarios.
2. **El cartel se arma con un arco**: apertura, cuerpo, balada, cierre y bis, según lo que se escucha y la energía de cada
   canción. Quien lo va a ver cambia el orden y quita canciones.
3. **Un guion por canción** (`concierto/guion.rs`) dice cuándo cae cada golpe, cuánto suenan la voz, el bajo y los demás
   instrumentos, y qué momento es. Sale primero de la mezcla, en segundos, y mejora al separar las pistas. Se preparan la
   canción que suena y las dos siguientes, o todas antes de empezar. Es caché (`concierto/`) y se rehace solo.
4. **El reproductor manda.** El concierto es un modo suyo, con sus fases entre canciones; la escena solo lee su reloj. Al
   salir vuelve la cola que había. Solo hay un concierto a la vez.
5. **El público es sonido sintetizado**, sin grabaciones: murmullo, aplauso, palmas, rugido y coro, que responden a la
   canción. El aplauso son treinta personas cercanas, cada una con su ritmo, su tono y su sitio, sobre el rumor de las
   demás y los rebotes de la sala (`concierto/palmas.rs`): con chasquidos sueltos sonaba a hoguera. Cada recinto pone su acústica con la mesa de Studio ([ADR-025](025-studio.md)) sin pisar la de la persona.
6. **Hay dos vistas, y se elige al crear el concierto** (`VistaConcierto`). Con uno en marcha no cambia: hay que
   terminarlo. La de 2D es la propuesta de entrada.
   - **2D** (`ui/concierto/mundo/`): los tres recintos, la banda, el público y las luces se dibujan con código, punto a
     punto, sin imágenes. Se compone en memoria y se sube entera una vez por fotograma, a treinta por segundo; la
     cámara amplía siempre un número entero de veces. No necesita tarjeta gráfica.
   - **3D** (`ui/concierto/escena/`): lo que cuentan los puntos 7 a 9. Si no arranca, el concierto sigue en 2D.
7. **La escena en 3D es de Three.js (MIT)**, en la misma ventana. Los instrumentos, el equipo y los recintos se modelan con
   código a su tamaño real, y sus suelos y paredes llevan fotos CC0 de Poly Haven. Todo se carga al abrir la sala, con el telón
   echado hasta que la banda está vestida.
8. **La gente es de verdad por dentro.** Los músicos y el público son cuarenta personas inventadas de Microsoft Rocketbox
   (MIT), con sus proporciones, su ropa y su cara; `scripts/gente.mjs` las empaqueta. Nunca se mezclan partes de una con
   otra: se probó un vestuario por piezas y daba cuerpos imposibles. Se les cambia el color de la piel, el pelo y la ropa
   con unas zonas calculadas al empaquetar.
   - **Los movimientos son capturados** de actores de esa misma biblioteca: bailar, cantar, animar, andar, tocar sentado. Se
     ajustan al compás de cada canción y a la velocidad del paso, para que los pies no patinen (`escena/baile.ts`).
   - Encima, las manos van a las cuerdas, las teclas, los tambores o el micrófono con cinemática inversa
     (`escena/esqueleto.ts`), y la cara canta, parpadea y mira. Quienes cantan no ocupan el mismo sitio.
   - El público usa las mismas personas con menos detalle; sus posturas van en una textura y las mueve la gráfica.
9. **La imagen se revela al final** (`escena/revelado.ts`): resplandor de las luces, curva de cine y viñeta. El suelo
   refleja la escena y una luz da sombra. El reflejo, las sombras y las pantallas de los lados se turnan entre
   fotogramas, y del público solo quien está cerca se dibuja con detalle.
10. **La calidad se adapta**: si el equipo no llega, primero baja la nitidez, que vuelve cuando hay holgura, y después los
    reflejos, las sombras y la gente. En 2D, si no llega, baja a la mitad el
    público. En pausa no se anima.
11. **La banda se propone sola** a partir del nombre del artista y los colores de su portada, siempre igual para el mismo,
    y se puede vestir. Lo guardado vive en la base (`concierto_bandas`) y viaja en la copia.
12. **Cada cantante se parece a sí mismo, sin ser un retrato** (`concierto/aire.rs`). De las fotos donde se le vea la cara
    se toman unos rasgos (`concierto/rostro.rs`): tono de piel, color, largo, volumen y rizo del pelo, flequillo, barba o
    bigote, gafas, lo que lleva en la cabeza, la ropa y sus colores, aretes, cadena y labios pintados. En 2D se le dibuja
    con todos ellos; en 3D se elige, de la galería, a quien más se le acerca, y se le ajusta el tono. Se miran la de la biblioteca y las de los servicios de imágenes, y solo valen las que llevan su mismo nombre. Sirve también para invitados que no están en la biblioteca.
    - La cara se encuentra en el equipo con YuNet (MIT, 230 KB), y qué es pelo, piel, ropa o accesorio lo dice el
      segmentador de varias clases de MediaPipe (Apache-2.0, 8 MB). Los dos van dentro de la aplicación y se sueltan al
      acabar. La foto no sale del equipo, no se
      reconoce a nadie y no se copia ninguna cara: solo se guardan los rasgos (`concierto_rostros`).
    - **El tono de piel sale de varias fotos**, no de una: un retrato quemado o a contraluz cambia la tez de una persona.
      Se descartan las teñidas y las repetidas, y se queda el tono del medio. Las portadas de sus discos pesan la mitad.
    - **Los demás rasgos se votan** entre las cinco fotos que mejor se ven (`concierto/acuerdo.rs`): unas gafas, una gorra
      o una sombra que parece barba tienen que repetirse en más de la mitad. La ropa es la de la mejor foto.
    - El cuerpo sale del género que declaran las fichas públicas (TheAudioDB, Wikipedia o MusicBrainz), nunca de la foto.
    - **Lo que no se sabe queda neutro.** A una persona de verdad nunca se le sortea la tez.
13. **Cantan quienes cantan la canción.** Con los créditos y el reparto de [ADR-028](028-credits-and-voices.md) salen
    hasta tres voces más, cada una en su franja del escenario. La cámara, el foco y la mirada del público van con quien
    canta en cada momento; sin reparto, los invitados entran en el estribillo.
14. **Nadie se sale del escenario** (`escena/andar.ts`): se camina de un punto a otro dentro de lo que se puede pisar, y a
    la pasarela se entra por el centro. Una prueba recorre tres minutos en cada recinto.
15. **La linterna va en la mano.** El brazo y la luz de cada persona del público salen del mismo cálculo en la gráfica.
16. **Seis cámaras, las mismas en 2D y en 3D** (`camaras.ts`): dos que van solas, una suave que nunca corta y otra
    cinematográfica; tres fijas, a quien canta, a todo el escenario y a la letra; y la libre, que lleva la persona.
    Arrastrar en las que van solas pasa a la libre, y el siguiente toque vuelve a la de antes; las fijas no se cogen. Llevan su propio reloj, así que se mueven en pausa, y conservan su sitio si la
    escena se vuelve a montar con otra calidad.
17. **Los teléfonos de la fiesta son luces del público** ([ADR-012](012-party-mode.md)): reciben el gesto, el color y el
    pulso, y cada uno lleva el compás.
18. **Destellos con límite.** Los teléfonos nunca pasan de tres por segundo. Con el movimiento reducido no hay láseres,
    fuego ni cortes rápidos, y la luz de los teléfonos queda fija.
19. **La sala es oscura en cualquier tema.** Los colores de lo que hay dentro del escenario están en un solo archivo
    (`ui/concierto/colores.ts`): es un mundo pintado, no interfaz, y no sigue las reglas de
    [ADR-008](008-design-system.md).
20. **Solo la vista en 3D sale como experimental**, y se dice donde se elige y en la sala. La 2D está terminada.
21. **Un concierto en marcha no bloquea el siguiente.** El cartel se puede montar y preparar mientras suena otro; al
    empezarlo, el reproductor cierra el anterior y conserva la cola que había antes de los dos.
22. **La duración sale de la música que hay** (`cartel::duraciones`). Se ofrecen bloques mientras quepan, y lo último es
    tocarlo todo. En un festival, el tiempo que a un artista le sobra pasa a los demás.
23. **El escenario automático se sortea** con una semilla que viaja con la petición: al cambiar otra cosa no salta, y se
    puede volver a sortear. Repartir siempre los tres igual daba un estadio en cada concierto de un solo artista.
24. **Quien presenta no se repite** (`locutor/presentador.rs`). Cada intervención se compone de piezas que se barajan por
    concierto y no vuelven hasta que se han dicho todas. Habla también antes de algunas canciones, de las baladas, del
    cierre y del bis, solo con lo que se sabe del cartel. En un concierto largo, la voz se prepara según avanza.
25. **El verso lleva el color de quien lo canta y el nombre va a los lados** (`ui/concierto/rotulo.ts`): escribirlo sobre la
    letra la tapaba. Sale al pie de las pantallas laterales, en píxeles en 2D y en alta en 3D, y cambia con quien enfocan.
26. **Cada canción tiene su manera de escucharse** (`concierto/caracter.rs`): solemne, íntima, animada o explosiva. Sale de
    lo que ya se sabe de ella (el análisis profundo, la energía, el género y el título), sin modelos nuevos. En una
    solemne el público calla, no hay palmas, coro, saltos, fuego ni destellos, y se aplaude al terminar, tras un instante
    de silencio. Una palabra del título no basta si el sonido la desmiente. También decide qué canciones son baladas.
27. **Suben quienes suenan** (`concierto/suenan.rs`, `ui/concierto/formacion.ts`). Con las pistas separadas se mira cuáles
    llegan al 7 % de la mezcla. Sin ellas no se separa nada: se miden los graves y los golpes secos de la mezcla, con
    límites sacados de medir más de cien canciones. Sin graves y con voces, es un coro. La banda cambia
    entre canciones, con las luces apagadas, y nunca dos veces en la misma.

## Consecuencias

- **Positivas:** cualquier artista de la biblioteca da un concierto distinto, y la música nunca sale del equipo.
  Sin internet también funciona: quien no tenga una foto clara sale con rasgos neutros.
- **Negativas:** las personas y sus movimientos suman unos 34 MB al instalador, y cada una se carga solo cuando sale. La escena usa la tarjeta gráfica mientras está abierta, y separar una canción nueva sin ella tarda
  minutos; hasta entonces la banda sigue la mezcla.
- **Riesgos y cómo se vigilan:** que la escena vaya a destiempo. Toda animación sale del guion y del reloj del
  reproductor, y las pruebas de `ui/concierto/` y `concierto/` comprueban la lectura y las fases.
