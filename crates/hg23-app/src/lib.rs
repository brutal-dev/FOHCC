//! # hg23-app — UI do controle do Fantech HG23 Octane
//!
//! egui/eframe com o design **Redesign v1** (handoff Figma "FOHCC / Semantic"):
//! paletas dark/light em `theme.rs`, chrome de 48px (topbar sunken com o
//! título à esquerda e as ações à direita), sidebar 220px com pill ativa +
//! barra de acento, status bar de 32px e action bar sticky por página.
//! Navegação
//! lateral de 5 páginas (`pages.rs`) com ícones vetoriais (`icons.rs`). O
//! estado e a lógica de dispositivo ficam em `app.rs`. UI em 10 línguas via
//! `i18n/`.
//!
//! Regra de segurança do projeto: **toda escrita no dispositivo passa por um
//! diálogo de confirmação** e é reversível (EQ via estado anterior lido do
//! hardware; 7.1/efeito/mic re-aplicando o perfil ativo anterior).

pub mod app;
pub mod autorun;
pub mod filter_diag;
pub mod hotkeys;
pub mod i18n;
pub mod icons;
pub mod pages;
pub mod theme;
pub mod tray;
pub mod widgets;
pub mod win_close;

use eframe::egui;

use app::{Hg23App, Page, StatusKind};
use hg23_audio::ApplyScope;
use i18n::tr;
use tray::TrayEvent;

/// `format!` que aceita template em runtime (ex.: `tf!(tr(lang, "…{}"), x)`):
/// substitui cada `{}` por um argumento, na ordem. Com template literal o
/// comportamento é idêntico ao de `format!`. Definido na raiz do crate
/// (`#[macro_export]`) para ser importável nos módulos filhos (`use crate::tf;`).
#[macro_export]
macro_rules! tf {
    ($tpl:expr $(,)?) => {
        $tpl.to_string()
    };
    ($tpl:expr, $($arg:expr),+ $(,)?) => {{
        let tpl: &str = $tpl;
        let mut out = String::with_capacity(tpl.len() + 16);
        let mut it = tpl.split("{}");
        out.push_str(it.next().unwrap_or(""));
        $(
            out.push_str(&$arg.to_string());
            out.push_str(it.next().unwrap_or(""));
        )+
        out.push_str(it.next().unwrap_or(""));
        out
    }};
}

/// Logo original (CAPTAIN Audio 7.1), 64x64 RGBA separado, embutido em
/// compile-time para o ícone da janela (o tray usa o próprio include).
const LOGO_RGBA: &[u8] = include_bytes!("../../../assets/logo.rgba");

/// Abre a janela do app.
pub fn run() {
    // Hook de WM_CLOSE (minimizar na bandeja ao fechar) + restore pelo tray.
    win_close::spawn_hook();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 680.0])
            .with_min_inner_size([820.0, 560.0])
            .with_title("FOHCC — Fantech Octane HG23 Control Center")
            .with_resizable(true)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: LOGO_RGBA.to_vec(),
                width: theme::LOGO_SIZE as u32,
                height: theme::LOGO_SIZE as u32,
            })),
        ..Default::default()
    };
    eframe::run_native(
        "hg23-app",
        options,
        Box::new(|_cc| -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
            Ok(Box::new(Hg23App::new()))
        }),
    )
    .expect("eframe run_native");
}

impl eframe::App for Hg23App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.theme);
        self.handle_hotkeys(ui);
        self.poll_operations();

        // Hotkeys globais (Ctrl+Alt+1..5): consome a fila da thread dedicada.
        let mut hotkey_page = None;
        if let Some(rx) = &self.hotkey_rx {
            while let Ok(i) = rx.try_recv() {
                hotkey_page = Some(i);
            }
        }
        if let Some(i) = hotkey_page {
            eprintln!("[hotkeys] page -> {}", Page::from_index(i).label(self.lang));
            self.set_page(Page::from_index(i));
            ui.ctx().request_repaint();
        }

        // Ícone de bandeja: consome a fila da thread dedicada (Open/Save/Exit).
        let mut tray_event = None;
        if let Some(rx) = &self.tray_rx {
            while let Ok(ev) = rx.try_recv() {
                tray_event = Some(ev);
            }
        }
        if let Some(ev) = tray_event {
            match ev {
                // Restore também com a janela escondida (tray "Abrir").
                TrayEvent::Open => win_close::show_main_window(),
                TrayEvent::Save => {
                    self.save_config();
                    self.set_status(tr(self.lang, "Perfil salvo."), StatusKind::Ok);
                }
                TrayEvent::Exit => {
                    // Saída forçada: o hook de WM_CLOSE deixa o close passar.
                    win_close::force_exit();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        top_bar(ui, self);
        // Status bar primeiro: em BottomPanel a ordem de adição empilha de
        // baixo para cima — a action bar (adicionada depois) fica acima dela.
        status_bar(ui, self);
        if matches!(self.page, Page::Eq | Page::Espacial | Page::Mic) {
            egui::Panel::bottom("actionbar")
                // Sem separador egui: o design não tem linha no topo da
                // action bar (verificado em pixel scan do handoff).
                .show_separator_line(false)
                .frame(
                    egui::Frame::default()
                        .fill(theme::pal().surface_base)
                        // Padding vertical 12 do design (`.action-bar`
                        // `padding: var(--space-3) 0`): os botões não colam
                        // na borda superior da status bar.
                        .inner_margin(egui::Margin {
                            top: theme::S3 as i8,
                            left: 0,
                            bottom: theme::S3 as i8,
                            right: 0,
                        }),
                )
                .show(ui, |ui| pages::action_bar(self.page, ui, self));
        }

        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(theme::SIDEBAR_W)
            // Sem separador egui na borda interna: no design sidebar e
            // conteúdo compartilham o base, sem linha.
            .show_separator_line(false)
            .show(ui, |ui| sidebar(ui, self));

        egui::CentralPanel::default().show(ui, |ui| {
            // Largura estável do conteúdo (panel - insets, teto do design):
            // âncora o layout das páginas ao chrome, evitando que widgets
            // derivados de `available_width()` dentro do ScrollArea
            // realimentem o próprio crescimento (loop de feedback).
            let content_w =
                (ui.available_width() - 2.0 * theme::MAIN_PAD_X).min(theme::CONTENT_MAX);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(theme::MAIN_PAD_Y);
                    match self.page {
                        Page::Perfis => pages::page_perfis(ui, self, content_w),
                        Page::Eq => pages::page_eq(ui, self, content_w),
                        Page::Espacial => pages::page_espacial(ui, self, content_w),
                        Page::Mic => pages::page_mic(ui, self, content_w),
                        Page::Config => pages::page_config(ui, self, content_w),
                    }
                    ui.add_space(theme::MAIN_PAD_Y);
                });
        });

        // Diálogos de confirmação (por cima de tudo).
        dialogs(ui, self);

        // Mantém o loop vivo para o poll de operação (presença/retry/CAPTAIN).
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(1500));
    }
}

impl Hg23App {
    /// Atalhos de teclado in-app: Ctrl+1..5 (páginas), Ctrl+S (salvar),
    /// Ctrl+Enter (aplicar), Ctrl+Z (desfazer).
    fn handle_hotkeys(&mut self, ui: &egui::Ui) {
        let ctrl = ui.input(|i| i.modifiers.ctrl);
        if !ctrl {
            return;
        }
        for page in Page::ALL {
            let n = page.shortcut();
            let pressed = ui.input(|i| match n {
                1 => i.key_pressed(egui::Key::Num1),
                2 => i.key_pressed(egui::Key::Num2),
                3 => i.key_pressed(egui::Key::Num3),
                4 => i.key_pressed(egui::Key::Num4),
                _ => i.key_pressed(egui::Key::Num5),
            });
            if pressed {
                self.set_page(page);
                return;
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_config();
            self.set_status(tr(self.lang, "Perfil salvo."), StatusKind::Ok);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.confirm_apply = Some(if self.page == Page::Eq {
                ApplyScope::EqAnd3D
            } else {
                ApplyScope::Full
            });
        }
        if ui.input(|i| i.key_pressed(egui::Key::Z)) {
            self.undo_last();
        }
    }
}

// ---------------------------------------------------------------------------
// Chrome: topbar + sidebar + status bar
// ---------------------------------------------------------------------------

fn top_bar(ui: &mut egui::Ui, app: &mut Hg23App) {
    let p = theme::pal();
    egui::Panel::top("topbar")
        .exact_size(theme::TOPBAR_H)
        // Sem separador egui na borda interna: o design separa a topbar por
        // degrau de cor (sunken → base), sem linha.
        .show_separator_line(false)
        .frame(
            egui::Frame::default()
                .fill(p.surface_sunken)
                // Margem vertical 6: a linha de conteúdo (botões 36px) fica
                // centrada no painel de 48px em vez de colada no topo.
                .inner_margin(egui::Margin {
                    top: 6,
                    left: 0,
                    bottom: 6,
                    right: 0,
                }),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(theme::S4);
                // Marca do app fica no ícone da janela/tray (a topbar não
                // repete o logo: redundância sem função — pedido do usuário,
                // 2026-12-13); espaço livre para o cluster de ações.
                ui.label(
                    egui::RichText::new("FOHCC")
                        .strong()
                        .size(theme::T_BODY)
                        .color(p.text_primary),
                );
                ui.label(
                    egui::RichText::new("Fantech Octane HG23 Control Center")
                        .size(theme::T_META)
                        .color(p.text_tertiary),
                );
                // Ações ancoradas no topo à direita (pedido do usuário,
                // 2026-12-13): layout `right_to_left` encosta o cluster na
                // borda; a ordem visual L→R sai adicionando em reverso.
                let theme_label = format!(
                    "{}: {}",
                    tr(app.lang, "Tema"),
                    tr(
                        app.lang,
                        if app.theme == crate::theme::Theme::Dark {
                            "Escuro"
                        } else {
                            "Claro"
                        }
                    ),
                );
                // Botões de ação com largura uniforme (ritmo visual).
                let uniform_w = {
                    let icon_sz = theme::ICON_SIZE - 2.0;
                    let mut g = 0.0f32;
                    for key in ["Salvar", "Carregar", "Sobre"] {
                        let w = ui
                            .ctx()
                            .fonts_mut(|f| {
                                f.layout_no_wrap(
                                    tr(app.lang, key).to_string(),
                                    egui::FontId::proportional(theme::T_BODY),
                                    egui::Color32::WHITE,
                                )
                            })
                            .size()
                            .x;
                        g = g.max(icon_sz + 6.0 + w);
                    }
                    g + 32.0
                };
                let salvar = tr(app.lang, "Salvar");
                let carregar = tr(app.lang, "Carregar");
                let sobre = tr(app.lang, "Sobre");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(theme::S4);
                    if widgets::quiet_button_icon(ui, icons::about, sobre, uniform_w).clicked() {
                        app.show_about = true;
                    }
                    if widgets::quiet_button_icon(ui, icons::load, carregar, uniform_w).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                        {
                            app.import_profiles(&path.to_string_lossy());
                        }
                    }
                    if widgets::quiet_button_icon(ui, icons::save, salvar, uniform_w).clicked() {
                        app.save_config();
                        app.set_status(tr(app.lang, "Perfil salvo."), StatusKind::Ok);
                    }
                    ui.add_space(theme::S3);
                    // Toggle de tema (design `.theme-toggle`: pill na topbar).
                    if widgets::theme_toggle(ui, &theme_label, icons::theme) {
                        app.theme = match app.theme {
                            crate::theme::Theme::Dark => crate::theme::Theme::Light,
                            crate::theme::Theme::Light => crate::theme::Theme::Dark,
                        };
                        app.save_config();
                    }
                });
            });
            // Sem borda inferior: o design separa a topbar por degrau de cor
            // (sunken → base), não por linha (verificado em pixel scan).
        });
}

fn sidebar(ui: &mut egui::Ui, app: &mut Hg23App) {
    ui.add_space(theme::S3);
    ui.add_space(theme::S2);
    for page in Page::ALL {
        let active = app.page == page;
        if nav_item(ui, page, page.label(app.lang), active) {
            app.set_page(page);
        }
        ui.add_space(theme::S1);
    }
    // Sem borda direita: no design sidebar e conteúdo compartilham o base
    // (mesma cor, sem linha) — verificado em pixel scan do handoff.
}

/// Item de nav: pill arredondada (elevated) + barra de acento à esquerda na
/// ativa + ícone vetorial + rótulo (design: 60-30-10).
fn nav_item(ui: &mut egui::Ui, page: Page, label: &str, active: bool) -> bool {
    let p = theme::pal();
    let desired = ui.available_size();
    let (rect, resp) = ui.allocate_exact_size(
        egui::Vec2::new(desired.x.max(1.0), theme::NAV_ITEM_H),
        egui::Sense::click(),
    );
    let clicked = resp.clicked();
    let hovered = resp.hovered();
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, egui::CornerRadius::same(theme::R_MD as u8), p.surface_elevated);
        // Barra de acento (inset 3px) à esquerda.
        let bar = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 2.0, rect.center().y - 8.0),
            egui::pos2(rect.left() + 5.0, rect.center().y + 8.0),
        );
        painter.rect_filled(bar, egui::CornerRadius::same(255), p.accent);
    } else if hovered {
        painter.rect_filled(rect, egui::CornerRadius::same(theme::R_MD as u8), p.surface_elevated);
    }
    // Ícone vetorial à esquerda do rótulo.
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 12.0 + theme::ICON_SIZE / 2.0, rect.center().y),
        egui::Vec2::splat(theme::ICON_SIZE),
    );
    icons::draw(
        page,
        &painter,
        icon_rect,
        if active || hovered {
            p.text_primary
        } else {
            p.text_secondary
        },
    );
    painter.text(
        egui::pos2(rect.left() + 12.0 + theme::ICON_SIZE + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(theme::T_BODY),
        if active || hovered {
            p.text_primary
        } else {
            p.text_secondary
        },
    );
    clicked
}

fn status_bar(ui: &mut egui::Ui, app: &Hg23App) {
    let p = theme::pal();
    // Altura da linha de texto (T_META): os layouts do egui alocam a altura
    // do conteúdo e colam no topo do painel, então a centralização vem de
    // margens simétricas calculadas sobre a altura medida do galley.
    let row_h = ui
        .ctx()
        .fonts_mut(|f| {
            f.layout_no_wrap(
                "Conectado".to_string(),
                egui::FontId::proportional(theme::T_META),
                egui::Color32::WHITE,
            )
        })
        .size()
        .y;
    let pad = ((theme::STATUS_H - row_h) / 2.0).max(0.0) as i8;
    egui::Panel::bottom("statusbar")
        .exact_size(theme::STATUS_H)
        // O separador egui é desligado; a borda superior da status bar é
        // pintada explicitamente (o design a tem, 1px border-subtle).
        .show_separator_line(false)
        .frame(
            egui::Frame::default()
                .fill(p.surface_sunken)
                .inner_margin(egui::Margin {
                    top: pad,
                    left: 0,
                    bottom: pad,
                    right: 0,
                }),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                let color = match app.status_kind {
                    StatusKind::Ok => p.success,
                    // Sucesso parcial (ex.: filtro ausente pulou 7.1/efeito):
                    // azul "info" — nem verde de pleno OK, nem vermelho.
                    StatusKind::Warning => p.info,
                    StatusKind::Error => p.danger,
                    StatusKind::Info => p.text_tertiary,
                };
                ui.label(
                    egui::RichText::new(&app.status)
                        .size(theme::T_META)
                        .color(color),
                );
                // Indicador de conexão à direita: dot + rótulo (design).
                let connected = app.device.is_some();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(theme::S4);
                    ui.label(
                        egui::RichText::new(tr(
                            app.lang,
                            if connected { "Conectado" } else { "Desconectado" },
                        ))
                        .size(theme::T_META)
                        .color(p.text_tertiary),
                    );
                    widgets::status_dot(ui, if connected { p.success } else { p.danger });
                });
            });
            // Borda superior sutil (na borda do painel, acima da margem
            // interna): max_rect aqui é a área interna.
            let r = ui.max_rect();
            let y = r.top() - pad as f32 + 0.5;
            ui.painter().line_segment(
                [egui::pos2(r.left(), y), egui::pos2(r.right(), y)],
                egui::Stroke::new(1.0, p.border_subtle),
            );
        });
}

// ---------------------------------------------------------------------------
// Diálogos de confirmação
// ---------------------------------------------------------------------------

fn dialogs(ui: &mut egui::Ui, app: &mut Hg23App) {
    // Sobre (menu da topbar).
    if app.show_about {
        egui::Window::new(tr(app.lang, "Sobre"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "FOHCC v{}",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .strong()
                    .color(theme::pal().text_primary),
                );
                ui.add_space(theme::S2);
                widgets::meta(
                    ui,
                    tr(app.lang, "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane."),
                );
                widgets::meta(
                    ui,
                    tr(app.lang, "Não modifica firmware; tema vermelho/preto modernizado com marca própria."),
                );
                widgets::meta(
                    ui,
                    tr(app.lang, "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md."),
                );
                ui.add_space(theme::S4);
                if widgets::primary_button(ui, tr(app.lang, "Fechar")).clicked() {
                    app.show_about = false;
                }
            });
    }

    // Aplicar no dispositivo — o texto do diálogo segue o escopo: a página
    // Equalizador grava só o EQ/3D do perfil atual; as demais, o perfil todo.
    if let Some(scope) = app.confirm_apply {
        let name = app.current().name.clone();
        let eq_scope = scope == ApplyScope::EqAnd3D;
        egui::Window::new(tr(app.lang, "Aplicar no dispositivo"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(if eq_scope {
                        tf!(tr(app.lang, "Gravar o EQ do perfil \"{}\" no headset?"), name)
                    } else {
                        tf!(tr(app.lang, "Gravar o perfil \"{}\" no headset?"), name)
                    })
                    .color(theme::pal().text_primary),
                );
                ui.add_space(theme::S2);
                if eq_scope {
                    let curve = crate::pages::EQ_PRESETS
                        .iter()
                        .find(|(g, _)| *g == app.current().eq.bands_db)
                        .map(|(_, n)| n.to_string())
                        .unwrap_or_else(|| tr(app.lang, "personalizada").to_string());
                    widgets::meta(ui, tf!(tr(app.lang, "Curva atual: {}"), curve));
                    ui.add_space(theme::S2);
                    widgets::meta(
                        ui,
                        tr(app.lang, "Isso aplica somente o EQ do perfil atual (5 bandas + liga/desliga) e o 3D espacial no firmware do headset (HID) — Virtual 7.1, efeito ambiental e mic não são alterados. Reversível: o EQ anterior é preservado para Desfazer."),
                    );
                } else {
                    widgets::meta(
                        ui,
                        tr(app.lang, "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer."),
                    );
                }
                if app.captain_running {
                    ui.add_space(theme::S2);
                    widgets::meta(
                        ui,
                        tr(app.lang, "O CAPTAIN Audio 7.1 oficial está em execução — as escritas valerão; ele também pode sobrescrever o estado do FOHCC."),
                    );
                }
                ui.add_space(theme::S4);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Confirmar")).clicked() {
                        app.apply_current(scope);
                    }
                    if widgets::quiet_button(ui, tr(app.lang, "Cancelar")).clicked() {
                        app.confirm_apply = None;
                    }
                });
            });
    }

    // Excluir perfil.
    if let Some(idx) = app.confirm_delete {
        let name = app
            .profiles
            .get(idx)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        egui::Window::new(tr(app.lang, "Excluir perfil"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(tf!(tr(app.lang, "Excluir o perfil \"{}\"?"), name))
                        .color(theme::pal().text_primary),
                );
                ui.add_space(theme::S4);
                ui.horizontal(|ui| {
                    if widgets::danger_button(ui, tr(app.lang, "Excluir")).clicked() {
                        app.delete_profile(idx);
                        app.confirm_delete = None;
                    }
                    if widgets::quiet_button(ui, tr(app.lang, "Cancelar")).clicked() {
                        app.confirm_delete = None;
                    }
                });
            });
    }

    // Dispositivo reconectado: reaplicar o perfil ativo.
    if app.confirm_reapply {
        let name = app.reapply_name.clone();
        egui::Window::new(tr(app.lang, "Reaplicar perfil"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(tf!(
                        tr(app.lang, "Dispositivo reconectado. Reaplicar o perfil \"{}\" no headset?"),
                        name
                    ))
                    .color(theme::pal().text_primary),
                );
                ui.add_space(theme::S2);
                widgets::meta(
                    ui,
                    tr(app.lang, "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação."),
                );
                ui.add_space(theme::S4);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Reaplicar")).clicked() {
                        if let Some(i) = app.active {
                            app.selected = i;
                        }
                        app.confirm_reapply = false;
                        app.confirm_apply = Some(ApplyScope::Full);
                    }
                    if widgets::quiet_button(ui, tr(app.lang, "Agora não")).clicked() {
                        app.confirm_reapply = false;
                    }
                });
            });
    }

    // Restaurar padrão.
    if app.confirm_reset {
        egui::Window::new(tr(app.lang, "Restaurar padrão"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(tr(app.lang, "Restaurar os perfis para o padrão de fábrica?"))
                        .color(theme::pal().text_primary),
                );
                ui.add_space(theme::S2);
                widgets::meta(
                    ui,
                    tr(app.lang, "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)."),
                );
                ui.add_space(theme::S4);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Restaurar")).clicked() {
                        app.reset_to_defaults();
                        app.confirm_reset = false;
                    }
                    if widgets::quiet_button(ui, tr(app.lang, "Cancelar")).clicked() {
                        app.confirm_reset = false;
                    }
                });
            });
    }
}
