--
-- V24: las traducciones de una letra, una por idioma, y lo que está pedido.
--
-- Traducir una biblioteca entera son horas de trabajo del equipo: vive en la base, con
-- las copias, y no en la caché. `letras_traducciones` (V17) no se toca: ya no se escribe.
--

CREATE TABLE traducciones (
    pista_id INTEGER NOT NULL REFERENCES pistas (id) ON DELETE CASCADE,
    destino  TEXT    NOT NULL CHECK (length(destino) BETWEEN 2 AND 3),
    motor    TEXT    NOT NULL,
    -- De las líneas que se tradujeron: si la letra cambia, la traducción ya no vale.
    huella   TEXT    NOT NULL,
    -- JSON: los idiomas de la letra, el que más líneas tiene primero.
    origen   TEXT    NOT NULL CHECK (json_valid(origen)),
    -- JSON: una cadena por línea, y el idioma de cada una (o null).
    lineas   TEXT    NOT NULL CHECK (json_valid(lineas)),
    idiomas  TEXT    NOT NULL CHECK (json_valid(idiomas)),
    -- La letra ya estaba en ese idioma: no hay nada que enseñar.
    vacia    INTEGER NOT NULL DEFAULT 0 CHECK (vacia IN (0, 1)),
    hecha_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (pista_id, destino)
) STRICT;

CREATE INDEX traducciones_por_fecha ON traducciones (hecha_en);

-- El teléfono recibe la traducción con la letra: al cambiar, la vuelve a pedir.
CREATE TRIGGER traducciones_sync_alta AFTER INSERT ON traducciones
WHEN NEW.vacia = 0 AND (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER traducciones_sync_cambio AFTER UPDATE ON traducciones
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER traducciones_sync_baja AFTER DELETE ON traducciones
WHEN OLD.vacia = 0 AND (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = OLD.pista_id;
END;

-- Lo pedido a la traducción y a «¿Quién canta?». Sobrevive al cierre; lo hecho sale
-- de aquí y queda en su tabla.
CREATE TABLE cola_de_letra (
    tarea         TEXT    NOT NULL CHECK (tarea IN ('traduccion', 'voces')),
    pista_id      INTEGER NOT NULL REFERENCES pistas (id) ON DELETE CASCADE,
    -- El idioma pedido; vacío en `voces`.
    destino       TEXT    NOT NULL DEFAULT '',
    -- `espera`: hasta que Letras tenga la letra.
    estado        TEXT    NOT NULL DEFAULT 'pendiente'
                          CHECK (estado IN ('pendiente', 'en_curso', 'espera', 'fallida')),
    -- Lo que se pide para la canción que se mira va antes que los lotes (0).
    prioridad     INTEGER NOT NULL DEFAULT 0 CHECK (prioridad >= 0),
    error         TEXT,
    solicitada_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (tarea, pista_id, destino)
) STRICT;

CREATE INDEX cola_de_letra_turno ON cola_de_letra (tarea, estado, prioridad, solicitada_en);
