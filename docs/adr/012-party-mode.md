# ADR-012: Modelo de confianza y aislamiento del Modo fiesta

**Fecha:** 2026-10-31
**Estado:** Aceptado

## Contexto

En el Modo fiesta, los invitados presentes en la misma red escanean un código QR desde el navegador de su teléfono,
buscan en el catálogo del anfitrión y sugieren qué suena después. A diferencia de NB Sound Mobile
([ADR-005](005-mobile-contract.md)), cuyo teléfono es del propio usuario y está emparejado con huella fijada, aquí los
clientes son **desconocidos en una red compartida**:

1. Los navegadores móviles muestran una advertencia severa ante un certificado autofirmado en una IP privada. Para
   que cualquiera entre escaneando un código, sin instalar nada, la página se sirve por HTTP en un puerto propio.
2. Cualquier dispositivo de la misma subred puede alcanzar el puerto mientras dura la fiesta.
3. Riesgos: acceso a la sincronización, al audio o al control del reproductor; inundación de sugerencias o búsquedas
   costosas; suplantación entre invitados; exposición de rutas, historial o claves; un servidor que queda abierto.

## Alternativas consideradas

1. **Un rol de invitado en el servidor móvil.** Rechazada: obliga a los navegadores a atravesar la advertencia del
   certificado y mezcla en el mismo enrutador las rutas de control total con las abiertas a desconocidos.
2. **Encolar todo lo que pida cualquiera.** Rechazada: un solo invitado secuestra la sesión.
3. **Un servidor HTTP efímero y aislado, con un token de sesión, rutas mínimas, cuotas y aprobación del
   anfitrión.** Aceptada.

## Decisión

1. **Proceso de red separado**: un servidor `axum` propio en un puerto alto distinto del rango del servidor móvil, que
   **solo escucha mientras el Modo fiesta está encendido**. Apagarlo o cerrar la aplicación cierra el puerto y borra
   todo su estado en memoria.
2. **Token de sesión**: 128 bits del generador del sistema en la URL del QR, comparados en tiempo constante. La página
   es un único documento embebido en el binario, sin peticiones externas, y emite una cookie `HttpOnly;
SameSite=Strict` con un identificador de invitado. Rotar el QR invalida el token y las cookies anteriores.
3. **Superficie mínima, sin audio**: la página, el estado (qué suena y las sugerencias), la búsqueda (como mucho 25
   resultados, sin rutas), sugerir (cuerpo de 512 bytes como máximo) y la miniatura de 64 px de una pista de la
   biblioteca. No existe ninguna ruta que sirva audio ni portadas originales.
4. **Cuotas en memoria**: 3 sugerencias pendientes por invitado (cookie e IP), 10 segundos entre envíos, 50 pendientes
   en total y 30 peticiones por minuto por IP (90 desde la 1.1, ver punto 7). Ninguna sugerencia escribe en la base.
5. **El anfitrión decide**: de fábrica, cada sugerencia espera a que la acepte, la descarte o bloquee al invitado. Con
   "Encolar sugerencias automáticamente" entran solas, siempre al final de la cola: nunca interrumpen la canción que
   suena ni cambian el volumen.
6. **La página habla el idioma del navegador del invitado** ([ADR-011](011-internationalization.md)).
7. **Sala de la 1.1** (`fiesta_sala.rs`, todo en memoria y con cotas): **Turno de karaoke** (cola de 40 turnos,
   uno o dos cantantes; el anfitrión da paso al siguiente, que suena con el karaoke activo), **color por
   participante** (12 tonos de la paleta de la aplicación, por orden de llegada), letra en vivo con el color de quien
   canta (la preparada en el equipo o, si no la hay, la del proveedor por líneas, que se pinta a lo largo de lo que
   dura cada verso), **aplausómetro y reacciones** (600 como mucho; en un dueto cuentan para el lado que canta: Batalla de
   coros), **dedicatorias** (120 caracteres, 20 en espera; las lee el locutor si hay voz instalada,
   [ADR-022](022-radio-hosts.md)) y **A ciegas multijugador** con marcador (100 jugadores). Rutas nuevas: `sala`,
   `letra`, `turno`, `turno/salir`, `reaccion` y `ciegas`, todas con el mismo token y la misma cookie. Con la letra en
   vivo y las reacciones, el límite sube a 90 peticiones por minuto por IP. La página se rediseñó (portada y color
   de acento, pestañas Pedir, Karaoke, Letra y A ciegas) y sigue sin peticiones externas. Todo funciona desde el navegador del invitado sin instalar nada; un enlace
   secundario «Abrir en NB Sound» (`nbsound://fiesta?url=…`) deja abrir la misma sesión en NB Sound Mobile si lo tiene,
   sin que la web dependa de ello.
8. **Ronda de interfaz de la 1.1** (enmienda): el panel del anfitrión se ordena por uso (QR, Karaoke con un botón
   «Que cante…» para dar paso al turno, Peticiones con su interruptor de encolar solas, y A ciegas con su marcador);
   las reacciones ya no se listan: **flotan en grande sobre la pantalla** unos segundos (evento `fiesta:reaccion`).
   Los aciertos del anfitrión en A ciegas suman al marcador de todos con su nombre de perfil o «Anfitrión»; un
   invitado sin nombre sale como «Invitado N». En la página, el nombre se pide una vez arriba, el karaoke explica
   cómo apuntarse (el dúo va plegado) y la pestaña Letra se abre sola cuando te toca; la pestaña abierta va en la
   URL (`#karaoke`) y en el enlace a la aplicación (`&vista=karaoke`). Las dedicatorias se guardan aunque otro ya
   pidiera la canción, se descartan con su petición y se leen con la voz principal; cualquier texto se prepara para
   el locutor en `locutor/texto.rs` (Unicode NFC, letras ajenas plegadas, emojis y enlaces fuera, signos repetidos en
   uno, decimales y miles, siglas deletreadas).
9. **El dúo sigue a la grabación si se sabe quién canta** (enmienda de la 1.1): con tantas voces como participantes
   ([ADR-028](028-credits-and-voices.md)), cada quien lleva una (`fiesta_sala::repartir_por_voces`). No se averigua nada
   para eso, y con más o menos voces que participantes vale el reparto por secciones.
10. **Ronda 2 de la 1.1** (enmienda): el reparto del dúo asigna **todas** las líneas: por la sección de la
    inteligencia lírica (estribillo a los dos) y, fuera de ella o sin estructura, alternando estrofas; una línea sin
    tiempo sigue a la anterior. Las líneas «a los dos» se pintan con el degradado de ambos colores (antes un `color`
    con degradado, inválido, las dejaba en blanco). El PC muestra en Letras la leyenda (nombre y color de cada uno,
    y «Los dos») y colorea cada línea con el mismo reparto (`fiesta_karaoke`). La página de invitados vuelve a
    cargar la letra cuando cambia la canción, el turno o los colores, repinta todas las líneas desde la posición y
    consulta la sala cada 2 s, el estado cada 5 s y al volver a la pestaña: reacciona sin recargar. El límite sube a
    150 peticiones por minuto por IP. Lo que llega a la cola desde la fiesta queda marcado y se puede quitar de una
    vez desde la cola del PC. La vista inicial se puede pedir con `?vista=` (o `#`), y el panel del anfitrión
    ofrece «Copiar enlace» junto al QR, centrado.
11. **Ronda 3 de la 1.1** (enmienda):
    - **Peticiones aceptadas.** Suenan en el orden de llegada, justo después de la canción actual y antes del resto de la
      cola. Elegir otra música no las borra: siguen siendo lo siguiente. Con la radio, una sesión del DJ o un mashup,
      la petición espera a que acabe la canción en curso; entonces el modo se deja y suena la petición. Una partida de
      A ciegas no se corta por una petición. Con peticiones pendientes, el botón de la cola aparece en cualquier barra
      (salvo A ciegas), para vaciarlas o quitarlas.
    - **Karaoke.** Solo se puede pedir turno con canciones que tienen el instrumental listo: la búsqueda marca
      `karaoke` y el servidor rechaza las demás con 422. El turno se da por cantado en cuanto su canción deja de sonar
      (otra canción, fin o parada), y con él desaparecen sus aplausos.
    - **A ciegas.** El marcador de los invitados vuelve a cero cuando la ronda acaba (terminada o cerrada) y al empezar
      otra.
    - **Página de invitados.** Solo cambia de pestaña una vez, cuando empieza el turno propio, y nunca al acabar un
      fragmento. En pausa, la letra no avanza sola. La letra va centrada.
    - **Copiar enlace.** El enlace se copia desde el proceso de la aplicación (`portapapeles_copiar`): WebKitGTK no
      deja usar `navigator.clipboard`.

## Consecuencias

- **Positivas:** cualquier teléfono entra sin instalar nada ni aceptar advertencias; un invitado nunca descarga
  música, lee el historial ni controla el reproductor; la base no recibe ninguna escritura desde la red.
- **Negativas:** el tráfico va por HTTP dentro de la red local; por él solo viajan títulos de la búsqueda y el
  identificador de la pista sugerida.
- **Riesgos y cómo se vigilan:** que se comparta la URL o se borren las cookies para esquivar la cuota; la cuota es
  también por IP, el modo moderado es el de fábrica y el QR se rota con un clic.
