//! Comandos que manda la app del operador.

use crate::core::{Shared, VoteOption};
use crate::files;
use crate::model::{Effect, Show, NOMBRE_APP, VERSION};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

pub fn hello(core: &Shared) -> Value {
    let show = core.show.lock().unwrap().clone();
    let path = core.show_path.lock().unwrap().as_ref().map(|p| p.display().to_string());
    let notes = core.live.lock().unwrap().notes.clone();
    json!({
        "t": "hello",
        "app": NOMBRE_APP, "version": VERSION,
        "show": show, "path": path, "modified": core.modified.load(Ordering::Relaxed),
        "stat": core.stat(),
        "notes": notes,
        "hardware": cfg!(feature = "hardware"),
    })
}

fn changed(core: &Shared) {
    core.modified.store(true, Ordering::Relaxed);
    core.after_show_change();
}

fn str_of(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

pub fn command(core: &Shared, text: &str) {
    let Ok(m) = serde_json::from_str::<Value>(text) else { return };
    let cmd = m["cmd"].as_str().unwrap_or("");
    match cmd {
        "go" => core.go(),
        "goto" => {
            if let Some(i) = m["index"].as_u64() {
                core.fire_cue(i as usize);
            }
        }
        "select" => {
            // deja un cue como "en espera" sin dispararlo: el siguiente GO dispara el que sigue
            let i = m["index"].as_i64().unwrap_or(-1);
            core.live.lock().unwrap().current = if i < 0 { None } else { Some(i as usize) };
        }
        "stop" => core.stop(),
        "reset" => core.reset_live(),
        "blackout" => core.set_blackout(m["on"].as_bool().unwrap_or(true)),
        "preview" => {
            if let Ok(e) = serde_json::from_value::<Effect>(m["effect"].clone()) {
                let zones = serde_json::from_value(m["zones"].clone()).unwrap_or_default();
                core.preview(e, zones, m["fade"].as_f64().unwrap_or(0.5));
            }
        }
        "tap" => core.tap(),
        "bpm" => core.set_bpm(m["bpm"].as_f64().unwrap_or(120.0)),

        "setShow" => match serde_json::from_value::<Show>(m["show"].clone()) {
            Ok(s) => {
                *core.show.lock().unwrap() = s;
                changed(core);
            }
            Err(e) => core.toast(&format!("Show no válido: {e}"), "error"),
        },
        "newShow" => {
            core.set_show(Show::default());
            *core.show_path.lock().unwrap() = None;
            core.modified.store(false, Ordering::Relaxed);
            core.reset_live();
            core.send_show();
        }
        "open" => {
            let Some(p) = core.host.pick_open() else { return };
            match files::open(&p) {
                Ok(s) => {
                    *core.show_path.lock().unwrap() = Some(p);
                    core.set_show(s);
                    core.modified.store(false, Ordering::Relaxed);
                    core.reset_live();
                    core.send_show();
                    core.toast("Show abierto", "ok");
                }
                Err(e) => core.toast(&e, "error"),
            }
        }
        "save" | "saveAs" => {
            if core.limited.load(Ordering::Relaxed) {
                core.toast("En modo demostración no se guardan shows. Activa tu licencia para guardar.", "error");
                return;
            }
            let cur = core.show_path.lock().unwrap().clone();
            let path = match (cmd, cur) {
                ("save", Some(p)) => Some(p),
                _ => {
                    let name = format!("{}.crowd", core.show.lock().unwrap().name.replace(['/', '\\', ':'], "-"));
                    core.host.pick_save(&name, "crowd")
                }
            };
            let Some(mut p) = path else { return };
            if p.extension().is_none() {
                p.set_extension("crowd");
            }
            let show = core.show.lock().unwrap().clone();
            match files::save(&show, &p) {
                Ok(()) => {
                    *core.show_path.lock().unwrap() = Some(p.clone());
                    core.modified.store(false, Ordering::Relaxed);
                    core.send_show();
                    core.toast(&format!("Guardado en {}", p.display()), "ok");
                }
                Err(e) => core.toast(&e, "error"),
            }
        }

        "vote.start" => {
            let options: Vec<VoteOption> = m["options"]
                .as_array()
                .map(|a| a.iter().map(|o| VoteOption { label: str_of(o, "label"), color: str_of(o, "color") }).filter(|o| !o.label.trim().is_empty()).collect())
                .unwrap_or_default();
            if options.len() < 2 {
                core.toast("La votación necesita al menos dos opciones", "error");
                return;
            }
            core.vote_start(str_of(&m, "question"), options, m["seconds"].as_f64().unwrap_or(0.0));
        }
        "vote.close" => core.vote_close(),
        "vote.clear" => core.vote_clear(),
        "game.start" => core.game_start(str_of(&m, "title")),
        "game.stop" => core.game_stop(),
        "game.clear" => core.game_clear(),
        "wedding" => core.wedding_set(&m["wedding"]),
        "notes.clear" => core.live.lock().unwrap().notes.clear(),
        "calib.start" => core.calib_start(),
        "calib.assign" => {
            let items = m["items"].as_array().cloned().unwrap_or_default();
            let n = core.calib_assign(&items);
            core.toast(&format!("{n} teléfonos ubicados por cámara"), "ok");
        }
        "phones.forget" => core.forget_offline(),

        "lic.activar" => {
            let token = m["token"].as_str().unwrap_or("").trim().to_string();
            let r = core.host.license_activate(&token);
            core.to_ops(json!({ "t": "licRespuesta", "ok": r.is_ok(), "error": r.err() }));
        }
        "lic.desactivar" => {
            let r = core.host.license_deactivate();
            core.to_ops(json!({ "t": "licRespuesta", "ok": r.is_ok(), "error": r.err(), "desactivada": true }));
        }
        "lic.revisar" => core.host.license_refresh(),
        "io.lists" => {
            core.to_ops(json!({
                "t": "lists",
                "midi": crate::io::midi::ports(),
                "audio": crate::io::ltc::devices(),
                "ndi": crate::io::ndi::sources(),
                "ips": crate::util::local_ips().into_iter().map(|(n, ip)| json!({ "name": n, "ip": ip })).collect::<Vec<_>>(),
            }));
        }
        "export.html" => {
            let name: String = m["name"].as_str().unwrap_or("Pixel-Crowd.html").chars().map(|c| if r#"/\:*?"<>|"#.contains(c) { '-' } else { c }).collect();
            let Some(p) = core.host.pick_save(&name, "html") else { return };
            match std::fs::write(&p, m["html"].as_str().unwrap_or("")) {
                Ok(()) => {
                    open_external(&p);
                    core.toast(&format!("Guardado en {}. Se abrió en tu navegador para imprimirlo.", p.display()), "ok");
                }
                Err(e) => core.toast(&format!("No se pudo guardar: {e}"), "error"),
            }
        }
        "manual" => match crate::manual::abrir() {
            Ok(()) => core.toast("Abriendo el manual…", "ok"),
            Err(e) => core.toast(&e, "error"),
        },
        "export.gdtf" => {
            let show = core.show.lock().unwrap().clone();
            let Some(p) = core.host.pick_save("Pixel-Crowd.gdtf", "gdtf") else { return };
            match crate::gdtf::write(&show, &p) {
                Ok(()) => core.toast(&format!("GDTF exportado en {}", p.display()), "ok"),
                Err(e) => core.toast(&e, "error"),
            }
        }
        _ => {}
    }
}

/// Abre un archivo con el programa predeterminado del sistema (el navegador para .html).
pub fn open_external(p: &std::path::Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}
