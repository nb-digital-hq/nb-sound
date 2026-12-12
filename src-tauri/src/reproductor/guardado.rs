//! El guardado de la sesión fuera del hilo del reproductor.
//!
//! Cada orden (siguiente, anterior, pausar...) guardaba la sesión en el mismo
//! hilo que atiende las órdenes: un `DELETE FROM cola` y hasta 5.000 `INSERT`
//! antes de responder a la siguiente, con el disco y el bloqueo de escritura de
//! por medio. Ahora el hilo solo deja la última foto de la sesión en un canal y
//! sigue; un hilo aparte la escribe tras un breve reposo, juntando las que
//! lleguen mientras tanto, y la cola solo se reescribe si cambió.
//!
//! Se descartó escribir la cola por diferencias (fila a fila): reordenar o
//! barajar cambia casi todas las posiciones, y la regla de "una cola a medias
//! es peor que la anterior entera" pide la misma transacción única de siempre.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use super::persistencia::{self, Sesion};
use crate::db::BaseDeDatos;

/// Lo que se espera a que dejen de llegar fotos antes de escribir: pulsar
/// "siguiente" varias veces seguidas escribe una sola vez.
const REPOSO: Duration = Duration::from_millis(400);

enum Mensaje {
    Guardar {
        sesion: Sesion,
        pista_id: Option<i64>,
        con_cola: bool,
    },
    /// Escribe lo pendiente y lo confirma: al cerrar.
    Vaciar(Sender<()>),
}

/// La foto pendiente de escribir, ya fusionada.
struct Pendiente {
    sesion: Sesion,
    pista_id: Option<i64>,
    con_cola: bool,
}

impl Pendiente {
    fn fusionar(p: Option<Self>, sesion: Sesion, pista_id: Option<i64>, con_cola: bool) -> Self {
        // Si alguna de las fotos juntadas cambió la cola, la escritura la
        // incluye aunque la última no la cambiara.
        let con_cola = con_cola || p.is_some_and(|p| p.con_cola);
        Self {
            sesion,
            pista_id,
            con_cola,
        }
    }
}

/// Quien guarda la sesión en segundo plano. Recuerda la última cola enviada
/// para no reescribirla si no cambió.
pub struct Guardado {
    tx: Option<Sender<Mensaje>>,
    /// La última cola enviada; `None` hasta el primer guardado, que siempre la
    /// escribe.
    ultima_cola: Option<Vec<crate::cola::Fila>>,
    /// Sin hilo (no se pudo lanzar) se escribe aquí mismo, como antes.
    db: BaseDeDatos,
}

impl Guardado {
    pub fn arrancar(db: BaseDeDatos) -> Self {
        let (tx, rx) = mpsc::channel();
        let hilo_db = db.clone();
        let lanzado = std::thread::Builder::new()
            .name("sesion".into())
            .spawn(move || bucle(&hilo_db, &rx));
        if lanzado.is_err() {
            tracing::error!("no se pudo lanzar el guardado de la sesión");
        }
        Self {
            tx: lanzado.is_ok().then_some(tx),
            ultima_cola: None,
            db,
        }
    }

    /// Deja la foto para que se escriba en segundo plano. No bloquea.
    pub fn guardar(&mut self, sesion: Sesion, pista_id: Option<i64>) {
        let con_cola = self.ultima_cola.as_deref() != Some(sesion.cola.as_slice());
        if con_cola {
            self.ultima_cola = Some(sesion.cola.clone());
        }
        let mensaje = Mensaje::Guardar {
            sesion,
            pista_id,
            con_cola,
        };
        match &self.tx {
            Some(tx) => {
                if let Err(mpsc::SendError(Mensaje::Guardar {
                    sesion, pista_id, ..
                })) = tx.send(mensaje)
                {
                    escribir(&self.db, &sesion, pista_id, true);
                }
            }
            None => {
                if let Mensaje::Guardar {
                    sesion,
                    pista_id,
                    con_cola,
                } = mensaje
                {
                    escribir(&self.db, &sesion, pista_id, con_cola);
                }
            }
        }
    }

    /// Espera a que todo lo enviado esté escrito: al cerrar, para que lo
    /// último que se ve en la barra sea lo que se restaura.
    pub fn vaciar(&self) {
        if let Some(tx) = &self.tx {
            let (ok, espera) = mpsc::channel();
            if tx.send(Mensaje::Vaciar(ok)).is_ok() {
                let _ = espera.recv_timeout(Duration::from_secs(5));
            }
        }
    }
}

fn escribir(db: &BaseDeDatos, s: &Sesion, pista_id: Option<i64>, con_cola: bool) {
    if let Err(e) = persistencia::guardar_sesion(db, s, pista_id, con_cola) {
        tracing::error!(codigo = e.code(), "no se pudo guardar la sesión");
    }
}

fn bucle(db: &BaseDeDatos, rx: &Receiver<Mensaje>) {
    let mut pendiente: Option<Pendiente> = None;
    loop {
        // Con algo pendiente se espera el reposo; sin nada, lo que haga falta.
        let llegado = if pendiente.is_some() {
            rx.recv_timeout(REPOSO)
        } else {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match llegado {
            Ok(Mensaje::Guardar {
                sesion,
                pista_id,
                con_cola,
            }) => {
                pendiente = Some(Pendiente::fusionar(
                    pendiente.take(),
                    sesion,
                    pista_id,
                    con_cola,
                ));
            }
            Ok(Mensaje::Vaciar(ok)) => {
                if let Some(p) = pendiente.take() {
                    escribir(db, &p.sesion, p.pista_id, p.con_cola);
                }
                let _ = ok.send(());
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(p) = pendiente.take() {
                    escribir(db, &p.sesion, p.pista_id, p.con_cola);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(p) = pendiente.take() {
                    escribir(db, &p.sesion, p.pista_id, p.con_cola);
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cola::{Fila, Repeticion};

    fn sesion(cola: &[i64], seg: f64) -> Sesion {
        Sesion {
            cola: cola.iter().map(|&pista_id| Fila { pista_id }).collect(),
            posicion_cola: 0,
            posicion_seg: seg,
            volumen: 0.5,
            aleatorio: false,
            repeticion: Repeticion::Ninguno,
            normalizar: true,
        }
    }

    #[test]
    fn guardar_no_bloquea_y_vaciar_deja_escrita_la_ultima_foto_con_su_cola() {
        let db = BaseDeDatos::en_memoria().unwrap();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO pistas (id, titulo, ruta) VALUES (1, 'a', 'a'), (2, 'b', 'b'), (3, 'c', 'c');",
            )
            .unwrap();
        let mut g = Guardado::arrancar(db.clone());
        g.guardar(sesion(&[1, 2, 3], 1.0), Some(1));
        // Sin cambiar la cola, solo la posición: la cola de antes sigue.
        g.guardar(sesion(&[1, 2, 3], 2.0), Some(1));
        g.guardar(sesion(&[1, 2, 3], 3.0), Some(2));
        g.vaciar();
        let leida = persistencia::leer_sesion(&db.conexion().unwrap()).unwrap();
        assert_eq!(leida.cola, sesion(&[1, 2, 3], 0.0).cola);
        assert!((leida.posicion_seg - 3.0).abs() < 1e-9);
        // Una cola nueva seguida de una foto sin cambios: la nueva se escribe.
        g.guardar(sesion(&[3], 0.5), Some(3));
        g.guardar(sesion(&[3], 0.7), Some(3));
        g.vaciar();
        let leida = persistencia::leer_sesion(&db.conexion().unwrap()).unwrap();
        assert_eq!(leida.cola, sesion(&[3], 0.0).cola);
    }
}
