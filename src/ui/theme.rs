use macroquad::prelude::*;

use crate::game::types::{DrinkKind, MAX_INTOXICATION};

pub const VIRTUAL_W: f32 = 1280.0;
pub const VIRTUAL_H: f32 = 720.0;

// Gothic Pandemonium Tavern Palette
pub const BG_VOID: Color = Color::new(0.055, 0.039, 0.059, 1.0);
pub const BG_WALL: Color = Color::new(0.110, 0.067, 0.086, 1.0);
pub const BG_MAHOGANY: Color = Color::new(0.180, 0.094, 0.071, 1.0);
pub const BG_MAHOGANY_LIGHT: Color = Color::new(0.265, 0.138, 0.098, 1.0);
pub const PANEL_DARK: Color = Color::new(0.085, 0.060, 0.078, 0.94);
pub const PANEL_INNER: Color = Color::new(0.130, 0.090, 0.112, 0.95);

pub const BRASS: Color = Color::new(0.831, 0.659, 0.314, 1.0);
pub const BRASS_DIM: Color = Color::new(0.520, 0.400, 0.195, 1.0);
pub const CREAM_TEXT: Color = Color::new(0.949, 0.906, 0.824, 1.0);
pub const MUTED_TEXT: Color = Color::new(0.678, 0.616, 0.569, 1.0);

pub const CRIMSON: Color = Color::new(0.800, 0.212, 0.239, 1.0);
pub const CRIMSON_BRIGHT: Color = Color::new(0.950, 0.290, 0.310, 1.0);
pub const AMBER_CANDLE: Color = Color::new(0.960, 0.670, 0.260, 1.0);
pub const EMERALD: Color = Color::new(0.230, 0.740, 0.480, 1.0);
pub const VIOLET_SPIRITUM: Color = Color::new(0.686, 0.290, 0.941, 1.0);
pub const FROST_CYAN: Color = Color::new(0.451, 0.875, 0.961, 1.0);

/// Mapping between the virtual 1280x720 canvas and the live window.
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

    /// Converts a virtual X coordinate into screen pixels.
    pub fn sx(&self, vx: f32) -> f32 {
        self.offset_x + vx * self.scale
    }

    /// Converts a virtual Y coordinate into screen pixels.
    pub fn sy(&self, vy: f32) -> f32 {
        self.offset_y + vy * self.scale
    }

    /// Converts a virtual length into screen pixels.
    pub fn s(&self, len: f32) -> f32 {
        len * self.scale
    }

    /// Returns the mouse position in virtual `1280x720` coordinates.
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
            (intensity - 0.25).max(0.0) * 7.5
        } else {
            0.0
        };
        let shake_x = (time * 47.0).sin() * shake * 10.0;
        let shake_y = (time * 53.0).cos() * shake * 8.0;
        let sway_x = (time * 1.9).sin() * wobble_amp + shake_x;
        let sway_y = (time * 2.5).cos() * (wobble_amp * 0.65) + shake_y;
        let chromatic_dx = if player_intox >= 6 {
            ((intensity - 0.45).max(0.0) * 5.0) * (time * 3.1).sin()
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
        DrinkKind::GhostWater => Color::new(0.62, 0.85, 0.94, 0.92),
        DrinkKind::MirageTonic => Color::new(0.32, 0.88, 0.72, 0.92),
        DrinkKind::AmberBitter => Color::new(0.92, 0.64, 0.22, 0.94),
        DrinkKind::CinderRye => Color::new(0.86, 0.37, 0.16, 0.95),
        DrinkKind::BrimstoneAbsinthe => Color::new(0.24, 0.84, 0.36, 0.95),
        DrinkKind::Spiritum => VIOLET_SPIRITUM,
    }
}

/// Checks if `point` lies inside virtual rectangle `(x, y, w, h)`.
pub fn point_in_rect(point: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    point.x >= x && point.x <= x + w && point.y >= y && point.y <= y + h
}

/// Draws a filled and brass-bordered panel in virtual coordinates.
pub fn draw_panel(vp: Viewport, x: f32, y: f32, w: f32, h: f32, bg: Color, border: Color) {
    draw_rectangle(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), bg);
    draw_rectangle_lines(vp.sx(x), vp.sy(y), vp.s(w), vp.s(h), vp.s(2.0), border);
}

/// Draws text in virtual coordinates with a subtle drop shadow.
pub fn draw_vtext(
    vp: Viewport,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
) {
    let sx = vp.sx(x);
    let sy = vp.sy(y);
    let fsize = vp.s(size).max(8.0);
    draw_text(
        text,
        sx + vp.s(1.2),
        sy + vp.s(1.2),
        fsize,
        Color::new(0.0, 0.0, 0.0, color.a * 0.75),
    );
    draw_text(text, sx, sy, fsize, color);
}

/// Draws horizontally centered text inside virtual width `w` starting at `x`.
pub fn draw_vtext_centered(
    vp: Viewport,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    size: f32,
    color: Color,
) {
    let fsize = vp.s(size).max(8.0);
    let dims = measure_text(text, None, fsize.round() as u16, 1.0);
    let tx = vp.sx(x) + (vp.s(w) - dims.width) * 0.5;
    let ty = vp.sy(y);
    draw_text(
        text,
        tx + vp.s(1.2),
        ty + vp.s(1.2),
        fsize,
        Color::new(0.0, 0.0, 0.0, color.a * 0.75),
    );
    draw_text(text, tx, ty, fsize, color);
}

/// Draws a clickable gothic-brass button and returns `true` if clicked this frame.
#[allow(clippy::too_many_arguments)]
pub fn draw_button(
    vp: Viewport,
    mouse: Vec2,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    enabled: bool,
    accent: Color,
) -> bool {
    let hovered = enabled && point_in_rect(mouse, x, y, w, h);
    let bg = if !enabled {
        Color::new(0.11, 0.09, 0.11, 0.78)
    } else if hovered {
        Color::new(0.27, 0.16, 0.17, 0.97)
    } else {
        Color::new(0.15, 0.10, 0.12, 0.94)
    };
    let border = if !enabled {
        Color::new(0.35, 0.30, 0.30, 0.65)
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
        Color::new(0.90, 0.85, 0.78, 1.0)
    };

    draw_panel(vp, x, y, w, h, bg, border);
    draw_vtext_centered(vp, label, x, y + h * 0.64, w, 20.0, text_col);
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

/// Simple word-wrapper for virtual text inside `max_w` virtual pixels.
#[allow(clippy::too_many_arguments)]
pub fn draw_wrapped_vtext(
    vp: Viewport,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let fsize = vp.s(size).max(8.0);
    let max_px = vp.s(max_w);
    let mut line = String::new();
    let mut cur_y = y;

    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        let dims = measure_text(&candidate, None, fsize.round() as u16, 1.0);
        if dims.width > max_px && !line.is_empty() {
            draw_vtext(vp, &line, x, cur_y, size, color);
            cur_y += line_h;
            line = word.to_owned();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        draw_vtext(vp, &line, x, cur_y, size, color);
        cur_y += line_h;
    }
    cur_y
}
