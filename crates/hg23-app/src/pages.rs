//! As 5 telas do "Redesign v1" (handoff Figma): Perfis, Equalizador,
//! Espacial, Microfone e Configurações. Layout em cards com header de página
//! (display + lede), chips/badges, switches 44×24, sliders com knob na borda
//! do fill e action bar sticky por página (dispatcher `action_bar`).
//!
//! Presets de forma do EQ (Flat/V-Shape/Vocal/Bass boost): conveniência de UI
//! dentro da faixa ±12 dB; a gravação no firmware continua passando pela
//! confirmação de aplicação.

use eframe::egui::{self, Align, Align2, Color32, RichText, Vec2};

use hg23_audio::ApplyScope;

use crate::{
    app::{Hg23App, Page, StatusKind},
    i18n::tr,
    tf,
    theme,
    widgets,
};

/// Presets de forma do EQ (design S2). `[gains; 5]` + rótulo literal
/// (nome de forma, não traduzido — como no design).
pub const EQ_PRESETS: [([f32; 5], &str); 4] = [
    ([0.0, 0.0, 0.0, 0.0, 0.0], "Flat"),
    ([5.0, -2.0, 0.0, -2.0, 5.0], "V-Shape"),
    ([-3.0, 0.0, 4.0, 2.0, -1.0], "Vocal"),
    ([6.0, 3.0, 0.0, 0.0, 0.0], "Bass boost"),
];

/// `ligado`/`desligado` traduzidos (chips de resumo e captions).
fn on_off(lang: crate::i18n::Lang, on: bool) -> &'static str {
    tr(lang, if on { "ligado" } else { "desligado" })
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

/// Uma linha dizendo o que o preset de forma faz — exibida embaixo dos
/// sliders quando o preset está ativo (a curva é a do preset).
fn preset_shape_desc(lang: crate::i18n::Lang, name: &str) -> &'static str {
    match name {
        "Flat" => tr(
            lang,
            "Todas as bandas em 0 dB — a resposta original do headset, sem coloração.",
        ),
        "V-Shape" => tr(
            lang,
            "Graves e agudos elevados, médios recuados — som mais encorpado para música e filmes.",
        ),
        "Vocal" => tr(
            lang,
            "Presença em 1.2k/3.6k Hz — vozes e diálogos à frente (chamadas).",
        ),
        "Bass boost" => tr(
            lang,
            "Graves e médios-graves elevados — mais corpo sem mascarar os médios.",
        ),
        _ => "",
    }
}


// ---------------------------------------------------------------------------
// S1 — Perfis
// ---------------------------------------------------------------------------

pub fn page_perfis(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::page_header(
        ui,
        tr(lang, "Perfis"),
        tr(lang, "Selecione um perfil, revise o resumo e aplique no headset."),
    );

    // Chips de resumo do perfil em edição (design: ícone de estado ao lado;
    // função ativa segue o padrão da tag "Ativo" da seleção de perfil).
    let p = app.current();
    let mic_on = p.mic.as_ref().map(|m| !m.muted).unwrap_or(false);
    // O estado mudo tem rótulo próprio ("Mic mudo"): o sufixo solto " M"
    // lia-se como erro de grafia (bug reportado pelo usuário, 2026-12-14).
    let mic_txt = match &p.mic {
        Some(m) if m.muted => tr(lang, "Mic mudo").to_string(),
        Some(m) => format!("{} {}%", tr(lang, "Mic"), m.percent),
        None => "—".into(),
    };
    // Larguras estáveis: o maior texto entre os estados do chip — a linha
    // não reflui ao alternar a função (bug do usuário, 2026-12-14).
    let eq_a = tf!(tr(lang, "EQ {}"), on_off(lang, true));
    let eq_b = tf!(tr(lang, "EQ {}"), on_off(lang, false));
    let td_a = tf!(tr(lang, "3D {}"), on_off(lang, true));
    let td_b = tf!(tr(lang, "3D {}"), on_off(lang, false));
    let sv_a = tf!(tr(lang, "7.1 {}"), on_off(lang, true));
    let sv_b = tf!(tr(lang, "7.1 {}"), on_off(lang, false));
    let mut ef_w = 0.0f32;
    for n in hg23_profile::EFFECT_NAMES {
        ef_w = ef_w.max(widgets::meta_text_width(
            ui,
            &format!("{} {}", tr(lang, "Efeito:"), tr(lang, n)),
        ));
    }
    let mic_w = widgets::meta_text_width(ui, &format!("{} {}%", tr(lang, "Mic"), 100))
        .max(widgets::meta_text_width(ui, tr(lang, "Mic mudo")));
    // Grupos = chip (texto + padding 24) + ícone 22; distribuição no rail
    // do conteúdo do card (260..w-24): indentação CARD_PAD dos dois lados,
    // gap entre grupos cresce até 40 e o resto é absorvido igualmente
    // pelos chips — os floats chegam aos dois rails do conteúdo
    // (decisão do usuário, 2026-12-14).
    const ICON_W: f32 = 22.0;
    let mut base = [
        widgets::meta_text_width(ui, &eq_a).max(widgets::meta_text_width(ui, &eq_b)) + 24.0 + ICON_W,
        widgets::meta_text_width(ui, &td_a).max(widgets::meta_text_width(ui, &td_b)) + 24.0 + ICON_W,
        widgets::meta_text_width(ui, &sv_a).max(widgets::meta_text_width(ui, &sv_b)) + 24.0 + ICON_W,
        ef_w + 24.0 + ICON_W,
        mic_w + 24.0 + ICON_W,
    ];
    let span = (w - 2.0 * theme::CARD_PAD).max(240.0);
    let sum: f32 = base.iter().sum();
    let gap_x = ((span - sum) / 4.0).clamp(theme::S3, 40.0);
    let stretch = (((span - sum) - gap_x * 4.0) / 5.0).max(0.0);
    for b in base.iter_mut() {
        *b += stretch;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
        ui.add_space(theme::CARD_PAD);
        ui.horizontal_wrapped(|ui| {
            // Gap ícone↔chip (4, dentro do widget) << gap entre grupos.
            ui.spacing_mut().item_spacing = Vec2::new(gap_x, theme::S2);
            widgets::chip_tagged_sized(
                ui,
                Some(widgets::StateIcon::Eq),
                &tf!(tr(lang, "EQ {}"), on_off(lang, p.eq.enabled)),
                p.eq.enabled,
                base[0] - ICON_W,
            );
            widgets::chip_tagged_sized(
                ui,
                Some(widgets::StateIcon::Orbit3D),
                &tf!(tr(lang, "3D {}"), on_off(lang, p.three_d)),
                p.three_d,
                base[1] - ICON_W,
            );
            widgets::chip_tagged_sized(
                ui,
                Some(widgets::StateIcon::Surround71),
                &tf!(tr(lang, "7.1 {}"), on_off(lang, p.virtual71.enabled)),
                p.virtual71.enabled,
                base[2] - ICON_W,
            );
            widgets::chip_tagged_sized(
                ui,
                Some(widgets::StateIcon::Waves),
                &format!(
                    "{} {}",
                    tr(lang, "Efeito:"),
                    tr(
                        lang,
                        hg23_profile::EFFECT_NAMES
                            .get(p.effect_mode as usize)
                            .copied()
                            .unwrap_or("?")
                    )
                ),
                p.effect_mode != 0,
                base[3] - ICON_W,
            );
            widgets::chip_tagged_sized(
                ui,
                Some(widgets::StateIcon::Mic),
                &mic_txt,
                mic_on,
                base[4] - ICON_W,
            );
        });
        ui.add_space(theme::CARD_PAD);
    });
    ui.add_space(theme::S4);

    // Card: perfil ativo (select + badge).
    widgets::card(ui, |ui| {
        let p = theme::pal();
        ui.label(
            RichText::new(tr(lang, "Perfil ativo"))
                .strong()
                .size(theme::T_META)
                .color(p.text_secondary),
        );
        ui.add_space(theme::S2);
        ui.horizontal(|ui| {
            let sel_name = app
                .profiles
                .get(app.selected)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            let combo_w = (ui.available_width() - 110.0).max(160.0);
            let names: Vec<String> = app.profiles.iter().map(|p| p.name.clone()).collect();
            // Inicia na seleção atual: `selectable_value` do egui só marca
            // mudança quando o valor DIFFERE — inicializar em 0 tornava o
            // primeiro item (FPS) não selecionável.
            let mut sel_new = app.selected;
            let chosen = widgets::select_box(
                ui,
                "profile_select",
                &sel_name,
                combo_w,
                |ui| {
                    let mut out = None;
                    for (i, n) in names.iter().enumerate() {
                        if ui.selectable_value(&mut sel_new, i, n).changed() {
                            out = Some(i);
                        }
                    }
                    out
                },
            );
            if let Some(i) = chosen {
                app.selected = i;
                app.save_config();
            }
            if app.active == Some(app.selected) {
                // Indicador do perfil ativo: o mesmo círculo verde do
                // "Conectado" da status bar + texto, sem container —
                // pedido do usuário, 2026-12-13.
                ui.add_space(theme::S2);
                widgets::status_dot(ui, p.success);
                ui.label(
                    RichText::new(tr(lang, "Ativo"))
                        .size(theme::T_META)
                        .color(p.success),
                );
            }
        });
        // Explicação de uso prático do perfil selecionado (pedido do
        // usuário, 2026-12-14): preset conhecido → uso pretendido;
        // criado/importado → "Perfil customizado".
        let desc = app
            .profiles
            .get(app.selected)
            .and_then(|p| hg23_profile::preset_key(&p.name))
            .unwrap_or("Perfil customizado: criado ou importado por você.");
        ui.add_space(theme::S2);
        ui.label(
            RichText::new(tr(lang, desc))
                .size(theme::T_META)
                .color(p.text_secondary),
        );
    });
    ui.add_space(theme::CARD_GAP);

    // Card: nome + processo alvo + browse.
    widgets::card(ui, |ui| {
        widgets::field(ui, tr(lang, "Nome:"), |ui| {
            let mut name = app.current().name.clone();
            if widgets::text_field(ui, &mut name, None, ui.available_width()) {
                let trimmed = name.trim().to_string();
                if !trimmed.is_empty() {
                    app.current_mut().name = trimmed;
                    app.save_config();
                }
            }
        });
        widgets::field(ui, tr(lang, "Processo alvo:"), |ui| {
            let mut prog = app.current().program.clone().unwrap_or_default();
            if widgets::text_field(
                ui,
                &mut prog,
                Some(tr(lang, "ex.: cs2.exe ou caminho…")),
                ui.available_width(),
            ) {
                let trimmed = prog.trim().to_string();
                app.current_mut().program =
                    if trimmed.is_empty() { None } else { Some(trimmed) };
                app.save_config();
            }
        });
        if widgets::secondary_button(ui, tr(lang, "Procurar…")).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Executável", &["exe"])
                .pick_file()
            {
                app.current_mut().program = Some(path.to_string_lossy().to_string());
                app.save_config();
            }
        }
    });
    ui.add_space(theme::CARD_GAP);

    // Card de ações (hierarquia: 1 primária; destrutivas à esquerda;
    // utilitários à direita). Os dois clusters da direita compartilham a
    // MESMA extensão (bordas esquerda/direita coincidem) e os botões de
    // cada linha se distribuem igualmente no eixo X (pedido do usuário,
    // 2026-12-14): cima em 3 colunas, baixo em 2.
    widgets::card(ui, |ui| {
        let gap = theme::S2;
        let content = ui.available_width();
        let l1 = widgets::button_text_width(ui, tr(lang, "Aplicar no dispositivo"));
        let l2 = widgets::button_text_width(ui, tr(lang, "Excluir"))
            + widgets::button_text_width(ui, tr(lang, "Restaurar padrão"))
            + gap;
        // Extensão do cluster = a menor folga disponível entre as linhas
        // (respeita o espaçamento automático do layout horizontal).
        let cluster = (content - l1 - 2.0 * gap)
            .min(content - l2 - 3.0 * gap)
            .max(160.0);
        let bw3 = (cluster - 2.0 * gap) / 3.0;
        let bw2 = (cluster - gap) / 2.0;
        ui.horizontal(|ui| {
            if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                app.confirm_apply = Some(ApplyScope::Full);
            }
            // Cluster ancorado à direita (rtl): a borda direita das duas
            // linhas coincide exatamente com o padding interno, e as
            // extensões esquerda/direita compartilham o mesmo cluster —
            // sem filler estimado (que desviava ~10px; auditoria 2026-12-14).
            // Ordem de adição espelhada: o primeiro fica à direita.
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                if widgets::semantic_button(ui, tr(lang, "+ Novo"), widgets::BtnVariant::Secondary, Some(bw3), true).clicked() {
                    app.add_profile(tf!(tr(lang, "Perfil {}"), app.profiles.len() + 1));
                }
                if widgets::semantic_button(ui, tr(lang, "Duplicar"), widgets::BtnVariant::Secondary, Some(bw3), true).clicked() {
                    app.duplicate_current();
                }
                if widgets::semantic_button(ui, tr(lang, "Salvar"), widgets::BtnVariant::Secondary, Some(bw3), true).clicked() {
                    app.save_config();
                    app.set_status(tr(lang, "Perfil salvo."), StatusKind::Ok);
                }
            });
        });
        widgets::divider(ui);
        ui.horizontal(|ui| {
            if widgets::danger_button(ui, tr(lang, "Excluir")).clicked() {
                app.confirm_delete = Some(app.selected);
            }
            if widgets::danger_button(ui, tr(lang, "Restaurar padrão")).clicked() {
                app.confirm_reset = true;
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                if widgets::semantic_button(ui, tr(lang, "Exportar JSON"), widgets::BtnVariant::Secondary, Some(bw2), true).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .set_file_name("hg23-perfis.json")
                        .save_file()
                    {
                        app.export_profiles(&path.to_string_lossy());
                    }
                }
                if widgets::semantic_button(ui, tr(lang, "Importar JSON"), widgets::BtnVariant::Secondary, Some(bw2), true).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        app.import_profiles(&path.to_string_lossy());
                    }
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// S2 — Equalizador
// ---------------------------------------------------------------------------

pub fn page_eq(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::page_header(
        ui,
        tr(lang, "Equalizador"),
        tr(lang, "EQ de 5 bandas · ganhos em dB (±12) · curva gravada no firmware do headset via HID."),
    );

    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::section_title(ui, tr(lang, "Bandas"));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                // rtl: par EQ adicionado primeiro fica à direita. Gap entre
                // grupos 24px (3× o gap interno de 8) para os pares não
                // lerem como um bloco único (draft Gestalt, 2026-12-14).
                ui.spacing_mut().item_spacing = Vec2::new(theme::S6, 0.0);
                let mut eq_en = app.current().eq.enabled;
                if widgets::state_switch_row(
                    ui,
                    widgets::StateIcon::Eq,
                    Some(tr(lang, "EQ ativo")),
                    &mut eq_en,
                    true,
                ) {
                    app.current_mut().eq.enabled = eq_en;
                    app.save_config();
                }
                let mut td = app.current().three_d;
                if widgets::state_switch_row(
                    ui,
                    widgets::StateIcon::Orbit3D,
                    Some(tr(lang, "3D espacial")),
                    &mut td,
                    true,
                ) {
                    app.current_mut().three_d = td;
                    app.save_config();
                }
            });
        });
        ui.add_space(theme::S4);

        // Presets de forma (chips option; ativo = curva atual igual ao preset).
        let bands = app.current().eq.bands_db;
        ui.horizontal(|ui| {
            widgets::meta(ui, tr(lang, "Presets"));
            ui.add_space(theme::S3);
            for (gains, name) in EQ_PRESETS.iter() {
                let active = *gains == bands;
                if widgets::chip_option(ui, name, active) {
                    app.current_mut().eq.bands_db = *gains;
                    app.save_config();
                }
                ui.add_space(theme::S2);
            }
        });
        ui.add_space(theme::S3);

        // Sliders por banda (passo 0.5 dB no design).
        let mut changed = false;
        for (i, label) in hg23_profile::BAND_LABELS.iter().enumerate() {
            changed |= widgets::accent_slider(
                ui,
                label,
                hg23_profile::DB_MIN..=hg23_profile::DB_MAX,
                &mut app.current_mut().eq.bands_db[i],
                0.5,
                |v| format!("{:+.1} dB", v),
            );
            ui.add_space(theme::S3);
        }
        if changed {
            app.save_config();
        }

        // Descrição do preset de forma ativo (embaixo dos sliders): uma linha
        // dizendo exatamente o que a curva faz. Some quando a curva é editada
        // à mão (nenhum preset casa com os ganhos atuais).
        let cur = app.current().eq.bands_db;
        if let Some((_, name)) = EQ_PRESETS.iter().find(|(g, _)| *g == cur) {
            let desc = preset_shape_desc(lang, name);
            if !desc.is_empty() {
                ui.add_space(theme::S1);
                widgets::meta(ui, format!("{} — {}", name, desc));
            }
        }
    });
    ui.add_space(theme::CARD_GAP);

    // Card da curva de resposta.
    widgets::card(ui, |ui| {
        eq_curve(ui, &app.current().eq.bands_db);
    });
}

/// Curva de resposta (eixo x = frequência log, y = dB): linha tracejada de
/// 0 dB, polilinha no acento com pontos por banda e rótulos de frequência.
fn eq_curve(ui: &mut egui::Ui, bands: &[f32; 5]) {
    let p = theme::pal();
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 140.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    let mid_y = rect.center().y;
    // linha de 0 dB tracejada
    let zero = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, mid_y - 0.5),
        egui::pos2(rect.right() - 8.0, mid_y + 0.5),
    );
    let _ = zero;
    let mut x = rect.left() + 8.0;
    while x < rect.right() - 8.0 {
        painter.line_segment(
            [egui::pos2(x, mid_y), egui::pos2((x + 4.0).min(rect.right() - 8.0), mid_y)],
            egui::Stroke::new(1.0, p.border_subtle),
        );
        x += 8.0;
    }
    // escala log de frequência
    let lmin = 20.0f32.log10();
    let lmax = 20000.0f32.log10();
    let fx = |f: f32| {
        rect.left() + 8.0 + (f.log10() - lmin) / (lmax - lmin) * (rect.width() - 16.0)
    };
    let half = rect.height() / 2.0 - 16.0;
    let dy = |db: f32| mid_y - (db / 12.0) * half;
    let mut pts = vec![egui::pos2(fx(20.0), dy(bands[0]))];
    for (i, &f) in hg23_profile::BAND_HZ.iter().enumerate() {
        pts.push(egui::pos2(fx(f as f32), dy(bands[i])));
    }
    pts.push(egui::pos2(fx(20000.0), dy(bands[4])));
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], egui::Stroke::new(1.5, p.accent));
    }
    for (i, &f) in hg23_profile::BAND_HZ.iter().enumerate() {
        painter.circle(
            egui::pos2(fx(f as f32), dy(bands[i])),
            3.0,
            p.accent,
            egui::Stroke::NONE,
        );
        painter.text(
            egui::pos2(fx(f as f32), rect.bottom() - 4.0),
            Align2::CENTER_BOTTOM,
            hg23_profile::BAND_LABELS[i],
            egui::FontId::proportional(theme::T_META),
            p.text_tertiary,
        );
    }
}

// ---------------------------------------------------------------------------
// S3 — Espacial (Virtual 7.1 + efeito)
// ---------------------------------------------------------------------------

pub fn page_espacial(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::page_header(
        ui,
        tr(lang, "Espacial"),
        tr(lang, "Surround virtual e reverb ambiental processados localmente pelo driver."),
    );

    // Banner de capacidade do filtro: indisponível ⇒ o texto é o hint
    // acionável categorizado (o que fazer), não o erro cru.
    let filter_ok = app
        .device
        .as_ref()
        .map(|d| d.filter.is_some())
        .unwrap_or(false);
    let p = theme::pal();
    let banner_txt = match app.device.as_ref().map(|d| d.filter.is_some()) {
        Some(true) => tr(lang, "Filtro de áudio (UAExt) disponível").to_string(),
        Some(false) => tf!(
            tr(lang, "Filtro de áudio indisponível — {}"),
            crate::filter_diag::text(lang, app.filter_hint)
        ),
        None => tr(lang, "Filtro de áudio indisponível — 7.1/efeito não serão gravados")
            .to_string(),
    };
    widgets::banner(
        ui,
        if filter_ok { p.info } else { p.danger },
        banner_txt,
    );
    ui.add_space(theme::CARD_GAP);

    // Card Virtual 7.1 (título + par de estado no header: ícone surround).
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::section_title(ui, tr(lang, "Virtual 7.1"));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let mut v71 = app.current().virtual71.enabled;
                if widgets::state_switch_row(
                    ui,
                    widgets::StateIcon::Surround71,
                    None,
                    &mut v71,
                    true,
                ) {
                    app.current_mut().virtual71.enabled = v71;
                    app.save_config();
                }
            });
        });
        ui.add_space(theme::S3);
        widgets::desc(
            ui,
            tr(lang, "Surround virtual 7.1 processado pelo filtro de áudio (UAExt) do driver."),
        );
    });
    ui.add_space(theme::CARD_GAP);

    // Card Efeito ambiental.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Efeito ambiental"));
        ui.add_space(theme::S2);
        widgets::desc(
            ui,
            tr(lang, "Reverb espacial processado pelo filtro de áudio. Escolha o ambiente."),
        );
        ui.add_space(theme::S4);
        widgets::field(ui, tr(lang, "Ambiente"), |ui| {
            let mode = app.current().effect_mode;
            let current_name = hg23_profile::EFFECT_NAMES
                .get(mode as usize)
                .copied()
                .unwrap_or("?");
            // Idem ao select de perfis: inicia na opção atual (senão a
            // primeira opção não é selecionável).
            let mut chosen_idx = (app.current().effect_mode as usize)
                .min(hg23_profile::EFFECT_NAMES.len().saturating_sub(1));
            let chosen = widgets::select_box(
                ui,
                "effect_mode",
                tr(lang, current_name),
                260.0,
                |ui| {
                    let mut out = None;
                    for (i, name) in hg23_profile::EFFECT_NAMES.iter().enumerate() {
                        if ui.selectable_value(&mut chosen_idx, i, tr(lang, name)).changed() {
                            out = Some(i);
                        }
                    }
                    out
                },
            );
            if let Some(i) = chosen {
                app.current_mut().effect_mode = i as u8;
                app.save_config();
            }
        });
        widgets::meta(ui, tr(lang, effect_description(app.current().effect_mode)));
    });
}

// ---------------------------------------------------------------------------
// S4 — Microfone
// ---------------------------------------------------------------------------

pub fn page_mic(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::page_header(
        ui,
        tr(lang, "Microfone"),
        tr(lang, "Dispositivo de captura e controle do mic do sistema para o headset."),
    );

    // Card: dispositivo de captura.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Dispositivo de captura"));
        ui.add_space(theme::S2);
        widgets::desc(
            ui,
            tr(lang, "O mic do headset é identificado pelo VID/PID da interface USB (mesmo match do SDK oficial)."),
        );
        if let Some(e) = &app.mic_error {
            ui.add_space(theme::S2);
            widgets::meta(ui, tf!(tr(lang, "Erro ao enumerar: {}"), e));
        }
        ui.add_space(theme::S4);
        ui.horizontal(|ui| {
            let cur_idx = app
                .mic_devices
                .iter()
                .position(|d| Some(d.id.as_str()) == app.mic_selected.as_deref())
                .unwrap_or(0);
            let label = app
                .mic_devices
                .get(cur_idx)
                .map(|d| d.label())
                .unwrap_or_else(|| tr(lang, "— nenhum dispositivo —").into());
            let labels: Vec<String> = app
                .mic_devices
                .iter()
                .map(|d| {
                    let mut txt = d.label();
                    if d.is_default {
                        txt.push_str(&format!("  {}", tr(lang, "(padrão)")));
                    }
                    txt
                })
                .collect();
            let combo_w = (ui.available_width() - 120.0).max(160.0);
            // Idem: inicia no dispositivo atualmente selecionado.
            let mut pick = cur_idx;
            let chosen = widgets::select_box(ui, "mic_device", &label, combo_w, |ui| {
                let mut out = None;
                for (i, txt) in labels.iter().enumerate() {
                    if ui.selectable_value(&mut pick, i, txt).changed() {
                        out = Some(i);
                    }
                }
                out
            });
            if let Some(i) = chosen {
                if let Some(d) = app.mic_devices.get(i) {
                    app.mic_selected = Some(d.id.clone());
                    app.save_config();
                }
            }
            if widgets::secondary_button(ui, tr(lang, "Atualizar")).clicked() {
                app.refresh_mic();
            }
        });
    });
    ui.add_space(theme::CARD_GAP);

    // Card: controle de volume/mute.
    widgets::card(ui, |ui| {
        let (dev_vol, dev_mute) = app.mic_current_state().unwrap_or((0, false));
        // Largura estável: o pior texto entre volume (0/100) e mute —
        // a linha não reflui quando o estado do sistema muda.
        let mut rb_w = 0.0f32;
        for vol in [0, 100] {
            for muted in [true, false] {
                rb_w = rb_w.max(widgets::meta_text_width(
                    ui,
                    &tf!(
                        tr(lang, "No sistema agora: {}% · {}"),
                        vol,
                        if muted {
                            tr(lang, "MUDO")
                        } else {
                            tr(lang, "ativo")
                        }
                    ),
                ));
            }
        }
        widgets::chip_tagged_sized(
            ui,
            None,
            &tf!(
                tr(lang, "No sistema agora: {}% · {}"),
                dev_vol,
                if dev_mute {
                    tr(lang, "MUDO")
                } else {
                    tr(lang, "ativo")
                }
            ),
            false,
            rb_w,
        );
        ui.add_space(theme::S4);

        let (mut percent, mut muted) = match app.current().mic {
            Some(m) => (m.percent, m.muted),
            None => (80, false),
        };
        let mut percent_f = percent as f32;
        widgets::accent_slider(
            ui,
            tr(lang, "Volume:"),
            0.0..=100.0,
            &mut percent_f,
            1.0,
            |v| format!("{:.0}%", v),
        );
        ui.add_space(theme::S3);
        // Linha Muted (design: rótulo meta à esquerda; par de estado à direita).
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "Mudo"))
                    .size(theme::T_META)
                    .color(theme::pal().text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::switch_with_icon(ui, widgets::StateIcon::Mic, &mut muted, true) {
                    // valor sincronizado abaixo (mesmo bloco de persistência).
                }
            });
        });
        percent = percent_f.round() as u8;

        let prof = app.ensure_mic_in_profile();
        if prof.percent != percent || prof.muted != muted {
            prof.percent = percent;
            prof.muted = muted;
            app.save_config();
        }

        ui.add_space(theme::S3);
        widgets::divider(ui);
        // "Detalhes técnicos": botão quiet que alterna o corpo (design S4).
        if widgets::quiet_button(ui, tr(lang, "Detalhes técnicos")).clicked() {
            app.tech_details_open = !app.tech_details_open;
        }
        if app.tech_details_open {
            ui.add_space(theme::S3);
            widgets::meta(
                ui,
                tr(lang, "Controle via endpoint de captura do Windows (família MMDevice — o mesmo caminho de COM que o programa oficial usa): volume/mute de captura, 100% reversível e sem registradores no headset."),
            );
            ui.add_space(theme::S2);
            widgets::meta(
                ui,
                tr(lang, "O original também expõe Gain/Mute/Boost do mixer USB do dispositivo (caminho winmm); verificado: neste driver o mixer só tem os controles padrão (mute/volume), sem Gain/Boost do fabricante — o endpoint continua o caminho do app; o mixer fica como complemento na CLI (`micmix`)."),
            );
        }
    });
}

// ---------------------------------------------------------------------------
// S5 — Configurações
// ---------------------------------------------------------------------------

pub fn page_config(ui: &mut egui::Ui, app: &mut Hg23App, w: f32) {
    let lang = app.lang;
    ui.set_width(w);
    widgets::page_header(
        ui,
        tr(lang, "Configurações"),
        tr(lang, "Dispositivo, idioma e informações do aplicativo."),
    );

    // Card: dispositivo.
    let connected = app.device.is_some();
    let p = theme::pal();
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::status_dot(
                ui,
                if connected { p.success } else { p.danger },
            );
            ui.add_space(theme::S2);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if connected {
                        tr(lang, "Headset HG23 conectado")
                    } else {
                        tr(lang, "Headset não encontrado")
                    })
                    .strong()
                    .size(theme::T_BODY)
                    .color(p.text_primary),
                );
                let sub = if let Some(e) = &app.device_error {
                    tf!(tr(lang, "Detalhe: {}"), e)
                } else {
                    tr(lang, "HID + filtro UAExt").to_string()
                };
                ui.label(
                    RichText::new(sub)
                        .size(theme::T_META)
                        .color(p.text_tertiary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::secondary_button(ui, tr(lang, "Reconectar")).clicked() {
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
        });
    });
    ui.add_space(theme::CARD_GAP);

    // Card: comportamento (design S5: rótulo à esquerda, par de estado à
    // direita; margem vertical 8 entre as linhas).
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "Minimizar na bandeja ao fechar"))
                    .size(theme::T_BODY)
                    .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::switch_with_icon(
                    ui,
                    widgets::StateIcon::Tray,
                    &mut app.minimize_on_close,
                    true,
                ) {
                    crate::win_close::set_minimize(app.minimize_on_close);
                    app.save_config();
                }
            });
        });
        ui.add_space(theme::S2);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "Iniciar com o sistema"))
                    .size(theme::T_BODY)
                    .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if widgets::switch_with_icon(
                    ui,
                    widgets::StateIcon::Power,
                    &mut app.start_with_system,
                    true,
                ) {
                    crate::autorun::set(app.start_with_system);
                    app.save_config();
                }
            });
        });
    });
    ui.add_space(theme::CARD_GAP);

    // Card: idioma — grid de colunas iguais (design S5: 5×2 em largura
    // cheia; chips 100% da coluna, gap 8, rótulos centrados). Responsivo:
    // o nº de colunas acompanha a largura disponível (~96px mín. por chip),
    // então janelas estreitas quebram em mais linhas em vez de vazar o card.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Idioma"));
        ui.add_space(theme::S3);
        const MIN_CHIP: f32 = 96.0;
        const COLS_MAX: usize = 5;
        let gap = theme::S2;
        let avail = ui.available_width();
        let cols = (((avail + gap) / (MIN_CHIP + gap)).floor() as usize).clamp(1, COLS_MAX);
        let col_w = (avail - gap * (cols - 1) as f32) / cols as f32;
        for (row, chunk) in crate::i18n::Lang::ALL.chunks(cols).enumerate() {
            if row > 0 {
                ui.add_space(gap);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                for lang_opt in chunk {
                    let active = app.lang == *lang_opt;
                    if widgets::chip_option_w(
                        ui,
                        lang_opt.native_name(),
                        active,
                        Some(col_w),
                    ) && !active
                    {
                        app.lang = *lang_opt;
                        // O menu do tray é nativo (Win32): avisa para
                        // reconstruir no próximo clique com o novo idioma.
                        crate::tray::set_lang(app.lang);
                        app.save_config();
                        app.set_status(tr(app.lang, "Idioma alterado."), StatusKind::Ok);
                    }
                }
            });
        }
    });
    ui.add_space(theme::CARD_GAP);

    // Card: sobre.
    widgets::card(ui, |ui| {
        widgets::section_title(ui, tr(lang, "Sobre"));
        ui.add_space(theme::S3);
        widgets::desc(
            ui,
            tr(lang, "FOHCC — Fantech Octane HG23 Control Center — controle de áudio sem firmware modificado; reconstrução independente."),
        );
        ui.add_space(theme::S3);
        widgets::meta(
            ui,
            tr(lang, "RGB: os LEDs deste firmware não são controláveis por software (espaço de registradores MCU vazio, inclusive para a DLL oficial); o liga/desliga do LED é por botão físico do headset. Por isso não há página de iluminação."),
        );
        ui.add_space(theme::S3);
        widgets::meta(
            ui,
            tf!(tr(lang, "Versão do app: {}."), env!("CARGO_PKG_VERSION")),
        );
        // Créditos de desenvolvimento (pedido do usuário, 2026-12-28).
        ui.add_space(theme::S3);
        widgets::meta(
            ui,
            tr(lang, "Desenvolvido por @brutal-dev."),
        );
    });
}

// ---------------------------------------------------------------------------
// Action bar sticky (S2/S3/S4) — dispatcher chamado pelo chrome em lib.rs.
// ---------------------------------------------------------------------------

/// Largura que um botão semantic (variant) ocupará: galley + padding 16×2,
/// mínimo 64 (mesma régua de `semantic_button`).
fn btn_width(ui: &egui::Ui, text: &str) -> f32 {
    let g = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_BODY),
            Color32::WHITE,
        )
    });
    (g.size().x + 32.0).max(64.0)
}

pub fn action_bar(page: Page, ui: &mut egui::Ui, app: &mut Hg23App) {
    let lang = app.lang;
    let p = theme::pal();
    let hint = match page {
        Page::Eq => {
            let bands = &app.current().eq.bands_db;
            if bands.iter().all(|b| *b == 0.0) {
                tr(lang, "Resposta flat = nenhuma banda reforçada ou cortada.")
            } else {
                tr(lang, "Curva personalizada — aplique para gravar no headset.")
            }
        }
        Page::Espacial => tr(lang, "Alterações valem para a sessão ativa do dispositivo."),
        Page::Mic => tr(lang, "Via endpoint de captura do Windows (MMDevice) — reversível, sem mudança de firmware."),
        _ => "",
    };
    // Coluna de conteúdo da action bar: mesma geometria do CentralPanel
    // (lib.rs) — trilho esquerdo junto ao menu (SIDEBAR_W + inset do frame
    // do painel de conteúdo), teto CONTENT_MAX e margem direita MAIN_PAD_X.
    // O painel da action bar ocupa a largura total da janela; sem essa
    // coluna, o cluster ancorava à direita da janela e "vazava" além da
    // borda dos cards quando a janela excede o teto de 920 (pedido do
    // usuário, 2026-12-18).
    let col_left = theme::SIDEBAR_W + theme::PANEL_INSET;
    let col_w = (ui.available_width() - col_left - theme::MAIN_PAD_X)
        .clamp(0.0, theme::CONTENT_MAX);
    // Botões à direita: reserva medida da largura para o hint quebrar em até
    // 2 linhas na própria coluna (design S4) em vez de vazar sob eles.
    let btn_texts: Vec<String> = match page {
        Page::Eq => vec![
            "Flat (0 dB)".to_string(),
            tr(lang, "Ler do dispositivo").to_string(),
            tr(lang, "Aplicar no dispositivo").to_string(),
        ],
        Page::Espacial => vec![tr(lang, "Aplicar no dispositivo").to_string()],
        Page::Mic => vec![
            tr(lang, "Ler do sistema").to_string(),
            tr(lang, "Aplicar agora no sistema").to_string(),
            tr(lang, "Aplicar no dispositivo").to_string(),
        ],
        _ => vec![],
    };
    let reserved: f32 = btn_texts.iter().map(|t| btn_width(ui, t)).sum::<f32>()
        + theme::S3 * (btn_texts.len().saturating_sub(1)) as f32;
    let hint_w = (col_w - reserved - theme::S4).max(240.0);
    ui.horizontal(|ui| {
        ui.add_space(col_left);
        ui.horizontal(|ui| {
            ui.set_width(col_w);
            ui.spacing_mut().item_spacing = Vec2::new(theme::S4, 0.0);
            // Bloco de largura fixa: o label quebra em N linhas na coluna do
            // hint (egui envolve no espaço disponível do bloco).
            ui.vertical(|ui| {
                ui.set_width(hint_w);
                ui.label(
                    RichText::new(hint)
                        .size(theme::T_META)
                        .color(p.text_tertiary),
                );
            });
            // rtl: primeiro adicionado fica à direita (ordem de adição:
            // Apply, secundários — na tela a primária fica à direita). O
            // cluster ancora na borda direita da coluna, que coincide com a
            // borda direita dos cards.
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(theme::S3, 0.0);
                match page {
                    Page::Eq => {
                        // Página Equalizador: grava só o EQ/3D do perfil atual.
                        if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                            app.confirm_apply = Some(ApplyScope::EqAnd3D);
                        }
                        if widgets::secondary_button(ui, tr(lang, "Ler do dispositivo")).clicked() {
                            app.read_device_eq_into_profile();
                        }
                        if widgets::secondary_button(ui, "Flat (0 dB)").clicked() {
                            for b in app.current_mut().eq.bands_db.iter_mut() {
                                *b = 0.0;
                            }
                            app.save_config();
                        }
                    }
                    Page::Espacial => {
                        if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                            app.confirm_apply = Some(ApplyScope::Full);
                        }
                    }
                    Page::Mic => {
                        if widgets::primary_button(ui, tr(lang, "Aplicar no dispositivo")).clicked() {
                            app.confirm_apply = Some(ApplyScope::Full);
                        }
                        if widgets::secondary_button(ui, tr(lang, "Aplicar agora no sistema")).clicked() {
                            let (percent, muted) = match app.current().mic {
                                Some(m) => (m.percent, m.muted),
                                None => (80, false),
                            };
                            app.apply_mic_now(percent, muted);
                        }
                        if widgets::secondary_button(ui, tr(lang, "Ler do sistema")).clicked() {
                            if let Some((v, m)) = app.mic_current_state() {
                                let prof = app.ensure_mic_in_profile();
                                prof.percent = v;
                                prof.muted = m;
                                app.save_config();
                            }
                        }
                    }
                    _ => {}
                }
            });
        });
    });
    // Sem borda superior: o design não tem linha no topo da action bar
    // (verificado em pixel scan do handoff); só a status bar tem.
}