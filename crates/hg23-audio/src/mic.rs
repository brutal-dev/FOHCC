//! Controle de mic via endpoints de captura do Windows (MMDevice API) —
//! a mesma família de API que o SDK oficial usa (CLSID_MMDeviceEnumerator +
//! IAudioEndpointVolume). Tudo aqui é reversível no lado do software
//! (volume/mute do endpoint de captura); nenhum registrador do headset é
//! tocado.
//!
//! A UI precisa saber QUAL dispositivo de captura é o mic do HG23: a
//! enumeration traz `id` (sempre disponível) e `name` (friendly name via
//! property store — opcional, degrada para o id se indisponível).
//!
//! Assinaturas conferidas contra o código-fonte do crate `windows` 0.62.2.

use windows::core::{GUID, Result as WinResult};
use windows::Win32::Foundation::{PROPERTYKEY, RPC_E_CHANGED_MODE};
use windows::Win32::Media::Audio::{IMMDevice, IMMDeviceCollection, IMMDeviceEnumerator, EDataFlow, ERole};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoInitializeEx, COINIT_APARTMENTTHREADED, STGM_READ};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows::Win32::System::Variant::{VT_BSTR, VT_LPWSTR};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;

/// CLSID_MMDeviceEnumerator {BCDE0395-E52F-467C-8E3D-C4579291692E}.
const CLSID_MM_DEVICE_ENUMERATOR: GUID = GUID {
    data1: 0xBCDE_0395,
    data2: 0xE52F,
    data3: 0x467C,
    data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
};

/// PKEY_DeviceInterface_FriendlyName {026E516E-B814-414B-83CD-8BC68FD2057A}, 2.
/// (fallback — NÃO existe no store dos endpoints de áudio deste sistema.)
const PKEY_DEVICE_INTERFACE_FRIENDLY_NAME: GUID = GUID {
    data1: 0x026E_516E,
    data2: 0xB814,
    data3: 0x414B,
    data4: [0x83, 0xCD, 0x8B, 0xC6, 0x8F, 0xD2, 0x05, 0x7A],
};
const PKEY_FRIENDLY_NAME_PID: u32 = 2;

/// PKEY_AudioEndPoint_Interface / PKEY_Device_DeviceDescription
/// {A45C254E-DF1C-4EFD-8020-67D146A850E0}, 2 — descrição do dispositivo
/// ("Microphone"). É a família de property keys que o SDK oficial usa;
/// verificada empiricamente em 2026-12-10 (o fallback acima devolve
/// VT_EMPTY nos endpoints de áudio deste sistema).
const PKEY_AUDIO_ENDPOINT_NAME: GUID = GUID {
    data1: 0xA45C_254E,
    data2: 0xDF1C,
    data3: 0x4EFD,
    data4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
};
const PKEY_AUDIO_ENDPOINT_NAME_PID: u32 = 2;

/// Conjunto de propriedades do endpoint de áudio {B3F8FA53-0004-438E-9003-
/// 51A46E139BFC}, 2 — caminho da interface de dispositivo
/// ("{1}.USB\VID_0C76&PID_1612&MI_00\..."); base do match do headset
/// (mesma ideia do `\\?\USB#VID_%04X&PID_%04X` da DLL oficial).
/// Verificado empiricamente em 2026-12-10.
const PKEY_INTERFACE_PATH: GUID = GUID {
    data1: 0xB3F8_FA53,
    data2: 0x0004,
    data3: 0x438E,
    data4: [0x90, 0x03, 0x51, 0xA4, 0x6E, 0x13, 0x9B, 0xFC],
};
const PKEY_INTERFACE_PATH_PID: u32 = 2;

/// eCapture (EDataFlow).
const DATA_FLOW_CAPTURE: EDataFlow = EDataFlow(1);
/// eMultimedia (ERole) — papel do endpoint default.
const ROLE_MULTIMEDIA: ERole = ERole(1);

/// Um dispositivo de captura — endpoint de gravação de áudio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureDevice {
    /// ID do endpoint (estável entre sessões).
    pub id: String,
    /// Friendly name (quando o property store responde).
    pub name: Option<String>,
    /// É o dispositivo de captura default do sistema.
    pub is_default: bool,
    /// Número de canais do endpoint (0 se indisponível).
    pub channels: u32,
    /// Caminho da interface de dispositivo (contém o VID/PID USB, ex.
    /// "{1}.USB\VID_0C76&PID_1612&MI_00\..."); None se indisponível.
    pub interface_path: Option<String>,
}

impl CaptureDevice {
    /// Este endpoint pertence ao headset HG23 (match do VID/PID USB no
    /// caminho da interface)?
    pub fn is_headset(&self) -> bool {
        self.interface_path.as_deref().is_some_and(|p| {
            p.contains(&format!("VID_{:04X}", hg23_hid::VID))
                && p.contains(&format!("PID_{:04X}", hg23_hid::PID))
        })
    }

    /// Rótulo para exibição na UI (name cai para id truncado).
    pub fn label(&self) -> String {
        match &self.name {
            Some(n) if !n.is_empty() => n.clone(),
            _ => {
                let s: String = self.id.chars().take(48).collect();
                if s.len() < self.id.len() {
                    format!("{s}…")
                } else {
                    s
                }
            }
        }
    }
}

/// Guard de inicialização COM (thread do UI). Tolerante a
/// `RPC_E_CHANGED_MODE` (alguns hosts já inicializam o COM).
pub struct ComGuard {
    initialized: bool,
}

impl ComGuard {
    pub fn new() -> WinResult<ComGuard> {
        // SAFETY: CoInitializeEx com parâmetros padrão; o guard mantém a
        // inicialização até o drop.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        match hr.ok() {
            Ok(()) => Ok(ComGuard { initialized: true }),
            Err(e) if e.code() == RPC_E_CHANGED_MODE => {
                // COM já inicializado nesta thread com outro modelo — ok.
                Ok(ComGuard { initialized: false })
            }
            Err(e) => Err(e),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: só liberamos o que inicializamos.
            unsafe { windows::Win32::System::Com::CoUninitialize() };
        }
    }
}

/// Controller de mic: enumera endpoints de captura e ajusta volume/mute.
pub struct MicController {
    _com: ComGuard,
}

impl MicController {
    pub fn new() -> Result<MicController, String> {
        ComGuard::new()
            .map(|com| MicController { _com: com })
            .map_err(|e| e.to_string())
    }

    fn enumerator(&self) -> WinResult<IMMDeviceEnumerator> {
        // SAFETY: CoCreateInstance com CLSID válido; sem aggregate; T
        // inferido pelo tipo de retorno.
        unsafe { CoCreateInstance(&CLSID_MM_DEVICE_ENUMERATOR, None, CLSCTX_ALL) }
    }

    /// Endpoint de captura do headset HG23 (match VID/PID no caminho da
    /// interface), se presente.
    pub fn find_headset(&self) -> Result<Option<CaptureDevice>, String> {
        Ok(self.list()?.into_iter().find(|d| d.is_headset()))
    }

    /// Lista todos os endpoints de captura ativos.
    pub fn list(&self) -> Result<Vec<CaptureDevice>, String> {
        let en = self.enumerator().map_err(|e| e.to_string())?;
        // SAFETY: chamada COM com máscara de estado válida.
        let coll: IMMDeviceCollection =
            unsafe { en.EnumAudioEndpoints(DATA_FLOW_CAPTURE, windows::Win32::Media::Audio::DEVICE_STATE_ACTIVE) }
                .map_err(|e| e.to_string())?;
        let default_id = self.default_capture_id().ok().flatten();
        let mut out = Vec::new();
        // SAFETY: iteração do collection COM.
        unsafe {
            let count = coll.GetCount().map_err(|e| e.to_string())?;
            for i in 0..count {
                let Ok(dev) = coll.Item(i) else { continue };
                let id = Self::id_of(&dev).unwrap_or_default();
                let name = Self::friendly_name(&dev);
                let channels = Self::channel_count(&dev);
                out.push(CaptureDevice {
                    is_default: default_id.as_deref() == Some(id.as_str()),
                    id,
                    name,
                    channels,
                    interface_path: Self::interface_path(&dev),
                });
            }
        }
        Ok(out)
    }

    /// Endpoint de captura default (papel eMultimedia), se houver.
    fn default_capture_id(&self) -> Result<Option<String>, String> {
        let en = self.enumerator().map_err(|e| e.to_string())?;
        // SAFETY: chamada COM; sem dispositivo default o COM retorna
        // erro (tratado como "nenhum").
        let dev = match unsafe { en.GetDefaultAudioEndpoint(DATA_FLOW_CAPTURE, ROLE_MULTIMEDIA) } {
            Ok(d) => d,
            Err(_) => return Ok(None),
        };
        Ok(Self::id_of(&dev))
    }

    /// ID de um dispositivo de captura (None se indisponível).
    fn id_of(dev: &IMMDevice) -> Option<String> {
        // SAFETY: PWSTR lido via GetId e convertido para String.
        unsafe { dev.GetId().ok().and_then(|p| p.to_string().ok()) }
    }

    /// Lê uma propriedade de string do property store do endpoint
    /// (VT_BSTR ou VT_LPWSTR — o store dos endpoints de áudio devolve
    /// REG_SZ como VT_LPWSTR; verificado ao vivo em 2026-12-10).
    fn get_string_prop(dev: &IMMDevice, fmtid: GUID, pid: u32) -> Option<String> {
        // SAFETY: OpenPropertyStore com STGM_READ; property key estático;
        // PROPVARIANT limpo em seguida (PropVariantClear).
        unsafe {
            let store: IPropertyStore = dev.OpenPropertyStore(STGM_READ).ok()?;
            let key = PROPERTYKEY { fmtid, pid };
            let mut pv: PROPVARIANT = store.GetValue(&key).ok()?;
            let vt = pv.Anonymous.Anonymous.vt;
            let out = match vt {
                v if v == VT_BSTR => {
                    let p = pv.Anonymous.Anonymous.Anonymous.bstrVal.as_ptr();
                    if p.is_null() {
                        None
                    } else {
                        // BSTR: comprimento (i32) imediatamente antes dos dados.
                        let len = (*(p.cast::<i32>().offset(-1))) as usize;
                        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)))
                    }
                }
                v if v == VT_LPWSTR => {
                    let p = pv.Anonymous.Anonymous.Anonymous.pwszVal.0;
                    if p.is_null() {
                        None
                    } else {
                        // wide NUL-terminated.
                        let mut len = 0isize;
                        while *p.offset(len) != 0 {
                            len += 1;
                        }
                        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len as usize)))
                    }
                }
                _ => None,
            };
            let _ = PropVariantClear(&mut pv);
            out.filter(|s| !s.is_empty())
        }
    }

    /// Friendly name do endpoint (None se indisponível).
    fn friendly_name(dev: &IMMDevice) -> Option<String> {
        Self::get_string_prop(dev, PKEY_AUDIO_ENDPOINT_NAME, PKEY_AUDIO_ENDPOINT_NAME_PID)
            .or_else(|| Self::get_string_prop(dev, PKEY_DEVICE_INTERFACE_FRIENDLY_NAME, PKEY_FRIENDLY_NAME_PID))
    }

    /// Caminho da interface de dispositivo (contém o VID/PID USB).
    fn interface_path(dev: &IMMDevice) -> Option<String> {
        Self::get_string_prop(dev, PKEY_INTERFACE_PATH, PKEY_INTERFACE_PATH_PID)
    }

    /// Abre o IAudioEndpointVolume de um endpoint (via Activate + IID).
    fn endpoint_volume(dev: &IMMDevice) -> Result<IAudioEndpointVolume, String> {
        // SAFETY: Activate é genérico sobre a interface (o IID vem de
        // T::IID); params de ativação nulos.
        unsafe {
            dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                .map_err(|e| e.to_string())
        }
    }

    fn channel_count(dev: &IMMDevice) -> u32 {
        // SAFETY: interface ativada acima.
        unsafe { Self::endpoint_volume(dev).ok().and_then(|v| v.GetChannelCount().ok()).unwrap_or(0) }
    }

    /// Localiza o endpoint de captura pelo id e abre seu volume.
    fn volume_for(&self, device_id: &str) -> Result<IAudioEndpointVolume, String> {
        let en = self.enumerator().map_err(|e| e.to_string())?;
        // SAFETY: enumeração + comparação de ids + Activate.
        let coll: IMMDeviceCollection =
            unsafe { en.EnumAudioEndpoints(DATA_FLOW_CAPTURE, windows::Win32::Media::Audio::DEVICE_STATE_ACTIVE) }
                .map_err(|e| e.to_string())?;
        let count = unsafe { coll.GetCount() }.map_err(|e| e.to_string())?;
        for i in 0..count {
            // SAFETY: item do collection.
            let d = unsafe { coll.Item(i) }.map_err(|e| e.to_string())?;
            if Self::id_of(&d).as_deref() == Some(device_id) {
                return Self::endpoint_volume(&d);
            }
        }
        Err(format!("endpoint de captura não encontrado: {device_id}"))
    }

    /// Volume (0-100%) de um endpoint de captura.
    pub fn get_volume(&self, device_id: &str) -> Result<u8, String> {
        let v = self.volume_for(device_id)?;
        // SAFETY: interface ativa.
        let scalar = unsafe { v.GetMasterVolumeLevelScalar() }.map_err(|e| e.to_string())?;
        Ok((scalar * 100.0).round().clamp(0.0, 100.0) as u8)
    }

    /// Define o volume (0-100%) de um endpoint de captura.
    pub fn set_volume(&self, device_id: &str, percent: u8) -> Result<(), String> {
        let v = self.volume_for(device_id)?;
        let scalar = (percent.min(100) as f32) / 100.0;
        // SAFETY: interface ativa; GUID de evento nulo (sem notificação).
        unsafe { v.SetMasterVolumeLevelScalar(scalar, std::ptr::null()) }.map_err(|e| e.to_string())
    }

    /// Estado de mute.
    pub fn get_mute(&self, device_id: &str) -> Result<bool, String> {
        let v = self.volume_for(device_id)?;
        // SAFETY: interface ativa; BOOL -> bool.
        let m = unsafe { v.GetMute() }.map_err(|e| e.to_string())?;
        Ok(m.as_bool())
    }

    /// Liga/desliga o mute.
    pub fn set_mute(&self, device_id: &str, muted: bool) -> Result<(), String> {
        let v = self.volume_for(device_id)?;
        // SAFETY: interface ativa; GUID de evento nulo.
        unsafe { v.SetMute(muted, std::ptr::null()) }.map_err(|e| e.to_string())
    }
}