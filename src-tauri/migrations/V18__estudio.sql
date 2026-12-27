--
-- V18: NB Studio (ADR-025).
--
-- Una versión es una receta (JSON) sobre una canción: el original no se toca y la
-- versión se puede volver a abrir y rehacer. Su audio vive en los datos de NB
-- Sound y su pista, en la biblioteca como cualquier otra.
--

CREATE TABLE versiones (
    id            INTEGER PRIMARY KEY,
    -- La canción de la que sale. Borrarla no borra la versión ya creada.
    origen_id     INTEGER REFERENCES pistas (id) ON DELETE SET NULL,
    -- La pista de la versión; borrarla de la biblioteca borra la versión.
    pista_id      INTEGER UNIQUE REFERENCES pistas (id) ON DELETE CASCADE,
    nombre        TEXT    NOT NULL CHECK (nombre <> ''),
    -- El estilo de un toque del que salió, si salió de uno.
    estilo        TEXT,
    receta        TEXT    NOT NULL CHECK (json_valid(receta)),
    estado        TEXT    NOT NULL DEFAULT 'pendiente'
                          CHECK (estado IN ('pendiente', 'creando', 'lista', 'fallida')),
    error         TEXT,
    creada_en     TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (estado <> 'lista' OR pista_id IS NOT NULL)
) STRICT;

CREATE INDEX versiones_por_origen ON versiones (origen_id);
CREATE INDEX versiones_por_estado ON versiones (estado, id);

-- Lo que la persona guarda con nombre: sonidos para escuchar y recetas propias.
CREATE TABLE estudio_guardados (
    id            INTEGER PRIMARY KEY,
    tipo          TEXT    NOT NULL CHECK (tipo IN ('sonido', 'receta')),
    nombre        TEXT    NOT NULL CHECK (nombre <> ''),
    datos         TEXT    NOT NULL CHECK (json_valid(datos)),
    creado_en     TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (tipo, nombre)
) STRICT;

-- El sonido que se pone solo al usar una salida o al sonar un género.
CREATE TABLE estudio_reglas (
    clase         TEXT    NOT NULL CHECK (clase IN ('salida', 'genero')),
    clave         TEXT    NOT NULL CHECK (clave <> ''),
    datos         TEXT    NOT NULL CHECK (json_valid(datos)),
    PRIMARY KEY (clase, clave)
) STRICT, WITHOUT ROWID;
