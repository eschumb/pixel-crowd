//! Servidor HTTP + WebSocket: la página del público, la app del operador y sus conexiones.

use crate::core::Shared;
use crate::ops;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use rust_embed::RustEmbed;
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::sync::mpsc;

#[derive(RustEmbed)]
#[folder = "../ui/"]
struct Ui;

fn file(path: &str) -> Response {
    match Ui::get(path) {
        Some(f) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref().to_string()), (header::CACHE_CONTROL, "no-cache".to_string())], f.data.into_owned()).into_response()
        }
        None => (StatusCode::NOT_FOUND, "No encontrado").into_response(),
    }
}

async fn statics(uri: Uri) -> Response {
    let p = uri.path().trim_start_matches('/');
    if p.is_empty() {
        return file("publico/index.html");
    }
    if p == "favicon.ico" {
        return file("shared/icono.svg");
    }
    if p.ends_with('/') {
        return file(&format!("{p}index.html"));
    }
    // solo carpetas conocidas
    if p.starts_with("publico/") || p.starts_with("shared/") || p.starts_with("operador/") {
        return file(p);
    }
    (StatusCode::NOT_FOUND, "No encontrado").into_response()
}

async fn phone_ws(ws: WebSocketUpgrade, State(core): State<Shared>) -> Response {
    ws.max_message_size(64 * 1024).on_upgrade(move |s| phone_conn(s, core))
}

async fn phone_conn(socket: WebSocket, core: Shared) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let conn = core.add_conn(tx);
    let writer = tokio::spawn(async move {
        while let Some(m) = rx.recv().await {
            if sink.send(Message::Text(m.into())).await.is_err() {
                break;
            }
        }
    });
    let mut phone_id = None;
    while let Some(Ok(msg)) = stream.next().await {
        match msg {
            Message::Text(t) => core.phone_message(conn, &mut phone_id, t.as_str()),
            Message::Close(_) => break,
            _ => {}
        }
    }
    core.drop_conn(conn);
    writer.abort();
}

async fn op_ws(ws: WebSocketUpgrade, Query(q): Query<HashMap<String, String>>, State(core): State<Shared>) -> Response {
    if q.get("k").map(String::as_str) != Some(core.token.as_str()) {
        return (StatusCode::FORBIDDEN, "Falta la llave del operador").into_response();
    }
    ws.max_message_size(32 * 1024 * 1024).on_upgrade(move |s| op_conn(s, core))
}

async fn op_conn(socket: WebSocket, core: Shared) {
    let (mut sink, mut stream) = socket.split();
    let mut rx = core.subscribe_ops();
    // lo primero: el show completo y el estado
    let _ = sink.send(Message::Text(ops::hello(&core).to_string().into())).await;
    let writer = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(m) => {
                    if sink.send(Message::Text(m.into())).await.is_err() {
                        break;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });
    // los comandos van en orden, en un hilo aparte (los diálogos de abrir/guardar bloquean)
    let (ctx, crx) = std::sync::mpsc::channel::<String>();
    let c2 = core.clone();
    let rt = tokio::runtime::Handle::current();
    std::thread::spawn(move || {
        let _g = rt.enter();
        for t in crx {
            ops::command(&c2, &t);
        }
    });
    while let Some(Ok(msg)) = stream.next().await {
        if let Message::Text(t) = msg {
            if ctx.send(t.to_string()).is_err() {
                break;
            }
        }
    }
    writer.abort();
}

pub fn router(core: Shared) -> Router {
    Router::new().route("/ws", get(phone_ws)).route("/op", get(op_ws)).fallback(statics).with_state(core)
}

/// Abre el servidor en el puerto del show (o el siguiente libre) y devuelve el puerto.
pub async fn serve(core: Shared) -> Result<u16, String> {
    let want = core.show.lock().unwrap().io.server_port;
    let mut last_err = String::new();
    for port in want..want.saturating_add(10) {
        match tokio::net::TcpListener::bind(("0.0.0.0", port)).await {
            Ok(l) => {
                core.io.lock().unwrap().server_port = port;
                let app = router(core.clone());
                tokio::spawn(async move {
                    let _ = axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await;
                });
                return Ok(port);
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!("No se pudo abrir el servidor: {last_err}"))
}
