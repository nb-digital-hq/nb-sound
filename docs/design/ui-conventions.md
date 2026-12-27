# Convenciones de interfaz

> **Estado:** Aplicable. Las vigila `scripts/check-ui.mjs` (en `pnpm guardianes` y en el gancho de pre-commit).

| Regla                                                         | Por qué                                                                              |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| Ningún color literal: solo tokens `--m3c-*`                   | Los 100 temas y el color por portada tienen que poder cambiar todo                   |
| Sin desenfoques (`backdrop-filter`) en el cromo permanente    | En WebKitGTK cuestan fotogramas en cada desplazamiento                               |
| Sin `will-change`                                             | Reserva memoria de composición para siempre                                          |
| Nada se anima en reposo                                       | Una animación permanente gasta CPU y batería sin que nadie la mire                   |
| Ningún `:hover` mueve la caja del elemento                    | Mover lo que está bajo el ratón provoca parpadeos y clics fallidos                   |
| Iconos SVG del catálogo, nunca emojis ni letras como iconos   | Coherencia y accesibilidad                                                           |
| Ninguna acción exclusiva del ratón                            | Todo se puede hacer con teclado: las filas con Enter, los menús con flechas y Escape |
| El foco siempre visible                                       | Navegación con teclado                                                               |
| Ninguna clase pintada sin regla de CSS                        | Una clase sin regla es un defecto que no se ve                                       |
| Ningún medio servido desde el esquema propio de la aplicación | WebKitGTK no lo reproduce; el audio es del motor de Rust                             |
| Ningún texto en el marcado                                    | Todo sale de los diccionarios ([i18n](../architecture/i18n.md)); `check-i18n`        |
| Los componentes del sistema de diseño se usan                 | Uno sin usar es mantenimiento sin función                                            |

## Disposición

- La ventana tiene cuatro partes fijas (barra lateral, barra superior, barra de reproducción y el lienzo) y solo el
  lienzo se desplaza. Las barras son opacas.
- La barra lateral se contrae a iconos en ventanas estrechas o a petición, y lo recuerda.
- La barra de reproducción decide qué cabe por su propio ancho: por debajo de 876 px, letras pasa al menú ···; por
  debajo de 748 px, también aleatorio, repetir, karaoke y Modo seguro. Pantalla completa vive siempre en el menú.
  Nada se pierde ni se pisa. Los controles centrales quedan centrados en la barra: las dos columnas laterales miden
  lo mismo y ninguna menos que los extras.
- La cola, el volumen y el menú ··· expanden la barra en su sitio: una sola superficie con el fondo y el borde de la
  barra sale de su borde superior, centrada en el botón y dentro de la barra, y cambia de tamaño al pasar de uno a
  otro. Solo se anima al abrirse, cerrarse o cambiar, y sin animar el tamaño de ninguna caja: la capa ocupa ya todo
  el ancho de la barra y lo visible se recorta con `clip-path` y se mueve con `transform` (60 fps, sin recolocar
  nada). El borde de la superficie baja por sus lados solo hasta las esquinas cóncavas; la curva lo lleva al borde
  superior de la barra y por debajo de la unión no se dibuja nada.
- El temporizador de sueño ofrece lo que tiene sentido en cada barra: en la radio en vivo, solo minutos; en la
  radio propia, minutos, al acabar la canción y **la despedida del locutor** (se dice antes de dormir); en el DJ,
  minutos, al acabar la pista y al acabar la sesión; en DJ MashUps, minutos y al acabar el mashup; en lo demás,
  minutos, al acabar la canción y tras el próximo estribillo (`suenosDe` en `barra/modos.ts`).
- La cola marca lo que pidió el Modo fiesta y ofrece quitarlo de una vez («Quitar las de la fiesta») además de
  vaciarla. La canción que suena no se quita nunca.
- La radio propia no se busca: su progreso es un indicador sin tirador. En DJ MashUps la barra lleva la portada
  del mashup.
- Las vistas se actualizan solas con los eventos del motor (`radio:cambio`, `dj:cambio`, `fiesta:cambio`,
  `biblioteca:cambio`…): nada espera a cambiar de vista para aparecer.
- En Letras no hay textos que expliquen el modo o la sincronía: solo errores reales y estados con una acción.
  El verso activo se centra desplazando solo la lista (nunca la ventana), con suavidad al verso siguiente y sin
  animar tamaños de letra; al redimensionar, entrar o salir de pantalla completa o mostrar la traducción se vuelve a
  centrar sin tirones (`letras/centrar.ts`).
- **Barras contextuales.** La barra cambia según lo que suena (`src/lib/ui/barra/modos.ts`) y solo ofrece lo que
  el motor admite en ese modo. El grupo central sigue centrado y simétrico, con reproducir/pausar en medio:

  | Modo                      | Izquierda (datos)                                                | Grupo central                                              | Progreso                                              | Extras                                           |
  | ------------------------- | ---------------------------------------------------------------- | ---------------------------------------------------------- | ----------------------------------------------------- | ------------------------------------------------ |
  | Normal (biblioteca, cola) | portada, título, artista, álbum                                  | aleatorio · anterior · ▶ · siguiente · repetir             | se busca                                              | letras, karaoke, Modo seguro, cola, volumen, ··· |
  | Radio (emisora propia)    | dial y emisora; canción; «Después: …» o lo que dice el locutor   | Al aire · ▶ (volver al directo) · dejar la radio           | solo se ve: es un reloj                               | letras, volumen, ···                             |
  | Radio en vivo             | «Radio en vivo»; nombre de la emisora; lo que anuncia            | favorita · ▶ (volver al directo) · dejar la radio          | «En vivo» y el estado del flujo; guardar lo que suena | volumen, ···                                     |
  | DJ Privado                | «DJ Privado · sesión»; canción; «Pista n de N» o «Mezclando · %» | ver la sesión · anterior · ▶ · mezclar ya · me gusta       | se busca (cancela la mezcla)                          | letras, Modo seguro, volumen, ···                |
  | DJ MashUps                | BPM; título del mashup; artistas                                 | ver el mashup · −10 s · ▶ · +10 s · añadir a la biblioteca | se busca                                              | volumen, ···                                     |
  | A ciegas                  | «A ciegas», sin portada ni título                                | ver la partida · callar el fragmento                       | solo se ve                                            | volumen, ···                                     |

  Lo que el motor descarta o lo que sacaría del modo (saltar o buscar en la radio, aleatorio, repetición, la
  cola, el karaoke) no aparece; no se deja apagado. En la barra estrecha los botones de los extremos del grupo se
  pasan al menú o desaparecen, como aleatorio y repetir. Con una canción abierta, el editor de Estudio
  pone su barra (`estudio/BarraEditor.svelte`) en el sitio de la de reproducción, porque suena la edición y no la
  biblioteca; nunca se ven las dos. El Modo músico hace lo mismo con la de práctica (`musico/BarraPractica.svelte`).

- Lo que necesita un permiso de red ofrece «Ir a privacidad», que abre Ajustes en «Privacidad y servicios en línea»
  y resalta el ajuste concreto.
- La vista expandida de reproducción cubre el lienzo y las barras de navegación con una superficie opaca. Al
  abrirla sobre otra pantalla, las barras de navegación y el contenido inferior siguen montados, quedan inactivos
  y suspenden el renderizado de sus descendientes con `content-visibility`. Así conservan su estado y desplazamiento.
  Al recuperar el foco o la visibilidad, la superposición suspende el renderizado de sus descendientes durante
  un fotograma para que WebKit pueda descartar y volver a pintar sus capas sin desmontar Letras.
  La cabecera de la vista y la barra de reproducción solo tienen transiciones en modo inmersivo.
- El fondo nativo de respaldo de la ventana principal usa la superficie oscura de fábrica. El documento pinta
  su propia superficie con el fondo del tema activo, incluidos los cambios de tema durante la sesión.
- En Linux, cada vista web compone el fotograma entero: se desactiva el seguimiento de daños de WebKitGTK
  (`PropagateDamagingInformation`, `UseDamagingInformationForCompositing`, `UnifyDamagedRegions`, activo por
  defecto desde 2.50). Con él, un búfer que no conserva el fotograma anterior (al mostrar, redimensionar o
  destapar la ventana) dejaba sin pintar lo que no cambiaba: la barra lateral y la cabecera vacías y solo
  visible lo que se movía. Lo aplica `src-tauri/src/webkit_danos.rs` al crear cada ventana.
- Las letras por palabra leen la posición en cada fotograma mientras suenan y actualizan el resaltado al cambiar
  la línea o la palabra activa. El resaltado cambia solo el color, con las métricas tipográficas intactas.
  El centrado de cada verso se aplica en el siguiente fotograma mediante un desplazamiento instantáneo.
- Las consolas (karaoke, dispositivos, añadir música) entran desde la derecha y son modales.

## Textos

- Escritos para personas: sin códigos, sin nombres de bibliotecas, sin causas internas.
- Lo que falla se dice con lo que se puede hacer ("Activa los servicios en línea en Privacidad para descargarlo").
- Lo que se hace en lote se confirma antes; lo de una fila se hace y se dice después.
