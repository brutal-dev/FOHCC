//! Superfície espacial 3D — decodificada da DLL oficial `DLL3S_UsbAudio16xx_x32`
//! (Ghidra/REA, 2026-12-10):
//! - `DLL3S_Set3D_OnOff` → `FUN_10016c50`: read-modify-write do **bit 4 de
//!   `0x129`** e do **bit 7 de `0x18a`** (ambos valem 1 quando LIGADO; os bits
//!   de cada offset têm convenções opostas entre si).
//! - `DLL3S_Is3D_Enable` → `FUN_10016bd0`: ligado = bit 4 de `0x129` OR bit 7
//!   de `0x18a`.
//! - `DLL3S_Set3D` / `DLL3S_Get3D` → `FUN_10016d20` / `FUN_10016d90`: os
//!   parâmetros são nibbles de `0x18b` (`a<<4 | b&0xF`) e `0x18c`
//!   (`c<<4 | d&0xF`).
//!
//! Tudo por offsets raw do dialeto D5 (mesmo caminho do EQ), sem handshake de
//! registrador MCU. O bit 4 de `0x129` comparte o byte com o nibble de ganho
//! da banda 5 (bits 0-3) e com o enable do EQ (bit 7): sempre read-modify-write.
//!
//! UI oficial: toggle "3D on" na página EQ (`LableEQ3DEnable` em
//! `Language.ini`). `AudioConfig.cfg` traz `3DV7ch1MutuallyExclusive=0`
//! (3D e Virtual 7ch não são mutuamente exclusivos neste perfil de config).

use super::{Dialect, Transport};

/// Primeiro offset do enable 3D (bit 4). Compartilha byte com EQ banda 5 e
/// enable do EQ — preservar os demais bits via RMW.
pub const OFF_A: u16 = 0x129;
/// Bit do enable 3D no offset A (1 = ligado).
pub const BIT_A: u8 = 0x10;
/// Segundo offset do enable 3D (bit 7).
pub const OFF_B: u16 = 0x18A;
/// Bit do enable 3D no offset B (1 = ligado).
pub const BIT_B: u8 = 0x80;
/// Offsets dos parâmetros 3D (nibbles por byte).
pub const PARAM_A: u16 = 0x18B;
pub const PARAM_B: u16 = 0x18C;

impl Transport {
    /// Lê o estado do 3D (ligado se bit 4 de 0x129 OU bit 7 de 0x18a).
    pub fn read_3d(&mut self, d: Dialect, len: u32) -> Option<bool> {
        let a = self.raw_read(d, OFF_A, len)?;
        let b = self.raw_read(d, OFF_B, len)?;
        Some(a & BIT_A != 0 || b & BIT_B != 0)
    }

    /// Liga/desliga o 3D (RMW nos dois offsets, como `FUN_10016c50`).
    pub fn set_3d(&mut self, d: Dialect, len: u32, on: bool) -> bool {
        let Some(a) = self.raw_read(d, OFF_A, len) else {
            return false;
        };
        let na = if on { a | BIT_A } else { a & !BIT_A };
        if !self.raw_write(d, OFF_A, na) {
            return false;
        }
        let Some(b) = self.raw_read(d, OFF_B, len) else {
            return false;
        };
        let nb = if on { b | BIT_B } else { b & !BIT_B };
        self.raw_write(d, OFF_B, nb)
    }

    /// Lê os 4 nibbles de parâmetro (0x18b/0x18c).
    pub fn read_3d_params(&mut self, d: Dialect, len: u32) -> Option<[u8; 4]> {
        let a = self.raw_read(d, PARAM_A, len)?;
        let b = self.raw_read(d, PARAM_B, len)?;
        Some([a >> 4, a & 0x0F, b >> 4, b & 0x0F])
    }

    /// Escreve os 4 nibbles de parâmetro (0x18b/0x18c).
    pub fn set_3d_params(&mut self, d: Dialect, _len: u32, p: [u8; 4]) -> bool {
        self.raw_write(d, PARAM_A, (p[0] << 4) | (p[1] & 0x0F))
            && self.raw_write(d, PARAM_B, (p[2] << 4) | (p[3] & 0x0F))
    }
}