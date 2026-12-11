//! Caminho do filtro **UAExt.sys** (Virtual 7.1 e Effect Mode) — decodificado
//! da DLL oficial e **verificado ao vivo em 2026-12-10** (abertura OK +
//! IOCTL 0x8232800 retornou 286 bytes; registro em
//! `docs/EMPIRICAL_VERIFICATION.md`).
//!
//! ## Protocolo (decompilação: `DLL3S_SetVirtual7ch1_OnOff`,
//! `DLL3S_SetEffect_Mode`, wrappers via `FUN_10013b00`)
//! - Dispositivo: `\\.\Class#UsbAudioExtension&VID&PID` (CreateFileW,
//!   GENERIC_READ|WRITE, OPEN_EXISTING). O serviço UAExt roda como filtro na
//!   interface de áudio (MI_00) do headset.
//! - `DeviceIoControl(h, 0x8232800, &bloco, 286, &bloco, 286, ...)` — bloco
//!   de entrada/saída de 286 bytes (0x11E).
//! - Layout do bloco: `[0..1] = WORD comando`, `[2..] = payload` (DWORDs LE),
//!   resto zero (a DLL dá memset de 285 bytes no stack antes de preencher).
//!
//! ## Comandos decodificados
//! | cmd    | função                        | payload              |
//! |--------|-------------------------------|----------------------|
//! | 0x0002 | Virtual 7.1 on/off            | DWORD 0/1            |
//! | 0x0202 | Virtual 7.1 config completa   | ~24 DWORDs (posições)|
//! | 0x0502 | Virtual 7.1 parâmetros        | 25 DWORDs            |
//! | 0x0D02 | Virtual 7.1 scalar            | DWORD                |
//! | 0x0208 | Effect mode                   | DWORD (0..4)         |
//! | 0x0209 | Effect mode (variante Sharkoon)| DWORD               |
//!
//! Nota: 7.1/efeitos NÃO passam por HID — o EQ (caminho HID, crate `eq`) é
//! processado no firmware do headset; 7.1/efeitos são aplicados pela pilha
//! de áudio via filtro/driver.

use std::ffi::c_void;
use std::io;

use super::{PID, VID};

/// Tamanho do bloco de configuração (0x11E = 286 bytes, da DLL).
pub const BLOCK_LEN: usize = 0x11E;
/// IOCTL do filtro SSS (0x8232800, da DLL).
pub const IOCTL_SSS_CONFIG: u32 = 0x8232800;

/// Comandos do bloco (decodificados).
pub const CMD_VIRTUAL71_ONOFF: u16 = 0x0002;
pub const CMD_VIRTUAL71_CONFIG: u16 = 0x0202;
pub const CMD_VIRTUAL71_PARAMETERS: u16 = 0x0502;
pub const CMD_VIRTUAL71_SCALAR: u16 = 0x0D02;
pub const CMD_EFFECT_MODE: u16 = 0x0208;
pub const CMD_EFFECT_MODE_SHARKOON: u16 = 0x0209;

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share_mode: u32,
        security: *mut c_void,
        creation: u32,
        flags_and_attributes: u32,
        template: *mut c_void,
    ) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn DeviceIoControl(
        device: *mut c_void,
        io_control: u32,
        in_buffer: *const u8,
        in_size: u32,
        out_buffer: *mut u8,
        out_size: u32,
        returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
}

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;

/// Caminho do dispositivo de classe do filtro UAExt para o HG23.
pub fn filter_device_path() -> String {
    format!("\\\\.\\Class#UsbAudioExtension&{VID:04X}&{PID:04X}")
}

/// Handle aberto do dispositivo de classe do filtro.
pub struct FilterDev {
    handle: *mut c_void,
    path: String,
}

impl FilterDev {
    /// Abre `\\.\Class#UsbAudioExtension&VID&PID`. Requer o filtro UAExt
    /// instalado (vem com o software oficial / driver do dispositivo).
    pub fn open() -> io::Result<FilterDev> {
        let path = filter_device_path();
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: wide é NUL-terminated; handles/parametros nulos válidos.
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if h.is_null() || h == usize::MAX as *mut c_void {
            return Err(io::Error::last_os_error());
        }
        Ok(FilterDev { handle: h, path })
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    /// Envia um bloco de configuração `{WORD cmd, DWORDs...}` (memset +
    /// preenchimento, como a DLL oficial). Retorna o buffer devolvido pelo
    /// driver (286 bytes) quando houver.
    pub fn send(&mut self, cmd: u16, payload: &[u32]) -> io::Result<Vec<u8>> {
        let mut block = vec![0u8; BLOCK_LEN];
        block[0..2].copy_from_slice(&cmd.to_le_bytes());
        let mut off = 2;
        for &v in payload {
            if off + 4 > BLOCK_LEN {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "payload excede o bloco"));
            }
            block[off..off + 4].copy_from_slice(&v.to_le_bytes());
            off += 4;
        }
        let mut returned = 0u32;
        // SAFETY: block tem BLOCK_LEN bytes; ponteiros válidos durante a call.
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_SSS_CONFIG,
                block.as_ptr(),
                BLOCK_LEN as u32,
                block.as_mut_ptr(),
                BLOCK_LEN as u32,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(block)
    }

    /// Virtual 7.1 ligado/desligado (cmd 0x0002, DWORD 0/1).
    pub fn virtual71(&mut self, on: bool) -> io::Result<()> {
        self.send(CMD_VIRTUAL71_ONOFF, &[on as u32])?;
        Ok(())
    }

    /// Modo de efeito ambiental (cmd 0x0208). UI oficial:
    /// 0=None 1=Theater 2=Bathroom 3=Livingroom 4=StoneGallery (calibrar
    /// empiricamente — o INI oficial defaulta CurrentEffect=1).
    pub fn effect_mode(&mut self, mode: u32) -> io::Result<()> {
        self.send(CMD_EFFECT_MODE, &[mode])?;
        Ok(())
    }

    /// Scalar do Virtual 7.1 (cmd 0x0D02). Registro oficial default: 20.
    pub fn virtual71_scalar(&mut self, value: u32) -> io::Result<()> {
        self.send(CMD_VIRTUAL71_SCALAR, &[value])?;
        Ok(())
    }
}

impl Drop for FilterDev {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: handle propriedade deste FilterDev.
            unsafe { CloseHandle(self.handle) };
        }
    }
}