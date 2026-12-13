//! Camada de aplicação de áudio do Fantech HG23 Octane.
//!
//! - [`mic`]: controle do microfone via endpoints de captura do Windows
//!   (MMDevice API — mesmo caminho do SDK oficial; 100% reversível);
//! - [`mixer`]: caminho winmm/mixer USB do oficial (Gain/Mute/Boost);
//!   probe READ-ONLY + get/set com confirmação explícita;
//! - [`session`]: [`DeviceSession`](session::DeviceSession) — sessão HID +
//!   filtro UAExt e a orquestração [`apply`](session::DeviceSession::apply)
//!   de perfis com relatório e capacidade de reversão.
//!
//! RGB: ausente de propósito — os LEDs deste firmware não são controláveis
//! por software (verificação empírica de 2026-12-10, ver
//! `docs/EMPIRICAL_VERIFICATION.md`); a Etapa 4 do plano foi omitida.

pub mod mic;
pub mod mixer;
pub mod session;

pub use mic::{CaptureDevice, MicController};
pub use mixer::{MixerControl, MixerDevice};
pub use session::{ApplyReport, ApplyScope, DeviceSession, MicTarget};