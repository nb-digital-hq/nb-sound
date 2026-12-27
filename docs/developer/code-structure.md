# Estructura del código

> **Estado:** Implementado.

```text
docs/                 Fuente única de verdad (español). Empieza en docs/README.md
src/                  Interfaz: SvelteKit 2 + Svelte 5, adaptador estático
  routes/             Una ruta por destino (Inicio, Biblioteca, Playlists, Tu música, DJ, Radio, Estudio, Ajustes...)
  lib/core/           Estado de la aplicación y acceso al puente
  lib/core/ipc/       El único punto de acceso al runtime
  lib/bindings/       Tipos generados desde Rust con ts-rs. No se editan a mano
  lib/i18n/           Diccionarios en español, inglés y portugués
  lib/ui/             Componentes y vistas, por área
static/               Fuentes, marca y favicon
src-tauri/            Runtime: Rust + Tauri 2
  src/comandos.rs     La superficie del puente
  src/reproductor/    La sesión de reproducción
  src/audio/          El motor: decodificador, fuente de la cola, ecualizador, limitador
  src/db/             La base y su acceso
  src/catalogo/       Importar, identificar, etiquetar, organizar, Por revisar
  src/inteligencia_musical/  Tempo, estructura, puntos de mezcla y referencias que comparten los dos DJ
  src/dj/             El DJ Privado: planificador, intérprete, ejecutor y actuaciones
  src/mashup/         DJ Mashups
  src/estudio/        Studio: efectos en directo, versiones y editor por pistas
  src/musico/         Modo músico: acordes, notas, partitura, tablatura y exportación
  src/concierto/      Concierto: cartel, guion y carácter de cada canción, qué suena, público, bandas y luces
  src/quien_canta/    Quién canta cada parte de una canción
  src/versos/         Buscar por lo que dicen las letras
  src/inteligencia_lirica/  Letra por palabra con Whisper y su cola
  src/modo_seguro/    Las reglas del Modo seguro
  src/traduccion/     Traducir la letra en el equipo
  src/cola_de_letra.rs La cola de traducir y de averiguar quién canta
  src/radio/          Emisoras propias, su reloj y la radio en vivo
  src/locutor/        Los locutores: voces, fonemas, nombres en inglés, guiones y quien presenta los conciertos
  src/suite/          Integración con la suite: tablero, órdenes, copias, modelos y puentes
  src/movil/          El servidor para NB Sound Mobile
  src/a_ciegas/       El juego
  src/playlists/      Playlists inteligentes y automáticas
  src/net.rs          La única salida a internet
  src/telemetry.rs    Registro local redactado; no envía nada
  src/idioma.rs       El idioma de lo que nombra el runtime
  migrations/         SQL embebido; una migración publicada no se edita
  tests/              Pruebas de integración: contrato móvil, audio, arranque, catalogación
  tools/              Herramientas de publicación (catálogo de NB Hub)
  vendor/nb-shared/   Exportación sellada de las bibliotecas compartidas con NB Hub
scripts/              Guardianes, binarios, empaquetado, avisos de terceros, publicación y QA
.github/              CI, ediciones, publicación y catálogo de NB Hub
```
