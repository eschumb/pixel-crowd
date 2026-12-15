//! Pixel Crowd: las pantallas de los teléfonos del público como pixeles de una pantalla.

pub mod core;
pub mod files;
pub mod gdtf;
pub mod io;
pub mod manual;
pub mod model;
pub mod ops;
pub mod server;
pub mod util;

use crate::core::{Core, Host, Shared};
use std::sync::atomic::Ordering;
use std::time::Duration;

/// Arranca todo: servidor, entradas y tareas de fondo. Devuelve el núcleo y el puerto.
pub async fn start(host: Box<dyn Host>) -> Result<(Shared, u16), String> {
    let (show, path, modified) = files::load_startup();
    let core = Core::new(show, path, host);
    core.modified.store(modified, Ordering::Relaxed);
    let port = server::serve(core.clone()).await?;
    io::start(&core);
    background(core.clone());
    // para las pruebas automáticas: dónde quedó el servidor y la llave del operador
    if let Ok(f) = std::env::var("PX_TOKEN_FILE") {
        let _ = std::fs::write(f, format!("{port} {}", core.token));
    }
    Ok((core, port))
}

fn background(core: Shared) {
    // estado para el operador (4 por segundo) y mapa de calor (1 por segundo)
    let c = core.clone();
    tokio::spawn(async move {
        let mut i = 0u64;
        let mut tick = tokio::time::interval(Duration::from_millis(250));
        loop {
            tick.tick().await;
            c.to_ops(c.stat());
            if i % 4 == 0 {
                c.to_ops(c.heat());
            }
            i += 1;
            // votación con tiempo: se cierra sola
            let close = c.live.lock().unwrap().vote.as_ref().map(|v| v.open && v.ends_at > 0.0 && c.now() >= v.ends_at).unwrap_or(false);
            if close {
                c.vote_close();
            }
        }
    });
    // video NDI repartido a los teléfonos (15 por segundo)
    let c = core.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(66));
        loop {
            tick.tick().await;
            c.send_pixels();
        }
    });
    // autoguardado: el show tal como está, para volver a él al abrir el programa
    let c = core;
    tokio::spawn(async move {
        let mut last = u64::MAX;
        let mut tick = tokio::time::interval(Duration::from_secs(2));
        loop {
            tick.tick().await;
            let d = c.take_dirty();
            if d != last {
                last = d;
                let show = c.show.lock().unwrap().clone();
                let path = c.show_path.lock().unwrap().clone();
                let modified = c.modified.load(Ordering::Relaxed);
                tokio::task::spawn_blocking(move || files::autosave(&show, path.as_deref(), modified));
            }
        }
    });
}
