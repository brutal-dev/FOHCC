//! Caminho winmm / mixer legado do Windows (path A do programa oficial).
//!
//! O CAPTAIN Audio 7.1 oficial expõe Gain/Mute/Boost do mic do headset pelo
//! mixer USB do dispositivo (`mixerOpen` + `mixerGetLineControlsW` +
//! `mixerGet/SetControlDetails`, com os IDs de controle 0x50030001 /
//! 0x20010002 / 0x70010001 decodificados da DLL `DLL3S_UsbAudio16xx_x32.dll`).
//! Este módulo implementa esse caminho:
//!
//! - [`probe`] (READ-ONLY): enumera dispositivos de mixer, linhas e controles
//!   com valores atuais — é a verificação empírica que antecede qualquer
//!   escrita;
//! - [`read_control`] / [`write_control`]: get/set direto por dispositivo +
//!   ID de controle. Escrita só deve ser invocada por chamadores que exijam
//!   confirmação explícita (CLI `--confirm` / diálogo no app).
//!
//! O caminho MMDevice ([`crate::mic`]) continua sendo o padrão do app: 100%
//! reversível e sem depender de quirks do driver. O caminho mixer complementa
//! com o Gain/Boost que o oficial expõe.

use windows::Win32::Media::Audio::{
    mixerClose, mixerGetControlDetailsW, mixerGetDevCapsW, mixerGetLineControlsW,
    mixerGetLineInfoW, mixerGetNumDevs, mixerOpen, mixerSetControlDetails, HMIXER, HMIXEROBJ,
    MIXERCONTROLDETAILS, MIXERCONTROLDETAILS_BOOLEAN, MIXERCONTROLDETAILS_UNSIGNED, MIXERCONTROLW,
    MIXERCAPSW, MIXERLINECONTROLSW, MIXERLINEW,
};

/// IDs de controle do caminho oficial (decodificados da DLL oficial).
pub const OFFICIAL_VOLUME: u32 = 0x5003_0001;
pub const OFFICIAL_MUTE: u32 = 0x2001_0002;
pub const OFFICIAL_BOOST: u32 = 0x7001_0001;

/// Rótulo do ID oficial, para marcar na saída do probe.
pub fn official_tag(id: u32) -> Option<&'static str> {
    match id {
        OFFICIAL_VOLUME => Some("oficial: volume"),
        OFFICIAL_MUTE => Some("oficial: mute"),
        OFFICIAL_BOOST => Some("oficial: boost"),
        _ => None,
    }
}

fn wstr(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Um controle do mixer com valor atual (numérico ou booleano).
#[derive(Debug, Clone)]
pub struct MixerControl {
    pub id: u32,
    pub ctype: u32,
    pub name: String,
    pub min: u32,
    pub max: u32,
    /// Valor lido (`None` = controle não numérico ou leitura falhou).
    pub value: Option<u32>,
    pub boolean: bool,
}

/// Uma linha do mixer (captura/replay/etc.) com seus controles.
#[derive(Debug, Clone)]
pub struct MixerLine {
    pub name: String,
    pub controls: Vec<MixerControl>,
}

/// Um dispositivo de mixer (um índice de `mixerGetNumDevs`).
#[derive(Debug, Clone)]
pub struct MixerDevice {
    pub id: usize,
    pub name: String,
    pub mid: u16,
    pub pid: u16,
    pub lines: Vec<MixerLine>,
}

impl MixerDevice {
    /// Todos os controles de todas as linhas, achatados.
    pub fn all_controls(&self) -> impl Iterator<Item = &MixerControl> {
        self.lines.iter().flat_map(|l| l.controls.iter())
    }
}

/// Abre um dispositivo de mixer; `Err` se não abrir.
fn open(dev: usize) -> Result<HMIXER, String> {
    let mut h: HMIXER = HMIXER::default();
    let r = unsafe { mixerOpen(Some(&mut h), dev as u32, None, None, 0) };
    if r != 0 {
        return Err(format!("mixerOpen({dev}) = {r}"));
    }
    Ok(h)
}

/// Adapta um handle de mixer ao tipo de objeto aceito pelos `mixerGet*`.
fn obj(h: HMIXER) -> Option<HMIXEROBJ> {
    Some(HMIXEROBJ(h.0))
}

/// Lê o valor de um controle (unsigned; cai para boolean se falhar).
fn read_value(h: HMIXER, c: &MIXERCONTROLW) -> (Option<u32>, bool) {
    unsafe {
        let mut u = MIXERCONTROLDETAILS_UNSIGNED::default();
        let mut mcd = MIXERCONTROLDETAILS {
            cbStruct: std::mem::size_of::<MIXERCONTROLDETAILS>() as u32,
            dwControlID: c.dwControlID,
            cChannels: 1,
            ..Default::default()
        };
        mcd.cbDetails = std::mem::size_of::<MIXERCONTROLDETAILS_UNSIGNED>() as u32;
        mcd.paDetails = &mut u as *mut MIXERCONTROLDETAILS_UNSIGNED as *mut core::ffi::c_void;
        if mixerGetControlDetailsW(obj(h), &mut mcd, 0) == 0 {
            return (Some(u.dwValue), false);
        }
        let mut b = MIXERCONTROLDETAILS_BOOLEAN::default();
        mcd.cbDetails = std::mem::size_of::<MIXERCONTROLDETAILS_BOOLEAN>() as u32;
        mcd.paDetails = &mut b as *mut MIXERCONTROLDETAILS_BOOLEAN as *mut core::ffi::c_void;
        if mixerGetControlDetailsW(obj(h), &mut mcd, 0) == 0 {
            return (Some(b.fValue as u32), true);
        }
        (None, false)
    }
}

/// Coleta os controles de uma linha (query de contagem + leitura).
fn line_controls(h: HMIXER, line_id: u32, fallback: u32) -> Vec<MixerControl> {
    unsafe {
        let mut mlc = MIXERLINECONTROLSW::default();
        mlc.cbStruct = std::mem::size_of::<MIXERLINECONTROLSW>() as u32;
        mlc.dwLineID = line_id;
        mlc.cControls = 0;
        mlc.cbmxctrl = std::mem::size_of::<MIXERCONTROLW>() as u32;
        mlc.pamxctrl = std::ptr::null_mut();
        let _ = mixerGetLineControlsW(obj(h), &mut mlc, 0 /* MIXER_GETLINECONTROLSF_ALL */);
        let count = mlc.cControls.max(fallback);
        if count == 0 {
            return Vec::new();
        }
        let mut v: Vec<MIXERCONTROLW> = vec![MIXERCONTROLW::default(); count as usize];
        for c in v.iter_mut() {
            c.cbStruct = std::mem::size_of::<MIXERCONTROLW>() as u32;
        }
        mlc.cControls = count;
        mlc.pamxctrl = v.as_mut_ptr();
        if mixerGetLineControlsW(obj(h), &mut mlc, 0) != 0 {
            return Vec::new();
        }
        v.iter()
            .map(|c| {
                let (value, boolean) = read_value(h, c);
                let name = c.szName; // campo packed: copia antes de referenciar
                MixerControl {
                    id: c.dwControlID,
                    ctype: c.dwControlType,
                    name: wstr(&name),
                    min: c.Bounds.Anonymous2.dwMinimum,
                    max: c.Bounds.Anonymous2.dwMaximum,
                    value,
                    boolean,
                }
            })
            .collect()
    }
}

/// Enumera todos os dispositivos de mixer com linhas e controles (READ-ONLY).
pub fn probe() -> Result<Vec<MixerDevice>, String> {
    let n = unsafe { mixerGetNumDevs() };
    let mut out = Vec::new();
    for id in 0..n as usize {
        unsafe {
            let mut caps = MIXERCAPSW::default();
            if mixerGetDevCapsW(id, &mut caps, std::mem::size_of::<MIXERCAPSW>() as u32) != 0 {
                continue;
            }
            let h = open(id)?;
            let mut lines = Vec::new();
            for li in 0..caps.cDestinations {
                let mut ml = MIXERLINEW::default();
                ml.cbStruct = std::mem::size_of::<MIXERLINEW>() as u32;
                ml.dwLineID = li;
                if mixerGetLineInfoW(obj(h), &mut ml, 2 /* MIXER_GETLINEINFOF_LINEID */) != 0 {
                    continue;
                }
                let controls = line_controls(h, li, ml.cControls);
                let lname = ml.szName;
                lines.push(MixerLine {
                    name: wstr(&lname),
                    controls,
                });
            }
            mixerClose(h);
            let dname = caps.szPname;
            out.push(MixerDevice {
                id,
                name: wstr(&dname),
                mid: caps.wMid,
                pid: caps.wPid,
                lines,
            });
        }
    }
    Ok(out)
}

/// Localiza um controle por dispositivo + ID (caminho curto para get/set).
fn find(dev: usize, ctrl: u32) -> Result<MixerDevice, String> {
    let devs = probe()?;
    devs.into_iter()
        .find(|d| d.id == dev && d.all_controls().any(|c| c.id == ctrl))
        .ok_or_else(|| format!("controle 0x{ctrl:08X} não encontrado no mixer {dev}"))
}

/// Lê um controle específico (READ-ONLY).
pub fn read_control(dev: usize, ctrl: u32) -> Result<(String, MixerControl), String> {
    let d = find(dev, ctrl)?;
    let c = d
        .all_controls()
        .find(|c| c.id == ctrl)
        .cloned()
        .ok_or_else(|| format!("controle 0x{ctrl:08X} sumiu"))?;
    Ok((d.name, c))
}

/// Escreve um controle (unsigned) e devolve o readback.
///
/// Regra do projeto: chamadores devem exigir confirmação explícita do
/// usuário antes de invocar (a CLI usa `--confirm`).
pub fn write_control(dev: usize, ctrl: u32, value: u32) -> Result<u32, String> {
    unsafe {
        let h = open(dev)?;
        let mut u = MIXERCONTROLDETAILS_UNSIGNED::default();
        u.dwValue = value;
        let mut mcd = MIXERCONTROLDETAILS {
            cbStruct: std::mem::size_of::<MIXERCONTROLDETAILS>() as u32,
            dwControlID: ctrl,
            cChannels: 1,
            ..Default::default()
        };
        mcd.cbDetails = std::mem::size_of::<MIXERCONTROLDETAILS_UNSIGNED>() as u32;
        mcd.paDetails = &mut u as *mut MIXERCONTROLDETAILS_UNSIGNED as *mut core::ffi::c_void;
        let r = mixerSetControlDetails(obj(h), &mcd, 0);
        mixerClose(h);
        if r != 0 {
            return Err(format!("mixerSetControlDetails = {r}"));
        }
    }
    read_control(dev, ctrl).map(|(_, c)| c.value.unwrap_or(u32::MAX))
}