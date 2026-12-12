-- V15: inteligencia lírica y Modo seguro (ADR-020).
--
-- Las letras con tiempos por línea o por palabra viven aparte de `letras`: la
-- tabla original guarda lo que dieron los proveedores (LRC y texto plano) y no
-- se toca; esta guarda lo que se preparó en el equipo. Si se borra lo
-- preparado, la letra del proveedor sigue ahí.

CREATE TABLE letras_tiempos (
    pista_id          INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    granularidad      TEXT    NOT NULL CHECK (granularidad IN ('linea', 'palabra')),
    -- JSON compacto: [[inicio_ms, fin_ms, [[texto, inicio_ms, fin_ms, confianza], ...]], ...].
    -- Los tiempos pueden ser null: una palabra que no se pudo situar con
    -- fiabilidad conserva su texto y no recibe un tiempo inventado.
    lineas            TEXT    NOT NULL CHECK (json_valid(lineas)),
    -- De dónde salió el texto y de dónde los tiempos.
    texto_origen      TEXT    NOT NULL CHECK (texto_origen IN ('proveedor', 'transcripcion', 'usuario')),
    tiempos_origen    TEXT    NOT NULL
                              CHECK (tiempos_origen IN ('proveedor', 'alineada', 'refinada', 'transcrita', 'usuario')),
    modelo            TEXT,
    modelo_version    TEXT,
    -- La versión del procedimiento: si cambia, lo preparado sigue valiendo, pero
    -- la consola puede ofrecer regenerarlo.
    analisis_version  INTEGER NOT NULL CHECK (analisis_version > 0),
    confianza         REAL    CHECK (confianza IS NULL OR (confianza >= 0 AND confianza <= 1)),
    -- La persona corrigió algo: ninguna regeneración automática lo pisa.
    corregida         INTEGER NOT NULL DEFAULT 0 CHECK (corregida IN (0, 1)),
    -- La identidad temporal de la grabación: los tiempos se calcularon sobre
    -- esta duración. Cambiar etiquetas, portada o ruta no la cambia; otra
    -- grabación (otra duración) invalida los tiempos.
    duracion_ms       INTEGER NOT NULL CHECK (duracion_ms > 0),
    idioma            TEXT,
    creada_en         TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    actualizada_en    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- La cola de preparación de letras: una fila por pista pedida. Como `stems`,
-- sobrevive al cierre: al volver se retoma lo pendiente y lo que estaba a
-- medias vuelve a empezar (una inferencia no se puede reanudar a mitad).
CREATE TABLE letras_preparacion (
    pista_id       INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    -- `auto` elige según lo que haya; las otras las pide la persona.
    operacion      TEXT    NOT NULL DEFAULT 'auto'
                           CHECK (operacion IN ('auto', 'generar', 'sincronizar', 'refinar', 'regenerar')),
    estado         TEXT    NOT NULL DEFAULT 'pendiente'
                           CHECK (estado IN ('pendiente', 'preparando', 'pausada', 'lista', 'fallida', 'instrumental')),
    -- El modelo con el que se preparó o se preparará.
    modelo         TEXT,
    intentos       INTEGER NOT NULL DEFAULT 0 CHECK (intentos >= 0),
    error          TEXT,
    solicitada_en  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    terminada_en   TEXT
) STRICT;

CREATE INDEX letras_preparacion_por_estado ON letras_preparacion (estado, solicitada_en);

-- Lo preparado viaja al móvil: cambia la pista en el manifiesto.
CREATE TRIGGER letras_tiempos_sync_al_insertar AFTER INSERT ON letras_tiempos
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER letras_tiempos_sync_al_cambiar AFTER UPDATE OF lineas, granularidad ON letras_tiempos
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER letras_tiempos_sync_al_borrar AFTER DELETE ON letras_tiempos
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = OLD.pista_id;
END;

-- Saber que una canción es instrumental también le sirve al móvil.
CREATE TRIGGER letras_instrumental_sync AFTER UPDATE OF estado ON letras_preparacion
WHEN (SELECT pausada FROM sincronizacion) = 0
     AND (OLD.estado = 'instrumental') <> (NEW.estado = 'instrumental')
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;
