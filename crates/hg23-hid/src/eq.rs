//! Superfície de EQ do bridge SSS16xx — **verificada empiricamente** em
//! 2026-12-10 (registro completo em `docs/EMPIRICAL_VERIFICATION.md`).
//!
//! ## Mapa (offsets raw, dialeto D5 — escrita persistida e testada)
//! - Bandas 1..=5: offsets `0x120..0x129`, 2 bytes LE cada (lo, hi).
//!   A banda 0 (`0x11E/0x11F`) existe no protocolo do SDK mas NÃO neste
//!   hardware: escrita não persiste e leitura dá 0.
//! - Byte `hi`: bits 0-3 = nibble alto do valor de ganho; bits 4-7 são
//!   zerados para bandas 1-4 (a SDK escreve `(value>>8) & 0x0F`); na banda
//!   5 os bits 4-7 são PRESERVADOS via read-modify-write (alojam o flag de
//!   enable do EQ e bits de status — a firmware los).
//! - **Enable do EQ = bit 7 de `0x129`** (1 = desligado, 0 = ligado) —
//!   decodificado de `FUN_10016f20` (DLL3S_SetEQ_OnOff) e confirmado pelo
//!   estado vivo do dispositivo (0xE5 → bit7=1 → EQ off, casa com
//!   EQEN=0 do LastProfile.ini).
//!
//! ## Escala de ganho (dB ↔ valor)
//! `value = 1024 · 10^(dB/20)` — escala geométrica de amplitude:
//! - 0 dB → 0x400 (centro, igual ao INI oficial)
//! - +12.039 dB → 0xFFF (máx)
//! - −12.039 dB → 0x100 (mín)
//! A constante máx da SDK (12.039079) é exatamente `20·log10(4095/1024)`,
//! e os valores vivos do dispositivo decodificam em dB redondos
//! (0xFED→+12.0, 0xB46→+9.0, 0x7FB→+6.0, 0x5A6→+3.0) — confirmação.
//!
//! ## Oráculo de sanidade
//! O chip ID vive em `0x7FF2/0x7FF3`: byte 0x7FF2 == 0x80 é exatamente o
//! que a verificação de suporte da DLL oficial (`FUN_10005480`) espera.
//! Lido com sucesso neste dispositivo (0x80 0x56).

use super::{Dialect, Transport};

/// Offset da banda 0 (não implementada neste hardware — mantido por fidelidade
/// ao protocolo da SDK: banda n fica em `0x11E + 2n`).
pub const EQ_BAND0_OFFSET: u16 = 0x11E;
/// Offset do byte que contém o bit de enable do EQ (também byte alto da banda 5).
pub const EQ_ENABLE_OFFSET: u16 = 0x129;
/// Bit de enable: 1 = EQ desligado, 0 = EQ ligado (invertido!).
pub const EQ_ENABLE_BIT: u8 = 0x80;
/// Número de bandas de ganho utilizáveis (UI oficial: 5).
pub const BAND_COUNT: usize = 5;
/// Frequências das bandas na UI oficial (Hz).
pub const BAND_HZ: [u32; BAND_COUNT] = [60, 300, 1200, 3600, 12000];
/// Centro da escala (= 0 dB).
pub const VALUE_CENTER: u16 = 0x400;
/// Mínimo da escala (≈ −12.039 dB).
pub const VALUE_MIN: u16 = 0x100;
/// Máximo da escala (≈ +12.039 dB).
pub const VALUE_MAX: u16 = 0xFFF;
/// Offsets do chip ID (oráculo de sanidade da leitura).
pub const CHIP_ID_OFFSET: u16 = 0x7FF2;
/// Valor esperado no primeiro byte do chip ID neste dispositivo.
pub const CHIP_ID_EXPECTED: u8 = 0x80;

/// Estado completo do EQ lido do dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EqState {
    /// Bit 7 de 0x129 invertido: `true` = EQ ligado.
    pub enabled: bool,
    /// Valores de ganho das bandas 1..=5 (0x100..=0xFFF).
    pub bands: [u16; BAND_COUNT],
}

/// Converte dB para o valor de ganho do dispositivo (escala geométrica).
/// `db` é limitado à faixa útil da escala (±12.039 dB).
pub fn db_to_value(db: f32) -> u16 {
    let v = 1024.0_f32 * 10f32.powf(db / 20.0);
    (v.round() as i64).clamp(VALUE_MIN as i64, VALUE_MAX as i64) as u16
}

/// Converte um valor de ganho do dispositivo para dB (inverso de
/// [`db_to_value`], sem clamp — valores fora da escala retornam dB fora de
/// ±12.04).
pub fn value_to_db(value: u16) -> f32 {
    20.0 * ((value as f32) / (VALUE_CENTER as f32)).log10()
}

/// Offset raw do byte `lo` da banda `band` (1..=5).
pub fn band_lo_offset(band: u8) -> u16 {
    EQ_BAND0_OFFSET + 2 * band as u16
}

impl Transport {
    /// Lê o chip ID (0x7FF2/0x7FF3). `Some((0x80, _))` confirma que o
    /// caminho de leitura está saudável.
    pub fn read_chip_id(&mut self, d: Dialect, len: u32) -> Option<(u8, u8)> {
        let a = self.raw_read(d, CHIP_ID_OFFSET, len)?;
        let b = self.raw_read(d, CHIP_ID_OFFSET + 1, len)?;
        Some((a, b))
    }

    /// Lê uma banda (1..=5) como valor de 12 bits. O nibble alto do byte `hi`
    /// é mascarado (bits 4-7 não pertencem ao ganho).
    pub fn eq_read_band(&mut self, d: Dialect, len: u32, band: u8) -> Option<u16> {
        debug_assert!((1..=5).contains(&band));
        let lo = self.raw_read(d, band_lo_offset(band), len)? as u16;
        let hi = self.raw_read(d, band_lo_offset(band) + 1, len)? as u16;
        Some(lo | ((hi & 0x0F) << 8))
    }

    /// Escreve uma banda (1..=5). Bandas 1-4: byte `hi` recebe apenas o
    /// nibble alto (bits 4-7 zerados, como a SDK). Banda 5: read-modify-write
    /// preservando os bits 4-7 (enable + status), exatamente como
    /// `FUN_10016f90` da DLL oficial.
    pub fn eq_write_band(&mut self, d: Dialect, len: u32, band: u8, value: u16) -> bool {
        debug_assert!((1..=5).contains(&band));
        let lo = band_lo_offset(band);
        let hi = lo + 1;
        let v = value.clamp(VALUE_MIN, VALUE_MAX);
        let ok_lo = self.raw_write(d, lo, (v & 0xFF) as u8);
        let hi_byte = if band == 5 {
            // preserva bits 4-7 (enable/status) existentes
            match self.raw_read(d, hi, len) {
                Some(old) => (((v >> 8) & 0x0F) | ((old as u16) & 0xF0)) as u8,
                None => ((v >> 8) & 0x0F) as u8,
            }
        } else {
            ((v >> 8) & 0x0F) as u8
        };
        ok_lo && self.raw_write(d, hi, hi_byte)
    }

    /// Lê o estado completo do EQ (enable + 5 bandas).
    pub fn eq_read_state(&mut self, d: Dialect, len: u32) -> Option<EqState> {
        let raw = self.raw_read(d, EQ_ENABLE_OFFSET, len)?;
        let mut bands = [0u16; BAND_COUNT];
        for (i, slot) in bands.iter_mut().enumerate() {
            *slot = self.eq_read_band(d, len, (i + 1) as u8)?;
        }
        Some(EqState {
            enabled: raw & EQ_ENABLE_BIT == 0,
            bands,
        })
    }

    /// Escreve o estado completo (bandas + enable). Retorna false se alguma
    /// escrita falhou no HID.
    pub fn eq_write_state(&mut self, d: Dialect, len: u32, st: &EqState) -> bool {
        let mut ok = true;
        for (i, &v) in st.bands.iter().enumerate() {
            if !self.eq_write_band(d, len, (i + 1) as u8, v) {
                ok = false;
            }
        }
        if !self.set_eq_enable(d, len, st.enabled) {
            ok = false;
        }
        ok
    }

    /// Liga/desliga o EQ (bit 7 de 0x129, invertido: 1 = off).
    /// Read-modify-write — preserva o nibble alto (status da banda 5).
    pub fn set_eq_enable(&mut self, d: Dialect, len: u32, enabled: bool) -> bool {
        let Some(raw) = self.raw_read(d, EQ_ENABLE_OFFSET, len) else {
            return false;
        };
        let next = if enabled {
            raw & !EQ_ENABLE_BIT
        } else {
            raw | EQ_ENABLE_BIT
        };
        self.raw_write(d, EQ_ENABLE_OFFSET, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_is_zero_db() {
        assert_eq!(db_to_value(0.0), VALUE_CENTER);
        assert!((value_to_db(VALUE_CENTER)).abs() < 1e-3);
    }

    #[test]
    fn max_matches_sdk_constant() {
        // A constante máx da SDK (12.039079 dB) deve mapear para 0xFFF.
        assert_eq!(db_to_value(12.039_079), VALUE_MAX);
        let v = db_to_value(-12.039_079);
        assert_eq!(v, VALUE_MIN);
    }

    #[test]
    fn round_trip_device_values() {
        // Valores vivos reais do dispositivo decodificam em dB redondos.
        assert!((value_to_db(0xFED) - 12.0).abs() < 0.05);
        assert!((value_to_db(0xB46) - 9.0).abs() < 0.05);
        assert!((value_to_db(0x7FB) - 6.0).abs() < 0.05);
        assert!((value_to_db(0x5A6) - 3.0).abs() < 0.05);
    }

    #[test]
    fn clamps_out_of_range() {
        assert_eq!(db_to_value(-40.0), VALUE_MIN);
        assert_eq!(db_to_value(40.0), VALUE_MAX);
    }

    #[test]
    fn band_offsets_match_sdk() {
        // FUN_10016f90: offset = band*2 + 0x11E; banda 5 = 0x128/0x129.
        assert_eq!(band_lo_offset(1), 0x120);
        assert_eq!(band_lo_offset(5), 0x128);
        assert_eq!(EQ_ENABLE_OFFSET, 0x129);
    }
}