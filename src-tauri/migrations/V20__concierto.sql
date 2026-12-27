--
-- V20: Concierto virtual (ADR-027).
--
-- El guion de cada canción es derivado y vive en la caché. Aquí solo está lo que
-- la persona crea: el aspecto de la banda de cada artista.
--

CREATE TABLE concierto_bandas (
    artista_id    INTEGER PRIMARY KEY REFERENCES artistas (id) ON DELETE CASCADE,
    datos         TEXT    NOT NULL CHECK (json_valid(datos)),
    cambiada_en   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
