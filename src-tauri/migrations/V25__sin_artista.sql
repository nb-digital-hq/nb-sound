--
-- V25: «Desconocido» no es nadie.
--
-- Las canciones sin artista en sus etiquetas van juntas bajo ese nombre, y hay quien se
-- llama así en los servicios de imágenes: les ponía su foto, y su aire en el concierto.
--

UPDATE artistas SET imagen_id = NULL
 WHERE imagen_id IS NOT NULL
   AND clave IN ('desconocido', 'artista_desconocido', 'unknown', 'unknown_artist',
                 'desconhecido', 'artista_desconhecido', 'varios', 'varios_artistas',
                 'various', 'various_artists', 'vários_artistas');

DELETE FROM concierto_rostros
 WHERE clave IN ('desconocido', 'artista_desconocido', 'unknown', 'unknown_artist',
                 'desconhecido', 'artista_desconhecido', 'varios', 'varios_artistas',
                 'various', 'various_artists', 'vários_artistas');
