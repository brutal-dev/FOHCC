//! As cinco páginas do app: Perfis, Equalizador, Espacial, Microfone e
//! Configurações. Cada função recebe o estado (`&mut Hg23App`) e desenha na
//! `ui` central. Widgets compartilhados vivem em `widgets.rs`; o tema em
//! `theme.rs`; ícones em `icons.rs`; idiomas em `i18n.rs`.

use eframe::egui::{self, Align, Align2, RichText, Vec2};

use crate::app::{Hg23App, StatusKind};
use crate::i18n::{tr, Lang};
use crate::tf;
use crate::{icons, theme, widgets};

/// `ligado`/`desligado` traduzidos.
fn on_off(lang: Lang, on: bool) -> &'static str {
    tr(lang, if on { "ligado" } else { "desligado" })
}

// ---------------------------------------------------------------------------
// Perfis
// ---------------------------------------------------------------------------

pub fn page_perfis(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    // Largura estável ancorada ao chrome (ver `lib.rs`): evita feedback de
    // layout dentro do ScrollArea.
    ui.set_width(w);
    ui.horizontal_top(|ui| {
        // Coluna esquerda: lista de perfis (largura fixa; o card interno
        // preenche a largura disponível da coluna, não a linha inteira).
        ui.vertical(|ui| {
            ui.set_width(theme::PERFIS_LIST_WIDTH);
            widgets::card(ui, |ui| {
                widgets::section_title(ui, tr(lang, "Perfis"));
                ui.add_space(theme::GAP_SM);
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        for i in 0..app.profiles.len() {
                            let name = app.profiles[i].name.clone();
                            let selected = app.selected == i;
                            let active = app.active == Some(i);
                            if profile_row(ui, &name, selected, active) {
                                app.selected = i;
                            }
                        }
                    });
                ui.add_space(theme::GAP_MD);
                ui.horizontal(|ui| {
                    if widgets::text_button(ui, tr(lang, "+ Novo")).clicked() {
                        app.add_profile(tf!(tr(lang, "Perfil {}"), app.profiles.len() + 1));
                    }
                    if widgets::text_button(ui, tr(lang, "Duplicar")).clicked() {
                        app.duplicate_current();
                    }
                });
                ui.add_space(theme::GAP_SM);
                if widgets::ghost_button(ui, tr(lang, "Importar JSON")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        app.import_profiles(&path.to_string_lossy());
                    }
                }
                ui.add_space(theme::GAP_SM);
                if widgets::ghost_button(ui, tr(lang, "Exportar JSON")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .set_file_name("hg23-perfis.json")
                        .save_file()
                    {
                        app.export_profiles(&path.to_string_lossy());
                    }
                }
            });
        });

        ui.add_space(theme::CARD_GAP);

        // Coluna direita: edição do perfil selecionado + ações.
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            widgets::card(ui, |ui| {
                widgets::section_title(ui, tr(lang, "Perfil selecionado"));
                ui.add_space(theme::GAP_SM);

                // Campos de formulário (padrão semântico `widgets::field`:
                // rótulo em cima, controle expansível abaixo, GAP_MD entre
                // blocos). Evita overflow e alinha os dois campos.
                widgets::field(ui, tr(lang, "Nome:"), |ui| {
                    let mut name = app.current().name.clone();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut name)
                                .desired_width(ui.available_width()),
                        )
                        .changed()
                    {
                        let trimmed = name.trim().to_string();
                        if !trimmed.is_empty() {
                            app.current_mut().name = trimmed;
                            app.save_config();
                        }
                    }
                });
                // Associação a programa (exe) em primeiro plano: digitação
                // livre (nome) ou browse do .exe (caminho completo). O campo
                // se expande; "Procurar…" tem largura fixa para não estourar
                // a linha.
                widgets::field(ui, tr(lang, "Processo alvo:"), |ui| {
                    let mut prog = app.current().program.clone().unwrap_or_default();
                    const BROWSE_W: f32 = 96.0;
                    let w = (ui.available_width() - theme::GAP_SM - BROWSE_W).max(60.0);
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut prog)
                                .desired_width(w)
                                .hint_text(tr(lang, "ex.: cs2.exe ou caminho…")),
                        )
                        .changed()
                    {
                        let trimmed = prog.trim().to_string();
                        app.current_mut().program =
                            if trimmed.is_empty() { None } else { Some(trimmed) };
                        app.save_config();
                    }
                    ui.add_space(theme::GAP_SM);
                    if widgets::fixed_button(ui, tr(lang, "Procurar…"), BROWSE_W).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Executável", &["exe"])
                            .pick_file()
                        {
                            app.current_mut().program =
                                Some(path.to_string_lossy().to_string());
                            app.save_config();
                        }
                    }
                });

                // Resumo do perfil.
                let p = app.current();
                let mic = match &p.mic {
                    Some(m) => format!(
                        "{}%{}",
                        m.percent,
                        if m.muted {
                            format!(" {}", tr(lang, "mudo"))
                        } else {
                            String::new()
                        }
                    ),
                    None => "—".into(),
                };
                widgets::caption(
                    ui,
                    format!(
                        "{} {} · {} {} · {} {} · {}: {} · {} {}",
                        tr(lang, "EQ"),
                        on_off(lang, p.eq.enabled),
                        tr(lang, "3D"),
                        on_off(lang, p.three_d),
                        tr(lang, "7.1"),
                        on_off(lang, p.virtual71.enabled),
                        tr(lang, "Efeito:"),
                        tr(lang, hg23_profile::EFFECT_NAMES
                            .get(p.effect_mode as usize)
                            .copied()
                            .unwrap_or("?")),
                        tr(lang, "Mic"),
                        mic,
                    ),
                );
                ui.add_space(theme::GAP_MD);

                // Ação principal: aplicar no dispositivo (com confirmação).
                if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                    app.confirm_apply = true;
                }
                ui.add_space(theme::GAP_SM);
                ui.horizontal(|ui| {
                    if widgets::text_button(ui, tr(lang, "Salvar")).clicked() {
                        app.save_config();
                        app.set_status(tr(lang, "Perfil salvo."), StatusKind::Ok);
                    }
                    if app.can_undo {
                        if widgets::ghost_button(ui, tr(lang, "Desfazer")).clicked() {
                            app.undo_last();
                        }
                    }
                });
                ui.add_space(theme::GAP_SM);
                ui.horizontal(|ui| {
                    if widgets::ghost_button(ui, tr(lang, "Excluir")).clicked() {
                        app.confirm_delete = Some(app.selected);
                    }
                    if widgets::ghost_button(ui, tr(lang, "Restaurar padrão")).clicked() {
                        app.confirm_reset = true;
                    }
                });
            });
        });
    });
}

/// Linha de perfil selecionável (nome + badge de ativo). Retorna `true` se clicada.
fn profile_row(ui: &mut egui::Ui, name: &str, selected: bool, active: bool) -> bool {
    let desired = ui.available_size();
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(desired.x.max(1.0), 40.0),
        egui::Sense::click(),
    );
    let clicked = resp.clicked();
    let painter = ui.painter();
    let bg = if selected {
        theme::SECONDARY_CONTAINER
    } else {
        theme::SURFACE_HIGH
    };
    let rounding = egui::CornerRadius::same(10);
    painter.rect_filled(rect, rounding, bg);
    if selected {
        painter.rect_stroke(
            rect,
            rounding,
            egui::Stroke::new(1.0, theme::PRIMARY),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(theme::T_BODY),
        if selected {
            theme::ON_SECONDARY_CONTAINER
        } else {
            theme::TEXT
        },
    );
    if active {
        painter.circle(
            egui::pos2(rect.right() - 16.0, rect.center().y),
            5.0,
            theme::ACCENT,
            egui::Stroke::NONE,
        );
    }
    clicked
}

// ---------------------------------------------------------------------------
// Equalizador
// ---------------------------------------------------------------------------

pub fn page_eq(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::section_title(ui, tr(lang, "Equalizador de 5 bandas"));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let mut enabled = app.current().eq.enabled;
                if widgets::toggle_switch(ui, tr(lang, "EQ"), &mut enabled, Some(icons::eq)) {
                    app.current_mut().eq.enabled = enabled;
                    app.save_config();
                }
                ui.add_space(theme::GAP_MD);
                let mut td = app.current().three_d;
                if widgets::toggle_switch(ui, tr(lang, "3D"), &mut td, Some(icons::three_d)) {
                    app.current_mut().three_d = td;
                    app.save_config();
                }
            });
        });
        ui.add_space(theme::GAP_MD);
        widgets::caption(
            ui,
            tr(lang, "Ganhos em dB (faixa ±12). A curva é gravada no firmware do headset via HID."),
        );
        ui.add_space(theme::GAP_XS);
        widgets::caption(
            ui,
            tr(lang, "\"3D\" = processamento espacial da marca (bit 4 de 0x129 + bit 7 de 0x18a no firmware), como no programa original."),
        );
        ui.add_space(theme::GAP_MD);

        // Sliders por banda.
        let mut changed = false;
        for (i, label) in hg23_profile::BAND_LABELS.iter().enumerate() {
            changed |= widgets::accent_slider(
                ui,
                label,
                hg23_profile::DB_MIN..=hg23_profile::DB_MAX,
                &mut app.current_mut().eq.bands_db[i],
                0.0,
                |v| format!("{:+.1} dB", v),
            );
            ui.add_space(theme::GAP_XS);
        }
        if changed {
            app.save_config();
        }

        ui.add_space(theme::GAP_MD);
        // Preview da curva.
        eq_curve(ui, &app.current().eq.bands_db);
        ui.add_space(theme::GAP_MD);

        ui.horizontal(|ui| {
            if widgets::text_button(ui, "Flat (0 dB)").clicked() {
                for b in app.current_mut().eq.bands_db.iter_mut() {
                    *b = 0.0;
                }
                app.save_config();
            }
            if widgets::text_button(ui, tr(lang, "Ler do dispositivo")).clicked() {
                app.read_device_eq_into_profile();
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                    app.confirm_apply = true;
                }
            });
        });
    });
}

/// Desenha a curva do EQ (eixo x = frequência log, y = dB) em vermelho.
fn eq_curve(ui: &mut egui::Ui, bands: &[f32; 5]) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 130.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    // fundo do card de preview
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(theme::RADIUS_INNER as u8),
        theme::SURFACE_LOW,
    );
    let mid_y = rect.center().y;
    // linha de 0 dB
    painter.line_segment(
        [
            egui::pos2(rect.left() + 8.0, mid_y),
            egui::pos2(rect.right() - 8.0, mid_y),
        ],
        egui::Stroke::new(1.0, theme::OUTLINE_VARIANT),
    );
    // escala log de frequência
    let lmin = 20.0f32.log10();
    let lmax = 20000.0f32.log10();
    let fx = |f: f32| {
        rect.left() + 8.0 + (f.log10() - lmin) / (lmax - lmin) * (rect.width() - 16.0)
    };
    let half = rect.height() / 2.0 - 10.0;
    let dy = |db: f32| mid_y - (db / 12.0) * half;
    // pontos: flat nas pontas + bandas
    let mut pts = vec![egui::pos2(fx(20.0), dy(bands[0]))];
    for (i, &f) in hg23_profile::BAND_HZ.iter().enumerate() {
        pts.push(egui::pos2(fx(f as f32), dy(bands[i])));
    }
    pts.push(egui::pos2(fx(20000.0), dy(bands[4])));
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], egui::Stroke::new(2.5, theme::ACCENT));
    }
    for (i, &f) in hg23_profile::BAND_HZ.iter().enumerate() {
        painter.circle(
            egui::pos2(fx(f as f32), dy(bands[i])),
            4.0,
            theme::ACCENT,
            egui::Stroke::NONE,
        );
        // rótulo de frequência
        painter.text(
            egui::pos2(fx(f as f32), rect.bottom() - 8.0),
            Align2::CENTER_BOTTOM,
            hg23_profile::BAND_LABELS[i],
            egui::FontId::proportional(theme::T_SMALL),
            theme::TEXT_VARIANT,
        );
    }
}

// ---------------------------------------------------------------------------
// Espacial (Virtual 7.1 + efeito)
// ---------------------------------------------------------------------------

pub fn page_espacial(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Virtual 7.1"));
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver."),
        );
        ui.add_space(theme::GAP_MD);
        let mut v71 = app.current().virtual71.enabled;
        if widgets::toggle_switch(
            ui,
            tr(lang, "Virtual 7.1"),
            &mut v71,
            Some(icons::espacial),
        ) {
            app.current_mut().virtual71.enabled = v71;
            app.save_config();
        }
    });

    ui.add_space(theme::CARD_GAP);

    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Efeito ambiental"));
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente."),
        );
        ui.add_space(theme::GAP_MD);
        let mut mode = app.current().effect_mode;
        let current_name = hg23_profile::EFFECT_NAMES
            .get(mode as usize)
            .copied()
            .unwrap_or("?");
        let mut changed = false;
        egui::ComboBox::from_id_salt("effect_mode")
            .selected_text(tr(lang, current_name))
            .width(220.0)
            .show_ui(ui, |ui| {
                for (i, name) in hg23_profile::EFFECT_NAMES.iter().enumerate() {
                    if ui
                        .selectable_value(&mut mode, i as u8, tr(lang, name))
                        .changed()
                    {
                        changed = true;
                    }
                }
            });
        if changed {
            app.current_mut().effect_mode = mode;
            app.save_config();
        }
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, effect_description(mode)),
        );
    });

    ui.add_space(theme::CARD_GAP);

    // Status do filtro + aplicar (dentro de um card, seguindo o padrão de
    // conteúdo-aninhado das demais telas).
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            let filter_ok = app
                .device
                .as_ref()
                .map(|d| d.filter.is_some())
                .unwrap_or(false);
            widgets::status_dot(
                ui,
                if filter_ok {
                    theme::SUCCESS
                } else {
                    theme::ERROR
                },
            );
            ui.label(
                RichText::new(if filter_ok {
                    tr(lang, "Filtro de áudio (UAExt) disponível")
                } else {
                    tr(lang, "Filtro de áudio indisponível — 7.1/efeito não serão gravados")
                })
                .size(theme::T_SMALL)
                .color(theme::TEXT_VARIANT),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                    app.confirm_apply = true;
                }
            });
        });
    });
}

fn effect_description(mode: u8) -> &'static str {
    match mode {
        0 => "Sem reverb — áudio direto do headset.",
        1 => "Teatro: sala grande de projeção, reverberação ampla.",
        2 => "Banheiro: reflexos rápidos e brilhantes (reverb curto).",
        3 => "Sala de estar: ambiente doméstico acolhedor.",
        4 => "Galeria de pedra: eco longo e espaçoso.",
        _ => "",
    }
}

// ---------------------------------------------------------------------------
// Microfone
// ---------------------------------------------------------------------------

pub fn page_mic(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    // Dispositivo de captura.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Dispositivo de captura"));
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)."),
        );
        ui.add_space(theme::GAP_SM);
        if let Some(e) = &app.mic_error {
            widgets::caption(ui, tf!(tr(lang, "Erro ao enumerar: {}"), e));
        }
        ui.horizontal(|ui| {
            let mut cur_idx = app
                .mic_devices
                .iter()
                .position(|d| Some(d.id.as_str()) == app.mic_selected.as_deref())
                .unwrap_or(0);
            let label = app
                .mic_devices
                .get(cur_idx)
                .map(|d| d.label())
                .unwrap_or_else(|| tr(lang, "— nenhum dispositivo —").into());
            let mut changed = false;
            egui::ComboBox::from_id_salt("mic_device")
                .selected_text(label)
                .width(360.0)
                .show_ui(ui, |ui| {
                    for (i, d) in app.mic_devices.iter().enumerate() {
                        let mut txt = d.label();
                        if d.is_default {
                            txt.push_str(&format!("  {}", tr(lang, "(padrão)")));
                        }
                        if ui.selectable_value(&mut cur_idx, i, txt).changed() {
                            changed = true;
                        }
                    }
                });
            if changed {
                if let Some(d) = app.mic_devices.get(cur_idx) {
                    app.mic_selected = Some(d.id.clone());
                    app.save_config();
                }
            }
            if widgets::text_button(ui, tr(lang, "Atualizar")).clicked() {
                app.refresh_mic();
            }
        });
    });

    ui.add_space(theme::CARD_GAP);

    // Controle de volume/mute (edita o mic do perfil em edição).
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Controle do microfone"));
        ui.add_space(theme::GAP_SM);

        // Estado atual lido do dispositivo (para exibição).
        let (dev_vol, dev_mute) = app.mic_current_state().unwrap_or((0, false));
        widgets::caption(
            ui,
            tf!(
                tr(lang, "No sistema agora: {}% · {}"),
                dev_vol,
                if dev_mute {
                    tr(lang, "MUDO")
                } else {
                    tr(lang, "ativo")
                }
            ),
        );
        ui.add_space(theme::GAP_MD);

        // Valores do perfil (cria Some se necessário) -> variáveis locais.
        let (mut percent, mut muted) = match app.current().mic {
            Some(m) => (m.percent, m.muted),
            None => (80, false),
        };

        // Volume com o mesmo padrão do EQ (coluna de rótulo + valor
        // reservado à direita; passos inteiros).
        let mut percent_f = percent as f32;
        widgets::accent_slider(
            ui,
            tr(lang, "Volume:"),
            0.0..=100.0,
            &mut percent_f,
            1.0,
            |v| format!("{:.0}%", v),
        );
        ui.add_space(theme::GAP_SM);
        widgets::toggle_switch(
            ui,
            tr(lang, "Microfone mudo"),
            &mut muted,
            Some(icons::mic),
        );
        percent = percent_f.round() as u8;

        // Escreve de volta no perfil sempre que mudar.
        let prof = app.ensure_mic_in_profile();
        if prof.percent != percent || prof.muted != muted {
            prof.percent = percent;
            prof.muted = muted;
            app.save_config();
        }

        ui.add_space(theme::GAP_MD);
        ui.horizontal(|ui| {
            if widgets::text_button(ui, tr(lang, "Ler do sistema")).clicked() {
                if let Some((v, m)) = app.mic_current_state() {
                    let prof = app.ensure_mic_in_profile();
                    prof.percent = v;
                    prof.muted = m;
                    app.save_config();
                }
            }
            if widgets::text_button(ui, tr(lang, "Aplicar agora no sistema")).clicked() {
                app.apply_mic_now(percent, muted);
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                    app.confirm_apply = true;
                }
            });
        });
        ui.add_space(theme::GAP_MD);
        widgets::caption(
            ui,
            tr(lang, "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset."),
        );
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)."),
        );
    });
}

// ---------------------------------------------------------------------------
// Configurações
// ---------------------------------------------------------------------------

pub fn page_config(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    // Status do dispositivo.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Dispositivo"));
        ui.add_space(theme::GAP_SM);
        ui.horizontal(|ui| {
            let connected = app.device.is_some();
            ui.label(
                RichText::new(if connected {
                    tr(lang, "Headset HG23 conectado (HID + filtro UAExt)")
                } else {
                    tr(lang, "Headset não encontrado")
                })
                .color(theme::TEXT),
            );
        });
        if let Some(e) = &app.device_error {
            ui.add_space(theme::GAP_XS);
            widgets::caption(ui, tf!(tr(lang, "Detalhe: {}"), e));
        }
        if let Some(dev) = app.device.as_ref() {
            if let Some(fe) = &dev.filter_error {
                ui.add_space(theme::GAP_XS);
                widgets::caption(ui, tf!(tr(lang, "Filtro: {}"), fe));
            }
        }
        ui.add_space(theme::GAP_MD);
        if widgets::text_button(ui, tr(lang, "Reconectar")).clicked() {
            app.connect_device();
            match app.device.is_some() {
                true => app.set_status(tr(lang, "Dispositivo reconectado."), StatusKind::Ok),
                false => app.set_status(
                    tf!(
                        tr(lang, "Ainda não encontrado: {}"),
                        app.device_error.clone().unwrap_or_default()
                    ),
                    StatusKind::Error,
                ),
            }
        }
    });

    ui.add_space(theme::CARD_GAP);

    // Idioma.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Idioma"));
        ui.add_space(theme::GAP_SM);
        ui.horizontal(|ui| {
            for lang_opt in [Lang::Pt, Lang::En] {
                let active = app.lang == lang_opt;
                let btn = egui::Button::new(
                    RichText::new(lang_opt.code())
                        .strong()
                        .color(if active {
                            theme::ON_PRIMARY
                        } else {
                            theme::TEXT_VARIANT
                        }),
                )
                .fill(if active {
                    theme::PRIMARY
                } else {
                    theme::SURFACE_HIGH
                })
                .stroke(egui::Stroke::NONE)
                .corner_radius(theme::RADIUS_INPUT)
                .min_size(Vec2::new(56.0, theme::BTN_H));
                if ui.add(btn).clicked() && !active {
                    app.lang = lang_opt;
                    app.save_config();
                    app.set_status(tr(app.lang, "Idioma alterado."), StatusKind::Ok);
                }
            }
        });
    });

    ui.add_space(theme::CARD_GAP);

    // Sobre / RGB.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Sobre"));
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente."),
        );
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tr(lang, "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação."),
        );
        ui.add_space(theme::GAP_SM);
        widgets::caption(
            ui,
            tf!(tr(lang, "Versão do app: {}."), env!("CARGO_PKG_VERSION")),
        );
    });

    ui.add_space(theme::CARD_GAP);

    // Atalhos.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Atalhos de teclado"));
        ui.add_space(theme::GAP_SM);
        for (combo, desc) in [
            ("Ctrl+1..5", "Alternar entre páginas"),
            ("Ctrl+Alt+1..5", "Trocar de página em segundo plano"),
            ("Ctrl+S", "Salvar perfil"),
            ("Ctrl+Enter", "Aplicar no dispositivo"),
            ("Ctrl+Z", "Desfazer última aplicação"),
        ] {
            ui.horizontal(|ui| {
                // Coluna fixa para o combo (alinha as descrições à direita).
                ui.allocate_ui_with_layout(
                    Vec2::new(120.0, 22.0),
                    egui::Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(combo)
                                .monospace()
                                .color(theme::ACCENT)
                                .size(theme::T_MONO),
                        );
                    },
                );
                ui.label(
                    RichText::new(tr(lang, desc))
                        .color(theme::TEXT_VARIANT)
                        .size(theme::T_BODY),
                );
            });
        }
    });
}