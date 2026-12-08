use macroquad::prelude::*;

use crate::ui::theme::{draw_panel, draw_vtext_centered, UiFonts, Viewport, PANEL_DARK};

pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Per-glass spring animation state for dealing, shuffling, hovering, and drinking.
#[derive(Debug, Clone)]
pub struct GlassAnim {
    pub deal_progress: f32,
    pub deal_delay: f32,
    pub lift: f32,
    pub tilt_timer: f32,
    pub shuffle_timer: f32,
    pub shuffle_dir: f32,
    pub flash_alpha: f32,
    pub flash_color: Color,
}

impl GlassAnim {
    pub fn new(idx: usize) -> Self {
        Self {
            deal_progress: 0.0,
            deal_delay: idx as f32 * 0.075,
            lift: 0.0,
            tilt_timer: 0.0,
            shuffle_timer: 0.0,
            shuffle_dir: if idx.is_multiple_of(2) { 1.0 } else { -1.0 },
            flash_alpha: 0.0,
            flash_color: WHITE,
        }
    }

    pub fn trigger_flash(&mut self, color: Color) {
        self.flash_color = color;
        self.flash_alpha = 1.0;
    }

    pub fn update(&mut self, dt: f32, hovered: bool) {
        if self.deal_delay > 0.0 {
            self.deal_delay = (self.deal_delay - dt).max(0.0);
        } else if self.deal_progress < 1.0 {
            self.deal_progress = (self.deal_progress + dt * 3.4).min(1.0);
        }

        let target_lift = if hovered { -11.0 } else { 0.0 };
        self.lift += (target_lift - self.lift) * (dt * 14.0).min(1.0);

        if self.tilt_timer > 0.0 {
            self.tilt_timer = (self.tilt_timer - dt).max(0.0);
        }
        if self.shuffle_timer > 0.0 {
            self.shuffle_timer = (self.shuffle_timer - dt).max(0.0);
        }
        if self.flash_alpha > 0.0 {
            self.flash_alpha = (self.flash_alpha - dt * 2.2).max(0.0);
        }
    }

    pub fn deal_y_offset(&self) -> f32 {
        (1.0 - ease_out_back(self.deal_progress)) * -48.0
    }

    pub fn shuffle_x_offset(&self) -> f32 {
        if self.shuffle_timer <= 0.0 {
            return 0.0;
        }
        let p = self.shuffle_timer / 0.55;
        (p * std::f32::consts::TAU * 2.0).sin() * 24.0 * p * self.shuffle_dir
    }

    pub fn drink_tilt_offset(&self) -> f32 {
        if self.tilt_timer <= 0.0 {
            return 0.0;
        }
        let p = 1.0 - (self.tilt_timer / 0.42);
        (p * std::f32::consts::PI).sin() * 14.0
    }
}

/// Glowing beam projectile flying from a Trick Card to its target glass or gauge.
#[derive(Debug, Clone)]
pub struct CardBeam {
    pub start_x: f32,
    pub start_y: f32,
    pub end_x: f32,
    pub end_y: f32,
    pub progress: f32,
    pub color: Color,
}

impl CardBeam {
    pub fn update(&mut self, dt: f32) {
        self.progress = (self.progress + dt * 3.2).min(1.0);
    }

    pub fn is_done(&self) -> bool {
        self.progress >= 1.0
    }

    pub fn draw(&self, vp: Viewport) {
        let t = ease_out_cubic(self.progress);
        let arc_y = -(t * std::f32::consts::PI).sin() * 44.0;
        let x = self.start_x + (self.end_x - self.start_x) * t;
        let y = self.start_y + (self.end_y - self.start_y) * t + arc_y;

        for step in 1..=4 {
            let bt = (t - step as f32 * 0.045).max(0.0);
            let barc = -(bt * std::f32::consts::PI).sin() * 44.0;
            let bx = self.start_x + (self.end_x - self.start_x) * bt;
            let by = self.start_y + (self.end_y - self.start_y) * bt + barc;
            let alpha = (1.0 - step as f32 * 0.22) * (1.0 - self.progress * 0.3);
            draw_circle(
                vp.sx(bx),
                vp.sy(by),
                vp.s(8.0 - step as f32 * 1.4),
                Color::new(self.color.r, self.color.g, self.color.b, alpha),
            );
        }
        draw_circle(vp.sx(x), vp.sy(y), vp.s(10.0), self.color);
        draw_circle(
            vp.sx(x),
            vp.sy(y),
            vp.s(5.0),
            Color::new(1.0, 0.98, 0.92, 0.95),
        );
    }
}

/// Expanding shockwave ring effect around glasses, gauges, or Claudius scans.
#[derive(Debug, Clone)]
pub struct ShockwaveRing {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

impl ShockwaveRing {
    pub fn update(&mut self, dt: f32) {
        self.life = (self.life - dt).max(0.0);
        let p = 1.0 - (self.life / self.max_life).clamp(0.0, 1.0);
        self.radius = 12.0 + ease_out_cubic(p) * self.max_radius;
    }

    pub fn is_alive(&self) -> bool {
        self.life > 0.0
    }

    pub fn draw(&self, vp: Viewport) {
        let alpha = (self.life / self.max_life).clamp(0.0, 1.0) * 0.85;
        let col = Color::new(self.color.r, self.color.g, self.color.b, alpha);
        draw_circle_lines(vp.sx(self.x), vp.sy(self.y), vp.s(self.radius), vp.s(3.0), col);
    }
}

/// Center-screen animated announcement stamp for Rule Breakdowns & Stage Clears.
#[derive(Debug, Clone)]
pub struct BannerSlam {
    pub title: String,
    pub subtitle: String,
    pub color: Color,
    pub timer: f32,
    pub duration: f32,
}

impl BannerSlam {
    pub fn new(title: impl Into<String>, subtitle: impl Into<String>, color: Color) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            color,
            timer: 0.0,
            duration: 1.75,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.timer += dt;
    }

    pub fn is_alive(&self) -> bool {
        self.timer < self.duration
    }

    pub fn draw(&self, vp: Viewport, fonts: &UiFonts) {
        let in_t = (self.timer / 0.24).clamp(0.0, 1.0);
        let out_t = ((self.duration - self.timer) / 0.35).clamp(0.0, 1.0);
        let alpha = in_t.min(out_t);
        let scale_pop = 0.86 + ease_out_back(in_t) * 0.14;
        let bw = 540.0 * scale_pop;
        let bh = 86.0 * scale_pop;
        let bx = 640.0 - bw * 0.5;
        let by = 292.0 - bh * 0.5;

        let bg = Color::new(PANEL_DARK.r, PANEL_DARK.g, PANEL_DARK.b, 0.94 * alpha);
        let border = Color::new(self.color.r, self.color.g, self.color.b, alpha);
        draw_panel(vp, bx, by, bw, bh, bg, border);
        draw_vtext_centered(
            vp,
            &fonts.display,
            &self.title,
            bx,
            by + bh * 0.48,
            bw,
            26.0 * scale_pop,
            border,
        );
        draw_vtext_centered(
            vp,
            &fonts.bold,
            &self.subtitle,
            bx,
            by + bh * 0.80,
            bw,
            15.0 * scale_pop,
            Color::new(0.95, 0.92, 0.86, alpha),
        );
    }
}

/// Draws corner crystalline frost shards during an Ice-Shard Shock flash.
pub fn draw_frost_overlay(vp: Viewport, frost_flash: f32) {
    if frost_flash <= 0.01 {
        return;
    }
    let a = (frost_flash * 0.55).clamp(0.0, 0.60);
    let ice = Color::new(0.55, 0.92, 1.0, a);
    let reach = 140.0 * frost_flash;
    draw_triangle(
        vec2(vp.sx(0.0), vp.sy(0.0)),
        vec2(vp.sx(reach), vp.sy(0.0)),
        vec2(vp.sx(0.0), vp.sy(reach)),
        ice,
    );
    draw_triangle(
        vec2(vp.sx(1280.0), vp.sy(0.0)),
        vec2(vp.sx(1280.0 - reach), vp.sy(0.0)),
        vec2(vp.sx(1280.0), vp.sy(reach)),
        ice,
    );
    draw_triangle(
        vec2(vp.sx(0.0), vp.sy(720.0)),
        vec2(vp.sx(reach), vp.sy(720.0)),
        vec2(vp.sx(0.0), vp.sy(720.0 - reach)),
        ice,
    );
    draw_triangle(
        vec2(vp.sx(1280.0), vp.sy(720.0)),
        vec2(vp.sx(1280.0 - reach), vp.sy(720.0)),
        vec2(vp.sx(1280.0), vp.sy(720.0 - reach)),
        ice,
    );
}
