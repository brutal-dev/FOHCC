//! Sessão de dispositivo + orquestração de aplicação de perfis.
//!
//! Um [`DeviceSession`] reúne os dois transportes do HG23:
//! - **HID** (interface de controle MI_03): EQ — bandas 1-5 em 0x120-0x129
//!   e enable no bit 7 de 0x129 (verificado empiricamente);
//! - **Filtro UAExt** (`\\.\Class#UsbAudioExtension&VID&PID`): Virtual 7.1
//!   e Effect Mode via blocos de 286 bytes (verificado ao vivo).
//!
//! [`DeviceSession::apply`] grava um [`AudioProfile`] no dispositivo e
//! devolve um [`ApplyReport`] com o estado EQ ANTERIOR — a UI usa isso para
//! oferecer "desfazer" (reverter é sempre possível: os valores originais
//! ficam retidos em memória, nenhum byte é perdido).

use hg23_hid::eq::EqState;
use hg23_hid::filter::FilterDev;
use hg23_hid::{Dialect, Transport};
use hg23_profile::AudioProfile;

use crate::mic::MicController;

/// Dialeto de relatório ativo neste dispositivo (verificado: D5, len=5).
pub const DIALECT: Dialect = Dialect::D5;
/// Tamanho de leitura confirmado para HidD_GetInputReport.
pub const READ_LEN: u32 = 5;

/// Alvo de mic para a aplicação de perfil.
pub struct MicTarget<'a> {
    pub controller: &'a MicController,
    pub device_id: &'a str,
}

/// Escopo de escrita de uma aplicação de perfil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ApplyScope {
    /// Perfil completo: EQ + 3D (HID) + Virtual 7.1/efeito (filtro UAExt)
    /// + mic (Windows).
    #[default]
    Full,
    /// Só o que a página Equalizador prepara: EQ (5 bandas + enable) + 3D via
    /// HID. 7.1/efeito (filtro) e mic ficam de fora **de propósito** — pulado
    /// por escopo não é falha nem aviso (diferente de pulado por filtro
    /// ausente).
    EqAnd3D,
}

/// Relatório do que uma aplicação de perfil fez (e como reverter).
#[derive(Debug, Default)]
pub struct ApplyReport {
    /// Estado EQ lido ANTES de escrever (para desfazer).
    pub eq_before: Option<EqState>,
    /// EQ escrito com sucesso?
    pub eq_ok: bool,
    /// 3D escrito com sucesso (bit 4 de 0x129 + bit 7 de 0x18a)?
    pub three_d_ok: bool,
    /// 7.1: `Some(true)` escrito via filtro; `None` = pulado (filtro
    /// indisponível).
    pub v71_ok: Option<bool>,
    /// Effect mode: `Some(true)`/`Some(false)` quando tentado via filtro;
    /// `None` = pulado (filtro indisponível) — pulado NÃO é falha.
    pub fx_ok: Option<bool>,
    /// Mic: `Some(true)` OK; `Some(false)` falhou; `None` = não tentado.
    pub mic_ok: Option<bool>,
    /// Avisos/amazonas legíveis para a UI.
    pub notes: Vec<String>,
}

/// Sessão aberta com o headset (HID obrigatório; filtro opcional).
pub struct DeviceSession {
    pub hid: Transport,
    pub filter: Option<FilterDev>,
    pub filter_error: Option<String>,
}

impl DeviceSession {
    /// Abre a interface HID de controle + tenta o filtro UAExt.
    /// Falha somente se o headset não estiver presente; a ausência do
    /// filtro é registrada em `filter_error` (7.1/efeitos ficam pulados).
    pub fn open() -> std::io::Result<DeviceSession> {
        let hid = Transport::open_headset()?;
        let (filter, filter_error) = match FilterDev::open() {
            Ok(f) => (Some(f), None),
            Err(e) => (None, Some(format!("filtro UAExt indisponível: {e}"))),
        };
        Ok(DeviceSession { hid, filter, filter_error })
    }

    /// Lê o estado atual do EQ (enable + 5 bandas).
    pub fn read_eq(&mut self) -> Option<EqState> {
        self.hid.eq_read_state(DIALECT, READ_LEN)
    }

    /// Aplica um perfil no escopo dado: EQ (HID) → [3D (HID)] → Virtual 7.1
    /// (filtro) → Effect (filtro) → mic (Windows). Retorna o relatório com o
    /// estado anterior do EQ. [`ApplyScope::EqAnd3D`] para só o lado HID que
    /// a página Equalizador prepara.
    pub fn apply(
        &mut self,
        profile: &AudioProfile,
        mic: Option<MicTarget<'_>>,
        scope: ApplyScope,
    ) -> ApplyReport {
        let mut rep = ApplyReport::default();

        // 1) snapshot do estado anterior (para desfazer)
        rep.eq_before = self.read_eq();

        // 2) EQ via HID (dB do perfil -> valores de ganho do dispositivo)
        let mut p = profile.clone();
        p.clamp();
        let eq_state = hg23_hid::eq::EqState {
            enabled: p.eq.enabled,
            bands: std::array::from_fn(|i| hg23_hid::eq::db_to_value(p.eq.bands_db[i])),
        };
        rep.eq_ok = self.hid.eq_write_state(DIALECT, READ_LEN, &eq_state);
        if !rep.eq_ok {
            rep.notes.push("EQ: alguma escrita HID falhou".into());
        }

        // 2b) 3D via HID (bit 4 de 0x129 + bit 7 de 0x18a).
        rep.three_d_ok = self.hid.set_3d(DIALECT, READ_LEN, p.three_d);
        if !rep.three_d_ok {
            rep.notes.push("3D: alguma escrita HID falhou".into());
        }

        // Escopo EQ (página Equalizador): 7.1/efeito (filtro) e mic ficam de
        // fora de propósito. Sem nota — pulado por escopo não é aviso.
        if scope == ApplyScope::EqAnd3D {
            return rep;
        }

        // 3) Virtual 7.1 + 4) Effect via filtro UAExt. Filtro ausente NÃO é
        // falha: 7.1/efeito ficam pulados (`None`) e o aviso vai para `notes`
        // — EQ/3D/mic continuam valendo e o perfil fica ativo.
        match self.filter.as_mut() {
            Some(f) => {
                rep.v71_ok = match f.virtual71(p.virtual71.enabled) {
                    Ok(_) => Some(true),
                    Err(e) => {
                        rep.notes.push(format!("Virtual 7.1: erro no IOCTL: {e}"));
                        Some(false)
                    }
                };
                rep.fx_ok = match f.effect_mode(p.effect_mode as u32) {
                    Ok(_) => Some(true),
                    Err(e) => {
                        rep.notes.push(format!("Effect mode: erro no IOCTL: {e}"));
                        Some(false)
                    }
                };
            }
            None => {
                rep.v71_ok = None;
                rep.fx_ok = None;
                rep.notes
                    .push(self.filter_error.clone().unwrap_or_else(|| "filtro indisponível".into()));
            }
        }

        // 5) Mic (lado Windows, se o perfil pede e um alvo foi dado)
        if let (Some(mp), Some(target)) = (p.mic.as_ref(), mic) {
            let mut ok = true;
            if let Err(e) = target.controller.set_volume(target.device_id, mp.percent) {
                rep.notes.push(format!("Mic volume: {e}"));
                ok = false;
            }
            if let Err(e) = target.controller.set_mute(target.device_id, mp.muted) {
                rep.notes.push(format!("Mic mute: {e}"));
                ok = false;
            }
            rep.mic_ok = Some(ok);
        }

        rep
    }

    /// Reverte o EQ para um estado anterior (usado pelo "desfazer" da UI).
    pub fn revert_eq(&mut self, st: &EqState) -> bool {
        self.hid.eq_write_state(DIALECT, READ_LEN, st)
    }
}