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

use hg23_audio::session::{ApplyReport, ApplyScope, DeviceSession, MicTarget};
use hg23_audio::mic::{CaptureDevice, MicController};
use hg23_hid::eq::EqState;
use hg23_profile::{AudioProfile, MicProfile};

use crate::filter_diag::{FilterHint, categorize, service_state, text as filter_hint_text};
use crate::i18n::{tr, Lang};
use crate::tf;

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
    pub fn label(self, lang: Lang) -> &'static str {
        let pt = match self {
            Page::Perfis => "Perfis",
            Page::Eq => "Equalizador",
            Page::Espacial => "Espacial",
            Page::Mic => "Microfone",
            Page::Config => "Configurações",
        };
        tr(lang, pt)
    }
    /// Índice na navegação (para persistência em config).
    pub fn index(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
    pub fn from_index(i: usize) -> Page {
        Page::ALL[i.min(Page::ALL.len() - 1)]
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
    /// Sucesso parcial: o que dava para gravar foi gravado; avisos
    /// (ex.: filtro UAExt ausente pulou 7.1/efeito) acompanham a mensagem.
    Warning,
    Error,
}

/// Classifica um relatório de aplicação: `(falhou, tem_avisos)`.
///
/// Falha = alguma escrita **tentada** perdeu (EQ/3D via HID, 7.1/efeito via
/// filtro, mic no Windows). Itens **pulados** — filtro UAExt ausente, mic não
/// pedido — não são falha: viram só avisos, e o perfil continua aplicado e
/// ativo.
fn classify_apply(rep: &ApplyReport) -> (bool, bool) {
    let failed = !rep.eq_ok
        || !rep.three_d_ok
        || rep.v71_ok == Some(false)
        || rep.fx_ok == Some(false)
        || rep.mic_ok == Some(false);
    (failed, !rep.notes.is_empty())
}

/// Hint padrão exibido na status bar ao entrar em cada página (design v1).
fn page_hint(p: Page) -> &'static str {
    match p {
        Page::Perfis => "Pronto. Selecione um perfil e clique em Aplicar.",
        Page::Eq => "Pronto. Ajuste as bandas e clique em Aplicar.",
        Page::Espacial => "Pronto. Ajuste e clique em Aplicar.",
        Page::Mic => "Pronto. Ajuste e clique em Aplicar.",
        Page::Config => "Pronto.",
    }
}

/// Configuração persistida em disco (`config.json`).
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Config {
    version: u32,
    profiles: Vec<AudioProfile>,
    active: Option<usize>,
    mic_device: Option<String>,
    #[serde(default)]
    lang: Lang,
    /// Página ativa na última sessão (o app reabre nela).
    #[serde(default)]
    page: u8,
    /// Tema visual (dark/light do redesign v1).
    #[serde(default)]
    theme: crate::theme::Theme,
    /// Minimizar na bandeja ao fechar (comportamento S5; default ligado).
    #[serde(default = "default_minimize_on_close")]
    minimize_on_close: bool,
    /// Iniciar com o sistema (chave Run de HKCU; default desligado).
    #[serde(default)]
    start_with_system: bool,
}

fn default_minimize_on_close() -> bool {
    true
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
    /// Diagnóstico do filtro UAExt quando indisponível (banner/warning
    /// trazem o hint acionável em vez do erro cru).
    pub filter_hint: FilterHint,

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
    /// Aplicação pendente de confirmação + escopo de escrita (a página de
    /// origem decide: EQ grava só EQ/3D; as demais gravam o perfil completo).
    pub confirm_apply: Option<ApplyScope>,
    pub confirm_delete: Option<usize>,
    pub confirm_reset: bool,
    /// Diálogo "Sobre" aberto (menu da topbar).
    pub show_about: bool,
    /// Corpo "Detalhes técnicos" expandido (toggle quiet em S4).
    pub tech_details_open: bool,

    // --- otimizações de operação ---
    /// O CAPTAIN Audio 7.1 oficial está em execução (write gate + disputa de estados).
    pub captain_running: bool,
    /// Presença do dispositivo no poll anterior (edge de reconexão).
    pub device_was_present: bool,
    /// Próximo instante permitido de retry de conexão (backoff).
    pub retry_at: std::time::Instant,
    /// Estágio do backoff de conexão (0..=4 → 2/4/8/16/32 s).
    pub retry_stage: u32,
    /// Dispositivo reconectado: oferecer reaplicação do perfil ativo.
    pub confirm_reapply: bool,
    /// Nome do perfil ativo a reaplicar (texto do diálogo).
    pub reapply_name: String,
    /// Throttle do poll de operação (2 s).
    pub next_poll: std::time::Instant,
    /// Idioma da UI (10 línguas; pt-BR padrão).
    pub lang: Lang,
    /// Tema visual (dark/light; persistido em config).
    pub theme: crate::theme::Theme,
    /// Minimizar na bandeja ao fechar (switch S5; persistido em config).
    pub minimize_on_close: bool,
    /// Iniciar com o sistema (switch S5; chave Run de HKCU).
    pub start_with_system: bool,
    /// Processo (exe) em primeiro plano no poll anterior (edge de associação).
    pub last_fg_proc: Option<String>,
    /// Hotkeys globais Ctrl+Alt+1..5: receptor da thread dedicada.
    pub hotkey_rx: Option<std::sync::mpsc::Receiver<usize>>,
    /// Fila de eventos do ícone de bandeja (Open/Save/Exit).
    pub tray_rx: Option<std::sync::mpsc::Receiver<crate::tray::TrayEvent>>,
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
            filter_hint: FilterHint::Available,
            mic: None,
            mic_error: None,
            mic_devices: Vec::new(),
            mic_selected: None,
            status: String::new(),
            status_kind: StatusKind::Info,
            last_eq_before: None,
            prev_profile: None,
            can_undo: false,
            confirm_apply: None,
            confirm_delete: None,
            confirm_reset: false,
            show_about: false,
            tech_details_open: false,
            captain_running: false,
            device_was_present: false,
            retry_at: std::time::Instant::now(),
            retry_stage: 0,
            confirm_reapply: false,
            reapply_name: String::new(),
            next_poll: std::time::Instant::now(),
            lang: Lang::Pt,
            theme: crate::theme::Theme::Dark,
            minimize_on_close: true,
            start_with_system: false,
            last_fg_proc: None,
            hotkey_rx: crate::hotkeys::spawn(),
            tray_rx: None,
        };
        app.load_config();
        // Comportamento de fechamento desde o início (hook Win32).
        crate::win_close::set_minimize(app.minimize_on_close);
        // Reaplica a entrada Run ao iniciar: configs antigas podem ter
        // `start_with_system` ligado sem valor no registro (o handle HKCU
        // errado em autorun.rs impedia a gravação); regravar é idempotente
        // e repara sozinha sem o usuário precisar alternar o switch.
        if app.start_with_system {
            crate::autorun::set(true);
        }
        // Ícone de bandeja com o idioma carregado (o menu nativo é
        // reconstruído a cada clique com o idioma corrente — ver tray.rs).
        app.tray_rx = crate::tray::spawn(app.lang);
        app.connect_device();
        app.device_was_present = app.device.is_some();
        app.refresh_mic();
        if app.profiles.is_empty() {
            app.profiles = hg23_profile::presets();
        }
        if app.selected >= app.profiles.len() {
            app.selected = 0;
        }
        app.set_status(
            tr(app.lang, "Pronto. Selecione um perfil e clique em Aplicar."),
            StatusKind::Info,
        );
        app
    }

    /// Poll de operação (throttled a cada 2 s): presença do dispositivo com
    /// edge de reconexão (oferece reaplicar o perfil ativo, pois EQ é
    /// volátil), retry de conexão com backoff e detecção do CAPTAIN oficial.
    pub fn poll_operations(&mut self) {
        let now = std::time::Instant::now();
        if now < self.next_poll {
            return;
        }
        self.next_poll = now + std::time::Duration::from_secs(2);

        // CAPTAIN oficial em execução? (write gate + disputa de estados)
        let cap = official::captain_audio_running();
        if cap != self.captain_running {
            self.captain_running = cap;
            if cap {
                self.set_status(
                    tr(self.lang, "CAPTAIN Audio 7.1 oficial em execução — necessário para as escritas valerem; pode sobrescrever estados do FOHCC."),
                    StatusKind::Warning,
                );
            }
        }

        // Associação perfil ↔ programa (processo em primeiro plano).
        // `program` pode ser nome (`cs2.exe`) ou caminho completo; o match
        // compara o caminho completo ou o basename, conforme o formato.
        if let Some(fg) = official::foreground_process_path() {
            let fg_name = fg.rsplit(['\\', '/']).next().unwrap_or(fg.as_str()).to_string();
            if self.last_fg_proc.as_deref() != Some(fg.as_str()) {
                self.last_fg_proc = Some(fg.clone());
                let hit = self.profiles.iter().enumerate().find(|(_, p)| {
                    p.program.as_deref().is_some_and(|pr| {
                        if pr.contains('\\') || pr.contains('/') {
                            pr.eq_ignore_ascii_case(&fg)
                        } else {
                            pr.eq_ignore_ascii_case(&fg_name)
                        }
                    })
                });
                if let Some((idx, p)) = hit {
                    if self.selected != idx {
                        self.selected = idx;
                        self.set_status(
                            tf!(
                                tr(self.lang, "Perfil \"{}\" associado a {} em primeiro plano."),
                                p.name,
                                fg_name
                            ),
                            StatusKind::Info,
                        );
                    }
                }
            }
        }

        // Presença (enumera interfaces HID sem abrir handle).
        let present = hg23_hid::headset_present();
        if present && !self.device_was_present {
            self.device_was_present = true;
            self.retry_stage = 0;
            self.connect_device();
            if self.device.is_some() {
                self.device_error = None;
                self.set_status(tr(self.lang, "Dispositivo conectado."), StatusKind::Ok);
                if let Some(i) = self.active {
                    if let Some(p) = self.profiles.get(i) {
                        self.reapply_name = p.name.clone();
                        self.confirm_reapply = true;
                    }
                }
            }
        } else if !present && self.device_was_present {
            self.device_was_present = false;
            self.device = None;
            self.device_error = Some("dispositivo desconectado".into());
            self.set_status(tr(self.lang, "Headset desconectado."), StatusKind::Error);
        }

        // Retry com backoff enquanto não conectado.
        if self.device.is_none() && now >= self.retry_at {
            self.connect_device();
            if self.device.is_some() {
                self.device_error = None;
                self.device_was_present = true;
                self.set_status(tr(self.lang, "Dispositivo reconectado."), StatusKind::Ok);
            } else {
                self.retry_stage = (self.retry_stage + 1).min(4);
                self.retry_at =
                    now + std::time::Duration::from_secs(2u64 << self.retry_stage);
            }
        }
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
                self.lang = cfg.lang;
                self.page = Page::from_index(cfg.page as usize);
                self.theme = cfg.theme;
                self.minimize_on_close = cfg.minimize_on_close;
                self.start_with_system = cfg.start_with_system;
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
            lang: self.lang,
            page: self.page.index() as u8,
            theme: self.theme,
            minimize_on_close: self.minimize_on_close,
            start_with_system: self.start_with_system,
        };
        match serde_json::to_string_pretty(&cfg) {
            Ok(text) => {
                if let Err(e) = std::fs::write(&path, text) {
                    self.set_status(
                        tf!(tr(self.lang, "Falha ao salvar config: {}"), e),
                        StatusKind::Error,
                    );
                }
            }
            Err(e) => {
                self.set_status(
                    tf!(tr(self.lang, "Falha ao serializar config: {}"), e),
                    StatusKind::Error,
                );
            }
        }
    }

    /// Troca de página persistindo a escolha (o app reabre na mesma página).
    pub fn set_page(&mut self, p: Page) {
        if self.page != p {
            self.page = p;
            self.save_config();
            // Hint padrão por página na status bar (design v1).
            self.set_status(tr(self.lang, page_hint(p)), StatusKind::Info);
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
        // Diagnóstico do filtro: sessão com filtro ⇒ Available; sessão sem
        // filtro ⇒ categoria pelo estado do serviço; sem sessão o banner
        // trata à parte (headset ausente).
        self.filter_hint = match &self.device {
            Some(d) if d.filter.is_some() => FilterHint::Available,
            Some(_) => categorize(service_state(), true),
            None => FilterHint::Available,
        };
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
                    tr(self.lang, "EQ lido do dispositivo e aplicado ao perfil em edição."),
                    StatusKind::Ok,
                );
            }
            None => self.set_status(
                tr(self.lang, "Falha ao ler EQ do dispositivo."),
                StatusKind::Error,
            ),
        }
    }

    /// Confirma a aplicação: grava o perfil no dispositivo no escopo dado
    /// ([`ApplyScope::EqAnd3D`] na página Equalizador; [`ApplyScope::Full`]
    /// nas demais).
    pub fn apply_current(&mut self, scope: ApplyScope) {
        if self.device.is_none() {
            self.connect_device();
        }
        if self.device.is_none() {
            let e = self
                .device_error
                .clone()
                .unwrap_or_else(|| tr(self.lang, "desconhecido").to_owned());
            self.set_status(
                tf!(tr(self.lang, "Dispositivo indisponível: {}"), e),
                StatusKind::Error,
            );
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
            dev.apply(&profile, mic_target, scope)
        };

        // Estado para desfazer.
        self.last_eq_before = report.eq_before;
        self.can_undo = report.eq_before.is_some();
        self.active = Some(self.selected);

        // Mensagem de status honesta: pulados (filtro UAExt ausente) são
        // AVISOS, não falhas — o perfil foi aplicado (EQ/3D/mic) e fica
        // ativo; falha real (alguma escrita tentada e perdida) é Error.
        let (failed, _) = classify_apply(&report);
        if !failed {
            if scope == ApplyScope::EqAnd3D {
                // Escopo EQ: 7.1/efeito/mic pulados de propósito — sucesso
                // limpo (sem aviso de filtro; a mensagem fala do EQ).
                self.set_status(
                    tf!(
                        tr(self.lang, "EQ do perfil \"{}\" aplicado no dispositivo."),
                        profile.name
                    ),
                    StatusKind::Ok,
                );
            } else if report.notes.is_empty() {
                self.set_status(
                    tf!(tr(self.lang, "Perfil \"{}\" aplicado no dispositivo."), profile.name),
                    StatusKind::Ok,
                );
            } else {
                // Aviso com filtro pulado: dizer exatamente o que gravou e
                // o que pulou (o erro cru do filtro convidava a ler "nada
                // foi aplicado"); o hint acionável substitui a nota crua.
                let filter_skipped = report.v71_ok.is_none() && report.fx_ok.is_none();
                let mut msg = if filter_skipped {
                    let base = tf!(
                        tr(self.lang, "Perfil \"{}\" aplicado — Virtual 7.1/efeito não gravados:"),
                        profile.name
                    );
                    format!("{base} {}", filter_hint_text(self.lang, self.filter_hint))
                } else {
                    tf!(tr(self.lang, "Perfil \"{}\" aplicado com avisos:"), profile.name)
                };
                for n in &report.notes {
                    if filter_skipped && n.starts_with("filtro UAExt indisponível") {
                        continue;
                    }
                    msg.push_str(format!(" {n};").as_str());
                }
                self.set_status(msg, StatusKind::Warning);
            }
        } else {
            let mut msg = tf!(tr(self.lang, "Aplicação de \"{}\" com avisos:"), profile.name);
            if report.notes.is_empty() {
                msg.push_str(
                    format!(" {}; ", tr(self.lang, "verifique a conexão do dispositivo"))
                        .as_str(),
                );
            }
            for n in &report.notes {
                msg.push_str(format!(" {n};").as_str());
            }
            self.set_status(msg, StatusKind::Error);
        }
        self.confirm_apply = None;
        self.save_config();
    }

    /// Desfaz a última aplicação: reverte EQ no hardware e re-aplica o
    /// perfil ativo anterior (7.1/efeito/mic) quando existir.
    pub fn undo_last(&mut self) {
        if !self.can_undo {
            self.set_status(tr(self.lang, "Nada para desfazer."), StatusKind::Info);
            return;
        }
        // 1) EQ: reversão real no hardware.
        if let (Some(dev), Some(st)) = (self.device.as_mut(), self.last_eq_before.as_ref()) {
            let ok = dev.revert_eq(st);
            if !ok {
                self.set_status(
                    tr(self.lang, "Falha ao reverter EQ no dispositivo."),
                    StatusKind::Error,
                );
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
                    self.apply_current(ApplyScope::Full);
                    self.active = saved_active;
                    self.set_status(
                        tr(self.lang, "Desfeito: EQ revertido e perfil anterior re-aplicado."),
                        StatusKind::Ok,
                    );
                } else {
                    self.set_status(
                        tr(self.lang, "EQ revertido (perfil anterior não estava na lista)."),
                        StatusKind::Ok,
                    );
                }
            }
            None => {
                self.set_status(
                    tr(self.lang, "EQ revertido no dispositivo. 7.1/efeito não podem ser lidos de volta — re-aplique um perfil se necessário."),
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
            self.set_status(tr(self.lang, "Controle de mic indisponível."), StatusKind::Error);
            return;
        };
        let Some(id) = self.mic_selected.as_deref() else {
            self.set_status(
                tr(self.lang, "Selecione um dispositivo de captura."),
                StatusKind::Error,
            );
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
            self.set_status(tr(self.lang, "Microfone ajustado."), StatusKind::Ok);
        } else {
            self.set_status(
                tf!(tr(self.lang, "Falha ao ajustar mic — {}"), errs.join("; ")),
                StatusKind::Error,
            );
        }
    }

    // ---- gestão de perfis -------------------------------------------------

    pub fn add_profile(&mut self, name: String) {
        self.profiles.push(AudioProfile::new(name));
        self.selected = self.profiles.len() - 1;
        self.save_config();
        self.set_status(tr(self.lang, "Perfil criado."), StatusKind::Ok);
    }

    pub fn duplicate_current(&mut self) {
        let mut p = self.current().clone();
        p.name = tf!(tr(self.lang, "{} (cópia)"), p.name);
        self.profiles.push(p);
        self.selected = self.profiles.len() - 1;
        self.save_config();
    }

    pub fn delete_profile(&mut self, idx: usize) {
        if self.profiles.len() <= 1 {
            self.set_status(
                tr(self.lang, "É preciso manter ao menos um perfil."),
                StatusKind::Error,
            );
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
        self.set_status(tr(self.lang, "Perfil excluído."), StatusKind::Ok);
    }

    /// Restaura os presets de fábrica (substitui a lista atual).
    pub fn reset_to_defaults(&mut self) {
        self.profiles = hg23_profile::presets();
        self.selected = 0;
        self.active = None;
        self.can_undo = false;
        self.last_eq_before = None;
        self.save_config();
        self.set_status(
            tr(self.lang, "Perfis restaurados para o padrão de fábrica."),
            StatusKind::Ok,
        );
    }

    /// Importa perfis de um arquivo JSON (perfil simples ou envelope).
    pub fn import_profiles(&mut self, path: &str) {
        match std::fs::read_to_string(path) {
            Ok(text) => match AudioProfile::import_list(&text) {
                Ok(mut list) => {
                    if list.is_empty() {
                        self.set_status(
                            tr(self.lang, "Nenhum perfil no arquivo."),
                            StatusKind::Error,
                        );
                        return;
                    }
                    for p in list.iter_mut() {
                        p.clamp();
                    }
                    let n = list.len();
                    self.profiles.append(&mut list);
                    self.selected = self.profiles.len().saturating_sub(n);
                    self.save_config();
                    self.set_status(
                        tf!(tr(self.lang, "{} perfil(is) importado(s)."), n),
                        StatusKind::Ok,
                    );
                }
                Err(e) => self.set_status(
                    tf!(tr(self.lang, "JSON inválido: {}"), e),
                    StatusKind::Error,
                ),
            },
            Err(e) => self.set_status(
                tf!(tr(self.lang, "Falha ao ler arquivo: {}"), e),
                StatusKind::Error,
            ),
        }
    }

    /// Exporta todos os perfis para um arquivo JSON (envelope).
    pub fn export_profiles(&mut self, path: &str) {
        match AudioProfile::export_list(&self.profiles) {
            Ok(text) => match std::fs::write(path, text) {
                Ok(()) => self.set_status(
                    tf!(tr(self.lang, "Exportado para {}"), path),
                    StatusKind::Ok,
                ),
                Err(e) => self.set_status(
                    tf!(tr(self.lang, "Falha ao gravar: {}"), e),
                    StatusKind::Error,
                ),
            },
            Err(e) => self.set_status(
                tf!(tr(self.lang, "Falha ao serializar: {}"), e),
                StatusKind::Error,
            ),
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

/// Detecção do programa oficial em execução (Toolhelp32 — FFI direta, sem
/// dependências extras). O CAPTAIN aplica o perfil salvo ao iniciar e disputa
/// os comandos HID; avisar evita escrita cega.
#[cfg(windows)]
mod official {
    use std::ffi::c_void;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(snap: *mut c_void, pe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snap: *mut c_void, pe: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(
            h: *mut c_void,
            flags: u32,
            name: *mut u16,
            len: *mut u32,
        ) -> i32;
    }

    #[link(name = "User32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
    }

    /// Caminho completo do executável do processo dono da janela em primeiro
    /// plano (ex.: `C:\Windows\System32\notepad.exe`).
    pub fn foreground_process_path() -> Option<String> {
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        // SAFETY: ponteiros válidos durante as chamadas; o buffer tem tamanho
        // declarado antes do uso e o handle é fechado ao final.
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return None;
            }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(h);
            if ok == 0 {
                return None;
            }
            let full = String::from_utf16_lossy(&buf[..len as usize]);
            if full.is_empty() {
                None
            } else {
                Some(full)
            }
        }
    }

    /// O "CAPTAIN Audio 7.1.exe" (programa oficial) está em execução?
    pub fn captain_audio_running() -> bool {
        // SAFETY: ponteiros válidos durante as chamadas; buffer de tamanho
        // declarado em `dw_size` antes de cada iteração.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == usize::MAX as *mut c_void {
                return false;
            }
            let mut pe = ProcessEntry32W {
                dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0; 260],
            };
            let mut found = false;
            if Process32FirstW(snap, &mut pe) != 0 {
                loop {
                    let buf = &pe.sz_exe_file[..];
                    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
                    let name = String::from_utf16_lossy(&buf[..end]);
                    if name.eq_ignore_ascii_case("CAPTAIN Audio 7.1.exe") {
                        found = true;
                        break;
                    }
                    pe.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
                    if Process32NextW(snap, &mut pe) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
            found
        }
    }
}

/// Fora do Windows: nunca detecta o oficial.
#[cfg(not(windows))]
mod official {
    pub fn captain_audio_running() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(f: impl FnOnce(&mut ApplyReport)) -> ApplyReport {
        let mut r = ApplyReport::default();
        // Estado "tudo gravável OK" como base; cada teste derriba o que quer.
        r.eq_ok = true;
        r.three_d_ok = true;
        r.v71_ok = Some(true);
        r.fx_ok = Some(true);
        f(&mut r);
        r
    }

    #[test]
    fn clean_apply_is_neither_failure_nor_warning() {
        let r = rep(|_| {});
        assert_eq!(classify_apply(&r), (false, false));
    }

    #[test]
    fn missing_filter_is_warning_not_failure() {
        // Filtro UAExt ausente: 7.1/efeito pulados (None) + aviso; o resto
        // gravou — NÃO é falha (o perfil fica ativo, status vira aviso).
        let r = rep(|r| {
            r.v71_ok = None;
            r.fx_ok = None;
            r.notes
                .push("filtro UAExt indisponível: os error 2".into());
        });
        assert_eq!(classify_apply(&r), (false, true));
    }

    #[test]
    fn real_hid_failure_is_failure() {
        let r = rep(|r| r.eq_ok = false);
        assert_eq!(classify_apply(&r), (true, false));
    }

    #[test]
    fn failed_filter_write_is_failure() {
        let r = rep(|r| {
            r.fx_ok = Some(false);
            r.notes.push("Effect mode: erro no IOCTL".into());
        });
        assert_eq!(classify_apply(&r), (true, true));
    }

    #[test]
    fn skipped_mic_is_not_failure() {
        let r = rep(|r| r.mic_ok = None);
        assert_eq!(classify_apply(&r), (false, false));
    }

    #[test]
    fn eq_scoped_skip_is_clean() {
        // Escopo EQ (página Equalizador): 7.1/efeito/mic pulados de propósito
        // (None, sem notas) — sucesso limpo, nem aviso nem falha.
        let r = rep(|r| {
            r.v71_ok = None;
            r.fx_ok = None;
        });
        assert_eq!(classify_apply(&r), (false, false));
    }
}
