--
-- V21: versiones que se pueden ocultar y salidas de sonido ya vistas (ADR-025).
--
-- `oculta` es una versión de Estudio que la persona no quiere ver mezclada con su
-- música: sigue en Estudio y en ningún otro sitio, porque todo lo demás pide
-- `estado = 'biblioteca'`. Ampliar un CHECK reescribiendo el esquema es lo que
-- recomienda SQLite cuando las filas existentes ya lo cumplen: rehacer la tabla
-- obligaría a rehacer también sus índices, disparadores y referencias.
--

PRAGMA writable_schema = ON;
UPDATE sqlite_schema
   SET sql = replace(sql, 'estado IN (''biblioteca'', ''duplicado'')',
                          'estado IN (''biblioteca'', ''duplicado'', ''oculta'')')
 WHERE type = 'table' AND name = 'pistas';
PRAGMA writable_schema = RESET;

-- Las salidas que se han usado, para preparar su sonido sin tenerlas conectadas.
CREATE TABLE estudio_salidas (
    clave         TEXT    PRIMARY KEY CHECK (clave <> ''),
    nombre        TEXT    NOT NULL,
    vista_en      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT, WITHOUT ROWID;
