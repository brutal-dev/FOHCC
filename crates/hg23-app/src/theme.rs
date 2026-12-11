//! Tokens de cor/estilo do HG23 Octane Control.
//!
//! Paleta pedida pelo usuário — **vermelho/preto** do programa original
//! (CAPTAIN Audio 7.1), modernizada: base quase preta com tom quente, o
//! vermelho da marca como cor interativa (nav ativa, botões primários, curva
//! do EQ) e branco quente para texto. Amostras da skin/logo original:
//! vermelho `#E00000`, fundo `#000000`, cinzas `#202020`/`#404040`.
//! Minimalista: superfícies planas, cantos arredondados, pouco contorno.

use eframe::egui::{self, Color32, Stroke, Visuals};

// ---- Cores (tokens `color.*`) ---------------------------------------------
// Fundo / superfícies (preto quente, amostrado da skin original).
pub const SURFACE: Color32 = Color32::from_rgb(0x10, 0x0B, 0x0B);
pub const SURFACE_LOW: Color32 = Color32::from_rgb(0x18, 0x10, 0x10);
pub const SURFACE_CONTAINER: Color32 = Color32::from_rgb(0x20, 0x15, 0x15);
pub const SURFACE_HIGH: Color32 = Color32::from_rgb(0x2C, 0x1D, 0x1D);
pub const SURFACE_HIGHEST: Color32 = Color32::from_rgb(0x3A, 0x27, 0x27);

// Vermelho (marca / interativo) — modernização do `#E00000` original.
pub const PRIMARY: Color32 = Color32::from_rgb(0xE0, 0x3B, 0x3B);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(0xFF, 0xF6, 0xF5);
pub const PRIMARY_CONTAINER: Color32 = Color32::from_rgb(0x7E, 0x24, 0x24);
pub const ON_PRIMARY_CONTAINER: Color32 = Color32::from_rgb(0xFF, 0xD2, 0xCE);

// Vermelho vivo (acento: curva do EQ, valores, destaques).
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0x52, 0x52);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0xC2, 0x3A, 0x3A);

// Container de seleção (pill da nav) — tom de vinho profundo.
pub const SECONDARY_CONTAINER: Color32 = Color32::from_rgb(0x4A, 0x17, 0x17);
pub const ON_SECONDARY_CONTAINER: Color32 = Color32::from_rgb(0xFF, 0xD6, 0xD2);
/// Ícone da nav ativa (um tom acima do texto do container).
pub const NAV_ACTIVE_ICON: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x80);

// Contornos e texto (quentes, harmonizando com o preto avermelhado).
pub const OUTLINE: Color32 = Color32::from_rgb(0x9A, 0x85, 0x85);
pub const OUTLINE_VARIANT: Color32 = Color32::from_rgb(0x42, 0x31, 0x31);
pub const TEXT: Color32 = Color32::from_rgb(0xF7, 0xEE, 0xEE);
pub const TEXT_VARIANT: Color32 = Color32::from_rgb(0xC9, 0xB6, 0xB6);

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
/// Largura da coluna de perfis na página "Perfis" (lista à esquerda).
pub const PERFIS_LIST_WIDTH: f32 = 340.0;
/// Tamanho do logo (topbar) e da textura embutida (64x64).
pub const LOGO_PX: f32 = 30.0;
pub const LOGO_SIZE: usize = 64;

// ---- Tipografia -----------------------------------------------------------
pub const T_APP_TITLE: f32 = 18.0;
pub const T_SECTION: f32 = 15.0;
pub const T_NAV: f32 = 14.0;
pub const T_BODY: f32 = 13.0;
pub const T_SMALL: f32 = 11.0;
pub const T_MONO: f32 = 12.0;

/// Visuals dark a partir dos tokens (vermelho/preto).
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
    // Vermelho vivo no trilho dos sliders / estado pressionado.
    v.widgets.active.bg_fill = PRIMARY_CONTAINER;
    v.widgets.active.weak_bg_fill = PRIMARY_CONTAINER;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.corner_radius = RADIUS_INPUT.into();
    v.widgets.open.bg_fill = SECONDARY_CONTAINER;

    v.selection.bg_fill = PRIMARY_CONTAINER;
    // egui casa a cor do texto selecionado com `selection.stroke.color`; com
    // Stroke::NONE o texto some. Pedimos texto on-secondary-container.
    v.selection.stroke = Stroke::new(1.0, ON_SECONDARY_CONTAINER);

    v
}

/// Aplica o tema no contexto (chamado no início de cada frame).
pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals(visuals());
}