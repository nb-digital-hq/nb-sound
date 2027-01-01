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
    /// Quita de la cola las canciones que pidió el Modo fiesta.
    QuitarDeFiesta,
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
    /// Karaoke: transpone lo que suena (−6 a 6 semitonos).
    Tono {
        semitonos: f32,
    },
    /// Repite un tramo libre de la canción que suena.
    Bucle {
        desde_seg: f64,
        hasta_seg: f64,
    },
    QuitarBucle,
    /// Deja la radio y vuelve la cola.
    SalirRadio,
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
            Self::QuitarDeFiesta => Orden::QuitarDeFiesta,
            Self::Normalizar { activo } => Orden::Normalizar(activo),
            Self::Karaoke { activo } => Orden::Karaoke(activo),
            Self::CiclarKaraoke => Orden::CiclarKaraoke,
            Self::FijarKaraoke { estado } => Orden::FijarKaraoke(estado),
            Self::CiclarModoSeguro => Orden::CiclarModoSeguro,
            Self::FijarModoSeguro { estado } => Orden::FijarModoSeguro(estado),
            Self::Ecualizador { ajustes } => Orden::Ecualizador(ajustes),
            Self::Tono { semitonos } if semitonos.is_finite() => Orden::Tono(semitonos),
            Self::Bucle {
                desde_seg,
                hasta_seg,
            } if desde_seg.is_finite() && hasta_seg.is_finite() && hasta_seg > desde_seg => {
                Orden::Bucle(Some((desde_seg, hasta_seg)))
            }
            Self::QuitarBucle => Orden::Bucle(None),
            Self::SalirRadio => Orden::SalirRadio,
            Self::Tono { .. } | Self::Bucle { .. } => return Err(NsError::InvalidInput),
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
        .map(|_v| {
            #[cfg(target_os = "linux")]
            crate::webkit_danos::componer_entero(&_v);
        })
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
        // Las voces del idioma nuevo se descargan solas (si hay permiso).
        let a = app.clone();
        tauri::async_runtime::spawn_blocking(move || descargar_voces_del_idioma(&a));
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

/// Empieza la conexión con AcoustID: abre su página y devuelve el código que se ve allí.
#[tauri::command]
pub async fn conectar_acoustid(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::privacidad::EnlacePorAprobar> {
    let red = std::sync::Arc::clone(&estado.red);
    tauri::async_runtime::spawn_blocking(move || crate::privacidad::conectar_acoustid(&red))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn estado_conexion_acoustid(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::catalogo::acoustid::EstadoEnlace> {
    let red = std::sync::Arc::clone(&estado.red);
    tauri::async_runtime::spawn_blocking(move || crate::privacidad::estado_conexion_acoustid(&red))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn cancelar_conexion_acoustid() -> NsResult<()> {
    crate::privacidad::cancelar_conexion_acoustid();
    Ok(())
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

/// Guarda la tarjeta PNG de un verso en la carpeta Descargas del sistema, con un
/// nombre que dice de qué canción es y sin pisar otra que ya esté. Devuelve el
/// nombre del archivo, para decírselo a la persona.
#[tauri::command]
pub async fn letras_guardar_tarjeta(
    app: AppHandle,
    png: Vec<u8>,
    titulo: String,
    artista: String,
) -> NsResult<String> {
    const FIRMA_PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if png.len() > 8 * 1024 * 1024 || !png.starts_with(&FIRMA_PNG) {
        return Err(NsError::InvalidInput);
    }
    let descargas = app
        .path()
        .download_dir()
        .map_err(|_| NsError::StorageFailure)?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&descargas).map_err(|_| NsError::StorageFailure)?;
        let base = nombre_de_tarjeta(&titulo, &artista);
        for n in 1..=999 {
            let nombre = if n == 1 {
                format!("{base}.png")
            } else {
                format!("{base} ({n}).png")
            };
            let destino = descargas.join(&nombre);
            // `create_new`: nunca se escribe encima de un archivo que ya existe.
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destino)
            {
                Ok(mut f) => {
                    use std::io::Write as _;
                    f.write_all(&png).map_err(|_| NsError::StorageFailure)?;
                    return Ok(nombre);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => return Err(NsError::StorageFailure),
            }
        }
        Err(NsError::StorageFailure)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// El nombre de la tarjeta sin lo que un sistema de archivos no admite, acotado.
fn nombre_de_tarjeta(titulo: &str, artista: &str) -> String {
    let limpio = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_control() && !r#"/\:*?"<>|"#.contains(*c))
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(60)
            .collect::<String>()
            .trim_matches('.')
            .to_owned()
    };
    let partes: Vec<String> = [limpio(artista), limpio(titulo)]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
    if partes.is_empty() {
        "NB Sound - verso".to_owned()
    } else {
        format!("NB Sound - {}", partes.join(" - "))
    }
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

/// Copia un texto al portapapeles del sistema. El del webview (WebKitGTK) no
/// tiene permiso para escribir, así que se hace desde aquí.
#[tauri::command]
pub async fn portapapeles_copiar(texto: String) -> NsResult<()> {
    if texto.len() > 64 * 1024 {
        return Err(NsError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut p = arboard::Clipboard::new().map_err(|_| NsError::ComponentUnavailable)?;
        p.set_text(texto).map_err(|_| NsError::ComponentUnavailable)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn fiesta_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, |f| f.estado()).await
}

/// El karaoke de la fiesta que suena: cantantes y reparto de líneas.
#[tauri::command]
pub async fn fiesta_karaoke(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Option<crate::fiesta::KaraokeFiesta>> {
    con_fiesta(&estado, |f| f.karaoke()).await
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

/// Turno de karaoke: el que cantaba termina y suena el siguiente, con el
/// instrumental si está preparado.
#[tauri::command]
pub async fn fiesta_turno_siguiente(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    let f = std::sync::Arc::clone(&estado.fiesta);
    let turno = tauri::async_runtime::spawn_blocking(move || f.siguiente_turno())
        .await
        .map_err(|_| NsError::Internal)?;
    if let Some(t) = turno {
        let r = reproductor(&app)?;
        r.enviar(Orden::ReproducirPista(t.pista_id));
        r.enviar(Orden::FijarKaraoke(
            crate::modo_seguro::ajustes::EstadoModo::Cancion,
        ));
    }
    con_fiesta(&estado, |f| f.estado()).await
}

#[tauri::command]
pub async fn fiesta_turno_quitar(
    estado: tauri::State<'_, Estado>,
    id: u64,
) -> NsResult<crate::fiesta::EstadoFiesta> {
    con_fiesta(&estado, move |f| {
        f.quitar_turno(id);
        f.estado()
    })
    .await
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
    let versos = app.state::<Estado>().versos.clone();
    let musico = app.state::<Estado>().musico.clone();
    let traductor = app.state::<Estado>().traduccion.clone();
    let voces = app.state::<Estado>().voces.clone();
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
        // Un motor de traducción pedido a mano pasa a ser el elegido.
        if crate::traduccion::modelos::MotorTraduccion::desde_agregado(id).is_some() {
            let _ = crate::traduccion::modelos::al_instalar(&db_dj, &rutas_dj, id);
            traductor.despertar();
            let _ = app.emit("traduccion:cambio", 0i64);
        }
        // Lo pedido a «¿Quién canta?» esperaba a tener con qué.
        if matches!(
            id,
            crate::agregados::IdAgregado::Voces | crate::agregados::IdAgregado::Karaoke
        ) {
            voces.despertar();
        }
        // Con el separador o el modelo de notas, la cola puede saber más.
        if matches!(
            id,
            crate::agregados::IdAgregado::Notas | crate::agregados::IdAgregado::Karaoke
        ) {
            musico.despertar();
            let _ = app.emit("musico:cambio", None::<i64>);
        }
        // Las letras se empiezan a entender en cuanto está el modelo.
        if id == crate::agregados::IdAgregado::Significado {
            versos.despertar();
            let _ = app.emit("versos:cambio", ());
        }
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
                &[crate::copia_seguridad::EXTENSION, "nbbackup"],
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
            pausado: false,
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

/// Lo exportado no va a la carpeta de la música: NB Sound lo importaría.
fn fuera_de_la_musica(db: &crate::db::BaseDeDatos, destino: &std::path::Path) -> NsResult<()> {
    let Some(musica) = crate::reproductor::carpeta_musica(&*db.conexion()?)? else {
        return Ok(());
    };
    let padre = destino
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let padre = padre.canonicalize().unwrap_or(padre);
    if padre.starts_with(musica.canonicalize().unwrap_or(musica)) {
        return Err(NsError::PathNotAllowed);
    }
    Ok(())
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
        fuera_de_la_musica(&db, &destino)?;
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
    // Ronda nueva, marcador nuevo.
    estado.fiesta.terminar_ciegas();
    en_segundo_plano(&estado, move |db| {
        let mut j = j.lock().map_err(|_| NsError::Internal)?;
        j.iniciar(db, modo, retos, &evitar)?;
        Ok(j.ronda())
    })
    .await
}

/// Si la ronda estaba en juego y ya no (terminada o cerrada).
fn ronda_acabada(antes: &crate::a_ciegas::Ronda, despues: &crate::a_ciegas::Ronda) -> bool {
    antes.reto.is_some() && despues.reto.is_none()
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
    if ronda_acabada(&antes, &r) {
        estado.fiesta.terminar_ciegas();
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
    let juego = std::sync::Arc::clone(&estado.a_ciegas);
    let (antes, intento, ronda) = {
        let mut j = juego.lock().map_err(|_| NsError::Internal)?;
        let antes = j.ronda();
        let intento = j.intentar(&texto);
        (antes, intento, j.ronda())
    };
    if intento.acierto {
        callar_fragmento(&app);
        // Con la fiesta en marcha, el anfitrión puntúa con su nombre.
        let f = std::sync::Arc::clone(&estado.fiesta);
        let indicios = antes.reto.as_ref().map_or(0, |r| r.indicios.len());
        let _ = tauri::async_runtime::spawn_blocking(move || {
            f.acierto_anfitrion(antes.indice, indicios);
        })
        .await;
    }
    if ronda_acabada(&antes, &ronda) {
        estado.fiesta.terminar_ciegas();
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

// --- Radio (ADR-021) y locutor (ADR-022) ----------------------------------------

use crate::locutor::voces::VozDisponible;
use crate::radio::directorio::{BusquedaVivo, EmisoraVivo, TituloGuardado};
use crate::radio::emisoras::{AjustesEmisora, Emisora, OrigenEmisora};
use crate::radio::reloj::Emision;
use crate::radio::secciones::EstructuraVisible;

/// Emisoras en vivo vistas en esta sesión: solo se sintoniza lo que salió de
/// una búsqueda o de las favoritas, nunca una URL que mande la interfaz.
/// Cota: [`MAX_EMISORAS_VISTAS`].
pub type EmisorasVistas = std::sync::Mutex<std::collections::HashMap<String, EmisoraVivo>>;
const MAX_EMISORAS_VISTAS: usize = 600;

fn ahora_unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

/// Las emisoras propias. Cota: las automáticas (24) y las convertidas a mano,
/// una por playlist o artista.
#[tauri::command]
pub async fn radio_emisoras(estado: tauri::State<'_, Estado>) -> NsResult<Vec<Emisora>> {
    en_segundo_plano(&estado, crate::radio::emisoras::listar_al_dia).await
}

/// Vuelve a agrupar la biblioteca en emisoras automáticas. Cota: como mucho
/// `MAX_AUTOMATICAS` (24).
#[tauri::command]
pub async fn radio_generar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<Emisora>> {
    let r = en_segundo_plano(&estado, crate::radio::emisoras::generar_automaticas).await;
    avisar_radio(&app, r.is_ok());
    r
}

/// «Convertir en emisora»: una playlist o un artista con 20 canciones o más.
#[tauri::command]
pub async fn radio_convertir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    origen: OrigenEmisora,
    id: i64,
) -> NsResult<Emisora> {
    let r = en_segundo_plano(&estado, move |db| {
        crate::radio::emisoras::convertir(db, origen, id)
    })
    .await;
    avisar_radio(&app, r.is_ok());
    r
}

/// Cuántas canciones tendría la emisora de una playlist o un artista.
#[tauri::command]
pub async fn radio_canciones_para_emisora(
    estado: tauri::State<'_, Estado>,
    origen: OrigenEmisora,
    id: i64,
) -> NsResult<u32> {
    en_segundo_plano(&estado, move |db| {
        crate::radio::emisoras::canciones_de(db, origen, id)
    })
    .await
}

#[tauri::command]
pub async fn radio_ajustar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    ajustes: AjustesEmisora,
) -> NsResult<Emisora> {
    let r = en_segundo_plano(&estado, move |db| {
        crate::radio::emisoras::ajustar(db, id, &ajustes)
    })
    .await;
    avisar_radio(&app, r.is_ok());
    r
}

#[tauri::command]
pub async fn radio_borrar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
) -> NsResult<()> {
    let r = en_segundo_plano(&estado, move |db| crate::radio::emisoras::borrar(db, id)).await;
    avisar_radio(&app, r.is_ok());
    r
}

/// Las vistas de la radio (emisoras, favoritas, títulos guardados) se
/// actualizan al momento, cambie lo que cambie y desde donde sea (la barra, la
/// vista o el teléfono).
fn avisar_radio(app: &AppHandle, cambio: bool) {
    use tauri::Emitter;
    if cambio {
        let _ = app.emit("radio:cambio", ());
    }
}

/// Sintoniza una emisora propia en su directo. `desfase_min` es el desfase
/// horario del equipo (lo da la interfaz) para las franjas y la hora del
/// locutor.
#[tauri::command]
pub async fn radio_sintonizar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    desfase_min: i32,
) -> NsResult<()> {
    let desfase = desfase_min.clamp(-14 * 60, 14 * 60);
    let (emisora, reloj) = en_segundo_plano(&estado, move |db| {
        Ok((
            crate::radio::emisoras::una(db, id)?,
            crate::radio::emisoras::reloj(db, id, ahora_unix_ms(), desfase)?,
        ))
    })
    .await?;
    let r = reproductor(&app)?;
    r.enviar(Orden::Emisora {
        id,
        reloj: reloj.clone(),
        color: emisora.color_acustico.efecto(),
    });
    estado.locutor.seguir(
        emisora,
        reloj,
        crate::idioma::actual().codigo().to_owned(),
        desfase,
        r.buzon(),
    );
    Ok(())
}

/// Deja la radio (propia o en vivo) y vuelve la cola.
#[tauri::command]
pub async fn radio_salir(app: AppHandle, estado: tauri::State<'_, Estado>) -> NsResult<()> {
    estado.locutor.parar();
    reproductor(&app)?.enviar(Orden::SalirRadio);
    Ok(())
}

/// Lo que sonó, lo que suena y lo que sonará en una emisora propia: la vista
/// «Al aire» y «¿Qué acaba de sonar?». Cota: `antes` y `despues` hasta 20.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Parrilla {
    pub anteriores: Vec<Emision>,
    pub actual: Emision,
    #[ts(type = "number")]
    pub dentro_ms: u64,
    pub siguientes: Vec<Emision>,
}

#[tauri::command]
pub async fn radio_parrilla(
    estado: tauri::State<'_, Estado>,
    id: i64,
    desfase_min: i32,
    antes: u32,
    despues: u32,
) -> NsResult<Parrilla> {
    en_segundo_plano(&estado, move |db| {
        let ahora = ahora_unix_ms();
        let reloj = crate::radio::emisoras::reloj(db, id, ahora, desfase_min.clamp(-840, 840))?;
        let (actual, dentro_ms) = reloj.en(ahora);
        Ok(Parrilla {
            anteriores: reloj.anteriores(ahora, antes.min(20) as usize),
            actual,
            dentro_ms,
            siguientes: reloj.siguientes(ahora, despues.min(20) as usize),
        })
    })
    .await
}

/// Busca emisoras en vivo en el directorio abierto (necesita su permiso de red).
/// Cota: lo que devuelve el directorio, como mucho 100.
#[tauri::command]
pub async fn radio_vivo_buscar(
    estado: tauri::State<'_, Estado>,
    busqueda: BusquedaVivo,
) -> NsResult<Vec<EmisoraVivo>> {
    let red = std::sync::Arc::clone(&estado.red);
    let lista = en_segundo_plano(&estado, move |db| {
        crate::radio::directorio::buscar(&red, db, &busqueda)
    })
    .await?;
    recordar_vistas(&estado.radio_vistas, &lista);
    Ok(lista)
}

fn recordar_vistas(vistas: &EmisorasVistas, lista: &[EmisoraVivo]) {
    let mut v = vistas
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if v.len() + lista.len() > MAX_EMISORAS_VISTAS {
        v.clear();
    }
    for e in lista {
        v.insert(e.uuid.clone(), e.clone());
    }
}

/// Las emisoras en vivo favoritas. Cota: como mucho 200 (las guarda la base).
#[tauri::command]
pub async fn radio_vivo_favoritas(estado: tauri::State<'_, Estado>) -> NsResult<Vec<EmisoraVivo>> {
    let lista = en_segundo_plano(&estado, crate::radio::directorio::favoritas).await?;
    recordar_vistas(&estado.radio_vistas, &lista);
    Ok(lista)
}

#[tauri::command]
pub async fn radio_vivo_favorita(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    uuid: String,
    favorita: bool,
) -> NsResult<()> {
    let vista = estado
        .radio_vistas
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&uuid)
        .cloned();
    let r = en_segundo_plano(&estado, move |db| {
        if favorita {
            let e = vista.ok_or(NsError::InvalidInput)?;
            crate::radio::directorio::guardar_favorita(db, &e)
        } else {
            crate::radio::directorio::quitar_favorita(db, &uuid)
        }
    })
    .await;
    avisar_radio(&app, r.is_ok());
    r
}

/// Sintoniza una emisora en vivo ya vista en una búsqueda o en las favoritas.
#[tauri::command]
pub async fn radio_vivo_sintonizar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    uuid: String,
) -> NsResult<()> {
    let vista = estado
        .radio_vistas
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&uuid)
        .cloned();
    let e = match vista {
        Some(e) => e,
        None => {
            let u = uuid.clone();
            en_segundo_plano(&estado, move |db| {
                crate::radio::directorio::favorita(db, &u)
            })
            .await?
            .ok_or(NsError::InvalidInput)?
        }
    };
    estado
        .red
        .politica()
        .comprobar(crate::net::Servicio::RadioEnVivo)?;
    estado.red.admitir_emisora(&e.url)?;
    estado.locutor.parar();
    let red = std::sync::Arc::clone(&estado.red);
    let url = e.url.clone();
    let abridor: crate::audio::flujo::Abridor = Box::new(move || red.abrir_flujo(&url));
    reproductor(&app)?.enviar(Orden::EnVivo {
        uuid: e.uuid,
        abridor: crate::reproductor::AbridorVivo(abridor),
    });
    Ok(())
}

/// «Guardar lo que suena» de una emisora en vivo.
#[tauri::command]
pub async fn radio_guardar_titulo(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    titulo: String,
    emisora: String,
) -> NsResult<()> {
    let r = en_segundo_plano(&estado, move |db| {
        crate::radio::directorio::guardar_titulo(db, &titulo, &emisora)
    })
    .await;
    avisar_radio(&app, r.is_ok());
    r
}

/// Lo guardado desde la radio. Cota: los 200 más recientes.
#[tauri::command]
pub async fn radio_titulos_guardados(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<TituloGuardado>> {
    en_segundo_plano(&estado, crate::radio::directorio::titulos_guardados).await
}

/// Las voces del locutor, si están instaladas y cuál es la principal. Cota: las
/// 13 del catálogo.
#[tauri::command]
pub async fn locutor_voces(estado: tauri::State<'_, Estado>) -> NsResult<Vec<VozDisponible>> {
    let locutor = estado.locutor.clone();
    tauri::async_runtime::spawn_blocking(move || crate::locutor::servicio::catalogo(&locutor))
        .await
        .map_err(|_| NsError::Internal)
}

/// Elige la voz principal: dedicatorias, avisos y emisoras sin voz propia.
#[tauri::command]
pub async fn locutor_fijar_principal(
    estado: tauri::State<'_, Estado>,
    voz: crate::agregados::IdAgregado,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        crate::locutor::servicio::fijar_voz_principal(db, voz)
    })
    .await
}

/// Descarga una voz a petición del usuario (y deja de contarla como quitada).
#[tauri::command]
pub async fn locutor_instalar(app: AppHandle, voz: crate::agregados::IdAgregado) -> NsResult<()> {
    let v = crate::locutor::voces::voz(voz).ok_or(NsError::InvalidInput)?;
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::locutor::servicio::marcar_quitada(&db, v.id.carpeta(), false)
    })
    .await
    .map_err(|_| NsError::Internal)??;
    agregado_instalar(app, voz).await
}

/// Quita una voz y la recuerda como quitada: la descarga automática no la vuelve
/// a traer.
#[tauri::command]
pub async fn locutor_quitar(
    estado: tauri::State<'_, Estado>,
    voz: crate::agregados::IdAgregado,
) -> NsResult<()> {
    let v = crate::locutor::voces::voz(voz).ok_or(NsError::InvalidInput)?;
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::agregados::quitar(&rutas, v.id)?;
        crate::locutor::servicio::marcar_quitada(db, v.id.carpeta(), true)
    })
    .await
}

/// Descarga en segundo plano las voces del idioma de la aplicación que falten,
/// si los agregados tienen permiso de red (no lo pide: sin permiso no hace
/// nada). Se llama al arrancar, al cambiar de idioma y al abrir Ajustes › Voces.
pub fn descargar_voces_del_idioma(app: &AppHandle) {
    use tauri::Emitter;
    let estado = app.state::<Estado>();
    let politica = estado.red.politica();
    if !politica.general
        || !politica
            .servicios
            .contains(&crate::net::Servicio::Agregados)
    {
        return;
    }
    let idioma = crate::idioma::actual().codigo();
    let faltan = crate::locutor::servicio::voces_por_descargar(&estado.rutas, &estado.db, idioma);
    for v in faltan {
        let aviso = app.clone();
        let _ = estado.agregados.instalar(
            estado.rutas.clone(),
            std::sync::Arc::clone(&estado.red),
            v.id,
            move || {
                let _ = aviso.emit("agregados:cambio", ());
            },
        );
    }
}

#[tauri::command]
pub async fn locutor_preparar(app: AppHandle) -> NsResult<()> {
    tauri::async_runtime::spawn_blocking(move || descargar_voces_del_idioma(&app))
        .await
        .map_err(|_| NsError::Internal)
}

/// Hasta cuándo suena la prueba de una voz (ms desde 1970): solo una a la vez.
static PRUEBA_HASTA_MS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// Prueba una voz instalada: dice una frase corta por encima de lo que suena.
/// Devuelve cuánto dura, en milisegundos, para que la interfaz anime la tarjeta
/// y no deje lanzar otra hasta que acabe. Mientras suena una prueba, no lanza
/// otra y devuelve lo que le queda.
#[tauri::command]
pub async fn locutor_probar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    voz: crate::agregados::IdAgregado,
) -> NsResult<u32> {
    use std::sync::atomic::Ordering;
    let v = crate::locutor::voces::voz(voz).ok_or(NsError::InvalidInput)?;
    let ahora = ahora_unix_ms();
    let hasta = PRUEBA_HASTA_MS.load(Ordering::SeqCst);
    if hasta > ahora {
        return Ok(u32::try_from(hasta - ahora).unwrap_or(0));
    }
    // Se reserva antes de sintetizar: dos clics seguidos no lanzan dos pruebas.
    PRUEBA_HASTA_MS.store(ahora + 10_000, Ordering::SeqCst);
    let locutor = estado.locutor.clone();
    let texto = match v.dialecto.idioma() {
        "en" => format!(
            "Hi! I'm {}, and this is NB Sound radio. Your music, always on.",
            v.nombre
        ),
        "pt" => format!(
            "Olá! Eu sou {}, e esta é a rádio do NB Sound. Sua música, sempre tocando.",
            v.nombre
        ),
        _ => format!(
            "¡Hola! Soy {}, y esta es la radio de NB Sound. Tu música, siempre sonando.",
            v.nombre
        ),
    };
    let linea = vec![crate::locutor::guiones::Linea { locutor: 0, texto }];
    let sintesis =
        tauri::async_runtime::spawn_blocking(move || locutor.sintetizar(&linea, &[v], 1.0))
            .await
            .map_err(|_| NsError::Internal)
            .and_then(|r| r);
    let (frames, tasa) = match sintesis {
        Ok(x) => x,
        Err(e) => {
            PRUEBA_HASTA_MS.store(0, Ordering::SeqCst);
            return Err(e);
        }
    };
    let dura_ms = u32::try_from(frames.len() as u64 * 1000 / u64::from(tasa.max(1))).unwrap_or(0);
    PRUEBA_HASTA_MS.store(ahora_unix_ms() + i64::from(dura_ms), Ordering::SeqCst);
    reproductor(&app)?.enviar(Orden::ProbarVoz(crate::reproductor::ClipLocutor {
        frames,
        tasa,
        inicio_ms: 0,
        en_seg: 0.0,
        atenuacion_db: crate::locutor::servicio::ATENUACION_AVISO_DB,
        subtitulos: Vec::new(),
    }));
    Ok(dura_ms)
}

/// El pulso y las secciones de una canción (verso, coro…), si está analizada:
/// el bucle por sección del karaoke y el modo «Pulso» de la letra.
#[tauri::command]
pub async fn reproductor_secciones(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<EstructuraVisible> {
    en_segundo_plano(&estado, move |db| {
        crate::radio::secciones::visible(db, pista_id)
    })
    .await
}

/// Pone o quita el temporizador de sueño. «Tras el coro» busca el final del
/// próximo coro de lo que suena.
#[tauri::command]
pub async fn reproductor_sueno(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    modo: Option<crate::reproductor::Sueno>,
) -> NsResult<()> {
    let r = reproductor(&app)?;
    let fin_de_coro = match (modo, r.instantanea()) {
        (Some(crate::reproductor::Sueno::TrasCoro), Some(i)) => match i.pista_id {
            Some(p) => {
                let pos = i.posicion_seg;
                en_segundo_plano(&estado, move |db| {
                    Ok(crate::radio::secciones::fin_de_coro(
                        &crate::radio::secciones::de_pista(db, p)?,
                        pos,
                    ))
                })
                .await?
            }
            None => None,
        },
        // En el DJ, la pista acaba donde empieza la mezcla hacia la siguiente.
        (Some(crate::reproductor::Sueno::FinDeCancion), Some(i)) => {
            i.dj.as_ref().and_then(|d| d.salida_seg)
        }
        _ => None,
    };
    let despedida = match (modo, r.instantanea().and_then(|i| i.radio)) {
        (Some(crate::reproductor::Sueno::Despedida), Some(radio)) => {
            despedida_de_la_radio(&estado, radio.emisora_id).await
        }
        _ => None,
    };
    r.enviar(Orden::Sueno {
        modo,
        fin_de_coro,
        despedida,
    });
    Ok(())
}

/// Lo que dice el locutor al apagar la radio con el temporizador. Sin voz
/// instalada, la radio se apaga igual, sin despedida.
async fn despedida_de_la_radio(
    estado: &tauri::State<'_, Estado>,
    emisora: Option<i64>,
) -> Option<crate::reproductor::ClipLocutor> {
    let locutor = estado.locutor.clone();
    let db = estado.db.clone();
    let (frames, tasa) = tauri::async_runtime::spawn_blocking(move || {
        let idioma = crate::idioma::actual().codigo();
        let e = emisora.and_then(|id| crate::radio::emisoras::una(&db, id).ok());
        let voces = match &e {
            Some(e) => locutor.voces_de(e, idioma),
            None => crate::locutor::servicio::voz_principal(&locutor, &db)
                .into_iter()
                .collect(),
        };
        let voz = *voces.first()?;
        let nombre = e.map(|e| e.nombre).unwrap_or_default();
        let texto = despedida_en(voz.dialecto.idioma(), &nombre);
        let linea = vec![crate::locutor::guiones::Linea { locutor: 0, texto }];
        locutor.sintetizar(&linea, &[voz], 1.0).ok()
    })
    .await
    .ok()??;
    Some(crate::reproductor::ClipLocutor {
        frames,
        tasa,
        inicio_ms: 0,
        en_seg: 0.0,
        atenuacion_db: crate::locutor::servicio::ATENUACION_AVISO_DB,
        subtitulos: Vec::new(),
    })
}

/// La frase de despedida en el idioma de la voz.
fn despedida_en(idioma: &str, emisora: &str) -> String {
    let con = !emisora.trim().is_empty();
    match idioma {
        "en" if con => format!("That's all for today on {emisora}. Thanks for listening, and sleep well."),
        "en" => "That's all for today. Thanks for listening, and sleep well.".to_owned(),
        "pt" if con => format!("Por hoje é só, aqui na {emisora}. Obrigado por ouvir, e bom descanso."),
        "pt" => "Por hoje é só. Obrigado por ouvir, e bom descanso.".to_owned(),
        _ if con => format!("Y hasta aquí la emisión de hoy en {emisora}. Gracias por escucharnos, y que descanses."),
        _ => "Y hasta aquí la emisión de hoy. Gracias por escucharnos, y que descanses.".to_owned(),
    }
}

// --- DJ conversacional y locutor del DJ (1.1) ---------------------------

/// Responde a una pregunta u orden sobre la biblioteca en lenguaje natural
/// («¿qué salsa tengo que casi nunca escucho?», «algo más movido del mismo año
/// que esta»). `sonando` es la canción de referencia. No reproduce nada: la
/// vista decide con la respuesta.
#[tauri::command]
pub async fn dj_conversar(
    estado: tauri::State<'_, Estado>,
    texto: String,
    sonando: Option<i64>,
) -> NsResult<crate::dj::conversacion::RespuestaConversacion> {
    if texto.trim().is_empty() || texto.chars().count() > 500 {
        return Err(NsError::InvalidInput);
    }
    en_segundo_plano(&estado, move |db| {
        crate::dj::conversacion::responder(db, &texto, sonando)
    })
    .await
}

/// La entrada o el cierre hablado de una sesión del DJ Privado, con la voz
/// principal. Sin voz instalada no hace nada (devuelve `false`).
#[tauri::command]
pub async fn dj_locutor(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    sesion_id: i64,
    cierre: bool,
) -> NsResult<bool> {
    let locutor = estado.locutor.clone();
    let db = estado.db.clone();
    let clip = tauri::async_runtime::spawn_blocking(move || -> NsResult<_> {
        let Some(voz) = crate::locutor::servicio::voz_principal(&locutor, &db) else {
            return Ok(None);
        };
        let titulo = crate::dj::conversacion::titulo_de_sesion(&db, sesion_id)?
            .ok_or(NsError::InvalidInput)?;
        let semilla = crate::radio::reloj::semilla_de(&format!("dj-{sesion_id}"));
        let guion =
            crate::locutor::guiones::sesion_dj(voz.dialecto.idioma(), &titulo, cierre, semilla);
        let (frames, tasa) = locutor.sintetizar(&guion, &[voz], 1.0)?;
        Ok(Some((frames, tasa, guion)))
    })
    .await
    .map_err(|_| NsError::Internal)??;
    let Some((frames, tasa, guion)) = clip else {
        return Ok(false);
    };
    reproductor(&app)?.enviar(Orden::Hablar(crate::reproductor::ClipLocutor {
        frames,
        tasa,
        inicio_ms: 0,
        en_seg: 0.0,
        atenuacion_db: crate::locutor::servicio::ATENUACION_AVISO_DB,
        subtitulos: guion,
    }));
    Ok(true)
}

// --- Suite NB Digital (ADR-023) -----------------------------------------------------

/// Lo que enseña Ajustes › NB Hub y la suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoSuite {
    pub modulos: crate::suite::ModulosSuite,
    pub modelos: crate::suite::modelos::EstadoModelos,
    pub puentes: Vec<crate::suite::puentes::EstadoPuente>,
    /// Las copias automáticas se cifran con la Llave Soberana.
    pub copia_cifrada: bool,
}

fn estado_suite(rutas: &crate::paths::Rutas) -> EstadoSuite {
    let modulos = crate::suite::modulos();
    EstadoSuite {
        copia_cifrada: modulos.copias && crate::suite::leer_ajustes(rutas).cifrar_copias,
        modulos,
        modelos: crate::suite::modelos::estado(rutas),
        puentes: crate::suite::puentes::estado(rutas),
    }
}

#[tauri::command]
pub async fn suite_estado(estado: tauri::State<'_, Estado>) -> NsResult<EstadoSuite> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || Ok(estado_suite(&rutas)))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Programa (o anula) llevar los agregados al almacén único de la suite en el siguiente
/// arranque.
#[tauri::command]
pub async fn suite_modelos_migrar(
    estado: tauri::State<'_, Estado>,
    programar: bool,
) -> NsResult<EstadoSuite> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if programar {
            crate::suite::modelos::programar(&rutas)?;
        } else {
            crate::suite::modelos::cancelar(&rutas)?;
        }
        Ok(estado_suite(&rutas))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Enciende o apaga una función entre apps.
#[tauri::command]
pub async fn suite_puente(
    estado: tauri::State<'_, Estado>,
    puente: crate::suite::puentes::Puente,
    activo: bool,
) -> NsResult<EstadoSuite> {
    let (db, rutas) = (estado.db.clone(), estado.rutas.clone());
    tauri::async_runtime::spawn_blocking(move || {
        crate::suite::puentes::fijar(&db, &rutas, puente, activo)?;
        Ok(estado_suite(&rutas))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Pone (con `frase`) o quita (sin ella) la Llave Soberana de las copias cifradas.
/// La frase no se guarda en ningún sitio salvo el llavero del sistema.
#[tauri::command]
pub async fn suite_llave(
    estado: tauri::State<'_, Estado>,
    frase: Option<String>,
) -> NsResult<EstadoSuite> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(feature = "suite-copias")]
        match frase.as_deref() {
            Some(f) => crate::suite::copias::poner(&rutas, f)?,
            None => crate::suite::copias::quitar(&rutas)?,
        }
        #[cfg(not(feature = "suite-copias"))]
        {
            let _ = (frase, rutas);
            Err(NsError::ComponentUnavailable)
        }
        #[cfg(feature = "suite-copias")]
        Ok(estado_suite(&rutas))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// La traducción local de una letra a un idioma (sin él, el elegido en Ajustes). Con
/// `pedir`, la pone en marcha si falta (y, sin letra, se la pide a Letras).
#[tauri::command]
pub async fn letras_traduccion_auto(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
    idioma: Option<String>,
    pedir: bool,
) -> NsResult<crate::traduccion::servicio::EstadoTraduccion> {
    let (gestor, rutas) = (estado.agregados.clone(), estado.rutas.clone());
    con_traductor(&estado, move |t| {
        let descargando = gestor.estado(&rutas).iter().any(|a| {
            a.id == crate::agregados::IdAgregado::TraduccionBasica && a.progreso.is_some()
        });
        t.estado(pista_id, idioma.as_deref(), pedir, descargando)
    })
    .await
}

async fn con_traductor<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    f: impl FnOnce(&crate::traduccion::servicio::Traductor) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let t = estado.traduccion.clone();
    en_segundo_plano(estado, move |_| f(&t)).await
}

/// Deja de traducir una letra, en un idioma o en todos: la quita de la cola o corta
/// la que va.
#[tauri::command]
pub async fn letras_traduccion_cancelar(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
    idioma: Option<String>,
) -> NsResult<()> {
    con_traductor(&estado, move |t| t.cancelar(pista_id, idioma.as_deref())).await
}

/// El traductor en uso, los instalados y a qué idioma se traduce.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MotoresTraduccion {
    pub activo: Option<crate::traduccion::modelos::MotorTraduccion>,
    /// Cota: los tres motores del catálogo.
    pub instalados: Vec<crate::traduccion::modelos::MotorTraduccion>,
    /// El idioma al que se traduce si no se dice otro.
    pub destino: String,
    /// Sigue al idioma de la aplicación en vez de a uno elegido.
    pub destino_auto: bool,
    /// Los que sabe el traductor en uso. Cota: doce.
    pub destinos: Vec<String>,
}

#[tauri::command]
pub async fn traduccion_motores(estado: tauri::State<'_, Estado>) -> NsResult<MotoresTraduccion> {
    use crate::traduccion::modelos::{self, MotorTraduccion};
    let rutas = estado.rutas.clone();
    en_segundo_plano(&estado, move |db| {
        let activo = modelos::activo(db, &rutas)?;
        let destinos = activo.unwrap_or(MotorTraduccion::Basico).destinos();
        let elegido = modelos::destino_elegido(db)?;
        Ok(MotoresTraduccion {
            activo,
            instalados: MotorTraduccion::TODOS
                .into_iter()
                .filter(|m| m.instalado(&rutas))
                .collect(),
            destino: modelos::destino(db, &rutas)?,
            destino_auto: elegido.is_none_or(|d| !destinos.contains(&d.as_str())),
            destinos: destinos.iter().map(|d| (*d).to_owned()).collect(),
        })
    })
    .await
}

/// Elige el motor de traducción. Lo que hizo uno peor se rehace al volver a mirarlo.
#[tauri::command]
pub async fn traduccion_elegir_motor(
    app: AppHandle,
    motor: crate::traduccion::modelos::MotorTraduccion,
) -> NsResult<()> {
    cambiar_traduccion(app, move |db| crate::traduccion::modelos::elegir(db, motor)).await
}

/// A qué idioma se traduce si no se dice otro; sin él, el de la aplicación.
#[tauri::command]
pub async fn traduccion_elegir_destino(app: AppHandle, idioma: Option<String>) -> NsResult<()> {
    cambiar_traduccion(app, move |db| {
        crate::traduccion::modelos::elegir_destino(db, idioma.as_deref())
    })
    .await
}

async fn cambiar_traduccion(
    app: AppHandle,
    f: impl FnOnce(&crate::db::BaseDeDatos) -> NsResult<()> + Send + 'static,
) -> NsResult<()> {
    use tauri::Emitter;
    let estado = app.state::<Estado>();
    en_segundo_plano(&estado, f).await?;
    estado.traduccion.despertar();
    let _ = app.emit("traduccion:cambio", 0i64);
    Ok(())
}

#[tauri::command]
pub async fn traduccion_cola(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::traduccion::servicio::ColaTraduccion> {
    con_traductor(&estado, crate::traduccion::servicio::Traductor::resumen).await
}

/// Traduce una canción, las favoritas, una playlist o toda la biblioteca.
#[tauri::command]
pub async fn traduccion_pedir(
    estado: tauri::State<'_, Estado>,
    grupo: crate::cola_de_letra::GrupoPistas,
    idioma: Option<String>,
) -> NsResult<crate::traduccion::servicio::PedidoTraduccion> {
    con_traductor(&estado, move |t| t.pedir(grupo, idioma.as_deref())).await
}

/// Quita todo lo que falta por traducir.
#[tauri::command]
pub async fn traduccion_vaciar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    con_traductor(&estado, crate::traduccion::servicio::Traductor::vaciar).await
}

#[tauri::command]
pub async fn traduccion_pausar(estado: tauri::State<'_, Estado>, pausar: bool) -> NsResult<()> {
    con_traductor(&estado, move |t| t.pausar(pausar)).await
}

#[tauri::command]
pub async fn traduccion_reintentar(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    use crate::cola_de_letra::{reintentar, Tarea};
    let n = en_segundo_plano(&estado, |db| reintentar(db, Tarea::Traduccion)).await?;
    estado.traduccion.despertar();
    Ok(n)
}

/// De qué idioma viene la letra de una canción y a cuáles está traducida.
#[tauri::command]
pub async fn traduccion_idiomas(
    estado: tauri::State<'_, Estado>,
    pista_id: i64,
) -> NsResult<crate::traduccion::servicio::IdiomasDeLetra> {
    en_segundo_plano(&estado, move |db| {
        crate::traduccion::servicio::idiomas_de(db, pista_id)
    })
    .await
}

/// Olvida una letra traducida a un idioma.
#[tauri::command]
pub async fn traduccion_borrar(app: AppHandle, pista_id: i64, idioma: String) -> NsResult<()> {
    use tauri::Emitter;
    let estado = app.state::<Estado>();
    en_segundo_plano(&estado, move |db| {
        crate::traduccion::almacen::borrar(db, pista_id, &idioma)
    })
    .await?;
    // Con su canción y no con 0: nadie la vuelve a pedir por haberla borrado.
    let _ = app.emit("traduccion:cambio", pista_id);
    Ok(())
}

// --- Buscar por lo que dicen las letras ----------------------------------------

/// Lo más largo que se busca en las letras.
const MAX_CONSULTA_VERSOS: usize = 200;

async fn con_versos<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::versos::servicio::Buscador) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let versos = estado.versos.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&versos))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn versos_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::versos::servicio::EstadoVersos> {
    con_versos(&estado, crate::versos::servicio::Buscador::estado).await
}

/// Las canciones cuya letra dice lo escrito o habla de ello. Cota: dos listas de
/// `versos::servicio::MAX_CANCIONES`.
#[tauri::command]
pub async fn versos_buscar(
    estado: tauri::State<'_, Estado>,
    consulta: String,
    filtros: crate::versos::servicio::FiltrosVersos,
) -> NsResult<crate::versos::servicio::ResultadoVersos> {
    if consulta.chars().count() > MAX_CONSULTA_VERSOS {
        return Err(NsError::InvalidInput);
    }
    con_versos(&estado, move |v| v.buscar(&consulta, &filtros)).await
}

/// Cota: los catorce temas.
#[tauri::command]
pub async fn versos_temas(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<crate::versos::servicio::TemaResumen>> {
    con_versos(&estado, crate::versos::servicio::Buscador::temas).await
}

/// Las canciones de un tema. Cota: `versos::servicio::MAX_TEMA`.
#[tauri::command]
pub async fn versos_de_tema(
    estado: tauri::State<'_, Estado>,
    tema: crate::versos::temas::Tema,
    filtros: crate::versos::servicio::FiltrosVersos,
) -> NsResult<Vec<biblioteca::PistaResumen>> {
    let versos = estado.versos.clone();
    en_segundo_plano(&estado, move |db| {
        let ids = versos.de_tema(tema, &filtros)?;
        biblioteca::resumenes(db, &ids)
    })
    .await
}

/// Una emisora con las canciones de un tema; `nombre` llega en el idioma de la
/// interfaz.
#[tauri::command]
pub async fn versos_emisora(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    tema: crate::versos::temas::Tema,
    nombre: String,
) -> NsResult<Emisora> {
    let nombre = nombre.trim().to_owned();
    if nombre.is_empty() || nombre.chars().count() > 80 {
        return Err(NsError::InvalidInput);
    }
    let versos = estado.versos.clone();
    let r = en_segundo_plano(&estado, move |db| {
        let ids = versos.de_tema(tema, &crate::versos::servicio::FiltrosVersos::default())?;
        let clave = format!("letra:{tema:?}").to_lowercase();
        crate::radio::emisoras::con_canciones(db, clave, &nombre, &ids)
    })
    .await;
    avisar_radio(&app, r.is_ok());
    r
}

// --- Studio ----------------------------------------------------------------------

/// El sonido puesto, los de fábrica y los guardados.
#[tauri::command]
pub async fn estudio_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::estudio::control::EstadoEstudio> {
    en_segundo_plano(&estado, crate::estudio::control::estado).await
}

/// Pone un sonido y lo recuerda.
#[tauri::command]
pub async fn estudio_poner(
    estado: tauri::State<'_, Estado>,
    sonido: crate::estudio::control::Sonido,
) -> NsResult<()> {
    let r = estado.reglas.clone();
    en_segundo_plano(&estado, move |_| r.poner(sonido)).await
}

/// El sonido de cada salida y de cada género, y el que se puso solo.
#[tauri::command]
pub async fn estudio_reglas(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::estudio::reglas::EstadoReglas> {
    let r = estado.reglas.clone();
    en_segundo_plano(&estado, move |_| r.estado()).await
}

/// Fija el sonido de una salida o de un género; sin sonido, lo quita.
#[tauri::command]
pub async fn estudio_regla(
    estado: tauri::State<'_, Estado>,
    clase: crate::estudio::reglas::ClaseRegla,
    clave: String,
    sonido: Option<crate::estudio::reglas::SonidoDeRegla>,
) -> NsResult<()> {
    let r = estado.reglas.clone();
    en_segundo_plano(&estado, move |_| r.fijar(clase, &clave, sonido)).await
}

/// Prueba un sonido sin guardarlo: lo que se oye mientras se arrastra.
#[tauri::command]
pub async fn estudio_probar(sonido: crate::estudio::control::Sonido) -> NsResult<()> {
    let sonido = crate::estudio::control::Sonido {
        cadena: sonido.cadena.saneada(),
        ..sonido
    };
    crate::estudio::control::aplicar(&crate::estudio::vivo::compartido(), &sonido);
    Ok(())
}

/// Frecuencias que se dibujan de una curva como mucho.
const MAX_CURVA: usize = 1000;

/// La curva del ecualizador en unas frecuencias, la misma que suena. Cota:
/// [`MAX_CURVA`].
#[tauri::command]
pub async fn estudio_curva(
    cadena: crate::estudio::cadena::Cadena,
    hz: Vec<f32>,
) -> NsResult<Vec<f32>> {
    if hz.len() > MAX_CURVA {
        return Err(NsError::InvalidInput);
    }
    let tasa = f64::from(crate::estudio::vivo::compartido().tasa());
    Ok(cadena.saneada().curva(&hz, tasa))
}

/// Enciende o apaga los medidores: sin nadie mirando no se copia nada.
#[tauri::command]
pub async fn estudio_mirar(si: bool) -> NsResult<()> {
    crate::estudio::vivo::compartido().mirar(si);
    Ok(())
}

#[tauri::command]
pub async fn estudio_medidores() -> NsResult<crate::estudio::control::Medidores> {
    tauri::async_runtime::spawn_blocking(|| {
        crate::estudio::control::medir(&crate::estudio::vivo::compartido())
    })
    .await
    .map_err(|_| NsError::Internal)
}

/// Guarda un sonido o una receta con nombre.
#[tauri::command]
pub async fn estudio_guardar(
    estado: tauri::State<'_, Estado>,
    nombre: String,
    que: crate::estudio::control::Guardable,
) -> NsResult<i64> {
    let r = estado.reglas.clone();
    en_segundo_plano(&estado, move |db| {
        let id = crate::estudio::control::guardar(db, &nombre, que)?;
        r.guardados_cambiaron();
        Ok(id)
    })
    .await
}

#[tauri::command]
pub async fn estudio_olvidar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    let r = estado.reglas.clone();
    en_segundo_plano(&estado, move |db| {
        crate::estudio::control::olvidar(db, id)?;
        r.guardados_cambiaron();
        Ok(())
    })
    .await
}

/// Una corrección de auriculares: la ganancia de entrada y sus bandas.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Correccion {
    pub entrada_db: f32,
    /// Cota: `estudio::cadena::MAX_BANDAS`.
    pub bandas: Vec<crate::estudio::cadena::BandaEq>,
}

/// Lo más grande que se lee de un archivo de corrección.
const MAX_CORRECCION: u64 = 256 * 1024;

/// Lee la corrección de unos auriculares del archivo que elija la persona. La
/// ruta no cruza el puente. `None` si se canceló.
#[tauri::command]
pub async fn estudio_correccion(app: AppHandle) -> NsResult<Option<Correccion>> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(r) = app
            .dialog()
            .file()
            .add_filter("TXT", &["txt"])
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        let ruta = r.into_path().map_err(|_| NsError::InvalidInput)?;
        let tamano = std::fs::metadata(&ruta)
            .map_err(|_| NsError::FileNotFound)?
            .len();
        if tamano > MAX_CORRECCION {
            return Err(NsError::InvalidInput);
        }
        let bytes = std::fs::read(&ruta).map_err(|_| NsError::FileNotFound)?;
        let (entrada_db, bandas) =
            crate::estudio::control::correccion(&String::from_utf8_lossy(&bytes))?;
        Ok(Some(Correccion { entrada_db, bandas }))
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Los estilos de un toque con su receta, para una canción. Cota: los catorce.
#[tauri::command]
pub async fn estudio_estilos(
    estado: tauri::State<'_, Estado>,
    pista: Option<i64>,
) -> NsResult<Vec<EstiloEstudio>> {
    let con_pistas = crate::karaoke::modelo_instalado(&estado.rutas).is_some();
    en_segundo_plano(&estado, move |db| {
        let bpm = match pista {
            Some(p) => {
                use rusqlite::OptionalExtension;
                db.conexion()?
                    .query_row("SELECT bpm FROM rasgos WHERE pista_id = ?1", [p], |f| {
                        f.get::<_, Option<f64>>(0)
                    })
                    .optional()
                    .map_err(|_| NsError::StorageFailure)?
                    .flatten()
            }
            None => None,
        };
        Ok(crate::estudio::receta::Estilo::TODOS
            .into_iter()
            .map(|estilo| {
                let receta = crate::estudio::receta::Receta::de(estilo, bpm);
                EstiloEstudio {
                    estilo,
                    disponible: con_pistas || !receta.necesita_pistas(),
                    receta,
                }
            })
            .collect())
    })
    .await
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstiloEstudio {
    pub estilo: crate::estudio::receta::Estilo,
    pub receta: crate::estudio::receta::Receta,
    /// `false` si hay que separar la canción en pistas y falta el agregado.
    pub disponible: bool,
}

async fn con_versiones<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::estudio::versiones::Versiones) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let v = estado.versiones.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&v))
        .await
        .map_err(|_| NsError::Internal)?
}

/// Pide una versión de cada canción. Cota de `pistas`:
/// `estudio::versiones::MAX_LOTE`.
#[tauri::command]
pub async fn versiones_pedir(
    estado: tauri::State<'_, Estado>,
    pistas: Vec<i64>,
    nombre: String,
    estilo: Option<crate::estudio::receta::Estilo>,
    receta: Option<crate::estudio::receta::Receta>,
) -> NsResult<crate::estudio::versiones::Pedido> {
    con_versiones(&estado, move |v| v.pedir(&pistas, &nombre, estilo, receta)).await
}

/// La canción de la que sale una pista; ella misma si no es una versión.
#[tauri::command]
pub async fn versiones_original(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<Option<i64>> {
    con_versiones(&estado, move |v| v.original(pista)).await
}

/// Quién hizo una canción. Cota: `catalogo::creditos::MAX_CREDITOS`.
#[tauri::command]
pub async fn creditos_pista(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<crate::catalogo::creditos::CreditosPista> {
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::creditos::leer(db, pista)
    })
    .await
}

/// Quién hizo un álbum. Cota: cinco veces `catalogo::creditos::MAX_CREDITOS`.
#[tauri::command]
pub async fn creditos_album(
    estado: tauri::State<'_, Estado>,
    album: i64,
) -> NsResult<Vec<crate::catalogo::creditos::CreditoAlbum>> {
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::creditos::de_album(db, album)
    })
    .await
}

/// Cota de `creditos`: `catalogo::creditos::MAX_CREDITOS`.
#[tauri::command]
pub async fn creditos_corregir(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    creditos: Vec<crate::catalogo::creditos::Credito>,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        crate::catalogo::creditos::corregir(db, pista, &creditos)
    })
    .await
}

/// Los busca ahora en MusicBrainz. Devuelve si encontró algo.
#[tauri::command]
pub async fn creditos_buscar(estado: tauri::State<'_, Estado>, pista: i64) -> NsResult<bool> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| {
            let fuente = crate::catalogo::musicbrainz::EnLaRed::new(e.red);
            crate::catalogo::creditos::buscar(e.db, &fuente, pista)
        })
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Quién canta cada parte, si se sabe. Cota: `quien_canta::MAX_PARTES`.
#[tauri::command]
pub async fn quien_canta(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<Option<crate::quien_canta::QuienCanta>> {
    en_segundo_plano(&estado, move |db| crate::quien_canta::saber(db, pista)).await
}

async fn con_voces<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    f: impl FnOnce(&crate::quien_canta::servicio::Voces) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let v = estado.voces.clone();
    en_segundo_plano(estado, move |_| f(&v)).await
}

#[tauri::command]
pub async fn quien_canta_cola(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::quien_canta::servicio::ColaVoces> {
    con_voces(&estado, crate::quien_canta::servicio::Voces::resumen).await
}

/// Averigua quién canta una canción, las favoritas, una playlist o toda la
/// biblioteca, separando las que hagan falta. Avisa por `quien-canta:cambio`.
#[tauri::command]
pub async fn quien_canta_pedir(
    estado: tauri::State<'_, Estado>,
    grupo: crate::cola_de_letra::GrupoPistas,
) -> NsResult<crate::quien_canta::servicio::PedidoVoces> {
    con_voces(&estado, move |v| v.pedir(grupo)).await
}

/// Quita una canción de la cola, o todas sin argumento.
#[tauri::command]
pub async fn quien_canta_cancelar(
    estado: tauri::State<'_, Estado>,
    pista: Option<i64>,
) -> NsResult<()> {
    con_voces(&estado, move |v| v.cancelar(pista)).await
}

#[tauri::command]
pub async fn quien_canta_pausar(estado: tauri::State<'_, Estado>, pausar: bool) -> NsResult<()> {
    con_voces(&estado, move |v| v.pausar(pausar)).await
}

#[tauri::command]
pub async fn quien_canta_reintentar(estado: tauri::State<'_, Estado>) -> NsResult<u32> {
    con_voces(&estado, crate::quien_canta::servicio::Voces::reintentar).await
}

/// Cotas: `quien_canta::MAX_PERSONAS` y `quien_canta::MAX_PARTES`.
#[tauri::command]
pub async fn quien_canta_corregir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    pista: i64,
    personas: Vec<String>,
    partes: Vec<crate::quien_canta::ParteCantada>,
) -> NsResult<()> {
    use tauri::Emitter as _;
    en_segundo_plano(&estado, move |db| {
        crate::quien_canta::corregir(db, pista, personas, partes)
    })
    .await?;
    let _ = app.emit("quien-canta:cambio", (pista, true));
    Ok(())
}

/// Cota: `estudio::versiones::MAX_CANCIONES`.
#[tauri::command]
pub async fn versiones_canciones(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Vec<crate::estudio::versiones::CancionConVersiones>> {
    con_versiones(&estado, |v| v.canciones()).await
}

/// Cota: `estudio::versiones::MAX_LISTA`.
#[tauri::command]
pub async fn versiones_listar(
    estado: tauri::State<'_, Estado>,
    origen: Option<i64>,
) -> NsResult<Vec<crate::estudio::versiones::Version>> {
    con_versiones(&estado, move |v| v.listar(origen)).await
}

#[tauri::command]
pub async fn versiones_progreso(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Option<crate::estudio::versiones::Creando>> {
    Ok(estado.versiones.creando())
}

#[tauri::command]
pub async fn versiones_quitar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    con_versiones(&estado, move |v| v.quitar(id)).await
}

#[tauri::command]
pub async fn versiones_reintentar(estado: tauri::State<'_, Estado>, id: i64) -> NsResult<()> {
    con_versiones(&estado, move |v| v.reintentar(id)).await
}

// --- El editor de Studio ------------------------------------------------------------

/// Abre una canción en el editor: la separa en pistas, si está el separador, y
/// devuelve sus ondas. Avisa del avance con `mesa:avance` (0 a 1).
#[tauri::command]
pub async fn mesa_abrir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    pista: i64,
    receta: crate::estudio::receta::Receta,
) -> NsResult<crate::estudio::mesa::Proyecto> {
    let separar = crate::karaoke::modelo_instalado(&estado.rutas).is_some();
    let (mesa, versiones) = (
        std::sync::Arc::clone(&estado.mesa),
        estado.versiones.clone(),
    );
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter;
        mesa.abrir(&versiones, pista, separar, receta, &|p| {
            let _ = app.emit("mesa:avance", p);
        })
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Cierra el editor y suelta su memoria; también cancela lo que se estuviera
/// abriendo.
#[tauri::command]
pub async fn mesa_cerrar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    let mesa = std::sync::Arc::clone(&estado.mesa);
    tauri::async_runtime::spawn_blocking(move || {
        mesa.cerrar();
    })
    .await
    .map_err(|_| NsError::Internal)
}

/// Cambia lo que se oye en el editor, sin cortarlo.
#[tauri::command]
pub async fn mesa_receta(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    receta: crate::estudio::receta::Receta,
    repetir: Option<crate::estudio::receta::Tramo>,
) -> NsResult<()> {
    let m = estado.mesa.de(pista)?;
    tauri::async_runtime::spawn_blocking(move || m.fijar(receta, repetir))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn mesa_tocar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    pista: i64,
    si: bool,
) -> NsResult<()> {
    let m = estado.mesa.de(pista)?;
    if si {
        reproductor(&app)?.enviar(crate::reproductor::Orden::Mesa(m));
    } else {
        m.tocar(false);
    }
    Ok(())
}

#[tauri::command]
pub async fn mesa_buscar(estado: tauri::State<'_, Estado>, pista: i64, seg: f64) -> NsResult<()> {
    estado.mesa.de(pista)?.buscar(seg);
    Ok(())
}

#[tauri::command]
pub async fn mesa_estado(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<crate::estudio::mesa::EstadoMesa> {
    Ok(estado.mesa.de(pista)?.estado())
}

/// El metrónomo y la cuenta atrás de la mesa. Cota de `pulsos`:
/// `estudio::mesa::MAX_CLICS`.
#[tauri::command]
pub async fn mesa_metronomo(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    pulsos: Vec<f64>,
    compas: u8,
    volumen: f32,
    cuenta: u8,
) -> NsResult<()> {
    estado
        .mesa
        .de(pista)?
        .metronomo(&pulsos, compas, volumen, cuenta)
}

/// Guarda la canción editada donde elija la persona, con etiquetas y portada.
/// Avisa del avance con `estudio:exportando` (0 a 1). `false` si se canceló el
/// diálogo.
#[tauri::command]
pub async fn estudio_exportar(
    app: AppHandle,
    pista: i64,
    nombre: String,
    receta: crate::estudio::receta::Receta,
    formato: crate::estudio::exportar::Formato,
) -> NsResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let (db, rutas, mesa, versiones) = {
        let e = app.state::<Estado>();
        (
            e.db.clone(),
            e.rutas.clone(),
            std::sync::Arc::clone(&e.mesa),
            e.versiones.clone(),
        )
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter;
        let (titulo, artista, anio) = versiones.datos_de(pista)?;
        let nombre: String = nombre.trim().chars().take(120).collect();
        let titulo = if nombre.is_empty() {
            titulo
        } else {
            format!("{titulo} ({nombre})")
        };
        let ext = formato.extension();
        let archivo =
            crate::copia_dispositivo::sanear_componente_fat32(&format!("{artista} - {titulo}"));
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Exportar la canción",
                "Export the song",
                "Exportar a música",
            ))
            .add_filter(ext.to_uppercase(), &[ext])
            .set_file_name(format!("{archivo}.{ext}"))
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        fuera_de_la_musica(&db, &destino)?;
        let x = mesa.exportar(&versiones, pista, receta, &|p| {
            let _ = app.emit("estudio:exportando", p);
        })?;
        let portada = crate::portadas::servir(
            &db,
            &rutas,
            crate::portadas::Peticion {
                clase: crate::portadas::Clase::Pista,
                id: pista,
                tamano: Some(640),
            },
        )
        .ok();
        let datos = crate::estudio::exportar::Datos {
            titulo,
            artista,
            anio: anio.and_then(|a| i32::try_from(a).ok()),
            portada,
        };
        crate::estudio::exportar::escribir(&destino, &x, formato, &datos).map(|()| true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn estudio_exportar_cancelar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    estado.mesa.cancelar_exportacion();
    Ok(())
}

// --- Concierto virtual (ADR-027) ----------------------------------------------------

use crate::reproductor::OrdenConcierto;

/// Artistas con música para un concierto. Cota: `cartel::MAX_ARTISTAS`.
#[tauri::command]
pub async fn concierto_artistas(
    estado: tauri::State<'_, Estado>,
    busca: String,
    limite: u32,
) -> NsResult<Vec<crate::concierto::cartel::ArtistaConcierto>> {
    en_segundo_plano(&estado, move |db| {
        crate::concierto::cartel::artistas(db, &busca, limite)
    })
    .await
}

/// Cota de `artistas`: `cartel::MAX_ACTOS`.
#[tauri::command]
pub async fn concierto_armar(
    estado: tauri::State<'_, Estado>,
    artistas: Vec<i64>,
    minutos: u32,
    escenario: Option<crate::concierto::Escenario>,
    semilla: u32,
) -> NsResult<crate::concierto::cartel::Cartel> {
    en_segundo_plano(&estado, move |db| {
        crate::concierto::cartel::armar(db, &artistas, minutos, escenario, semilla)
    })
    .await
}

/// Cuánto puede durar un concierto de estos artistas, en minutos; lo último, todo.
/// Cota: `cartel::BLOQUES` y una más; la de `artistas`, `cartel::MAX_ACTOS`.
#[tauri::command]
pub async fn concierto_duraciones(
    estado: tauri::State<'_, Estado>,
    artistas: Vec<i64>,
) -> NsResult<Vec<u32>> {
    en_segundo_plano(&estado, move |db| {
        crate::concierto::cartel::duraciones(db, &artistas)
    })
    .await
}

/// Empieza el concierto. `publico`: su volumen, de 0 a 1. Con `presenta`, una voz
/// instalada presenta a cada artista. Si hay otro en marcha, termina y empieza este: la
/// vista, 2D o 3D, es la misma de principio a fin.
#[tauri::command]
pub async fn concierto_empezar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    cartel: crate::concierto::cartel::Cartel,
    publico: f32,
    presenta: bool,
    vista: crate::concierto::VistaConcierto,
) -> NsResult<()> {
    let cartel = en_segundo_plano(&estado, move |db| {
        crate::concierto::cartel::revisar(db, cartel)
    })
    .await?;
    let id = ahora_unix_ms().unsigned_abs();
    let idioma = crate::idioma::actual().codigo().to_owned();
    let r = reproductor(&app)?;
    let buzon = r.buzon();
    let mirar = app.clone();
    estado.concierto.seguir(
        id,
        cartel.clone(),
        presenta.then(|| estado.locutor.clone()),
        idioma.clone(),
        buzon,
        move || reproductor(&mirar).ok()?.instantanea()?.concierto,
    );
    // Lo último: quien vea el concierto nuevo ya encuentra su cartel.
    r.enviar(Orden::Concierto(OrdenConcierto::Empezar {
        id,
        cartel,
        publico,
        vista,
        idioma,
    }));
    Ok(())
}

/// El cartel del concierto en marcha.
#[tauri::command]
pub async fn concierto_cartel(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Option<crate::concierto::cartel::Cartel>> {
    Ok(estado.concierto.cartel())
}

/// Lo que pasa en una canción; `None` si aún no se ha escuchado entera. Cota: la
/// de los pulsos y golpes de una canción.
#[tauri::command]
pub async fn concierto_guion(
    estado: tauri::State<'_, Estado>,
    pista: i64,
) -> NsResult<Option<crate::concierto::guion::Guion>> {
    con_concierto(&estado, move |c| c.guion(pista)).await
}

async fn con_concierto<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::concierto::servicio::Concierto) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let c = estado.concierto.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&c))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn concierto_ir(app: AppHandle, indice: u32) -> NsResult<()> {
    reproductor(&app)?.enviar(Orden::Concierto(OrdenConcierto::Ir(indice as usize)));
    Ok(())
}

#[tauri::command]
pub async fn concierto_publico(app: AppHandle, volumen: f32) -> NsResult<()> {
    if !volumen.is_finite() {
        return Err(NsError::InvalidInput);
    }
    reproductor(&app)?.enviar(Orden::Concierto(OrdenConcierto::Publico(volumen)));
    Ok(())
}

#[tauri::command]
pub async fn concierto_salir(app: AppHandle) -> NsResult<()> {
    reproductor(&app)?.enviar(Orden::Concierto(OrdenConcierto::Salir));
    Ok(())
}

/// Cuántas de estas canciones están ya separadas. Cota: `cartel::MAX_CANCIONES`.
#[tauri::command]
pub async fn concierto_listas(estado: tauri::State<'_, Estado>, pistas: Vec<i64>) -> NsResult<u32> {
    con_concierto(&estado, move |c| c.listas(&pistas)).await
}

/// Separa todas las canciones antes de empezar. Cota: `cartel::MAX_CANCIONES`.
#[tauri::command]
pub async fn concierto_preparar(
    estado: tauri::State<'_, Estado>,
    pistas: Vec<i64>,
) -> NsResult<()> {
    con_concierto(&estado, move |c| c.preparar_antes(pistas)).await
}

#[tauri::command]
pub async fn concierto_parar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    estado.concierto.parar();
    Ok(())
}

#[tauri::command]
pub async fn concierto_preparando(
    estado: tauri::State<'_, Estado>,
) -> NsResult<Option<crate::concierto::servicio::PreparandoConcierto>> {
    Ok(estado.concierto.preparando())
}

/// La banda que la persona dejó hecha para un artista.
#[tauri::command]
pub async fn concierto_banda(
    estado: tauri::State<'_, Estado>,
    artista: i64,
) -> NsResult<Option<crate::concierto::banda::BandaConcierto>> {
    en_segundo_plano(&estado, move |db| {
        crate::concierto::banda::leer(db, artista)
    })
    .await
}

/// Los rasgos de quien canta para vestir a su personaje, esté o no en la biblioteca.
/// La primera vez puede tener que buscar una foto.
#[tauri::command]
pub async fn concierto_aire(
    estado: tauri::State<'_, Estado>,
    nombre: String,
) -> NsResult<crate::concierto::aire::AireArtista> {
    let importador = estado.importador.clone();
    tauri::async_runtime::spawn_blocking(move || {
        importador.con_entorno(|e| {
            crate::concierto::aire::de(
                e.db,
                &e.rutas.portadas(),
                &crate::catalogo::portadas_red::EnLaRed(e.red),
                &crate::catalogo::musicbrainz::EnLaRed::new(e.red),
                &nombre,
                e.clave_theaudiodb.as_deref(),
            )
        })
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Guarda la banda de un artista; sin banda, vuelve a la propuesta. Cota:
/// `banda::MAX_MIEMBROS`.
#[tauri::command]
pub async fn concierto_guardar_banda(
    estado: tauri::State<'_, Estado>,
    artista: i64,
    banda: Option<crate::concierto::banda::BandaConcierto>,
) -> NsResult<()> {
    en_segundo_plano(&estado, move |db| {
        crate::concierto::banda::guardar(db, artista, banda.as_ref())
    })
    .await
}

/// Lleva las luces de la escena a los teléfonos de la fiesta.
#[tauri::command]
pub async fn concierto_luces(
    estado: tauri::State<'_, Estado>,
    luces: Option<crate::concierto::luces::LucesConcierto>,
) -> NsResult<()> {
    if luces.as_ref().is_some_and(|l| !l.valida()) {
        return Err(NsError::InvalidInput);
    }
    estado.fiesta.fijar_luces(luces);
    Ok(())
}

// --- Modo músico --------------------------------------------------------------------

async fn con_musico<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&crate::musico::servicio::Musico) -> NsResult<T> + Send + 'static,
) -> NsResult<T> {
    let m = estado.musico.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&m))
        .await
        .map_err(|_| NsError::Internal)?
}

#[tauri::command]
pub async fn musico_estado(
    estado: tauri::State<'_, Estado>,
) -> NsResult<crate::musico::servicio::EstadoMusico> {
    con_musico(&estado, crate::musico::servicio::Musico::estado).await
}

/// Prepara canciones. Cota de `pistas`: `musico::servicio::MAX_LOTE`.
#[tauri::command]
pub async fn musico_pedir(
    estado: tauri::State<'_, Estado>,
    pistas: Vec<i64>,
    urgente: bool,
) -> NsResult<u32> {
    con_musico(&estado, move |m| m.pedir(&pistas, urgente)).await
}

#[tauri::command]
pub async fn musico_cancelar(estado: tauri::State<'_, Estado>) -> NsResult<()> {
    con_musico(&estado, crate::musico::servicio::Musico::cancelar).await
}

/// Los acordes, compases y secciones de una canción; `None` si aún no se ha
/// preparado.
#[tauri::command]
pub async fn musico_hoja(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    semitonos: i32,
) -> NsResult<Option<crate::musico::hoja::Hoja>> {
    con_musico(&estado, move |m| m.hoja(pista, semitonos)).await
}

/// Una parte escrita. Cota: `musico::partitura::MAX_COMPASES`; la de `cuerdas`,
/// `musico::hoja::MAX_CUERDAS`.
#[tauri::command]
pub async fn musico_parte(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    parte: crate::musico::Parte,
    semitonos: i32,
    cuerdas: Option<Vec<u8>>,
) -> NsResult<Vec<crate::musico::partitura::CompasNotado>> {
    con_musico(&estado, move |m| {
        m.parte(pista, parte, semitonos, cuerdas.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn musico_corregir(
    estado: tauri::State<'_, Estado>,
    pista: i64,
    correccion: crate::musico::hoja::CorreccionMusico,
) -> NsResult<()> {
    con_musico(&estado, move |m| m.corregir(pista, correccion)).await
}

/// Pregunta dónde guardar un archivo del modo músico. `None` si se cancela.
fn destino_de_musico(app: &AppHandle, pista: i64, ext: &str) -> NsResult<Option<PathBuf>> {
    use tauri_plugin_dialog::DialogExt;
    let e = app.state::<Estado>();
    let (titulo, artista, _) = e.versiones.datos_de(pista)?;
    let archivo =
        crate::copia_dispositivo::sanear_componente_fat32(&format!("{artista} - {titulo}"));
    let destino = app
        .dialog()
        .file()
        .set_title(crate::idioma::t(
            "Guardar la partitura",
            "Save the score",
            "Salvar a partitura",
        ))
        .add_filter(ext.to_uppercase(), &[ext])
        .set_file_name(format!("{archivo}.{ext}"))
        .blocking_save_file()
        .and_then(|f| f.into_path().ok());
    if let Some(d) = &destino {
        fuera_de_la_musica(&e.db, d)?;
    }
    Ok(destino)
}

/// Guarda un archivo entero o nada.
fn escribir_entero(destino: &Path, datos: &[u8]) -> NsResult<()> {
    let carpeta = destino.parent().ok_or(NsError::InvalidInput)?;
    let parcial = carpeta.join(format!(".nb-sound-{}.parcial", std::process::id()));
    std::fs::write(&parcial, datos)
        .and_then(|()| std::fs::rename(&parcial, destino))
        .map_err(|_| {
            let _ = std::fs::remove_file(&parcial);
            NsError::StorageFailure
        })
}

/// Guarda las partes en MusicXML o MIDI. `false` si se cancela el diálogo.
/// Cota de `partes`: cuatro.
#[tauri::command]
pub async fn musico_exportar(
    app: AppHandle,
    pista: i64,
    archivo: crate::musico::servicio::ArchivoMusico,
    partes: Vec<crate::musico::Parte>,
    semitonos: i32,
) -> NsResult<bool> {
    use crate::musico::{servicio::ArchivoMusico, Parte};
    tauri::async_runtime::spawn_blocking(move || {
        let m = app.state::<Estado>().musico.clone();
        let datos = m.archivo(pista, archivo, &partes, semitonos, &|p| match p {
            Parte::Voz => crate::idioma::t("Voz", "Voice", "Voz"),
            Parte::Armonia => crate::idioma::t("Acompañamiento", "Accompaniment", "Acompanhamento"),
            Parte::Bajo => crate::idioma::t("Bajo", "Bass", "Baixo"),
            Parte::Bateria => crate::idioma::t("Batería", "Drums", "Bateria"),
        })?;
        let ext = match archivo {
            ArchivoMusico::MusicXml => "musicxml",
            ArchivoMusico::Midi => "mid",
        };
        let Some(destino) = destino_de_musico(&app, pista, ext)? else {
            return Ok(false);
        };
        escribir_entero(&destino, &datos)?;
        Ok(true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Lo más que puede medir una hoja de acordes en texto.
const MAX_HOJA_TEXTO: usize = 256 * 1024;

/// Guarda la hoja de acordes con la letra que arma la interfaz. `false` si se
/// cancela el diálogo.
#[tauri::command]
pub async fn musico_exportar_texto(app: AppHandle, pista: i64, texto: String) -> NsResult<bool> {
    if texto.is_empty() || texto.len() > MAX_HOJA_TEXTO {
        return Err(NsError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(destino) = destino_de_musico(&app, pista, "txt")? else {
            return Ok(false);
        };
        escribir_entero(&destino, texto.as_bytes())?;
        Ok(true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}

/// Guarda en PDF las páginas que dibujó la interfaz, cada una un JPEG en base 64.
/// Cota de `paginas`: `musico::pdf::MAX_PAGINAS`. `false` si se cancela.
#[tauri::command]
pub async fn musico_exportar_pdf(
    app: AppHandle,
    pista: i64,
    paginas: Vec<String>,
) -> NsResult<bool> {
    tauri::async_runtime::spawn_blocking(move || {
        let (titulo, _, _) = app.state::<Estado>().versiones.datos_de(pista)?;
        let pdf = crate::musico::pdf::escribir(&titulo, &paginas)?;
        let Some(destino) = destino_de_musico(&app, pista, "pdf")? else {
            return Ok(false);
        };
        escribir_entero(&destino, &pdf)?;
        Ok(true)
    })
    .await
    .map_err(|_| NsError::Internal)?
}
