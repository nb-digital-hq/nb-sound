-- V14: la inteligencia musical compartida y lo que la usa.
--
-- El tempo pasa a guardarse con su incertidumbre; los mashups tienen un ciclo
-- de vida que sobrevive a un cierre y pueden entrar en la biblioteca como
-- canciones; las sesiones del DJ separan lo que se pidió de su título, guardan
-- su interpretación (la partitura de cada transición) y su playlist queda
-- protegida y llega al teléfono como una actuación continua.

-- El tempo como hipótesis (`inteligencia_musical::tempo`). Las filas de otra
-- versión de tempo se vuelven a estimar en segundo plano sin tocar el resto de
-- sus rasgos.
ALTER TABLE rasgos ADD COLUMN tempo_version INTEGER CHECK (tempo_version IS NULL OR tempo_version > 0);
ALTER TABLE rasgos ADD COLUMN tempo_confianza REAL
    CHECK (tempo_confianza IS NULL OR tempo_confianza BETWEEN 0 AND 1);
ALTER TABLE rasgos ADD COLUMN tempo_alternativo REAL CHECK (tempo_alternativo IS NULL OR tempo_alternativo > 0);
ALTER TABLE rasgos ADD COLUMN tempo_ambiguo INTEGER CHECK (tempo_ambiguo IS NULL OR tempo_ambiguo IN (0, 1));

-- Los mashups, con los estados recuperables. SQLite no cambia un CHECK: la
-- tabla se reconstruye (las claves foráneas están apagadas durante las
-- migraciones) conservando ids, fechas y todo lo que ya había.
CREATE TABLE mashups_v14 (
    id                INTEGER PRIMARY KEY,
    titulo            TEXT    NOT NULL CHECK (titulo <> ''),
    -- El título lo escribió el usuario: un cambio de contenido no lo pisa.
    titulo_propio     INTEGER NOT NULL DEFAULT 0 CHECK (titulo_propio IN (0, 1)),
    peticion          TEXT    NOT NULL CHECK (json_valid(peticion)),
    semilla           INTEGER NOT NULL,
    version           INTEGER NOT NULL CHECK (version > 0),
    -- `interrumpida`: un cierre la cortó; se reanuda sobre la misma fila.
    estado            TEXT    NOT NULL DEFAULT 'pendiente'
                              CHECK (estado IN ('pendiente', 'generando', 'interrumpida', 'lista',
                                                'fallida', 'cancelada')),
    -- Sube con cada ejecución: los avisos de una ejecución anterior se ignoran.
    trabajo           INTEGER NOT NULL DEFAULT 0 CHECK (trabajo >= 0),
    -- La última etapa y fracción conocidas, para enseñarlas al volver a la vista
    -- y tras un cierre.
    etapa             TEXT,
    fraccion          REAL    NOT NULL DEFAULT 0 CHECK (fraccion BETWEEN 0 AND 1),
    plan              TEXT    CHECK (plan IS NULL OR json_valid(plan)),
    archivo           TEXT,
    duracion_seg      REAL    CHECK (duracion_seg IS NULL OR duracion_seg >= 0),
    bytes             INTEGER CHECK (bytes IS NULL OR bytes >= 0),
    metricas          TEXT    CHECK (metricas IS NULL OR json_valid(metricas)),
    -- La letra compuesta (LRC) y de qué fuentes y versiones salió.
    letra             TEXT,
    letra_fuentes     TEXT    CHECK (letra_fuentes IS NULL OR json_valid(letra_fuentes)),
    -- La canción de la biblioteca que lo representa, si el usuario la añadió.
    pista_id          INTEGER REFERENCES pistas (id) ON DELETE SET NULL,
    error             TEXT,
    creado_en         TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    terminado_en      TEXT,
    CHECK ((estado = 'lista') = (archivo IS NOT NULL AND plan IS NOT NULL))
) STRICT;

INSERT INTO mashups_v14 (id, titulo, peticion, semilla, version, estado, plan, archivo,
                         duracion_seg, bytes, metricas, error, creado_en, terminado_en, fraccion)
SELECT id, titulo, peticion, semilla, version, estado, plan, archivo, duracion_seg, bytes,
       metricas, error, creado_en, terminado_en, CASE WHEN estado = 'lista' THEN 1 ELSE 0 END
FROM mashups;

DROP TABLE mashups;
ALTER TABLE mashups_v14 RENAME TO mashups;
CREATE INDEX mashups_por_fecha ON mashups (creado_en);
CREATE UNIQUE INDEX mashups_por_pista ON mashups (pista_id) WHERE pista_id IS NOT NULL;

-- Las sesiones del DJ: el pedido (`peticion`) no se toca nunca; el título y la
-- descripción son lo que el usuario ve y puede cambiar sin regenerar nada.
ALTER TABLE dj_sesiones ADD COLUMN titulo TEXT CHECK (titulo IS NULL OR titulo <> '');
ALTER TABLE dj_sesiones ADD COLUMN titulo_propio INTEGER NOT NULL DEFAULT 0 CHECK (titulo_propio IN (0, 1));
ALTER TABLE dj_sesiones ADD COLUMN descripcion TEXT;
-- Sube con cada cambio de contenido (una pista sustituida o quitada): la
-- actuación renderizada y el teléfono la comparan con la suya.
ALTER TABLE dj_sesiones ADD COLUMN revision INTEGER NOT NULL DEFAULT 1 CHECK (revision > 0);

-- La partitura de la transición que trae cada pista (`dj::partitura`): lo que
-- se decidió y por qué, para reproducirlo igual sin volver a decidir.
ALTER TABLE dj_sesion_pistas ADD COLUMN interpretacion TEXT NOT NULL DEFAULT '{}'
    CHECK (json_valid(interpretacion));

-- Las playlists de una sesión del DJ: su contenido es la actuación y solo el DJ
-- lo cambia. El nombre y la descripción siguen siendo del usuario.
ALTER TABLE playlists ADD COLUMN dj_sesion_id INTEGER REFERENCES dj_sesiones (id) ON DELETE SET NULL;
CREATE UNIQUE INDEX playlists_por_sesion_dj ON playlists (dj_sesion_id) WHERE dj_sesion_id IS NOT NULL;

-- El permiso del DJ para escribir en sus playlists: se abre y se cierra dentro
-- de la misma transacción que las cambia. Sin él, los disparadores rechazan la
-- escritura venga de donde venga.
CREATE TABLE dj_escritura (
    id      INTEGER PRIMARY KEY CHECK (id = 1),
    abierta INTEGER NOT NULL DEFAULT 0 CHECK (abierta IN (0, 1))
) STRICT;
INSERT INTO dj_escritura (id) VALUES (1);

-- Añadir, quitar o reordenar a mano una playlist del DJ. Las cascadas siguen
-- funcionando: al borrar la pista o la playlist su fila ya no existe cuando el
-- hijo se borra, y eso es lo que distingue una cascada de un borrado a mano.
CREATE TRIGGER playlist_dj_sin_altas BEFORE INSERT ON playlist_pistas
WHEN (SELECT dj_sesion_id FROM playlists WHERE id = NEW.playlist_id) IS NOT NULL
 AND (SELECT abierta FROM dj_escritura WHERE id = 1) = 0
BEGIN
    SELECT RAISE(ABORT, 'playlist_dj_protegida');
END;

CREATE TRIGGER playlist_dj_sin_bajas BEFORE DELETE ON playlist_pistas
WHEN (SELECT dj_sesion_id FROM playlists WHERE id = OLD.playlist_id) IS NOT NULL
 AND (SELECT abierta FROM dj_escritura WHERE id = 1) = 0
 AND EXISTS (SELECT 1 FROM pistas WHERE id = OLD.pista_id)
BEGIN
    SELECT RAISE(ABORT, 'playlist_dj_protegida');
END;

CREATE TRIGGER playlist_dj_sin_orden BEFORE UPDATE OF posicion, pista_id ON playlist_pistas
WHEN (SELECT dj_sesion_id FROM playlists WHERE id = OLD.playlist_id) IS NOT NULL
 AND (SELECT abierta FROM dj_escritura WHERE id = 1) = 0
BEGIN
    SELECT RAISE(ABORT, 'playlist_dj_protegida');
END;

-- Una pista de una sesión desaparece por la cascada al borrarla de la
-- biblioteca: se apunta para que el DJ replanifique la sesión. Que la fila de
-- la pista ya no exista es lo que la distingue de quitarla desde el propio DJ.
CREATE TABLE dj_replanificar (
    sesion_id  INTEGER NOT NULL REFERENCES dj_sesiones (id) ON DELETE CASCADE,
    posicion   INTEGER NOT NULL CHECK (posicion >= 0),
    pista_id   INTEGER NOT NULL,
    apuntada_en TEXT   NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (sesion_id, posicion)
) STRICT, WITHOUT ROWID;

CREATE TRIGGER dj_sesion_pista_perdida AFTER DELETE ON dj_sesion_pistas
WHEN NOT EXISTS (SELECT 1 FROM pistas WHERE id = OLD.pista_id)
 AND EXISTS (SELECT 1 FROM dj_sesiones WHERE id = OLD.sesion_id)
BEGIN
    INSERT OR REPLACE INTO dj_replanificar (sesion_id, posicion, pista_id)
    VALUES (OLD.sesion_id, OLD.posicion, OLD.pista_id);
END;

-- La actuación renderizada de una sesión guardada, para el teléfono: un solo
-- audio con sus transiciones y los capítulos de cada canción. Es un derivado:
-- se puede volver a renderizar desde la sesión y su partitura.
CREATE TABLE dj_actuaciones (
    sesion_id     INTEGER PRIMARY KEY REFERENCES dj_sesiones (id) ON DELETE CASCADE,
    -- La revisión de la sesión que está renderizada.
    revision      INTEGER NOT NULL CHECK (revision > 0),
    estado        TEXT    NOT NULL DEFAULT 'pendiente'
                          CHECK (estado IN ('pendiente', 'renderizando', 'lista', 'fallida')),
    -- Relativo a la carpeta de actuaciones.
    archivo       TEXT,
    sha256        TEXT    CHECK (sha256 IS NULL OR length(sha256) = 64),
    bytes         INTEGER CHECK (bytes IS NULL OR bytes >= 0),
    duracion_seg  REAL    CHECK (duracion_seg IS NULL OR duracion_seg >= 0),
    -- JSON: dónde empieza y dónde domina cada canción en el audio.
    capitulos     TEXT    NOT NULL DEFAULT '[]' CHECK (json_valid(capitulos)),
    version       INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    actualizada_en TEXT   NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((estado = 'lista') = (archivo IS NOT NULL AND sha256 IS NOT NULL))
) STRICT;

-- La actuación lista cambia la playlist en el manifiesto: el teléfono la vuelve
-- a descargar.
CREATE TRIGGER dj_actuaciones_sync AFTER UPDATE OF estado, revision, sha256 ON dj_actuaciones
WHEN NEW.estado = 'lista' AND (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE playlists SET sync_version = (SELECT version FROM sincronizacion)
    WHERE dj_sesion_id = NEW.sesion_id;
END;

CREATE TRIGGER dj_actuaciones_sync_alta AFTER INSERT ON dj_actuaciones
WHEN NEW.estado = 'lista' AND (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE playlists SET sync_version = (SELECT version FROM sincronizacion)
    WHERE dj_sesion_id = NEW.sesion_id;
END;

-- Una letra nueva o cambiada cambia la pista en el manifiesto: el teléfono
-- olvida lo que tenía guardado de esa letra (también que no la había) y la
-- vuelve a pedir.
CREATE TRIGGER letras_sync_al_insertar AFTER INSERT ON letras
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER letras_sync_al_cambiar AFTER UPDATE OF planas, sincronizadas ON letras
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;
