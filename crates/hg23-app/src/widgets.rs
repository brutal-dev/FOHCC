//! Widgets compartilhados (minimalistas, tema vermelho/preto) do app HG23.
//!
//! Helpers pequenos para manter as páginas limpas: cards arredondados,
//! botões primário/ghost, linhas de switch, títulos de seção e o slider de
//! destaque do EQ (trilho vermelho).

use eframe::egui::{self, Align, Color32, RichText, Vec2};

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

/// Linha de switch (toggle) com rótulo à esquerda e controle à direita.
/// Retorna `true` se o valor mudou neste frame.
pub fn switch_row(ui: &mut egui::Ui, label: impl Into<String>, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::T_BODY)
                .color(theme::TEXT),
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let resp = ui.toggle_value(value, "");
            changed = changed || resp.changed();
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

/// Slider de destaque (EQ): trilho vermelho, rótulo e valor à direita.
/// `text` é o rótulo (ex.: "60 Hz"); o valor em dB é mostrado formatado.
pub fn accent_slider(
    ui: &mut egui::Ui,
    label: &str,
    range: std::ops::RangeInclusive<f32>,
    value: &mut f32,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
        // Rótulo da banda (largura fixa para alinhar os sliders).
        ui.allocate_ui(Vec2::new(72.0, 22.0), |ui| {
            ui.label(
                RichText::new(label)
                    .size(theme::T_BODY)
                    .color(theme::TEXT_VARIANT),
            );
        });
        // Slider com trailing vermelho. O rótulo é lido antes de `value` ser
        // tomado emprestado mutavelmente pelo slider.
        let disp = format!("{:+.1} dB", *value);
        let slider = egui::Slider::new(value, range)
            .trailing_fill(true)
            .text(disp);
        let resp = ui.add(slider);
        changed = changed || resp.changed();
    });
    changed
}
