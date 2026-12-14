//! Perfis de áudio do Fantech HG23 Octane — modelo JSON + presets.
//!
//! Um perfil captura tudo que o rebuild controla:
//! - **EQ** de 5 bandas (60/300/1200/3600/12000 Hz) em dB — processado no
//!   firmware do headset via HID (offsets 0x120-0x129, ver `hg23-hid::eq`);
//! - **Virtual 7.1** — via filtro UAExt (cmd 0x0002);
//! - **Effect mode** (reverb ambiental) — via filtro UAExt (cmd 0x0208):
//!   0=None 1=Theater 2=Bathroom 3=Livingroom 4=StoneGallery;
//! - **Mic** — percentual/mute via endpoint de captura do Windows (lado
//!   software, reversível); `None` = não mexer no mic ao aplicar.
//!
//! Os ganhos são gravados em **dB** (legível/editável); a conversão para o
//! valor de ganho do dispositivo (escala geométrica 1024·10^(dB/20)) fica no
//! crate `hg23-hid` (`eq::db_to_value`).
//!
//! RGB: omitido de propósito — verificado empiricamente em 2026-12-10 que os
//! LEDs deste firmware não são controláveis por software (espaço de
//! registradores MCU vazio, inclusive para a DLL oficial).

use serde::{Deserialize, Serialize};

/// Versão do formato de perfil (para migrações futuras).
pub const PROFILE_VERSION: u32 = 1;

/// Número de bandas de EQ (UI oficial: 5).
pub const BAND_COUNT: usize = 5;

/// Frequências nominais das bandas (UI oficial, Hz).
pub const BAND_HZ: [u32; BAND_COUNT] = [60, 300, 1200, 3600, 12000];

/// Rótulos das bandas para a UI.
pub const BAND_LABELS: [&str; BAND_COUNT] = ["60 Hz", "300 Hz", "1.2 kHz", "3.6 kHz", "12 kHz"];

/// Faixa útil de ganho em dB (constante máx da SDK = 20·log10(4095/1024)).
pub const DB_MIN: f32 = -12.0;
pub const DB_MAX: f32 = 12.0;

/// Modos de efeito ambiental (UI oficial).
pub const EFFECT_NAMES: [&str; 5] = ["Nenhum", "Teatro", "Banheiro", "Sala de Estar", "Galeria de Pedra"];
pub const EFFECT_NONE: u8 = 0;

/// EQ: enable + ganhos por banda em dB.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EqProfile {
    pub enabled: bool,
    /// Ganhos em dB (índice 0..4 = 60 Hz..12 kHz), limitados a ±12.
    pub bands_db: [f32; BAND_COUNT],
}

/// Virtual 7.1 (apenas on/off na v1; parâmetros de posição ficam p/ v2).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Virtual71Profile {
    pub enabled: bool,
}

/// Mic (lado Windows — endpoint de captura).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MicProfile {
    /// Volume de captura 0-100 (%).
    pub percent: u8,
    pub muted: bool,
}

/// Perfil de áudio completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioProfile {
    pub name: String,
    pub version: u32,
    pub eq: EqProfile,
    pub virtual71: Virtual71Profile,
    /// Processamento espacial 3D (toggle "3D on" da UI oficial; bit 4 de
    /// 0x129 + bit 7 de 0x18a no firmware, ver `hg23_hid::spatial3d`).
    #[serde(default)]
    pub three_d: bool,
    pub effect_mode: u8,
    /// `None` = o perfil não toca no mic ao ser aplicado.
    pub mic: Option<MicProfile>,
    /// Nome de processo (exe, ex.: `cs2.exe`) que seleciona este perfil
    /// automaticamente quando entra em primeiro plano (roadmap v1.1).
    /// `None` = perfil não associado a nenhum programa.
    #[serde(default)]
    pub program: Option<String>,
}

impl AudioProfile {
    /// Novo perfil com nome e defaults neutros (EQ desligado, flat).
    pub fn new(name: impl Into<String>) -> Self {
        AudioProfile {
            name: name.into(),
            version: PROFILE_VERSION,
            eq: EqProfile {
                enabled: false,
                bands_db: [0.0; BAND_COUNT],
            },
            virtual71: Virtual71Profile { enabled: false },
            three_d: false,
            effect_mode: EFFECT_NONE,
            mic: None,
            program: None,
        }
    }

    /// Limita os ganhos à faixa útil do dispositivo (±12 dB).
    pub fn clamp(&mut self) {
        for b in self.eq.bands_db.iter_mut() {
            *b = b.clamp(DB_MIN, DB_MAX);
        }
        if self.effect_mode > 4 {
            self.effect_mode = 4;
        }
        if let Some(m) = self.mic.as_mut() {
            if m.percent > 100 {
                m.percent = 100;
            }
        }
    }

    /// Serializa para JSON legível (pretty).
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Carrega de JSON (aceita arquivos de perfil simples ou a envelope
    /// `{"profiles": [...]}` exportada em lote).
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    /// Exporta uma lista de perfis num envelope estável.
    pub fn export_list(profiles: &[AudioProfile]) -> Result<String, serde_json::Error> {
        #[derive(Serialize)]
        struct Envelope<'a> {
            hg23_profiles: u32,
            profiles: &'a [AudioProfile],
        }
        serde_json::to_string_pretty(&Envelope {
            hg23_profiles: PROFILE_VERSION,
            profiles,
        })
    }

    /// Importa perfis de um JSON (perfil simples ou envelope de lista).
    pub fn import_list(s: &str) -> Result<Vec<AudioProfile>, serde_json::Error> {
        #[derive(Deserialize)]
        struct Envelope {
            profiles: Vec<AudioProfile>,
        }
        // tenta envelope primeiro; cai para perfil simples
        if let Ok(env) = serde_json::from_str::<Envelope>(s) {
            return Ok(env.profiles);
        }
        Ok(vec![serde_json::from_str::<AudioProfile>(s)?])
    }
}

/// Perfis embutidos (pontos de partida editáveis pelo usuário na UI).
///
/// Valores verificados contra o consenso online (2026-12-10 — fontes e
/// racional completos em `docs/PRESET_VERIFICATION.md`), respeitando o
/// hardware do HG23 Octane: EQ de 5 bandas (60/300/1200/3600/12000 Hz,
/// ±12 dB), drivers de 50 mm (20 Hz–20 kHz), surround virtual 7.1 e mic
/// omni. Regra geral do consenso: **uma só espacialização por uso** (não
/// empilhar 7.1 + 3D + reverb) e **estéreo para jogo competitivo**.
///
/// Racional de cada curva:
/// - **FPS Competitivo**: consenso competitivo corta graves (<250 Hz, onde
///   moram explosões/rumble que mascaram passos) e levanta presença
///   1–4 kHz (textura/ataque dos passos); acima de 8 kHz flat (fadiga).
///   Estéreo puro (7.1 OFF): o consenso de competitive FPS desliga surround
///   virtual (smearing de cues temporais); 3D/reverb OFF (evitar empilhar
///   processamento espacial).
/// - **Cinema**: curva em V (impacto de graves + ar) com presença de diálogo
///   em 1.2 kHz; 7.1 LIGADO (imersão cinematográfica — consenso favorece
///   espacialização para conteúdo narrativo); reverb Teatro como camada de
///   sala; 3D OFF (não empilhar com 7.1).
/// - **Música**: sorriso suave (V leve — consenso Harman-ish: graves e ar
///   acima, médios retos); estéreo puro (surround virtual degrada música).
/// - **Voz/Chamadas**: corte de rumble (<300 Hz) + presença vocal 1.2/3.6 kHz
///   em passos pequenos (passos de 1 dB, consenso anti-harsh); mic em 85%
///   (headroom contra clipping em chat).
/// - **Streaming**: levemente aquecido (graves + warmth para gameplay) com
///   agudos controlados (playback do stream em caixas/earbuds varia).
pub fn presets() -> Vec<AudioProfile> {
    let mut fps = AudioProfile::new("FPS Competitivo");
    fps.eq = EqProfile {
        enabled: true,
        bands_db: [-5.0, -1.0, 3.0, 5.0, 1.0],
    };
    fps.virtual71 = Virtual71Profile { enabled: false };

    let mut cinema = AudioProfile::new("Cinema");
    cinema.eq = EqProfile {
        enabled: true,
        bands_db: [4.0, 1.0, 2.0, 2.0, 4.0],
    };
    cinema.virtual71 = Virtual71Profile { enabled: true };
    cinema.effect_mode = 1; // Teatro

    let mut musica = AudioProfile::new("Música");
    musica.eq = EqProfile {
        enabled: true,
        bands_db: [4.0, 0.0, 0.0, 1.0, 3.0],
    };

    let mut voz = AudioProfile::new("Voz / Chamadas");
    voz.eq = EqProfile {
        enabled: true,
        bands_db: [-4.0, -1.0, 3.0, 4.0, 0.0],
    };
    voz.mic = Some(MicProfile {
        percent: 85,
        muted: false,
    });

    let mut streaming = AudioProfile::new("Streaming");
    streaming.eq = EqProfile {
        enabled: true,
        bands_db: [3.0, 0.0, 0.0, 1.0, 1.0],
    };

    vec![fps, cinema, musica, voz, streaming]
}

/// Perfil "padrão de fábrica" (botão restaurar padrão): EQ desligado com
/// bandas flat, 7.1 off, efeito Nenhum, mic intocado.
pub fn factory_default() -> AudioProfile {
    AudioProfile::new("Padrão")
}

/// Chave de uso prático (frase pt-BR, usada como chave i18n) do preset
/// embutido ao qual `name` se refere (normalizado: trim + lowercase, com
/// aliases razoáveis — ex.: "FPS" para "FPS Competitivo"). `None` = o
/// perfil não é preset conhecido (criado ou importado pelo usuário); a UI
/// o descreve como "Perfil customizado" (pedido do usuário, 2026-12-14).
pub fn preset_key(name: &str) -> Option<&'static str> {
    match name.trim().to_lowercase().as_str() {
        "fps" | "fps competitivo" => Some(
            "Competitive shooters: footsteps and directional cues in focus.",
        ),
        "cinema" => Some("Movies and series: impact, present dialogue, and immersion."),
        "musica" | "música" | "music" => Some("Music: natural balance with soft lows and air."),
        "voz" | "voz / chamadas" | "voice" | "calls" => {
            Some("Calls and chat: clear voice and reduced background.")
        }
        "streaming" | "stream" | "live" => {
            Some("Lives and recordings: warm gameplay, controlled highs.")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip() {
        let p = presets().into_iter().next().unwrap();
        let s = p.to_json().unwrap();
        let q = AudioProfile::from_json(&s).unwrap();
        assert_eq!(p, q);
    }

    #[test]
    fn export_import_list_round_trip() {
        let list = presets();
        let s = AudioProfile::export_list(&list).unwrap();
        let back = AudioProfile::import_list(&s).unwrap();
        assert_eq!(list.len(), back.len());
        for (a, b) in list.iter().zip(back.iter()) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn import_single_profile_also_works() {
        let p = factory_default();
        let s = p.to_json().unwrap();
        let back = AudioProfile::import_list(&s).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0], p);
    }

    #[test]
    fn clamp_respects_limits() {
        let mut p = AudioProfile::new("x");
        p.eq.bands_db = [99.0, -99.0, 0.0, 13.0, -13.0];
        p.effect_mode = 9;
        p.clamp();
        assert_eq!(p.eq.bands_db, [12.0, -12.0, 0.0, 12.0, -12.0]);
        assert_eq!(p.effect_mode, 4);
    }

    #[test]
    fn preset_key_matches_aliases_and_rejects_custom() {
        assert!(preset_key("FPS").is_some());
        assert!(preset_key("fps competitivo").is_some());
        assert!(preset_key("Cinema").is_some());
        assert!(preset_key("Música").is_some());
        assert!(preset_key("  VOZ / CHAMADAS ").is_some());
        assert!(preset_key("Streaming").is_some());
        assert!(preset_key("Meu perfil").is_none());
        assert!(preset_key("").is_none());
    }

    #[test]
    fn presets_have_sane_values() {
        for p in presets() {
            assert!(p.eq.bands_db.iter().all(|b| (-12.0..=12.0).contains(b)));
            assert!(p.effect_mode <= 4);
        }
    }
}