//! "Iniciar com o sistema": entrada `Run` de HKCU (REG_SZ), FFI advapi32.
//!
//! O design S5 pede o switch "Start with system". A implementação usa a
//! convenção do Windows (chave `HKCU\Software\Microsoft\Windows\CurrentVersion
//! \Run`, valor `FOHCC` = caminho do exe entre aspas). Fora do Windows,
//! no-op.

#[cfg(windows)]
mod win {
    use std::iter;

    // 0x80000001 como inteiro com sinal de 32 bits = -2147483647.
    // (Bug: era -2147483648 = 0x80000000, handle inválido — RegOpenKeyExW
    // falhava e a entrada Run nunca era gravada.)
    const HKEY_CURRENT_USER: isize = -2147483647isize; // 0x80000001
    const KEY_ALL_ACCESS: u32 = 0x000F003F;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: i32 = 0;

    const PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const VALUE: &str = "FOHCC";

    #[link(name = "Advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: isize,
            sub: *const u16,
            opt: u32,
            access: u32,
            out: *mut isize,
        ) -> i32;
        fn RegCloseKey(key: isize) -> i32;
        fn RegSetValueExW(
            key: isize,
            name: *const u16,
            res: u32,
            kind: u32,
            data: *const u8,
            size: u32,
        ) -> i32;
        fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
        fn RegQueryValueExW(
            key: isize,
            name: *const u16,
            res: *mut u32,
            kind: *mut u32,
            data: *mut u8,
            size: *mut u32,
        ) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(iter::once(0)).collect()
    }

    fn open() -> Option<isize> {
        unsafe {
            let p = wide(PATH);
            let mut key: isize = 0;
            let rc = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                p.as_ptr(),
                0,
                KEY_ALL_ACCESS,
                &mut key,
            );
            if rc == ERROR_SUCCESS {
                Some(key)
            } else {
                None
            }
        }
    }

    /// A entrada `Run` existe (app inicia com o sistema)?
    pub fn enabled() -> bool {
        let Some(key) = open() else { return false };
        let mut buf: Vec<u16> = vec![0; 520];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            let v = wide(VALUE);
            RegQueryValueExW(
                key,
                v.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut u8,
                &mut size,
            )
        };
        unsafe {
            RegCloseKey(key);
        }
        rc == ERROR_SUCCESS
    }

    /// Liga (grava o exe na chave Run) ou desliga (remove o valor).
    pub fn set(on: bool) {
        let Some(key) = open() else { return };
        let rc = if on {
            match std::env::current_exe() {
                Ok(exe) => {
                    let quoted = format!("\"{}\"", exe.to_string_lossy());
                    // REG_SZ exige terminador NUL-16; sem ele o Explorer lê
                    // o valor corrompido ao iniciar a sessão.
                    let bytes: Vec<u16> =
                        quoted.encode_utf16().chain(iter::once(0)).collect();
                    unsafe {
                        let v = wide(VALUE);
                        RegSetValueExW(
                            key,
                            v.as_ptr(),
                            0,
                            REG_SZ,
                            bytes.as_ptr() as *const u8,
                            (bytes.len() * 2) as u32,
                        )
                    }
                }
                Err(_) => 1,
            }
        } else {
            unsafe {
                let v = wide(VALUE);
                RegDeleteValueW(key, v.as_ptr())
            }
        };
        unsafe {
            RegCloseKey(key);
        }
        if rc != ERROR_SUCCESS {
            eprintln!("[autorun] registry write failed (rc={rc})");
        }
    }
}

#[cfg(windows)]
pub fn enabled() -> bool {
    win::enabled()
}
#[cfg(windows)]
pub fn set(on: bool) {
    win::set(on);
}

#[cfg(not(windows))]
pub fn enabled() -> bool {
    false
}
#[cfg(not(windows))]
pub fn set(_on: bool) {}