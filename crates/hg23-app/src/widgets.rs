//! Widgets compartilhados do "Redesign v1" (handoff Figma "Components").
//!
//! Hierarquia de ação: 1 botão primário por seção (`btn/Primary`),
//! secundários `btn/Secondary`, terciários `btn/Quiet`, destrutivos
//! `btn/Danger`. Chips (tag informativo / option seleção única), switch
//! 44×24, slider com knob centrado na borda do fill, banner de capacidade,
//! action bar sticky e status bar. Estados: hover clareia, pressed escurece
//! (+1px no texto), disabled opacidade 45%.

use eframe::egui::{self, Align, Align2, Color32, RichText, Vec2};

use crate::theme;

// ---- Superfícies -----------------------------------------------------------

/// Card: superfície card + borda sutil + raio 12 + padding 24.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let p = theme::pal();
    let frame = egui::Frame::group(ui.style())
        .fill(p.surface_card)
        .stroke(egui::Stroke::new(1.0, p.border_subtle))
        .corner_radius(theme::R_LG)
        .inner_margin(theme::CARD_PAD);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// Banner de capacidade (dot colorido + texto meta sobre elevated).
pub fn banner(ui: &mut egui::Ui, dot: Color32, text: impl Into<String>) {
    let p = theme::pal();
    let frame = egui::Frame::group(ui.style())
        .fill(p.surface_elevated)
        .stroke(egui::Stroke::new(1.0, p.border_subtle))
        .corner_radius(theme::R_MD)
        .inner_margin(egui::Margin::symmetric(theme::S4 as i8, theme::S3 as i8));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            status_dot(ui, dot);
            ui.add_space(theme::S2);
            ui.label(RichText::new(text.into()).size(theme::T_META).color(p.text_secondary));
        });
    });
}

/// Título de card (título 20 forte).
pub fn section_title(ui: &mut egui::Ui, text: impl Into<String>) {
    let p = theme::pal();
    ui.label(
        RichText::new(text)
            .strong()
            .size(theme::T_TITLE)
            .color(p.text_primary),
    );
}

/// Descrição de card (corpo secundário).
pub fn desc(ui: &mut egui::Ui, text: impl Into<String>) {
    let p = theme::pal();
    ui.label(
        RichText::new(text.into())
            .size(theme::T_BODY)
            .color(p.text_secondary),
    );
}

/// Texto meta (12, terciário) — notas de rodapé de card e helpers.
pub fn meta(ui: &mut egui::Ui, text: impl Into<String>) {
    let p = theme::pal();
    ui.label(
        RichText::new(text.into())
            .size(theme::T_META)
            .color(p.text_tertiary),
    );
}

/// Cabeçalho de página: display 28 forte + lede (corpo secundário).
pub fn page_header(ui: &mut egui::Ui, title: impl Into<String>, lede: impl Into<String>) {
    let p = theme::pal();
    // Margem-top do título: folga para as ascendentes (l, f, ponto do i),
    // que ultrapassam a caixa alta, mais o respiro acima do cabeçalho
    // calibrado com o usuário (8px; pedidos de 2026-12-14).
    ui.add_space(8.0);
    ui.label(
        RichText::new(title.into())
            .strong()
            .size(theme::T_DISPLAY)
            .color(p.text_primary),
    );
    ui.add_space(theme::S2);
    ui.label(
        RichText::new(lede.into())
            .size(theme::T_BODY)
            .color(p.text_secondary),
    );
    ui.add_space(theme::S5);
}

/// Separador horizontal sutil (1px).
pub fn divider(ui: &mut egui::Ui) {
    let p = theme::pal();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border_subtle);
    ui.add_space(theme::S3);
}

/// Ponto de status colorido (8px).
pub fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
    ui.painter()
        .circle(rect.center(), 4.0, color, egui::Stroke::NONE);
}

// ---- Botões -----------------------------------------------------------------

/// Variantes semânticas de botão (a cor carrega o significado da ação).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnVariant {
    /// Ação principal (preenchido com o acento).
    Primary,
    /// Ação neutra (superfície elevated + borda sutil).
    Secondary,
    /// Ação terciária (texto sobre transparente).
    Quiet,
    /// Ação destrutiva (texto na cor de erro).
    Danger,
}

fn mix(c: Color32, target: Color32, f: f32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 + (target.r() as f32 - c.r() as f32) * f) as u8,
        (c.g() as f32 + (target.g() as f32 - c.g() as f32) * f) as u8,
        (c.b() as f32 + (target.b() as f32 - c.b() as f32) * f) as u8,
    )
}

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Opacidade de disabled (45% no handoff).
const DISABLED_ALPHA: u8 = 115;

impl BtnVariant {
    /// `(fill, texto, contorno, alpha)` para o estado `(hover, pressed)`.
    fn palette(self, hovered: bool, pressed: bool) -> (Color32, Color32, Option<Color32>, u8) {
        let p = theme::pal();
        match self {
            BtnVariant::Primary => {
                let fill = if pressed {
                    p.accent_pressed
                } else if hovered {
                    p.accent_hover
                } else {
                    p.accent
                };
                (fill, p.on_accent, None, 255)
            }
            BtnVariant::Secondary => {
                let fill = if pressed {
                    mix(p.surface_elevated, p.surface_base, 0.25)
                } else if hovered {
                    p.surface_card
                } else {
                    p.surface_elevated
                };
                (fill, p.text_primary, Some(p.border_subtle), 255)
            }
            BtnVariant::Quiet => {
                let fill = if hovered || pressed {
                    p.surface_elevated
                } else {
                    Color32::TRANSPARENT
                };
                let txt = if hovered || pressed {
                    p.text_primary
                } else {
                    p.text_secondary
                };
                (fill, txt, None, 255)
            }
            BtnVariant::Danger => {
                let fill = if hovered || pressed {
                    with_alpha(p.danger, 32)
                } else {
                    Color32::TRANSPARENT
                };
                (fill, p.danger, None, 255)
            }
        }
    }
}

/// Núcleo semântico: altura/padding uniformes, largura por conteúdo (mínimo)
/// ou fixa; hover/pressed pintados à mão; disabled a 45% sem interação.
pub fn semantic_button(
    ui: &mut egui::Ui,
    text: &str,
    variant: BtnVariant,
    width: Option<f32>,
    enabled: bool,
) -> egui::Response {
    const PAD_X: f32 = 16.0;
    const MIN_W: f32 = 64.0;
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_BODY),
            Color32::WHITE,
        )
    });
    let w = width.unwrap_or((galley.size().x + 2.0 * PAD_X).max(MIN_W));
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, theme::BTN_H), sense);
    let pressed = enabled && resp.is_pointer_button_down_on();
    let (fill, text_col, stroke, alpha) = variant.palette(resp.hovered() && enabled, pressed);
    let fill = if enabled { fill } else { with_alpha(fill, DISABLED_ALPHA) };
    let text_col = if enabled { text_col } else { with_alpha(text_col, DISABLED_ALPHA) };
    let stroke = stroke.map(|s| {
        if enabled {
            s
        } else {
            with_alpha(s, DISABLED_ALPHA)
        }
    });
    let _ = alpha;
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(theme::R_MD as u8),
        fill,
        egui::Stroke::new(1.0, stroke.unwrap_or(Color32::TRANSPARENT)),
        egui::StrokeKind::Inside,
    );
    let mut center = rect.center();
    if pressed {
        center.y += 1.0; // feedback "on-click"
    }
    // Override do texto: `Painter::galley` trata a cor como fallback (o
    // galley vem medido com branco); sem override o texto sairia branco.
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        center - galley.size() / 2.0,
        galley,
        text_col,
    ));
    if !enabled {
        // Nunca reporta clique quando desabilitado.
        return resp;
    }
    resp
}

/// Ação principal (preenchida com o acento).
pub fn primary_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let t = text.into();
    semantic_button(ui, &t, BtnVariant::Primary, None, true)
}

/// Ação neutra (elevated + borda sutil).
pub fn secondary_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let t = text.into();
    semantic_button(ui, &t, BtnVariant::Secondary, None, true)
}

/// Ação terciária (texto sobre transparente).
pub fn quiet_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let t = text.into();
    semantic_button(ui, &t, BtnVariant::Quiet, None, true)
}

/// Ação destrutiva (texto na cor de erro).
pub fn danger_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let t = text.into();
    semantic_button(ui, &t, BtnVariant::Danger, None, true)
}

/// Option de duas linhas para a selection-list: título (corpo) + resumo
/// breve (meta, terciário) com quebra de linha. Retorna `true` se clicado
/// (dropdown de perfis; pedido do usuário, 2026-12-14).
pub fn list_option_2line(ui: &mut egui::Ui, selected: bool, title: &str, sub: &str) -> bool {
    let p = theme::pal();
    let avail = ui.available_width();
    let (title_g, sub_g) = ui.ctx().fonts_mut(|f| {
        (
            f.layout_no_wrap(
                title.to_string(),
                egui::FontId::proportional(theme::T_BODY),
                Color32::WHITE,
            ),
            f.layout(
                sub.to_string(),
                egui::FontId::proportional(theme::T_META),
                Color32::WHITE,
                (avail - 20.0).max(40.0),
            ),
        )
    });
    const PAD_Y: f32 = 7.0;
    const GAP: f32 = 2.0;
    let h = PAD_Y * 2.0 + title_g.size().y + GAP + sub_g.size().y;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(avail.max(1.0), h), egui::Sense::click());
    let bg = if selected {
        Some(p.surface_elevated)
    } else if resp.hovered() {
        Some(p.surface_card)
    } else {
        None
    };
    if let Some(fill) = bg {
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(theme::R_MD as u8),
            fill,
            egui::Stroke::NONE,
            egui::StrokeKind::Inside,
        );
    }
    let x = rect.left() + 10.0;
    let title_h = title_g.size().y;
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        egui::pos2(x, rect.top() + PAD_Y),
        title_g,
        if selected { p.text_primary } else { p.text_secondary },
    ));
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        egui::pos2(x, rect.top() + PAD_Y + title_h + GAP),
        sub_g,
        p.text_tertiary,
    ));
    resp.clicked()
}

/// Largura do texto meta (12) — o chamador mede larguras estáveis de
/// chips/badges sem precisar alocar widgets.
pub fn meta_text_width(ui: &egui::Ui, text: &str) -> f32 {
    ui.ctx()
        .fonts_mut(|f| {
            f.layout_no_wrap(
                text.to_string(),
                egui::FontId::proportional(theme::T_META),
                Color32::WHITE,
            )
        })
        .size()
        .x
}

/// Largura que `semantic_button` daria ao texto (conteúdo + padding,
/// mínimo 64) — o chamador replica a métrica para alinhar extensões.
pub fn button_text_width(ui: &egui::Ui, text: &str) -> f32 {
    let g = ui.ctx()
        .fonts_mut(|f| {
            f.layout_no_wrap(
                text.to_string(),
                egui::FontId::proportional(theme::T_BODY),
                Color32::WHITE,
            )
        })
        .size()
        .x;
    (g + 2.0 * 16.0).max(64.0)
}

// ---- Chips e badges ---------------------------------------------------------

/// Chip de opção (seleção única, `aria-pressed` no handoff): 32px, raio 8,
/// meta forte; ativo = preenchido com o acento. Retorna `true` se clicado.
pub fn chip_option(ui: &mut egui::Ui, text: &str, active: bool) -> bool {
    chip_option_w(ui, text, active, None)
}

/// Chip de opção com largura fixa (grid 5×2 de idiomas: colunas iguais).
pub fn chip_option_w(ui: &mut egui::Ui, text: &str, active: bool, width: Option<f32>) -> bool {
    let p = theme::pal();
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_META),
            Color32::WHITE,
        )
    });
    let w = width.unwrap_or(galley.size().x + 2.0 * 12.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, theme::CHIP_H), egui::Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let (fill, txt) = if active {
        (
            if pressed { p.accent_pressed } else { p.accent },
            p.on_accent,
        )
    } else {
        (
            if resp.hovered() { p.surface_card } else { p.surface_elevated },
            if resp.hovered() { p.text_primary } else { p.text_secondary },
        )
    };
    let stroke = if active { p.accent } else { p.border_subtle };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(theme::R_MD as u8),
        fill,
        egui::Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    );
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        rect.center() - galley.size() / 2.0,
        galley,
        txt,
    ));
    resp.clicked()
}

/// Chip de resumo de estado (design S1/S4): `[ícone opcional 18][gap 8]` +
/// chip 32px **pill** em ambos os estados; o estado é só cor — ativa =
/// fundo de card + borda/texto de sucesso (mesma linguagem verde do
/// indicador "Ativo" do perfil); inativa = neutral elevated. O ícone (se
/// houver) segue o estado (sucesso quando on, tertiary quando off).
/// Largura FIXA do chip: o chamador mede o pior texto entre os estados do
/// chip, para a linha não refluir ao alternar o estado (bug reportado pelo
/// usuário, 2026-12-14).
pub fn chip_tagged_sized(
    ui: &mut egui::Ui,
    icon: Option<StateIcon>,
    text: &str,
    on: bool,
    chip_w: f32,
) {
    let p = theme::pal();
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_META),
            Color32::WHITE,
        )
    });
    let icon_w = if icon.is_some() {
        theme::ICON_SIZE + theme::S2
    } else {
        0.0
    };
    let (total, _) = ui.allocate_exact_size(
        Vec2::new(icon_w + chip_w, theme::CHIP_H),
        egui::Sense::hover(),
    );
    if let Some(kind) = icon {
        let ir = egui::Rect::from_center_size(
            egui::pos2(total.left() + theme::ICON_SIZE / 2.0, total.center().y),
            Vec2::splat(theme::ICON_SIZE),
        );
        draw_state_icon(ui.painter(), kind, ir, on);
    }
    let cr = egui::Rect::from_min_max(
        egui::pos2(total.left() + icon_w, total.top()),
        egui::pos2(total.right(), total.bottom()),
    );
    // Pill em ambos os estados (raio da tag "Ativo" da selection-list de
    // perfil); o estado é só cor — ativa = fundo de card + borda/texto de
    // sucesso, inativa = neutral elevated (pedido do usuário, 2026-12-13).
    let (fill, border, txt) = if on {
        (p.surface_card, p.success, p.success)
    } else {
        (p.surface_elevated, p.border_subtle, p.text_secondary)
    };
    ui.painter().rect(
        cr,
        egui::CornerRadius::same(255),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        cr.center() - galley.size() / 2.0,
        galley,
        txt,
    ));
}

/// Toggle de tema da topbar (design `.theme-toggle`): pill 28px, transparente
/// + borda sutil, meta secundário + ícone monoline à esquerda do rótulo.
/// Retorna `true` se clicado.
pub fn theme_toggle(
    ui: &mut egui::Ui,
    text: &str,
    icon: fn(&egui::Painter, egui::Rect, Color32),
) -> bool {
    const PAD_X: f32 = 12.0;
    const GAP: f32 = 6.0;
    let p = theme::pal();
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_META),
            Color32::WHITE,
        )
    });
    let icon_sz = theme::ICON_SIZE - 2.0;
    let group_w = icon_sz + GAP + galley.size().x;
    let w = group_w + 2.0 * PAD_X;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), egui::Sense::click());
    let hovered = resp.hovered();
    let fill = if hovered {
        p.surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    let txt = if hovered { p.text_primary } else { p.text_secondary };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(255),
        fill,
        egui::Stroke::new(1.0, p.border_subtle),
        egui::StrokeKind::Inside,
    );
    // Ícone + rótulo pintados direto (padrão `nav_item`: um único rect de
    // click é dono do botão inteiro — widgets filhos roubariam a interação).
    let start_x = rect.center().x - group_w / 2.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(start_x, rect.center().y - icon_sz / 2.0),
        Vec2::splat(icon_sz),
    );
    icon(ui.painter(), icon_rect, txt);
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        egui::pos2(start_x + icon_sz + GAP, rect.center().y - galley.size().y / 2.0),
        galley,
        txt,
    ));
    resp.clicked()
}

// ---- Switch -----------------------------------------------------------------

/// Pinta o switch 44×24 (knob 18, pill) num retângulo: on = verde contido
/// (`switch_on_track`); off = elevated + borda sutil; disabled dessaturado.
/// No light o knob ganha anel 1.5px de sucesso; no dark, sem anel.
fn paint_switch(p: &theme::Palette, painter: &egui::Painter, rect: egui::Rect, value: bool, enabled: bool) {
    let rounding = egui::CornerRadius::same(255);
    let (fill, border, knob, ring) = if !enabled {
        (
            mix(if value { p.switch_on_track } else { p.surface_elevated }, p.surface_base, 0.55),
            mix(p.border_subtle, p.surface_base, 0.55),
            mix(p.knob, p.surface_base, 0.45),
            Color32::TRANSPARENT,
        )
    } else if value {
        (p.switch_on_track, p.switch_on_track, p.knob, p.switch_on_knob_ring)
    } else {
        (p.surface_elevated, p.border_subtle, p.knob, Color32::TRANSPARENT)
    };
    painter.rect(rect, rounding, fill, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let k = theme::SWITCH_KNOB;
    let cx = if value {
        rect.right() - 2.0 - k / 2.0
    } else {
        rect.left() + 2.0 + k / 2.0
    };
    let knob_stroke = if ring.a() > 0 {
        egui::Stroke::new(1.5, ring)
    } else {
        egui::Stroke::NONE
    };
    painter.circle(egui::pos2(cx, rect.center().y), k / 2.0, knob, knob_stroke);
}

/// Switch isolado. Retorna `true` se mudou neste frame.
pub fn switch(ui: &mut egui::Ui, value: &mut bool, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(theme::SWITCH_W, theme::SWITCH_H),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    paint_switch(&theme::pal(), ui.painter(), rect, *value, enabled);
    if enabled && resp.clicked() {
        *value = !*value;
        return true;
    }
    false
}

/// Par de estado (design `.pair`): ícone monoline 18px + switch, gap 8.
/// A cor do ícone segue o estado (success quando on, tertiary quando off).
pub fn switch_with_icon(
    ui: &mut egui::Ui,
    icon: StateIcon,
    value: &mut bool,
    enabled: bool,
) -> bool {
    let total_w = theme::ICON_SIZE + theme::S2 + theme::SWITCH_W;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(total_w, theme::SWITCH_H.max(theme::ICON_SIZE)),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let cy = rect.center().y;
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + theme::ICON_SIZE / 2.0, cy),
        Vec2::splat(theme::ICON_SIZE),
    );
    draw_state_icon(ui.painter(), icon, icon_rect, *value);
    let sw_rect = egui::Rect::from_min_max(
        egui::pos2(rect.right() - theme::SWITCH_W, cy - theme::SWITCH_H / 2.0),
        egui::pos2(rect.right(), cy + theme::SWITCH_H / 2.0),
    );
    paint_switch(&theme::pal(), ui.painter(), sw_rect, *value, enabled);
    if enabled && resp.clicked() {
        *value = !*value;
        return true;
    }
    false
}

/// Linha de par de estado: `[ícone][switch][rótulo]` (design S2: rótulo à
/// direita do switch; gap 8). Retorna `true` se o switch mudou.
pub fn state_switch_row(
    ui: &mut egui::Ui,
    icon: StateIcon,
    label: Option<&str>,
    value: &mut bool,
    enabled: bool,
) -> bool {
    let p = theme::pal();
    let mut changed = false;
    // rtl: rótulo adicionado primeiro fica à direita do switch.
    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(theme::S2, 0.0);
        if let Some(l) = label {
            ui.label(
                RichText::new(l)
                    .size(theme::T_BODY)
                    .color(if enabled { p.text_secondary } else { p.text_tertiary }),
            );
        }
        changed = switch_with_icon(ui, icon, value, enabled);
    });
    changed
}

/// Linha switch: rótulo à esquerda (corpo), switch à direita.
pub fn switch_row(ui: &mut egui::Ui, label: &str, value: &mut bool, enabled: bool) -> bool {
    let p = theme::pal();
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::T_BODY)
                .color(if enabled { p.text_primary } else { p.text_tertiary }),
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            changed = switch(ui, value, enabled);
        });
    });
    changed
}

// ---- Ícones de estado -------------------------------------------------------

/// Ícones monoline 18px de estado das funções (handoff: EQ = barras;
/// 3D = órbita; 7.1 = surround; Efeito = ondas; Mic = cápsula+haste+base).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateIcon {
    Eq,
    Orbit3D,
    Surround71,
    Waves,
    Mic,
    /// S5: seta para a bandeja (minimizar ao fechar).
    Tray,
    /// S5: símbolo de energia (iniciar com o sistema).
    Power,
}

/// Pinta o ícone de estado (viewBox 18×18 escalado ao rect): cor = sucesso
/// quando `on`, tertiary quando off (nunca só cor: forma + switch confirmam).
pub fn draw_state_icon(painter: &egui::Painter, kind: StateIcon, rect: egui::Rect, on: bool) {
    let p = theme::pal();
    let col = if on { p.success } else { p.text_tertiary };
    let s = rect.width() / 18.0;
    let pt = |x: f32, y: f32| egui::pos2(rect.left() + x * s, rect.top() + y * s);
    let stroke = egui::Stroke::new(1.5 * s, col);
    match kind {
        StateIcon::Eq => {
            for (x, y0, y1) in [(4.0f32, 6.0f32, 12.0f32), (9.0, 4.0, 14.0), (14.0, 8.0, 12.0)] {
                painter.line_segment([pt(x, y0), pt(x, y1)], stroke);
            }
        }
        StateIcon::Orbit3D => {
            painter.circle(pt(9.0, 9.0), 7.0 * s, Color32::TRANSPARENT, stroke);
            painter.circle_filled(pt(9.0, 9.0), 2.0 * s, col);
        }
        StateIcon::Surround71 => {
            painter.circle(pt(9.0, 9.0), 7.0 * s, Color32::TRANSPARENT, stroke);
            for (x, y) in [(1.8f32, 9.0f32), (16.2, 9.0), (9.0, 1.8), (9.0, 16.2)] {
                painter.circle_filled(pt(x, y), 1.2 * s, col);
            }
        }
        StateIcon::Waves => {
            painter.circle(pt(9.0, 9.0), 6.0 * s, Color32::TRANSPARENT, stroke);
            painter.circle(pt(9.0, 9.0), 3.0 * s, Color32::TRANSPARENT, stroke);
        }
        StateIcon::Mic => {
            let cap = egui::Rect::from_min_max(pt(6.0, 1.0), pt(12.0, 10.0));
            painter.rect(
                cap,
                egui::CornerRadius::same((3.0 * s) as u8),
                Color32::TRANSPARENT,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([pt(9.0, 10.0), pt(9.0, 13.0)], stroke);
            painter.line_segment([pt(5.0, 13.0), pt(13.0, 13.0)], stroke);
        }
        StateIcon::Tray => {
            // Seta descendente + barra da bandeja (design S5).
            painter.line_segment([pt(9.0, 1.0), pt(9.0, 9.0)], stroke);
            painter.line_segment([pt(5.5, 6.5), pt(9.0, 10.0)], stroke);
            painter.line_segment([pt(9.0, 10.0), pt(12.5, 6.5)], stroke);
            painter.line_segment([pt(3.0, 14.5), pt(15.0, 14.5)], stroke);
        }
        StateIcon::Power => {
            // Círculo + haste (design S5).
            painter.circle(pt(9.0, 10.0), 6.0 * s, Color32::TRANSPARENT, stroke);
            painter.line_segment([pt(9.0, 2.0), pt(9.0, 9.0)], stroke);
        }
    }
}

// ---- Slider -----------------------------------------------------------------

/// Slider do design: `[rótulo 72 | trilho flex | valor 64]`; trilho 10px
/// pill (elevated) com fill no acento e knob 16px branco centrado na borda
/// do fill. `step` quantiza; `fmt` formata o valor (leitura única à direita).
pub fn accent_slider(
    ui: &mut egui::Ui,
    label: &str,
    range: std::ops::RangeInclusive<f32>,
    value: &mut f32,
    step: f32,
    fmt: impl Fn(f32) -> String,
) -> bool {
    const GAP: f32 = 12.0;
    const ROW_H: f32 = 24.0;

    let p = theme::pal();
    let total = ui.available_width();
    let track_w =
        (total - theme::SLIDER_LABEL_W - theme::SLIDER_VALUE_W - 2.0 * GAP).max(40.0);
    let mut changed = false;

    ui.horizontal(|ui| {
        // Espaçamento explícito entre as três colunas (evita feedback de
        // largura com `item_spacing` automático do layout horizontal).
        ui.spacing_mut().item_spacing = Vec2::new(GAP, 0.0);
        let (label_rect, _) = ui.allocate_exact_size(
            Vec2::new(theme::SLIDER_LABEL_W, ROW_H),
            egui::Sense::hover(),
        );
        ui.painter().text(
            egui::pos2(label_rect.left(), label_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(theme::T_META),
            p.text_secondary,
        );

        let (track, resp) = ui.allocate_exact_size(Vec2::new(track_w, ROW_H), egui::Sense::click_and_drag());
        let mid = egui::pos2(track.center().x, track.center().y);
        let rail =
            egui::Rect::from_center_size(mid, Vec2::new(track_w, theme::TRACK_H));
        let rounding = egui::CornerRadius::same(255);
        ui.painter().rect_filled(rail, rounding, p.surface_elevated);
        let (min, max) = (*range.start(), *range.end());
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        let knob_x = rail.left() + t * rail.width();
        if t > 0.0 {
            let fill = egui::Rect::from_min_max(
                egui::pos2(rail.left(), rail.top()),
                egui::pos2(knob_x, rail.bottom()),
            );
            ui.painter().rect_filled(fill, rounding, p.accent);
        }
        // Knob centrado na borda do fill (correção do rascunho): anel sutil
        // escuro para separação sobre o fill.
        ui.painter().circle(
            egui::pos2(knob_x, mid.y),
            theme::SLIDER_KNOB / 2.0,
            p.knob,
            egui::Stroke::new(1.0, with_alpha(Color32::BLACK, 46)),
        );
        if resp.clicked() || resp.dragged() {
            if let Some(ptr) = resp.interact_pointer_pos() {
                let tt = ((ptr.x - rail.left()) / rail.width()).clamp(0.0, 1.0);
                let mut v = min + tt * (max - min);
                if step > 0.0 {
                    v = (v / step).round() * step;
                }
                v = v.clamp(min, max);
                if (v - *value).abs() > f32::EPSILON {
                    *value = v;
                    changed = true;
                }
            }
        }

        let (value_rect, _) = ui.allocate_exact_size(
            Vec2::new(theme::SLIDER_VALUE_W, ROW_H),
            egui::Sense::hover(),
        );
        ui.painter().text(
            egui::pos2(value_rect.right(), value_rect.center().y),
            Align2::RIGHT_CENTER,
            fmt(*value),
            egui::FontId::proportional(theme::T_BODY),
            p.text_primary,
        );
    });
    changed
}

// ---- Campos de controle (semântica do design) --------------------------------
//
// Botões, inputs e selects compartilham a MESMA régua: altura 36, raio 8,
// padding 12; a diferença é a superfície (botão: acento/elevated; entrada e
// lista: sunken + borda sutil), como nos tokens `.btn`/`.input`/`select`.

/// Campo de texto (design `.input`): h36, raio 8, fundo sunken, borda sutil,
/// padding 12, corpo na cor primária. Retorna `true` se o texto mudou.
pub fn text_field(
    ui: &mut egui::Ui,
    buf: &mut String,
    hint: Option<&'static str>,
    width: f32,
) -> bool {
    let p = theme::pal();
    let mut te = egui::TextEdit::singleline(buf)
        .font(egui::FontId::proportional(theme::T_BODY))
        .text_color(p.text_primary)
        .frame(
            egui::Frame::default()
                .fill(p.surface_sunken)
                .stroke(egui::Stroke::new(1.0, p.border_subtle))
                .corner_radius(theme::R_MD)
                .inner_margin(egui::Margin::symmetric(12, 0)),
        )
        .min_size(Vec2::new(width, theme::BTN_H))
        .align(Align2::LEFT_CENTER);
    if let Some(h) = hint {
        te = te.hint_text(h);
    }
    ui.add(te).changed()
}

/// Select/lista (design `select`): gatilho na régua dos botões (h36, raio 8,
/// padding 12) com fundo sunken + borda sutil; a lista abre como popup.
/// `add_options` desenha as opções no popup e devolve o índice escolhido.
pub fn select_box(
    ui: &mut egui::Ui,
    id_salt: &str,
    selected: &str,
    width: f32,
    add_options: impl FnOnce(&mut egui::Ui) -> Option<usize>,
) -> Option<usize> {
    let p = theme::pal();
    let prev: egui::Style = ui.style().as_ref().clone();
    {
        let s = ui.style_mut();
        s.visuals.widgets.inactive.bg_fill = p.surface_sunken;
        s.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, p.border_subtle);
        s.visuals.widgets.hovered.bg_fill = mix(p.surface_sunken, p.surface_elevated, 0.5);
        s.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, p.border_subtle);
        s.visuals.widgets.active.bg_fill = p.surface_sunken;
        s.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, p.border_subtle);
        // Paridade com os botões (mesma régua: raio 8) — select e botão da
        // mesma linha parecem da mesma família de controle.
        let r = egui::CornerRadius::same(theme::R_MD as u8);
        s.visuals.widgets.inactive.corner_radius = r;
        s.visuals.widgets.hovered.corner_radius = r;
        s.visuals.widgets.active.corner_radius = r;
        // O gatilho do ComboBox em egui 0.38 é um botão de "átomos" cujo
        // min_size vertical vem de `spacing.interact_size.y` (default 20 —
        // bem abaixo da régua dos botões): pinado em BTN_H para a
        // paridade de altura na linha. O padding vertical soma POR CIMA do
        // min_size, por isso fica 0.
        s.spacing.interact_size.y = theme::BTN_H;
        s.spacing.button_padding = Vec2::new(12.0, 0.0);
    }
    let mut chosen = None;
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(selected)
        .width(width)
        .show_ui(ui, |ui| {
            // As options medem altura pela mesma régua (`interact_size.y`):
            // pinado em OPTION_H (39px, spec do design) só dentro do popup —
            // o gatilho fica em BTN_H.
            ui.style_mut().spacing.interact_size.y = theme::OPTION_H;
            chosen = add_options(ui);
        });
    *ui.style_mut() = prev;
    chosen
}

// ---- Campo ------------------------------------------------------------------

/// Campo de formulário: rótulo visível sempre (meta forte secundário em
/// cima), controle abaixo preenchendo a largura; bloco com respiro semântico.
pub fn field(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    let p = theme::pal();
    ui.label(
        RichText::new(label)
            .strong()
            .size(theme::T_META)
            .color(p.text_secondary),
    );
    ui.add_space(theme::S2);
    ui.horizontal(|ui| add(ui));
    ui.add_space(theme::S4);
}

