fn main() {
    cerrojo();
    tauri_build::build()
}

// ---------------------------------------------------------------------------
// Cerrojo (`src/cerrojo.rs`): en cada compilación sale una semilla nueva. Con ella se ocultan las
// claves públicas dentro del binario y cambian las constantes de las revisiones de licencia, así un
// parche hecho para una versión no sirve en la siguiente. `CONTROL_SEMILLA=<número>` la fija (para
// repetir una compilación idéntica).
// ---------------------------------------------------------------------------

fn semilla() -> u64 {
    println!("cargo:rerun-if-env-changed=CONTROL_SEMILLA");
    if let Some(s) = std::env::var("CONTROL_SEMILLA").ok().and_then(|s| s.trim().parse().ok()) {
        return s;
    }
    use std::hash::{BuildHasher, Hasher};
    // RandomState toma sus claves del generador aleatorio del sistema
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    let t =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    h.write_u128(t);
    h.write_u32(std::process::id());
    h.finish()
}

fn sm(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

struct Cerrojo {
    s: u64,
    k: [u64; 3],
}

impl Cerrojo {
    // la misma mezcla que `cerrojo.rs`
    fn mezcla(&self, x: u64) -> u64 {
        let mut z = x.wrapping_mul(self.k[0]);
        z ^= z >> 29;
        z = z.wrapping_mul(self.k[1]);
        z ^= z >> 32;
        z.wrapping_add(self.k[2])
    }
    fn huella(&self, k: &[u8; 32], sal: u64) -> u64 {
        k.iter().fold(sal ^ self.k[2], |a, &b| self.mezcla(a ^ u64::from(b)))
    }
    fn clave(&self, archivo: &str, sal: u64) -> String {
        let ruta =
            std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("keys").join(archivo);
        println!("cargo:rerun-if-changed={}", ruta.display());
        let hex = std::fs::read_to_string(&ruta).unwrap_or_default();
        let hex = hex.trim();
        let bytes: Option<Vec<u8>> =
            (0..hex.len() / 2).map(|i| u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()).collect();
        let Some(Ok(k)) = bytes.filter(|_| hex.len() == 64).map(<[u8; 32]>::try_from) else {
            return "None".into();
        };
        let mut m = [0u8; 32];
        for (i, b) in k.iter().enumerate() {
            m[i] = b ^ (self.mezcla(self.s ^ sal ^ i as u64) as u8);
        }
        format!("Some(({m:?}, {}))", self.huella(&k, sal))
    }
}

fn cerrojo() {
    let s = semilla();
    let impar = |x: u64| x | 1;
    let c = Cerrojo { s, k: [impar(sm(s ^ 1)), impar(sm(s ^ 2)), sm(s ^ 3)] };
    let sales = [sm(s ^ 4), sm(s ^ 5), sm(s ^ 6)];
    let texto = format!(
        "// generado por build.rs: cambia en cada compilación\n\
         const SEMILLA: u64 = {s};\n\
         const K: [u64; 3] = {:?};\n\
         const SALES: [u64; 3] = {sales:?};\n\
         const LICENCIAS: Option<([u8; 32], u64)> = {};\n\
         const LICENCIAS3: Option<([u8; 32], u64)> = {};\n\
         const SERVIDOR: Option<([u8; 32], u64)> = {};\n",
        c.k,
        c.clave("licencias.pub", sales[0]),
        c.clave("licencias3.pub", sales[1]),
        c.clave("servidor.pub", sales[2]),
    );
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("cerrojo.rs");
    std::fs::write(out, texto).unwrap();
}
