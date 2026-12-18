//! Tokens de design "Redesign v1" (handoff Figma "FOHCC / Semantic").
//!
//! Papéis funcionais (nunca nomes de matiz), regra 60-30-10: superfícies
//! quentes escuras (dark) / claras (light), acento vermelho da marca para o
//! interativo, status semântico. Escala de espaço 4/8pt, raios 6/8/12/pill e
//! tipografia display/título/corpo/meta compartilhadas entre temas.
//!
//! A paleta ativa vive em `CURRENT` (o toggle dark/light em Settings chama
//! `set()`); widgets e páginas leem via `pal()`.

use eframe::egui::{self, Color32, Stroke, Visuals};
use serde::{Deserialize, Serialize};
use std::sync::RwLock;

// ---- Tema -----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// Papéis funcionais de cor (tokens `color.*` do handoff).
#[derive(Clone, Copy)]
pub struct Palette {
    // Superfícies (60%).
    pub surface_base: Color32,
    pub surface_sunken: Color32,
    pub surface_card: Color32,
    pub surface_elevated: Color32,
    pub border_subtle: Color32,
    // Texto.
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    // Acento (10%) + estados.
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub on_accent: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub info: Color32,
    // Controles.
    pub knob: Color32,
    pub focus_ring: Color32,
    /// Trilho do switch ligado: verde contido (success ~35% sobre elevated
    /// no dark, ~25% sobre card no light) — função ativa sem saturar.
    pub switch_on_track: Color32,
    /// Anel do knob do switch ligado (light: success 1.5px; dark: nenhum).
    pub switch_on_knob_ring: Color32,
}

pub const DARK: Palette = Palette {
    surface_base: Color32::from_rgb(0x16, 0x12, 0x10),
    surface_sunken: Color32::from_rgb(0x0F, 0x0C, 0x0A),
    surface_card: Color32::from_rgb(0x21, 0x19, 0x15),
    surface_elevated: Color32::from_rgb(0x2B, 0x21, 0x1B),
    border_subtle: Color32::from_rgb(0x3A, 0x2D, 0x26),
    text_primary: Color32::from_rgb(0xF5, 0xEF, 0xEB),
    text_secondary: Color32::from_rgb(0xC7, 0xBA, 0xB2),
    text_tertiary: Color32::from_rgb(0x9C, 0x8E, 0x85),
    accent: Color32::from_rgb(0xD3, 0x3B, 0x3B),
    accent_hover: Color32::from_rgb(0xE0, 0x4A, 0x4A),
    accent_pressed: Color32::from_rgb(0xA6, 0x2E, 0x2E),
    on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    success: Color32::from_rgb(0x41, 0xB6, 0x68),
    danger: Color32::from_rgb(0xF2, 0x55, 0x5A),
    info: Color32::from_rgb(0x6A, 0xA6, 0xE8),
    knob: Color32::from_rgb(0xF5, 0xEF, 0xEB),
    focus_ring: Color32::from_rgb(0xF5, 0xEF, 0xEB),
    switch_on_track: Color32::from_rgb(0x33, 0x55, 0x36),
    switch_on_knob_ring: Color32::TRANSPARENT,
};

pub const LIGHT: Palette = Palette {
    surface_base: Color32::from_rgb(0xF6, 0xF3, 0xF1),
    surface_sunken: Color32::from_rgb(0xED, 0xE7, 0xE3),
    surface_card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_elevated: Color32::from_rgb(0xE5, 0xDE, 0xD9),
    border_subtle: Color32::from_rgb(0x9A, 0x8E, 0x86),
    text_primary: Color32::from_rgb(0x20, 0x1A, 0x17),
    text_secondary: Color32::from_rgb(0x57, 0x4E, 0x48),
    text_tertiary: Color32::from_rgb(0x75, 0x6C, 0x66),
    accent: Color32::from_rgb(0xC9, 0x3A, 0x3A),
    accent_hover: Color32::from_rgb(0xD9, 0x48, 0x48),
    accent_pressed: Color32::from_rgb(0xA6, 0x2E, 0x2E),
    on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    success: Color32::from_rgb(0x1F, 0x7A, 0x3E),
    danger: Color32::from_rgb(0xC6, 0x2F, 0x35),
    info: Color32::from_rgb(0x2B, 0x6C, 0xB8),
    knob: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    focus_ring: Color32::from_rgb(0x20, 0x1A, 0x17),
    switch_on_track: Color32::from_rgb(0xC7, 0xDE, 0xCF),
    switch_on_knob_ring: Color32::from_rgb(0x1F, 0x7A, 0x3E),
};

impl Theme {
    pub fn palette(self) -> Palette {
        match self {
            Theme::Dark => DARK,
            Theme::Light => LIGHT,
        }
    }
}

static CURRENT: RwLock<Palette> = RwLock::new(DARK);

/// Define a paleta ativa (chamado ao trocar o tema e no início de cada frame).
pub fn set(theme: Theme) {
    let pal = theme.palette();
    *CURRENT.write().expect("palette lock") = pal;
}

/// Paleta ativa (leitura barreira; cópia Copy do struct).
pub fn pal() -> Palette {
    *CURRENT.read().expect("palette lock")
}

// ---- Escalas (compartilhadas entre temas) ----------------------------------

// Espaço 4/8pt.
pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S5: f32 = 24.0;
pub const S6: f32 = 32.0;
pub const S7: f32 = 40.0;
pub const S8: f32 = 48.0;

// Raios.
pub const R_SM: f32 = 6.0;
pub const R_MD: f32 = 8.0;
pub const R_LG: f32 = 12.0;
pub const R_PILL: f32 = 9999.0;

// Tipografia (display 28/1.15, título 20/1.2, subtítulo 16, corpo 14/1.5,
// meta 12/1.45). Valores numéricos usam peso forte (tabular no CSS; aqui o
// alinhamento à direita já estabiliza a leitura).
pub const T_DISPLAY: f32 = 28.0;
pub const T_TITLE: f32 = 20.0;
pub const T_SUB: f32 = 16.0;
pub const T_BODY: f32 = 14.0;
pub const T_META: f32 = 12.0;

// Geometria (chrome + controles).
pub const SIDEBAR_W: f32 = 220.0;
/// Inset do frame do painel de conteúdo (egui): sidebar e CentralPanel
/// insetam o conteúdo em 8px, então o trilho dos cards/title começa em
/// SIDEBAR_W + 8. A action bar replica o mesmo trilho para alinhar a
/// coluna de botões com a borda dos cards (pedido do usuário, 2026-12-18).
pub const PANEL_INSET: f32 = 8.0;
pub const TOPBAR_H: f32 = 48.0;
pub const STATUS_H: f32 = 32.0;
/// Margem na extremidade direita do content column (a coluna fica alinhada
/// à esquerda, junto ao menu — sem gap entre componentes; a margem só no
/// fim do eixo). 16px: folga para a scrollbar floating (bar 10 + inner
/// margin 4) não colapsar sobre os cards (pedido do usuário, 2026-12-14).
pub const MAIN_PAD_X: f32 = 16.0;
/// Padding vertical do content column. Reduzido de 24 para 12 — os
/// componentes estavam distantes do topo (pedido do usuário, 2026-12-14).
pub const MAIN_PAD_Y: f32 = 12.0;
pub const CONTENT_MAX: f32 = 920.0;
pub const CARD_PAD: f32 = 24.0;
pub const CARD_GAP: f32 = 16.0;
pub const BTN_H: f32 = 36.0;
// Options do dropdown de select: 39px (spec do design/Figma, medida pelo
// usuário); o gatilho segue a régua dos botões (BTN_H).
pub const OPTION_H: f32 = 39.0;
pub const CHIP_H: f32 = 32.0;
pub const BADGE_H: f32 = 22.0;
pub const SWITCH_W: f32 = 44.0;
pub const SWITCH_H: f32 = 24.0;
pub const SWITCH_KNOB: f32 = 18.0;
pub const SLIDER_KNOB: f32 = 16.0;
pub const TRACK_H: f32 = 10.0;
pub const ICON_SIZE: f32 = 18.0;
/// Largura da coluna de rótulo do slider (grid 72/1fr/64 do handoff).
pub const SLIDER_LABEL_W: f32 = 72.0;
pub const SLIDER_VALUE_W: f32 = 64.0;
/// Tamanho da textura embutida do logo (64x64) — tray/exe.
pub const LOGO_SIZE: usize = 64;
/// Tamanho exibido do logo na topbar (v1.0.0: 30px).
pub const LOGO_PX: f32 = 30.0;

// ---- Visuals ----------------------------------------------------------------

/// Visuals do egui derivado da paleta (dark/light).
pub fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.surface_base.g() < 0x80 {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = p.surface_base;
    v.window_fill = p.surface_base;
    v.window_stroke = Stroke::new(1.0, p.border_subtle);
    v.faint_bg_color = p.surface_sunken;
    v.extreme_bg_color = p.surface_sunken;
    v.hyperlink_color = p.accent;
    v.weak_text_color = Some(p.text_tertiary);
    v.override_text_color = Some(p.text_primary);

    v.widgets.noninteractive.bg_fill = p.surface_elevated;
    v.widgets.noninteractive.weak_bg_fill = p.surface_elevated;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);
    v.widgets.noninteractive.corner_radius = R_MD.into();
    v.widgets.inactive.bg_fill = p.surface_elevated;
    v.widgets.inactive.weak_bg_fill = p.surface_elevated;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.corner_radius = R_MD.into();
    v.widgets.hovered.bg_fill = p.surface_card;
    v.widgets.hovered.weak_bg_fill = p.surface_card;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_subtle);
    v.widgets.hovered.corner_radius = R_MD.into();
    v.widgets.active.bg_fill = p.accent;
    v.widgets.active.weak_bg_fill = p.accent;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.corner_radius = R_MD.into();
    v.widgets.open.bg_fill = p.surface_elevated;

    v.selection.bg_fill = p.surface_elevated;
    v.selection.stroke = Stroke::new(1.0, p.text_primary);
    v
}

/// Aplica o tema no contexto (chamado no início de cada frame).
pub fn apply(ctx: &egui::Context, theme: Theme) {
    set(theme);
    let p = pal();
    ctx.set_visuals(visuals(&p));
}