//! Entradas de control: Art-Net, sACN, OSC, MIDI, LTC y NDI. Cada una corre en su hilo y se
//! reinicia sola cuando cambian sus ajustes en el show.

pub mod dmx;
pub mod ltc;
pub mod midi;
pub mod ndi;
pub mod osc;

use crate::core::Shared;
use serde_json::Value;

/// Los ajustes que le importan a una entrada, para saber si hay que reiniciarla.
pub fn settings(core: &Shared, f: impl Fn(&crate::model::IoSettings) -> Value) -> Value {
    f(&core.show.lock().unwrap().io)
}

pub fn start(core: &Shared) {
    dmx::start_artnet(core.clone());
    dmx::start_sacn(core.clone());
    osc::start(core.clone());
    midi::start(core.clone());
    ltc::start(core.clone());
    ndi::start(core.clone());
}
