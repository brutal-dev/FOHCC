//! Hotkeys globais `Ctrl+Alt+1..5` (troca de página) com o app em segundo
//! plano.
//!
//! Windows: thread dedicada com janela message-only (`HWND_MESSAGE`) que
//! registra as hotkeys via `RegisterHotKey` e bombeia `GetMessage`; cada
//! `WM_HOTKEY` vira um índice de página enviado por `mpsc` (o app consome no
//! frame da UI). Fora do Windows, [`spawn`] devolve `None`.

use std::sync::mpsc;

/// Inicia a thread de hotkeys; devolve o receptor de índices de página (0..4).
pub fn spawn() -> Option<mpsc::Receiver<usize>> {
    #[cfg(windows)]
    {
        Some(spawn_windows())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn spawn_windows() -> mpsc::Receiver<usize> {
    use std::ffi::c_void;

    const WM_HOTKEY: u32 = 0x0312;
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_NOREPEAT: u32 = 0x4000;
    /// Pai para janelas message-only.
    const HWND_MESSAGE: *mut c_void = (-3i32) as *mut c_void;
    /// VK "1" do teclado principal (2..5 seguem em sequência).
    const VK_1: u32 = 0x31;

    #[allow(non_snake_case)]
    #[repr(C)]
    struct WndClassW {
        style: u32,
        lpfnWndProc: Option<unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize>,
        cbClsExtra: i32,
        cbWndExtra: i32,
        hInstance: *mut c_void,
        hIcon: *mut c_void,
        hCursor: *mut c_void,
        hbrBackground: *mut c_void,
        lpszMenuName: *const u16,
        lpszClassName: *const u16,
    }

    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        _pad: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        _pad2: u32,
        pt: [i32; 2],
    }

    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    #[link(name = "User32")]
    unsafe extern "system" {
        fn RegisterClassW(cls: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: *mut c_void,
            menu: *mut c_void,
            instance: *mut c_void,
            param: *mut c_void,
        ) -> *mut c_void;
        fn RegisterHotKey(hwnd: *mut c_void, id: i32, mods: u32, vk: u32) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize;
    }

    unsafe extern "system" fn wndproc(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize {
        // SAFETY: repasse direto ao proc padrão da janela message-only.
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("hg23-hotkeys".into())
        .spawn(move || {
            // SAFETY: o nome da classe vive por toda a thread; a janela é
            // message-only (sem superfície visual); o loop termina quando o
            // processo encerra.
            unsafe {
                let class_name: Vec<u16> = "hg23-hotkeys".encode_utf16().chain([0]).collect();
                let instance = GetModuleHandleW(std::ptr::null());
                let cls = WndClassW {
                    style: 0,
                    lpfnWndProc: Some(wndproc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: instance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                if RegisterClassW(&cls) == 0 {
                    return;
                }
                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    std::ptr::null_mut(),
                    instance,
                    std::ptr::null_mut(),
                );
                if hwnd.is_null() {
                    return;
                }
                let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
                for (id, vk) in (1i32..=5).zip(VK_1..=VK_1 + 4) {
                    RegisterHotKey(hwnd, id, mods, vk);
                }
                let mut msg = Msg {
                    hwnd: std::ptr::null_mut(),
                    message: 0,
                    _pad: 0,
                    wparam: 0,
                    lparam: 0,
                    time: 0,
                    _pad2: 0,
                    pt: [0; 2],
                };
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_HOTKEY {
                        let id = msg.wparam as usize;
                        eprintln!("[hotkeys] WM_HOTKEY id={id}");
                        if (1..=5).contains(&id) && tx.send(id - 1).is_err() {
                            break;
                        }
                    }
                }
            }
        });
    // Se a thread não subir, o app segue sem hotkeys globais.
    let _ = spawned;
    rx
}