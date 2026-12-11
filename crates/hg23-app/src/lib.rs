//! # hg23-app — UI do controle do Fantech HG23 Octane
//!
//! egui/eframe com o tema **vermelho/preto** original (`theme.rs`),
//! modernizado: vermelho da marca + branco quente sobre base quase preta,
//! com a marca própria (disco vermelho + onda) na topbar e no ícone da janela.
//! Navegação lateral de 5 páginas (`pages.rs`) com ícones vetoriais
//! (`icons.rs`): Perfis, Equalizador, Espacial (7.1/efeito), Microfone e
//! Configurações. O estado e a lógica de dispositivo ficam em `app.rs`.
//! UI bilíngue (pt-BR padrão / EN) via `i18n.rs`.
//!
//! Regra de segurança do projeto: **toda escrita no dispositivo passa por um
//! diálogo de confirmação** e é reversível (EQ via estado anterior lido do
//! hardware; 7.1/efeito/mic re-aplicando o perfil ativo anterior).

pub mod app;
pub mod hotkeys;
pub mod i18n;
pub mod icons;
pub mod pages;
pub mod theme;
pub mod tray;
pub mod widgets;

use eframe::egui;

use app::{Hg23App, Page, StatusKind};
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
/// compile-time para a topbar e o ícone da janela.
const LOGO_RGBA: &[u8] = include_bytes!("../../../assets/logo.rgba");

/// Textura do logo (carregada uma única vez pelo contexto).
fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let img = egui::ColorImage::from_rgba_unmultiplied(
        [theme::LOGO_SIZE, theme::LOGO_SIZE],
        LOGO_RGBA,
    );
    ctx.load_texture("hg23-logo", img, egui::TextureOptions::LINEAR)
}

/// Abre a janela do app.
pub fn run() {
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
        theme::apply(ui.ctx());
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
                TrayEvent::Open => tray::focus_main_window(),
                TrayEvent::Save => {
                    self.save_config();
                    self.set_status(tr(self.lang, "Perfil salvo."), StatusKind::Ok);
                }
                TrayEvent::Exit => {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        top_bar(ui, self);
        status_bar(ui, self);

        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(theme::SIDEBAR_WIDTH)
            .show(ui, |ui| sidebar(ui, self));

        egui::CentralPanel::default().show(ui, |ui| {
            // Largura estável do conteúdo (panel - insets): âncora o layout
            // das páginas ao chrome, evitando que widgetsderiving largura de
            // `available_width()` dentro do ScrollArea realimentem o próprio
            // crescimento (loop de feedback que dilatava as linhas).
            let content_w = ui.available_width() - 2.0 * theme::INSET_X;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(theme::INSET_X);
                    match self.page {
                        Page::Perfis => pages::page_perfis(ui, self, content_w),
                        Page::Eq => pages::page_eq(ui, self, content_w),
                        Page::Espacial => pages::page_espacial(ui, self, content_w),
                        Page::Mic => pages::page_mic(ui, self, content_w),
                        Page::Config => pages::page_config(ui, self, content_w),
                    }
                    ui.add_space(theme::INSET_X);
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
            self.confirm_apply = true;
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
    egui::Panel::top("topbar")
        .exact_size(theme::TOPBAR_HEIGHT)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(theme::INSET_X);
                // Logo original (embutido) + marca.
                ui.add(
                    egui::Image::from_texture(&logo_texture(ui.ctx()))
                        .fit_to_exact_size(egui::Vec2::splat(theme::LOGO_PX)),
                );
                ui.add_space(theme::GAP_MD);
                // Marca do projeto (FOHCC) + nome completo em variante.
                ui.label(
                    egui::RichText::new("FOHCC")
                        .strong()
                        .size(theme::T_APP_TITLE)
                        .color(theme::ACCENT),
                );
                ui.label(
                    egui::RichText::new("Fantech Octane HG23 Control Center")
                        .size(theme::T_BODY)
                        .color(theme::TEXT_VARIANT),
                );
                // Menu (como no original: Salvar / Carregar / Sobre).
                ui.add_space(theme::GAP_MD);
                if widgets::menu_button(ui, tr(app.lang, "Salvar")).clicked() {
                    app.save_config();
                    app.set_status(tr(app.lang, "Perfil salvo."), StatusKind::Ok);
                }
                if widgets::menu_button(ui, tr(app.lang, "Carregar")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        app.import_profiles(&path.to_string_lossy());
                    }
                }
                if widgets::menu_button(ui, tr(app.lang, "Sobre")).clicked() {
                    app.show_about = true;
                }
                // Página atual à direita (o indicador on/off do dispositivo
                // vive somente no rodapé).
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(theme::INSET_X);
                    ui.label(
                        egui::RichText::new(app.page.label(app.lang))
                            .size(theme::T_BODY)
                            .color(theme::TEXT_VARIANT),
                    );
                });
            });
        });
}

fn sidebar(ui: &mut egui::Ui, app: &mut Hg23App) {
    ui.add_space(theme::GAP_MD);
    ui.add_space(theme::INSET_X);
    for page in Page::ALL {
        let active = app.page == page;
        if nav_item(ui, page, page.label(app.lang), active) {
            app.set_page(page);
        }
        ui.add_space(theme::NAV_GAP);
    }
    // Rodapé: marca discreta.
    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.add_space(theme::INSET_X);
        ui.label(
            egui::RichText::new(tr(app.lang, "rebuild independente · sem RGB"))
                .size(theme::T_SMALL)
                .color(theme::TEXT_VARIANT),
        );
        ui.add_space(theme::GAP_MD);
    });
}

/// Item de nav (pill arredondada + ícone; ativa ganha fundo SecondaryContainer).
fn nav_item(ui: &mut egui::Ui, page: Page, label: &str, active: bool) -> bool {
    let desired = ui.available_size();
    let (rect, resp) = ui.allocate_exact_size(
        egui::Vec2::new(desired.x.max(1.0), theme::NAV_ITEM_HEIGHT),
        egui::Sense::click(),
    );
    let clicked = resp.clicked();
    let painter = ui.painter();
    let rounding = egui::CornerRadius::same(12);
    if active {
        painter.rect_filled(rect, rounding, theme::SECONDARY_CONTAINER);
    }
    // Ícone vetorial à esquerda do rótulo.
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(
            rect.left() + 16.0 + theme::ICON_SIZE / 2.0,
            rect.center().y,
        ),
        egui::Vec2::splat(theme::ICON_SIZE),
    );
    icons::draw(
        page,
        &painter,
        icon_rect,
        if active {
            theme::NAV_ACTIVE_ICON
        } else {
            theme::TEXT_VARIANT
        },
    );
    painter.text(
        egui::pos2(rect.left() + 16.0 + theme::ICON_SIZE + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(theme::T_NAV),
        if active {
            theme::ON_SECONDARY_CONTAINER
        } else {
            theme::TEXT_VARIANT
        },
    );
    clicked
}

fn status_bar(ui: &mut egui::Ui, app: &Hg23App) {
    egui::Panel::bottom("statusbar")
        .exact_size(34.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(theme::INSET_X);
                let color = match app.status_kind {
                    StatusKind::Ok => theme::SUCCESS,
                    StatusKind::Error => theme::ERROR,
                    StatusKind::Info => theme::TEXT_VARIANT,
                };
                ui.label(
                    egui::RichText::new(&app.status)
                        .size(theme::T_SMALL)
                        .color(color),
                );
                // Indicador On/Off do dispositivo à direita: círculo verde
                // (conectado) / vermelho (desconectado) + rótulo bilíngue.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(theme::INSET_X);
                    let connected = app.device.is_some();
                    ui.label(
                        egui::RichText::new(tr(
                            app.lang,
                            if connected { "Conectado" } else { "Desconectado" },
                        ))
                        .size(theme::T_SMALL)
                        .color(theme::TEXT_VARIANT),
                    );
                    widgets::status_dot(
                        ui,
                        if connected {
                            theme::SUCCESS
                        } else {
                            theme::PRIMARY
                        },
                    );
                });
            });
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
                    .color(theme::TEXT),
                );
                ui.add_space(theme::GAP_SM);
                widgets::caption(
                    ui,
                    tr(app.lang, "Controle de áudio não-oficial (rebuild independente) para o headset Fantech HG23 Octane."),
                );
                widgets::caption(
                    ui,
                    tr(app.lang, "Não modifica firmware; tema vermelho/preto modernizado com marca própria."),
                );
                widgets::caption(
                    ui,
                    tr(app.lang, "Verificação empírica: docs/EMPIRICAL_VERIFICATION.md."),
                );
                ui.add_space(theme::GAP_MD);
                if widgets::primary_button(ui, tr(app.lang, "Fechar")).clicked() {
                    app.show_about = false;
                }
            });
    }

    // Aplicar no dispositivo.
    if app.confirm_apply {
        let name = app.current().name.clone();
        egui::Window::new(tr(app.lang, "Aplicar no dispositivo"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(
                    egui::RichText::new(tf!(
                        tr(app.lang, "Gravar o perfil \"{}\" no headset?"),
                        name
                    ))
                    .color(theme::TEXT),
                );
                ui.add_space(theme::GAP_SM);
                widgets::caption(
                    ui,
                    tr(app.lang, "Isso escreve EQ no firmware (HID) e 7.1/efeito no filtro de áudio. É reversível: o EQ anterior é preservado para Desfazer."),
                );
                if app.captain_running {
                    ui.add_space(theme::GAP_SM);
                    widgets::caption(
                        ui,
                        tr(app.lang, "Aviso: o CAPTAIN Audio 7.1 oficial está em execução e pode disputar/sobrescrever comandos HID."),
                    );
                }
                ui.add_space(theme::GAP_MD);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Confirmar")).clicked() {
                        app.apply_current();
                    }
                    if widgets::ghost_button(ui, tr(app.lang, "Cancelar")).clicked() {
                        app.confirm_apply = false;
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
                        .color(theme::TEXT),
                );
                ui.add_space(theme::GAP_MD);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Excluir")).clicked() {
                        app.delete_profile(idx);
                        app.confirm_delete = None;
                    }
                    if widgets::ghost_button(ui, tr(app.lang, "Cancelar")).clicked() {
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
                    .color(theme::TEXT),
                );
                ui.add_space(theme::GAP_SM);
                widgets::caption(
                    ui,
                    tr(app.lang, "O EQ é volátil: power-cycle reseta para flat. Reaplicar grava o perfil ativo (EQ/3D/7.1/efeito/mic) com confirmação."),
                );
                ui.add_space(theme::GAP_MD);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Reaplicar")).clicked() {
                        if let Some(i) = app.active {
                            app.selected = i;
                        }
                        app.confirm_reapply = false;
                        app.confirm_apply = true;
                    }
                    if widgets::ghost_button(ui, tr(app.lang, "Agora não")).clicked() {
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
                        .color(theme::TEXT),
                );
                ui.add_space(theme::GAP_SM);
                widgets::caption(
                    ui,
                    tr(app.lang, "Isso substitui a lista atual de perfis pelos presets (FPS, Cinema, Música, Voz, Streaming)."),
                );
                ui.add_space(theme::GAP_MD);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, tr(app.lang, "Restaurar")).clicked() {
                        app.reset_to_defaults();
                        app.confirm_reset = false;
                    }
                    if widgets::ghost_button(ui, tr(app.lang, "Cancelar")).clicked() {
                        app.confirm_reset = false;
                    }
                });
            });
    }
}
