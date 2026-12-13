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
pub fn perfis(p: &egui::Painter, r: Rect, c: Color32) {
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
pub fn eq(p: &egui::Painter, r: Rect, c: Color32) {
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
pub fn espacial(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    p.circle(ctr, 2.3, c, Stroke::NONE);
    let d = r.height() / 2.0 - 2.4;
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        let pos = ctr + Vec2::new(a.cos(), a.sin()) * d;
        p.circle(pos, 1.8, c, Stroke::NONE);
    }
}

/// Microfone: cápsula + arco (suporte) + haste + base.
pub fn mic(p: &egui::Painter, r: Rect, c: Color32) {
    let cx = r.center().x;
    // Cápsula (cápsula de microfone, preenchida).
    let cap = Rect::from_center_size(egui::pos2(cx, r.top() + 6.5), Vec2::new(5.5, 8.0));
    p.rect_filled(cap, egui::CornerRadius::same(3), c);
    // Arco do suporte (meia-circunferência inferior ao redor da cápsula),
    // como polilinha (egui 0.38 não tem Shape::arc).
    let arc_pts: Vec<egui::Pos2> = (0..=24)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / 24.0;
            egui::pos2(cx + 4.5 * a.cos(), r.top() + 7.0 + 4.5 * a.sin())
        })
        .collect();
    p.add(egui::Shape::line(arc_pts, Stroke::new(1.6, c)));
    // Haste + base.
    p.line_segment(
        [egui::pos2(cx, r.top() + 11.5), egui::pos2(cx, r.top() + 14.6)],
        Stroke::new(1.6, c),
    );
    p.line_segment(
        [
            egui::pos2(cx - 4.0, r.top() + 15.6),
            egui::pos2(cx + 4.0, r.top() + 15.6),
        ],
        Stroke::new(1.8, c),
    );
}

/// 3D: cubo isométrico (hexágono + arestas internas).
pub fn three_d(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    let s = r.height() / 2.0 - 1.0;
    let verts: Vec<egui::Pos2> = (0..6)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_3;
            egui::pos2(ctr.x + s * a.cos(), ctr.y - s * a.sin())
        })
        .collect();
    let st = Stroke::new(1.6, c);
    for w in verts.windows(2) {
        p.line_segment([w[0], w[1]], st);
    }
    p.line_segment([verts[5], verts[0]], st);
    for &i in &[0usize, 2, 4] {
        p.line_segment([ctr, verts[i]], st);
    }
}

/// Configurações: engrenagem (anel + 8 dentes + miolo).
pub fn config(p: &egui::Painter, r: Rect, c: Color32) {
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

// ---- Topbar (ações Salvar / Carregar / Sobre / Tema) -----------------------
//
// Mesmo estilo monoline das nav icons (rect quadrado ~ICON_SIZE, stroke
// 1.4–1.8); usadas pelos botões da topbar via `widgets`.

/// Salvar: disquete (moldura + rótulo no topo + obturador embaixo).
pub fn save(p: &egui::Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    p.rect(
        r.shrink(1.0),
        egui::CornerRadius::same(2),
        Color32::TRANSPARENT,
        s,
        egui::StrokeKind::Inside,
    );
    p.rect(
        Rect::from_min_max(
            egui::pos2(r.left() + 4.0, r.top() + 1.0),
            egui::pos2(r.right() - 4.0, r.top() + 6.0),
        ),
        egui::CornerRadius::same(1),
        Color32::TRANSPARENT,
        Stroke::new(1.4, c),
        egui::StrokeKind::Inside,
    );
    p.rect(
        Rect::from_min_max(
            egui::pos2(r.left() + 4.5, r.top() + 9.0),
            egui::pos2(r.right() - 4.5, r.bottom() - 1.0),
        ),
        egui::CornerRadius::same(1),
        Color32::TRANSPARENT,
        Stroke::new(1.4, c),
        egui::StrokeKind::Inside,
    );
}

/// Carregar: pasta (contorno com aba, polilinha fechada).
pub fn load(p: &egui::Painter, r: Rect, c: Color32) {
    let pts = [
        egui::pos2(r.left() + 1.0, r.bottom() - 2.0),
        egui::pos2(r.left() + 1.0, r.top() + 3.0),
        egui::pos2(r.left() + 6.0, r.top() + 3.0),
        egui::pos2(r.left() + 8.0, r.top() + 5.0),
        egui::pos2(r.right() - 1.0, r.top() + 5.0),
        egui::pos2(r.right() - 1.0, r.bottom() - 2.0),
        egui::pos2(r.left() + 1.0, r.bottom() - 2.0),
    ];
    p.add(egui::Shape::line(pts.to_vec(), Stroke::new(1.6, c)));
}

/// Sobre: círculo de informação (anel + ponto + haste).
pub fn about(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    p.circle(
        ctr,
        r.height() / 2.0 - 1.5,
        Color32::TRANSPARENT,
        Stroke::new(1.6, c),
    );
    p.circle(ctr + Vec2::new(0.0, -3.2), 1.15, c, Stroke::NONE);
    p.line_segment(
        [ctr + Vec2::new(0.0, -0.6), ctr + Vec2::new(0.0, 3.6)],
        Stroke::new(1.8, c),
    );
}

/// Tema: círculo de meio preenchido (aparência/contraste).
pub fn theme(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    let rad = r.height() / 2.0 - 1.5;
    // Meia-direita preenchida (arco de -90° a +90° passando por 0°).
    let pts: Vec<egui::Pos2> = (0..=24)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 24.0;
            ctr + Vec2::new(a.cos(), a.sin()) * rad
        })
        .collect();
    p.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
    p.circle(ctr, rad, Color32::TRANSPARENT, Stroke::new(1.6, c));
}