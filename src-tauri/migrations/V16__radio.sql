--
-- V16: la radio (ADR-021).
--
-- Una emisora propia no guarda su programación: la calcula el reloj virtual a
-- partir de su semilla, sus pistas y la hora (`radio/reloj.rs`). Aquí solo vive
-- lo que la define y lo que el usuario decidió sobre ella.
--

CREATE TABLE emisoras (
    id                 INTEGER PRIMARY KEY,
    -- El nombre que eligió el usuario. Vacío en las automáticas: la interfaz lo
    -- compone en su idioma a partir de `origen` y `tema`.
    nombre             TEXT    NOT NULL DEFAULT '',
    -- Estable entre reinicios y entre equipos: de ella sale la semilla del reloj.
    clave              TEXT    NOT NULL UNIQUE CHECK (clave <> ''),
    origen             TEXT    NOT NULL CHECK (origen IN
                           ('playlist', 'artista', 'genero', 'epoca', 'energia', 'calma',
                            'favoritas', 'redescubrimiento')),
    -- El género, la década o el nombre del artista o de la playlist.
    tema               TEXT    NOT NULL DEFAULT '',
    -- La posición en el dial ficticio, en MHz (87,5 a 108,0).
    dial               REAL    NOT NULL CHECK (dial BETWEEN 87.5 AND 108.0),
    tono               INTEGER NOT NULL CHECK (tono BETWEEN 0 AND 359),
    forma              TEXT    NOT NULL DEFAULT 'circulo'
                               CHECK (forma IN ('circulo', 'rombo', 'hexagono', 'onda', 'estrella')),
    personalidad       TEXT    NOT NULL DEFAULT 'cercana'
                               CHECK (personalidad IN ('cercana', 'energica', 'nocturna', 'elegante', 'divertida')),
    -- Cuántos locutores conversan: 0 es una emisora sin locutor.
    locutores          INTEGER NOT NULL DEFAULT 1 CHECK (locutores BETWEEN 0 AND 3),
    frecuencia_locutor TEXT    NOT NULL DEFAULT 'normal'
                               CHECK (frecuencia_locutor IN ('apagado', 'poca', 'normal', 'mucha')),
    -- Si el locutor puede hablar sobre la intro o el final instrumental.
    hablar_encima      INTEGER NOT NULL DEFAULT 1 CHECK (hablar_encima IN (0, 1)),
    color_acustico     TEXT    NOT NULL DEFAULT 'ninguno'
                               CHECK (color_acustico IN ('ninguno', 'calida', 'broadcast', 'vinilo')),
    -- Las voces elegidas (JSON con ids del catálogo); vacío elige por idioma.
    voces              TEXT    NOT NULL DEFAULT '[]' CHECK (json_valid(voces)),
    -- Programación por franjas: mañana, tarde, noche y madrugada.
    por_horario        INTEGER NOT NULL DEFAULT 0 CHECK (por_horario IN (0, 1)),
    automatica         INTEGER NOT NULL DEFAULT 0 CHECK (automatica IN (0, 1)),
    creada_en          TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE UNIQUE INDEX emisoras_por_dial ON emisoras (dial);

CREATE TABLE emisora_pistas (
    emisora_id INTEGER NOT NULL REFERENCES emisoras (id) ON DELETE CASCADE,
    pista_id   INTEGER NOT NULL REFERENCES pistas (id) ON DELETE CASCADE,
    PRIMARY KEY (emisora_id, pista_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX emisora_pistas_por_pista ON emisora_pistas (pista_id);

-- Las emisoras en vivo que el usuario guardó. Guardarla es también su permiso
-- para conectar con su servidor (`net.rs`).
CREATE TABLE radio_vivo_favoritas (
    uuid        TEXT    PRIMARY KEY CHECK (uuid <> ''),
    nombre      TEXT    NOT NULL CHECK (nombre <> ''),
    url         TEXT    NOT NULL CHECK (url LIKE 'http://%' OR url LIKE 'https://%'),
    pais        TEXT    NOT NULL DEFAULT '',
    idioma      TEXT    NOT NULL DEFAULT '',
    etiquetas   TEXT    NOT NULL DEFAULT '',
    codec       TEXT    NOT NULL DEFAULT '',
    bitrate     INTEGER NOT NULL DEFAULT 0 CHECK (bitrate >= 0),
    banda       TEXT    NOT NULL DEFAULT 'web' CHECK (banda IN ('am', 'fm', 'web')),
    frecuencia  REAL,
    agregada_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT, WITHOUT ROWID;

-- Lo que el usuario guardó desde «¿Qué acaba de sonar?» en una emisora en vivo:
-- solo el título que dio la emisora, para buscarlo luego en su biblioteca.
CREATE TABLE radio_vivo_guardadas (
    id          INTEGER PRIMARY KEY,
    titulo      TEXT    NOT NULL CHECK (titulo <> ''),
    emisora     TEXT    NOT NULL DEFAULT '',
    guardada_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
