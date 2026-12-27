//! El servicio entero sobre la salida fuera de línea: pistas de verdad (WAV) en una
//! base de verdad, renderizando hasta que la cola se acaba.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::audio::pruebas::{motor, renderizar, ruido, wav, Offline};

#[derive(Default, Clone)]
struct Apuntes {
    instantaneas: Arc<Mutex<Vec<Instantanea>>>,
    avisos: Arc<Mutex<Vec<AvisoReproductor>>>,
}

impl Oyente for Apuntes {
    fn instantanea(&self, i: &Instantanea) {
        self.instantaneas.lock().unwrap().push(i.clone());
    }
    fn aviso(&self, a: &AvisoReproductor) {
        self.avisos.lock().unwrap().push(a.clone());
    }
}

struct Escenario {
    dir: PathBuf,
    db: BaseDeDatos,
}

impl Drop for Escenario {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn escenario(nombre: &str, pistas: &[(i64, usize)]) -> Escenario {
    let dir = std::env::temp_dir().join(format!("ns-reproductor-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = BaseDeDatos::en_memoria().unwrap();
    let conn = db.conexion().unwrap();
    conn.execute(
        "INSERT INTO artistas (id, nombre, clave) VALUES (1, 'a', 'a')",
        [],
    )
    .unwrap();
    for (id, frames) in pistas {
        let ruta = dir.join(format!("{id}.wav"));
        let _ = wav(&ruta, 44_100, *frames, ruido(*id as u32));
        conn.execute(
            "INSERT INTO pistas (id, artista_id, titulo, artista_nombre, ruta, duracion_seg)
             VALUES (?1, 1, ?2, 'a', ?3, ?4)",
            rusqlite::params![
                id,
                format!("pista {id}"),
                ruta.to_string_lossy(),
                *frames as f64 / 44_100.0
            ],
        )
        .unwrap();
    }
    drop(conn);
    Escenario { dir, db }
}

fn servicio(e: &Escenario, apuntes: &Apuntes) -> Servicio<Offline> {
    Servicio::nuevo(
        motor(44_100),
        Cola::default(),
        e.db.clone(),
        e.dir.join("stems"),
        Box::new(apuntes.clone()),
    )
    .unwrap()
}

/// Renderiza y atiende al motor hasta que se cumple `hasta` o pasan 60 s.
fn correr(s: &mut Servicio<Offline>, hasta: impl Fn(&Servicio<Offline>) -> bool) {
    let limite = Instant::now() + Duration::from_secs(60);
    while !hasta(s) && Instant::now() < limite {
        let _ = renderizar(s.motor(), 2_048);
        std::thread::sleep(Duration::from_millis(1));
        s.atender_motor();
    }
}

fn cuenta(db: &BaseDeDatos, sql: &str) -> i64 {
    db.conexion()
        .unwrap()
        .query_row(sql, [], |f| f.get(0))
        .unwrap()
}

#[test]
fn una_cola_suena_entera_y_cada_pista_queda_en_el_historial() {
    let e = escenario("entera", &[(1, 20_000), (2, 15_000), (3, 10_000)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2, 3],
        desde: 0,
    });
    assert_eq!(s.instantanea().estado, "reproduciendo");
    // El renderizado fuera de línea adelanta segundos de audio en milisegundos.
    // Esperar cada transición evita terminar otra pista antes de que el vigía
    // (asíncrono, cada 15 ms) entregue la anterior al servicio y a su oyente.
    for id in [2, 3] {
        let ficha = s.prevista.as_ref().expect("siguiente preparada").ficha;
        let limite = Instant::now() + Duration::from_secs(5);
        while s.motor().posicion().ficha != ficha && Instant::now() < limite {
            let _ = renderizar(s.motor(), 2_048);
        }
        assert_eq!(s.motor().posicion().ficha, ficha, "empieza {id}");
        while s.instantanea().pista_id != Some(id) && Instant::now() < limite {
            s.atender_motor();
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(s.instantanea().pista_id, Some(id), "se publica {id}");
    }
    correr(&mut s, |s| s.instantanea().estado == "finalizada");
    let i = s.instantanea();
    assert_eq!(i.estado, "finalizada");
    assert_eq!(i.pista_id, Some(3), "la última sigue marcada");
    assert_eq!(i.indice_cola, Some(2));
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE completada = 1"),
        3
    );
    assert_eq!(cuenta(&e.db, "SELECT sum(reproducciones) FROM pistas"), 3);
    // La interfaz vio pasar las tres.
    let vistas: Vec<Option<i64>> = apuntes
        .instantaneas
        .lock()
        .unwrap()
        .iter()
        .map(|i| i.pista_id)
        .collect();
    for id in [1, 2, 3] {
        assert!(vistas.contains(&Some(id)), "{id}");
    }
}

#[test]
fn la_sesion_se_restaura_al_volver_a_abrir() {
    let e = escenario("sesion", &[(1, 44_100 * 3), (2, 10_000), (3, 10_000)]);
    let apuntes = Apuntes::default();
    {
        let mut s = servicio(&e, &apuntes);
        s.atender(Orden::ReproducirPistas {
            ids: vec![1, 2, 3],
            desde: 0,
        });
        s.atender(Orden::Volumen(0.4));
        s.atender(Orden::Repeticion(Repeticion::Todo));
        correr(&mut s, |s| s.instantanea().posicion_seg > 0.5);
        s.guardar_al_cerrar();
    }
    let mut s = servicio(&e, &apuntes);
    // Abrir y volver a cerrar sin tocar nada no pierde el segundo.
    s.guardar_al_cerrar();
    drop(s);
    let s = servicio(&e, &apuntes);
    let i = s.instantanea();
    assert!(
        i.posicion_seg > 0.4,
        "la barra enseña el segundo: {}",
        i.posicion_seg
    );
    assert_eq!(i.cola, [1, 2, 3]);
    assert_eq!(i.estado, "detenido", "restaurar no empieza a sonar");
    assert_eq!(i.volumen, 0.4);
    assert_eq!(i.repeticion, "todo");
    let segundo: f64 =
        e.db.conexion()
            .unwrap()
            .query_row("SELECT posicion_seg FROM estado_reproductor", [], |f| {
                f.get(0)
            })
            .unwrap();
    assert!(segundo > 0.4, "{segundo}");
}

#[test]
fn tocar_un_ajuste_recien_abierta_no_empieza_a_sonar_ni_pierde_el_segundo() {
    let e = escenario("ajuste-abierta", &[(1, 44_100 * 3), (2, 44_100)]);
    let apuntes = Apuntes::default();
    {
        let mut s = servicio(&e, &apuntes);
        s.atender(Orden::ReproducirPistas {
            ids: vec![1, 2],
            desde: 0,
        });
        s.atender(Orden::Repeticion(Repeticion::Todo));
        correr(&mut s, |s| s.instantanea().posicion_seg > 0.5);
        s.guardar_al_cerrar();
    }
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::Normalizar(false));
    s.atender(Orden::Volumen(0.3));
    s.atender(Orden::Ecualizador(AjustesEcualizador::default()));
    // Medio segundo de reloj: de sobra para que el motor decodifique y suene.
    let limite = Instant::now() + Duration::from_millis(500);
    while Instant::now() < limite {
        assert!(renderizar(s.motor(), 2_048).iter().all(|v| *v == 0.0));
        std::thread::sleep(Duration::from_millis(5));
        s.atender_motor();
    }
    let i = s.instantanea();
    assert_eq!(i.estado, "detenido");
    assert!(i.posicion_seg > 0.4, "{}", i.posicion_seg);
    // Al darle a reproducir, sigue donde iba y encadena con la siguiente.
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    assert!(s.instantanea().posicion_seg > 0.4);
    correr(&mut s, |s| s.instantanea().pista_id == Some(2));
    assert_eq!(s.instantanea().pista_id, Some(2));
}

#[test]
fn una_pista_cuyo_archivo_falta_se_avisa_y_se_salta() {
    let e = escenario("falta", &[(1, 10_000), (2, 10_000)]);
    std::fs::remove_file(e.dir.join("1.wav")).unwrap();
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().estado == "finalizada");
    let avisos = apuntes.avisos.lock().unwrap();
    assert!(avisos
        .iter()
        .any(|a| a.codigo == "FILE_NOT_FOUND" && a.pista_id == Some(1)));
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE pista_id = 2"),
        1
    );
}

#[test]
fn una_pista_que_ya_no_esta_en_la_base_se_avisa_sin_romper_nada() {
    let e = escenario("sin-fila", &[(1, 10_000)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPista(99));
    assert!(apuntes
        .avisos
        .lock()
        .unwrap()
        .iter()
        .any(|a| a.pista_id == Some(99)));
    s.atender(Orden::ReproducirPista(1));
    assert_eq!(s.instantanea().estado, "reproduciendo");
}

#[test]
fn buscar_fuera_de_rango_se_acota_a_la_duracion() {
    let e = escenario("buscar", &[(1, 44_100 * 2)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPista(1));
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    s.atender(Orden::Buscar(-5.0));
    correr(&mut s, |s| s.instantanea().posicion_seg < 0.5);
    assert!(s.instantanea().posicion_seg < 0.5);
}

#[test]
fn llevar_la_barra_en_pausa_mueve_la_posicion_sin_reanudar() {
    let e = escenario("buscar-pausa", &[(1, 44_100 * 4)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPista(1));
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    s.atender(Orden::PausarReanudar);
    s.atender(Orden::Buscar(2.5));
    let i = s.instantanea();
    assert_eq!(i.estado, "pausado");
    assert!((i.posicion_seg - 2.5).abs() < 0.05, "{}", i.posicion_seg);
}

#[test]
fn llevar_la_barra_al_final_pasa_a_la_siguiente_sin_quedarse_colgada() {
    // Al soltar la barra en el extremo, la búsqueda caía justo en el final del
    // archivo, el decodificador la rechazaba y la pista se daba por ilegible: la
    // barra se quedaba en "0:00" sonando nada y sin pasar a la siguiente.
    let e = escenario("buscar-final", &[(1, 44_100 * 2), (2, 44_100 * 2)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    s.atender(Orden::Buscar(1_000.0));
    correr(&mut s, |s| s.instantanea().pista_id == Some(2));
    let i = s.instantanea();
    assert_eq!(i.pista_id, Some(2));
    assert!(i.duracion_seg > 0.0);
    assert!(
        apuntes.avisos.lock().unwrap().is_empty(),
        "no era un archivo dañado"
    );
}

#[test]
fn el_ecualizador_elegido_se_guarda_en_las_preferencias() {
    let e = escenario("eq", &[(1, 1_000)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::Ecualizador(AjustesEcualizador {
        activo: true,
        preseleccion: Some(13),
        bandas: crate::audio::ecualizador::PRESELECCIONES[13].bandas_db,
        preamp: 5.0,
    }));
    let conn = e.db.conexion().unwrap();
    let leido = persistencia::leer_ecualizador(&conn).unwrap();
    assert!(leido.activo);
    assert_eq!(leido.preseleccion, Some(13));
}

#[test]
fn el_ecualizador_y_la_mejora_de_estudio_nunca_suenan_a_la_vez() {
    use crate::estudio::control::{self, Sonido};
    let e = escenario("eq-estudio", &[(1, 1_000)]);
    let encendida = || Sonido {
        encendido: true,
        ..Sonido::default()
    };
    let con = |activo| {
        Orden::Ecualizador(AjustesEcualizador {
            activo,
            ..AjustesEcualizador::default()
        })
    };
    let leido = || persistencia::leer_ecualizador(&e.db.conexion().unwrap()).unwrap();
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    let mando = s.motor.estudio();

    s.atender(con(true));
    assert_eq!(
        control::poner(&e.db, &mando, encendida()),
        Err(NsError::InvalidInput)
    );
    s.atender(con(false));
    control::poner(&e.db, &mando, encendida()).unwrap();
    s.atender(con(true));
    assert!(!leido().activo && !mando.hay_sencillo());

    // Quien los tenía los dos encendidos se queda con Estudio y sus bandas.
    let bandas = crate::audio::ecualizador::PRESELECCIONES[9].bandas_db;
    persistencia::guardar_ecualizador(
        &e.db,
        &AjustesEcualizador {
            activo: true,
            preseleccion: Some(9),
            bandas,
            preamp: 7.0,
        },
    )
    .unwrap();
    s.restaurar().unwrap();
    let a = leido();
    assert!(!a.activo && !mando.hay_sencillo());
    assert_eq!((a.preseleccion, a.bandas), (Some(9), bandas));
}

#[test]
fn las_preferencias_guardadas_se_leen_tal_cual() {
    let e = escenario("eq-guardado", &[]);
    e.db.conexion()
        .unwrap()
        .execute_batch(
            "INSERT INTO preferencias (clave, valor) VALUES
                 ('ecualizador_activo', 'true'), ('ecualizador_preajuste', '\"11\"'),
                 ('ecualizador_bandas', '[-1.6,4.8,7.2,8,5.6,0,-2.4,-2.4,-1.6,-1.6]'),
                 ('ecualizador_preamplificacion', '6');",
        )
        .unwrap();
    let a = persistencia::leer_ecualizador(&e.db.conexion().unwrap()).unwrap();
    assert_eq!(a.preseleccion, Some(11));
    assert_eq!(a.bandas[1], 4.8);
    assert_eq!(a.preamp, 6.0);
}

#[test]
fn recargar_trae_la_sesion_que_dejo_el_importador_si_no_suena_nada() {
    let e = escenario("recargar", &[(1, 1_000), (2, 1_000)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    assert!(s.instantanea().cola.is_empty());
    e.db.conexion()
        .unwrap()
        .execute_batch(
            "INSERT INTO cola (posicion, pista_id) VALUES (0, 2), (1, 1);
             UPDATE estado_reproductor SET volumen = 0.25;",
        )
        .unwrap();
    s.atender(Orden::Recargar);
    assert_eq!(s.instantanea().cola, [2, 1]);
    assert_eq!(s.instantanea().volumen, 0.25);
}

#[test]
fn una_cola_de_pistas_muy_cortas_suena_entera_sin_saltarse_ninguna() {
    let pistas: Vec<(i64, usize)> = (1..=6).map(|id| (id, 900)).collect();
    let e = escenario("cortas", &pistas);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: (1..=6).collect(),
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().estado == "finalizada");
    assert_eq!(s.instantanea().pista_id, Some(6));
    assert_eq!(cuenta(&e.db, "SELECT count(*) FROM historial"), 6);
    assert_eq!(
        cuenta(&e.db, "SELECT count(DISTINCT pista_id) FROM historial"),
        6
    );
}

// --- El DJ Privado -----------------------------------------------------------

/// Una sesión del DJ con estas pistas, en este orden, con transiciones neutras.
fn sesion_dj(db: &BaseDeDatos, pistas: &[i64], estado: &str) -> i64 {
    let id = crate::dj::sesiones::crear(db, "de prueba", "{}", 30, "dj_v1", Some(1)).unwrap();
    let conn = db.conexion().unwrap();
    for (k, p) in pistas.iter().enumerate() {
        conn.execute(
            "INSERT INTO dj_sesion_pistas (sesion_id, posicion, pista_id) VALUES (?1, ?2, ?3)",
            rusqlite::params![id, k as i64, p],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE dj_sesiones SET estado = ?1 WHERE id = ?2",
        rusqlite::params![estado, id],
    )
    .unwrap();
    id
}

fn dj(s: &mut Servicio<Offline>, sesion: i64) {
    s.atender(Orden::Dj(OrdenDj::Reproducir {
        sesion,
        posicion: 0,
        desde_seg: 0.0,
        pausado: false,
    }));
}

#[test]
fn una_sesion_del_dj_suena_entera_mezclando_cada_pista_con_la_siguiente() {
    let doce = 44_100 * 12;
    let e = escenario("dj-entera", &[(1, doce), (2, doce), (3, doce)]);
    let sesion = sesion_dj(&e.db, &[1, 2, 3], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    dj(&mut s, sesion);
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "reproduciendo"));
    assert_eq!(
        i.dj.as_ref().map(|d| (d.sesion_id, d.total)),
        Some((sesion, 3))
    );
    correr(&mut s, |s| s.instantanea().dj.is_none());
    assert!(s.instantanea().dj.is_none(), "la sesión no terminó");
    let vistas = apuntes.instantaneas.lock().unwrap().clone();
    // Cada pista sonó, en orden, y hubo mezcla entre ellas.
    let mut orden: Vec<i64> = vistas
        .iter()
        .filter(|i| i.dj.is_some())
        .filter_map(|i| i.pista_id)
        .collect();
    orden.dedup();
    assert_eq!(orden, [1, 2, 3]);
    assert!(vistas
        .iter()
        .any(|i| i.dj.as_ref().is_some_and(|d| d.mezcla.is_some())));
    assert_eq!(
        cuenta(
            &e.db,
            "SELECT count(*) FROM dj_eventos WHERE tipo = 'reproducida'"
        ),
        3
    );
    assert_eq!(
        crate::dj::sesiones::una(&e.db, sesion)
            .unwrap()
            .unwrap()
            .estado,
        "finalizada"
    );
    // Lo que suena en una sesión no toca la cola, pero sí se escuchó: las tres van
    // al historial, que es de donde salen Tu música y los tops.
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE completada = 1"),
        3
    );
}

#[test]
fn con_una_sesion_sonando_la_cola_espera_en_pausa_y_vuelve_al_salir() {
    let e = escenario(
        "dj-cola",
        &[(1, 44_100 * 6), (2, 44_100 * 6), (3, 44_100 * 6)],
    );
    let sesion = sesion_dj(&e.db, &[3, 2], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 1.0);
    dj(&mut s, sesion);
    assert_eq!(s.instantanea().pista_id, Some(3));
    s.atender(Orden::Dj(OrdenDj::Salir));
    let i = s.instantanea();
    assert!(i.dj.is_none());
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "pausado"));
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "reproduciendo"));
    assert!(
        i.posicion_seg > 1.0,
        "siguió donde estaba: {}",
        i.posicion_seg
    );
}

#[test]
fn la_cola_recien_abierta_vuelve_de_una_sesion_con_su_duracion_y_su_segundo() {
    let e = escenario(
        "dj-cola-abierta",
        &[(1, 44_100 * 6), (2, 44_100 * 6), (3, 44_100 * 6)],
    );
    let sesion = sesion_dj(&e.db, &[3, 2], "lista");
    let apuntes = Apuntes::default();
    {
        let mut s = servicio(&e, &apuntes);
        s.atender(Orden::ReproducirPistas {
            ids: vec![1, 2],
            desde: 0,
        });
        correr(&mut s, |s| s.instantanea().posicion_seg > 1.0);
        s.guardar_al_cerrar();
    }
    // Recién abierta la cola está detenida: al volver de la sesión la barra debe
    // seguir enseñando la canción con su duración y el segundo guardado, no 0:00.
    let mut s = servicio(&e, &apuntes);
    let antes = s.instantanea();
    assert_eq!(antes.estado, "detenido");
    dj(&mut s, sesion);
    s.atender(Orden::Dj(OrdenDj::Salir));
    let i = s.instantanea();
    assert!(i.dj.is_none());
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "detenido"));
    assert!((i.duracion_seg - 6.0).abs() < 0.1, "{}", i.duracion_seg);
    assert!(
        (i.posicion_seg - antes.posicion_seg).abs() < 0.01,
        "{} vs {}",
        i.posicion_seg,
        antes.posicion_seg
    );
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    assert!(
        s.instantanea().posicion_seg >= antes.posicion_seg - 0.01,
        "sigue donde se quedó: {} vs {}",
        s.instantanea().posicion_seg,
        antes.posicion_seg
    );
}

#[test]
fn pedir_otra_musica_deja_la_sesion() {
    let e = escenario("dj-otra", &[(1, 44_100 * 6), (2, 44_100 * 6)]);
    let sesion = sesion_dj(&e.db, &[1, 2], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    dj(&mut s, sesion);
    s.atender(Orden::ReproducirPista(2));
    let i = s.instantanea();
    assert!(i.dj.is_none());
    assert_eq!((i.pista_id, i.cola.as_slice()), (Some(2), [2].as_slice()));
}

#[test]
fn saltar_en_una_sesion_la_apunta_y_mezcla_ya() {
    let e = escenario("dj-saltar", &[(1, 44_100 * 20), (2, 44_100 * 20)]);
    let sesion = sesion_dj(&e.db, &[1, 2], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    dj(&mut s, sesion);
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.5);
    s.atender(Orden::Siguiente);
    assert!(s.instantanea().dj.unwrap().mezcla.is_some());
    assert_eq!(
        cuenta(
            &e.db,
            "SELECT count(*) FROM dj_eventos WHERE tipo = 'saltada'"
        ),
        1
    );
    correr(&mut s, |s| s.instantanea().pista_id == Some(2));
    assert_eq!(s.instantanea().pista_id, Some(2));
}

#[test]
fn la_sesion_que_sonaba_vuelve_en_pausa_al_abrir_y_una_descartada_no() {
    let e = escenario("dj-volver", &[(1, 44_100 * 20), (2, 44_100 * 20)]);
    let sesion = sesion_dj(&e.db, &[1, 2], "lista");
    let apuntes = Apuntes::default();
    {
        let mut s = servicio(&e, &apuntes);
        dj(&mut s, sesion);
        correr(&mut s, |s| s.instantanea().posicion_seg > 1.0);
        s.guardar_al_cerrar();
    }
    let s = servicio(&e, &apuntes);
    let i = s.instantanea();
    assert_eq!(i.dj.as_ref().map(|d| d.sesion_id), Some(sesion));
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "pausado"));
    drop(s);
    crate::dj::sesiones::cambiar_estado(&e.db, sesion, "descartada", true).unwrap();
    let s = servicio(&e, &apuntes);
    assert!(s.instantanea().dj.is_none());
    assert!(crate::dj::sesiones::en_curso(&e.db).unwrap().is_none());
}

#[test]
fn cada_pista_del_dj_anuncia_su_punto_de_entrada_y_el_de_salida_del_plan() {
    use crate::dj::mezcla::{self, Lado, Perfil};
    use crate::dj::transiciones::Transicion;

    let doce = 44_100 * 12;
    let e = escenario("dj-puntos", &[(1, doce), (2, doce), (3, doce)]);
    let sesion = sesion_dj(&e.db, &[1, 2, 3], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    dj(&mut s, sesion);

    // La primera pista entra en 0 y su salida es la del plan hacia la segunda;
    // la sesión de prueba tiene tres pistas de 12 s sin BPM y transiciones vacías,
    // así que al acabar la primera va por un tercio ("warmup").
    let lado = Lado {
        duracion_seg: 12.0,
        bpm: None,
    };
    let vacia = Transicion::desde_json(&serde_json::json!({}));
    let plan_1_a_2 = mezcla::preparar(&vacia, Perfil::Bajo, "warmup", lado, lado, false);
    let d1 = s.instantanea().dj.expect("en DJ");
    assert_eq!(d1.posicion, 0);
    assert_eq!(d1.entrada_seg, 0.0);
    assert_eq!(d1.salida_seg, Some(plan_1_a_2.salida_a_seg));

    // Al terminar la primera mezcla, la segunda pista anuncia la entrada del plan
    // que la trajo y la salida del plan hacia la tercera (dos tercios: "groove").
    let plan_2_a_3 = mezcla::preparar(&vacia, Perfil::Bajo, "groove", lado, lado, false);
    correr(&mut s, |s| s.instantanea().pista_id == Some(2));
    let d2 = s.instantanea().dj.expect("en DJ");
    assert_eq!(d2.posicion, 1);
    assert_eq!(d2.entrada_seg, plan_1_a_2.entrada_b_seg);
    assert_eq!(d2.salida_seg, Some(plan_2_a_3.salida_a_seg));

    // La última pista entra donde dijo el plan y no tiene punto de salida.
    correr(&mut s, |s| s.instantanea().pista_id == Some(3));
    let d3 = s.instantanea().dj.expect("en DJ");
    assert_eq!(d3.posicion, 2);
    assert_eq!(d3.entrada_seg, plan_2_a_3.entrada_b_seg);
    assert_eq!(d3.salida_seg, None);
}

// --- A ciegas ------------------------------------------------------------------

#[test]
fn un_fragmento_suena_sin_decir_que_es_y_la_cola_vuelve_en_pausa() {
    let seis = 44_100 * 6;
    let e = escenario("fragmento", &[(1, seis), (2, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 1.0);
    s.atender(Orden::Fragmento {
        pista_id: 2,
        desde_seg: 1.0,
        segundos: 1.5,
    });
    let i = s.instantanea();
    assert!(i.ciego);
    assert_eq!((i.pista_id, i.duracion_seg), (None, 1.5));
    correr(&mut s, |s| !s.instantanea().ciego);
    // Nada de lo que vio la interfaz durante el fragmento decía la pista 2.
    assert!(apuntes
        .instantaneas
        .lock()
        .unwrap()
        .iter()
        .all(|i| i.pista_id != Some(2)));
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "pausado"));
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.0);
    assert!(s.instantanea().posicion_seg > 1.0, "siguió donde estaba");
    // Lo que suena a ciegas no cuenta como escuchado.
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE pista_id = 2"),
        0
    );
}

#[test]
fn pedir_otra_musica_o_pausar_acaba_el_fragmento() {
    let seis = 44_100 * 6;
    let e = escenario("fragmento-otra", &[(1, seis), (2, seis), (3, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::Fragmento {
        pista_id: 2,
        desde_seg: 0.0,
        segundos: 4.0,
    });
    s.atender(Orden::Siguiente);
    assert!(s.instantanea().ciego, "saltar no hace nada a ciegas");
    s.atender(Orden::ReproducirPista(3));
    let i = s.instantanea();
    assert!(!i.ciego);
    assert_eq!(i.pista_id, Some(3));
    s.atender(Orden::Fragmento {
        pista_id: 2,
        desde_seg: 0.0,
        segundos: 4.0,
    });
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| !s.instantanea().ciego);
    let i = s.instantanea();
    assert!(!i.ciego);
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(3), "pausado"));
}

#[test]
fn pasar_de_cancion_tras_escucharla_lo_bastante_la_apunta_y_antes_no() {
    // Dos segundos: el umbral es la mitad, uno.
    let e = escenario("parcial", &[(1, 88_200), (2, 88_200), (3, 88_200)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2, 3],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 1.3);
    s.atender(Orden::Siguiente);
    assert_eq!(
        cuenta(
            &e.db,
            "SELECT count(*) FROM historial WHERE pista_id = 1 AND completada = 0"
        ),
        1,
        "la primera sonó más de la mitad"
    );
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.2);
    s.atender(Orden::Siguiente);
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE pista_id = 2"),
        0,
        "la segunda apenas sonó"
    );
    assert_eq!(
        cuenta(&e.db, "SELECT reproducciones FROM pistas WHERE id = 1"),
        1
    );
}

#[test]
fn salir_de_una_sesion_recien_empezada_no_adelanta_la_cola() {
    // Regresión: salir del DJ dejaba en el motor el aviso de que
    // había empezado su primera pista, y la cola del usuario lo tomaba como el
    // final de su canción y pasaba a la siguiente.
    let e = escenario(
        "dj-salir-mezcla",
        &[
            (1, 44_100 * 20),
            (2, 44_100 * 20),
            (3, 44_100 * 20),
            (4, 44_100 * 20),
        ],
    );
    let sesion = sesion_dj(&e.db, &[3, 4], "lista");
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.5);
    s.atender(Orden::PausarReanudar);
    // La sesión empieza a sonar en el motor, pero el servicio aún no ha atendido el
    // aviso de que empezó cuando llega la orden de salir (descartarla nada más
    // pedirla, en las pruebas finales).
    dj(&mut s, sesion);
    for _ in 0..4 {
        let _ = renderizar(s.motor(), 2_048);
    }
    s.atender(Orden::Dj(OrdenDj::Salir));
    for _ in 0..50 {
        let _ = renderizar(s.motor(), 2_048);
        s.atender_motor();
    }
    let i = s.instantanea();
    assert_eq!(
        (i.pista_id, i.indice_cola, i.estado.as_str()),
        (Some(1), Some(0), "pausado")
    );
}

#[test]
fn lo_importado_tras_elegir_la_carpeta_suena_sin_reiniciar() {
    // Regresión: en una instalación nueva, lo importado no sonaba hasta
    // reiniciar (darle a reproducir volvía a pausa). El reproductor leía la carpeta
    // de la música al arrancar, cuando aún no había ninguna.
    let e = escenario("carpeta-nueva", &[(1, 44_100 * 4)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    // Ya en marcha, se elige la carpeta y la pista queda guardada relativa a ella.
    let conn = e.db.conexion().unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO preferencias (clave, valor) VALUES ('carpeta_musica', ?1)",
        [serde_json::to_string(&e.dir.to_string_lossy()).unwrap()],
    )
    .unwrap();
    conn.execute("UPDATE pistas SET ruta = '1.wav' WHERE id = 1", [])
        .unwrap();
    drop(conn);
    s.atender(Orden::ReproducirPista(1));
    correr(&mut s, |s| s.instantanea().posicion_seg > 0.2);
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "reproduciendo"));
}

#[test]
fn un_mashup_suena_entero_se_pausa_y_recorre_y_la_cola_vuelve_en_pausa() {
    let seis = 44_100 * 6;
    let e = escenario("mashup", &[(1, seis), (2, seis * 2)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    correr(&mut s, |s| s.instantanea().posicion_seg > 1.0);
    // El archivo de la pista 2 hace de mashup renderizado.
    let ruta = e.dir.join("2.wav");
    s.atender(Orden::Mashup {
        mashup_id: 7,
        ruta,
        duracion_seg: 12.0,
        desde_seg: 0.0,
    });
    let i = s.instantanea();
    assert_eq!(
        (i.mashup_id, i.pista_id, i.duracion_seg),
        (Some(7), None, 12.0)
    );
    // Saltar no hace nada; pausar y recorrer, sí.
    s.atender(Orden::Siguiente);
    assert_eq!(s.instantanea().mashup_id, Some(7));
    s.atender(Orden::PausarReanudar);
    assert_eq!(s.instantanea().estado, "pausado");
    s.atender(Orden::Buscar(10.5));
    s.atender(Orden::PausarReanudar);
    correr(&mut s, |s| s.instantanea().mashup_id.is_none());
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "pausado"));
    // Un mashup no es una pista de la biblioteca: no va al historial.
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE pista_id = 2"),
        0
    );
}

#[test]
fn pedir_otra_musica_o_borrar_el_mashup_lo_deja_de_tocar() {
    let seis = 44_100 * 6;
    let e = escenario("mashup-otra", &[(1, seis), (2, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    let ruta = e.dir.join("2.wav");
    s.atender(Orden::Mashup {
        mashup_id: 1,
        ruta: ruta.clone(),
        duracion_seg: 6.0,
        desde_seg: 0.0,
    });
    s.atender(Orden::ReproducirPista(1));
    let i = s.instantanea();
    assert_eq!((i.mashup_id, i.pista_id), (None, Some(1)));
    s.atender(Orden::Mashup {
        mashup_id: 1,
        ruta,
        duracion_seg: 6.0,
        desde_seg: 0.0,
    });
    s.atender(Orden::DetenerMashup);
    assert_eq!(s.instantanea().mashup_id, None);
}

// --- Modo seguro y karaoke (ADR-020) ---

/// Una letra con tiempos por palabra: `limpia` no tiene nada que tapar.
fn con_letra(db: &BaseDeDatos, pista: i64, limpia: bool) {
    use crate::inteligencia_lirica::almacen::{guardar, Nueva};
    use crate::inteligencia_lirica::modelo::{
        LineaTemporizada, OrigenTexto, OrigenTiempos, PalabraTemporizada,
    };
    let palabra = |t: &str, ms: u32| PalabraTemporizada {
        texto: t.into(),
        inicio_ms: Some(ms),
        fin_ms: Some(ms + 100),
        confianza: Some(0.9),
    };
    let segunda = if limpia { "hola" } else { "mierda" };
    let n = Nueva {
        lineas: vec![LineaTemporizada {
            inicio_ms: Some(0),
            fin_ms: Some(300),
            palabras: vec![palabra("que", 0), palabra(segunda, 150)],
        }],
        texto_origen: OrigenTexto::Usuario,
        tiempos_origen: OrigenTiempos::Alineada,
        modelo: None,
        confianza: None,
        idioma: Some("es".into()),
    };
    assert!(guardar(db, pista, n, true).unwrap());
}

#[derive(Default, Clone)]
struct Pedidos(Arc<Mutex<Vec<Peticion>>>);

impl Preparador for Pedidos {
    fn pedir(&self, p: Peticion) {
        self.0.lock().unwrap().push(p);
    }
}

fn ajustes_seguro(s: &mut Servicio<Offline>, sin: crate::modo_seguro::ajustes::SinPreparar) {
    s.atender(Orden::AjustesModoSeguro(
        crate::modo_seguro::ajustes::AjustesModoSeguro {
            sin_preparar: sin,
            ..Default::default()
        },
    ));
}

#[test]
fn con_el_modo_seguro_una_cancion_sin_preparar_se_omite_y_suena_la_filtrable() {
    let e = escenario("seguro-omite", &[(1, 30_000), (2, 30_000)]);
    con_letra(&e.db, 2, false);
    let mut s = servicio(&e, &Apuntes::default());
    s.atender(Orden::FijarModoSeguro(EstadoModo::Persistente));
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    let i = s.instantanea();
    assert_eq!(
        i.pista_id,
        Some(2),
        "la 1 no tiene letra: no suena sin filtrar"
    );
    assert_eq!(i.cobertura_segura, Some(Cobertura::Completa));
    assert_eq!(i.estado, "reproduciendo");
}

#[test]
fn si_ninguna_cancion_es_apta_se_detiene_en_lugar_de_girar() {
    let e = escenario("seguro-ninguna", &[(1, 30_000), (2, 30_000)]);
    let mut s = servicio(&e, &Apuntes::default());
    s.atender(Orden::FijarModoSeguro(EstadoModo::Persistente));
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    let i = s.instantanea();
    assert!(i.sin_canciones_aptas);
    assert_ne!(i.estado, "reproduciendo");
}

#[test]
fn original_con_aviso_suena_y_dice_que_no_esta_filtrada() {
    let e = escenario("seguro-aviso", &[(1, 30_000)]);
    let mut s = servicio(&e, &Apuntes::default());
    ajustes_seguro(
        &mut s,
        crate::modo_seguro::ajustes::SinPreparar::OriginalConAviso,
    );
    s.atender(Orden::FijarModoSeguro(EstadoModo::Persistente));
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    let i = s.instantanea();
    assert_eq!(i.estado, "reproduciendo");
    assert_eq!(i.cobertura_segura, Some(Cobertura::SinPreparar));
}

#[test]
fn pausar_y_preparar_pide_la_letra_y_sigue_sola_cuando_esta() {
    let e = escenario("seguro-espera", &[(1, 30_000)]);
    let pedidos = Pedidos::default();
    let mut s = servicio(&e, &Apuntes::default()).con_preparador(Box::new(pedidos.clone()));
    ajustes_seguro(
        &mut s,
        crate::modo_seguro::ajustes::SinPreparar::PausarYPreparar,
    );
    s.atender(Orden::FijarModoSeguro(EstadoModo::Persistente));
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    assert!(s.instantanea().esperando_preparacion);
    assert_ne!(s.instantanea().estado, "reproduciendo");
    assert_eq!(*pedidos.0.lock().unwrap(), [Peticion::Letra(1)]);
    con_letra(&e.db, 1, true);
    s.atender(Orden::LetraLista(1));
    let i = s.instantanea();
    assert!(!i.esperando_preparacion);
    assert_eq!(i.estado, "reproduciendo");
    assert_eq!(i.cobertura_segura, Some(Cobertura::Limpia));
}

#[test]
fn solo_esta_cancion_se_apaga_al_pasar_a_otra_y_la_persistente_sigue() {
    let e = escenario("modos-cancion", &[(1, 30_000), (2, 30_000)]);
    con_letra(&e.db, 1, true);
    con_letra(&e.db, 2, true);
    let mut s = servicio(&e, &Apuntes::default());
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2],
        desde: 0,
    });
    s.atender(Orden::CiclarModoSeguro);
    s.atender(Orden::FijarKaraoke(EstadoModo::Persistente));
    assert_eq!(s.instantanea().modo_seguro, EstadoModo::Cancion);
    s.atender(Orden::Siguiente);
    let i = s.instantanea();
    assert_eq!(i.pista_id, Some(2));
    assert_eq!(i.modo_seguro, EstadoModo::Desactivado);
    assert_eq!(i.karaoke_modo, EstadoModo::Persistente);
}

#[test]
fn el_modo_persistente_se_recuerda_al_volver_a_abrir_y_el_de_una_cancion_no() {
    let e = escenario("modos-recordar", &[(1, 30_000)]);
    {
        let mut s = servicio(&e, &Apuntes::default());
        s.atender(Orden::FijarModoSeguro(EstadoModo::Persistente));
        s.atender(Orden::FijarKaraoke(EstadoModo::Cancion));
    }
    let s = servicio(&e, &Apuntes::default());
    let i = s.instantanea();
    assert_eq!(i.modo_seguro, EstadoModo::Persistente);
    assert_eq!(i.karaoke_modo, EstadoModo::Desactivado);
}

fn ids_cola(s: &Servicio<Offline>) -> Vec<i64> {
    s.cola.filas().iter().map(|f| f.pista_id).collect()
}

#[test]
fn las_peticiones_de_la_fiesta_suenan_en_orden_tras_la_actual() {
    let seis = 44_100 * 6;
    let e = escenario(
        "fiesta-orden",
        &[(1, seis), (2, seis), (3, seis), (4, seis), (5, seis)],
    );
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2, 3],
        desde: 0,
    });
    s.atender(Orden::AgregarDeFiesta(4));
    s.atender(Orden::AgregarDeFiesta(5));
    assert_eq!(ids_cola(&s), vec![1, 4, 5, 2, 3]);
    // Quitar las de la fiesta deja la cola como estaba.
    s.atender(Orden::QuitarDeFiesta);
    assert_eq!(ids_cola(&s), vec![1, 2, 3]);
}

#[test]
fn pedir_en_la_fiesta_la_que_suena_no_la_repite_ni_se_lleva_la_marca() {
    let seis = 44_100 * 6;
    let e = escenario("fiesta-misma", &[(1, seis), (2, seis), (3, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2, 3],
        desde: 0,
    });
    s.atender(Orden::AgregarDeFiesta(1));
    assert_eq!(
        ids_cola(&s),
        vec![1, 2, 3],
        "la que suena no se encola otra vez"
    );
    assert!(
        s.instantanea().cola_fiesta.is_empty(),
        "ni se marca como de la fiesta"
    );
    s.atender(Orden::Siguiente);
    assert_eq!(
        s.instantanea().pista_id,
        Some(2),
        "pasar a la siguiente pasa"
    );
}

#[test]
fn una_peticion_de_una_cancion_de_la_cola_se_mueve_a_su_turno_sin_duplicarla() {
    let seis = 44_100 * 6;
    let e = escenario(
        "fiesta-mover",
        &[(1, seis), (2, seis), (3, seis), (4, seis)],
    );
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1, 2, 3, 4],
        desde: 1,
    });
    // Una que ya sonó (1) y otra que viene más tarde (4).
    s.atender(Orden::AgregarDeFiesta(4));
    s.atender(Orden::AgregarDeFiesta(1));
    s.atender(Orden::AgregarDeFiesta(4));
    assert_eq!(
        ids_cola(&s),
        vec![2, 4, 1, 3],
        "cada una una sola vez, en orden"
    );
    s.atender(Orden::Siguiente);
    assert_eq!(s.instantanea().pista_id, Some(4));
    s.atender(Orden::Siguiente);
    assert_eq!(s.instantanea().pista_id, Some(1));
    s.atender(Orden::Siguiente);
    assert_eq!(s.instantanea().pista_id, Some(3));
    assert!(
        s.instantanea().cola_fiesta.is_empty(),
        "las que ya sonaron dejan de contar como de la fiesta"
    );
}

#[test]
fn elegir_otra_musica_no_se_come_las_peticiones_de_la_fiesta() {
    let seis = 44_100 * 6;
    let e = escenario("fiesta-otra", &[(1, seis), (2, seis), (3, seis), (4, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    s.atender(Orden::AgregarDeFiesta(4));
    s.atender(Orden::ReproducirPistas {
        ids: vec![2, 3],
        desde: 0,
    });
    assert_eq!(
        ids_cola(&s),
        vec![2, 4, 3],
        "la petición sigue justo después"
    );
    s.atender(Orden::ReproducirPista(1));
    assert_eq!(s.instantanea().pista_id, Some(1));
    let cola = ids_cola(&s);
    let i = s.cola.indice().unwrap();
    assert_eq!(cola[i + 1], 4, "y sigue siendo la siguiente: {cola:?}");
    assert_eq!(cola.iter().filter(|&&p| p == 4).count(), 1, "sin duplicar");
}

#[test]
fn una_peticion_de_la_fiesta_no_corta_una_partida_a_ciegas() {
    let seis = 44_100 * 6;
    let e = escenario("fiesta-ciegas", &[(1, seis), (2, seis), (3, seis)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    s.atender(Orden::Fragmento {
        pista_id: 2,
        desde_seg: 1.0,
        segundos: 3.0,
    });
    s.atender(Orden::AgregarDeFiesta(3));
    assert!(s.instantanea().ciego, "el fragmento sigue sonando");
    correr(&mut s, |s| !s.instantanea().ciego);
    assert_eq!(ids_cola(&s), vec![1, 3]);
}

#[test]
fn el_avance_de_la_posicion_sale_como_mucho_una_vez_por_segundo_y_un_salto_al_momento() {
    let e = escenario("avance", &[(1, 44_100)]);
    let s = servicio(&e, &Apuntes::default());
    let mut base = s.instantanea();
    base.estado = "reproduciendo".into();
    base.posicion_seg = 10.0;
    let mut avance = base.clone();
    avance.posicion_seg = 10.04;
    assert!(super::solo_avance(
        &base,
        Duration::from_millis(40),
        &avance
    ));
    let mut salto = base.clone();
    salto.posicion_seg = 42.0;
    assert!(!super::solo_avance(
        &base,
        Duration::from_millis(40),
        &salto
    ));
    let mut pausa = avance.clone();
    pausa.estado = "pausado".into();
    assert!(!super::solo_avance(
        &base,
        Duration::from_millis(40),
        &pausa
    ));
    let mut otra_cola = avance;
    otra_cola.cola.push(9);
    assert!(!super::solo_avance(
        &base,
        Duration::from_millis(40),
        &otra_cola
    ));
}

/// Buscar por la letra reproduce la canción desde el verso: las dos órdenes
/// llegan seguidas y la segunda no puede perderse porque la canción aún se abre.
#[test]
fn reproducir_y_saltar_seguidos_suena_desde_el_verso() {
    let e = escenario("verso", &[(1, 44_100 * 20)]);
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    s.atender(Orden::Buscar(12.0));
    correr(&mut s, |s| s.instantanea().posicion_seg > 12.05);
    let p = s.instantanea().posicion_seg;
    assert!((11.9..14.0).contains(&p), "{p}");
}

/// Entre canciones el plato está detenido y no va a dar nada: que la salida de
/// las pruebas no lo espere.
fn callado(s: &mut Servicio<Offline>) {
    s.motor()
        .compartido()
        .terminado
        .store(true, std::sync::atomic::Ordering::Release);
}

fn correr_concierto(s: &mut Servicio<Offline>, hasta: impl Fn(&Servicio<Offline>) -> bool) {
    correr(s, |s| {
        hasta(s)
            || s.instantanea()
                .concierto
                .is_none_or(|c| c.fase != FaseConcierto::Cancion)
    });
    let limite = Instant::now() + Duration::from_secs(40);
    while !hasta(s) && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(5));
        s.atender_motor();
        if s.instantanea()
            .concierto
            .is_some_and(|c| c.fase == FaseConcierto::Cancion)
        {
            let _ = renderizar(s.motor(), 2_048);
        }
    }
    assert!(hasta(s), "{:?}", s.instantanea().concierto);
}

fn cartel_de_prueba(pistas: &[&[i64]], segundos: f64) -> crate::concierto::cartel::Cartel {
    use crate::concierto::cartel::{Acto, CancionConcierto, Cartel, PapelCancion};
    Cartel {
        actos: pistas
            .iter()
            .enumerate()
            .map(|(a, v)| Acto {
                artista_id: 1,
                artista: "a".into(),
                telonero: false,
                escenario: if a == 0 {
                    crate::concierto::Escenario::Club
                } else {
                    crate::concierto::Escenario::Estadio
                },
                minuto: 0,
                canciones: v
                    .iter()
                    .map(|p| CancionConcierto {
                        pista_id: *p,
                        titulo: "x".into(),
                        duracion_seg: segundos,
                        papel: PapelCancion::Cuerpo,
                        energia: 0.5,
                        caracter: crate::concierto::caracter::Caracter::Animada,
                    })
                    .collect(),
            })
            .collect(),
        duracion_seg: 0.0,
    }
}

fn empezar(cartel: crate::concierto::cartel::Cartel) -> Orden {
    Orden::Concierto(OrdenConcierto::Empezar {
        id: 9,
        cartel,
        publico: 0.8,
        vista: crate::concierto::VistaConcierto::Dibujada,
        idioma: "es".into(),
    })
}

#[test]
fn el_concierto_pasa_por_sus_fases_y_devuelve_la_cola() {
    let e = escenario(
        "concierto",
        &[(1, 40_000), (2, 30_000), (3, 30_000), (4, 30_000)],
    );
    let apuntes = Apuntes::default();
    let mut s = servicio(&e, &apuntes);
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    s.atender(empezar(cartel_de_prueba(&[&[2, 3], &[4]], 0.68)));
    let fase = |s: &Servicio<Offline>| s.instantanea().concierto.map(|c| (c.fase, c.indice));
    assert_eq!(fase(&s), Some((FaseConcierto::Apertura, 0)));
    assert_eq!(
        s.instantanea().concierto.map(|c| c.vista),
        Some(crate::concierto::VistaConcierto::Dibujada)
    );
    // El público ya suena en la cuenta atrás.
    std::thread::sleep(Duration::from_millis(60));
    s.atender_motor();
    callado(&mut s);
    let mut suena = 0.0f32;
    for _ in 0..40 {
        for f in renderizar(s.motor(), 1_024) {
            suena = suena.max(f.abs());
        }
    }
    assert!(suena > 1e-3, "{suena}");
    // Lo que se prepara en segundo plano no corta el concierto.
    s.atender(Orden::LetraLista(1));
    s.atender(Orden::InstrumentalListo(1));
    assert!(fase(&s).is_some());
    // En una pausa, siguiente es no esperar.
    s.atender(Orden::Siguiente);
    correr_concierto(&mut s, |s| fase(s) == Some((FaseConcierto::Entre, 1)));
    assert_eq!(
        cuenta(&e.db, "SELECT count(*) FROM historial WHERE pista_id = 2"),
        1
    );
    s.atender(Orden::Siguiente);
    correr_concierto(&mut s, |s| fase(s) == Some((FaseConcierto::Cambio, 2)));
    s.atender(Orden::Anterior);
    assert_eq!(fase(&s), Some((FaseConcierto::Cancion, 1)));
    s.atender(Orden::Concierto(OrdenConcierto::Ir(2)));
    correr_concierto(&mut s, |s| fase(s) == Some((FaseConcierto::Final, 2)));
    s.atender(Orden::Siguiente);
    correr_concierto(&mut s, |s| fase(s).is_none());
    let i = s.instantanea();
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "pausado"));
}

#[test]
fn una_pista_ilegible_no_para_el_concierto_y_pedir_otra_cosa_lo_deja() {
    let e = escenario("concierto-roto", &[(1, 30_000), (2, 30_000), (3, 30_000)]);
    std::fs::write(e.dir.join("2.wav"), b"nada").unwrap();
    let mut s = servicio(&e, &Apuntes::default());
    s.atender(empezar(cartel_de_prueba(&[&[2, 3]], 0.68)));
    s.atender(Orden::Siguiente);
    correr_concierto(&mut s, |s| {
        s.instantanea()
            .concierto
            .is_some_and(|c| c.fase == FaseConcierto::Entre)
    });
    s.atender(Orden::ReproducirPistas {
        ids: vec![1],
        desde: 0,
    });
    let i = s.instantanea();
    assert!(i.concierto.is_none());
    assert_eq!((i.pista_id, i.estado.as_str()), (Some(1), "reproduciendo"));
}

#[test]
fn lo_que_se_prepara_en_segundo_plano_no_corta_un_mashup_ni_un_fragmento() {
    let e = escenario("fondo", &[(1, 200_000), (2, 200_000)]);
    let mut s = servicio(&e, &Apuntes::default());
    s.atender(Orden::Mashup {
        mashup_id: 5,
        ruta: e.dir.join("2.wav"),
        duracion_seg: 4.5,
        desde_seg: 0.0,
    });
    s.atender(Orden::LetraLista(1));
    s.atender(Orden::InstrumentalListo(1));
    assert_eq!(s.instantanea().mashup_id, Some(5));
    s.atender(Orden::Fragmento {
        pista_id: 1,
        desde_seg: 0.0,
        segundos: 3.0,
    });
    s.atender(Orden::LetraLista(1));
    assert!(s.instantanea().ciego);
}
