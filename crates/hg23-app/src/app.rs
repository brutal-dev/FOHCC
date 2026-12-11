//! Estado e lógica do app HG23 Octane Control.
//!
//! [`Hg23App`] reúne: a lista de perfis (presets + do usuário), a sessão de
//! dispositivo (HID + filtro UAExt), o controle de mic (endpoints de captura
//! do Windows), a persistência em JSON e a orquestração de aplicar/reverter.
//!
//! Regra do projeto: **toda escrita no dispositivo passa por confirmação**
//! (`confirm_apply`) e é reversível (EQ via estado anterior lido do hardware;
//! 7.1/efeito/mic re-aplicando o perfil ativo anterior).

use std::path::PathBuf;

use hg23_audio::session::{ApplyReport, DeviceSession, MicTarget};
use hg23_audio::mic::{CaptureDevice, MicController};
use hg23_hid::eq::EqState;
use hg23_profile::{AudioProfile, MicProfile};

/// Páginas da navegação lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Perfis,
    Eq,
    Espacial,
    Mic,
    Config,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::Perfis,
        Page::Eq,
        Page::Espacial,
        Page::Mic,
        Page::Config,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Page::Perfis => "Perfis",
            Page::Eq => "Equalizador",
            Page::Espacial => "Espacial",
            Page::Mic => "Micrófone",
            Page::Config => "Configurações",
        }
    }
    /// Atalho Ctrl+<n> (1..5).
    pub fn shortcut(self) -> u32 {
        match self {
            Page::Perfis => 1,
            Page::Eq => 2,
            Page::Espacial => 3,
            Page::Mic => 4,
            Page::Config => 5,
        }
    }
}

/// Tipo visual de uma mensagem de status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Ok,
    Error,
}

/// Configuração persistida em disco (`config.json`).
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Config {
    version: u32,
    profiles: Vec<AudioProfile>,
    active: Option<usize>,
    mic_device: Option<String>,
}

/// Estado completo do app.
pub struct Hg23App {
    pub page: Page,
    /// Perfis salvos (presets + criados pelo usuário).
    pub profiles: Vec<AudioProfile>,
    /// Índice do perfil em edição/destaque.
    pub selected: usize,
    /// Índice do último perfil aplicado no dispositivo (para desfazer).
    pub active: Option<usize>,

    // --- dispositivo ---
    pub device: Option<DeviceSession>,
    pub device_error: Option<String>,

    // --- mic ---
    pub mic: Option<MicController>,
    pub mic_error: Option<String>,
    pub mic_devices: Vec<CaptureDevice>,
    pub mic_selected: Option<String>,

    // --- feedback ---
    pub status: String,
    pub status_kind: StatusKind,

    // --- desfazer ---
    pub last_eq_before: Option<EqState>,
    pub prev_profile: Option<AudioProfile>,
    pub can_undo: bool,

    // --- diálogos de confirmação ---
    pub confirm_apply: bool,
    pub confirm_delete: Option<usize>,
    pub confirm_reset: bool,
}

impl Hg23App {
    /// Novo app: carrega config ou usa presets; abre dispositivo + mic.
    pub fn new() -> Self {
        let mut app = Hg23App {
            page: Page::Perfis,
            profiles: Vec::new(),
            selected: 0,
            active: None,
            device: None,
            device_error: None,
            mic: None,
            mic_error: None,
            mic_devices: Vec::new(),
            mic_selected: None,
            status: String::new(),
            status_kind: StatusKind::Info,
            last_eq_before: None,
            prev_profile: None,
            can_undo: false,
            confirm_apply: false,
            confirm_delete: None,
            confirm_reset: false,
        };
        app.load_config();
        app.connect_device();
        app.refresh_mic();
        if app.profiles.is_empty() {
            app.profiles = hg23_profile::presets();
        }
        if app.selected >= app.profiles.len() {
            app.selected = 0;
        }
        app.set_status("Pronto. Selecione um perfil e clique em Aplicar.", StatusKind::Info);
        app
    }

    /// Perfil em edição (o selecionado).
    pub fn current(&self) -> &AudioProfile {
        &self.profiles[self.selected]
    }
    pub fn current_mut(&mut self) -> &mut AudioProfile {
        &mut self.profiles[self.selected]
    }

    pub fn set_status(&mut self, msg: impl Into<String>, kind: StatusKind) {
        self.status = msg.into();
        self.status_kind = kind;
    }

    // ---- persistência -----------------------------------------------------

    fn config_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))?;
        Some(base.join("hg23-control").join("config.json"))
    }

    fn load_config(&mut self) {
        let Some(path) = Self::config_path() else { return };
        let Ok(text) = std::fs::read_to_string(&path) else { return };
        match serde_json::from_str::<Config>(&text) {
            Ok(cfg) => {
                self.profiles = cfg.profiles;
                self.active = cfg.active.filter(|i| *i < self.profiles.len());
                self.selected = self.active.unwrap_or(0);
                self.mic_selected = cfg.mic_device;
            }
            Err(e) => {
                eprintln!("config.json inválida ({e}); usando presets");
            }
        }
    }

    /// Salva perfis + seleção + mic em disco.
    pub fn save_config(&mut self) {
        let Some(path) = Self::config_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let cfg = Config {
            version: hg23_profile::PROFILE_VERSION,
            profiles: self.profiles.clone(),
            active: self.active,
            mic_device: self.mic_selected.clone(),
        };
        match serde_json::to_string_pretty(&cfg) {
            Ok(text) => {
                if let Err(e) = std::fs::write(&path, text) {
                    self.set_status(format!("Falha ao salvar config: {e}"), StatusKind::Error);
                }
            }
            Err(e) => {
                self.set_status(format!("Falha ao serializar config: {e}"), StatusKind::Error);
            }
        }
    }

    // ---- dispositivo ------------------------------------------------------

    /// (Re)abre a sessão de dispositivo (HID + filtro).
    pub fn connect_device(&mut self) {
        match DeviceSession::open() {
            Ok(d) => {
                self.device = Some(d);
                self.device_error = None;
            }
            Err(e) => {
                self.device = None;
                self.device_error = Some(e.to_string());
            }
        }
    }

    /// Lê o EQ atual do hardware e traz para o perfil em edição.
    pub fn read_device_eq_into_profile(&mut self) {
        let Some(dev) = self.device.as_mut() else {
            self.set_status("Dispositivo não conectado.", StatusKind::Error);
            return;
        };
        match dev.read_eq() {
            Some(st) => {
                let p = self.current_mut();
                p.eq.enabled = st.enabled;
                for (i, b) in st.bands.iter().enumerate() {
                    p.eq.bands_db[i] = hg23_hid::eq::value_to_db(*b);
                }
                self.set_status(
                    "EQ lido do dispositivo e aplicado ao perfil em edição.",
                    StatusKind::Ok,
                );
            }
            None => self.set_status("Falha ao ler EQ do dispositivo.", StatusKind::Error),
        }
    }

    /// Confirma a aplicação: grava o perfil no dispositivo.
    pub fn apply_current(&mut self) {
        if self.device.is_none() {
            self.connect_device();
        }
        if self.device.is_none() {
            let e = self
                .device_error
                .clone()
                .unwrap_or_else(|| "desconhecido".into());
            self.set_status(format!("Dispositivo indisponível: {e}"), StatusKind::Error);
            return;
        }

        // Snapshot dos dados donos (antes de tomar emprestado o dispositivo).
        let profile = self.profiles[self.selected].clone();
        // Perfil ativo anterior (para desfazer 7.1/efeito/mic).
        self.prev_profile = self.active.and_then(|i| self.profiles.get(i).cloned());
        let mic_id = self.mic_selected.clone();

        // Monta o alvo de mic (empresta `self.mic`) e aplica (empresta
        // `self.device`) dentro de um bloco — campos disjuntos, então o
        // borrow checker permite. Ao fim do bloco os empréstimos morrem.
        let report: ApplyReport = {
            let mic_target = if profile.mic.is_some() {
                self.mic.as_ref().and_then(|m| {
                    mic_id
                        .as_deref()
                        .map(|id| MicTarget { controller: m, device_id: id })
                })
            } else {
                None
            };
            let dev = self.device.as_mut().expect("dispositivo checado acima");
            dev.apply(&profile, mic_target)
        };

        // Estado para desfazer.
        self.last_eq_before = report.eq_before;
        self.can_undo = report.eq_before.is_some();
        self.active = Some(self.selected);

        // Mensagem de status honesta.
        let mut ok = report.eq_ok;
        let mut notes = report.notes.clone();
        if let Some(v) = report.v71_ok {
            if !v {
                ok = false;
            }
        }
        if !report.fx_ok {
            ok = false;
        }
        if report.mic_ok == Some(false) {
            ok = false;
        }
        if ok {
            self.set_status(
                format!("Perfil \"{}\" aplicado no dispositivo.", profile.name),
                StatusKind::Ok,
            );
        } else {
            let mut msg = format!("Aplicação de \"{}\" com avisos:", profile.name);
            if notes.is_empty() {
                notes.push("verifique a conexão do dispositivo".into());
            }
            for n in &notes {
                msg.push_str(format!(" {n};").as_str());
            }
            self.set_status(msg, StatusKind::Error);
        }
        self.confirm_apply = false;
        self.save_config();
    }

    /// Desfaz a última aplicação: reverte EQ no hardware e re-aplica o
    /// perfil ativo anterior (7.1/efeito/mic) quando existir.
    pub fn undo_last(&mut self) {
        if !self.can_undo {
            self.set_status("Nada para desfazer.", StatusKind::Info);
            return;
        }
        // 1) EQ: reversão real no hardware.
        if let (Some(dev), Some(st)) = (self.device.as_mut(), self.last_eq_before.as_ref()) {
            let ok = dev.revert_eq(st);
            if !ok {
                self.set_status("Falha ao reverter EQ no dispositivo.", StatusKind::Error);
                return;
            }
        }
        // 2) 7.1/efeito/mic: re-aplica o perfil anterior, se houver.
        match self.prev_profile.take() {
            Some(prev) => {
                if let Some(pos) = self.profiles.iter().position(|p| p.name == prev.name) {
                    let saved_active = self.active;
                    self.active = Some(pos);
                    self.selected = pos;
                    self.apply_current();
                    self.active = saved_active;
                    self.set_status(
                        "Desfeito: EQ revertido e perfil anterior re-aplicado.",
                        StatusKind::Ok,
                    );
                } else {
                    self.set_status(
                        "EQ revertido (perfil anterior não estava na lista).",
                        StatusKind::Ok,
                    );
                }
            }
            None => {
                self.set_status(
                    "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário.",
                    StatusKind::Info,
                );
            }
        }
        self.can_undo = false;
        self.last_eq_before = None;
    }

    // ---- mic --------------------------------------------------------------

    /// Recarrega a lista de dispositivos de captura.
    pub fn refresh_mic(&mut self) {
        if self.mic.is_none() {
            match MicController::new() {
                Ok(m) => self.mic = Some(m),
                Err(e) => {
                    self.mic_error = Some(e);
                    return;
                }
            }
        }
        let Some(m) = self.mic.as_ref() else { return };
        match m.list() {
            Ok(devs) => {
                self.mic_devices = devs;
                self.mic_error = None;
                // Se não há seleção ou a selecionada sumiu, cai no default.
                let valid = self
                    .mic_selected
                    .as_deref()
                    .map(|id| self.mic_devices.iter().any(|d| d.id == id))
                    .unwrap_or(false);
                if !valid {
                    self.mic_selected = self
                        .mic_devices
                        .iter()
                        .find(|d| d.is_default)
                        .or_else(|| self.mic_devices.first())
                        .map(|d| d.id.clone());
                }
            }
            Err(e) => self.mic_error = Some(e),
        }
    }

    /// Volume/mute atuais do dispositivo de mic selecionado.
    pub fn mic_current_state(&self) -> Option<(u8, bool)> {
        let m = self.mic.as_ref()?;
        let id = self.mic_selected.as_deref()?;
        let vol = m.get_volume(id).ok()?;
        let mute = m.get_mute(id).ok()?;
        Some((vol, mute))
    }

    /// Aplica volume/mute do mic imediatamente no endpoint do Windows
    /// (sem gravar no perfil).
    pub fn apply_mic_now(&mut self, percent: u8, muted: bool) {
        let Some(m) = self.mic.as_ref() else {
            self.set_status("Controle de mic indisponível.", StatusKind::Error);
            return;
        };
        let Some(id) = self.mic_selected.as_deref() else {
            self.set_status("Selecione um dispositivo de captura.", StatusKind::Error);
            return;
        };
        let mut errs = Vec::new();
        if let Err(e) = m.set_volume(id, percent) {
            errs.push(format!("volume: {e}"));
        }
        if let Err(e) = m.set_mute(id, muted) {
            errs.push(format!("mute: {e}"));
        }
        if errs.is_empty() {
            self.set_status("Micrófone ajustado.", StatusKind::Ok);
        } else {
            self.set_status(format!("Falha ao ajustar mic — {}", errs.join("; ")), StatusKind::Error);
        }
    }

    // ---- gestão de perfis -------------------------------------------------

    pub fn add_profile(&mut self, name: String) {
        self.profiles.push(AudioProfile::new(name));
        self.selected = self.profiles.len() - 1;
        self.save_config();
        self.set_status("Perfil criado.", StatusKind::Ok);
    }

    pub fn duplicate_current(&mut self) {
        let mut p = self.current().clone();
        p.name = format!("{} (cópia)", p.name);
        self.profiles.push(p);
        self.selected = self.profiles.len() - 1;
        self.save_config();
    }

    pub fn delete_profile(&mut self, idx: usize) {
        if self.profiles.len() <= 1 {
            self.set_status("É preciso manter ao menos um perfil.", StatusKind::Error);
            return;
        }
        self.profiles.remove(idx);
        if self.selected >= self.profiles.len() {
            self.selected = self.profiles.len() - 1;
        }
        if self.active == Some(idx) {
            self.active = None;
        }
        self.save_config();
        self.set_status("Perfil excluído.", StatusKind::Ok);
    }

    /// Restaura os presets de fábrica (substitui a lista atual).
    pub fn reset_to_defaults(&mut self) {
        self.profiles = hg23_profile::presets();
        self.selected = 0;
        self.active = None;
        self.can_undo = false;
        self.last_eq_before = None;
        self.save_config();
        self.set_status("Perfis restaurados para o padrão de fábrica.", StatusKind::Ok);
    }

    /// Importa perfis de um arquivo JSON (perfil simples ou envelope).
    pub fn import_profiles(&mut self, path: &str) {
        match std::fs::read_to_string(path) {
            Ok(text) => match AudioProfile::import_list(&text) {
                Ok(mut list) => {
                    if list.is_empty() {
                        self.set_status("Nenhum perfil no arquivo.", StatusKind::Error);
                        return;
                    }
                    for p in list.iter_mut() {
                        p.clamp();
                    }
                    let n = list.len();
                    self.profiles.append(&mut list);
                    self.selected = self.profiles.len().saturating_sub(n);
                    self.save_config();
                    self.set_status(format!("{n} perfil(is) importado(s)."), StatusKind::Ok);
                }
                Err(e) => self.set_status(format!("JSON inválido: {e}"), StatusKind::Error),
            },
            Err(e) => self.set_status(format!("Falha ao ler arquivo: {e}"), StatusKind::Error),
        }
    }

    /// Exporta todos os perfis para um arquivo JSON (envelope).
    pub fn export_profiles(&mut self, path: &str) {
        match AudioProfile::export_list(&self.profiles) {
            Ok(text) => match std::fs::write(path, text) {
                Ok(()) => self.set_status(format!("Exportado para {path}"), StatusKind::Ok),
                Err(e) => self.set_status(format!("Falha ao gravar: {e}"), StatusKind::Error),
            },
            Err(e) => self.set_status(format!("Falha ao serializar: {e}"), StatusKind::Error),
        }
    }

    /// Garante que o perfil em edição tenha uma config de mic.
    pub fn ensure_mic_in_profile(&mut self) -> &mut MicProfile {
        let p = self.current_mut();
        p.mic.get_or_insert(MicProfile {
            percent: 80,
            muted: false,
        })
    }
}
