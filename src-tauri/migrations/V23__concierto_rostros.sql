-- El aire de cada cantante para su personaje del concierto: unos rasgos de su foto
-- (tonos y formas del vestuario) y el cuerpo que se declara en las fichas públicas.
-- Nunca la foto ni nada con lo que reconocer a nadie. Se puede borrar: se rehace.

CREATE TABLE concierto_rostros (
    -- La misma clave que `artistas.clave`: quien canta puede no estar en la biblioteca.
    clave     TEXT    PRIMARY KEY CHECK (clave <> ''),
    -- La imagen de la biblioteca que había al mirarla: si cambia, se vuelve a mirar.
    imagen_id INTEGER,
    datos     TEXT    NOT NULL CHECK (json_valid(datos)),
    version   INTEGER NOT NULL CHECK (version > 0),
    mirado_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
