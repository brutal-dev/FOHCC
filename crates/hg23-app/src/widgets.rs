//! Widgets compartilhados (minimalistas, tema vermelho/preto) do app HG23.
//!
//! Helpers pequenos para manter as páginas limpas: cards arredondados,
//! botões primário/ghost, linhas de switch, títulos de seção e o slider de
//! destaque do EQ (trilho vermelho).

use eframe::egui::{self, Align, Align2, Color32, RichText, Vec2};

use crate::theme;

/// Um card arredondado (superfície container + padding) envolvendo `add`.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::group(ui.style())
        .fill(theme::SURFACE_CONTAINER)
        .corner_radius(theme::RADIUS_CARD)
        .inner_margin(theme::CARD_PAD);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// Título de seção (texto forte, cor de texto).
pub fn section_title(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text)
            .strong()
            .size(theme::T_SECTION)
            .color(theme::TEXT),
    );
    ui.add_space(theme::GAP_SM);
}

/// Texto de apoio (secundário, menor).
pub fn caption(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text)
            .size(theme::T_SMALL)
            .color(theme::TEXT_VARIANT),
    );
}

/// Botão primário: preenchido com o vermelho da marca, texto branco quente.
pub fn primary_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(text)
            .strong()
            .color(theme::ON_PRIMARY),
    )
    .fill(theme::PRIMARY)
    .stroke(egui::Stroke::NONE)
    .min_size(Vec2::new(0.0, theme::BTN_H))
    .corner_radius(theme::RADIUS_INPUT);
    ui.add_sized([ui.available_width().min(220.0), theme::BTN_H], btn)
}

/// Botão fantasma: contorno, texto na cor primária (vermelho).
pub fn ghost_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(text)
            .strong()
            .color(theme::PRIMARY),
    )
    .fill(Color32::TRANSPARENT)
    .stroke(egui::Stroke::new(1.0, theme::PRIMARY))
    .min_size(Vec2::new(0.0, theme::BTN_H))
    .corner_radius(theme::RADIUS_INPUT);
    ui.add_sized([ui.available_width().min(160.0), theme::BTN_H], btn)
}

/// Botão compacto de menu (topbar): Salvar/Carregar/Sobre como no original.
pub fn menu_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(text)
            .color(theme::TEXT_VARIANT)
            .size(theme::T_SMALL),
    )
    .corner_radius(theme::RADIUS_INPUT);
    ui.add(btn)
}

/// Botão de texto simples (neutro).
pub fn text_button(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let btn = egui::Button::new(RichText::new(text).color(theme::TEXT))
        .fill(theme::SURFACE_HIGH)
        .stroke(egui::Stroke::NONE)
        .min_size(Vec2::new(0.0, theme::BTN_H))
        .corner_radius(theme::RADIUS_INPUT);
    ui.add_sized([ui.available_width().min(140.0), theme::BTN_H], btn)
}

/// Botão compacto de largura fixa — para acrescentar ações numa linha cujo
/// controle principal se expande (ex.: "Procurar…" ao lado de um campo).
/// Diferente de `text_button`, não consome a largura disponível: evita
/// overflow quando o restante da linha já reserva espaço.
pub fn fixed_button(ui: &mut egui::Ui, text: impl Into<String>, width: f32) -> egui::Response {
    let btn = egui::Button::new(RichText::new(text).color(theme::TEXT))
        .fill(theme::SURFACE_HIGH)
        .stroke(egui::Stroke::NONE)
        .min_size(Vec2::new(0.0, theme::BTN_H))
        .corner_radius(theme::RADIUS_INPUT);
    ui.add_sized([width, theme::BTN_H], btn)
}

/// Campo de formulário com padrão semântico: **rótulo em cima** (texto
/// variante), **controle abaixo** preenchendo a largura, e espaçamento
/// consistente (`GAP_MD`) antes do próximo bloco. Usado nos cards de
/// edição (Perfis) para alinhar campos e evitar overflow horizontal.
pub fn field(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(
        RichText::new(label)
            .size(theme::T_BODY)
            .color(theme::TEXT_VARIANT),
    );
    ui.add_space(theme::GAP_XS);
    ui.horizontal(|ui| add(ui));
    ui.add_space(theme::GAP_MD);
}

/// Interruptor liga/desliga clássico (trilho + knob deslizante) com ícone
/// opcional à esquerda do rótulo. O estado LIGADO pinta o trilho no vermelho
/// da marca com o knob à direita; DESLIGADO o trilho escuro com contorno
/// visível e o knob à esquerda. Retorna `true` se mudou neste frame.
pub fn toggle_switch(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut bool,
    icon: Option<fn(&egui::Painter, egui::Rect, Color32)>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if let Some(f) = icon {
            let (ir, _) =
                ui.allocate_exact_size(egui::Vec2::splat(theme::ICON_SIZE), egui::Sense::hover());
            f(
                &ui.painter(),
                ir,
                if *value { theme::ACCENT } else { theme::TEXT_VARIANT },
            );
            ui.add_space(theme::GAP_SM);
        }
        ui.label(RichText::new(label).size(theme::T_BODY).color(theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let (rect, resp) =
                ui.allocate_exact_size(egui::Vec2::new(38.0, 20.0), egui::Sense::click());
            let rounding = egui::CornerRadius::same(10);
            if *value {
                ui.painter().rect_filled(rect, rounding, theme::PRIMARY);
            } else {
                ui.painter().rect_filled(rect, rounding, theme::SURFACE_HIGHEST);
                ui.painter().rect_stroke(
                    rect,
                    rounding,
                    egui::Stroke::new(1.0, theme::OUTLINE),
                    egui::StrokeKind::Inside,
                );
            }
            let knob_x = if *value { rect.right() - 10.0 } else { rect.left() + 10.0 };
            ui.painter()
                .circle(egui::pos2(knob_x, rect.center().y), 7.0, theme::ON_PRIMARY, egui::Stroke::NONE);
            if resp.clicked() {
                *value = !*value;
                changed = true;
            }
        });
    });
    changed
}

/// Um ponto de status colorido (OK/erro/info).
pub fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
    ui.painter()
        .circle(rect.center(), 5.0, color, egui::Stroke::NONE);
}

/// Slider de destaque (EQ/volume), desenhado à mão para controle total do
/// layout: `[rótulo 72 px | trilho flexível | valor 76 px]` com espaçamento
/// semântico (`GAP_SM`) entre colunas. Trilho vermelho com preenchimento
/// trailing e knob branco (mesma linguagem do `toggle_switch`). `step` > 0.0
/// quantiza o arrasto (ex.: volume em passos inteiros); `fmt` formata o valor
/// exibido (ex.: "+5.0 dB" / "80%") — leitura única, sem valor duplicado.
pub fn accent_slider(
    ui: &mut egui::Ui,
    label: &str,
    range: std::ops::RangeInclusive<f32>,
    value: &mut f32,
    step: f32,
    fmt: impl Fn(f32) -> String,
) -> bool {
    const LABEL_COL: f32 = 72.0;
    const VALUE_COL: f32 = 76.0;
    const GAP: f32 = 8.0;
    const ROW_H: f32 = 22.0;

    let total = ui.available_width();
    let track_w = (total - LABEL_COL - VALUE_COL - 2.0 * GAP).max(40.0);
    let mut changed = false;

    ui.horizontal(|ui| {
        // Espaçamento explícito entre as três colunas: o layout horizontal
        // insere `item_spacing` entre itens automaticamente — sem fixá-lo,
        // a linha reporta largura > disponível e o pai expande (feedback).
        ui.spacing_mut().item_spacing = egui::Vec2::new(GAP, 0.0);
        // Coluna de rótulo (largura fixa; alinha as linhas do card).
        let (label_rect, _) =
            ui.allocate_exact_size(Vec2::new(LABEL_COL, ROW_H), egui::Sense::hover());
        ui.painter().text(
            egui::pos2(label_rect.left(), label_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(theme::T_BODY),
            theme::TEXT_VARIANT,
        );

        // Trilho: clique/arraste definem o valor.
        let (track, resp) =
            ui.allocate_exact_size(Vec2::new(track_w, ROW_H), egui::Sense::click_and_drag());
        let rounding = egui::CornerRadius::same(10);
        ui.painter()
            .rect_filled(track, rounding, theme::SURFACE_HIGHEST);
        let (min, max) = (*range.start(), *range.end());
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        let knob_x = track.left() + t * track.width();
        if t > 0.0 {
            let fill = egui::Rect::from_min_max(
                egui::pos2(track.left(), track.top()),
                egui::pos2(knob_x, track.bottom()),
            );
            // Cantos esquerdos arredondados; direitos retos (encaixam no knob).
            let fill_round = egui::CornerRadius {
                nw: 10,
                sw: 10,
                ne: 0,
                se: 0,
            };
            ui.painter().rect_filled(fill, fill_round, theme::PRIMARY);
        }
        ui.painter().circle(
            egui::pos2(knob_x, track.center().y),
            7.0,
            theme::ON_PRIMARY,
            egui::Stroke::NONE,
        );
        if resp.clicked() || resp.dragged() {
            if let Some(p) = resp.interact_pointer_pos() {
                let tt = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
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

        // Coluna de valor (largura fixa, texto à direita).
        let (value_rect, _) =
            ui.allocate_exact_size(Vec2::new(VALUE_COL, ROW_H), egui::Sense::hover());
        ui.painter().text(
            egui::pos2(value_rect.right(), value_rect.center().y),
            Align2::RIGHT_CENTER,
            fmt(*value),
            egui::FontId::proportional(theme::T_BODY),
            theme::TEXT,
        );
    });
    changed
}
