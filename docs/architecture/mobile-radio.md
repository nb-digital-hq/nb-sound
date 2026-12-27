# Radio, fiesta y letras bilingües en NB Sound Mobile: formatos

> **Estado:** Implementado en NB Sound 1.1.0 (escritorio). Decisiones: [ADR-021](../adr/021-radio.md),
> [ADR-012](../adr/012-party-mode.md) y [ADR-023](../adr/023-suite-integration.md). Todo es aditivo sobre el
> protocolo 1 del [contrato móvil](mobile-contract.md): un cliente que no conoce un campo lo ignora.

## Emisoras del PC

`GET /api/v1/radio/stations` (autenticado con el emparejamiento de siempre). Devuelve JSON:

```json
{
  "formato": 1,
  "epoca_ms": 1767225600000,
  "duracion_minima_ms": 1000,
  "emisoras": [
    {
      "id": 7,
      "clave": "energia",
      "nombre": "",
      "origen": "energia",
      "tema": "",
      "dial": 95.1,
      "color_acustico": "original",
      "por_horario": true,
      "automatica": true,
      "semilla": "energia",
      "pistas": [
        [12, 201500],
        [40, 187000]
      ],
      "franjas": {
        "manana": { "semilla": "energia#manana", "pistas": [[12, 201500]] }
      }
    }
  ]
}
```

| Campo                | Significado                                                                                                                                                                                                |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `formato`            | 1. Otro valor se ignora entero                                                                                                                                                                             |
| `epoca_ms`           | Época del reloj (2026-01-01T00:00:00Z)                                                                                                                                                                     |
| `duracion_minima_ms` | Una pista más corta cuenta como esta duración                                                                                                                                                              |
| `origen`             | `playlist`, `artista`, `genero`, `epoca`, `energia`, `calma`, `favoritas` o `redescubrimiento`                                                                                                             |
| `nombre`             | El nombre visible en el idioma del PC. El teléfono compone el suyo con `origen` y `tema`                                                                                                                   |
| `tema`               | El género, la década o el nombre de la playlist o del artista. Las emisoras de perfil (`clave` `perfil:…`) llegan como `genero` con su nombre ya compuesto en `tema`                                       |
| `pistas`             | `[id, duracion_ms]` ordenadas por `id`, sin repetidos y solo de la biblioteca. Son las del manifiesto                                                                                                      |
| `semilla`            | Texto del que sale la semilla FNV-1a de 64 bits                                                                                                                                                            |
| `franjas`            | Solo si `por_horario`: `madrugada` (0–5 h), `manana` (6–11), `tarde` (12–18) y `noche` (19–23), en hora local del teléfono. Una franja sin entrada (menos de 20 pistas) usa `semilla` y `pistas` generales |

**Reloj.** Para un instante `t` (ms Unix): se elige la franja local si existe; con su `semilla` y sus `pistas`
(si no, las generales) se aplica el mismo reloj que el escritorio (`radio/reloj.rs`): duración total `T`, ciclo
`c = (t - epoca_ms) div T`, orden del ciclo por Fisher–Yates con SplitMix64 sembrado con `mezclar(semilla, c)`,
y la pista cuyo tramo contiene `(t - epoca_ms) mod T`. Las duraciones son las del PC: el teléfono no las sustituye
por las suyas, así ambos suenan a la vez aunque sus metadatos difieran un milisegundo.

El teléfono la vuelve a pedir cuando cambia la versión del manifiesto. Las emisoras de energía, calma,
redescubrimiento y por horario ya no necesitan el análisis del teléfono: llegan resueltas. Si una pista no está
descargada, el teléfono salta a la siguiente emisión igual que con una emisora propia.

## Resumen de la radio en el manifiesto

`GET /api/v1/manifest` añade al final `radio` (lo ignora quien no lo conoce):

```json
{
  "stations_url": "/api/v1/radio/stations",
  "version": "9f2c…",
  "emisoras": [{ "id": 7, "clave": "energia", "nombre": "", "por_horario": true, "automatica": true }]
}
```

`version` (16 hexadecimales) cambia con cualquier cambio de las emisoras o de sus canciones: si es distinta de la
última que vio, el teléfono vuelve a pedir `stations_url`. `por_horario` dice qué emisoras traen franjas.

## Enlace de la fiesta

El mensaje `estado` del control remoto añade `fiesta_url` cuando el Modo fiesta está encendido:
`http://<IPv4 privada>:<puerto>/f/<token de 32 hexadecimales>`. Sin fiesta, el campo no está.

La página de invitados ofrece «Abrir en NB Sound» con el esquema:

```
nbsound://fiesta?url=<enlace de invitados, codificado con encodeURIComponent>
```

El enlace admite una vista inicial: `?vista=` (o `#`) con `pedir`, `karaoke`, `letra` o `juego`; otro valor abre
`pedir`. El esquema la pasa igual: `nbsound://fiesta?url=<…>&vista=letra`, y la app la añade al enlace al abrirlo.

La app valida que el enlace sea `http`/`https` a una IPv4 privada (10/8, 172.16/12, 192.168/16) o de enlace local,
con ruta `/f/<token>`, y abre su pantalla Modo fiesta. La web funciona siempre sin instalar nada: el enlace es
solo un atajo.

## Letras bilingües

La respuesta de `lyrics_url` añade, solo cuando hay algo que poner debajo de cada línea:

| Campo              | Significado                                                                                                                                                                                                     |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bilingual_source` | De qué líneas se habla: `timed` (las de `timed_lyrics.lineas`, con sus palabras unidas por un espacio), `synced` (las líneas con texto de la LRC normalizada) o `plain` (las de la plana normalizada)           |
| `romanized_lines`  | Una cadena por línea, en el mismo orden: la romanización (cirílico, griego, kana, hangul). Solo si alguna línea la necesita. Kanji y chino quedan como están                                                    |
| `translated_lines` | Una cadena por línea: la traducción local del escritorio al idioma elegido en sus Ajustes, si ya está hecha (vacía donde el verso no la necesita). Tiene prioridad sobre la romanización, como en el escritorio |

La traducción es local y se guarda en la base del escritorio: el teléfono la recibe la próxima vez que pide la letra. La tabla `letras_traducciones` de V17 se conserva solo por compatibilidad del esquema y ya no se escribe.

**Pruebas del lado del escritorio.** `radio::emisoras::pruebas::el_telefono_rehace_el_mismo_reloj_que_el_escritorio` rehace el reloj con lo que sirve `/api/v1/radio/stations` y comprueba que da la misma emisión que el escritorio en 50 instantes.
