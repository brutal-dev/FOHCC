//! Tokens Material You (M3 Dark) do HG23 Octane Control.
//!
//! Paleta pedida pelo usuário — **azul + dourado/âmbar `0xFEE5C2` + branco**,
//! com base escura amostrada da skin original do app oficial (CAPTAIN-Blue):
//! fundo `0F1419`, painéis `1A1C1E`, texto branco. O azul é a cor de marca/
//! interativa (nav ativo, botões primários); o âmbar `0xFEE5C2` é o acento
//! quente (valores de EQ, destaque do perfil ativo, "Aplicar"); branco é o
//! texto. Minimalista: superfícies planas, cantos arredondados, pouco contorno.

use eframe::egui::{self, Color32, Stroke, Visuals};

// ---- Cores (tokens `color.*`) ---------------------------------------------
// Fundo / superfícies (escuro azulado amostrado da skin original).
pub const SURFACE: Color32 = Color32::from_rgb(0x0F, 0x14, 0x19);
pub const SURFACE_LOW: Color32 = Color32::from_rgb(0x15, 0x1A, 0x20);
pub const SURFACE_CONTAINER: Color32 = Color32::from_rgb(0x1A, 0x1F, 0x26);
pub const SURFACE_HIGH: Color32 = Color32::from_rgb(0x23, 0x2A, 0x33);
pub const SURFACE_HIGHEST: Color32 = Color32::from_rgb(0x2D, 0x35, 0x40);

// Azul (marca / interativo).
pub const PRIMARY: Color32 = Color32::from_rgb(0x6E, 0xB6, 0xFF);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(0x00, 0x33, 0x5C);
pub const PRIMARY_CONTAINER: Color32 = Color32::from_rgb(0x00, 0x49, 0x7D);
pub const ON_PRIMARY_CONTAINER: Color32 = Color32::from_rgb(0xD3, 0xE4, 0xFF);

// Âmbar / dourado (acento quente do usuário).
pub const AMBER: Color32 = Color32::from_rgb(0xFE, 0xE5, 0xC2);
pub const AMBER_DIM: Color32 = Color32::from_rgb(0xC9, 0xB4, 0x93);
pub const ON_AMBER: Color32 = Color32::from_rgb(0x41, 0x2D, 0x00);

// Container de seleção (pill da nav) — tom azulado profundo.
pub const SECONDARY_CONTAINER: Color32 = Color32::from_rgb(0x1E, 0x3A, 0x5F);
pub const ON_SECONDARY_CONTAINER: Color32 = Color32::from_rgb(0xD3, 0xE4, 0xFF);

// Contornos e texto.
pub const OUTLINE: Color32 = Color32::from_rgb(0x8C, 0x96, 0x9B);
pub const OUTLINE_VARIANT: Color32 = Color32::from_rgb(0x3A, 0x42, 0x4A);
pub const TEXT: Color32 = Color32::WHITE;
pub const TEXT_VARIANT: Color32 = Color32::from_rgb(0xC4, 0xCC, 0xD4);

// Semântica de estado (feedback de aplicação/erro).
pub const SUCCESS: Color32 = Color32::from_rgb(0x6B, 0xCB, 0x77);
pub const ERROR: Color32 = Color32::from_rgb(0xFF, 0xB4, 0xAB);

// ---- Raios (tokens `radius.*`), em pontos ---------------------------------
pub const RADIUS_CARD: f32 = 20.0;
pub const RADIUS_INNER: f32 = 14.0;
pub const RADIUS_INPUT: f32 = 10.0;
pub const RADIUS_PILL: f32 = 9999.0;

// ---- Espaçamento ----------------------------------------------------------
pub const SIDEBAR_WIDTH: f32 = 232.0;
pub const TOPBAR_HEIGHT: f32 = 52.0;
pub const NAV_ITEM_HEIGHT: f32 = 44.0;
pub const NAV_GAP: f32 = 4.0;
pub const CARD_PAD: f32 = 20.0;
pub const CARD_GAP: f32 = 16.0;
pub const INSET_X: f32 = 20.0;
pub const GAP_XS: f32 = 4.0;
pub const GAP_SM: f32 = 8.0;
pub const GAP_MD: f32 = 12.0;
pub const BTN_H: f32 = 40.0;
pub const ICON_SIZE: f32 = 18.0;

// ---- Tipografia -----------------------------------------------------------
pub const T_APP_TITLE: f32 = 18.0;
pub const T_SECTION: f32 = 15.0;
pub const T_NAV: f32 = 14.0;
pub const T_BODY: f32 = 13.0;
pub const T_SMALL: f32 = 11.0;
pub const T_MONO: f32 = 12.0;

/// Visuals M3 Dark a partir dos tokens.
pub fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.panel_fill = SURFACE;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, OUTLINE_VARIANT);
    v.faint_bg_color = SURFACE_LOW;
    v.extreme_bg_color = SURFACE;
    v.hyperlink_color = PRIMARY;
    v.weak_text_color = Some(TEXT_VARIANT);

    v.override_text_color = Some(TEXT);

    v.widgets.noninteractive.bg_fill = SURFACE_LOW;
    v.widgets.noninteractive.weak_bg_fill = SURFACE_LOW;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, OUTLINE_VARIANT);
    v.widgets.noninteractive.corner_radius = RADIUS_INPUT.into();
    v.widgets.inactive.bg_fill = SURFACE_HIGH;
    v.widgets.inactive.weak_bg_fill = SURFACE_HIGH;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.corner_radius = RADIUS_INPUT.into();
    v.widgets.hovered.bg_fill = SURFACE_HIGHEST;
    v.widgets.hovered.weak_bg_fill = SURFACE_HIGHEST;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, OUTLINE);
    v.widgets.hovered.corner_radius = RADIUS_INPUT.into();
    v.widgets.active.bg_fill = SECONDARY_CONTAINER;
    v.widgets.active.weak_bg_fill = SECONDARY_CONTAINER;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.corner_radius = RADIUS_INPUT.into();
    v.widgets.open.bg_fill = SECONDARY_CONTAINER;

    v.selection.bg_fill = SECONDARY_CONTAINER;
    // egui casa a cor do texto selecionado com `selection.stroke.color`; com
    // Stroke::NONE o texto some. Pedimos texto on-secondary-container.
    v.selection.stroke = Stroke::new(1.0, ON_SECONDARY_CONTAINER);

    v
}

/// Aplica o tema no contexto (chamado no início de cada frame).
pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals(visuals());
}
