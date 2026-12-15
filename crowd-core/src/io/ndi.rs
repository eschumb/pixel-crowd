//! Entrada de video NDI (TouchDesigner, Resolume, OBS…): la imagen se reduce a una rejilla y cada
//! teléfono recibe el color de su lugar. Usa el NDI Runtime instalado en el equipo (se carga al
//! vuelo; si no está, el resto del programa funciona igual).

use crate::core::{Grid, InputStatus, Shared};
use libloading::Library;
use serde_json::{json, Value};
use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

pub const GRID_W: usize = 64;
pub const GRID_H: usize = 36;

#[repr(C)]
struct FindCreate {
    show_local_sources: bool,
    p_groups: *const c_char,
    p_extra_ips: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Source {
    p_ndi_name: *const c_char,
    p_url_address: *const c_char,
}

#[repr(C)]
struct RecvCreate {
    source_to_connect_to: Source,
    color_format: i32,
    bandwidth: i32,
    allow_video_fields: bool,
    p_ndi_recv_name: *const c_char,
}

#[repr(C)]
struct VideoFrame {
    xres: i32,
    yres: i32,
    fourcc: u32,
    frame_rate_n: i32,
    frame_rate_d: i32,
    picture_aspect_ratio: f32,
    frame_format_type: i32,
    timecode: i64,
    p_data: *mut u8,
    line_stride_in_bytes: i32,
    p_metadata: *const c_char,
    timestamp: i64,
}

const COLOR_BGRX_BGRA: i32 = 0;
const BANDWIDTH_LOWEST: i32 = 0;
const FRAME_VIDEO: i32 = 1;
const fn cc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

struct Ndi {
    _lib: Library,
    find_create: unsafe extern "C" fn(*const FindCreate) -> *mut c_void,
    find_wait: unsafe extern "C" fn(*mut c_void, u32) -> bool,
    find_sources: unsafe extern "C" fn(*mut c_void, *mut u32) -> *const Source,
    find_destroy: unsafe extern "C" fn(*mut c_void),
    recv_create: unsafe extern "C" fn(*const RecvCreate) -> *mut c_void,
    recv_capture: unsafe extern "C" fn(*mut c_void, *mut VideoFrame, *mut c_void, *mut c_void, u32) -> i32,
    recv_free_video: unsafe extern "C" fn(*mut c_void, *const VideoFrame),
    recv_destroy: unsafe extern "C" fn(*mut c_void),
}

fn candidates() -> Vec<String> {
    let mut v = vec![];
    #[cfg(windows)]
    {
        for var in ["NDI_RUNTIME_DIR_V6", "NDI_RUNTIME_DIR_V5", "NDI_RUNTIME_DIR_V4"] {
            if let Ok(d) = std::env::var(var) {
                v.push(format!("{d}\\Processing.NDI.Lib.x64.dll"));
            }
        }
        v.push("Processing.NDI.Lib.x64.dll".into());
    }
    #[cfg(target_os = "macos")]
    {
        for var in ["NDI_RUNTIME_DIR_V6", "NDI_RUNTIME_DIR_V5"] {
            if let Ok(d) = std::env::var(var) {
                v.push(format!("{d}/libndi.dylib"));
            }
        }
        v.push("/usr/local/lib/libndi.dylib".into());
        v.push("/Library/NDI SDK for Apple/lib/macOS/libndi.dylib".into());
        v.push("/Library/Application Support/NewTek/NDI/libndi.dylib".into());
        v.push("libndi.dylib".into());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        v.push("libndi.so.6".into());
        v.push("libndi.so.5".into());
        v.push("libndi.so".into());
    }
    v
}

impl Ndi {
    fn load() -> Result<Ndi, String> {
        let mut last = String::from("NDI Runtime no encontrado");
        for path in candidates() {
            // SAFETY: es la biblioteca oficial de NDI; solo se buscan sus funciones públicas
            match unsafe { Library::new(&path) } {
                Ok(lib) => unsafe {
                    let init: libloading::Symbol<unsafe extern "C" fn() -> bool> = lib.get(b"NDIlib_initialize\0").map_err(|e| e.to_string())?;
                    if !init() {
                        return Err("El CPU no es compatible con NDI".into());
                    }
                    macro_rules! sym {
                        ($n:literal) => {
                            *lib.get(concat!($n, "\0").as_bytes()).map_err(|e| e.to_string())?
                        };
                    }
                    return Ok(Ndi {
                        find_create: sym!("NDIlib_find_create_v2"),
                        find_wait: sym!("NDIlib_find_wait_for_sources"),
                        find_sources: sym!("NDIlib_find_get_current_sources"),
                        find_destroy: sym!("NDIlib_find_destroy"),
                        recv_create: sym!("NDIlib_recv_create_v3"),
                        recv_capture: sym!("NDIlib_recv_capture_v2"),
                        recv_free_video: sym!("NDIlib_recv_free_video_v2"),
                        recv_destroy: sym!("NDIlib_recv_destroy"),
                        _lib: lib,
                    });
                },
                Err(e) => last = format!("NDI Runtime no encontrado ({e}). Instala NDI Tools o el NDI Runtime."),
            }
        }
        Err(last)
    }

    fn list(&self, finder: *mut c_void) -> Vec<(String, Source)> {
        let mut n = 0u32;
        // SAFETY: el arreglo vive mientras exista el buscador
        let p = unsafe { (self.find_sources)(finder, &mut n) };
        if p.is_null() {
            return vec![];
        }
        (0..n as usize)
            .filter_map(|i| unsafe {
                let s = *p.add(i);
                (!s.p_ndi_name.is_null()).then(|| (CStr::from_ptr(s.p_ndi_name).to_string_lossy().to_string(), s))
            })
            .collect()
    }
}

pub fn sources() -> Vec<Value> {
    let Ok(ndi) = Ndi::load() else { return vec![] };
    let fc = FindCreate { show_local_sources: true, p_groups: null(), p_extra_ips: null() };
    unsafe {
        let f = (ndi.find_create)(&fc);
        if f.is_null() {
            return vec![];
        }
        (ndi.find_wait)(f, 1500);
        let v = ndi.list(f).into_iter().map(|(n, _)| Value::String(n)).collect();
        (ndi.find_destroy)(f);
        v
    }
}

/// Reduce un cuadro a la rejilla promediando bloques.
fn downsample(frame: &VideoFrame) -> Option<Grid> {
    let (w, h) = (frame.xres as usize, frame.yres as usize);
    if w == 0 || h == 0 || frame.p_data.is_null() {
        return None;
    }
    let stride = frame.line_stride_in_bytes as usize;
    // SAFETY: NDI garantiza stride * yres bytes en p_data hasta liberar el cuadro
    let data = unsafe { std::slice::from_raw_parts(frame.p_data, stride * h) };
    let fourcc = frame.fourcc;
    let (bgr, uyvy) = if fourcc == cc(b"BGRA") || fourcc == cc(b"BGRX") {
        (true, false)
    } else if fourcc == cc(b"RGBA") || fourcc == cc(b"RGBX") {
        (false, false)
    } else if fourcc == cc(b"UYVY") {
        (false, true)
    } else {
        return None;
    };
    let mut rgb = vec![0u8; GRID_W * GRID_H * 3];
    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let (x0, x1) = (gx * w / GRID_W, ((gx + 1) * w / GRID_W).max(gx * w / GRID_W + 1));
            let (y0, y1) = (gy * h / GRID_H, ((gy + 1) * h / GRID_H).max(gy * h / GRID_H + 1));
            // muestreo ralo dentro del bloque (rápido aunque el video sea 4K)
            let sx = ((x1 - x0) / 4).max(1);
            let sy = ((y1 - y0) / 4).max(1);
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            let mut y = y0;
            while y < y1.min(h) {
                let row = &data[y * stride..];
                let mut x = x0;
                while x < x1.min(w) {
                    let (pr, pg, pb) = if uyvy {
                        let pair = (x / 2) * 4;
                        let u = row[pair] as f32 - 128.0;
                        let v = row[pair + 2] as f32 - 128.0;
                        let yy = row[pair + 1 + (x % 2) * 2] as f32;
                        let c = |f: f32| f.clamp(0.0, 255.0) as u32;
                        (c(yy + 1.402 * v), c(yy - 0.344 * u - 0.714 * v), c(yy + 1.772 * u))
                    } else {
                        let p = &row[x * 4..x * 4 + 4];
                        if bgr { (p[2] as u32, p[1] as u32, p[0] as u32) } else { (p[0] as u32, p[1] as u32, p[2] as u32) }
                    };
                    r += pr;
                    g += pg;
                    b += pb;
                    n += 1;
                    x += sx;
                }
                y += sy;
            }
            let i = (gy * GRID_W + gx) * 3;
            let n = n.max(1);
            rgb[i] = (r / n) as u8;
            rgb[i + 1] = (g / n) as u8;
            rgb[i + 2] = (b / n) as u8;
        }
    }
    Some(Grid { w: GRID_W, h: GRID_H, rgb })
}

pub fn start(core: Shared) {
    std::thread::Builder::new().name("ndi".into()).spawn(move || run(core)).ok();
}

fn status(core: &Shared, f: impl FnOnce(&mut InputStatus)) {
    f(&mut core.io.lock().unwrap().ndi)
}

fn run(core: Shared) {
    let mut ndi: Option<Ndi> = None;
    loop {
        let cfg = core.show.lock().unwrap().io.ndi.clone();
        if !cfg.enabled || cfg.source.is_empty() {
            status(&core, |s| *s = InputStatus { error: if cfg.enabled { "Elige una fuente NDI".into() } else { String::new() }, ..Default::default() });
            *core.grid.lock().unwrap() = None;
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }
        if ndi.is_none() {
            match Ndi::load() {
                Ok(n) => ndi = Some(n),
                Err(e) => {
                    status(&core, |s| *s = InputStatus { error: e, ..Default::default() });
                    std::thread::sleep(Duration::from_secs(3));
                    continue;
                }
            }
        }
        let n = ndi.as_ref().unwrap();
        let fc = FindCreate { show_local_sources: true, p_groups: null(), p_extra_ips: null() };
        let finder = unsafe { (n.find_create)(&fc) };
        if finder.is_null() {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        status(&core, |s| {
            s.running = false;
            s.error = format!("Buscando «{}»…", cfg.source);
        });
        let mut found = None;
        for _ in 0..10 {
            unsafe { (n.find_wait)(finder, 500) };
            if let Some((_, src)) = n.list(finder).into_iter().find(|(name, _)| *name == cfg.source) {
                found = Some(src);
                break;
            }
        }
        let Some(src) = found else {
            unsafe { (n.find_destroy)(finder) };
            continue;
        };
        let name = CString::new("Pixel Crowd").unwrap();
        let rc = RecvCreate { source_to_connect_to: src, color_format: COLOR_BGRX_BGRA, bandwidth: BANDWIDTH_LOWEST, allow_video_fields: true, p_ndi_recv_name: name.as_ptr() };
        let recv = unsafe { (n.recv_create)(&rc) };
        unsafe { (n.find_destroy)(finder) };
        if recv.is_null() {
            status(&core, |s| s.error = "No se pudo conectar a la fuente".into());
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        status(&core, |s| {
            s.running = true;
            s.error.clear();
            s.detail = cfg.source.clone();
        });
        let mut last_preview = Instant::now();
        let mut last_frame = Instant::now();
        loop {
            let now = core.show.lock().unwrap().io.ndi.clone();
            if now.enabled != cfg.enabled || now.source != cfg.source {
                break;
            }
            let mut vf: VideoFrame = unsafe { std::mem::zeroed() };
            let t = unsafe { (n.recv_capture)(recv, &mut vf, null_mut(), null_mut(), 250) };
            if t == FRAME_VIDEO {
                let grid = downsample(&vf);
                unsafe { (n.recv_free_video)(recv, &vf) };
                if let Some(g) = grid {
                    last_frame = Instant::now();
                    let ms = core.now();
                    status(&core, |s| {
                        s.packets += 1;
                        s.last_ms = ms;
                    });
                    if last_preview.elapsed() > Duration::from_millis(120) {
                        last_preview = Instant::now();
                        core.to_ops(json!({ "t": "video", "w": g.w, "h": g.h, "data": crate::util::base64(&g.rgb) }));
                    }
                    *core.grid.lock().unwrap() = Some(g);
                }
            } else if last_frame.elapsed() > Duration::from_secs(5) {
                status(&core, |s| s.error = "La fuente no manda video".into());
            }
        }
        unsafe { (n.recv_destroy)(recv) };
        *core.grid.lock().unwrap() = None;
        status(&core, |s| s.running = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduce_bgra() {
        let (w, h) = (128usize, 72usize);
        let mut data = vec![0u8; w * h * 4];
        // mitad izquierda roja, derecha azul (BGRA)
        for y in 0..h {
            for x in 0..w {
                let p = &mut data[(y * w + x) * 4..(y * w + x) * 4 + 4];
                if x < w / 2 {
                    p.copy_from_slice(&[0, 0, 255, 255]);
                } else {
                    p.copy_from_slice(&[255, 0, 0, 255]);
                }
            }
        }
        let vf = VideoFrame {
            xres: w as i32,
            yres: h as i32,
            fourcc: cc(b"BGRA"),
            frame_rate_n: 30,
            frame_rate_d: 1,
            picture_aspect_ratio: 0.0,
            frame_format_type: 1,
            timecode: 0,
            p_data: data.as_mut_ptr(),
            line_stride_in_bytes: (w * 4) as i32,
            p_metadata: null(),
            timestamp: 0,
        };
        let g = downsample(&vf).unwrap();
        assert_eq!(g.sample(0.1, 0.5), [255, 0, 0]);
        assert_eq!(g.sample(0.9, 0.5), [0, 0, 255]);
    }
}
