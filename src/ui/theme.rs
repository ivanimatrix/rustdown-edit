//! Tokens semánticos y aplicación del tema de la interfaz.
//!
//! Este módulo es la única fuente de verdad para colores, radios, bordes y
//! espaciados. La lógica de edición, exportación y documento no depende de él.

use egui::{Color32, CornerRadius, Margin, Stroke, Vec2};

/// Modo de color de la interfaz.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn egui_theme(self) -> egui::Theme {
        match self {
            Self::Dark => egui::Theme::Dark,
            Self::Light => egui::Theme::Light,
        }
    }
}

/// Densidad de espaciado de la interfaz.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UiDensity {
    Compact,
    #[default]
    Balanced,
    Comfortable,
}

/// Distribución general de la ventana.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LayoutPreset {
    Minimal,
    #[default]
    Balanced,
    ClassicRibbon,
}

/// Paleta semántica: ningún componente usa colores literales.
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_canvas: Color32,
    pub bg_panel: Color32,
    pub bg_surface: Color32,
    pub border_subtle: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub danger: Color32,
}

impl ThemePalette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg_canvas: Color32::from_rgb(20, 22, 26),
                bg_panel: Color32::from_rgb(26, 29, 34),
                bg_surface: Color32::from_rgb(33, 37, 43),
                border_subtle: Color32::from_rgb(47, 53, 61),
                text_primary: Color32::from_rgb(230, 233, 238),
                text_muted: Color32::from_rgb(154, 164, 178),
                accent: Color32::from_rgb(76, 141, 255),
                accent_hover: Color32::from_rgb(107, 161, 255),
                danger: Color32::from_rgb(255, 107, 107),
            },
            ThemeMode::Light => Self {
                bg_canvas: Color32::from_rgb(245, 246, 248),
                bg_panel: Color32::from_rgb(251, 251, 252),
                bg_surface: Color32::from_rgb(255, 255, 255),
                border_subtle: Color32::from_rgb(223, 227, 232),
                text_primary: Color32::from_rgb(31, 35, 40),
                text_muted: Color32::from_rgb(107, 114, 128),
                accent: Color32::from_rgb(37, 99, 235),
                accent_hover: Color32::from_rgb(29, 78, 216),
                danger: Color32::from_rgb(209, 36, 47),
            },
        }
    }
}

impl UiDensity {
    /// Espaciado base de la interfaz según la densidad elegida.
    pub fn spacing(self) -> egui::Spacing {
        let mut s = egui::Spacing::default();
        match self {
            Self::Compact => {
                s.item_spacing = Vec2::new(5.0, 3.0);
                s.button_padding = Vec2::new(4.0, 2.0);
                s.interact_size = Vec2::new(32.0, 18.0);
                s.window_margin = Margin::same(6);
                s.menu_margin = Margin::same(4);
                s.indent = 14.0;
                s.icon_width = 14.0;
            }
            Self::Balanced => {
                s.item_spacing = Vec2::new(8.0, 5.0);
                s.button_padding = Vec2::new(6.0, 3.0);
                s.interact_size = Vec2::new(38.0, 20.0);
                s.window_margin = Margin::same(8);
                s.menu_margin = Margin::same(6);
                s.indent = 16.0;
                s.icon_width = 15.0;
            }
            Self::Comfortable => {
                s.item_spacing = Vec2::new(10.0, 7.0);
                s.button_padding = Vec2::new(8.0, 5.0);
                s.interact_size = Vec2::new(44.0, 24.0);
                s.window_margin = Margin::same(10);
                s.menu_margin = Margin::same(8);
                s.indent = 18.0;
                s.icon_width = 16.0;
            }
        }
        s
    }
}

/// Aplica tema, densidad, radios sutiles y bordes finos.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode, density: UiDensity) {
    let palette = ThemePalette::for_mode(mode);
    let theme = mode.egui_theme();
    if ctx.theme() != theme {
        ctx.set_theme(theme);
    }

    let mut visuals = match mode {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };

    visuals.panel_fill = palette.bg_panel;
    visuals.window_fill = palette.bg_surface;
    visuals.extreme_bg_color = palette.bg_canvas;
    visuals.faint_bg_color = palette.bg_canvas;
    visuals.window_stroke = Stroke::new(1.0_f32, palette.border_subtle);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.danger;
    visuals.error_fg_color = palette.danger;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.45);
    visuals.selection.stroke = Stroke::new(1.0_f32, palette.text_primary);
    visuals.text_cursor.stroke = Stroke::new(1.5_f32, palette.accent);

    let w = &mut visuals.widgets;
    w.noninteractive.bg_fill = palette.bg_panel;
    w.noninteractive.weak_bg_fill = palette.bg_panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.border_subtle);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    w.noninteractive.corner_radius = CornerRadius::same(4);

    w.inactive.bg_fill = palette.bg_surface;
    w.inactive.weak_bg_fill = palette.bg_surface;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, palette.border_subtle);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, palette.text_muted);
    w.inactive.corner_radius = CornerRadius::same(4);

    w.hovered.bg_fill = palette.bg_surface;
    w.hovered.weak_bg_fill = palette.bg_surface;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, palette.accent_hover);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    w.hovered.corner_radius = CornerRadius::same(4);

    w.active.bg_fill = palette.bg_surface;
    w.active.weak_bg_fill = palette.bg_surface;
    w.active.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    w.active.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    w.active.corner_radius = CornerRadius::same(4);

    ctx.style_mut(|style| {
        style.visuals = visuals;
        style.spacing = density.spacing();
    });
}
