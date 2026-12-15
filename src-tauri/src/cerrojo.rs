//! Cerrojo de la licencia. Mismo archivo en Control Light y Control Cues.
//!
//! - Las claves públicas (licencias, licencias v3, servidor) no van tal cual en el binario: van
//!   enmascaradas con una semilla que `build.rs` saca nueva en cada compilación, y con una huella
//!   aparte. Cambiar la clave por otra (para firmar licencias falsas) obliga a entender la máscara
//!   de esa versión y a cambiar también la huella.
//! - «Con licencia» solo vale si en este proceso se comprobó de verdad una firma: la comprobación
//!   deja un sello que depende de la semilla. Si alguien parchea la revisión para que diga «con
//!   licencia» sin firma, el núcleo sigue en modo demostración.
//! - Como las constantes cambian en cada versión, un parche hecho para una no sirve en la siguiente.

use std::sync::atomic::{AtomicU64, Ordering};

include!(concat!(env!("OUT_DIR"), "/cerrojo.rs"));

#[inline(always)]
fn mezcla(x: u64) -> u64 {
    let mut z = x.wrapping_mul(K[0]);
    z ^= z >> 29;
    z = z.wrapping_mul(K[1]);
    z ^= z >> 32;
    z.wrapping_add(K[2])
}

fn abrir(c: Option<([u8; 32], u64)>, sal: u64) -> Option<[u8; 32]> {
    let (m, huella) = c?;
    let mut k = [0u8; 32];
    for (i, b) in m.iter().enumerate() {
        k[i] = b ^ (mezcla(SEMILLA ^ sal ^ i as u64) as u8);
    }
    let h = k.iter().fold(sal ^ K[2], |a, &b| mezcla(a ^ u64::from(b)));
    (h == huella).then_some(k)
}

/// Clave pública de las licencias v2 (`keys/licencias.pub`).
pub fn licencias() -> Option<[u8; 32]> {
    abrir(LICENCIAS, SALES[0])
}

/// Clave pública de las licencias v3 (`keys/licencias3.pub`); `None` mientras esté vacía.
pub fn licencias3() -> Option<[u8; 32]> {
    abrir(LICENCIAS3, SALES[1])
}

/// Clave pública del servidor de activación (`keys/servidor.pub`); `None` mientras esté vacía.
pub fn servidor() -> Option<[u8; 32]> {
    abrir(SERVIDOR, SALES[2])
}

static PENDIENTE: AtomicU64 = AtomicU64::new(0);
static SELLO: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
fn valor() -> u64 {
    mezcla(SEMILLA ^ K[1]) | 1
}

/// Se llama justo después de comprobar una firma de licencia con la clave pública.
pub fn firma_comprobada() {
    PENDIENTE.store(valor(), Ordering::SeqCst);
}

/// Se llama con el resultado final de la licencia guardada (o recién activada).
pub fn publicar(con_licencia: bool) {
    let p = PENDIENTE.swap(0, Ordering::SeqCst);
    SELLO.store(if con_licencia { p } else { 0 }, Ordering::SeqCst);
}

/// En este proceso se comprobó de verdad la firma de la licencia que está puesta.
#[cfg(not(feature = "sin-prueba"))]
#[inline(always)]
pub fn licencia_real() -> bool {
    SELLO.load(Ordering::Relaxed) == valor()
}

/// Edición completa (`sin-prueba`): no hay licencia que comprobar.
#[cfg(feature = "sin-prueba")]
#[inline(always)]
pub fn licencia_real() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_clave_de_licencias_sale_igual_que_el_archivo() {
        let hex = include_str!("../keys/licencias.pub").trim();
        let k = licencias().expect("la clave v2 tiene que abrir");
        assert_eq!(crate::trial::to_hex(&k), hex.to_lowercase());
        // una clave cambiada en el binario no pasa la huella
        let (mut m, h) = LICENCIAS.unwrap();
        m[0] ^= 1;
        assert_eq!(abrir(Some((m, h)), SALES[0]), None);
    }

    #[test]
    fn sin_firma_comprobada_no_hay_sello() {
        firma_comprobada();
        publicar(true);
        assert!(licencia_real());
        firma_comprobada();
        publicar(false);
        assert!(!licencia_real() || cfg!(feature = "sin-prueba"));
    }
}
