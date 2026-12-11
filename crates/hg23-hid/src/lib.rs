//! # hg23-hid
//!
//! HID transport + SSS16xx register protocol for the Fantech HG23 Octane
//! (USB VID_0C76&PID_1612, control interface MI_03), reverse-engineered from
//! `DLL3S_UsbAudio16xx_x32.dll` (Solid State System "DLL3S" SDK) shipped with
//! the official "CAPTAIN Audio 7.1" app. Full record: `docs/ANALYSIS_STEP1.md`
//! + `docs/EMPIRICAL_VERIFICATION.md` (in this repository).
//!
//! ## Protocol (decoded from the SDK, Ghidra)
//!
//! Small fixed-size HID output reports via `HidD_SetOutputReport` (control
//! transfer), responses via `HidD_GetInputReport`. Two dialects exist,
//! selected per device by the SDK ("report type" byte in its device table;
//! which one this unit uses is established empirically by `hg23-test probe`):
//!
//! - **D5 (5-byte)** — write offset O = V:
//!   `00 60 O_lo O_hi 10`  then  `00 60 V 01 20`;  read: address report only,
//!   response byte = input[2].
//! - **D4 (4-byte)** — write: `00 O_lo O_hi 90` then `00 V 01 A0`;
//!   response byte = input[1].
//!
//! Two address spaces:
//! - **Bridge offsets** (raw): `0x08` = reg-addr high bits, `0x09` = data,
//!   `0x0B` = command/status (also the busy-poll register), `0x100` = start
//!   window, `0x110` = zone select, `0x11E..0x129` = EQ bands (written raw,
//!   no handshake — the EQ path of the SDK uses direct offset writes).
//! - **MCU registers** (via handshake transaction): RGB palettes `0x11..0x86`
//!   (7 colors x 4 modes, 3 bytes RGB each), RGB mode `0xE1`, firmware info
//!   `0xE3..`, brightness `0xF1..0xF5` (5 zones), step `0xF6`, etc.
//!
//! ### Register transaction (write 1 byte)
//! 1. poll `0x0B` until response < 0x80 (max 10 tries)
//! 2. read `0x100` -> S; write `S|1` to `0x100` (start)
//! 3. write zone byte to `0x110`
//! 4. write `(reg>>6)|4` to offset `0x08`
//! 5. write data to offset `0x09`
//! 6. write `reg|0xC0` to offset `0x0B` (commit)
//!
//! ### Register transaction (read 1 byte)
//! steps 1-4 identical, then:
//! 5. write `(reg & 0x3F) | 0x80` to offset `0x0B` (read command)
//! 6. poll `0x0B` again
//! 7. read offset `0x09` -> data
//!
//! 2-byte variants: offset `0x08` gets `reg>>7`, data bytes go to offsets
//! `0x09`/`0x0A`, commit byte uses `reg>>1`, and reads fetch offsets 9+10.
//!
//! ## Safety
//!
//! This crate only implements the control-register surface used by the SDK's
//! user-facing features. It deliberately does NOT wrap EEPROM/I2C/eFuse/GPIO
//! programming functions (firmware-level, out of scope per project rules).

use hidapi::{DeviceInfo, HidApi};
use std::ffi::c_void;
use std::time::{Duration, Instant};

pub mod eq;
pub mod filter;
pub mod spatial3d;

/// Fantech HG23 Octane — USB identifiers (verified against live PnP hardware).
pub const VID: u16 = 0x0C76;
pub const PID: u16 = 0x1612;

/// Consumer-control usage page (the MI_03 collection we do NOT want).
const USAGE_CONSUMER: u16 = 0x000C;

#[link(name = "hid")]
unsafe extern "system" {
    fn HidD_SetOutputReport(device: *mut c_void, report: *const u8, report_len: u32) -> i32;
    fn HidD_GetInputReport(device: *mut c_void, report: *mut u8, report_len: u32) -> i32;
}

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
}

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;

/// Report dialect used for the low-level offset transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// 4-byte reports: `[sub, o_lo, o_hi, 0x90]` / `[sub, v, 0x01, 0xA0]`.
    D4,
    /// 5-byte reports: `[00, 60, o_lo, o_hi, 10]` / `[00, 60, v, 01, 20]`.
    D5,
}

impl Dialect {
    pub fn name(&self) -> &'static str {
        match self {
            Dialect::D4 => "D4",
            Dialect::D5 => "D5",
        }
    }
}

/// One opened control interface of the headset.
pub struct Transport {
    pub handle: *mut c_void,
    pub path: String,
    /// Delay (ms) applied after each step of a register transaction — the
    /// original SDK synchronizes with Sleep() between phases.
    pub step_delay_ms: u64,
    /// Every output report sent (traffic log).
    pub tx: Vec<Vec<u8>>,
    /// Every input report received (traffic log).
    pub rx: Vec<Vec<u8>>,
}

impl Transport {
    /// All HID interfaces of the headset (vendor + consumer collections).
    pub fn list(api: &HidApi) -> Vec<DeviceInfo> {
        api.device_list()
            .filter(|d| d.vendor_id() == VID && d.product_id() == PID)
            .cloned()
            .collect()
    }

    /// Prefer the vendor-defined collection (usage page != 0x000C consumer).
    pub fn pick_vendor(devs: &[DeviceInfo]) -> Option<&DeviceInfo> {
        devs.iter().find(|d| d.usage_page() != USAGE_CONSUMER)
    }

    /// Open a raw handle on the given interface path (CreateFileW), as the
    /// official SDK does — needed for HidD_SetOutputReport/GetInputReport.
    pub fn open_path(path: &str) -> std::io::Result<Transport> {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: CreateFileW with a valid NUL-terminated wide path.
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
            return Err(std::io::Error::last_os_error());
        }
        Ok(Transport {
            handle: h,
            path: path.to_string(),
            step_delay_ms: 0,
            tx: Vec::new(),
            rx: Vec::new(),
        })
    }

    /// Open the vendor control interface of the first headset found.
    /// Falls back to the first interface (on this device only the consumer
    /// collection exposes a registered device interface, and it carries the
    /// whole D5 bridge protocol — verified empirically).
    pub fn open_headset() -> std::io::Result<Transport> {
        let api = HidApi::new().map_err(|e| std::io::Error::other(e.to_string()))?;
        let devs = Transport::list(&api);
        let sel = Transport::pick_vendor(&devs)
            .or_else(|| devs.first())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "HG23 HID interface not found"))?;
        Transport::open_path(&sel.path().to_string_lossy())
    }

    fn set_output(&mut self, buf: &[u8]) -> bool {
        self.tx.push(buf.to_vec());
        // SAFETY: buf outlives the call; length matches buffer.
        unsafe { HidD_SetOutputReport(self.handle, buf.as_ptr(), buf.len() as u32) != 0 }
    }

    fn get_input(&mut self, len: u32) -> Option<Vec<u8>> {
        let mut buf = vec![0u8; len as usize];
        // SAFETY: buf has exactly len bytes.
        let ok = unsafe { HidD_GetInputReport(self.handle, buf.as_mut_ptr(), len) != 0 };
        if ok {
            self.rx.push(buf.clone());
            Some(buf)
        } else {
            None
        }
    }

    /// Address-phase report for offset O (first of a write pair; also used
    /// alone for reads).
    fn addr_report(&self, d: Dialect, offset: u16) -> Vec<u8> {
        let lo = (offset & 0xFF) as u8;
        let hi = (offset >> 8) as u8;
        match d {
            Dialect::D5 => vec![0x00, 0x60, lo, hi, 0x10],
            Dialect::D4 => vec![0x00, lo, hi, 0x90],
        }
    }

    /// Data-phase report for value V (second half of a write).
    fn data_report(&self, d: Dialect, value: u8) -> Vec<u8> {
        match d {
            Dialect::D5 => vec![0x00, 0x60, value, 0x01, 0x20],
            Dialect::D4 => vec![0x00, value, 0x01, 0xA0],
        }
    }

    /// Send one arbitrary output report (for protocol variant experiments).
    pub fn send_report(&mut self, buf: &[u8]) -> bool {
        self.set_output(buf)
    }

    /// Receive one arbitrary input report (for protocol variant experiments).
    pub fn recv_report(&mut self, len: u32) -> Option<Vec<u8>> {
        self.get_input(len)
    }

    /// Raw write of one byte to a bridge offset (SDK `FUN_10015110`).
    pub fn raw_write(&mut self, d: Dialect, offset: u16, value: u8) -> bool {
        let a = self.addr_report(d, offset);
        let b = self.data_report(d, value);
        self.set_output(&a) && self.set_output(&b)
    }

    /// Raw read of one byte from a bridge offset (SDK `FUN_10015290`).
    /// `read_len` = size passed to HidD_GetInputReport (must match the
    /// device's input report length — probed empirically).
    pub fn raw_read(&mut self, d: Dialect, offset: u16, read_len: u32) -> Option<u8> {
        let a = self.addr_report(d, offset);
        if !self.set_output(&a) {
            return None;
        }
        let r = self.get_input(read_len)?;
        match d {
            Dialect::D5 => r.get(2).copied(),
            Dialect::D4 => r.get(1).copied(),
        }
    }

    /// Busy poll (SDK `FUN_10015a60`): read offset 0x0B until the response
    /// byte is < 0x80 (idle), max 10 tries or timeout.
    pub fn poll_idle(&mut self, d: Dialect, read_len: u32, timeout_ms: u64) -> bool {
        let start = Instant::now();
        for _ in 0..10 {
            if let Some(v) = self.raw_read(d, 0x0B, read_len) {
                if v < 0x80 {
                    return true;
                }
            }
            if start.elapsed() >= Duration::from_millis(timeout_ms) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    /// Write one byte to an MCU register (SDK `FUN_10015ca0`, len=1).
    pub fn reg_write(&mut self, d: Dialect, read_len: u32, zone: u8, reg: u8, value: u8) -> bool {
        if !self.poll_idle(d, read_len, 200) {
            return false;
        }
        let Some(s) = self.raw_read(d, 0x100, read_len) else {
            return false;
        };
        if !self.raw_write(d, 0x100, s | 1) {
            return false;
        }
        if !self.raw_write(d, 0x110, zone) {
            return false;
        }
        if !self.raw_write(d, 0x08, (reg >> 6) | 4) {
            return false;
        }
        if !self.raw_write(d, 0x09, value) {
            return false;
        }
        if self.step_delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(self.step_delay_ms));
        }
        self.raw_write(d, 0x0B, reg | 0xC0)
    }

    /// Write two consecutive bytes to MCU registers reg, reg+1 (len=2).
    pub fn reg_write2(&mut self, d: Dialect, read_len: u32, zone: u8, reg: u8, v0: u8, v1: u8) -> bool {
        if !self.poll_idle(d, read_len, 200) {
            return false;
        }
        let Some(s) = self.raw_read(d, 0x100, read_len) else {
            return false;
        };
        self.raw_write(d, 0x100, s | 1)
            && self.raw_write(d, 0x110, zone)
            && self.raw_write(d, 0x08, reg >> 7)
            && self.raw_write(d, 0x09, v0)
            && self.raw_write(d, 0x0A, v1)
            && self.raw_write(d, 0x0B, (reg >> 1) | 0xC0)
    }

    /// Read one byte from an MCU register (SDK `FUN_10015e20`, len=1).
    pub fn reg_read(&mut self, d: Dialect, read_len: u32, zone: u8, reg: u8) -> Option<u8> {
        if !self.poll_idle(d, read_len, 200) {
            return None;
        }
        let s = self.raw_read(d, 0x100, read_len)?;
        if !self.raw_write(d, 0x100, s | 1) {
            return None;
        }
        if !self.raw_write(d, 0x110, zone) {
            return None;
        }
        if !self.raw_write(d, 0x08, (reg >> 6) | 4) {
            return None;
        }
        if !self.raw_write(d, 0x0B, (reg & 0x3F) | 0x80) {
            return None;
        }
        if self.step_delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(self.step_delay_ms));
        }
        if !self.poll_idle(d, read_len, 200) {
            return None;
        }
        self.raw_read(d, 0x09, read_len)
    }

    /// Read two bytes from MCU registers reg, reg+1 (len=2).
    pub fn reg_read2(&mut self, d: Dialect, read_len: u32, zone: u8, reg: u8) -> Option<(u8, u8)> {
        if !self.poll_idle(d, read_len, 200) {
            return None;
        }
        let s = self.raw_read(d, 0x100, read_len)?;
        if !self.raw_write(d, 0x100, s | 1) {
            return None;
        }
        if !self.raw_write(d, 0x110, zone) {
            return None;
        }
        if !self.raw_write(d, 0x08, reg >> 7) {
            return None;
        }
        if !self.raw_write(d, 0x0B, ((reg >> 1) & 0x3F) | 0x80) {
            return None;
        }
        if !self.poll_idle(d, read_len, 200) {
            return None;
        }
        let a = self.raw_read(d, 0x09, read_len)?;
        let b = self.raw_read(d, 0x0A, read_len)?;
        Some((a, b))
    }

    /// Convenience: read a run of MCU registers one byte at a time.
    pub fn regs_read(&mut self, d: Dialect, read_len: u32, zone: u8, from: u8, to: u8) -> Vec<Option<u8>> {
        (from..=to).map(|r| self.reg_read(d, read_len, zone, r)).collect()
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: handle owned by this Transport.
            unsafe { CloseHandle(self.handle) };
        }
    }
}

/// O headset está presente agora (enumera interfaces HID; NÃO abre handle —
/// seguro para polls de operação).
pub fn headset_present() -> bool {
    let Ok(api) = HidApi::new() else {
        return false;
    };
    !Transport::list(&api).is_empty()
}

/// Hex formatting helper for logs.
pub fn hexdump(data: &[u8]) -> String {
    data.chunks(16)
        .enumerate()
        .map(|(i, c)| {
            let hex: Vec<String> = c.iter().map(|b| format!("{b:02X}")).collect();
            format!("{:04X}  {}", i * 16, hex.join(" "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
