use macroquad::prelude::*;

use crate::game::types::{DrinkKind, MAX_INTOXICATION};

pub const VIRTUAL_W: f32 = 1280.0;
pub const VIRTUAL_H: f32 = 720.0;

const DISPLAY_FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/CinzelDecorative-Bold.ttf");
const UI_REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lato-Regular.ttf");
const UI_BOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lato-Bold.ttf");

// High-Contrast Gothic Pandemonium Tavern Palette
pub const BG_VOID: Color = Color::new(0.047, 0.031, 0.055, 1.0);
pub const BG_WALL: Color = Color::new(0.102, 0.063, 0.086, 1.0);
pub const BG_MAHOGANY: Color = Color::new(0.188, 0.098, 0.075, 1.0);
pub const BG_MAHOGANY_LIGHT: Color = Color::new(0.285, 0.149, 0.106, 1.0);
pub const PANEL_DARK: Color = Color::new(0.082, 0.059, 0.082, 0.96);
pub const PANEL_INNER: Color = Color::new(0.125, 0.088, 0.118, 0.97);

pub const BRASS: Color = Color::new(0.894, 0.722, 0.365, 1.0);
pub const BRASS_DIM: Color = Color::new(0.560, 0.435, 0.220, 1.0);
pub const CREAM_TEXT: Color = Color::new(0.969, 0.945, 0.898, 1.0);
pub const MUTED_TEXT: Color = Color::new(0.741, 0.698, 0.651, 1.0);

pub const CRIMSON: Color = Color::new(0.820, 0.220, 0.250, 1.0);
pub const CRIMSON_BRIGHT: Color = Color::new(0.965, 0.325, 0.345, 1.0);
pub const AMBER_CANDLE: Color = Color::new(0.975, 0.700, 0.290, 1.0);
pub const EMERALD: Color = Color::new(0.260, 0.800, 0.520, 1.0);
pub const VIOLET_SPIRITUM: Color = Color::new(0.745, 0.365, 0.980, 1.0);
pub const FROST_CYAN: Color = Color::new(0.490, 0.900, 0.980, 1.0);

/// Embedded SIL OFL font trio for crisp display headings and readable UI copy.
pub struct UiFonts {
    pub display: Font,
    pub regular: Font,
    pub bold: Font,
}

impl UiFonts {
    /// Loads embedded TrueType fonts at startup.
    pub fn load() -> Self {
        let mut display =
            load_ttf_font_from_bytes(DISPLAY_FONT_BYTES).expect("embedded display font");
        display.set_filter(FilterMode::Linear);
        let mut regular =
            load_ttf_font_from_bytes(UI_REGULAR_BYTES).expect("embedded regular font");
        regular.set_filter(FilterMode::Linear);
        let mut bold = load_ttf_font_from_bytes(UI_BOLD_BYTES).expect("embedded bold font");
        bold.set_filter(FilterMode::Linear);
        Self {
            display,
            regular,
            bold,
        }
    }
}

/// Interactive button state so callers can trigger hover-enter and click SFX cleanly.
#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonState {
    pub hovered: bool,
    pub clicked: bool,
}

/// Mapping between the virtual `1280x720` canvas and the live window.
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

impl Viewport {
    /// Computes uniform aspect-preserving viewport transform for the current window.
    pub fn current() -> Self {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let scale = (sw / VIRTUAL_W).min(sh / VIRTUAL_H);
        let offset_x = (sw - VIRTUAL_W * scale) * 0.5;
        let offset_y = (sh - VIRTUAL_H * scale) * 0.5;
        Self {
            scale,
            offset_x,
            offset_y,
        }
    }

    pub fn sx(&self, vx: f32) -> f32 {
        self.offset_x + vx * self.scale
    }

    pub fn sy(&self, vy: f32) -> f32 {
        self.offset_y + vy * self.scale
    }

    pub fn s(&self, len: f32) -> f32 {
        len * self.scale
    }

    pub fn mouse_virtual(&self) -> Vec2 {
        let (mx, my) = mouse_position();
        vec2(
            (mx - self.offset_x) / self.scale,
            (my - self.offset_y) / self.scale,
        )
    }
}

/// Visual distortion parameters driven by the player's intoxication level.
#[derive(Debug, Clone, Copy)]
pub struct ChaosEffect {
    pub sway_x: f32,
    pub sway_y: f32,
    pub chromatic_dx: f32,
    pub vignette_alpha: f32,
    pub danger_pulse: f32,
}

impl ChaosEffect {
    /// Computes continuous visual sway, chromatic drift, and vignette alpha.
    pub fn from_intox(player_intox: i32, time: f32, shake: f32) -> Self {
        let intensity = (player_intox as f32 / MAX_INTOXICATION as f32).clamp(0.0, 1.0);
        let wobble_amp = if player_intox >= 4 {
            (intensity - 0.25).max(0.0) * 6.5
        } else {
            0.0
        };
        let shake_x = (time * 47.0).sin() * shake * 10.0;
        let shake_y = (time * 53.0).cos() * shake * 8.0;
        let sway_x = (time * 1.9).sin() * wobble_amp + shake_x;
        let sway_y = (time * 2.5).cos() * (wobble_amp * 0.65) + shake_y;
        let chromatic_dx = if player_intox >= 6 {
            ((intensity - 0.45).max(0.0) * 4.5) * (time * 3.1).sin()
        } else {
            0.0
        };
        let vignette_alpha = (intensity * 0.55).clamp(0.0, 0.62);
        let danger_pulse = if player_intox >= 10 {
            ((time * 5.5).sin() * 0.5 + 0.5) * 0.35
        } else {
            0.0
        };

        Self {
            sway_x,
            sway_y,
            chromatic_dx,
            vignette_alpha,
            danger_pulse,
        }
    }
}

/// Maps each beverage to an evocative color for liquid fills and badges.
pub fn drink_color(drink: DrinkKind) -> Color {
    match drink {
        DrinkKind::GhostWater => Color::new(0.58, 0.86, 0.96, 0.95),
        DrinkKind::MirageTonic => Color::new(0.30, 0.88, 0.72, 0.95),
        DrinkKind::AmberBitter => Color::new(0.95, 0.66, 0.22, 0.96),
        DrinkKind::CinderRye => Color::new(0.90, 0.38, 0.18, 0.96),
        DrinkKind::BrimstoneAbsinthe => Color::new(0.24, 0.85, 0.40, 0.96),
        DrinkKind::Spiritum => VIOLET_SPIRITUM,
    }
}

/// Checks if `point` lies inside virtual rectangle `(x, y, w, h)`.
pub fn point_in_rect(point: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    point.x >= x && point.x <= x + w && point.y >= y && point.y <= y + h
}

/// Draws a filled and beveled brass-bordered panel in virtual coordinates.
pub fn draw_panel(vp: Viewport, x: f32, y: f32, w: f32, h: f32, bg: Color, border: Color) {
    draw_rectangle(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), bg);
    draw_rectangle_lines(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), vp.s(2.0), border);
    // Subtle inner highlight bevel for crisp card/panel separation
    draw_rectangle_lines(
        vp.sx(x + 2.5),
        vp.sy(y + 2.5),
        vp.s(w - 5.0),
        vp.s(h - 5.0),
        vp.s(1.0),
        Color::new(1.0, 0.96, 0.88, 0.06),
    );
}

/// Draws a compact status badge pill with centered bold label.
#[allow(clippy::too_many_arguments)]
pub fn draw_pill(
    vp: Viewport,
    font: &Font,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    text: &str,
    bg: Color,
    border: Color,
    text_col: Color,
    font_size: f32,
) {
    draw_rectangle(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), bg);
    draw_rectangle_lines(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), vp.s(1.5), border);
    draw_vtext_centered(
        vp,
        font,
        text,
        x,
        y + h * 0.68,
        w,
        font_size,
        text_col,
    );
}

/// Draws crisp TrueType text in virtual coordinates with a subtle drop shadow.
pub fn draw_vtext(
    vp: Viewport,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
) {
    let sx = vp.sx(x);
    let sy = vp.sy(y);
    let fsize = vp.s(size).max(8.0);
    draw_text_ex(
        text,
        sx + vp.s(1.2),
        sy + vp.s(1.2),
        TextParams {
            font: Some(font),
            font_size: fsize.round() as u16,
            color: Color::new(0.0, 0.0, 0.0, color.a * 0.80),
            ..Default::default()
        },
    );
    draw_text_ex(
        text,
        sx,
        sy,
        TextParams {
            font: Some(font),
            font_size: fsize.round() as u16,
            color,
            ..Default::default()
        },
    );
}

/// Draws horizontally centered TrueType text inside virtual width `w` starting at `x`.
#[allow(clippy::too_many_arguments)]
pub fn draw_vtext_centered(
    vp: Viewport,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    size: f32,
    color: Color,
) {
    let fsize = vp.s(size).max(8.0);
    let px_size = fsize.round() as u16;
    let dims = measure_text(text, Some(font), px_size, 1.0);
    let tx = vp.sx(x) + (vp.s(w) - dims.width) * 0.5;
    let ty = vp.sy(y);
    draw_text_ex(
        text,
        tx + vp.s(1.2),
        ty + vp.s(1.2),
        TextParams {
            font: Some(font),
            font_size: px_size,
            color: Color::new(0.0, 0.0, 0.0, color.a * 0.80),
            ..Default::default()
        },
    );
    draw_text_ex(
        text,
        tx,
        ty,
        TextParams {
            font: Some(font),
            font_size: px_size,
            color,
            ..Default::default()
        },
    );
}

/// Draws a clickable gothic-brass button and returns hover + click state.
#[allow(clippy::too_many_arguments)]
pub fn draw_button(
    vp: Viewport,
    font: &Font,
    mouse: Vec2,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    enabled: bool,
    accent: Color,
    font_size: f32,
) -> ButtonState {
    let hovered = enabled && point_in_rect(mouse, x, y, w, h);
    let bg = if !enabled {
        Color::new(0.11, 0.09, 0.11, 0.78)
    } else if hovered {
        Color::new(0.29, 0.17, 0.19, 0.98)
    } else {
        Color::new(0.15, 0.10, 0.13, 0.96)
    };
    let border = if !enabled {
        Color::new(0.35, 0.30, 0.32, 0.65)
    } else if hovered {
        accent
    } else {
        BRASS_DIM
    };
    let text_col = if !enabled {
        MUTED_TEXT
    } else if hovered {
        CREAM_TEXT
    } else {
        Color::new(0.93, 0.89, 0.83, 1.0)
    };

    draw_panel(vp, x, y, w, h, bg, border);
    draw_vtext_centered(vp, font, label, x, y + h * 0.65, w, font_size, text_col);
    ButtonState {
        hovered,
        clicked: hovered && is_mouse_button_pressed(MouseButton::Left),
    }
}

/// Word-wraps TrueType text inside `max_w` virtual pixels and returns final baseline Y.
#[allow(clippy::too_many_arguments)]
pub fn draw_wrapped_vtext(
    vp: Viewport,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let fsize = vp.s(size).max(8.0).round() as u16;
    let max_px = vp.s(max_w);
    let mut line = String::new();
    let mut cur_y = y;

    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        let dims = measure_text(&candidate, Some(font), fsize, 1.0);
        if dims.width > max_px && !line.is_empty() {
            draw_vtext(vp, font, &line, x, cur_y, size, color);
            cur_y += line_h;
            line = word.to_owned();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        draw_vtext(vp, font, &line, x, cur_y, size, color);
        cur_y += line_h;
    }
    cur_y
}
