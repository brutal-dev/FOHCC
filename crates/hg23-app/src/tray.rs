//! Ícone de bandeja (system tray) do Windows.
//!
//! Thread dedicada com janela message-only (`HWND_MESSAGE`), `Shell_NotifyIconW`
//! para o ícone e menu via `TrackPopupMenuEx` (`TPM_RETURNCMD`: o próprio
//! retorno da API traz o id do item escolhido). O ícone é construído a partir
//! da marca própria (`assets/logo.rgba`, 64x64 RGBA) com `CreateIconIndirect`
//! (DIB 32bpp top-down + AND mask derivada do alfa). Cada ação vira um
//! [`TrayEvent`] enviado por `mpsc` (o app consome no frame da UI). Fora do
//! Windows, [`spawn`] devolve `None`.

use std::sync::mpsc;

use crate::i18n::Lang;

/// Eventos do ícone de bandeja (consumidos em `ui()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// Double-click no ícone: mostrar/triggerar a janela principal.
    Open,
    /// Menu "Salvar perfil".
    Save,
    /// Menu "Sair": remove o ícone e encerra o app.
    Exit,
}

/// Traz a janela principal para frente (thread da UI; a janela pertence a ela).
pub fn focus_main_window() {
    #[cfg(windows)]
    unsafe {
        win::focus_main_window()
    }
}

/// Inicia a thread da bandeja; devolve o receptor de eventos.
pub fn spawn(lang: Lang) -> Option<mpsc::Receiver<TrayEvent>> {
    #[cfg(windows)]
    {
        Some(win::spawn_windows(lang))
    }
    #[cfg(not(windows))]
    {
        let _ = lang;
        None
    }
}

#[cfg(windows)]
mod win {
    use super::TrayEvent;
    use crate::i18n::{tr, Lang};
    use std::ffi::c_void;
    use std::iter;
    use std::sync::mpsc;
    use std::sync::OnceLock;

    const WM_RBUTTONUP: usize = 0x0205;
    const WM_LBUTTONDBLCLK: usize = 0x0203;
    const WM_CLOSE: u32 = 0x0010;
    /// Mensagem de callback do ícone (WM_USER + 1).
    const TRAY_MSG: u32 = 0x0401;
    const NIM_ADD: u32 = 0;
    const NIM_DELETE: u32 = 2;
    const NIF_MESSAGE: u32 = 0x1;
    const NIF_ICON: u32 = 0x2;
    const NIF_TIP: u32 = 0x4;
    const TPM_RETURNCMD: u32 = 0x0100;
    const SW_RESTORE: i32 = 9;
    /// Pai para janelas message-only.
    const HWND_MESSAGE: *mut c_void = (-3i32) as *mut c_void;

    const ID_OPEN: i32 = 1001;
    const ID_SAVE: i32 = 1002;
    const ID_EXIT: i32 = 1003;

    /// Marca própria embutida (64x64 RGBA, top-down).
    const LOGO_RGBA: &[u8] = include_bytes!("../../../assets/logo.rgba");

    #[allow(non_snake_case)]
    #[repr(C)]
    struct NOTIFYICONDATAW {
        cb_size: u32,
        _pad0: u32,
        h_wnd: *mut c_void,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        _pad1: u32,
        h_icon: *mut c_void,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_version_or_timeout: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: [u8; 16],
        h_balloon_icon: *mut c_void,
    }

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

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_xppm: i32,
        bi_yppm: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[repr(C)]
    struct IconInfo {
        f_icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        hbm_mask: *mut c_void,
        hbm_color: *mut c_void,
    }

    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetCurrentProcessId() -> u32;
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
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn CreatePopupMenu() -> *mut c_void;
        fn AppendMenuW(menu: *mut c_void, flags: u32, id: usize, text: *const u16) -> i32;
        fn DestroyMenu(menu: *mut c_void) -> i32;
        fn TrackPopupMenuEx(
            menu: *mut c_void,
            flags: u32,
            x: i32,
            y: i32,
            hwnd: *mut c_void,
            lparam: *mut c_void,
        ) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
        fn GetCursorPos(pt: *mut Point) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn EnumWindows(
            cb: Option<unsafe extern "system" fn(*mut c_void, isize) -> i32>,
            param: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
    }
    #[link(name = "Shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> i32;
    }
    #[link(name = "Gdi32")]
    unsafe extern "system" {
        fn CreateBitmap(
            width: i32,
            height: i32,
            planes: u32,
            count: u32,
            bits: *const c_void,
        ) -> *mut c_void;
        fn CreateIconIndirect(info: *const IconInfo) -> *mut c_void;
        fn DeleteObject(obj: *mut c_void) -> i32;
        fn DestroyIcon(icon: *mut c_void) -> i32;
    }

    /// Ponteiro/struct com interior de ponteiros em `static`: o uso real é
    /// restrito à thread da bandeja (wndproc + loop da thread), portanto os
    /// impls `Send`/`Sync` são seguros sob esse uso único.
    struct SyncPtr(*mut c_void);
    unsafe impl Send for SyncPtr {}
    unsafe impl Sync for SyncPtr {}

    struct SyncNid(NOTIFYICONDATAW);
    unsafe impl Send for SyncNid {}
    unsafe impl Sync for SyncNid {}

    static TX: OnceLock<mpsc::Sender<TrayEvent>> = OnceLock::new();
    static MENU: OnceLock<SyncPtr> = OnceLock::new();
    static NID: OnceLock<SyncNid> = OnceLock::new();
    static PID: OnceLock<u32> = OnceLock::new();

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(iter::once(0)).collect()
    }

    /// Ícone HICON a partir do logo RGBA (DIB 32bpp top-down + AND mask
    /// bottom-up derivada do alfa; `CreateIconIndirect` junta as duas).
    unsafe fn build_icon() -> *mut c_void {
        unsafe {
            let size = 64usize;
            let rgba = LOGO_RGBA;
            let mut color = vec![0u8; 40 + size * size * 4];
            let hdr = BitmapInfoHeader {
                bi_size: 40,
                bi_width: size as i32,
                bi_height: -(size as i32), // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: (size * size * 4) as u32,
                bi_xppm: 0,
                bi_yppm: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            };
            std::ptr::copy_nonoverlapping(
                &hdr as *const BitmapInfoHeader as *const u8,
                color.as_mut_ptr(),
                40,
            );
            for y in 0..size {
                for x in 0..size {
                    let src = (y * size + x) * 4;
                    let dst = 40 + (y * size + x) * 4;
                    color[dst] = rgba[src + 2]; // B
                    color[dst + 1] = rgba[src + 1]; // G
                    color[dst + 2] = rgba[src]; // R
                    color[dst + 3] = 0;
                }
            }
            let row_bytes = size / 8;
            let mut mask = vec![0u8; 40 + row_bytes * size];
            let mhdr = BitmapInfoHeader {
                bi_size: 40,
                bi_width: size as i32,
                bi_height: size as i32, // bottom-up
                bi_planes: 1,
                bi_bit_count: 1,
                bi_compression: 0,
                bi_size_image: (row_bytes * size) as u32,
                bi_xppm: 0,
                bi_yppm: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            };
            std::ptr::copy_nonoverlapping(
                &mhdr as *const BitmapInfoHeader as *const u8,
                mask.as_mut_ptr(),
                40,
            );
            for y in 0..size {
                let src_y = size - 1 - y; // DIB bottom-up
                for x in 0..size {
                    let a = rgba[(src_y * size + x) * 4 + 3];
                    if a < 128 {
                        mask[40 + y * row_bytes + x / 8] |= 0x80 >> (x % 8);
                    }
                }
            }
            let hbm_color =
                CreateBitmap(size as i32, size as i32, 1, 32, color.as_ptr() as *const c_void);
            let hbm_mask =
                CreateBitmap(size as i32, size as i32, 1, 1, mask.as_ptr() as *const c_void);
            let info = IconInfo {
                f_icon: 1,
                x_hotspot: 0,
                y_hotspot: 0,
                hbm_mask,
                hbm_color,
            };
            let icon = CreateIconIndirect(&info);
            DeleteObject(hbm_color);
            DeleteObject(hbm_mask);
            icon
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: *mut c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if msg == TRAY_MSG {
            match lparam as usize {
                WM_RBUTTONUP => {
                    unsafe { show_menu(hwnd) };
                }
                WM_LBUTTONDBLCLK => {
                    if let Some(tx) = TX.get() {
                        let _ = tx.send(TrayEvent::Open);
                    }
                }
                _ => {}
            }
            return 0;
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// Menu de contexto no cursor; `TPM_RETURNCMD` devolve o id escolhido.
    unsafe fn show_menu(hwnd: *mut c_void) {
        unsafe {
            let mut pt = Point { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            let Some(menu) = MENU.get() else { return };
            // Janela em primeiro plano antes de abrir o menu (fecha com clique fora).
            SetForegroundWindow(hwnd);
            let id = TrackPopupMenuEx(menu.0, TPM_RETURNCMD, pt.x, pt.y, hwnd, std::ptr::null_mut());
            match id {
                ID_OPEN => {
                    if let Some(tx) = TX.get() {
                        let _ = tx.send(TrayEvent::Open);
                    }
                }
                ID_SAVE => {
                    if let Some(tx) = TX.get() {
                        let _ = tx.send(TrayEvent::Save);
                    }
                }
                ID_EXIT => {
                    if let Some(tx) = TX.get() {
                        let _ = tx.send(TrayEvent::Exit);
                    }
                    if let Some(nid) = NID.get() {
                        Shell_NotifyIconW(NIM_DELETE, &nid.0);
                    }
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                _ => {}
            }
        }
    }

    /// Para a janela principal do processo (visível) e dá foreground.
    pub unsafe fn focus_main_window() {
        unsafe extern "system" fn enum_cb(hwnd: *mut c_void, _param: isize) -> i32 {
            unsafe {
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid == PID.get().copied().unwrap_or(0) && IsWindowVisible(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                    return 0;
                }
                1
            }
        }
        unsafe {
            EnumWindows(Some(enum_cb), 0);
        }
    }

    pub fn spawn_windows(lang: Lang) -> mpsc::Receiver<TrayEvent> {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("hg23-tray".to_string())
            .spawn(move || {
                unsafe { thread_main(tx, lang) };
            })
            .ok();
        let _ = spawned;
        rx
    }

    unsafe fn thread_main(tx: mpsc::Sender<TrayEvent>, lang: Lang) {
        unsafe {
            TX.set(tx).ok();
            PID.set(GetCurrentProcessId()).ok();
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class = wide("FOHCCtray");
            let wc = WndClassW {
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                eprintln!("[tray] RegisterClassW failed");
                return;
            }
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                eprintln!("[tray] CreateWindowExW failed");
                return;
            }
            let menu = CreatePopupMenu();
            AppendMenuW(menu, 0, ID_OPEN as usize, wide(tr(lang, "Abrir FOHCC")).as_ptr());
            AppendMenuW(menu, 0, ID_SAVE as usize, wide(tr(lang, "Salvar perfil")).as_ptr());
            AppendMenuW(menu, 0, ID_EXIT as usize, wide(tr(lang, "Sair")).as_ptr());
            MENU.set(SyncPtr(menu)).ok();

            let icon = build_icon();
            let mut nid = NOTIFYICONDATAW {
                cb_size: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                _pad0: 0,
                h_wnd: hwnd,
                u_id: 1,
                u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                u_callback_message: TRAY_MSG,
                _pad1: 0,
                h_icon: icon,
                sz_tip: [0; 128],
                dw_state: 0,
                dw_state_mask: 0,
                sz_info: [0; 256],
                u_version_or_timeout: 0,
                sz_info_title: [0; 64],
                dw_info_flags: 0,
                guid_item: [0; 16],
                h_balloon_icon: std::ptr::null_mut(),
            };
            let tip = wide("FOHCC — Fantech Octane HG23 Control Center");
            for (dst, src) in nid.sz_tip.iter_mut().zip(tip.iter()) {
                *dst = *src;
            }
            NID.set(SyncNid(nid)).ok();
            if let Some(nid) = NID.get() {
                if Shell_NotifyIconW(NIM_ADD, &nid.0) == 0 {
                    eprintln!("[tray] Shell_NotifyIconW(NIM_ADD) failed");
                    return;
                }
            }
            eprintln!("[tray] icon added");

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
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // Cleanup: remove o ícone e libera recursos da thread.
            if let Some(nid) = NID.get() {
                Shell_NotifyIconW(NIM_DELETE, &nid.0);
            }
            if !icon.is_null() {
                DestroyIcon(icon);
            }
            if let Some(menu) = MENU.get() {
                DestroyMenu(menu.0);
            }
            eprintln!("[tray] thread ended");
        }
    }
}