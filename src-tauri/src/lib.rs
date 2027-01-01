//! Runtime de NB Sound.
//!
//! Contratos: docs/adr/README.md. Cada servicio vive en su módulo, y los comandos
//! del puente están en [`comandos`]: ninguno es síncrono, porque en Tauri un
//! comando sin `async` corre en el hilo de la ventana y la congela mientras dura
//! (lo vigila `scripts/check-comandos.mjs`).

pub mod a_ciegas;
pub mod agregados;
pub mod almacenamiento;
pub mod analisis;
pub mod audio;
pub mod autorizacion_hub;
pub mod autorreparacion;
pub mod bandeja;
pub mod biblioteca;
pub mod capacidades_compartidas;
pub mod catalogo;
pub mod cola;
pub mod cola_de_letra;
pub mod comandos;
pub mod concierto;
pub mod controles_sistema;
pub mod copia_dispositivo;
pub mod copia_seguridad;
pub mod cortafuegos;
pub mod db;
pub mod descubrir;
pub mod dj;
pub mod enlace_hub;
pub mod error;
pub mod estudio;
pub mod explorador;
pub mod fiesta;
pub mod frecuencia_compartida;
pub mod geometria;
pub mod gpu;
pub mod identidad_movil;
pub mod idioma;
pub mod inicio;
pub mod instalacion_administrada;
pub mod inteligencia_lirica;
pub mod inteligencia_musical;
pub mod karaoke;
pub mod letras;
pub mod locutor;
pub mod mashup;
pub mod medicion;
mod memoria;
pub mod modo_seguro;
pub mod movil;
pub mod musico;
pub mod net;
pub mod onnx;
pub mod paths;
pub mod perfil;
pub mod playlists;
pub mod portadas;
pub mod preferencias;
pub mod prioridad;
pub mod privacidad;
pub mod quien_canta;
pub mod radio;
pub mod rasgos;
pub mod reproductor;
pub mod romanizar;
pub mod secrets;
pub mod security;
pub mod sorpresa;
pub mod suite;
pub mod telemetry;
pub mod titulos;
pub mod traduccion;
pub mod ventana;
pub mod versos;
pub mod vigia_hub;
#[cfg(target_os = "linux")]
mod webkit_danos;

use std::sync::Arc;

use crate::db::BaseDeDatos;
use crate::net::{PoliticaDeRed, Red};
use crate::paths::Rutas;

/// Estado compartido del runtime.
pub struct Estado {
    pub enlace_hub: Arc<enlace_hub::Servicio>,
    pub frecuencia_copia: Option<frecuencia_compartida::RecursoFrecuencia>,
    pub rutas: Rutas,
    pub red: Arc<Red>,
    pub db: BaseDeDatos,
    pub movil: Arc<movil::ServidorMovil>,
    pub fiesta: Arc<fiesta::ServidorFiesta>,
    pub importador: catalogo::importacion::Importador,
    pub agregados: agregados::Gestor,
    pub karaoke: karaoke::Karaoke,
    /// La cola de letras con tiempos (ADR-020).
    pub letras: inteligencia_lirica::servicio::Letras,
    /// La traducción local de letras.
    pub traduccion: traduccion::servicio::Traductor,
    /// Quién canta cada parte (ADR-028).
    pub voces: quien_canta::servicio::Voces,
    /// La búsqueda por lo que dicen las letras.
    pub versos: versos::servicio::Buscador,
    pub versiones: estudio::versiones::Versiones,
    pub musico: musico::servicio::Musico,
    /// El concierto virtual (ADR-027).
    pub concierto: concierto::servicio::Concierto,
    /// El sonido que se pone solo por salida y por género.
    pub reglas: estudio::reglas::Reglas,
    pub mesa: Arc<estudio::mesa::Mesa>,
    pub dj: dj::director::Director,
    /// DJ Mashups (ADR-018).
    pub mashups: mashup::servicio::Mashups,
    /// Las actuaciones del DJ para el teléfono.
    pub actuaciones: dj::actuacion::Servicio,
    pub equipo: dj::equipo::Equipo,
    /// Lo que "Sorpréndeme" ya sugirió en esta sesión.
    pub sorpresa: sorpresa::Sorpresa,
    /// La carpeta de música que se eligió en Ajustes y aún no se aplicó: la ruta
    /// se queda en el proceso y no cruza el puente (ADR-001).
    pub carpeta_propuesta: std::sync::Mutex<Option<std::path::PathBuf>>,
    /// La ronda de A ciegas: vive en memoria.
    pub a_ciegas: Arc<std::sync::Mutex<a_ciegas::Juego>>,
    /// El locutor de la radio (ADR-022).
    pub locutor: locutor::servicio::Locutor,
    /// Las emisoras en vivo vistas en esta sesión (ADR-021).
    pub radio_vistas: comandos::EmisorasVistas,
    /// El buzón del tablero de NB Hub y el árbitro del mando (ADR-023).
    pub tablero: suite::tablero::Tablero,
}

/// Atiende las peticiones de "pausar y preparar" del reproductor con las colas
/// de letras y de karaoke.
struct PreparadorApp {
    db: BaseDeDatos,
    letras: inteligencia_lirica::servicio::Letras,
    karaoke: karaoke::Karaoke,
}

impl reproductor::Preparador for PreparadorApp {
    fn pedir(&self, p: reproductor::Peticion) {
        match p {
            reproductor::Peticion::Letra(pista) => {
                if inteligencia_lirica::servicio::pedir(
                    &self.db,
                    &[pista],
                    inteligencia_lirica::servicio::Operacion::Auto,
                )
                .is_ok()
                {
                    self.letras.despertar();
                }
            }
            reproductor::Peticion::Instrumental(pista) => {
                if karaoke::pedir(&self.db, &[pista]).is_ok() {
                    self.karaoke.despertar();
                }
            }
        }
    }
}

/// La política de red que el usuario dejó guardada; la de fábrica, que no deja
/// salir nada, si no hay ninguna o no se puede leer.
fn politica_guardada(db: &BaseDeDatos) -> PoliticaDeRed {
    let leida = db.conexion().ok().and_then(|conn| {
        conn.query_row(
            "SELECT valor FROM preferencias WHERE clave = 'politica_de_red'",
            [],
            |f| f.get::<_, String>(0),
        )
        .ok()
    });
    leida
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Enciende el servidor móvil si el usuario lo dejó así. Fuera del hilo de la
/// ventana: la primera vez crea la identidad TLS.
fn encender_movil_si_toca(db: &BaseDeDatos, servidor: &Arc<movil::ServidorMovil>) {
    if !movil::al_arrancar(db).unwrap_or(false) {
        return;
    }
    if let Err(error) = servidor.encender() {
        tracing::error!(codigo = error.code(), "el servidor móvil no arrancó");
    }
}

/// Cuenta lo que hace el reproductor a la interfaz, como eventos de Tauri; a los
/// controles del sistema, que llegan después porque necesitan su buzón, y al
/// servidor móvil.
struct OyenteTauri {
    app: tauri::AppHandle,
    controles: Arc<std::sync::OnceLock<controles_sistema::ControlesSistema>>,
    movil: movil::Puente,
    fiesta: Arc<fiesta::ServidorFiesta>,
    tablero: suite::tablero::Tablero,
    reglas: estudio::reglas::Reglas,
}

impl reproductor::Oyente for OyenteTauri {
    fn instantanea(&self, i: &reproductor::Instantanea) {
        use tauri::Emitter;
        let _ = self.app.emit("reproductor:instantanea", i);
        self.reglas.suena(i.pista_id);
        if let Some(c) = self.controles.get() {
            c.actualizar(i);
        }
        self.movil.publicar(i);
        self.fiesta.actualizar_desde(i);
        self.tablero.actualizar(i);
    }

    fn aviso(&self, a: &reproductor::AvisoReproductor) {
        use tauri::Emitter;
        let _ = self.app.emit("reproductor:aviso", a);
    }
}

/// Arranca la aplicación.
///
/// # Panics
///
/// Si el sistema no ofrece un directorio de datos donde escribir, o si la base de
/// datos no se puede abrir: sin ellos no hay biblioteca que mostrar, y seguir
/// sería peor que detenerse con un mensaje.
pub fn run() {
    let instalacion = instalacion_administrada::abrir()
        .expect("no se pudo adquirir el permiso de uso de la instalación");
    let recursos_administrados = instalacion.as_ref().map(|i| i.recursos.clone());
    let mut rutas =
        Rutas::resolver().expect("el sistema no ofrece un directorio de datos utilizable");
    // El almacén único de modelos de la suite, antes de que nadie clone las rutas (ADR-023).
    suite::modelos::adoptar(&mut rutas);
    // La señal de instalación para las demás apps de la suite.
    suite::presencia::anunciar();
    let rutas = rutas;
    let Some(_instancia) =
        enlace_hub::adquirir_instancia(&rutas).expect("no se pudo proteger la instancia de Sound")
    else {
        enlace_hub::activar_instancia(&rutas);
        return;
    };
    let _registro = telemetry::init(&rutas.registros);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "arranca NB Sound");

    // Una copia de seguridad preparada se pone antes de abrir la base, nunca con
    // la base abierta.
    copia_seguridad::aplicar_restauracion_pendiente(&rutas);
    let db = BaseDeDatos::abrir(&rutas.base_de_datos()).expect("no se pudo abrir la base de datos");
    // Antes de crear la bandeja o servir nada: lo que el runtime nombra sale ya en
    // el idioma de la interfaz.
    if let Err(error) = preferencias::cargar_idioma(&db) {
        tracing::warn!(error = %error, "no se pudo leer el idioma; queda el de fábrica");
    }
    let frecuencia_copia = match frecuencia_compartida::nuevo(&db) {
        Ok(recurso) => Some(recurso),
        Err(error) => {
            tracing::warn!(
                codigo = error.code(),
                "la frecuencia compartida no está disponible"
            );
            None
        }
    };
    let servicio_hub = enlace_hub::Servicio::nuevo();
    servicio_hub.marcar_gestionada(instalacion.is_some());
    match preferencias::seguir_en_bandeja(&db) {
        Ok(activo) => bandeja::fijar_seguir(activo),
        Err(error) => tracing::warn!(
            codigo = error.code(),
            "no se pudo leer el cierre a la bandeja"
        ),
    }
    if let Some(recurso) = &frecuencia_copia {
        match servicio_hub
            .preparar(&rutas, recurso)
            .and_then(|_| servicio_hub.bloqueo_heredado())
        {
            Ok(bloqueo) => {
                frecuencia_compartida::iniciar_enlace_si_se_pidio(recurso.clone(), bloqueo)
            }
            Err(error) => tracing::warn!(
                codigo = error.code(),
                "la política local impide el enlace heredado"
            ),
        }
    }
    // Si la música ya no está donde estaba (otro equipo, otro usuario, una copia
    // restaurada), se busca antes de vigilar e importar nada (`ubicacion.rs`).
    if let Err(error) = catalogo::ubicacion::recuperar_si_hace_falta(
        &db,
        catalogo::ubicacion::casa().as_deref(),
        paths::musica_por_defecto().as_deref(),
    ) {
        tracing::warn!(
            codigo = error.code(),
            "no se pudo comprobar la carpeta de la música"
        );
    }
    let red = Arc::new(Red::new(politica_guardada(&db)));
    let puente = movil::Puente::default();
    // El servidor avisa a Ajustes de lo que cambia; la ventana aún no existe.
    let ventana: Arc<std::sync::OnceLock<tauri::AppHandle>> = Arc::default();
    let aviso = Arc::clone(&ventana);
    let servidor_movil = Arc::new(movil::ServidorMovil::nuevo(
        db.clone(),
        rutas.clone(),
        puente.clone(),
        movil::Opciones::default(),
        move || {
            use tauri::Emitter;
            if let Some(app) = aviso.get() {
                let _ = app.emit("movil:cambio", ());
            }
        },
    ));
    let aviso = Arc::clone(&ventana);
    let importador = catalogo::importacion::Importador::arrancar(
        catalogo::importacion::Recursos {
            db: db.clone(),
            rutas: rutas.clone(),
            red: Arc::clone(&red),
            fpcalc: catalogo::acoustid::ruta_fpcalc(),
        },
        move |p| {
            use tauri::Emitter;
            if let Some(app) = aviso.get() {
                let _ = app.emit("importacion:progreso", p);
            }
        },
    );
    let aviso = Arc::clone(&ventana);
    // El reproductor arranca con la ventana; hasta entonces no hay a quién avisar.
    let buzon_karaoke: Arc<std::sync::OnceLock<reproductor::Buzon>> = Arc::default();
    let al_reproductor = Arc::clone(&buzon_karaoke);
    // El tope de las separaciones lo fija el usuario en Ajustes; se aplica antes
    // de que el karaoke o un mashup poden.
    mashup::stems::fijar_tope(
        almacenamiento::tope_guardado(&db).unwrap_or(mashup::stems::TOPE_BYTES),
    );
    let servicio_karaoke = karaoke::Karaoke::arrancar(db.clone(), rutas.clone(), move |lista| {
        use tauri::Emitter;
        if let Some(app) = aviso.get() {
            let _ = app.emit("karaoke:cambio", ());
        }
        if let (Some(pista), Some(b)) = (lista, al_reproductor.get()) {
            b.enviar(reproductor::Orden::InstrumentalListo(pista));
        }
    });
    // La cola de letras: avisa a la consola y, cuando una pista queda lista, al
    // reproductor (una canción en pausa esperando su letra sigue sola).
    let aviso_letras = Arc::clone(&ventana);
    let al_reproductor = Arc::clone(&buzon_karaoke);
    // La traducción de letras: avisa a la vista de Letras y sigue sola cuando
    // Letras termina una letra que esperaba.
    let aviso_traduccion = Arc::clone(&ventana);
    let servicio_traduccion =
        traduccion::servicio::Traductor::arrancar(db.clone(), rutas.clone(), move |pista| {
            use tauri::Emitter;
            if let Some(app) = aviso_traduccion.get() {
                let _ = app.emit("traduccion:cambio", pista);
            }
        });
    let aviso_versos = Arc::clone(&ventana);
    let servicio_versos =
        versos::servicio::Buscador::arrancar(db.clone(), rutas.clone(), move || {
            use tauri::Emitter;
            if let Some(app) = aviso_versos.get() {
                let _ = app.emit("versos:cambio", ());
            }
        });
    // Studio: el sonido que se dejó puesto y la cola de versiones.
    match estudio::control::leer(&db) {
        Ok(s) => estudio::control::aplicar(&estudio::vivo::compartido(), &s),
        Err(e) => tracing::warn!(codigo = e.code(), "no se pudo leer el sonido de Studio"),
    }
    let aviso_reglas = Arc::clone(&ventana);
    let reglas =
        estudio::reglas::Reglas::arrancar(db.clone(), estudio::vivo::compartido(), move || {
            use tauri::Emitter;
            if let Some(app) = aviso_reglas.get() {
                let _ = app.emit("estudio:automatico", ());
            }
        });
    reglas.vigilar_salida();
    let reglas_setup = reglas.clone();
    let aviso_versiones = Arc::clone(&ventana);
    let servicio_versiones =
        estudio::versiones::Versiones::arrancar(db.clone(), rutas.clone(), move |a| {
            use tauri::Emitter;
            let Some(app) = aviso_versiones.get() else {
                return;
            };
            match a {
                estudio::versiones::Aviso::Progreso(p) => {
                    let _ = app.emit("versiones:progreso", p);
                }
                estudio::versiones::Aviso::Cambio(pista) => {
                    let _ = app.emit("versiones:cambio", pista);
                    if pista.is_some() {
                        let _ = app.emit("biblioteca:cambio", ());
                    }
                }
            }
        });
    let aviso_musico = Arc::clone(&ventana);
    let servicio_musico = musico::servicio::Musico::arrancar(
        db.clone(),
        rutas.clone(),
        servicio_versiones.clone(),
        move |a| {
            use tauri::Emitter;
            let Some(app) = aviso_musico.get() else {
                return;
            };
            let _ = match a {
                musico::servicio::Aviso::Progreso(p) => app.emit("musico:progreso", p),
                musico::servicio::Aviso::Cambio(pista) => app.emit("musico:cambio", pista),
            };
        },
    );
    let aviso_concierto = Arc::clone(&ventana);
    let servicio_concierto = concierto::servicio::Concierto::nuevo(
        db.clone(),
        rutas.clone(),
        servicio_versiones.clone(),
        move |a| {
            use tauri::Emitter;
            let Some(app) = aviso_concierto.get() else {
                return;
            };
            let _ = match a {
                concierto::servicio::Aviso::Progreso(p) => app.emit("concierto:progreso", p),
                concierto::servicio::Aviso::Guion(pista) => app.emit("concierto:guion", pista),
            };
        },
    );
    let aviso_voces = Arc::clone(&ventana);
    let servicio_voces = quien_canta::servicio::Voces::arrancar(
        db.clone(),
        rutas.clone(),
        servicio_versiones.clone(),
        move |pista, acabo| {
            use tauri::Emitter;
            if let Some(app) = aviso_voces.get() {
                let _ = app.emit("quien-canta:cambio", (pista, acabo));
            }
        },
    );
    let traductor_letras = servicio_traduccion.clone();
    let servicio_letras =
        inteligencia_lirica::servicio::Letras::arrancar(db.clone(), rutas.clone(), move |lista| {
            use tauri::Emitter;
            if let Some(app) = aviso_letras.get() {
                let _ = app.emit("letras:cambio", ());
            }
            if let Some(pista) = lista {
                traductor_letras.letra_lista(pista);
            }
            if let (Some(pista), Some(b)) = (lista, al_reproductor.get()) {
                b.enviar(reproductor::Orden::LetraLista(pista));
            }
        });
    // Al estrenar una versión, lo que había fallado se vuelve a intentar solo
    // (`autorreparacion.rs`), en su hilo para no retrasar la ventana.
    {
        let (db, importador, karaoke) = (db.clone(), importador.clone(), servicio_karaoke.clone());
        let lanzado = std::thread::Builder::new()
            .name("autorreparacion".into())
            .spawn(move || {
                match autorreparacion::estrena_version(&db, env!("CARGO_PKG_VERSION")) {
                    Ok(true) => {
                        if let Err(error) = karaoke::reintentar_fallidas(&db) {
                            tracing::warn!(
                                codigo = error.code(),
                                "no se pudo reintentar el karaoke"
                            );
                        }
                        karaoke.despertar();
                        match autorreparacion::por_revisar_reintentables(&db) {
                            Ok(rutas) if !rutas.is_empty() => {
                                tracing::info!(
                                    archivos = rutas.len(),
                                    "se reintenta lo que falló al importar"
                                );
                                importador.importar(rutas);
                            }
                            Ok(_) => {}
                            Err(error) => tracing::warn!(
                                codigo = error.code(),
                                "no se pudo revisar lo que falló al importar"
                            ),
                        }
                    }
                    Ok(false) => {}
                    Err(error) => {
                        tracing::warn!(codigo = error.code(), "no se pudo comprobar la versión")
                    }
                }
            });
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar la autorreparación");
        }
    }
    // El DJ, en su hilo: sigue construyendo la sesión mientras suena, y
    // cada bloque nuevo llega al reproductor y a la vista.
    let aviso = Arc::clone(&ventana);
    let al_reproductor = Arc::clone(&buzon_karaoke);
    let rutas_dj = rutas.clone();
    let director = dj::director::Director::arrancar(
        dj::servicio::Dj::new(
            db.clone(),
            Box::new(move || dj::embeddings::proveedor(&rutas_dj)),
        ),
        Arc::new(move |sesion| {
            use tauri::Emitter;
            if let Some(b) = al_reproductor.get() {
                b.enviar(reproductor::Orden::Dj(reproductor::OrdenDj::Recargar(
                    sesion,
                )));
            }
            if let Some(app) = aviso.get() {
                let _ = app.emit("dj:cambio", sesion);
            }
        }),
    )
    .expect("no se pudo arrancar el hilo del DJ");
    // La medida del equipo para mezclar: la comparten el DJ, que la lanza
    // al abrirse, y el reproductor, que la usa en cada mezcla.
    let equipo = dj::equipo::Equipo::default();
    let aviso = Arc::clone(&ventana);
    let al_reproductor = Arc::clone(&buzon_karaoke);
    let servidor_fiesta = Arc::new(fiesta::ServidorFiesta::nuevo(
        db.clone(),
        rutas.clone(),
        fiesta::OpcionesFiesta::default(),
        move |pista_id| {
            if let Some(b) = al_reproductor.get() {
                b.enviar(reproductor::Orden::AgregarDeFiesta(pista_id));
            }
        },
        move || {
            use tauri::Emitter;
            if let Some(app) = aviso.get() {
                let _ = app.emit("fiesta:cambio", ());
            }
        },
    ));
    // `fiesta_url` del estado remoto para NB Sound Mobile (ADR-023).
    {
        let f = Arc::clone(&servidor_fiesta);
        movil::fijar_enlace_fiesta(move || f.enlace());
    }
    let frecuencia_para_ventana = frecuencia_copia.clone();
    let hub_setup = Arc::clone(&servicio_hub);
    let rutas_hub = rutas.clone();
    let rutas_geometria = rutas.datos.clone();
    let rutas_cierre = rutas.datos.clone();
    let aviso = Arc::clone(&ventana);
    let mashups = mashup::servicio::Mashups::nuevo(db.clone(), rutas.clone(), move |a| {
        use tauri::Emitter;
        if let Some(app) = aviso.get() {
            match a {
                mashup::servicio::Aviso::Progreso(p) => {
                    let _ = app.emit("mashup:progreso", p);
                }
                mashup::servicio::Aviso::Terminado { mashup_id } => {
                    let _ = app.emit("mashup:terminado", mashup_id);
                }
            }
        }
    })
    .expect("no se pudo abrir la carpeta de mashups");
    let (estado_letras, estado_karaoke) = (servicio_letras.clone(), servicio_karaoke.clone());
    servicio_traduccion.conectar_letras(servicio_letras.clone());
    let tablero_suite = suite::tablero::Tablero::default();
    let tablero_setup = tablero_suite.clone();
    let estado = Estado {
        enlace_hub: Arc::clone(&servicio_hub),
        frecuencia_copia,
        rutas: rutas.clone(),
        red: Arc::clone(&red),
        db: db.clone(),
        movil: Arc::clone(&servidor_movil),
        fiesta: Arc::clone(&servidor_fiesta),
        importador: importador.clone(),
        agregados: agregados::Gestor::default(),
        karaoke: servicio_karaoke,
        letras: servicio_letras,
        traduccion: servicio_traduccion,
        voces: servicio_voces,
        versos: servicio_versos,
        musico: servicio_musico,
        concierto: servicio_concierto,
        versiones: servicio_versiones,
        reglas,
        mesa: Arc::default(),
        dj: director,
        mashups,
        actuaciones: dj::actuacion::Servicio::arrancar(db.clone(), rutas.clone()),
        equipo: equipo.clone(),
        a_ciegas: Arc::default(),
        locutor: locutor::servicio::Locutor::nuevo(rutas.clone(), db.clone()),
        radio_vistas: std::sync::Mutex::default(),
        tablero: tablero_suite.clone(),
        sorpresa: sorpresa::Sorpresa::default(),
        carpeta_propuesta: std::sync::Mutex::new(None),
    };
    let importador_setup = importador.clone();
    let fiesta_setup = Arc::clone(&servidor_fiesta);
    let (rutas_vectores, db_vectores) = (rutas.clone(), db.clone());
    let (db_fondo, red_fondo) = (db.clone(), Arc::clone(&red));

    let aplicacion = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(net::plugin_de_actualizaciones())
        .manage(estado)
        .setup(move |app| {
            vigia_hub::iniciar(paths::TEST_DIR_ENV);
            use tauri::Manager;
            let _ = ventana.set(app.handle().clone());
            // KWin/Wayland: el icono de la decoración sale del `.desktop` (`nb-sound`)
            // o del icono propio de la ventana; se asigna explícitamente para cubrir
            // también XWayland y sesiones sin `.desktop` instalado.
            if let (Some(principal), Some(icono)) =
                (app.get_webview_window("main"), app.default_window_icon())
            {
                let _ = principal.set_icon(icono.clone());
            }
            // La ventana vuelve como se dejó, encajada en los monitores de ahora.
            // Sigue oculta hasta que la interfaz se pinta: no se la ve saltar.
            if let Some(principal) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                webkit_danos::componer_entero(&principal);
                geometria::restaurar(&principal, &rutas_geometria);
            }
            app.manage(geometria::Ultima::default());
            if let Some(recurso) = frecuencia_para_ventana {
                hub_setup.iniciar(app.handle().clone(), rutas_hub, recurso.clone());
                frecuencia_compartida::escuchar(app.handle().clone(), recurso);
            }
            crate::ventana::programar_red_de_seguridad(app.handle().clone());
            // ONNX Runtime viaja entre los recursos. Solo en depuración se busca
            // también en `binarios/`, para no dejar en el binario publicado la ruta
            // de la máquina que lo compiló.
            let biblioteca = recursos_administrados
                .clone()
                .or_else(|| app.path().resource_dir().ok())
                .map(|d| d.join(onnx::nombre_biblioteca()))
                .filter(|r| r.is_file());
            #[cfg(debug_assertions)]
            let biblioteca = biblioteca.or_else(|| {
                Some(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("binarios")
                        .join(onnx::nombre_biblioteca()),
                )
            });
            if let Some(b) = biblioteca {
                onnx::fijar_ruta(&b);
            }
            if agregados::instalado(&rutas_vectores, agregados::IdAgregado::Aceleracion).is_some() {
                onnx::fijar_aceleracion(&agregados::carpeta(
                    &rutas_vectores,
                    agregados::IdAgregado::Aceleracion,
                ));
            }
            // Los vectores del DJ, antes de que haga falta pedir una sesión. Aquí y
            // no antes: sin la ruta de ONNX Runtime el modelo no abre.
            dj::embeddings::precalentar(rutas_vectores.clone(), db_vectores.clone());
            // Las voces del locutor del idioma de la aplicación, si faltan y los
            // agregados tienen permiso de red.
            comandos::descargar_voces_del_idioma(app.handle());
            // Sin salida de audio la aplicación sigue abriendo: la biblioteca se ve,
            // y Ajustes dice qué pasa con el sonido.
            let controles = Arc::new(std::sync::OnceLock::new());
            match reproductor::Reproductor::arrancar(
                db.clone(),
                rutas.stems(),
                Box::new(OyenteTauri {
                    app: app.handle().clone(),
                    controles: Arc::clone(&controles),
                    movil: puente.clone(),
                    fiesta: Arc::clone(&fiesta_setup),
                    tablero: tablero_setup.clone(),
                    reglas: reglas_setup.clone(),
                }),
                equipo.clone(),
                Box::new(PreparadorApp {
                    db: db.clone(),
                    letras: estado_letras.clone(),
                    karaoke: estado_karaoke.clone(),
                }),
            ) {
                Ok(r) => {
                    let b = r.buzon();
                    let _ = buzon_karaoke.set(b.clone());
                    // La sala de la fiesta: A ciegas para todos y las dedicatorias
                    // que lee el locutor (ADR-012, ADR-022).
                    {
                        let estado_app = app.state::<Estado>();
                        fiesta_setup.fijar_juego(Arc::clone(&estado_app.a_ciegas));
                        // Las reacciones de los invitados flotan en la pantalla.
                        let app_reacciones = app.handle().clone();
                        let publico = b.clone();
                        fiesta_setup.fijar_al_reaccionar(move |tipo| {
                            use tauri::Emitter;
                            publico.enviar(reproductor::Orden::Concierto(
                                reproductor::OrdenConcierto::Reaccion,
                            ));
                            let _ = app_reacciones.emit("fiesta:reaccion", tipo);
                        });
                        let locutor = estado_app.locutor.clone();
                        let (db_ded, buzon_ded) = (db.clone(), b.clone());
                        fiesta_setup.fijar_al_dedicar(move |d| {
                            let (locutor, db, buzon) =
                                (locutor.clone(), db_ded.clone(), buzon_ded.clone());
                            let _ = std::thread::Builder::new()
                                .name("dedicatoria".into())
                                .spawn(move || {
                                    locutor::servicio::leer_dedicatoria(&locutor, &db, &buzon, &d);
                                });
                        });
                    }
                    app.manage(r);
                    // Teclas multimedia y el reproductor del escritorio.
                    if let Some(c) = controles_sistema::ControlesSistema::arrancar(
                        app.handle(),
                        db.clone(),
                        rutas.clone(),
                        b.clone(),
                    ) {
                        let _ = controles.set(c);
                    }
                    bandeja::poner(app.handle(), b.clone());
                    let ordenes = b.clone();
                    let mando = Arc::clone(&tablero_setup.mando);
                    // NB Sound Mobile Connect y NB Hub no se pisan (ADR-023).
                    puente.conectar(move |o| {
                        let gesto = suite::mando::Gesto::de(&o);
                        if mando.admitir(
                            suite::mando::Origen::SoundMobile,
                            gesto,
                            std::time::Instant::now(),
                        ) {
                            ordenes.enviar(o);
                        }
                    });
                    // La radio pedida desde el teléfono: la misma que desde la
                    // vista, con su locutor. Y la sesión del DJ: la misma que
                    // desde su vista, preparada en el director.
                    let locutor_movil = app.state::<Estado>().locutor.clone();
                    let buzon_radio = b.clone();
                    let app_dj = app.handle().clone();
                    puente.conectar_peticiones(move |r| match r {
                        movil::PeticionMovil::Sintonizar {
                            emisora,
                            reloj,
                            desfase_min,
                        } => {
                            buzon_radio.enviar(reproductor::Orden::Emisora {
                                id: emisora.id,
                                reloj: reloj.clone(),
                                color: emisora.color_acustico.efecto(),
                            });
                            locutor_movil.seguir(
                                emisora,
                                reloj,
                                idioma::actual().codigo().to_owned(),
                                desfase_min,
                                buzon_radio.clone(),
                            );
                        }
                        movil::PeticionMovil::SalirRadio => {
                            locutor_movil.parar();
                            buzon_radio.enviar(reproductor::Orden::SalirRadio);
                        }
                        movil::PeticionMovil::Dj {
                            sesion,
                            posicion,
                            desde_seg,
                            pausado,
                        } => {
                            // Preparar la sesión espera al director y a la medida
                            // del equipo: fuera del hilo del servidor móvil.
                            let app = app_dj.clone();
                            let buzon = buzon_radio.clone();
                            std::thread::spawn(move || {
                                let estado = app.state::<Estado>();
                                estado.equipo.medir_con_karaoke(&estado.rutas, false);
                                if estado.dj.con(move |dj| dj.asegurar(sesion)).is_ok() {
                                    buzon.enviar(reproductor::Orden::Dj(
                                        reproductor::OrdenDj::Reproducir {
                                            sesion,
                                            posicion,
                                            desde_seg,
                                            pausado,
                                        },
                                    ));
                                }
                            });
                        }
                    });
                    let app_tablero = app.handle().clone();
                    tablero_setup.arrancar(db.clone(), rutas.clone(), b.clone(), move |ruta| {
                        use tauri::Emitter;
                        bandeja::mostrar_ventana(&app_tablero);
                        if let Some(r) = ruta {
                            let _ = app_tablero.emit("suite:abrir", r);
                        }
                    });
                }
                Err(error) => {
                    tracing::error!(codigo = error.code(), "el reproductor no arrancó");
                }
            }
            medicion::arrancar(db.clone());
            catalogo::auditoria::arrancar(db.clone(), rutas.clone());
            // El análisis con modelos, en su hilo y con pausas.
            analisis::arrancar(db.clone(), rutas.clone());
            // La carpeta de música vigilada.
            catalogo::vigilancia::vigilar(db.clone(), importador_setup.clone());
            // Lo que le falta a la biblioteca, sin prisa (A9).
            let app_fondo = app.handle().clone();
            catalogo::completar_fondo::arrancar(
                db_fondo.clone(),
                Arc::clone(&red_fondo),
                importador_setup.clone(),
                move || {
                    use tauri::Emitter;
                    let _ = app_fondo.emit("biblioteca:cambio", ());
                },
            );
            // La copia automática, si toca. Comprimir las portadas tarda:
            // en su hilo.
            let (d, r) = (db.clone(), rutas.clone());
            let _ = std::thread::Builder::new()
                .name("copia-automatica".into())
                .spawn(move || {
                    crate::prioridad::bajar_hilo_actual();
                    // Al abrir, NB Sound ya lee mucho (la biblioteca, las portadas, lo
                    // que suena): la copia espera a que eso pase.
                    std::thread::sleep(std::time::Duration::from_secs(120));
                    loop {
                        // Quien deja NB Sound abierto días también tiene sus copias.
                        copia_seguridad::automatica_si_toca(&d, &r);
                        std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                    }
                });
            // La traducción básica de letras se descarga sola, como pide el
            // consentimiento de agregados ya dado; sin él, espera a que se pida.
            traduccion::servicio::predescargar(app.handle());
            let (d, s) = (db.clone(), Arc::clone(&servidor_movil));
            let _ = std::thread::Builder::new()
                .name("encender-movil".into())
                .spawn(move || encender_movil_si_toca(&d, &s));
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("portada", move |ctx, peticion, responder| {
            use tauri::Manager;
            let estado = ctx.app_handle().state::<Estado>();
            let (db, rutas) = (estado.db.clone(), estado.rutas.clone());
            let ruta = peticion.uri().path().to_owned();
            // Reducir una portada es trabajo de CPU: fuera del hilo de la ventana.
            tauri::async_runtime::spawn_blocking(move || {
                let pendiente = ruta
                    .strip_prefix("/pendiente/")
                    .and_then(|id| id.parse::<i64>().ok());
                let servida = if ruta == "/perfil" {
                    portadas::servir_perfil(&db, &rutas)
                } else if let Some(id) = pendiente {
                    portadas::servir_pendiente(&db, id)
                } else {
                    portadas::interpretar(&ruta)
                        .ok_or(error::NsError::PathNotAllowed)
                        .and_then(|p| portadas::servir(&db, &rutas, p))
                };
                let respuesta = match servida {
                    // `Access-Control-Allow-Origin`: el esquema es de la propia
                    // aplicación (portada:// o http://portada.localhost en Windows)
                    // y su origen no es el de la ventana; sin la cabecera, un lienzo
                    // que pinta la portada queda «contaminado» y no se puede guardar
                    // (la tarjeta del verso). No hay nada que ocultar a la propia
                    // ventana, y desde fuera del webview el esquema no existe.
                    Ok((bytes, mime)) => tauri::http::Response::builder()
                        .header("Content-Type", mime)
                        .header("Cache-Control", "max-age=31536000, immutable")
                        .header("Access-Control-Allow-Origin", "*")
                        .body(bytes),
                    Err(_) => tauri::http::Response::builder()
                        .status(404)
                        .body(Vec::new()),
                };
                if let Ok(r) = respuesta {
                    responder.respond(r);
                }
            });
        })
        // Cerrar la ventana principal cierra la aplicación aunque el
        // minirreproductor siga abierto: si no, la música seguiría sonando sin
        // ventana desde la que pararla. La excepción es la que elige el usuario:
        // seguir en la bandeja, y solo si hay bandeja.
        .on_window_event(move |ventana, evento| {
            use tauri::{DragDropEvent, Emitter, Manager, WindowEvent};
            if ventana.label() != "main" {
                return;
            }
            match evento {
                WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
                    let (Some(principal), Some(ultima)) = (
                        ventana.app_handle().get_webview_window("main"),
                        ventana.app_handle().try_state::<geometria::Ultima>(),
                    ) else {
                        return;
                    };
                    // Escondida o minimizada, lo que se lee no es su sitio de verdad.
                    if !principal.is_visible().unwrap_or(false)
                        || principal.is_minimized().unwrap_or(false)
                    {
                        return;
                    }
                    let Some(ahora) = geometria::observar(&principal) else {
                        return;
                    };
                    if let Ok(mut guardada) = ultima.0.lock() {
                        *guardada = Some(geometria::combinar(*guardada, ahora));
                    };
                }
                WindowEvent::CloseRequested { api, .. } => {
                    let app = ventana.app_handle();
                    let actual = app
                        .try_state::<geometria::Ultima>()
                        .and_then(|u| u.0.lock().ok().and_then(|g| *g));
                    if let Some(g) = actual {
                        geometria::guardar(&rutas_cierre, &g);
                    }
                    if bandeja::esconder_al_cerrar(app) {
                        // La música sigue; la bandeja devuelve la ventana o sale.
                        api.prevent_close();
                        let _ = ventana.hide();
                    } else {
                        // `RunEvent::Exit` cierra el reproductor y guarda la sesión.
                        app.exit(0);
                    }
                }
                // Soltar archivos en cualquier parte de la ventana los importa
                //. Las rutas no pasan por el webview: van del sistema al
                // importador.
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                    let _ = ventana.emit("importacion:arrastre", false);
                    importador.importar(paths.clone());
                }
                WindowEvent::DragDrop(DragDropEvent::Enter { .. }) => {
                    let _ = ventana.emit("importacion:arrastre", true);
                }
                WindowEvent::DragDrop(DragDropEvent::Leave) => {
                    let _ = ventana.emit("importacion:arrastre", false);
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::hub_estado,
            comandos::hub_responder,
            comandos::hub_revocar,
            comandos::hub_permitir_solicitudes,
            comandos::salud,
            comandos::reproductor_estado,
            comandos::reproductor_orden,
            comandos::registrar_ventana_no_visible,
            comandos::pistas_resumen,
            comandos::biblioteca_pistas,
            comandos::biblioteca_albumes,
            comandos::biblioteca_artistas,
            comandos::reproducir_lista,
            comandos::fijar_favorita,
            comandos::borrar_pista,
            comandos::mostrar_en_explorador,
            comandos::sorprendeme,
            comandos::duplicados_resumen,
            comandos::buscar_duplicados,
            comandos::purgar_duplicados,
            comandos::biblioteca_album,
            comandos::biblioteca_artista,
            comandos::playlists_listar,
            comandos::playlist,
            comandos::playlist_pistas,
            comandos::reproducir_playlist,
            comandos::crear_playlist,
            comandos::renombrar_playlist,
            comandos::borrar_playlist,
            comandos::playlists_de_pista,
            comandos::duplicar_playlist,
            comandos::vaciar_playlist,
            comandos::encolar_playlist,
            comandos::agregar_a_playlist,
            comandos::quitar_de_playlist,
            comandos::mover_en_playlist,
            comandos::anclar_playlist,
            comandos::crear_playlist_inteligente,
            comandos::editar_playlist_inteligente,
            comandos::regenerar_playlists_automaticas,
            comandos::letra_de_pista,
            comandos::ambiente_de_pista,
            comandos::forma_de_onda,
            comandos::abrir_minirreproductor,
            comandos::red_permisos,
            comandos::red_permitir,
            comandos::dejar_minirreproductor,
            comandos::apariencia,
            comandos::guardar_preferencia,
            comandos::ecualizador,
            comandos::preselecciones_ecualizador,
            comandos::carpeta_musica,
            comandos::ubicacion_musica,
            comandos::carpeta_musica_elegir,
            comandos::carpeta_musica_aplicar,
            comandos::politica_red,
            comandos::cambiar_politica_red,
            comandos::ajustes_ia,
            comandos::guardar_ajustes_ia,
            comandos::guardar_clave_ia,
            comandos::borrar_clave_ia,
            comandos::claves_servicios,
            comandos::conectar_acoustid,
            comandos::estado_conexion_acoustid,
            comandos::cancelar_conexion_acoustid,
            comandos::borrar_clave_servicio,
            comandos::inicio,
            comandos::perfil,
            comandos::perfil_cambiar_foto,
            comandos::resumen_escucha,
            comandos::exportar_resumen_escucha,
            comandos::movil_estado,
            comandos::movil_permitir,
            comandos::movil_emparejar,
            comandos::movil_telefonos,
            comandos::movil_quitar,
            comandos::copia_dispositivo_ejecutar,
            comandos::fiesta_estado,
            comandos::fiesta_karaoke,
            comandos::portapapeles_copiar,
            comandos::fiesta_encender,
            comandos::fiesta_regenerar_qr,
            comandos::fiesta_modo_automatico,
            comandos::fiesta_resolver_sugerencia,
            comandos::fiesta_turno_siguiente,
            comandos::fiesta_turno_quitar,
            comandos::importacion_progreso,
            comandos::importacion_cancelar,
            comandos::anadir_musica,
            comandos::qa_importar_carpeta,
            comandos::por_revisar_listar,
            comandos::por_revisar_contar,
            comandos::por_revisar_importar,
            comandos::por_revisar_mostrar,
            comandos::por_revisar_descartar,
            comandos::por_revisar_reintentar,
            comandos::completar_datos,
            comandos::datos_pista,
            comandos::editar_pista,
            comandos::datos_album,
            comandos::editar_album,
            comandos::copia_estado,
            comandos::copia_crear,
            comandos::copia_restaurar,
            comandos::copia_frecuencia,
            comandos::copia_frecuencia_estado,
            comandos::copia_elegir_carpeta,
            comandos::reiniciar,
            comandos::agregados_estado,
            comandos::agregado_instalar,
            comandos::actualizacion_buscar,
            comandos::actualizacion_instalar,
            comandos::agregado_quitar,
            comandos::gpu_detectada,
            comandos::karaoke_estado,
            comandos::karaoke_preparar,
            comandos::karaoke_preparar_favoritas,
            comandos::karaoke_preparar_playlist,
            comandos::karaoke_preparar_biblioteca,
            comandos::karaoke_pausar,
            comandos::karaoke_reanudar,
            comandos::karaoke_cancelar,
            comandos::karaoke_reintentar,
            comandos::karaoke_ajustes,
            comandos::karaoke_guardar,
            comandos::letras_estado,
            comandos::letras_pedir,
            comandos::letras_pedir_grupo,
            comandos::letras_cancelar,
            comandos::letras_pausar,
            comandos::letras_reintentar,
            comandos::letra_preparada,
            comandos::letra_corregir,
            comandos::letra_borrar,
            comandos::letras_elegir_modelo,
            comandos::modo_seguro_ajustes,
            comandos::modo_seguro_guardar,
            comandos::modo_seguro_tapadas,
            comandos::letra_pegar,
            comandos::almacenamiento_informe,
            comandos::almacenamiento_fijar_tope,
            comandos::almacenamiento_liberar,
            comandos::descubrir,
            comandos::dj_pedir,
            comandos::dj_sesion,
            comandos::dj_reproducir,
            comandos::dj_valorar,
            comandos::dj_regenerar,
            comandos::dj_descartar,
            comandos::dj_guardar,
            comandos::dj_eliminar,
            comandos::dj_historial_completo,
            comandos::dj_renombrar,
            comandos::mashup_estado,
            comandos::mashup_generar,
            comandos::mashup_variante,
            comandos::mashup_cancelar,
            comandos::mashup_vista,
            comandos::mashup_reproducir,
            comandos::radio_emisoras,
            comandos::radio_generar,
            comandos::radio_convertir,
            comandos::radio_canciones_para_emisora,
            comandos::radio_ajustar,
            comandos::radio_borrar,
            comandos::radio_sintonizar,
            comandos::radio_salir,
            comandos::radio_parrilla,
            comandos::radio_vivo_buscar,
            comandos::radio_vivo_favoritas,
            comandos::radio_vivo_favorita,
            comandos::radio_vivo_sintonizar,
            comandos::radio_guardar_titulo,
            comandos::radio_titulos_guardados,
            comandos::locutor_voces,
            comandos::locutor_probar,
            comandos::locutor_fijar_principal,
            comandos::locutor_instalar,
            comandos::locutor_quitar,
            comandos::locutor_preparar,
            comandos::reproductor_secciones,
            comandos::reproductor_sueno,
            comandos::letras_guardar_tarjeta,
            comandos::letras_traduccion_auto,
            comandos::letras_traduccion_cancelar,
            comandos::traduccion_motores,
            comandos::traduccion_elegir_motor,
            comandos::traduccion_elegir_destino,
            comandos::traduccion_cola,
            comandos::traduccion_pedir,
            comandos::traduccion_vaciar,
            comandos::traduccion_pausar,
            comandos::traduccion_reintentar,
            comandos::traduccion_idiomas,
            comandos::traduccion_borrar,
            comandos::versos_estado,
            comandos::versos_buscar,
            comandos::versos_temas,
            comandos::versos_de_tema,
            comandos::versos_emisora,
            comandos::estudio_estado,
            comandos::estudio_poner,
            comandos::estudio_probar,
            comandos::estudio_curva,
            comandos::estudio_mirar,
            comandos::estudio_medidores,
            comandos::estudio_guardar,
            comandos::estudio_olvidar,
            comandos::estudio_correccion,
            comandos::estudio_reglas,
            comandos::estudio_regla,
            comandos::estudio_estilos,
            comandos::versiones_pedir,
            comandos::versiones_canciones,
            comandos::versiones_original,
            comandos::creditos_pista,
            comandos::creditos_album,
            comandos::creditos_corregir,
            comandos::creditos_buscar,
            comandos::quien_canta,
            comandos::quien_canta_cola,
            comandos::quien_canta_pedir,
            comandos::quien_canta_cancelar,
            comandos::quien_canta_pausar,
            comandos::quien_canta_reintentar,
            comandos::quien_canta_corregir,
            comandos::versiones_listar,
            comandos::versiones_progreso,
            comandos::versiones_quitar,
            comandos::versiones_reintentar,
            comandos::mesa_metronomo,
            comandos::musico_estado,
            comandos::musico_pedir,
            comandos::musico_cancelar,
            comandos::musico_hoja,
            comandos::musico_parte,
            comandos::musico_corregir,
            comandos::musico_exportar,
            comandos::musico_exportar_texto,
            comandos::musico_exportar_pdf,
            comandos::concierto_artistas,
            comandos::concierto_armar,
            comandos::concierto_duraciones,
            comandos::concierto_empezar,
            comandos::concierto_cartel,
            comandos::concierto_guion,
            comandos::concierto_ir,
            comandos::concierto_publico,
            comandos::concierto_salir,
            comandos::concierto_listas,
            comandos::concierto_preparar,
            comandos::concierto_parar,
            comandos::concierto_preparando,
            comandos::concierto_banda,
            comandos::concierto_aire,
            comandos::concierto_guardar_banda,
            comandos::concierto_luces,
            comandos::mesa_abrir,
            comandos::mesa_cerrar,
            comandos::mesa_receta,
            comandos::mesa_tocar,
            comandos::mesa_buscar,
            comandos::mesa_estado,
            comandos::estudio_exportar,
            comandos::estudio_exportar_cancelar,
            comandos::suite_estado,
            comandos::suite_modelos_migrar,
            comandos::suite_puente,
            comandos::suite_llave,
            comandos::dj_conversar,
            comandos::dj_locutor,
            comandos::mashup_eliminar,
            comandos::mashup_exportar,
            comandos::mashup_progreso,
            comandos::mashup_reanudar,
            comandos::mashup_renombrar,
            comandos::mashup_a_biblioteca,
            comandos::aciegas_disponibles,
            comandos::aciegas_ronda,
            comandos::aciegas_iniciar,
            comandos::aciegas_jugar,
            comandos::aciegas_intentar,
            comandos::aciegas_fragmento
        ])
        .build(tauri::generate_context!())
        .expect("no se pudo arrancar la ventana de NB Sound");

    aplicacion.run(|app, evento| {
        // Cerrar no puede dejar audio sonando ni la sesión sin guardar.
        if let tauri::RunEvent::Exit = evento {
            cerrar_servicios(app);
        }
    });
    servicio_hub.unir();
}

/// Para el audio, guarda la sesión y se despide de los teléfonos y del Hub.
pub(crate) fn cerrar_servicios<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;
    if let Some(r) = app.try_state::<reproductor::Reproductor>() {
        r.cerrar();
    }
    // Los teléfonos dejan de ver el equipo en el acto, no al caducar mDNS.
    if let Some(e) = app.try_state::<Estado>() {
        e.enlace_hub.detener();
        e.movil.apagar();
        let _ = e.fiesta.apagar();
    }
}
