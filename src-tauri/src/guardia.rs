//! Detección de depuradores. Mismo archivo en Control Light y Control Cues.
//!
//! Un depurador conectado a la app es la forma de buscar dónde se revisa la licencia para
//! parchearla. En una compilación de release, si hay uno, la prueba y la licencia se tratan como
//! manipuladas mientras dure (no se guarda nada: al cerrar el depurador todo vuelve a la normalidad).
//! En las compilaciones de desarrollo no se revisa, para poder depurar la app.

/// Hay un depurador conectado a este proceso.
pub fn depurador() -> bool {
    if cfg!(debug_assertions) {
        return false;
    }
    hay_depurador()
}

#[cfg(windows)]
fn hay_depurador() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn IsDebuggerPresent() -> i32;
        fn GetCurrentProcess() -> isize;
        fn CheckRemoteDebuggerPresent(proceso: isize, presente: *mut i32) -> i32;
    }
    // SAFETY: llamadas de Windows sin efectos, con un puntero a una variable local válida.
    unsafe {
        if IsDebuggerPresent() != 0 {
            return true;
        }
        let mut remoto: i32 = 0;
        CheckRemoteDebuggerPresent(GetCurrentProcess(), &mut remoto) != 0 && remoto != 0
    }
}

#[cfg(target_os = "macos")]
fn hay_depurador() -> bool {
    extern "C" {
        fn sysctl(
            nombre: *mut i32,
            largo: u32,
            viejo: *mut u8,
            viejo_largo: *mut usize,
            nuevo: *mut u8,
            nuevo_largo: usize,
        ) -> i32;
        fn getpid() -> i32;
    }
    // CTL_KERN, KERN_PROC, KERN_PROC_PID, pid → struct kinfo_proc; P_TRACED en kp_proc.p_flag
    const CTL_KERN: i32 = 1;
    const KERN_PROC: i32 = 14;
    const KERN_PROC_PID: i32 = 1;
    const P_TRACED: i32 = 0x0000_0800;
    const OFFSET_P_FLAG: usize = 32;
    let mut info = [0u8; 1024];
    let mut largo = info.len();
    // SAFETY: sysctl escribe como mucho `largo` bytes en `info`, que es un búfer local.
    unsafe {
        let mut nombre = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()];
        if sysctl(nombre.as_mut_ptr(), 4, info.as_mut_ptr(), &mut largo, std::ptr::null_mut(), 0) != 0
            || largo < OFFSET_P_FLAG + 4
        {
            return false;
        }
    }
    let bandera = i32::from_ne_bytes(info[OFFSET_P_FLAG..OFFSET_P_FLAG + 4].try_into().unwrap_or([0; 4]));
    bandera & P_TRACED != 0
}

/// Linux y Android: `TracerPid` en /proc/self/status.
#[cfg(not(any(windows, target_os = "macos")))]
fn hay_depurador() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("TracerPid:"))
                .and_then(|l| l.split_whitespace().nth(1).map(|v| v != "0"))
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    #[test]
    fn en_desarrollo_no_molesta() {
        // las pruebas corren en modo desarrollo: nunca dice que hay depurador
        assert!(!super::depurador());
    }
}
