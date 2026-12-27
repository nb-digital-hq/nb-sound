--
-- V19: Modo músico (ADR-026).
--
-- Lo que se calcula (acordes, notas) es derivado y vive en la caché. Aquí solo
-- está lo que no se puede rehacer: lo que la persona corrige, y la cola.
--

CREATE TABLE musico_correcciones (
    pista_id      INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    datos         TEXT    NOT NULL CHECK (json_valid(datos)),
    cambiado_en   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE TABLE musico_cola (
    pista_id      INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    -- La que está abierta en pantalla va antes que las pedidas en lote.
    urgente       INTEGER NOT NULL DEFAULT 0 CHECK (urgente IN (0, 1)),
    error         TEXT,
    pedida_en     TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX musico_cola_pendientes ON musico_cola (error, urgente, pedida_en);
