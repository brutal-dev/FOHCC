//! Hook de fechamento da janela principal (Win32, FFI direta).
//!
//! O design S5 pede "minimizar na bandeja ao fechar": quando ligado, o
//! `WM_CLOSE` da janela principal é interceptado por um subclass de
//! `WndProc` e a janela é apenas escondida (`ShowWindow(SW_HIDE)`) — o app
//! continua vivo na bandeja. Tray "Abrir" restaura (`SW_RESTORE` +
//! foreground). "Sair" do tray marca saída forçada antes de fechar, para o
//! hook deixar passar. Fora do Windows, as funções são no-op.

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;

    const WM_CLOSE: u32 = 0x0010;
    const GWLP_WNDPROC: i32 = -4;
    const SW_HIDE: i32 = 0;
    const SW_RESTORE: i32 = 9;

    type WndProc =
        Option<unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize>;

    #[link(name = "User32")]
    unsafe extern "system" {
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
        fn SetWindowLongPtrW(hwnd: *mut c_void, index: i32, value: isize) -> isize;
        fn CallWindowProcW(
            proc: WndProc,
            hwnd: *mut c_void,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
        fn EnumWindows(
            cb: Option<unsafe extern "system" fn(*mut c_void, isize) -> i32>,
            param: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn GetWindowTextW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
    }
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }

    /// Substring ASCII do título da janela principal (robusta a
    /// normalização do dash pelo sistema; `with_title` usa em-dash).
    const TITLE_HINT: &str = "Fantech Octane HG23 Control Center";

    static MINIMIZE: AtomicBool = AtomicBool::new(false);
    static FORCE_EXIT: AtomicBool = AtomicBool::new(false);
    static OLD_PROC: OnceLock<WndProc> = OnceLock::new();
    static HOOKED: AtomicBool = AtomicBool::new(false);

    static PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    /// Janela principal do processo: enumera top-levels e casa pelo título.
    unsafe fn find_main() -> *mut c_void {
        unsafe extern "system" fn enum_cb(hwnd: *mut c_void, lparam: isize) -> i32 {
            let out = lparam as *mut *mut c_void;
            unsafe {
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != PID.load(Ordering::Relaxed) {
                    return 1;
                }
                let mut buf = [0u16; 160];
                let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), 159);
                let title = String::from_utf16_lossy(&buf[..n as usize]);
                if title.contains(TITLE_HINT) {
                    *out = hwnd;
                    return 0;
                }
            }
            1
        }
        let mut found: *mut c_void = std::ptr::null_mut();
        unsafe {
            EnumWindows(Some(enum_cb), &mut found as *mut _ as isize);
        }
        found
    }

    unsafe extern "system" fn subclass(
        hwnd: *mut c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if msg == WM_CLOSE
            && !FORCE_EXIT.load(Ordering::Relaxed)
            && MINIMIZE.load(Ordering::Relaxed)
        {
            // Esconde em vez de destruir: o app segue vivo na bandeja.
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
            return 0;
        }
        unsafe {
            CallWindowProcW(
                *OLD_PROC.get().unwrap_or(&None),
                hwnd,
                msg,
                wparam,
                lparam,
            )
        }
    }

    /// Liga/desliga o comportamento "esconder ao fechar".
    pub fn set_minimize(on: bool) {
        MINIMIZE.store(on, Ordering::Relaxed);
    }

    /// Marca saída forçada (tray "Sair"): o hook deixa o WM_CLOSE passar.
    pub fn force_exit() {
        FORCE_EXIT.store(true, Ordering::Relaxed);
    }

    /// Mostra a janela principal (tray "Abrir"): restaura e dá foreground.
    /// Funciona também com a janela escondida (diferente de buscar apenas
    /// janelas visíveis).
    pub fn show_main_window() {
        unsafe {
            let hwnd = find_main();
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
    }

    /// Thread que espera a janela existir e instala o subclass de `WM_CLOSE`
    /// (a janela pertence ao loop do eframe; busca por título por até ~30 s).
    pub fn spawn_hook() {
        if HOOKED.swap(true, Ordering::Relaxed) {
            return;
        }
        PID.store(
            unsafe { GetCurrentProcessId() },
            Ordering::Relaxed,
        );
        let _ = std::thread::Builder::new()
            .name("hg23-close-hook".to_string())
            .spawn(|| {
                for _ in 0..150 {
                    let found = unsafe {
                        let hwnd = find_main();
                        if hwnd.is_null() {
                            false
                        } else {
                            let old = SetWindowLongPtrW(
                                hwnd,
                                GWLP_WNDPROC,
                                subclass as *const () as isize,
                            );
                            if old != 0 {
                                OLD_PROC
                                    .set(std::mem::transmute::<isize, WndProc>(old))
                                    .ok();
                            }
                            true
                        }
                    };
                    if found {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
                eprintln!("[close-hook] janela principal não encontrada");
            });
    }
}

#[cfg(windows)]
pub fn set_minimize(on: bool) {
    win::set_minimize(on);
}
#[cfg(windows)]
pub fn force_exit() {
    win::force_exit();
}
#[cfg(windows)]
pub fn show_main_window() {
    win::show_main_window();
}
#[cfg(windows)]
pub fn spawn_hook() {
    win::spawn_hook();
}

#[cfg(not(windows))]
pub fn set_minimize(_on: bool) {}
#[cfg(not(windows))]
pub fn force_exit() {}
#[cfg(not(windows))]
pub fn show_main_window() {}
#[cfg(not(windows))]
pub fn spawn_hook() {}