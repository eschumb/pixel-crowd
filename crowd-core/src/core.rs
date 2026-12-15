//! Estado vivo del programa: teléfonos conectados, cues en curso, interacción con el público y
//! mensajes entre el servidor, los teléfonos y la app del operador.

use crate::model::*;
use crate::util;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc};

/// Margen para que todos los teléfonos reciban una orden antes de que empiece (ms).
pub const LEAD_MS: f64 = 180.0;

/// Lo que la app de escritorio le presta al núcleo (diálogos nativos).
pub trait Host: Send + Sync {
    fn pick_open(&self) -> Option<PathBuf>;
    fn pick_save(&self, default_name: &str, ext: &str) -> Option<PathBuf>;
    /// Activa una licencia pegada por el operador (la revisa la app de escritorio).
    fn license_activate(&self, _token: &str) -> Result<(), String> {
        Err("Esta versión no maneja licencias.".into())
    }
    /// Libera la licencia de este equipo para pasarla a otro.
    fn license_deactivate(&self) -> Result<(), String> {
        Err("Esta versión no maneja licencias.".into())
    }
    /// Vuelve a revisar la prueba o la licencia.
    fn license_refresh(&self) {}
}

/// Teléfonos que se pueden conectar en modo demostración (la prueba terminó, sin licencia).
pub const DEMO_TELEFONOS: usize = 10;

pub struct NoHost;
impl Host for NoHost {
    fn pick_open(&self) -> Option<PathBuf> {
        None
    }
    fn pick_save(&self, default_name: &str, _ext: &str) -> Option<PathBuf> {
        Some(crate::files::data_dir().join(default_name))
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Active {
    pub effect: Effect,
    /// ms del servidor en que empieza
    pub at: f64,
    pub fade: f64,
    pub cue: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteOption {
    pub label: String,
    pub color: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vote {
    pub question: String,
    pub options: Vec<VoteOption>,
    pub open: bool,
    /// ms del servidor en que cierra solo (0 = manual)
    pub ends_at: f64,
    /// opción ganadora por zona (al cerrar)
    pub result: BTreeMap<String, usize>,
    pub winner: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub title: String,
    pub active: bool,
    pub winner: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Wedding {
    pub title: String,
    /// ms del servidor de la cuenta regresiva (0 = sin cuenta)
    pub countdown_to: f64,
    pub messages_open: bool,
    pub candles: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub text: String,
    pub from: String,
    pub at: f64,
}

#[derive(Default)]
pub struct Live {
    pub current: Option<usize>,
    pub active: BTreeMap<String, Active>,
    pub dmx: BTreeMap<String, Effect>,
    pub blackout: bool,
    pub bpm: f64,
    pub beat_at: f64,
    pub show_started: Option<f64>,
    pub follow_seq: u64,
    pub vote: Option<Vote>,
    pub game: Option<Game>,
    pub wedding: Wedding,
    pub notes: Vec<Note>,
    pub tc: Option<String>,
    pub tc_fired: Vec<String>,
    taps: Vec<f64>,
    pub calib_until: f64,
}

pub struct Phone {
    pub id: String,
    pub conn: Option<u64>,
    pub place: Option<Place>,
    /// butaca | mesa | zona | camara
    pub source: String,
    pub rtt: f64,
    pub battery: Option<f64>,
    pub last_seen: Instant,
    pub code: u32,
    pub vote: Option<usize>,
    pub noise: f64,
    /// cómo pidió su lugar (para recalcularlo si cambia el venue)
    pub req: Value,
}

#[derive(Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputStatus {
    pub running: bool,
    pub packets: u64,
    pub last_ms: f64,
    pub detail: String,
    pub error: String,
}

#[derive(Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IoStatus {
    pub server_port: u16,
    pub artnet: InputStatus,
    pub sacn: InputStatus,
    pub osc: InputStatus,
    pub midi: InputStatus,
    pub ltc: InputStatus,
    pub ndi: InputStatus,
}

/// Imagen pequeña (RGB) de la entrada de video para repartir entre los teléfonos.
#[derive(Clone)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}

impl Grid {
    pub fn sample(&self, x: f64, y: f64) -> [u8; 3] {
        let cx = ((x.clamp(0.0, 0.9999)) * self.w as f64) as usize;
        let cy = ((y.clamp(0.0, 0.9999)) * self.h as f64) as usize;
        let i = (cy * self.w + cx) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
}

pub struct Core {
    pub show: Mutex<Show>,
    pub live: Mutex<Live>,
    pub phones: Mutex<HashMap<String, Phone>>,
    conns: Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>,
    ops: broadcast::Sender<String>,
    start: Instant,
    pub token: String,
    next_conn: AtomicU64,
    next_code: AtomicU64,
    pub io: Mutex<IoStatus>,
    pub show_path: Mutex<Option<PathBuf>>,
    pub grid: Mutex<Option<Grid>>,
    pub host: Box<dyn Host>,
    /// sube cada vez que cambian los ajustes de entradas, para que los hilos se reinicien
    pub io_gen: AtomicU64,
    dirty: AtomicU64,
    /// hay cambios del show sin guardar en archivo
    pub modified: AtomicBool,
    /// prueba vencida o manipulada, sin licencia: no sale nada a los teléfonos
    pub locked: AtomicBool,
    /// modo demostración: pocos teléfonos y sin guardar
    pub limited: AtomicBool,
    /// estado de la prueba o licencia, tal como lo pinta la app del operador
    pub lic: Mutex<Value>,
    /// el runtime donde corren las tareas (los hilos de MIDI, OSC o DMX no tienen uno propio)
    rt: Option<tokio::runtime::Handle>,
}

pub type Shared = Arc<Core>;

fn hex_ok(c: &str) -> String {
    util::hex(util::parse_hex(c))
}

impl Core {
    pub fn new(show: Show, path: Option<PathBuf>, host: Box<dyn Host>) -> Shared {
        let (ops, _) = broadcast::channel(512);
        Arc::new(Core {
            show: Mutex::new(show),
            live: Mutex::new(Live { bpm: 120.0, ..Default::default() }),
            phones: Mutex::new(HashMap::new()),
            conns: Mutex::new(HashMap::new()),
            ops,
            start: Instant::now(),
            token: uuid::Uuid::new_v4().simple().to_string(),
            next_conn: AtomicU64::new(1),
            next_code: AtomicU64::new(1),
            io: Mutex::new(IoStatus::default()),
            show_path: Mutex::new(path),
            grid: Mutex::new(None),
            host,
            io_gen: AtomicU64::new(1),
            dirty: AtomicU64::new(0),
            modified: AtomicBool::new(false),
            locked: AtomicBool::new(false),
            limited: AtomicBool::new(false),
            lic: Mutex::new(Value::Null),
            rt: tokio::runtime::Handle::try_current().ok(),
        })
    }

    /// Reloj del servidor en ms (el que los teléfonos sincronizan).
    pub fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }

    pub fn subscribe_ops(&self) -> broadcast::Receiver<String> {
        self.ops.subscribe()
    }

    pub fn to_ops(&self, v: Value) {
        let _ = self.ops.send(v.to_string());
    }

    pub fn toast(&self, text: &str, level: &str) {
        self.to_ops(json!({ "t": "toast", "text": text, "level": level }));
    }

    // ------------------------------------------------------------------ conexiones de teléfonos

    pub fn add_conn(&self, tx: mpsc::UnboundedSender<String>) -> u64 {
        let id = self.next_conn.fetch_add(1, Ordering::Relaxed);
        self.conns.lock().unwrap().insert(id, tx);
        id
    }

    pub fn drop_conn(&self, conn: u64) {
        self.conns.lock().unwrap().remove(&conn);
        for p in self.phones.lock().unwrap().values_mut() {
            if p.conn == Some(conn) {
                p.conn = None;
                p.last_seen = Instant::now();
            }
        }
    }

    fn send_conn(&self, conn: u64, msg: String) {
        if let Some(tx) = self.conns.lock().unwrap().get(&conn) {
            let _ = tx.send(msg);
        }
    }

    pub fn broadcast(&self, v: Value) {
        let s = v.to_string();
        for tx in self.conns.lock().unwrap().values() {
            let _ = tx.send(s.clone());
        }
    }

    pub fn connected_count(&self) -> usize {
        self.conns.lock().unwrap().len()
    }

    // ------------------------------------------------------------------ mensajes de un teléfono

    fn resolve_place(&self, place: &Value) -> Option<(Place, String)> {
        let show = self.show.lock().unwrap();
        let kind = place["kind"].as_str().unwrap_or("");
        match kind {
            "butaca" => {
                // por clave directa (QR por butaca) o por sección/fila/butaca escritas
                if let Some(key) = place["key"].as_str() {
                    let p: Vec<&str> = key.split(':').collect();
                    if p.len() == 3 {
                        let (r, c) = (p[1].parse().ok()?, p[2].parse().ok()?);
                        return show.seat_place(p[0], r, c).map(|pl| (pl, "butaca".into()));
                    }
                }
                let (s, r, c) = show.find_seat(
                    place["section"].as_str().unwrap_or(""),
                    place["row"].as_str().unwrap_or(""),
                    &place["seat"].as_str().map(String::from).unwrap_or_else(|| place["seat"].to_string()),
                )?;
                show.seat_place(&s, r, c).map(|pl| (pl, "butaca".into()))
            }
            "mesa" => show.table_place(place["id"].as_str()?).map(|pl| (pl, "mesa".into())),
            "zona" => {
                let z = place["id"].as_str()?;
                show.zones.iter().any(|zz| zz.id == z).then(|| (show.zone_place(z), "zona".into()))
            }
            _ => None,
        }
    }

    pub fn phone_message(&self, conn: u64, phone_id: &mut Option<String>, text: &str) {
        let Ok(m) = serde_json::from_str::<Value>(text) else { return };
        let t = m["t"].as_str().unwrap_or("");
        match t {
            "p" => {
                // ping de sincronía: se contesta de inmediato con la hora del servidor
                self.send_conn(conn, json!({ "t": "q", "c": m["c"], "s": self.now() }).to_string());
            }
            "hello" => {
                let mut id = m["id"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(40).collect::<String>();
                if id.is_empty() {
                    id = new_id();
                }
                if self.limited.load(Ordering::Relaxed) {
                    let phones = self.phones.lock().unwrap();
                    let ya = phones.get(&id).is_some_and(|p| p.conn.is_some());
                    let n = phones.values().filter(|p| p.conn.is_some()).count();
                    if !ya && n >= DEMO_TELEFONOS {
                        drop(phones);
                        self.send_conn(conn, json!({ "t": "demo", "max": DEMO_TELEFONOS }).to_string());
                        return;
                    }
                }
                let resolved = if m["place"].is_object() { self.resolve_place(&m["place"]) } else { None };
                {
                    let mut phones = self.phones.lock().unwrap();
                    let p = phones.entry(id.clone()).or_insert_with(|| Phone {
                        id: id.clone(),
                        conn: None,
                        place: None,
                        source: String::new(),
                        rtt: 0.0,
                        battery: None,
                        last_seen: Instant::now(),
                        code: self.next_code.fetch_add(1, Ordering::Relaxed) as u32 % 4095 + 1,
                        vote: None,
                        noise: 0.0,
                        req: Value::Null,
                    });
                    p.conn = Some(conn);
                    p.last_seen = Instant::now();
                    if let Some((pl, src)) = resolved {
                        p.place = Some(pl);
                        p.source = src;
                        p.req = m["place"].clone();
                    }
                }
                *phone_id = Some(id.clone());
                self.send_conn(conn, self.welcome(&id).to_string());
            }
            "place" => {
                let Some(id) = phone_id.clone() else { return };
                let res = self.resolve_place(&m["place"]);
                let ok = res.is_some();
                if let Some((pl, src)) = res {
                    if let Some(p) = self.phones.lock().unwrap().get_mut(&id) {
                        p.place = Some(pl);
                        p.source = src;
                        p.req = m["place"].clone();
                    }
                }
                let you = self.you(&id);
                self.send_conn(conn, json!({ "t": "you", "you": you, "ok": ok }).to_string());
            }
            "stat" => {
                let Some(id) = phone_id.as_ref() else { return };
                if let Some(p) = self.phones.lock().unwrap().get_mut(id) {
                    p.rtt = m["rtt"].as_f64().unwrap_or(p.rtt);
                    p.battery = m["battery"].as_f64().or(p.battery);
                    p.last_seen = Instant::now();
                }
            }
            "vote" => {
                let Some(id) = phone_id.as_ref() else { return };
                let open = self.live.lock().unwrap().vote.as_ref().map(|v| (v.open, v.options.len()));
                if let (Some((true, n)), Some(o)) = (open, m["option"].as_u64()) {
                    if (o as usize) < n {
                        if let Some(p) = self.phones.lock().unwrap().get_mut(id) {
                            p.vote = Some(o as usize);
                        }
                    }
                }
            }
            "noise" => {
                let Some(id) = phone_id.as_ref() else { return };
                if let Some(p) = self.phones.lock().unwrap().get_mut(id) {
                    p.noise = m["v"].as_f64().unwrap_or(0.0).clamp(0.0, 140.0);
                }
            }
            "note" => {
                let open = self.live.lock().unwrap().wedding.messages_open;
                if !open {
                    return;
                }
                let text: String = m["text"].as_str().unwrap_or("").chars().take(280).collect();
                let from: String = m["from"].as_str().unwrap_or("").chars().take(40).collect();
                if text.trim().is_empty() {
                    return;
                }
                let note = Note { text: text.trim().into(), from: from.trim().into(), at: self.now() };
                self.to_ops(json!({ "t": "note", "note": note }));
                self.live.lock().unwrap().notes.push(note);
            }
            _ => {}
        }
    }

    fn you(&self, id: &str) -> Value {
        let phones = self.phones.lock().unwrap();
        let show = self.show.lock().unwrap();
        match phones.get(id) {
            Some(p) => json!({
                "id": p.id,
                "place": p.place,
                "source": p.source,
                "zoneIndex": p.place.as_ref().map(|pl| show.zone_index(&pl.zone)).unwrap_or(-1),
                "code": p.code,
            }),
            None => Value::Null,
        }
    }

    pub fn welcome(&self, id: &str) -> Value {
        let info = self.show.lock().unwrap().public_info();
        let live = self.live.lock().unwrap();
        json!({
            "t": "welcome",
            "now": self.now(),
            "info": info,
            "you": self.you(id),
            "live": self.live_json(&live),
            "bpm": { "bpm": live.bpm, "at": live.beat_at },
            "vote": live.vote,
            "game": live.game,
            "wedding": live.wedding,
        })
    }

    fn live_json(&self, live: &Live) -> Value {
        let locked = self.locked.load(Ordering::Relaxed);
        json!({ "t": "live", "active": live.active, "dmx": live.dmx, "blackout": live.blackout || locked })
    }

    pub fn push_live(&self) {
        let v = { self.live_json(&self.live.lock().unwrap()) };
        self.broadcast(v);
        self.dirty.fetch_add(1, Ordering::Relaxed);
    }

    // ------------------------------------------------------------------ cues

    /// Avisa y devuelve true si la app está bloqueada por la licencia.
    pub fn blocked(&self) -> bool {
        let b = self.locked.load(Ordering::Relaxed);
        if b {
            self.toast("Pixel Crowd está bloqueado: activa tu licencia para usarlo.", "error");
        }
        b
    }

    /// La app de escritorio anota la prueba o licencia; bloqueada = todo a negro.
    pub fn set_license(&self, status: Value, locked: bool, limited: bool) {
        let was = self.locked.swap(locked, Ordering::Relaxed);
        self.limited.store(limited, Ordering::Relaxed);
        *self.lic.lock().unwrap() = status.clone();
        self.to_ops(json!({ "t": "lic", "lic": status }));
        if was != locked {
            if locked {
                let mut live = self.live.lock().unwrap();
                live.follow_seq += 1;
                live.active.clear();
                live.current = None;
            }
            self.push_live();
        }
    }

    pub fn fire_cue(self: &Arc<Self>, idx: usize) {
        if self.blocked() {
            return;
        }
        let Some(cue) = self.show.lock().unwrap().cues.get(idx).cloned() else { return };
        let now = self.now();
        let at = now + LEAD_MS;
        let seq;
        {
            let mut live = self.live.lock().unwrap();
            live.current = Some(idx);
            live.blackout = false;
            if live.show_started.is_none() {
                live.show_started = Some(now);
            }
            let a = Active { effect: cue.effect.clone(), at, fade: cue.fade.max(0.0), cue: Some(cue.number.clone()) };
            if cue.zones.is_empty() {
                live.active.clear();
                live.active.insert("*".into(), a);
            } else {
                for z in &cue.zones {
                    live.active.insert(z.clone(), a.clone());
                }
            }
            live.follow_seq += 1;
            seq = live.follow_seq;
        }
        self.push_live();
        self.to_ops(json!({ "t": "fired", "index": idx, "number": cue.number, "at": at }));
        if let Some(f) = cue.follow {
            let me = self.clone();
            self.spawn(async move {
                tokio::time::sleep(Duration::from_secs_f64(f.max(0.0))).await;
                if me.live.lock().unwrap().follow_seq == seq {
                    me.go();
                }
            });
        }
    }

    /// Lanza una tarea en el runtime del núcleo, desde cualquier hilo.
    pub fn spawn<F: std::future::Future<Output = ()> + Send + 'static>(&self, f: F) {
        match (&self.rt, tokio::runtime::Handle::try_current()) {
            (_, Ok(h)) => {
                h.spawn(f);
            }
            (Some(h), Err(_)) => {
                h.spawn(f);
            }
            (None, Err(_)) => {}
        }
    }

    pub fn go(self: &Arc<Self>) {
        let next = {
            let live = self.live.lock().unwrap();
            let n = self.show.lock().unwrap().cues.len();
            match live.current {
                None => 0,
                Some(i) => i + 1,
            }
            .min(n)
        };
        if next < self.show.lock().unwrap().cues.len() {
            self.fire_cue(next);
        } else {
            self.toast("No hay más cues en la lista", "info");
        }
    }

    pub fn stop(&self) {
        {
            let mut live = self.live.lock().unwrap();
            live.follow_seq += 1;
            live.active.clear();
            live.active.insert(
                "*".into(),
                Active { effect: Effect { kind: "solid".into(), params: json!({ "colorA": "#000000" }) }, at: self.now() + LEAD_MS, fade: 1.0, cue: None },
            );
            live.current = None;
        }
        self.push_live();
    }

    pub fn set_blackout(&self, on: bool) {
        self.live.lock().unwrap().blackout = on;
        self.push_live();
    }

    /// "Probar en el público": un efecto suelto, sin tocar la lista.
    pub fn preview(&self, effect: Effect, zones: Vec<String>, fade: f64) {
        if self.blocked() {
            return;
        }
        {
            let mut live = self.live.lock().unwrap();
            live.follow_seq += 1;
            let a = Active { effect, at: self.now() + LEAD_MS, fade, cue: None };
            if zones.is_empty() {
                live.active.clear();
                live.active.insert("*".into(), a);
            } else {
                for z in zones {
                    live.active.insert(z, a.clone());
                }
            }
        }
        self.push_live();
    }

    pub fn tap(&self) {
        let now = self.now();
        let bpm = {
            let mut live = self.live.lock().unwrap();
            live.taps.retain(|t| now - t < 3000.0);
            live.taps.push(now);
            if live.taps.len() >= 2 {
                let n = live.taps.len();
                let avg = (live.taps[n - 1] - live.taps[0]) / (n - 1) as f64;
                live.bpm = (60000.0 / avg).clamp(30.0, 300.0).round();
            }
            live.beat_at = now;
            live.bpm
        };
        self.send_bpm(bpm);
    }

    pub fn set_bpm(&self, bpm: f64) {
        let bpm = bpm.clamp(30.0, 300.0);
        {
            let mut live = self.live.lock().unwrap();
            live.bpm = bpm;
            live.beat_at = self.now();
        }
        self.send_bpm(bpm);
    }

    fn send_bpm(&self, bpm: f64) {
        let at = self.live.lock().unwrap().beat_at;
        self.broadcast(json!({ "t": "bpm", "bpm": bpm, "at": at }));
    }

    /// Llega un timecode nuevo (LTC): dispara los cues que tengan esa hora como disparo.
    pub fn timecode(self: &Arc<Self>, tc: &str) {
        let to_fire: Vec<usize> = {
            let mut live = self.live.lock().unwrap();
            let prev = live.tc.replace(tc.to_string());
            // si el tiempo retrocede (se rebobinó), se pueden volver a disparar
            if let Some(p) = prev {
                if tc < p.as_str() {
                    live.tc_fired.retain(|f| f.as_str() < tc);
                }
            }
            let show = self.show.lock().unwrap();
            let mut v = vec![];
            for (i, c) in show.cues.iter().enumerate() {
                if c.trigger.kind == "timecode" && !c.trigger.value.is_empty() {
                    let key = format!("{}@{}", c.id, c.trigger.value);
                    if tc >= c.trigger.value.as_str() && !live.tc_fired.contains(&key) {
                        // solo si es reciente (no dispara todo lo anterior al saltar adelante)
                        if tc_secs(tc) - tc_secs(&c.trigger.value) < 2.0 {
                            v.push(i);
                        }
                        live.tc_fired.push(key);
                    }
                }
            }
            v
        };
        for i in to_fire {
            self.fire_cue(i);
        }
    }

    pub fn midi_note(self: &Arc<Self>, note: u8) {
        let (go, stop, cue) = {
            let show = self.show.lock().unwrap();
            let cue = show.cues.iter().position(|c| c.trigger.kind == "midi" && c.trigger.value.trim().parse::<u8>().ok() == Some(note));
            (show.io.midi.go_note, show.io.midi.stop_note, cue)
        };
        if let Some(i) = cue {
            self.fire_cue(i);
        } else if note == go {
            self.go();
        } else if note == stop {
            self.stop();
        }
    }

    // ------------------------------------------------------------------ DMX (fixture virtual)

    /// 8 canales por zona: dimmer, R, G, B, efecto, velocidad, tamaño, estrobo.
    pub fn dmx_frame(&self, data: &[u8], address: u16) -> bool {
        if self.locked.load(Ordering::Relaxed) {
            return false;
        }
        let zones: Vec<String> = self.show.lock().unwrap().zones.iter().map(|z| z.id.clone()).collect();
        let base = address.max(1) as usize - 1;
        let mut new = BTreeMap::new();
        for (i, z) in zones.iter().enumerate() {
            let o = base + i * 8;
            if o + 8 > data.len() {
                break;
            }
            let ch = &data[o..o + 8];
            if ch[0] == 0 {
                continue;
            }
            let d = ch[0] as f64 / 255.0;
            let col = [(ch[1] as f64 * d) as u8, (ch[2] as f64 * d) as u8, (ch[3] as f64 * d) as u8];
            let kind = match ch[4] / 32 {
                0 => "solid",
                1 => "wave",
                2 => "pulse",
                3 => "radial",
                4 => "sparkle",
                5 => "sweep",
                6 => "gradient",
                _ => "rainbow",
            };
            new.insert(
                z.clone(),
                Effect {
                    kind: kind.into(),
                    params: json!({
                        "colorA": util::hex(col), "colorB": "#000000",
                        "speed": ch[5] as f64 / 255.0 * 4.0, "size": (ch[6] as f64 / 255.0).max(0.02),
                        "direction": "lr", "strobe": ch[7] as f64 / 255.0
                    }),
                },
            );
        }
        let mut live = self.live.lock().unwrap();
        if live.dmx != new {
            live.dmx = new;
            true
        } else {
            false
        }
    }

    // ------------------------------------------------------------------ interacción

    pub fn vote_start(&self, question: String, options: Vec<VoteOption>, seconds: f64) {
        for p in self.phones.lock().unwrap().values_mut() {
            p.vote = None;
        }
        let v = Vote {
            question,
            options,
            open: true,
            ends_at: if seconds > 0.0 { self.now() + seconds * 1000.0 } else { 0.0 },
            result: BTreeMap::new(),
            winner: None,
        };
        self.live.lock().unwrap().vote = Some(v.clone());
        self.broadcast(json!({ "t": "vote", "vote": v }));
    }

    /// Conteo por opción: total y por zona.
    pub fn vote_counts(&self) -> (Vec<u64>, BTreeMap<String, Vec<u64>>) {
        let n = self.live.lock().unwrap().vote.as_ref().map(|v| v.options.len()).unwrap_or(0);
        let mut total = vec![0u64; n];
        let mut per: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for p in self.phones.lock().unwrap().values() {
            if let Some(o) = p.vote.filter(|o| *o < n) {
                total[o] += 1;
                let z = p.place.as_ref().map(|pl| pl.zone.clone()).unwrap_or_default();
                per.entry(z).or_insert_with(|| vec![0; n])[o] += 1;
            }
        }
        (total, per)
    }

    pub fn vote_close(&self) {
        let (total, per) = self.vote_counts();
        let argmax = |v: &Vec<u64>| v.iter().enumerate().max_by_key(|(_, c)| **c).map(|(i, _)| i);
        let vote = {
            let mut live = self.live.lock().unwrap();
            let Some(v) = live.vote.as_mut() else { return };
            v.open = false;
            v.winner = if total.iter().any(|c| *c > 0) { argmax(&total) } else { None };
            v.result = per.iter().filter_map(|(z, c)| argmax(c).map(|w| (z.clone(), w))).collect();
            let v = v.clone();
            // cada zona se pinta del color que ganó en ella (o del ganador general)
            let at = self.now() + LEAD_MS;
            if let Some(w) = v.winner {
                live.active.clear();
                let fxc = |c: &str| Effect { kind: "pulse".into(), params: json!({ "colorA": c, "colorB": "#07080F", "speed": 1.0 }) };
                live.active.insert("*".into(), Active { effect: fxc(&v.options[w].color), at, fade: 0.8, cue: None });
                for (z, o) in &v.result {
                    if !z.is_empty() {
                        live.active.insert(z.clone(), Active { effect: fxc(&v.options[*o].color), at, fade: 0.8, cue: None });
                    }
                }
            }
            v
        };
        self.broadcast(json!({ "t": "vote", "vote": vote }));
        self.push_live();
    }

    pub fn vote_clear(&self) {
        self.live.lock().unwrap().vote = None;
        self.broadcast(json!({ "t": "vote", "vote": Value::Null }));
    }

    /// Nivel de ruido promedio por zona (solo teléfonos conectados que mandan nivel).
    pub fn noise_levels(&self) -> BTreeMap<String, f64> {
        let mut acc: BTreeMap<String, (f64, u32)> = BTreeMap::new();
        for p in self.phones.lock().unwrap().values() {
            if p.conn.is_some() && p.noise > 0.0 {
                let z = p.place.as_ref().map(|pl| pl.zone.clone()).unwrap_or_default();
                let e = acc.entry(z).or_default();
                e.0 += p.noise;
                e.1 += 1;
            }
        }
        acc.into_iter().map(|(z, (s, n))| (z, s / n as f64)).collect()
    }

    pub fn game_start(&self, title: String) {
        for p in self.phones.lock().unwrap().values_mut() {
            p.noise = 0.0;
        }
        let g = Game { title, active: true, winner: None };
        self.live.lock().unwrap().game = Some(g.clone());
        self.broadcast(json!({ "t": "game", "game": g }));
    }

    pub fn game_stop(&self) {
        let levels = self.noise_levels();
        let winner = levels.iter().filter(|(z, _)| !z.is_empty()).max_by(|a, b| a.1.total_cmp(b.1)).map(|(z, _)| z.clone());
        let g = {
            let mut live = self.live.lock().unwrap();
            let Some(g) = live.game.as_mut() else { return };
            g.active = false;
            g.winner = winner.clone();
            let g = g.clone();
            if let Some(w) = &winner {
                let at = self.now() + LEAD_MS;
                live.active.clear();
                live.active.insert("*".into(), Active { effect: Effect { kind: "solid".into(), params: json!({ "colorA": "#101018" }) }, at, fade: 0.5, cue: None });
                live.active.insert(w.clone(), Active { effect: Effect { kind: "sparkle".into(), params: json!({ "colorA": "#FFFFFF", "colorB": "#2FD696", "speed": 2.0 }) }, at, fade: 0.3, cue: None });
            }
            g
        };
        self.broadcast(json!({ "t": "game", "game": g }));
        self.push_live();
    }

    pub fn game_clear(&self) {
        self.live.lock().unwrap().game = None;
        self.broadcast(json!({ "t": "game", "game": Value::Null }));
    }

    pub fn wedding_set(&self, w: &Value) {
        let wd = {
            let mut live = self.live.lock().unwrap();
            let wd = &mut live.wedding;
            if let Some(t) = w["title"].as_str() {
                wd.title = t.chars().take(80).collect();
            }
            if let Some(s) = w["countdownSeconds"].as_f64() {
                wd.countdown_to = if s > 0.0 { self.now() + s * 1000.0 } else { 0.0 };
            }
            if let Some(b) = w["messagesOpen"].as_bool() {
                wd.messages_open = b;
            }
            if let Some(b) = w["candles"].as_bool() {
                wd.candles = b;
            }
            wd.clone()
        };
        self.broadcast(json!({ "t": "wedding", "wedding": wd }));
    }

    pub fn calib_start(&self) {
        // Cada teléfono parpadea su código: destello de sincronía, pausa y 12 bits
        let at = self.now() + 1500.0;
        let bit = 250.0;
        self.live.lock().unwrap().calib_until = at + 600.0 + 300.0 + 12.0 * bit + 500.0;
        let codes: Vec<(u64, u32)> = self.phones.lock().unwrap().values().filter_map(|p| p.conn.map(|c| (c, p.code))).collect();
        for (conn, code) in codes {
            self.send_conn(conn, json!({ "t": "calib", "code": code, "at": at, "bit": bit, "sync": 600, "gap": 300 }).to_string());
        }
        self.to_ops(json!({ "t": "calib", "at": at, "bit": bit, "sync": 600, "gap": 300 }));
    }

    pub fn calib_assign(&self, items: &[Value]) -> usize {
        let mut n = 0;
        let show = self.show.lock().unwrap();
        let mut phones = self.phones.lock().unwrap();
        for it in items {
            let (Some(code), Some(x), Some(y)) = (it["code"].as_u64(), it["x"].as_f64(), it["y"].as_f64()) else { continue };
            if let Some(p) = phones.values_mut().find(|p| p.code as u64 == code) {
                // la zona: la de la butaca más cercana
                let mut best = (f64::MAX, String::new());
                for s in &show.venue.sections {
                    for r in 0..s.rows {
                        for c in 0..s.cols {
                            if let Some(pl) = show.seat_place(&s.id, r, c) {
                                let d = (pl.x - x).powi(2) + (pl.y - y).powi(2);
                                if d < best.0 {
                                    best = (d, pl.zone);
                                }
                            }
                        }
                    }
                }
                p.place = Some(Place { x, y, zone: best.1, label: "Ubicado por cámara".into() });
                p.source = "camara".into();
                n += 1;
            }
        }
        drop(phones);
        drop(show);
        // a cada teléfono ubicado se le avisa su lugar nuevo
        let list: Vec<(u64, String)> = self.phones.lock().unwrap().values().filter(|p| p.source == "camara").filter_map(|p| p.conn.map(|c| (c, p.id.clone()))).collect();
        for (c, id) in list {
            self.send_conn(c, json!({ "t": "you", "you": self.you(&id), "ok": true }).to_string());
        }
        n
    }

    // ------------------------------------------------------------------ show

    pub fn set_show(&self, show: Show) {
        *self.show.lock().unwrap() = show;
        self.after_show_change();
    }

    pub fn after_show_change(&self) {
        // se recalculan los lugares de los teléfonos con el venue nuevo
        let reqs: Vec<(String, Value)> =
            self.phones.lock().unwrap().values().filter(|p| p.source == "butaca" || p.source == "mesa").map(|p| (p.id.clone(), p.req.clone())).collect();
        for (id, req) in reqs {
            let res = self.resolve_place(&req);
            if let Some(p) = self.phones.lock().unwrap().get_mut(&id) {
                match res {
                    Some((pl, _)) => p.place = Some(pl),
                    None => {
                        p.place = None;
                        p.source.clear();
                    }
                }
            }
        }
        let info = self.show.lock().unwrap().public_info();
        self.broadcast(json!({ "t": "info", "info": info }));
        self.send_show();
        self.dirty.fetch_add(1, Ordering::Relaxed);
        self.io_gen.fetch_add(1, Ordering::Relaxed);
    }

    pub fn send_show(&self) {
        let show = self.show.lock().unwrap().clone();
        let path = self.show_path.lock().unwrap().as_ref().map(|p| p.display().to_string());
        let modified = self.modified.load(Ordering::Relaxed);
        self.to_ops(json!({ "t": "show", "show": show, "path": path, "modified": modified }));
    }

    pub fn take_dirty(&self) -> u64 {
        self.dirty.load(Ordering::Relaxed)
    }

    // ------------------------------------------------------------------ estado para el operador

    pub fn phone_urls(&self) -> Vec<Value> {
        let port = self.io.lock().unwrap().server_port;
        let pref = self.show.lock().unwrap().io.interface_ip.clone();
        let mut ips = util::local_ips();
        if let Some(i) = ips.iter().position(|(_, ip)| *ip == pref) {
            let x = ips.remove(i);
            ips.insert(0, x);
        }
        if ips.is_empty() {
            ips.push(("local".into(), "127.0.0.1".into()));
        }
        ips.into_iter().map(|(n, ip)| json!({ "name": n, "ip": ip, "url": format!("http://{}:{}/", ip, port) })).collect()
    }

    pub fn stat(&self) -> Value {
        let now = self.now();
        let show = self.show.lock().unwrap();
        let phones = self.phones.lock().unwrap();
        let mut per_zone: BTreeMap<String, u64> = BTreeMap::new();
        let (mut conn, mut rtt_sum, mut rtt_n, mut bat_sum, mut bat_n, mut unplaced) = (0u64, 0.0, 0u64, 0.0, 0u64, 0u64);
        for p in phones.values() {
            if p.conn.is_none() {
                continue;
            }
            conn += 1;
            if p.rtt > 0.0 {
                rtt_sum += p.rtt;
                rtt_n += 1;
            }
            if let Some(b) = p.battery {
                bat_sum += b;
                bat_n += 1;
            }
            match &p.place {
                Some(pl) => *per_zone.entry(pl.zone.clone()).or_default() += 1,
                None => unplaced += 1,
            }
        }
        drop(phones);
        let total_seats = show.total_seats();
        drop(show);
        let live = self.live.lock().unwrap();
        let tc = live.tc.clone().unwrap_or_else(|| {
            let t = live.show_started.map(|s| (now - s) / 1000.0).unwrap_or(0.0);
            secs_tc(t, 30)
        });
        let vote = live.vote.clone();
        let game = live.game.clone();
        let wedding = live.wedding.clone();
        let current = live.current;
        let active = live.active.clone();
        let blackout = live.blackout;
        let bpm = live.bpm;
        let dmx_zones = live.dmx.len();
        let dmx = live.dmx.clone();
        let beat_at = live.beat_at;
        let calib = live.calib_until > now;
        drop(live);
        let registered = self.phones.lock().unwrap().len();
        let (vt, vz) = if vote.is_some() { self.vote_counts() } else { (vec![], BTreeMap::new()) };
        json!({
            "t": "stat",
            "now": now,
            "phones": {
                "connected": conn, "registered": registered, "perZone": per_zone, "unplaced": unplaced,
                "avgRtt": if rtt_n > 0 { rtt_sum / rtt_n as f64 } else { 0.0 },
                "avgBattery": if bat_n > 0 { Some(bat_sum / bat_n as f64) } else { None },
                "seats": total_seats,
            },
            "live": { "current": current, "active": active, "dmx": dmx, "blackout": blackout, "bpm": bpm, "beatAt": beat_at, "dmxZones": dmx_zones, "calibrating": calib },
            "tc": tc,
            "tcSource": if self.io.lock().unwrap().ltc.running { "LTC" } else { "Show" },
            "io": *self.io.lock().unwrap(),
            "vote": vote, "voteTotal": vt, "voteZones": vz,
            "game": game, "noise": self.noise_levels(),
            "wedding": wedding,
            "urls": self.phone_urls(),
            "lic": *self.lic.lock().unwrap(),
        })
    }

    /// Posiciones de los teléfonos conectados para el mapa de calor: [x, y, rtt, batería]
    pub fn heat(&self) -> Value {
        let phones = self.phones.lock().unwrap();
        let v: Vec<Value> = phones
            .values()
            .filter(|p| p.conn.is_some())
            .filter_map(|p| p.place.as_ref().map(|pl| json!([(pl.x * 1000.0).round() / 1000.0, (pl.y * 1000.0).round() / 1000.0, p.rtt.round(), p.battery.map(|b| (b * 100.0).round())])))
            .collect();
        json!({ "t": "heat", "phones": v })
    }

    /// Reparte la imagen de video: a cada teléfono, el color de su lugar.
    pub fn send_pixels(&self) {
        if self.locked.load(Ordering::Relaxed) {
            return;
        }
        let Some(grid) = self.grid.lock().unwrap().clone() else { return };
        let uses_video = {
            let live = self.live.lock().unwrap();
            live.active.values().any(|a| a.effect.kind == "video")
        };
        if !uses_video {
            return;
        }
        let targets: Vec<(u64, f64, f64)> = self.phones.lock().unwrap().values().filter_map(|p| Some((p.conn?, p.place.as_ref()?.x, p.place.as_ref()?.y))).collect();
        let conns = self.conns.lock().unwrap();
        for (c, x, y) in targets {
            if let Some(tx) = conns.get(&c) {
                let px = grid.sample(x, y);
                let _ = tx.send(format!("{{\"t\":\"px\",\"c\":[{},{},{}]}}", px[0], px[1], px[2]));
            }
        }
    }

    pub fn forget_offline(&self) {
        self.phones.lock().unwrap().retain(|_, p| p.conn.is_some());
    }

    pub fn reset_live(&self) {
        {
            let mut live = self.live.lock().unwrap();
            live.current = None;
            live.active.clear();
            live.show_started = None;
            live.tc_fired.clear();
            live.follow_seq += 1;
        }
        self.push_live();
    }

    pub fn set_hex_palette(&self, pal: Vec<String>) {
        self.show.lock().unwrap().palette = pal.iter().map(|c| hex_ok(c)).collect();
    }
}

pub fn tc_secs(tc: &str) -> f64 {
    let p: Vec<f64> = tc.split([':', ';', '.']).map(|x| x.parse().unwrap_or(0.0)).collect();
    if p.len() < 3 {
        return 0.0;
    }
    p[0] * 3600.0 + p[1] * 60.0 + p[2] + p.get(3).copied().unwrap_or(0.0) / 30.0
}

pub fn secs_tc(t: f64, fps: u32) -> String {
    let t = t.max(0.0);
    let total = t.floor() as u64;
    let f = ((t - t.floor()) * fps as f64).floor() as u64;
    format!("{:02}:{:02}:{:02}:{:02}", total / 3600, (total / 60) % 60, total % 60, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core() -> Shared {
        Core::new(Show::default(), None, Box::new(NoHost))
    }

    fn phone(c: &Shared, id: &str, place: Value) -> (u64, mpsc::UnboundedReceiver<String>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let conn = c.add_conn(tx);
        let mut pid = None;
        c.phone_message(conn, &mut pid, &json!({ "t": "hello", "id": id, "place": place }).to_string());
        (conn, rx)
    }

    #[test]
    fn registro_por_butaca_y_zona() {
        let c = core();
        let (_, mut rx) = phone(&c, "a1", json!({ "kind": "butaca", "section": "centro", "row": "B", "seat": "15" }));
        let w: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(w["t"], "welcome");
        assert_eq!(w["you"]["place"]["zone"], "vip");
        let (_, mut rx2) = phone(&c, "a2", json!({ "kind": "zona", "id": "general" }));
        let w2: Value = serde_json::from_str(&rx2.try_recv().unwrap()).unwrap();
        assert_eq!(w2["you"]["place"]["zone"], "general");
        assert_eq!(c.stat()["phones"]["connected"], 2);
    }

    #[tokio::test]
    async fn go_avanza_y_manda_live() {
        let c = core();
        let (_, mut rx) = phone(&c, "a1", json!({ "kind": "zona", "id": "vip" }));
        rx.try_recv().unwrap();
        c.go();
        let m: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(m["t"], "live");
        assert_eq!(m["active"]["*"]["cue"], "1");
        c.go();
        assert_eq!(c.live.lock().unwrap().current, Some(1));
    }

    #[test]
    fn votacion_por_zonas() {
        let c = core();
        let mut ids = vec![];
        for (i, z) in ["vip", "vip", "general"].iter().enumerate() {
            let id = format!("p{i}");
            let (conn, _rx) = phone(&c, &id, json!({ "kind": "zona", "id": z }));
            ids.push((conn, id));
        }
        c.vote_start("¿?".into(), vec![VoteOption { label: "A".into(), color: "#FF0000".into() }, VoteOption { label: "B".into(), color: "#0000FF".into() }], 0.0);
        let votes = [0, 0, 1];
        for ((conn, id), o) in ids.iter().zip(votes) {
            let mut pid = Some(id.clone());
            c.phone_message(*conn, &mut pid, &json!({ "t": "vote", "option": o }).to_string());
        }
        let (t, _) = c.vote_counts();
        assert_eq!(t, vec![2, 1]);
        c.vote_close();
        let live = c.live.lock().unwrap();
        let v = live.vote.as_ref().unwrap();
        assert_eq!(v.winner, Some(0));
        assert_eq!(v.result.get("general"), Some(&1));
        assert!(live.active.contains_key("general"));
    }

    #[test]
    fn dmx_fixture_virtual() {
        let c = core();
        let mut data = vec![0u8; 512];
        data[8] = 255; // zona 2 (platea): dimmer
        data[9] = 255; // rojo
        data[12] = 40; // efecto: ola
        assert!(c.dmx_frame(&data, 1));
        let live = c.live.lock().unwrap();
        assert_eq!(live.dmx.len(), 1);
        assert_eq!(live.dmx["platea"].kind, "wave");
        assert_eq!(live.dmx["platea"].params["colorA"], "#FF0000");
        drop(live);
        assert!(!c.dmx_frame(&data, 1), "sin cambios no se reenvía");
    }

    #[tokio::test]
    async fn timecode_dispara_cue() {
        let c = core();
        {
            let mut s = c.show.lock().unwrap();
            s.cues[2].trigger = Trigger { kind: "timecode".into(), value: "00:01:00:00".into() };
        }
        c.timecode("00:00:59:29");
        assert_eq!(c.live.lock().unwrap().current, None);
        c.timecode("00:01:00:01");
        assert_eq!(c.live.lock().unwrap().current, Some(2));
        // no se repite
        c.live.lock().unwrap().current = Some(0);
        c.timecode("00:01:00:05");
        assert_eq!(c.live.lock().unwrap().current, Some(0));
    }

    #[test]
    fn formato_tc() {
        assert_eq!(secs_tc(3661.5, 30), "01:01:01:15");
        assert!((tc_secs("01:01:01:15") - 3661.5).abs() < 1e-9);
    }
}
