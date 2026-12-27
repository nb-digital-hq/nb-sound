-- Quién hizo cada canción y quién canta cada parte.
--
-- `creditos` sale de las etiquetas del archivo y de MusicBrainz, o los pone la
-- persona. `creditos_busqueda` recuerda cuándo se preguntó, para no insistir, y si
-- la persona los corrigió: entonces nada automático los vuelve a tocar.

CREATE TABLE creditos (
    pista_id   INTEGER NOT NULL REFERENCES pistas (id) ON DELETE CASCADE,
    orden      INTEGER NOT NULL CHECK (orden >= 0),
    papel      TEXT    NOT NULL
                       CHECK (papel IN ('interprete', 'voz', 'coros', 'instrumento', 'composicion',
                                        'letra', 'produccion', 'arreglos', 'grabacion', 'mezcla',
                                        'masterizacion', 'remezcla')),
    nombre     TEXT    NOT NULL CHECK (nombre <> ''),
    -- El instrumento, tal como lo da la fuente; vacío en lo demás.
    detalle    TEXT    NOT NULL DEFAULT '',
    origen     TEXT    NOT NULL CHECK (origen IN ('etiqueta', 'musicbrainz', 'usuario')),
    PRIMARY KEY (pista_id, papel, nombre, detalle)
) STRICT, WITHOUT ROWID;

CREATE TABLE creditos_busqueda (
    pista_id     INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    intentada_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    corregida    INTEGER NOT NULL DEFAULT 0 CHECK (corregida IN (0, 1))
) STRICT;

CREATE TABLE quien_canta (
    pista_id  INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    -- JSON: ["nombre", ...]; una cadena vacía es una voz sin nombre.
    personas  TEXT    NOT NULL CHECK (json_valid(personas)),
    -- JSON: [[desde_ms, hasta_ms, [persona, ...]], ...], en orden.
    partes    TEXT    NOT NULL CHECK (json_valid(partes)),
    -- `letra`: lo dice la propia letra; `voz`: se reconoció por el sonido.
    origen    TEXT    NOT NULL CHECK (origen IN ('letra', 'voz', 'usuario')),
    confianza REAL    NOT NULL DEFAULT 1 CHECK (confianza BETWEEN 0 AND 1),
    version   INTEGER NOT NULL CHECK (version > 0)
) STRICT;
