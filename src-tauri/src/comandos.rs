//! Los comandos del puente.
//!
//! Todos son `async` y devuelven [`NsResult`]: ni corren en el hilo de la ventana
//! ni devuelven cadenas como error.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use ts_rs::TS;

use crate::biblioteca::{self, PistaResumen};
use crate::cola::Repeticion;
use crate::error::{NsError, NsResult};
use crate::playlists;
use crate::reproductor::{Instantanea, Orden, Reproductor};
use crate::Estado;

/// Lo que responde el runtime cuando se le pregunta si está vivo.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct InformeDeSalud {
    pub version: String,
}

#[tauri::command]
pub async fn salud() -> NsResult<InformeDeSalud> {
    Ok(InformeDeSalud {
        version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

#[tauri::command]
pub async fn hub_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::enlace_hub::EstadoEnlaceHub> {
    let service = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || service.estado())
        .await
        .map_err(|_| NsError::Internal)?
}
#[tauri::command]
pub async fn hub_responder(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: String,
    permitir: bool,
) -> NsResult<()> {
    estado.enlace_hub.responder(&id, permitir).await?;
    crate::enlace_hub::notificar(&app);
    Ok(())
}
#[tauri::command]
pub async fn hub_revocar(app: AppHandle, estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let service = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || service.revocar())
        .await
        .map_err(|_| NsError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}
#[tauri::command]
pub async fn hub_permitir_solicitudes(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> NsResult<()> {
    let service = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || service.permitir_solicitudes())
        .await
        .map_err(|_| NsError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

// --- Reproductor ---------------------------------------------------------------

/// Una orden al reproductor, tal como la manda la interfaz.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(
    tag = "tipo",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OrdenReproductor {
    ReproducirPistas {
        #[ts(type = "number[]")]
        ids: Vec<i64>,
        desde: u32,
    },
    ReproducirPista {
        #[ts(type = "number")]
        id: i64,
    },
    ReproducirIndice {
        indice: u32,
    },
    PausarReanudar,
    Siguiente,
    Anterior,
    Buscar {
        segundos: f64,
    },
    Volumen {
        valor: f32,
    },
    Aleatorio {
        activo: bool,
    },
    /// `ninguno`, `todo` o `uno`.
    Repeticion {
        modo: String,
    },
    Agregar {
        #[ts(type = "number[]")]
        ids: Vec<i64>,
        justo_despues: bool,
    },
    Quitar {
        indice: u32,
    },
    Mover {
        desde: u32,
        hasta: u32,
    },
    Vaciar {
        salvo_la_actual: bool,
    },
    Normalizar {
        activo: bool,
    },
    Karaoke {
        activo: bool,
    },
    /// El botón de la barra: desactivado, solo esta canción, persistente.
    CiclarKaraoke,
    FijarKaraoke {
        estado: crate::modo_seguro::ajustes::EstadoModo,
    },
    CiclarModoSeguro,
    FijarModoSeguro {
        estado: crate::modo_seguro::ajustes::EstadoModo,
    },
    Ecualizador {
        ajustes: crate::reproductor::AjustesEcualizador,
    },
}

impl OrdenReproductor {
    fn traducir(self) -> NsResult<Orden> {
        Ok(match self {
            Self::ReproducirPistas { ids, desde } => Orden::ReproducirPistas {
                ids,
                desde: desde as usize,
            },
            Self::ReproducirPista { id } => Orden::ReproducirPista(id),
            Self::ReproducirIndice { indice } => Orden::ReproducirIndice(indice as usize),
            Self::PausarReanudar => Orden::PausarReanudar,
            Self::Siguiente => Orden::Siguiente,
            Self::Anterior => Orden::Anterior,
            Self::Buscar { segundos } if segundos.is_finite() => Orden::Buscar(segundos),
            Self::Volumen { valor } if valor.is_finite() => Orden::Volumen(valor),
            Self::Aleatorio { activo } => Orden::Aleatorio(activo),
            Self::Repeticion { modo } => {
                Orden::Repeticion(Repeticion::desde_texto(&modo).ok_or(NsError::PathNotAllowed)?)
            }
            Self::Agregar { ids, justo_despues } => Orden::Agregar { ids, justo_despues },
            Self::Quitar { indice } => Orden::Quitar(indice as usize),
            Self::Mover { desde, hasta } => Orden::Mover {
                desde: desde as usize,
                hasta: hasta as usize,
            },
            Self::Vaciar { salvo_la_actual } => Orden::Vaciar { salvo_la_actual },
            Self::Normalizar { activo } => Orden::Normalizar(activo),
            Self::Karaoke { activo } => Orden::Karaoke(activo),
            Self::CiclarKaraoke => Orden::CiclarKaraoke,
            Self::FijarKaraoke { estado } => Orden::FijarKaraoke(estado),
            Self::CiclarModoSeguro => Orden::CiclarModoSeguro,
            Self::FijarModoSeguro { estado } => Orden::FijarModoSeguro(estado),
            Self::Ecualizador { ajustes } => Orden::Ecualizador(ajustes),
            // Un número que no es un número no llega al motor.
            Self::Buscar { .. } | Self::Volumen { .. } => return Err(NsError::PathNotAllowed),
        })
    }
}

fn reproductor(app: &AppHandle) -> NsResult<tauri::State<'_, Reproductor>> {
    app.try_state::<Reproductor>()
        .ok_or(NsError::ComponentUnavailable)
}

/// Lo que suena y la cola. `None` mientras el reproductor arranca.
#[tauri::command]
pub async fn reproductor_estado(app: AppHandle) -> NsResult<Option<Instantanea>> {
    Ok(reproductor(&app)?.instantanea())
}

/// Manda una orden; el resultado llega como evento `reproductor:instantanea`.
#[tauri::command]
pub async fn reproductor_orden(app: AppHandle, orden: OrdenReproductor) -> NsResult<()> {
    reproductor(&app)?.enviar(orden.traducir()?);
    Ok(())
}

/// Cota: `biblioteca::MAX_RESUMENES` pistas por petición; la interfaz pide por tramos.
#[tauri::command]
pub async fn pistas_resumen(
    estado: tauri::State<'_, Estado>,
    ids: Vec<i64>,
) -> NsResult<Vec<PistaResumen>> {
    let db = estado.db.clone();
    tauri::async_runtime::spawn_blocking(move || biblioteca::resumenes(&db, &ids))
        .await
        .map_err(|_| NsError::Internal)?
}

// --- Biblioteca ------------------------------------------------------------------

/// Ejecuta una consulta de solo lectura fuera del hilo de la ventana.
async fn en_segundo_plano<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::db::BaseDeDatos) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let db = estado.db.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&db))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn biblioteca_pistas(
    estado: tauri::State<'_, Estado>,
    consulta: biblioteca::ConsultaPistas,
    desde: u32,
    limite: u32,
) -> NsResult<biblioteca::PaginaPistas> {
    en_segundo_plano(&estado, move |db| {
        biblioteca::pistas(db, &consulta, desde, limite)
    })
    .await
}

#[tauri::command]
pub async fn biblioteca_albumes(
    estado: tauri::State<'_, Estado>,
    consulta: biblioteca::ConsultaAlbumes,
    desde: u32,
    limite: u32,
) -> NsResult<biblioteca::PaginaAlbumes> {
    en_segundo_plano(&estado, move |db| {
        biblioteca::albumes(db, &consulta, desde, limite)
    })
    .await
}

#[tauri::command]
pub async fn biblioteca_artistas(
    estado: tauri::State<'_, Estado>,
    consulta: biblioteca::ConsultaArtistas,
    desde: u32,
    limite: u32,
) -> NsResult<biblioteca::PaginaArtistas> {
    en_segundo_plano(&estado, move |db| {
        biblioteca::artistas(db, &consulta, desde, limite)
    })
    .await
}

/// Reproduce una lista desde la canción elegida: la cola es la lista, recortada a
/// su alrededor si es enorme.
#[tauri::command]
pub async fn reproducir_lista(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    consulta: biblioteca::ConsultaPistas,
    indice: u32,
) -> NsResult<()> {
    let (ids, desde) = en_segundo_plano(&estado, move |db| {
        biblioteca::ids_para_cola(db, &consulta, indice)
    })
    .await?;
    reproductor(&app)?.enviar(Orden::ReproducirPistas {
        ids,
        desde: desde as usize,
    });
    Ok(())
}

#[tauri::command]
pub async fn fijar_favorita(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
    favorita: bool,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        biblioteca::fijar_favorita(db, pista_id, favorita)
    })
    .await
}

/// La carpeta de la música, si el usuario ya tiene una.
fn musica(db: &crate::db::BaseDeDatos) -> NsResult<Option<std::path::PathBuf>> {
    crate::reproductor::carpeta_musica(&*db.conexion()?)
}

/// Quita una pista de la biblioteca y, si se pide, manda su archivo a la papelera.
/// Si estaba en la cola, sale de ella.
#[tauri::command]
pub async fn borrar_pista(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    borrar_archivo: bool,
) -> NsResult<()> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::borrado::borrar_pista(
            db,
            &rutas,
            musica(db)?.as_deref(),
            id,
            borrar_archivo,
        )
    })
    .await?;
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::Purgar(id));
    }
    reparar_sesiones(&app, &estado).await;
    Ok(())
}

/// Las sesiones del DJ que perdieron una pista se reparan (sustituta o hueco
/// apuntado), y la que suena vuelve a leer sus pistas sin cortar lo que suena.
/// Un fallo aquí no deshace el borrado: queda apuntado y se reintenta al abrir.
async fn reparar_sesiones(app: &AppHandle, estado: &tauri::State<'_, Estado>) {
    let hechas = en_segundo_plano(estado, crate::dj::replanificacion::atender).await;
    match hechas {
        Ok(hechas) => {
            if let Ok(r) = reproductor(app) {
                for h in &hechas {
                    r.enviar(Orden::Dj(crate::reproductor::OrdenDj::Recargar(h.sesion)));
                }
            }
            if !hechas.is_empty() {
                estado.actuaciones.despertar();
            }
        }
        Err(e) => tracing::warn!(
            codigo = e.code(),
            "no se pudieron reparar las sesiones del DJ"
        ),
    }
}

/// Señala el archivo de una pista en el gestor de archivos del sistema. La ruta
/// no cruza el puente: la resuelve el runtime desde el id.
#[tauri::command]
pub async fn mostrar_en_explorador(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        let archivo = crate::catalogo::borrado::archivo_de(db, musica(db)?.as_deref(), pista_id)?;
        crate::explorador::mostrar(&archivo);
        Ok(())
    })
    .await
}

/// "Sorpréndeme": reproduce una canción elegida al azar
/// entre las que conviene redescubrir y devuelve cuál, para anunciarla. `None` si
/// no hay otra que la que suena.
#[tauri::command]
pub async fn sorprendeme(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> NsResult<Option<PistaResumen>> {
    let actual = reproductor(&app)?.instantanea().and_then(|i| i.pista_id);
    let db = estado.db.clone();
    let app_ = app.clone();
    let elegida =
        tauri::async_runtime::spawn_blocking(move || -> NsResult<Option<PistaResumen>> {
            let estado = app_.state::<Estado>();
            let Some(id) = estado.sorpresa.siguiente(&db, actual)? else {
                return Ok(None);
            };
            Ok(biblioteca::resumenes(&db, &[id])?.into_iter().next())
        })
        .await
        .map_err(|_| NsError::Internal)??;
    if let Some(p) = &elegida {
        reproductor(&app)?.enviar(Orden::ReproducirPista(p.id));
    }
    Ok(elegida)
}

/// Las copias que apartó la deduplicación (FDB-02).
#[tauri::command]
pub async fn duplicados_resumen(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::catalogo::borrado::ResumenDuplicados> {
    en_segundo_plano(&estado, crate::catalogo::borrado::duplicados).await
}

/// Busca copias en la biblioteca ya catalogada
/// y las aparta; devuelve cuántas. No borra nada.
#[tauri::command]
pub async fn buscar_duplicados(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    en_segundo_plano(&estado, crate::catalogo::duplicados::barrer_observables).await
}

/// Quita las copias apartadas y, si se pide, manda sus archivos a la papelera.
/// Devuelve cuántas se quitaron.
#[tauri::command]
pub async fn purgar_duplicados(
    estado: tauri::State<'_, Estado>,
    borrar_archivos: bool,
) -> NsResult<u32> {
    // Las apartadas no se ven ni se encolan: la cola no tiene nada que purgar.
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::borrado::limpiar_duplicados(
            db,
            &rutas,
            musica(db)?.as_deref(),
            borrar_archivos,
        )
    })
    .await
}

#[tauri::command]
pub async fn biblioteca_album(
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> NsResult<Option<biblioteca::AlbumResumen>> {
    en_segundo_plano(&estado, move |db| biblioteca::album(db, id)).await
}

#[tauri::command]
pub async fn biblioteca_artista(
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> NsResult<Option<biblioteca::ArtistaResumen>> {
    en_segundo_plano(&estado, move |db| biblioteca::artista(db, id)).await
}

// --- Playlists -------------------------------------------------------------------

/// Cota: `playlists::MAX_PLAYLISTS`; las del usuario son decenas y las automáticas
/// las genera la aplicación con un número fijo.
#[tauri::command]
pub async fn playlists_listar(
    estado: tauri::State<'_, Estado>,
    consulta: playlists::ConsultaPlaylists,
) -> NsResult<Vec<playlists::PlaylistResumen>> {
    en_segundo_plano(&estado, move |db| playlists::listar(db, &consulta)).await
}

#[tauri::command]
pub async fn playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> NsResult<Option<playlists::PlaylistResumen>> {
    en_segundo_plano(&estado, move |db| playlists::una(db, id)).await
}

#[tauri::command]
pub async fn playlist_pistas(
    estado: tauri::State<'_, Estado>,
    id: i64,
    desde: u32,
    limite: u32,
) -> NsResult<biblioteca::PaginaPistas> {
    en_segundo_plano(&estado, move |db| playlists::pistas(db, id, desde, limite)).await
}

#[tauri::command]
pub async fn reproducir_playlist(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    indice: u32,
) -> NsResult<()> {
    let ids = en_segundo_plano(&estado, move |db| playlists::ids(db, id)).await?;
    reproductor(&app)?.enviar(Orden::ReproducirPistas {
        ids,
        desde: indice as usize,
    });
    Ok(())
}

#[tauri::command]
pub async fn crear_playlist(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    descripcion: Option<String>,
) -> NsResult<i64> {
    en_segundo_plano(&estado, move |db| {
        playlists::crear(db, &nombre, descripcion.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn renombrar_playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
    nombre: String,
    descripcion: Option<String>,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        playlists::renombrar(db, id, &nombre, descripcion.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn borrar_playlist(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| playlists::borrar(db, id)).await
}

/// Cota: las playlists manuales del usuario, que son decenas.
#[tauri::command]
pub async fn playlists_de_pista(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<Vec<i64>> {
    en_segundo_plano(&estado, move |db| playlists::con_pista(db, pista_id)).await
}

/// Una copia manual de la playlist, con sus canciones; devuelve su `id`.
#[tauri::command]
pub async fn duplicar_playlist(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<i64> {
    en_segundo_plano(&estado, move |db| playlists::duplicar(db, id)).await
}

#[tauri::command]
pub async fn vaciar_playlist(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| playlists::vaciar(db, id)).await
}

/// Manda la playlist entera a la cola, al final o detrás de la que suena.
/// Devuelve cuántas canciones entraron.
#[tauri::command]
pub async fn encolar_playlist(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    justo_despues: bool,
) -> NsResult<u32> {
    let ids = en_segundo_plano(&estado, move |db| playlists::ids(db, id)).await?;
    let n = u32::try_from(ids.len()).unwrap_or(u32::MAX);
    if !ids.is_empty() {
        reproductor(&app)?.enviar(Orden::Agregar { ids, justo_despues });
    }
    Ok(n)
}

#[tauri::command]
pub async fn agregar_a_playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
    pistas: Vec<i64>,
) -> NsResult<u32> {
    en_segundo_plano(&estado, move |db| playlists::agregar(db, id, &pistas)).await
}

#[tauri::command]
pub async fn quitar_de_playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
    pista_id: i64,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| playlists::quitar(db, id, pista_id)).await
}

#[tauri::command]
pub async fn mover_en_playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
    desde: u32,
    hasta: u32,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        playlists::mover(db, id, desde as usize, hasta as usize)
    })
    .await
}

#[tauri::command]
pub async fn anclar_playlist(
    estado: tauri::State<'_, Estado>,
    id: i64,
    anclada: bool,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| playlists::anclar(db, id, anclada)).await
}

#[tauri::command]
pub async fn crear_playlist_inteligente(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    descripcion: Option<String>,
    regla: playlists::ReglaInteligente,
) -> NsResult<i64> {
    en_segundo_plano(&estado, move |db| {
        playlists::crear_inteligente(db, &nombre, descripcion.as_deref(), &regla)
    })
    .await
}

#[tauri::command]
pub async fn editar_playlist_inteligente(
    estado: tauri::State<'_, Estado>,
    id: i64,
    nombre: String,
    descripcion: Option<String>,
    regla: playlists::ReglaInteligente,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        playlists::editar_inteligente(db, id, &nombre, descripcion.as_deref(), &regla)
    })
    .await
}

#[tauri::command]
pub async fn regenerar_playlists_automaticas(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    en_segundo_plano(&estado, playlists::regenerar_automaticas).await
}

// --- Vista de reproducción ------------------------------------------------------

#[tauri::command]
pub async fn letra_de_pista(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<crate::letras::Letra> {
    en_segundo_plano(&estado, move |db| crate::letras::de_pista(db, pista_id)).await
}

/// El color del fondo de la vista de reproducción: el de la portada o, sin ella,
/// uno estable por pista.
#[tauri::command]
pub async fn ambiente_de_pista(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<crate::letras::Ambiente> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        let peticion = crate::portadas::Peticion {
            clase: crate::portadas::Clase::Pista,
            id: pista_id,
            tamano: Some(64),
        };
        let desde_portada = crate::portadas::servir(db, &rutas, peticion)
            .ok()
            .and_then(|(bytes, _)| image::load_from_memory(&bytes).ok())
            .and_then(|imagen| crate::letras::ambiente_de_imagen(&imagen));
        Ok(desde_portada
            .unwrap_or_else(|| crate::letras::ambiente_de_semilla(&format!("pista:{pista_id}"))))
    })
    .await
}

/// La forma de onda de una pista: mil picos de 0 a 255, o ninguno si aún
/// no se ha medido. Cota: `sonoridad::PICOS` (1.000 bytes).
#[tauri::command]
pub async fn forma_de_onda(estado: tauri::State<'_, Estado>, pista_id: i64) -> NsResult<Vec<u8>> {
    en_segundo_plano(&estado, move |db| crate::medicion::picos(db, pista_id)).await
}

/// Abre el minirreproductor flotante, o lo trae delante si ya está abierto.
///
/// La primera vez se crea la ventana; al cerrarla solo se esconde
/// ([`dejar_minirreproductor`]), y las siguientes aparece al instante: crearla
/// cada vez arrancaba un webview y la interfaz entera, y tardaba segundos.
#[tauri::command]
pub async fn abrir_minirreproductor(app: AppHandle) -> NsResult<()> {
    if let Some(v) = app.get_webview_window("mini") {
        let _ = v.show();
        let _ = v.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(&app, "mini", tauri::WebviewUrl::App("mini".into()))
        .title("NB Sound")
        .inner_size(440.0, 136.0)
        .resizable(false)
        .always_on_top(true)
        .decorations(false)
        .skip_taskbar(true)
        .build()
        .map(|_| ())
        .map_err(|_| {
            tracing::error!("no se pudo abrir el minirreproductor");
            NsError::Internal
        })
}

/// Esconde el minirreproductor; con `volver`, trae delante la ventana principal.
#[tauri::command]
pub async fn dejar_minirreproductor(app: AppHandle, volver: bool) -> NsResult<()> {
    if let Some(v) = app.get_webview_window("mini") {
        let _ = v.hide();
    }
    if volver {
        if let Some(v) = app.get_webview_window("main") {
            let _ = v.unminimize();
            let _ = v.show();
            let _ = v.set_focus();
        }
    }
    Ok(())
}

// --- Preferencias -------------------------------------------------------------------

#[tauri::command]
pub async fn apariencia(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::preferencias::Apariencia> {
    en_segundo_plano(&estado, crate::preferencias::apariencia).await
}

/// Cambia una preferencia de la lista de `preferencias.rs`; las demás se rechazan.
#[tauri::command]
pub async fn guardar_preferencia(
    app: tauri::AppHandle,
    estado: tauri::State<'_, Estado>,
    clave: String,
    valor: serde_json::Value,
) -> NsResult<()> {
    let es_idioma = clave == "idioma";
    en_segundo_plano(&estado, move |db| {
        crate::preferencias::guardar(db, &clave, &valor)
    })
    .await?;
    if es_idioma {
        crate::bandeja::actualizar(&app);
    }
    Ok(())
}

/// Una preselección del ecualizador, para pintar la lista.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PreseleccionEcualizador {
    pub nombre: String,
    pub preamp_db: f32,
    pub bandas_db: Vec<f32>,
}

/// El ecualizador como está guardado.
#[tauri::command]
pub async fn ecualizador(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::reproductor::AjustesEcualizador> {
    en_segundo_plano(&estado, |db| {
        crate::reproductor::leer_ecualizador(&*db.conexion()?)
    })
    .await
}

/// Cota: las 18 preselecciones de libVLC.
#[tauri::command]
pub async fn preselecciones_ecualizador() -> NsResult<Vec<PreseleccionEcualizador>> {
    Ok(crate::audio::ecualizador::PRESELECCIONES
        .iter()
        .map(|p| PreseleccionEcualizador {
            nombre: p.nombre.to_owned(),
            preamp_db: p.preamp_db,
            bandas_db: p.bandas_db.to_vec(),
        })
        .collect())
}

/// La carpeta de la música, para mostrarla en Ajustes. `None` si no hay.
#[tauri::command]
pub async fn carpeta_musica(estado: tauri::State<'_, Estado>) -> NsResult<Option<String>> {
    en_segundo_plano(&estado, |db| {
        Ok(crate::reproductor::carpeta_musica(&*db.conexion()?)?
            .map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}

/// Dónde vive tu música: la carpeta, cuántas canciones están en ella y si se
/// perdió o se encontró sola en otro sitio al arrancar.
#[tauri::command]
pub async fn ubicacion_musica(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::catalogo::ubicacion::UbicacionMusica> {
    en_segundo_plano(&estado, crate::catalogo::ubicacion::comprobar).await
}

/// "Cambiar" la carpeta de tu música: el selector nativo y lo que hay en la
/// elegida (cuántas canciones de la biblioteca ya están). No cambia nada todavía:
/// la elegida espera en el proceso a [`carpeta_musica_aplicar`]. `None` si se
/// cancela.
#[tauri::command]
pub async fn carpeta_musica_elegir(
    app: AppHandle,
) -> NsResult<Option<crate::catalogo::carpeta::RevisionCarpeta>> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(elegida) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Carpeta de tu música",
                "Your music folder",
                "Pasta da sua música",
            ))
            .blocking_pick_folder()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        let elegida = elegida.canonicalize().map_err(|_| NsError::FileNotFound)?;
        let estado = app.state::<Estado>();
        let actual = crate::reproductor::carpeta_musica(&*estado.db.conexion()?)?
            .map(|a| a.canonicalize().unwrap_or(a));
        let revision = crate::catalogo::carpeta::revisar(&estado.db, actual.as_deref(), &elegida)?;
        *estado
            .carpeta_propuesta
            .lock()
            .map_err(|_| NsError::Internal)? = Some(elegida);
        Ok(Some(revision))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Aplica la carpeta elegida: apuntando a ella (la música ya está allí) o, con
/// `mover`, llevando la biblioteca. Mientras mueve emite `carpeta:avance` con
/// `[hechas, total]`. Devuelve cuántos archivos movió.
#[tauri::command]
pub async fn carpeta_musica_aplicar(app: AppHandle, mover: bool) -> NsResult<u32> {
    use tauri::Emitter;
    tauri::async_runtime::spawn_blocking(move || {
        let estado = app.state::<Estado>();
        let elegida = estado
            .carpeta_propuesta
            .lock()
            .map_err(|_| NsError::Internal)?
            .take()
            .ok_or(NsError::InvalidInput)?;
        if !mover {
            crate::catalogo::carpeta::fijar(&estado.db, &elegida)?;
            return Ok(0);
        }
        let actual = crate::reproductor::carpeta_musica(&*estado.db.conexion()?)?
            .ok_or(NsError::InvalidInput)?;
        let actual = actual.canonicalize().unwrap_or(actual);
        let mut ultimo = std::time::Instant::now();
        crate::catalogo::carpeta::mover(&estado.db, &actual, &elegida, |hechas, total| {
            if hechas == total || ultimo.elapsed() >= std::time::Duration::from_millis(150) {
                ultimo = std::time::Instant::now();
                let _ = app.emit("carpeta:avance", [hechas, total]);
            }
        })
    })
    .await
    .map_err(|_| NsError::Internal)?
}

// --- Privacidad e inteligencia artificial ---------------------------------

/// La política de red que cumple la puerta ahora mismo.
#[tauri::command]
pub async fn politica_red(estado: tauri::State<'_, Estado>) -> NsResult<crate::net::PoliticaDeRed> {
    Ok(estado.red.politica())
}

/// Cambia el interruptor general o el de un servicio; rige desde la siguiente
/// petición.
#[tauri::command]
pub async fn cambiar_politica_red(
    estado: tauri::State<'_, Estado>,
    politica: crate::net::PoliticaDeRed,
) -> NsResult<()> {
    let red = std::sync::Arc::clone(&estado.red);
    en_segundo_plano(&estado, move |db| {
        crate::privacidad::cambiar_politica(db, &red, politica)
    })
    .await
}

#[tauri::command]
pub async fn ajustes_ia(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::privacidad::AjustesIa> {
    en_segundo_plano(&estado, crate::privacidad::ajustes_ia).await
}

#[tauri::command]
pub async fn guardar_ajustes_ia(
    estado: tauri::State<'_, Estado>,
    proveedor: crate::privacidad::ProveedorIa,
    modelo: String,
) -> NsResult<crate::privacidad::AjustesIa> {
    en_segundo_plano(&estado, move |db| {
        crate::privacidad::guardar_ia(db, proveedor, &modelo)?;
        crate::privacidad::ajustes_ia(db)
    })
    .await
}

/// Guarda la clave del proveedor en el llavero. Devuelve los ajustes, que solo
/// dicen si hay clave: la clave no vuelve.
#[tauri::command]
pub async fn guardar_clave_ia(
    estado: tauri::State<'_, Estado>,
    clave: String,
) -> NsResult<crate::privacidad::AjustesIa> {
    en_segundo_plano(&estado, move |db| {
        crate::privacidad::guardar_clave_ia(db, &clave)?;
        crate::privacidad::ajustes_ia(db)
    })
    .await
}

#[tauri::command]
pub async fn borrar_clave_ia(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::privacidad::AjustesIa> {
    en_segundo_plano(&estado, |db| {
        crate::privacidad::borrar_clave_ia(db)?;
        crate::privacidad::ajustes_ia(db)
    })
    .await
}

/// Qué claves de servicio hay en el llavero (leerlo puede tardar: fuera del hilo
/// de la ventana).
#[tauri::command]
pub async fn claves_servicios() -> NsResult<crate::privacidad::ClavesServicios> {
    tauri::async_runtime::spawn_blocking(crate::privacidad::claves_servicios)
        .await
        .map_err(|_| NsError::Internal)
}

/// Guarda la clave de un servicio en el llavero; la clave no vuelve.
#[tauri::command]
pub async fn guardar_clave_servicio(
    servicio: crate::privacidad::ServicioConClave,
    clave: String,
) -> NsResult<crate::privacidad::ClavesServicios> {
    if clave.chars().count() > 1_000 {
        return Err(NsError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        crate::privacidad::guardar_clave_servicio(servicio, &clave)?;
        Ok(crate::privacidad::claves_servicios())
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn borrar_clave_servicio(
    servicio: crate::privacidad::ServicioConClave,
) -> NsResult<crate::privacidad::ClavesServicios> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::privacidad::borrar_clave_servicio(servicio)?;
        Ok(crate::privacidad::claves_servicios())
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn inicio(estado: tauri::State<'_, Estado>) -> NsResult<crate::inicio::Inicio> {
    en_segundo_plano(&estado, crate::inicio::resumen).await
}

#[tauri::command]
pub async fn perfil(estado: tauri::State<'_, Estado>) -> NsResult<crate::perfil::Perfil> {
    en_segundo_plano(&estado, crate::perfil::perfil).await
}

/// Cambia la foto de perfil por una imagen elegida con el selector nativo.
/// Devuelve `false` si se canceló. La ruta no cruza el puente IPC.
#[tauri::command]
pub async fn perfil_cambiar_foto(app: AppHandle) -> NsResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let (db, rutas) = {
        let e = app.state::<Estado>();
        (e.db.clone(), e.rutas.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        let Some(archivo) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Elegir foto de perfil",
                "Choose profile picture",
                "Escolher foto de perfil",
            ))
            .add_filter(
                crate::idioma::t("Imágenes", "Images", "Imagens"),
                &["png", "jpg", "jpeg"],
            )
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::perfil::cambiar_foto(&db, &rutas.datos, &archivo)?;
        Ok(true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Resumen local de escucha por mes (`YYYY-MM`), año (`YYYY`) o `"todo"`.
#[tauri::command]
pub async fn resumen_escucha(
    estado: tauri::State<'_, Estado>,
    periodo: Option<String>,
) -> NsResult<crate::perfil::ResumenEscucha> {
    en_segundo_plano(&estado, move |db| {
        crate::perfil::resumen_escucha(db, periodo.as_deref())
    })
    .await
}

/// Exporta la tarjeta SVG del resumen de escucha donde elija el selector nativo.
/// Devuelve `false` si se canceló. La ruta no cruza el puente IPC.
#[tauri::command]
pub async fn exportar_resumen_escucha(app: AppHandle, periodo: Option<String>) -> NsResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let sufijo = periodo
            .as_deref()
            .filter(|p| !p.is_empty())
            .unwrap_or("todo");
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Exportar resumen de escucha",
                "Export listening summary",
                "Exportar resumo de escuta",
            ))
            .add_filter(
                crate::idioma::t("Tarjeta SVG", "SVG card", "Cartão SVG"),
                &["svg"],
            )
            .set_file_name(format!("nb-sound-resumen-{sufijo}.svg"))
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::perfil::exportar_tarjeta(&db, periodo.as_deref(), &destino)?;
        Ok(true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

// --- Dispositivos ------------------------------------------------------

/// Deja en el registro que la interfaz no pudo mostrar la ventana principal.
#[tauri::command]
pub async fn registrar_ventana_no_visible() -> NsResult<()> {
    tracing::error!("la interfaz no pudo mostrar la ventana principal");
    Ok(())
}

/// Ejecuta un trabajo con el servidor móvil fuera del hilo de la ventana: encender
/// espera a que escuche y, la primera vez, crea la identidad TLS.
async fn con_movil<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::movil::ServidorMovil) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let movil = std::sync::Arc::clone(&estado.movil);
    tauri::async_runtime::spawn_blocking(move || trabajo(&movil))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn movil_estado(estado: tauri::State<'_, Estado>) -> NsResult<crate::movil::EstadoMovil> {
    con_movil(&estado, |m| m.estado()).await
}

/// Si el cortafuegos del sistema deja pasar al teléfono y a la fiesta. No pide nada.
#[tauri::command]
pub async fn red_permisos() -> NsResult<crate::cortafuegos::PermisosRed> {
    tauri::async_runtime::spawn_blocking(crate::cortafuegos::comprobar)
        .await
        .map_err(|_| NsError::Internal)
}

/// Pide al sistema, con su ventana de administrador, que deje pasar al teléfono y a
/// la fiesta, y devuelve cómo queda.
#[tauri::command]
pub async fn red_permitir() -> NsResult<crate::cortafuegos::PermisosRed> {
    tauri::async_runtime::spawn_blocking(|| {
        let _ = crate::cortafuegos::pedir();
        crate::cortafuegos::comprobar()
    })
    .await
    .map_err(|_| NsError::Internal)
}

/// Permite o deja de permitir que los teléfonos se conecten, y lo recuerda para el
/// próximo arranque, como el interruptor.
#[tauri::command]
pub async fn movil_permitir(
    estado: tauri::State<'_, Estado>,
    activo: bool,
) -> NsResult<crate::movil::EstadoMovil> {
    let db = estado.db.clone();
    con_movil(&estado, move |m| {
        crate::preferencias::guardar(
            &db,
            "servidor_movil_al_arrancar",
            &serde_json::Value::Bool(activo),
        )?;
        if activo {
            m.encender()?;
        } else {
            m.apagar();
        }
        m.estado()
    })
    .await
}

/// Un QR nuevo para conectar un teléfono. Conectar uno es querer que se conecten:
/// el servidor queda encendido también en los próximos arranques.
#[tauri::command]
pub async fn movil_emparejar(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::movil::Emparejar> {
    let db = estado.db.clone();
    con_movil(&estado, move |m| {
        crate::preferencias::guardar(
            &db,
            "servidor_movil_al_arrancar",
            &serde_json::Value::Bool(true),
        )?;
        m.emparejar()
    })
    .await
}

/// Cota: `movil::MAX_DISPOSITIVOS`; cada emparejamiento lo hace una persona a mano.
#[tauri::command]
pub async fn movil_telefonos(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<crate::movil::Telefono>> {
    con_movil(&estado, |m| m.telefonos()).await
}

#[tauri::command]
pub async fn movil_quitar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    con_movil(&estado, move |m| m.quitar(id)).await
}

/// Copia música a una carpeta o dispositivo externo elegido con el selector
/// nativo. Devuelve `None` si el usuario cancela el selector. La ruta no
/// cruza el puente IPC.
#[tauri::command]
pub async fn copia_dispositivo_ejecutar(
    app: AppHandle,
    opciones: crate::copia_dispositivo::OpcionesCopiaDispositivo,
) -> NsResult<Option<crate::copia_dispositivo::ResumenCopiaDispositivo>> {
    use tauri_plugin_dialog::DialogExt;
    let (db, rutas) = {
        let e = app.state::<Estado>();
        (e.db.clone(), e.rutas.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Elegir carpeta del dispositivo externo",
                "Choose the external device folder",
                "Escolher a pasta do dispositivo externo",
            ))
            .blocking_pick_folder()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        crate::copia_dispositivo::copiar(&db, &rutas, &opciones, &destino).map(Some)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

// --- Modo fiesta (ADR-012) ----------------------------------------------

async fn con_fiesta<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::fiesta::ServidorFiesta) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let fiesta = std::sync::Arc::clone(&estado.fiesta);
    tauri::async_runtime::spawn_blocking(move || trabajo(&fiesta))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn fiesta_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, |f| f.estado()).await
}

#[tauri::command]
pub async fn fiesta_encender(
    estado: tauri::State<'_, Estado>,
    activo: bool,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(
        &estado,
        move |f| {
            if activo {
                f.encender()
            } else {
                f.apagar()
            }
        },
    )
    .await
}

#[tauri::command]
pub async fn fiesta_regenerar_qr(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, |f| f.regenerar_qr()).await
}

#[tauri::command]
pub async fn fiesta_modo_automatico(
    estado: tauri::State<'_, Estado>,
    activo: bool,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, move |f| f.fijar_automatico(activo)).await
}

#[tauri::command]
pub async fn fiesta_resolver_sugerencia(
    estado: tauri::State<'_, Estado>,
    id: u64,
    aceptar: bool,
    bloquear: bool,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, move |f| f.resolver(id, aceptar, bloquear)).await
}

// --- Importar ----------------------------------------------------------

#[tauri::command]
pub async fn importacion_progreso(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::catalogo::importacion::ProgresoImportacion> {
    Ok(estado.importador.progreso())
}

/// Para la importación en curso tras el archivo que se procesa; lo importado se queda.
#[tauri::command]
pub async fn importacion_cancelar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    estado.importador.cancelar();
    Ok(())
}

/// "Añadir música": el selector nativo de archivos o de carpeta, y lo elegido a
/// la cola. Las rutas no cruzan el puente: las elige el sistema y se quedan en
/// Rust.
#[tauri::command]
pub async fn anadir_musica(app: AppHandle, carpeta: bool) -> NsResult<u32> {
    use tauri_plugin_dialog::DialogExt;
    let elegidas = tauri::async_runtime::spawn_blocking(move || {
        let d = app.dialog().file().set_title(crate::idioma::t(
            "Añadir música",
            "Add music",
            "Adicionar música",
        ));
        let rutas: Vec<std::path::PathBuf> = if carpeta {
            d.blocking_pick_folder()
                .and_then(|f| f.into_path().ok())
                .into_iter()
                .collect()
        } else {
            d.add_filter("Audio", &crate::catalogo::canalizacion::EXTENSIONES)
                .blocking_pick_files()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|f| f.into_path().ok())
                .collect()
        };
        (app, rutas)
    })
    .await
    .map_err(|_| NsError::Internal)?;
    let (app, rutas) = elegidas;
    let n = rutas.len() as u32;
    if n > 0 {
        app.state::<Estado>().importador.importar(rutas);
    }
    Ok(n)
}

fn carpeta_de_fuentes_qa(base: &Path, ruta: &Path) -> NsResult<PathBuf> {
    let fuentes = base
        .join("catalogacion/fuentes")
        .canonicalize()
        .map_err(|_| NsError::PathNotAllowed)?;
    let carpeta = ruta.canonicalize().map_err(|_| NsError::PathNotAllowed)?;
    if !carpeta.is_dir() || !carpeta.starts_with(&fuentes) {
        return Err(NsError::PathNotAllowed);
    }
    Ok(carpeta)
}

/// Entrada del arnés de catalogación. No existe para el producto: exige el
/// directorio de pruebas y una bandera de QA, y solo acepta fuentes dentro de él.
#[tauri::command]
pub async fn qa_importar_carpeta(estado: tauri::State<'_, Estado>, ruta: String) -> NsResult<u32> {
    let Some(base) = std::env::var_os(crate::paths::TEST_DIR_ENV) else {
        return Err(NsError::PathNotAllowed);
    };
    if std::env::var("NB_QA_PERMITIR_IMPORTACION").as_deref() != Ok("1") {
        return Err(NsError::PathNotAllowed);
    }
    let base = PathBuf::from(base);
    let pedida = Path::new(&ruta)
        .canonicalize()
        .map_err(|_| NsError::PathNotAllowed)?;
    let carpeta = carpeta_de_fuentes_qa(&base, &pedida)?;
    let archivos = crate::catalogo::importacion::expandir(std::slice::from_ref(&carpeta));
    if archivos.is_empty() {
        return Err(NsError::InvalidInput);
    }
    estado.importador.importar(vec![carpeta]);
    Ok(archivos.len() as u32)
}

// --- Por revisar -----------------------------------------------------

/// Cota: `catalogo::por_revisar::MAX_PENDIENTES`.
#[tauri::command]
pub async fn por_revisar_listar(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<crate::catalogo::por_revisar::Pendiente>> {
    en_segundo_plano(&estado, crate::catalogo::por_revisar::listar).await
}

#[tauri::command]
pub async fn por_revisar_contar(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    en_segundo_plano(&estado, crate::catalogo::por_revisar::contar).await
}

/// Importa uno: tal como está, o con el candidato elegido.
#[tauri::command]
pub async fn por_revisar_importar(
    estado: tauri::State<'_, Estado>,
    id: i64,
    candidato: Option<u32>,
) -> NsResult<i64> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| {
            crate::catalogo::por_revisar::importar(e, id, candidato.map(|c| c as usize))
        })
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Señala el archivo de un pendiente en el gestor de archivos del sistema.
#[tauri::command]
pub async fn por_revisar_mostrar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        crate::explorador::mostrar(&crate::catalogo::por_revisar::archivo(db, id)?);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn por_revisar_descartar(
    estado: tauri::State<'_, Estado>,
    ids: Vec<i64>,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        for id in &ids {
            crate::catalogo::por_revisar::descartar(db, *id)?;
        }
        Ok(())
    })
    .await
}

// --- Actualizaciones de la aplicación -----------------------------------

/// Pulsar "Buscar actualizaciones" es el consentimiento del servicio, como
/// "Instalar" lo es de los agregados; con la conexión general apagada no sale
/// nada. Nunca se busca sin que el usuario lo pida.
async fn consentir_actualizaciones(app: &AppHandle) -> NsResult<std::sync::Arc<crate::net::Red>> {
    let (db, red) = {
        let e = app.state::<Estado>();
        (e.db.clone(), std::sync::Arc::clone(&e.red))
    };
    let mut politica = red.politica();
    if !politica.general {
        return Err(NsError::NetworkDisabled);
    }
    if politica
        .servicios
        .insert(crate::net::Servicio::Actualizaciones)
    {
        let r = std::sync::Arc::clone(&red);
        tauri::async_runtime::spawn_blocking(move || {
            crate::privacidad::cambiar_politica(&db, &r, politica)
        })
        .await
        .map_err(|_| NsError::Internal)??;
    }
    Ok(red)
}

/// La versión publicada más nueva que la instalada, si la hay.
#[tauri::command]
pub async fn actualizacion_buscar(app: AppHandle) -> NsResult<Option<crate::net::Actualizacion>> {
    let red = consentir_actualizaciones(&app).await?;
    crate::net::buscar_actualizacion(&app, &red).await
}

/// Instala la versión más nueva y reinicia la aplicación con ella.
#[tauri::command]
pub async fn actualizacion_instalar(app: AppHandle) -> NsResult<()> {
    let red = consentir_actualizaciones(&app).await?;
    if crate::net::instalar_actualizacion(&app, &red).await? {
        app.restart();
    }
    Ok(())
}

// --- Agregados ----------------------------------------------------------------

/// Cota: los cuatro agregados del catálogo compilado (`agregados::CATALOGO`).
#[tauri::command]
pub async fn agregados_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<crate::agregados::EstadoAgregado>> {
    Ok(estado.agregados.estado(&estado.rutas))
}

/// Instala un agregado en segundo plano; el progreso llega con el evento
/// `agregados:cambio`. Pulsar "Instalar", con el tamaño y el origen a la vista,
/// es el consentimiento del servicio de agregados; con la conexión general
/// apagada no sale nada.
#[tauri::command]
pub async fn agregado_instalar(app: AppHandle, id: crate::agregados::IdAgregado) -> NsResult<()> {
    use tauri::Emitter;
    let (db, rutas, red, gestor) = {
        let e = app.state::<Estado>();
        (
            e.db.clone(),
            e.rutas.clone(),
            std::sync::Arc::clone(&e.red),
            e.agregados.clone(),
        )
    };
    let mut politica = red.politica();
    if !politica.general {
        return Err(NsError::NetworkDisabled);
    }
    if politica.servicios.insert(crate::net::Servicio::Agregados) {
        let r = std::sync::Arc::clone(&red);
        tauri::async_runtime::spawn_blocking(move || {
            crate::privacidad::cambiar_politica(&db, &r, politica)
        })
        .await
        .map_err(|_| NsError::Internal)??;
    }
    let karaoke = app.state::<Estado>().karaoke.clone();
    let letras = app.state::<Estado>().letras.clone();
    let (db_dj, rutas_dj) = (app.state::<Estado>().db.clone(), rutas.clone());
    gestor.instalar(rutas, red, id, move || {
        // Un modelo de letras recién instalado queda activo si no había otro, y
        // la cola que lo esperaba empieza.
        if crate::inteligencia_lirica::modelos::ModeloWhisper::desde_agregado(id).is_some() {
            let _ = crate::inteligencia_lirica::modelos::al_instalar(&db_dj, &rutas_dj, id);
            letras.despertar();
            let _ = app.emit("letras:cambio", ());
        }
        let _ = app.emit("agregados:cambio", ());
        // Recién instalado el modelo de texto, sus vectores se calculan ya.
        if id == crate::agregados::IdAgregado::TextoDj {
            crate::dj::embeddings::precalentar(rutas_dj.clone(), db_dj.clone());
        }
        // Recién instalado, la cola del karaoke puede empezar sin esperar.
        if id == crate::agregados::IdAgregado::Karaoke {
            karaoke.despertar();
        }
    })
}

/// La GPU que aprovecharía el agregado de aceleración, para recomendarlo con su
/// motivo. Leer `/proc` es rápido, pero no en el hilo de la ventana.
#[tauri::command]
pub async fn gpu_detectada() -> NsResult<Option<crate::gpu::Gpu>> {
    tauri::async_runtime::spawn_blocking(crate::gpu::detectar)
        .await
        .map_err(|_| NsError::Internal)
}

/// Cota: los cuatro agregados del catálogo compilado (`agregados::CATALOGO`).
#[tauri::command]
pub async fn agregado_quitar(
    estado: tauri::State<'_, Estado>,
    id: crate::agregados::IdAgregado,
) -> NsResult<Vec<crate::agregados::EstadoAgregado>> {
    let (rutas, gestor) = (estado.rutas.clone(), estado.agregados.clone());
    tauri::async_runtime::spawn_blocking(move || {
        crate::agregados::quitar(&rutas, id)?;
        Ok(gestor.estado(&rutas))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

// --- Karaoke ---------------------------------------------------------

/// Lo que necesita el micrófono para decidir qué ofrecer.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoKaraoke {
    /// El agregado está instalado y puede preparar instrumentales.
    pub instalado: bool,
    /// Hay archivo publicado que instalar.
    pub publicado: bool,
    #[ts(type = "number")]
    pub bytes: u64,
    pub preparando: Option<crate::karaoke::Preparando>,
    /// Cuántas esperan en la cola.
    pub pendientes: u32,
    /// Las primeras de la cola, en el orden en que se prepararán (la que se está
    /// separando, primero): la consola decía "Preparando otra canción · 40 %" sin
    /// decir cuál. Como mucho `CABEZA_COLA_KARAOKE`.
    pub cola: Vec<EnColaKaraoke>,
    /// Las que no se pudieron preparar: antes desaparecían de la cola sin más, y
    /// parecía que estaban listas.
    pub fallidas: u32,
    /// La cola está en pausa: lo pendiente espera hasta reanudar.
    pub pausada: bool,
}

/// Cuántas canciones de la cola enseña la consola.
const CABEZA_COLA_KARAOKE: u32 = 6;

/// Una canción en la cola del karaoke.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EnColaKaraoke {
    #[ts(type = "number")]
    pub pista: i64,
    pub titulo: String,
    pub artista: String,
    pub tiene_portada: bool,
}

#[tauri::command]
pub async fn karaoke_estado(estado: tauri::State<'_, Estado>) -> NsResult<EstadoKaraoke> {
    let (rutas, preparando) = (estado.rutas.clone(), estado.karaoke.preparando());
    en_segundo_plano(&estado, move |db| {
        let pendientes: u32 = db
            .conexion()?
            .query_row(
                "SELECT count(*) FROM stems WHERE estado IN ('pendiente', 'separando')",
                [],
                |f| f.get(0),
            )
            .map_err(|_| NsError::StorageFailure)?;
        let conn = db.conexion()?;
        let fallidas: u32 = conn
            .query_row(
                "SELECT count(*) FROM stems WHERE estado = 'fallida'",
                [],
                |f| f.get(0),
            )
            .map_err(|_| NsError::StorageFailure)?;
        // El mismo orden que `karaoke::siguiente`.
        let mut s = conn
            .prepare(
                "SELECT s.pista_id, p.titulo, coalesce(p.artista_nombre, ''),
                        coalesce(p.portada_id, a.portada_id) IS NOT NULL
                   FROM stems s JOIN pistas p ON p.id = s.pista_id
                   LEFT JOIN albumes a ON a.id = p.album_id
                  WHERE s.estado IN ('pendiente', 'separando')
                  ORDER BY s.estado = 'separando' DESC, s.solicitada_en, s.pista_id
                  LIMIT ?1",
            )
            .map_err(|_| NsError::StorageFailure)?;
        let cola = s
            .query_map([CABEZA_COLA_KARAOKE], |f| {
                Ok(EnColaKaraoke {
                    pista: f.get(0)?,
                    titulo: f.get(1)?,
                    artista: f.get(2)?,
                    tiene_portada: f.get(3)?,
                })
            })
            .map_err(|_| NsError::StorageFailure)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|_| NsError::StorageFailure)?;
        let e = crate::agregados::entrada(crate::agregados::IdAgregado::Karaoke)?;
        Ok(EstadoKaraoke {
            instalado: crate::karaoke::modelo_instalado(&rutas).is_some(),
            publicado: e.publicada(),
            bytes: e.bytes,
            preparando,
            pendientes,
            cola,
            fallidas,
            pausada: crate::karaoke::pausada(db)?,
        })
    })
    .await
}

/// "Preparar mis favoritas": las favoritas sin instrumental, a la cola. Devuelve
/// cuántas entraron.
#[tauri::command]
pub async fn karaoke_preparar_favoritas(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    let karaoke = estado.karaoke.clone();
    let n = en_segundo_plano(&estado, crate::karaoke::pedir_favoritas).await?;
    karaoke.despertar();
    Ok(n)
}

/// "Preparar toda la biblioteca": todas las pistas sin instrumental, a la
/// cola. La consola lo confirma antes. Devuelve cuántas entraron.
#[tauri::command]
pub async fn karaoke_preparar_biblioteca(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    let karaoke = estado.karaoke.clone();
    let n = en_segundo_plano(&estado, crate::karaoke::pedir_biblioteca).await?;
    karaoke.despertar();
    Ok(n)
}

/// Pausa la cola del karaoke; la pista en curso vuelve a esperar su turno.
#[tauri::command]
pub async fn karaoke_pausar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let karaoke = estado.karaoke.clone();
    en_segundo_plano(&estado, move |db| karaoke.pausar(db, true)).await
}

#[tauri::command]
pub async fn karaoke_reanudar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let karaoke = estado.karaoke.clone();
    en_segundo_plano(&estado, move |db| karaoke.pausar(db, false)).await
}

/// Vacía la cola del karaoke y corta la pista en curso; lo listo se queda.
#[tauri::command]
pub async fn karaoke_cancelar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let karaoke = estado.karaoke.clone();
    en_segundo_plano(&estado, move |db| karaoke.cancelar(db)).await
}

/// Las fallidas vuelven a la cola desde cero.
#[tauri::command]
pub async fn karaoke_reintentar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let karaoke = estado.karaoke.clone();
    en_segundo_plano(&estado, crate::karaoke::reintentar_fallidas).await?;
    karaoke.despertar();
    Ok(())
}

/// "Preparar una playlist": sus pistas sin instrumental, a la cola. Devuelve
/// cuántas entraron.
#[tauri::command]
pub async fn karaoke_preparar_playlist(
    estado: tauri::State<'_, Estado>,
    playlist: i64,
) -> NsResult<u32> {
    let karaoke = estado.karaoke.clone();
    let n = en_segundo_plano(&estado, move |db| {
        crate::karaoke::pedir_playlist(db, playlist)
    })
    .await?;
    karaoke.despertar();
    Ok(n)
}

/// Pone pistas en la cola del karaoke: la que suena al pulsar el micrófono, o
/// "Preparar mis favoritas". Se preparan mientras suena el original.
#[tauri::command]
pub async fn karaoke_preparar(estado: tauri::State<'_, Estado>, pistas: Vec<i64>) -> NsResult<()> {
    if pistas.len() > 10_000 {
        return Err(NsError::InvalidInput);
    }
    let karaoke = estado.karaoke.clone();
    en_segundo_plano(&estado, move |db| crate::karaoke::pedir(db, &pistas)).await?;
    karaoke.despertar();
    Ok(())
}

// --- Letras (ADR-020) -------------------------------------------------------

/// Un modelo de letras tal como lo ve Ajustes y la consola.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ModeloLetras {
    pub modelo: crate::inteligencia_lirica::modelos::ModeloWhisper,
    pub instalado: bool,
    pub activo: bool,
    #[ts(type = "number")]
    pub bytes: u64,
}

/// Una canción en la cola de letras.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EnColaLetras {
    #[ts(type = "number")]
    pub pista: i64,
    pub titulo: String,
    pub artista: String,
    pub tiene_portada: bool,
    pub operacion: crate::inteligencia_lirica::servicio::Operacion,
}

/// Lo que necesita la consola de Letras.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoLetras {
    /// Cota: los cuatro modelos del catálogo.
    pub modelos: Vec<ModeloLetras>,
    pub preparando: Option<crate::inteligencia_lirica::servicio::PreparandoLetra>,
    pub pausada: bool,
    pub pendientes: u32,
    pub fallidas: u32,
    pub listas: u32,
    pub instrumentales: u32,
    /// Las primeras de la cola, la que se prepara primero. Cota:
    /// `CABEZA_COLA_LETRAS`.
    pub cola: Vec<EnColaLetras>,
    /// Cuántas letras hizo cada modelo, para rehacer en lote las de uno.
    /// Cota: los modelos del catálogo.
    pub por_modelo: Vec<LetrasDeModelo>,
}

/// Cuántas letras preparadas hay de un modelo.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LetrasDeModelo {
    pub modelo: crate::inteligencia_lirica::modelos::ModeloWhisper,
    pub pistas: u32,
}

/// Cuántas canciones de la cola enseña la consola.
const CABEZA_COLA_LETRAS: u32 = 6;

/// Cuántas pistas se piden de una vez; la interfaz no manda más.
const MAX_PISTAS_LETRAS: usize = 10_000;

#[tauri::command]
pub async fn letras_estado(estado: tauri::State<'_, Estado>) -> NsResult<EstadoLetras> {
    use crate::inteligencia_lirica::{modelos, servicio};
    let (rutas, preparando) = (estado.rutas.clone(), estado.letras.preparando());
    en_segundo_plano(&estado, move |db| {
        let activo = modelos::activo(db, &rutas)?.map(|(m, _)| m);
        let lista_modelos = modelos::ModeloWhisper::TODOS
            .iter()
            .map(|m| {
                let bytes = crate::agregados::entrada(m.agregado()).map_or(0, |e| e.bytes);
                ModeloLetras {
                    modelo: *m,
                    instalado: crate::agregados::instalado(&rutas, m.agregado()).is_some(),
                    activo: activo == Some(*m),
                    bytes,
                }
            })
            .collect();
        let conn = db.conexion()?;
        let contar = |estados: &str| -> NsResult<u32> {
            conn.query_row(
                &format!("SELECT count(*) FROM letras_preparacion WHERE estado IN ({estados})"),
                [],
                |f| f.get(0),
            )
            .map_err(|_| NsError::StorageFailure)
        };
        let pendientes = contar("'pendiente', 'preparando'")?;
        let fallidas = contar("'fallida'")?;
        let instrumentales = contar("'instrumental'")?;
        let listas: u32 = conn
            .query_row("SELECT count(*) FROM letras_tiempos", [], |f| f.get(0))
            .map_err(|_| NsError::StorageFailure)?;
        // El mismo orden que la cola.
        let mut s = conn
            .prepare(
                "SELECT l.pista_id, p.titulo, coalesce(p.artista_nombre, ''),
                        coalesce(p.portada_id, a.portada_id) IS NOT NULL, l.operacion
                   FROM letras_preparacion l JOIN pistas p ON p.id = l.pista_id
                   LEFT JOIN albumes a ON a.id = p.album_id
                  WHERE l.estado IN ('pendiente', 'preparando')
                  ORDER BY l.estado = 'preparando' DESC, l.solicitada_en, l.pista_id
                  LIMIT ?1",
            )
            .map_err(|_| NsError::StorageFailure)?;
        let cola = s
            .query_map([CABEZA_COLA_LETRAS], |f| {
                let op: String = f.get(4)?;
                Ok(EnColaLetras {
                    pista: f.get(0)?,
                    titulo: f.get(1)?,
                    artista: f.get(2)?,
                    tiene_portada: f.get(3)?,
                    operacion: servicio::Operacion::desde_clave(&op),
                })
            })
            .map_err(|_| NsError::StorageFailure)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|_| NsError::StorageFailure)?;
        Ok(EstadoLetras {
            modelos: lista_modelos,
            preparando,
            pausada: servicio::pausada(db)?,
            pendientes,
            fallidas,
            listas,
            instrumentales,
            cola,
            por_modelo: servicio::por_modelo(&conn)?
                .into_iter()
                .map(|(modelo, pistas)| LetrasDeModelo { modelo, pistas })
                .collect(),
        })
    })
    .await
}

/// Pide preparar (o rehacer) la letra de unas pistas. Devuelve cuántas
/// entraron en la cola.
#[tauri::command]
pub async fn letras_pedir(
    estado: tauri::State<'_, Estado>,
    pistas: Vec<i64>,
    operacion: crate::inteligencia_lirica::servicio::Operacion,
) -> NsResult<u32> {
    if pistas.len() > MAX_PISTAS_LETRAS {
        return Err(NsError::InvalidInput);
    }
    let letras = estado.letras.clone();
    let n = en_segundo_plano(&estado, move |db| {
        crate::inteligencia_lirica::servicio::pedir(db, &pistas, operacion)
    })
    .await?;
    letras.despertar();
    Ok(n)
}

/// `favoritas`, `biblioteca` o una playlist: lo que no tiene letra por palabra.
/// `modelo`: rehacer todo lo que preparó ese modelo, también lo que ya está por
/// palabra, con el modelo activo.
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(
    tag = "tipo",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GrupoLetras {
    Favoritas,
    Biblioteca,
    Playlist {
        #[ts(type = "number")]
        id: i64,
    },
    Modelo {
        modelo: crate::inteligencia_lirica::modelos::ModeloWhisper,
    },
}

#[tauri::command]
pub async fn letras_pedir_grupo(
    estado: tauri::State<'_, Estado>,
    grupo: GrupoLetras,
) -> NsResult<u32> {
    use crate::inteligencia_lirica::servicio;
    let letras = estado.letras.clone();
    let n = en_segundo_plano(&estado, move |db| match grupo {
        GrupoLetras::Favoritas => servicio::pedir_favoritas(db),
        GrupoLetras::Biblioteca => servicio::pedir_biblioteca(db),
        GrupoLetras::Playlist { id } => servicio::pedir_playlist(db, id),
        GrupoLetras::Modelo { modelo } => servicio::pedir_modelo(db, modelo),
    })
    .await?;
    letras.despertar();
    Ok(n)
}

/// Quita de la cola una pista, o todo lo pendiente con `None`.
#[tauri::command]
pub async fn letras_cancelar(estado: tauri::State<'_, Estado>, pista: Option<i64>) -> NsResult<()> {
    let letras = estado.letras.clone();
    en_segundo_plano(&estado, move |db| letras.cancelar(db, pista)).await
}

#[tauri::command]
pub async fn letras_pausar(estado: tauri::State<'_, Estado>, pausar: bool) -> NsResult<()> {
    let letras = estado.letras.clone();
    en_segundo_plano(&estado, move |db| letras.pausar(db, pausar)).await
}

#[tauri::command]
pub async fn letras_reintentar(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    let letras = estado.letras.clone();
    let n = en_segundo_plano(
        &estado,
        crate::inteligencia_lirica::servicio::reintentar_fallidas,
    )
    .await?;
    letras.despertar();
    Ok(n)
}

/// La letra preparada de una pista, con sus tiempos, o `None`.
#[tauri::command]
pub async fn letra_preparada(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<Option<crate::inteligencia_lirica::modelo::LetraPreparada>> {
    en_segundo_plano(&estado, move |db| {
        crate::inteligencia_lirica::almacen::de_pista(db, pista_id)
    })
    .await
}

/// Guarda la corrección de la persona y vuelve a filtrar lo que suena.
/// Cota: `modelo::MAX_LINEAS` líneas, validadas al guardar.
#[tauri::command]
pub async fn letra_corregir(
    app: AppHandle,
    pista_id: i64,
    lineas: Vec<crate::inteligencia_lirica::modelo::LineaTemporizada>,
) -> NsResult<()> {
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::inteligencia_lirica::almacen::corregir(&db, pista_id, lineas)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::LetraLista(pista_id));
    }
    Ok(())
}

/// Guarda una letra pegada (texto plano o LRC) y la pone a sincronizar por
/// palabra con el modelo activo, respetando su texto. Cota: el texto,
/// `almacen::MAX_LETRA_PEGADA` bytes.
#[tauri::command]
pub async fn letra_pegar(
    app: AppHandle,
    pista_id: i64,
    texto: String,
    formato: crate::inteligencia_lirica::almacen::FormatoLetra,
) -> NsResult<()> {
    use crate::inteligencia_lirica::{almacen, servicio};
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let con_tiempos = almacen::pegar_texto(&db, pista_id, &texto, formato)?;
        let op = if con_tiempos {
            servicio::Operacion::Refinar
        } else {
            servicio::Operacion::Sincronizar
        };
        servicio::pedir(&db, &[pista_id], op)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    app.state::<Estado>().letras.despertar();
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::LetraLista(pista_id));
    }
    Ok(())
}

/// Borra lo preparado de una pista; la letra del proveedor sigue.
#[tauri::command]
pub async fn letra_borrar(app: AppHandle, pista_id: i64) -> NsResult<()> {
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::inteligencia_lirica::almacen::borrar(&db, pista_id)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::LetraLista(pista_id));
    }
    Ok(())
}

/// Elige el modelo activo. Lo ya preparado no se rehace.
#[tauri::command]
pub async fn letras_elegir_modelo(
    estado: tauri::State<'_, Estado>,
    modelo: crate::inteligencia_lirica::modelos::ModeloWhisper,
) -> NsResult<()> {
    let rutas = estado.rutas.clone();
    let letras = estado.letras.clone();
    en_segundo_plano(&estado, move |db| {
        if crate::agregados::instalado(&rutas, modelo.agregado()).is_none() {
            return Err(NsError::InvalidInput);
        }
        crate::inteligencia_lirica::modelos::elegir(db, Some(modelo))
    })
    .await?;
    letras.despertar();
    Ok(())
}

// --- Modo seguro y karaoke: ajustes -------------------------------------------

#[tauri::command]
pub async fn modo_seguro_ajustes(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::modo_seguro::ajustes::AjustesModoSeguro> {
    en_segundo_plano(&estado, crate::modo_seguro::ajustes::leer_seguro).await
}

/// Qué palabras de cada línea oculta la vista de letras con el Modo seguro.
/// Cota: `modo_seguro::MAX_LINEAS_TAPADAS` líneas de entrada y de salida, y
/// `MAX_PALABRAS_POR_LINEA` índices por línea.
#[tauri::command]
pub async fn modo_seguro_tapadas(
    estado: tauri::State<'_, Estado>,
    mut lineas: Vec<String>,
) -> NsResult<Vec<Vec<u16>>> {
    lineas.truncate(crate::modo_seguro::MAX_LINEAS_TAPADAS);
    en_segundo_plano(&estado, move |db| {
        let a = crate::modo_seguro::ajustes::leer_seguro(db)?;
        Ok(crate::modo_seguro::tapadas_en_lineas(&a, &lineas))
    })
    .await
}

/// Guarda los ajustes (validados) y los aplica a lo que suena. Devuelve lo que
/// quedó guardado. Cota de sus listas: `ajustes::MAX_EXPRESIONES`.
#[tauri::command]
pub async fn modo_seguro_guardar(
    app: AppHandle,
    ajustes: crate::modo_seguro::ajustes::AjustesModoSeguro,
) -> NsResult<crate::modo_seguro::ajustes::AjustesModoSeguro> {
    let db = app.state::<Estado>().db.clone();
    let g = tauri::async_runtime::spawn_blocking(move || {
        crate::modo_seguro::ajustes::guardar_seguro(&db, ajustes)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::AjustesModoSeguro(g.clone()));
    }
    Ok(g)
}

#[tauri::command]
pub async fn karaoke_ajustes(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::modo_seguro::ajustes::AjustesKaraoke> {
    en_segundo_plano(&estado, crate::modo_seguro::ajustes::leer_karaoke).await
}

#[tauri::command]
pub async fn karaoke_guardar(
    app: AppHandle,
    ajustes: crate::modo_seguro::ajustes::AjustesKaraoke,
) -> NsResult<crate::modo_seguro::ajustes::AjustesKaraoke> {
    let db = app.state::<Estado>().db.clone();
    let g = tauri::async_runtime::spawn_blocking(move || {
        crate::modo_seguro::ajustes::guardar_karaoke(&db, ajustes)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    if let Ok(r) = reproductor(&app) {
        r.enviar(Orden::AjustesKaraoke(g.clone()));
    }
    Ok(g)
}

// --- Descubrir ------------------------------------------------------------------

/// "Algo triste", "para entrenar": secciones de pistas para una frase. Cota:
/// `limite`, como mucho `descubrir::LIMITE_MAXIMO`, en secciones de ocho.
#[tauri::command]
pub async fn descubrir(
    estado: tauri::State<'_, Estado>,
    consulta: String,
    limite: u32,
) -> NsResult<crate::descubrir::Descubrimiento> {
    if consulta.chars().count() > 200 {
        return Err(NsError::InvalidInput);
    }
    en_segundo_plano(&estado, move |db| {
        crate::descubrir::descubrir(db, &consulta, limite)
    })
    .await
}

// --- Copia de seguridad ------------------------------------------------------

#[tauri::command]
pub async fn copia_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::copia_seguridad::EstadoCopia> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::copia_seguridad::estado(db, &rutas)
    })
    .await
}

/// Crea una copia donde diga el selector nativo. `None` si se canceló. La ruta no
/// cruza el puente: la elige el sistema y se queda en Rust.
#[tauri::command]
pub async fn copia_crear(app: AppHandle) -> NsResult<Option<crate::copia_seguridad::ResumenCopia>> {
    use tauri_plugin_dialog::DialogExt;
    let (db, rutas) = {
        let e = app.state::<Estado>();
        (e.db.clone(), e.rutas.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        let fecha: String = db
            .conexion()?
            .query_row("SELECT date('now', 'localtime')", [], |f| f.get(0))
            .map_err(|_| NsError::StorageFailure)?;
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Guardar una copia de seguridad",
                "Save a backup",
                "Salvar um backup",
            ))
            .add_filter(
                crate::idioma::t("Copia de NB Sound", "NB Sound backup", "Backup do NB Sound"),
                &[crate::copia_seguridad::EXTENSION],
            )
            .set_file_name(format!(
                "nb-sound-{fecha}.{}",
                crate::copia_seguridad::EXTENSION
            ))
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        crate::copia_seguridad::crear(&db, &rutas, &destino).map(Some)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Elige una copia con el selector nativo, la valida entera y la deja lista para
/// el próximo arranque. `false` si se canceló.
#[tauri::command]
pub async fn copia_restaurar(app: AppHandle) -> NsResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let rutas = app.state::<Estado>().rutas.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(copia) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Restaurar una copia de seguridad",
                "Restore a backup",
                "Restaurar um backup",
            ))
            .add_filter(
                crate::idioma::t("Copia de NB Sound", "NB Sound backup", "Backup do NB Sound"),
                &[crate::copia_seguridad::EXTENSION],
            )
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::copia_seguridad::preparar_restauracion(&rutas, &copia).map(|()| true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn copia_frecuencia(
    estado: tauri::State<'_, Estado>,
    dias: u32,
    revision: crate::frecuencia_compartida::RevisionCopia,
) -> NsResult<crate::frecuencia_compartida::CambioFrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(NsError::ComponentUnavailable)?;
    en_segundo_plano(&estado, move |_| {
        crate::frecuencia_compartida::cambiar(&recurso, revision, dias)
    })
    .await
}

#[tauri::command]
pub async fn copia_frecuencia_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::frecuencia_compartida::FrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(NsError::ComponentUnavailable)?;
    en_segundo_plano(&estado, move |_| {
        crate::frecuencia_compartida::consultar(&recurso)
    })
    .await
}

/// La carpeta de las copias automáticas, con el selector nativo.
#[tauri::command]
pub async fn copia_elegir_carpeta(app: AppHandle) -> NsResult<crate::copia_seguridad::EstadoCopia> {
    use tauri_plugin_dialog::DialogExt;
    let (db, rutas) = {
        let e = app.state::<Estado>();
        (e.db.clone(), e.rutas.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(carpeta) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Carpeta de las copias de seguridad",
                "Backup folder",
                "Pasta dos backups",
            ))
            .blocking_pick_folder()
            .and_then(|f| f.into_path().ok())
        {
            crate::copia_seguridad::fijar_carpeta(&db, &carpeta)?;
        }
        crate::copia_seguridad::estado(&db, &rutas)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Reinicia la aplicación: lo pide restaurar una copia, que se aplica al
/// arrancar. Cerrar pasa por el mismo camino que salir (sesión guardada, audio
/// parado, teléfonos avisados).
#[tauri::command]
pub async fn reiniciar(app: AppHandle) -> NsResult<()> {
    app.request_restart();
    Ok(())
}

// --- Editar metadatos -------------------------------------------------------

#[tauri::command]
pub async fn datos_pista(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<crate::catalogo::edicion::DatosPista> {
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::edicion::datos_pista(db, pista)
    })
    .await
}

/// Guarda los datos de una pista en la base y, si se puede, en su archivo.
#[tauri::command]
pub async fn editar_pista(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    datos: crate::catalogo::edicion::DatosPista,
) -> NsResult<()> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| crate::catalogo::edicion::editar_pista(e, pista, &datos))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn datos_album(
    estado: tauri::State<'_, Estado>,
    album: i64,
) -> NsResult<crate::catalogo::edicion::DatosAlbum> {
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::edicion::datos_album(db, album)
    })
    .await
}

/// Guarda los datos de un álbum y de sus pistas. Devuelve el id del álbum
/// resultante, que cambia solo si se juntó con otro que ya existía.
#[tauri::command]
pub async fn editar_album(
    estado: tauri::State<'_, Estado>,
    album: i64,
    datos: crate::catalogo::edicion::DatosAlbum,
) -> NsResult<i64> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| crate::catalogo::edicion::editar_album(e, album, &datos))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// "Completar datos" de una pista sin verificar: identificarla de nuevo
/// y buscarle portada y letra, sin cambiar su id.
#[tauri::command]
pub async fn completar_datos(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<crate::catalogo::completar_datos::DatosCompletados> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| crate::catalogo::completar_datos::completar_datos(e, pista))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Vuelve a buscarlo: a la cola de importación.
#[tauri::command]
pub async fn por_revisar_reintentar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    let importador = estado.importador.clone();
    let ruta = en_segundo_plano(&estado, move |db| {
        crate::catalogo::por_revisar::para_reintentar(db, id)
    })
    .await?;
    importador.importar(vec![ruta]);
    Ok(())
}

// --- DJ Privado -----------------------------------------------------------------

/// Lo que devuelve pedir una sesión: cuál, y si no hubo ninguna pista que encajara.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PedidoDj {
    #[ts(type = "number")]
    pub sesion_id: i64,
    pub sin_candidatas: bool,
}

/// Una sesión como la ve su vista: cómo se entendió el pedido, sus números y sus
/// pistas con la transición que trae cada una.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VistaSesionDj {
    #[ts(type = "number")]
    pub sesion_id: i64,
    /// Lo que se pidió, con sus palabras: no cambia nunca.
    pub peticion: String,
    /// El título visible, automático o el del usuario, y la descripción.
    pub titulo: String,
    pub descripcion: Option<String>,
    #[ts(type = "number | null")]
    pub playlist_id: Option<i64>,
    pub estado: String,
    pub minutos: u32,
    /// Cómo se entendió el pedido: los conceptos pedidos y los evitados, por su
    /// nombre en la ontología, y la curva de energía. La vista pone las palabras;
    /// las frases internas ("Voy a priorizar: club party") se quedan en la base.
    pub pide: Vec<String>,
    pub evita: Vec<String>,
    pub curva: String,
    pub pistas: Vec<crate::dj::sesiones::PistaDeSesion>,
    pub duracion_seg: f64,
    #[ts(type = "number")]
    pub artistas_distintos: u64,
    #[ts(type = "number")]
    pub transiciones_buenas: u64,
    #[ts(type = "number")]
    pub transiciones_total: u64,
    /// Sin el agregado de análisis el DJ elige con los rasgos básicos, y la vista
    /// lo dice (criterio de aceptación del DJ).
    pub sin_analisis: bool,
}

/// En un hilo de trabajo, para no esperar al hilo del DJ en el de la ventana.
async fn con_dj<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    f: impl FnOnce(&mut crate::dj::servicio::Dj) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let director = estado.dj.clone();
    tauri::async_runtime::spawn_blocking(move || director.con(f))
        .await
        .map_err(|_| NsError::Internal)?
}

fn tocar_sesion(app: &AppHandle, sesion: i64, posicion: u32) {
    if let Ok(r) = reproductor(app) {
        r.enviar(Orden::Dj(crate::reproductor::OrdenDj::Reproducir {
            sesion,
            posicion,
            desde_seg: 0.0,
        }));
    }
}

fn pedido(app: &AppHandle, inicio: crate::dj::servicio::Inicio) -> PedidoDj {
    use crate::dj::servicio::Inicio;
    match inicio {
        Inicio::Lista { id } => {
            tocar_sesion(app, id, 0);
            PedidoDj {
                sesion_id: id,
                sin_candidatas: false,
            }
        }
        Inicio::SinCandidatas { id } => PedidoDj {
            sesion_id: id,
            sin_candidatas: true,
        },
    }
}

/// Pide una sesión con palabras y la empieza a tocar en cuanto tiene su primer
/// bloque; el resto se construye mientras suena.
#[tauri::command]
pub async fn dj_pedir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    peticion: String,
    minutos: u32,
) -> NsResult<PedidoDj> {
    if peticion.chars().count() > 500 {
        return Err(NsError::InvalidInput);
    }
    // La medida del equipo, la primera vez que se usa el DJ.
    estado.equipo.medir_con_karaoke(&estado.rutas, false);
    let inicio = con_dj(&estado, move |dj| {
        dj.iniciar(&peticion, minutos, None, None)
    })
    .await?;
    Ok(pedido(&app, inicio))
}

/// Una sesión para su vista. Cota: sus pistas, que el constructor limita a la
/// duración pedida (ocho horas como mucho).
#[tauri::command]
pub async fn dj_sesion(
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
) -> NsResult<VistaSesionDj> {
    en_segundo_plano(&estado, move |db| {
        let s = crate::dj::sesiones::una(db, sesion_id)?.ok_or(NsError::InvalidInput)?;
        let lectura = crate::dj::intencion::lectura(&s.peticion);
        let r: serde_json::Value = serde_json::from_str(&s.resumen).unwrap_or_default();
        let n = |k: &str| r[k].as_u64().unwrap_or(0);
        let sin_analisis = !db
            .conexion()?
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM analisis_profundo WHERE feliz IS NOT NULL)",
                [],
                |f| f.get::<_, bool>(0),
            )
            .map_err(|_| NsError::StorageFailure)?;
        Ok(VistaSesionDj {
            sesion_id,
            titulo: s.titulo_visible(),
            descripcion: s.descripcion.clone(),
            playlist_id: s.playlist_id,
            peticion: s.peticion,
            estado: s.estado,
            minutos: s.objetivo_minutos,
            pide: lectura.pide,
            evita: lectura.evita,
            curva: lectura.curva,
            pistas: crate::dj::sesiones::pistas(db, sesion_id)?,
            duracion_seg: r["duracion_seg"].as_f64().unwrap_or(0.0),
            artistas_distintos: n("artistas_distintos"),
            transiciones_buenas: n("transiciones_buenas"),
            transiciones_total: n("transiciones_total"),
            sin_analisis,
        })
    })
    .await
}

/// Toca una sesión (del historial, o la activa desde otra pista).
#[tauri::command]
pub async fn dj_reproducir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
    posicion: u32,
    pista_id: Option<i64>,
) -> NsResult<()> {
    estado.equipo.medir_con_karaoke(&estado.rutas, false);
    con_dj(&estado, move |dj| dj.asegurar(sesion_id)).await?;
    // Desde una playlist del DJ se pide por canción: su posición en la sesión
    // no es su índice en la lista.
    let posicion = match pista_id {
        Some(p) => {
            en_segundo_plano(&estado, move |db| {
                Ok(crate::dj::sesiones::pistas(db, sesion_id)?
                    .iter()
                    .find(|x| x.pista_id == p)
                    .map_or(0, |x| x.posicion))
            })
            .await?
        }
        None => posicion,
    };
    tocar_sesion(&app, sesion_id, posicion);
    Ok(())
}

/// "Me gusta" o "No me gusta" para una pista de la sesión.
#[tauri::command]
pub async fn dj_valorar(
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
    posicion: u32,
    pista_id: i64,
    gusta: bool,
) -> NsResult<()> {
    use crate::dj::sesiones::Evento;
    con_dj(&estado, move |dj| {
        dj.asegurar(sesion_id)?;
        dj.registrar(
            posicion,
            pista_id,
            if gusta {
                Evento::MeGusta
            } else {
                Evento::NoMeGusta
            },
        )
    })
    .await
}

/// Otra sesión con el mismo pedido; la anterior queda descartada.
#[tauri::command]
pub async fn dj_regenerar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
) -> NsResult<PedidoDj> {
    let inicio = con_dj(&estado, move |dj| {
        dj.asegurar(sesion_id)?;
        dj.regenerar()?.ok_or(NsError::InvalidInput)
    })
    .await?;
    Ok(pedido(&app, inicio))
}

fn salir_si_suena(app: &AppHandle, sesion: i64) {
    if let Ok(r) = reproductor(app) {
        if r.instantanea()
            .and_then(|i| i.dj)
            .is_some_and(|d| d.sesion_id == sesion)
        {
            r.enviar(Orden::Dj(crate::reproductor::OrdenDj::Salir));
        }
    }
}

/// Descarta la sesión: deja de sonar y vuelve la cola.
#[tauri::command]
pub async fn dj_descartar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
) -> NsResult<()> {
    salir_si_suena(&app, sesion_id);
    con_dj(&estado, move |dj| {
        dj.asegurar(sesion_id)?;
        dj.descartar()
    })
    .await
}

/// Guarda la sesión como playlist; sin nombre, "DJ Privado: Music Session, Vol. N".
#[tauri::command]
pub async fn dj_guardar(
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
    nombre: String,
) -> NsResult<i64> {
    if nombre.chars().count() > 200 {
        return Err(NsError::InvalidInput);
    }
    let id = con_dj(&estado, move |dj| {
        dj.asegurar(sesion_id)?;
        dj.guardar_como_playlist(&nombre)
    })
    .await?;
    estado.actuaciones.despertar();
    Ok(id)
}

/// Borra una sesión del historial; si sonaba, deja de sonar.
#[tauri::command]
pub async fn dj_eliminar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
) -> NsResult<()> {
    salir_si_suena(&app, sesion_id);
    con_dj(&estado, move |dj| dj.eliminar(sesion_id)).await
}

/// Cambia el título visible y la descripción de una sesión. No toca el pedido
/// ni la música: no regenera nada. Llega a su playlist si la tiene.
#[tauri::command]
pub async fn dj_renombrar(
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
    titulo: String,
    descripcion: Option<String>,
) -> NsResult<()> {
    if titulo.chars().count() > 200
        || descripcion
            .as_ref()
            .is_some_and(|d| d.chars().count() > 2000)
    {
        return Err(NsError::InvalidInput);
    }
    en_segundo_plano(&estado, move |db| {
        crate::dj::sesiones::renombrar(db, sesion_id, &titulo, descripcion.as_deref())
    })
    .await
}

// --- DJ Mashups (ADR-018) ---------------------------------------------------------

/// Una entrada del historial compartido del DJ: una sesión o un mashup. Los dos
/// modelos de datos siguen separados; la interfaz los ve en una sola lista.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum EntradaHistorialDj {
    Sesion(crate::dj::servicio::FilaHistorial),
    Mashup(crate::mashup::persistencia::FilaMashup),
}

impl EntradaHistorialDj {
    fn fecha(&self) -> &str {
        match self {
            Self::Sesion(s) => &s.creada_en,
            Self::Mashup(m) => &m.creado_en,
        }
    }
}

/// El historial del DJ con sesiones y mashups, del más reciente al más antiguo.
/// Cota: 60 sesiones y 60 mashups, recortados a 120.
#[tauri::command]
pub async fn dj_historial_completo(
    estado: tauri::State<'_, Estado>,
    texto: String,
) -> NsResult<Vec<EntradaHistorialDj>> {
    if texto.chars().count() > 200 {
        return Err(NsError::InvalidInput);
    }
    let t = texto.clone();
    let sesiones = con_dj(&estado, move |dj| dj.historial(&t, "")).await?;
    let mashups = en_segundo_plano(&estado, move |db| {
        crate::mashup::persistencia::listar(db, &texto, 60)
    })
    .await?;
    let mut v: Vec<EntradaHistorialDj> = sesiones
        .into_iter()
        .map(EntradaHistorialDj::Sesion)
        .chain(mashups.into_iter().map(EntradaHistorialDj::Mashup))
        .collect();
    // Las fechas son ISO 8601 en UTC: el orden de texto es el de tiempo.
    v.sort_by(|a, b| b.fecha().cmp(a.fecha()));
    v.truncate(120);
    Ok(v)
}

/// Lo que la vista de Mashups necesita al abrirse.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoMashups {
    /// Si el agregado de karaoke está: sin él no hay capas de voz.
    pub con_stems: bool,
    /// Canciones analizadas con tempo: el material del que se puede partir.
    pub analizadas: u32,
    pub en_curso: Option<crate::mashup::servicio::Progreso>,
}

#[tauri::command]
pub async fn mashup_estado(estado: tauri::State<'_, Estado>) -> NsResult<EstadoMashups> {
    let m = estado.mashups.clone();
    en_segundo_plano(&estado, move |db| {
        let analizadas: i64 = db
            .conexion()?
            .query_row(
                "SELECT count(*) FROM rasgos r JOIN pistas p ON p.id = r.pista_id
                 WHERE p.estado = 'biblioteca' AND r.bpm IS NOT NULL",
                [],
                |f| f.get(0),
            )
            .map_err(|_| NsError::StorageFailure)?;
        Ok(EstadoMashups {
            con_stems: m.con_stems(),
            analizadas: u32::try_from(analizadas).unwrap_or(u32::MAX),
            en_curso: m.progreso(),
        })
    })
    .await
}

/// Empieza a generar un mashup; el progreso llega por `mashup:progreso`.
#[tauri::command]
pub async fn mashup_generar(
    estado: tauri::State<'_, Estado>,
    peticion: crate::mashup::persistencia::PeticionMashup,
) -> NsResult<i64> {
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.generar(peticion))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Otra variante del mismo mashup: la misma petición con otra semilla.
#[tauri::command]
pub async fn mashup_variante(estado: tauri::State<'_, Estado>, mashup_id: i64) -> NsResult<i64> {
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.variante(mashup_id))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn mashup_cancelar(estado: tauri::State<'_, Estado>, mashup_id: i64) -> NsResult<()> {
    estado.mashups.cancelar(mashup_id);
    Ok(())
}

#[tauri::command]
pub async fn mashup_vista(
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
) -> NsResult<crate::mashup::persistencia::VistaMashup> {
    en_segundo_plano(&estado, move |db| {
        crate::mashup::persistencia::vista(db, mashup_id)
    })
    .await
}

/// Suena el mashup por la barra de siempre, desde `desde_seg`.
#[tauri::command]
pub async fn mashup_reproducir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
    desde_seg: f64,
) -> NsResult<()> {
    let m = estado.mashups.clone();
    let (ruta, duracion) = en_segundo_plano(&estado, move |db| {
        let v = crate::mashup::persistencia::vista(db, mashup_id)?;
        Ok((m.ruta(mashup_id)?, v.duracion_seg))
    })
    .await?;
    if !desde_seg.is_finite() {
        return Err(NsError::InvalidInput);
    }
    reproductor(&app)?.enviar(Orden::Mashup {
        mashup_id,
        ruta,
        duracion_seg: duracion,
        desde_seg,
    });
    Ok(())
}

/// Borra un mashup y su audio; si sonaba, la cola vuelve.
#[tauri::command]
pub async fn mashup_eliminar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
) -> NsResult<()> {
    if let Ok(r) = reproductor(&app) {
        if r.instantanea()
            .is_some_and(|i| i.mashup_id == Some(mashup_id))
        {
            r.enviar(Orden::DetenerMashup);
        }
    }
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.eliminar(mashup_id))
        .await
        .map_err(|_| NsError::Internal)?
}

/// El progreso de un mashup ahora mismo, para enseñarlo al abrir su vista sin
/// esperar a un aviso. `None` si no se está generando ni quedó interrumpido.
#[tauri::command]
pub async fn mashup_progreso(
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
) -> NsResult<Option<crate::mashup::servicio::Progreso>> {
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.progreso_de(mashup_id))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Reanuda una generación interrumpida sobre el mismo mashup.
#[tauri::command]
pub async fn mashup_reanudar(estado: tauri::State<'_, Estado>, mashup_id: i64) -> NsResult<()> {
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.reanudar(mashup_id))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn mashup_renombrar(
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
    titulo: String,
) -> NsResult<()> {
    if titulo.chars().count() > 200 {
        return Err(NsError::InvalidInput);
    }
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.renombrar(mashup_id, &titulo))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Añade un mashup listo a la biblioteca como canción de DJ MashUps. Devuelve
/// la pista; repetirlo devuelve la misma.
#[tauri::command]
pub async fn mashup_a_biblioteca(
    estado: tauri::State<'_, Estado>,
    mashup_id: i64,
) -> NsResult<i64> {
    let m = estado.mashups.clone();
    tauri::async_runtime::spawn_blocking(move || m.a_biblioteca(mashup_id))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Exporta el WAV donde diga el selector nativo. `false` si se canceló. La ruta
/// no cruza el puente. Nunca dentro de la carpeta de música: exportar no puede
/// sobrescribir una canción del usuario.
#[tauri::command]
pub async fn mashup_exportar(app: AppHandle, mashup_id: i64) -> NsResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let (db, m) = {
        let e = app.state::<Estado>();
        (e.db.clone(), e.mashups.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        let v = crate::mashup::persistencia::vista(&db, mashup_id)?;
        if v.estado != "lista" {
            return Err(NsError::InvalidInput);
        }
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Exportar el mashup",
                "Export the mashup",
                "Exportar o mashup",
            ))
            .add_filter("Audio WAV", &["wav"])
            .set_file_name(format!("{}.wav", v.titulo))
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        let musica = crate::reproductor::carpeta_musica(&*db.conexion()?)?;
        if let Some(musica) = musica {
            let padre = destino
                .parent()
                .map(std::path::Path::to_path_buf)
                .unwrap_or_default();
            let padre = padre.canonicalize().unwrap_or(padre);
            let musica = musica.canonicalize().unwrap_or(musica);
            if padre.starts_with(&musica) {
                return Err(NsError::PathNotAllowed);
            }
        }
        m.exportar(mashup_id, &destino).map(|_| true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

// --- A ciegas -------------------------------------------------------------------

/// Cuántas canciones tiene cada modo.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct ModoDisponible {
    pub modo: crate::a_ciegas::Modo,
    pub canciones: u32,
}

/// Una jugada sobre el reto en curso.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(
    tag = "tipo",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Jugada {
    RevelarArtista,
    RevelarAlbum,
    RevelarTodo,
    /// "¡La sé!": para los títulos que no se pueden escribir.
    LaSe,
    Indicio {
        indicio: crate::a_ciegas::indicios::Indicio,
    },
    Pasar,
    Avanzar,
    Retroceder,
    Cerrar,
    SegundosFragmento {
        segundos: f64,
    },
}

/// Lo que devuelve escribir el título: cómo de cerca, y la ronda tras el intento.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct ResultadoIntento {
    pub intento: crate::a_ciegas::indicios::Intento,
    pub ronda: crate::a_ciegas::Ronda,
}

/// Cuántas canciones tiene cada modo, para elegir. Cota: los cuatro modos.
#[tauri::command]
pub async fn aciegas_disponibles(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<ModoDisponible>> {
    en_segundo_plano(&estado, |db| {
        Ok(crate::a_ciegas::disponibles(db)?
            .into_iter()
            .map(|(modo, canciones)| ModoDisponible { modo, canciones })
            .collect())
    })
    .await
}

/// La ronda tal como está, para volver a la vista.
#[tauri::command]
pub async fn aciegas_ronda(estado: tauri::State<'_, Estado>) -> NsResult<crate::a_ciegas::Ronda> {
    let j = std::sync::Arc::clone(&estado.a_ciegas);
    let r = j.lock().map_err(|_| NsError::Internal)?.ronda();
    Ok(r)
}

/// Empieza una ronda de `retos` (1 a 25) del modo, evitando las ya jugadas en esta
/// sesión si quedan otras. Sin canciones, la ronda no empieza (`modo` nulo).
#[tauri::command]
pub async fn aciegas_iniciar(
    estado: tauri::State<'_, Estado>,
    modo: crate::a_ciegas::Modo,
    retos: u32,
    evitar: Vec<i64>,
) -> NsResult<crate::a_ciegas::Ronda> {
    if evitar.len() > 10_000 {
        return Err(NsError::InvalidInput);
    }
    let j = std::sync::Arc::clone(&estado.a_ciegas);
    en_segundo_plano(&estado, move |db| {
        let mut j = j.lock().map_err(|_| NsError::Internal)?;
        j.iniciar(db, modo, retos, &evitar)?;
        Ok(j.ronda())
    })
    .await
}

/// Calla el fragmento a ciegas si suena: al cambiar de reto, al revelarlo o al
/// cerrar la ronda, para que no se oiga una canción con la pantalla de otra.
fn callar_fragmento(app: &AppHandle) {
    if let Ok(r) = reproductor(app) {
        if r.instantanea().is_some_and(|i| i.ciego) {
            r.enviar(Orden::PausarReanudar);
        }
    }
}

/// Si la jugada deja otro reto, ninguno o el mismo ya resuelto.
fn cambio_de_reto(antes: &crate::a_ciegas::Ronda, despues: &crate::a_ciegas::Ronda) -> bool {
    antes.indice != despues.indice || despues.reto.as_ref().is_none_or(|v| v.titulo.is_some())
}

/// Una jugada sobre el reto en curso.
#[tauri::command]
pub async fn aciegas_jugar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    jugada: Jugada,
) -> NsResult<crate::a_ciegas::Ronda> {
    let j = std::sync::Arc::clone(&estado.a_ciegas);
    let mut j = j.lock().map_err(|_| NsError::Internal)?;
    let antes = j.ronda();
    match jugada {
        Jugada::RevelarArtista => j.revelar_artista(),
        Jugada::RevelarAlbum => j.revelar_album(),
        Jugada::RevelarTodo => j.revelar_todo(),
        Jugada::LaSe => j.la_se(),
        Jugada::Indicio { indicio } => j.revelar_indicio(indicio),
        Jugada::Pasar => j.pasar(),
        Jugada::Avanzar => j.avanzar(),
        Jugada::Retroceder => j.retroceder(),
        Jugada::Cerrar => j.cerrar(),
        Jugada::SegundosFragmento { segundos } => j.fijar_segundos_fragmento(segundos),
    }
    let r = j.ronda();
    drop(j);
    if cambio_de_reto(&antes, &r) {
        callar_fragmento(&app);
    }
    Ok(r)
}

/// Escribe el título: acierta si pasa los umbrales de parecido o suma un fallo.
#[tauri::command]
pub async fn aciegas_intentar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    texto: String,
) -> NsResult<ResultadoIntento> {
    if texto.chars().count() > 300 {
        return Err(NsError::InvalidInput);
    }
    let j = std::sync::Arc::clone(&estado.a_ciegas);
    let mut j = j.lock().map_err(|_| NsError::Internal)?;
    let intento = j.intentar(&texto);
    let ronda = j.ronda();
    drop(j);
    if intento.acierto {
        callar_fragmento(&app);
    }
    Ok(ResultadoIntento { intento, ronda })
}

/// Toca el fragmento del reto en curso, a ciegas.
#[tauri::command]
pub async fn aciegas_fragmento(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::a_ciegas::Ronda> {
    let j = std::sync::Arc::clone(&estado.a_ciegas);
    let mut j = j.lock().map_err(|_| NsError::Internal)?;
    let (pista_id, duracion) = j.pista_en_curso().ok_or(NsError::InvalidInput)?;
    let segundos = j.ronda().segundos_fragmento;
    j.fragmento_escuchado();
    reproductor(&app)?.enviar(Orden::Fragmento {
        pista_id,
        desde_seg: crate::a_ciegas::Juego::inicio_fragmento(duracion),
        segundos,
    });
    Ok(j.ronda())
}

#[cfg(test)]
mod pruebas_qa {
    use super::*;

    #[test]
    fn la_entrada_del_arnes_solo_acepta_fuentes_qa() {
        let base = std::env::temp_dir().join(format!("nb-qa-import-{}", std::process::id()));
        let fuentes = base.join("catalogacion/fuentes/lote");
        let fuera = base.join("fuera");
        std::fs::create_dir_all(&fuentes).unwrap();
        std::fs::create_dir_all(&fuera).unwrap();
        // Se compara con la forma canónica: en macOS el temporal cuelga de /private
        // y en Windows lleva el prefijo \\?\.
        let canonica = fuentes.canonicalize().unwrap();
        assert_eq!(carpeta_de_fuentes_qa(&base, &fuentes), Ok(canonica));
        assert_eq!(
            carpeta_de_fuentes_qa(&base, &fuera),
            Err(NsError::PathNotAllowed)
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}

/// Lo que ocupa cada categoría en disco, con su tope y lo que ocuparía con
/// toda la biblioteca (Ajustes, Almacenamiento).
#[tauri::command]
pub async fn almacenamiento_informe(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::almacenamiento::InformeAlmacen> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::almacenamiento::informe(db, &rutas)
    })
    .await
}

/// Fija el tope de las separaciones y poda hasta quedar debajo.
#[tauri::command]
pub async fn almacenamiento_fijar_tope(
    estado: tauri::State<'_, Estado>,
    bytes: u64,
) -> NsResult<()> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::almacenamiento::fijar_tope(db, &rutas, bytes)
    })
    .await
}

/// Vacía una categoría regenerable. Devuelve los bytes liberados.
#[tauri::command]
pub async fn almacenamiento_liberar(
    estado: tauri::State<'_, Estado>,
    categoria: crate::almacenamiento::IdAlmacen,
) -> NsResult<u64> {
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |_| {
        crate::almacenamiento::liberar(&rutas, categoria)
    })
    .await
}
