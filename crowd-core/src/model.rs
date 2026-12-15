//! El show: venue (secciones, butacas, mesas), zonas, cues y ajustes. Se guarda como JSON (.crowd).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const NOMBRE_APP: &str = "Pixel Crowd";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Show {
    pub version: u32,
    pub name: String,
    pub venue: Venue,
    pub zones: Vec<Zone>,
    pub cues: Vec<Cue>,
    pub io: IoSettings,
    pub safety: Safety,
    /// Paleta guardada por el operador para el editor de efectos
    pub palette: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Venue {
    pub name: String,
    /// butaca | mesa | zona | camara
    pub mode: String,
    pub sections: Vec<Section>,
    pub tables: Vec<Table>,
    /// zona asignada a mano a una butaca: "seccion:fila:columna" -> id de zona
    pub seat_zones: BTreeMap<String, String>,
    /// escenario, en coordenadas 0..1 del venue
    pub stage: Rect,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Section {
    pub id: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub rows: u32,
    pub cols: u32,
    /// número de la primera butaca de cada fila
    pub first_seat: u32,
    /// zona de las butacas que no tienen una asignada a mano
    pub zone: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Table {
    pub id: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub zone: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cue {
    pub id: String,
    pub number: String,
    pub name: String,
    pub effect: Effect,
    /// segundos de fundido desde lo que estaba
    pub fade: f64,
    pub trigger: Trigger,
    /// zonas a las que aplica; vacío = todas
    pub zones: Vec<String>,
    /// si tiene valor, pasa solo al siguiente cue tras estos segundos
    pub follow: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Effect {
    pub kind: String,
    pub params: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Trigger {
    /// manual | timecode | midi | osc | artnet
    pub kind: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IoSettings {
    pub server_port: u16,
    pub artnet: DmxIn,
    pub sacn: DmxIn,
    pub osc: OscIn,
    pub midi: MidiIn,
    pub ltc: LtcIn,
    pub ndi: NdiIn,
    pub ultrasonic: bool,
    /// interfaz de red cuya IP va en el QR (vacío = la primera que se encuentre)
    pub interface_ip: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DmxIn {
    pub enabled: bool,
    pub universe: u16,
    pub address: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct OscIn {
    pub enabled: bool,
    pub port: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MidiIn {
    pub enabled: bool,
    pub port: String,
    pub channel: u8,
    pub go_note: u8,
    pub stop_note: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LtcIn {
    pub enabled: bool,
    pub device: String,
    pub fps: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct NdiIn {
    pub enabled: bool,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Safety {
    pub max_strobe_hz: f64,
    pub max_brightness: f64,
}

impl Default for Rect {
    fn default() -> Self {
        Rect { x: 0.2, y: 0.0, w: 0.6, h: 0.08 }
    }
}

impl Default for Section {
    fn default() -> Self {
        Section { id: new_id(), name: "Sección".into(), x: 0.0, y: 0.15, w: 0.3, h: 0.8, rows: 10, cols: 10, first_seat: 1, zone: String::new() }
    }
}
impl Default for Table {
    fn default() -> Self {
        Table { id: new_id(), name: "Mesa".into(), x: 0.5, y: 0.5, zone: String::new() }
    }
}
impl Default for Zone {
    fn default() -> Self {
        Zone { id: new_id(), name: "Zona".into(), color: "#64C4FF".into() }
    }
}
impl Default for Effect {
    fn default() -> Self {
        Effect { kind: "solid".into(), params: json!({ "colorA": "#64C4FF", "colorB": "#000000", "speed": 1.0, "size": 0.3, "direction": "lr" }) }
    }
}
impl Default for Trigger {
    fn default() -> Self {
        Trigger { kind: "manual".into(), value: String::new() }
    }
}
impl Default for Cue {
    fn default() -> Self {
        Cue { id: new_id(), number: "1".into(), name: "Cue".into(), effect: Effect::default(), fade: 1.0, trigger: Trigger::default(), zones: vec![], follow: None }
    }
}
impl Default for DmxIn {
    fn default() -> Self {
        DmxIn { enabled: false, universe: 1, address: 1 }
    }
}
impl Default for OscIn {
    fn default() -> Self {
        OscIn { enabled: true, port: 53000 }
    }
}
impl Default for MidiIn {
    fn default() -> Self {
        MidiIn { enabled: false, port: String::new(), channel: 1, go_note: 60, stop_note: 61 }
    }
}
impl Default for LtcIn {
    fn default() -> Self {
        LtcIn { enabled: false, device: String::new(), fps: 30 }
    }
}
impl Default for NdiIn {
    fn default() -> Self {
        NdiIn { enabled: false, source: String::new() }
    }
}
impl Default for IoSettings {
    fn default() -> Self {
        IoSettings {
            server_port: 8080,
            artnet: DmxIn::default(),
            sacn: DmxIn::default(),
            osc: OscIn::default(),
            midi: MidiIn::default(),
            ltc: LtcIn::default(),
            ndi: NdiIn::default(),
            ultrasonic: false,
            interface_ip: String::new(),
        }
    }
}
impl Default for Safety {
    fn default() -> Self {
        Safety { max_strobe_hz: 3.0, max_brightness: 0.85 }
    }
}
impl Default for Venue {
    fn default() -> Self {
        Venue { name: "Venue".into(), mode: "butaca".into(), sections: vec![], tables: vec![], seat_zones: BTreeMap::new(), stage: Rect::default() }
    }
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..10].to_string()
}

fn fx(kind: &str, params: Value) -> Effect {
    Effect { kind: kind.into(), params }
}

impl Default for Show {
    /// Show de ejemplo: un auditorio de tres secciones con zonas VIP, Platea y General.
    fn default() -> Self {
        let zones = vec![
            Zone { id: "vip".into(), name: "VIP".into(), color: "#35D3E2".into() },
            Zone { id: "platea".into(), name: "Platea".into(), color: "#8B7BF2".into() },
            Zone { id: "general".into(), name: "General".into(), color: "#E0A030".into() },
        ];
        let sec = |id: &str, name: &str, x: f64, w: f64, cols: u32, first: u32| Section {
            id: id.into(),
            name: name.into(),
            x,
            y: 0.16,
            w,
            h: 0.82,
            rows: 14,
            cols,
            first_seat: first,
            zone: "platea".into(),
        };
        let sections = vec![
            sec("izq", "Izquierda", 0.0, 0.28, 12, 1),
            sec("centro", "Centro", 0.31, 0.38, 16, 13),
            sec("der", "Derecha", 0.72, 0.28, 12, 29),
        ];
        let mut seat_zones = BTreeMap::new();
        for s in &sections {
            for r in 0..s.rows {
                let z = if r < 4 { "vip" } else if r < 10 { "platea" } else { "general" };
                for c in 0..s.cols {
                    seat_zones.insert(format!("{}:{}:{}", s.id, r, c), z.to_string());
                }
            }
        }
        let p = |a: &str, b: &str| json!({ "colorA": a, "colorB": b, "speed": 1.0, "size": 0.3, "direction": "lr" });
        let cue = |n: &str, name: &str, effect: Effect, fade: f64, tk: &str, tv: &str| Cue {
            id: new_id(),
            number: n.into(),
            name: name.into(),
            effect,
            fade,
            trigger: Trigger { kind: tk.into(), value: tv.into() },
            zones: vec![],
            follow: None,
        };
        let cues = vec![
            cue("1", "Entrada del público", fx("solid", json!({ "colorA": "#1B3A8F", "colorB": "#000000" })), 3.0, "manual", ""),
            cue("2", "Intro canción 1", fx("pulse", p("#64C4FF", "#07080F")), 0.5, "manual", ""),
            cue("3", "Coro — ola", fx("wave", p("#8B7BF2", "#35D3E2")), 1.0, "manual", ""),
            cue("4", "Puente", fx("sparkle", p("#FFFFFF", "#07080F")), 2.0, "manual", ""),
            cue("5", "Zonas de color", fx("zones", p("#64C4FF", "#000000")), 1.0, "manual", ""),
            cue("6", "Final", fx("text", json!({ "colorA": "#FFFFFF", "colorB": "#07080F", "text": "GRACIAS", "speed": 0.6 })), 1.5, "manual", ""),
        ];
        Show {
            version: 1,
            name: "Show nuevo".into(),
            venue: Venue { name: "Auditorio".into(), mode: "butaca".into(), sections, tables: vec![], seat_zones, stage: Rect::default() },
            zones,
            cues,
            io: IoSettings::default(),
            safety: Safety::default(),
            palette: vec!["#64C4FF", "#35D3E2", "#2FD696", "#8B7BF2", "#E0A030", "#E0574C", "#FFFFFF", "#000000"].into_iter().map(String::from).collect(),
        }
    }
}

/// Ubicación de un lugar del venue en coordenadas 0..1 y su zona.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub zone: String,
    pub label: String,
}

impl Show {
    pub fn zone_index(&self, id: &str) -> i64 {
        self.zones.iter().position(|z| z.id == id).map(|i| i as i64).unwrap_or(-1)
    }

    fn row_label(r: u32) -> String {
        // A..Z, luego AA, AB...
        let mut n = r;
        let mut s = String::new();
        loop {
            s.insert(0, (b'A' + (n % 26) as u8) as char);
            if n < 26 {
                break;
            }
            n = n / 26 - 1;
        }
        s
    }

    /// Busca una butaca por sección, fila (letra o número desde 1) y número de butaca.
    pub fn find_seat(&self, section: &str, row: &str, seat: &str) -> Option<(String, u32, u32)> {
        let row = row.trim().to_uppercase();
        let seat_n: u32 = seat.trim().parse().ok()?;
        let cands: Vec<&Section> = if section.is_empty() {
            self.venue.sections.iter().collect()
        } else {
            self.venue.sections.iter().filter(|s| s.id == section || s.name.eq_ignore_ascii_case(section)).collect()
        };
        for s in cands {
            let Some(r) = (0..s.rows).find(|r| Self::row_label(*r) == row || (r + 1).to_string() == row) else { continue };
            if seat_n >= s.first_seat && seat_n < s.first_seat + s.cols {
                return Some((s.id.clone(), r, seat_n - s.first_seat));
            }
        }
        None
    }

    pub fn seat_place(&self, sec: &str, r: u32, c: u32) -> Option<Place> {
        let s = self.venue.sections.iter().find(|s| s.id == sec)?;
        if r >= s.rows || c >= s.cols {
            return None;
        }
        let key = format!("{}:{}:{}", sec, r, c);
        let zone = self.venue.seat_zones.get(&key).cloned().unwrap_or_else(|| s.zone.clone());
        Some(Place {
            x: s.x + (c as f64 + 0.5) / s.cols as f64 * s.w,
            y: s.y + (r as f64 + 0.5) / s.rows as f64 * s.h,
            zone,
            label: format!("{} · Fila {} · Butaca {}", s.name, Self::row_label(r), s.first_seat + c),
        })
    }

    pub fn table_place(&self, id: &str) -> Option<Place> {
        let t = self.venue.tables.iter().find(|t| t.id == id || t.name.eq_ignore_ascii_case(id))?;
        Some(Place { x: t.x, y: t.y, zone: t.zone.clone(), label: t.name.clone() })
    }

    /// Un punto al azar dentro de las butacas de una zona (o en todo el venue si no tiene butacas).
    pub fn zone_place(&self, zone: &str) -> Place {
        use rand::seq::SliceRandom;
        let mut seats = vec![];
        for s in &self.venue.sections {
            for r in 0..s.rows {
                for c in 0..s.cols {
                    let key = format!("{}:{}:{}", s.id, r, c);
                    let z = self.venue.seat_zones.get(&key).unwrap_or(&s.zone);
                    if z == zone {
                        seats.push((s.id.clone(), r, c));
                    }
                }
            }
        }
        let name = self.zones.iter().find(|z| z.id == zone).map(|z| z.name.clone()).unwrap_or_default();
        if let Some((s, r, c)) = seats.choose(&mut rand::thread_rng()) {
            if let Some(mut p) = self.seat_place(s, *r, *c) {
                p.label = name;
                return p;
            }
        }
        let i = self.zone_index(zone).max(0) as f64;
        let n = self.zones.len().max(1) as f64;
        Place { x: (i + rand::random::<f64>()) / n, y: 0.3 + rand::random::<f64>() * 0.6, zone: zone.into(), label: name }
    }

    pub fn total_seats(&self) -> u32 {
        self.venue.sections.iter().map(|s| s.rows * s.cols).sum::<u32>() + self.venue.tables.len() as u32
    }

    pub fn cue_index(&self, number_or_id: &str) -> Option<usize> {
        self.cues.iter().position(|c| c.number == number_or_id || c.id == number_or_id)
    }

    /// Lo que la página del público necesita saber del show (sin ajustes internos).
    pub fn public_info(&self) -> Value {
        json!({
            "name": self.name,
            "venue": {
                "name": self.venue.name,
                "mode": self.venue.mode,
                "sections": self.venue.sections.iter().map(|s| json!({
                    "id": s.id, "name": s.name, "rows": s.rows, "firstSeat": s.first_seat, "cols": s.cols,
                    "rowLabels": (0..s.rows).map(Self::row_label).collect::<Vec<_>>()
                })).collect::<Vec<_>>(),
                "tables": self.venue.tables.iter().map(|t| json!({ "id": t.id, "name": t.name })).collect::<Vec<_>>(),
            },
            "zones": self.zones,
            "safety": self.safety,
            "cues": self.cues.iter().map(|c| json!({ "number": c.number, "effect": c.effect, "zones": c.zones })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn butacas_del_show_de_ejemplo() {
        let s = Show::default();
        assert_eq!(s.total_seats(), 14 * 40);
        let (sec, r, c) = s.find_seat("Centro", "F", "20").unwrap();
        assert_eq!((sec.as_str(), r, c), ("centro", 5, 7));
        let p = s.seat_place(&sec, r, c).unwrap();
        assert_eq!(p.zone, "platea");
        assert!(p.x > 0.31 && p.x < 0.69);
        assert!(s.find_seat("Centro", "F", "99").is_none());
        // fila por número también
        assert!(s.find_seat("", "6", "3").is_some());
    }

    #[test]
    fn etiquetas_de_fila() {
        assert_eq!(Show::row_label(0), "A");
        assert_eq!(Show::row_label(25), "Z");
        assert_eq!(Show::row_label(26), "AA");
    }

    #[test]
    fn show_ida_y_vuelta_json() {
        let s = Show::default();
        let t = serde_json::to_string(&s).unwrap();
        let s2: Show = serde_json::from_str(&t).unwrap();
        assert_eq!(s2.cues.len(), s.cues.len());
        // un archivo viejo con campos faltantes también abre
        let s3: Show = serde_json::from_str(r#"{"name":"x"}"#).unwrap();
        assert_eq!(s3.name, "x");
    }
}
