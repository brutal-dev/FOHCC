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

// ---- Chips e badges ---------------------------------------------------------

/// Chip de opção (seleção única, `aria-pressed` no handoff): 32px, raio 8,
/// meta forte; ativo = preenchido com o acento. Retorna `true` se clicado.
pub fn chip_option(ui: &mut egui::Ui, text: &str, active: bool) -> bool {
    let p = theme::pal();
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_META),
            Color32::WHITE,
        )
    });
    let w = galley.size().x + 2.0 * 12.0;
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

/// Tag informativo (não interativo): pill 22px, borda sutil, texto
/// secundário; `success=true` pinta borda/texto de sucesso (badge "ativo").
pub fn chip_tag(ui: &mut egui::Ui, text: &str, success: bool) {
    let p = theme::pal();
    let galley = ui.ctx().fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::T_META),
            Color32::WHITE,
        )
    });
    let w = galley.size().x + 2.0 * 8.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, theme::BADGE_H), egui::Sense::hover());
    let (border, txt) = if success {
        (p.success, p.success)
    } else {
        (p.border_subtle, p.text_secondary)
    };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(255),
        p.surface_card,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().add(egui::Shape::galley_with_override_text_color(
        rect.center() - galley.size() / 2.0,
        galley,
        txt,
    ));
}

// ---- Switch -----------------------------------------------------------------

/// Switch 44×24 (knob 18, pill): on = acento; off = elevated + borda sutil;
/// disabled dessaturado. Retorna `true` se mudou neste frame.
pub fn switch(ui: &mut egui::Ui, value: &mut bool, enabled: bool) -> bool {
    let p = theme::pal();
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(theme::SWITCH_W, theme::SWITCH_H),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let rounding = egui::CornerRadius::same(255);
    let (fill, border, knob) = if !enabled {
        (
            mix(if *value { p.accent } else { p.surface_elevated }, p.surface_base, 0.55),
            mix(p.border_subtle, p.surface_base, 0.55),
            mix(p.knob, p.surface_base, 0.45),
        )
    } else if *value {
        (p.accent, p.accent, p.knob)
    } else {
        (p.surface_elevated, p.border_subtle, p.knob)
    };
    ui.painter().rect(rect, rounding, fill, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let k = theme::SWITCH_KNOB;
    let cx = if *value {
        rect.right() - 2.0 - k / 2.0
    } else {
        rect.left() + 2.0 + k / 2.0
    };
    ui.painter()
        .circle(egui::pos2(cx, rect.center().y), k / 2.0, knob, egui::Stroke::NONE);
    if enabled && resp.clicked() {
        *value = !*value;
        return true;
    }
    false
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

