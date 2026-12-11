//! Ícones vetoriais minimalistas da navegação, desenhados com o painter do
//! egui (sem fonte de ícones externa). Cada função desenha dentro de um
//! `Rect` quadrado de ~`theme::ICON_SIZE` pixels na cor `c`.

use eframe::egui::{self, Color32, Rect, Stroke, Vec2};

use crate::app::Page;

/// Desenha o ícone correspondente à página.
pub fn draw(page: Page, p: &egui::Painter, r: Rect, c: Color32) {
    match page {
        Page::Perfis => perfis(p, r, c),
        Page::Eq => eq(p, r, c),
        Page::Espacial => espacial(p, r, c),
        Page::Mic => mic(p, r, c),
        Page::Config => config(p, r, c),
    }
}

/// Perfis: lista (3 linhas com marcadores).
fn perfis(p: &egui::Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.8, c);
    for i in 0..3 {
        let y = r.top() + 3.0 + i as f32 * 6.0;
        p.circle(egui::pos2(r.left() + 2.6, y), 1.7, c, Stroke::NONE);
        p.line_segment(
            [egui::pos2(r.left() + 7.5, y), egui::pos2(r.right() - 0.5, y)],
            s,
        );
    }
}

/// Equalizador: 3 sliders verticais com knobs.
fn eq(p: &egui::Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let xs = [r.left() + 3.0, r.center().x, r.right() - 3.0];
    let knobs = [0.66f32, 0.34, 0.5];
    for (i, &x) in xs.iter().enumerate() {
        p.line_segment(
            [egui::pos2(x, r.top() + 1.5), egui::pos2(x, r.bottom() - 1.5)],
            s,
        );
        let y = r.top() + 1.5 + (r.height() - 3.0) * knobs[i];
        p.circle(egui::pos2(x, y), 2.6, c, Stroke::NONE);
    }
}

/// Espacial: surround (fonte central + 4 satélites).
fn espacial(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    p.circle(ctr, 2.3, c, Stroke::NONE);
    let d = r.height() / 2.0 - 2.4;
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        let pos = ctr + Vec2::new(a.cos(), a.sin()) * d;
        p.circle(pos, 1.8, c, Stroke::NONE);
    }
}

/// Micrófone: cápsula + haste + base.
fn mic(p: &egui::Painter, r: Rect, c: Color32) {
    let cap_h = 9.5f32;
    let cap = Rect::from_center_size(
        egui::pos2(r.center().x, r.top() + cap_h / 2.0 + 0.5),
        Vec2::new(6.0, cap_h),
    );
    p.rect_filled(cap, egui::CornerRadius::same(3), c);
    p.line_segment(
        [
            egui::pos2(r.center().x, cap.bottom()),
            egui::pos2(r.center().x, r.bottom() - 3.2),
        ],
        Stroke::new(1.6, c),
    );
    p.line_segment(
        [
            egui::pos2(r.center().x - 4.0, r.bottom() - 1.4),
            egui::pos2(r.center().x + 4.0, r.bottom() - 1.4),
        ],
        Stroke::new(1.8, c),
    );
}

/// Configurações: engrenagem (anel + 8 dentes + miolo).
fn config(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    p.circle(ctr, 4.2, Color32::TRANSPARENT, Stroke::new(1.8, c));
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(a.cos(), a.sin());
        p.line_segment(
            [ctr + dir * 5.5, ctr + dir * 7.5],
            Stroke::new(2.0, c),
        );
    }
    p.circle(ctr, 1.3, c, Stroke::NONE);
}