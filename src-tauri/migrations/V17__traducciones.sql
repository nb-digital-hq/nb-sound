--
-- V17: la traducción de una letra para el modo bilingüe (ADR-020, ADR-023).
--
-- La persona la pega en la vista de letras, una línea por línea de la letra. Vive en
-- la base (y no en el almacenamiento de la ventana) para viajar con las copias y
-- para que NB Sound Mobile la reciba con la letra (`translated_lines`).
--

CREATE TABLE letras_traducciones (
    pista_id       INTEGER PRIMARY KEY REFERENCES pistas (id) ON DELETE CASCADE,
    -- JSON: un arreglo de cadenas, una por línea de la letra.
    lineas         TEXT    NOT NULL CHECK (json_valid(lineas) AND json_type(lineas) = 'array'),
    actualizada_en TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- Una traducción nueva o cambiada sube la versión de la letra de su pista: el teléfono
-- la vuelve a pedir igual que con una letra cambiada.
CREATE TRIGGER letras_traduccion_sync_alta AFTER INSERT ON letras_traducciones
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER letras_traduccion_sync_cambio AFTER UPDATE ON letras_traducciones
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = NEW.pista_id;
END;

CREATE TRIGGER letras_traduccion_sync_baja AFTER DELETE ON letras_traducciones
WHEN (SELECT pausada FROM sincronizacion) = 0
BEGIN
    UPDATE sincronizacion SET version = version + 1;
    UPDATE pistas SET sync_version = (SELECT version FROM sincronizacion) WHERE id = OLD.pista_id;
END;
