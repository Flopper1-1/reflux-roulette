use macroquad::prelude::*;

use crate::game::types::WardenMood;
use crate::ui::theme::{
    draw_button, draw_panel, draw_pill, draw_vtext, draw_wrapped_vtext, ButtonState, UiFonts,
    Viewport, AMBER_CANDLE, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD, FROST_CYAN,
    MUTED_TEXT, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
};

pub const CLAUDIUS_TERRA: Color = Color::new(0.851, 0.467, 0.341, 1.0);
pub const CLAUDIUS_GLOW: Color = Color::new(0.965, 0.675, 0.470, 1.0);

fn claudius_mood_badge(mood: WardenMood) -> (&'static str, Color) {
    match mood {
        WardenMood::Smug => ("CALIBRATED", CLAUDIUS_TERRA),
        WardenMood::Intrigued => ("ANALYZING", FROST_CYAN),
        WardenMood::Tipsy => ("DRIFTING", AMBER_CANDLE),
        WardenMood::Rattled => ("OVERCLOCKED", CRIMSON_BRIGHT),
        WardenMood::Shocked => ("SHORT-CIRCUIT", VIOLET_SPIRITUM),
        WardenMood::Defeated => ("STANDBY", EMERALD),
    }
}

/// Draws a rotating 8-ray terracotta starburst emblem representing Claudius's core.
pub fn draw_claudius_starburst(
    vp: Viewport,
    cx: f32,
    cy: f32,
    radius: f32,
    rot: f32,
    col: Color,
) {
    for i in 0..8 {
        let angle = rot + (i as f32) * std::f32::consts::FRAC_PI_4;
        let x2 = cx + angle.cos() * radius;
        let y2 = cy + angle.sin() * radius;
        draw_line(
            vp.sx(cx),
            vp.sy(cy),
            vp.sx(x2),
            vp.sy(y2),
            vp.s(3.2),
            col,
        );
        draw_circle(vp.sx(x2), vp.sy(y2), vp.s(2.4), CLAUDIUS_GLOW);
    }
    draw_circle(vp.sx(cx), vp.sy(cy), vp.s(radius * 0.34), col);
}

/// Draws Claudius as the helpful Clockwork AI Bartender inside the top-right panel.
#[allow(clippy::too_many_arguments)]
pub fn draw_claudius_companion(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    x: f32,
    y: f32,
    w: f32,
    comment: &str,
    scan_cooldown: u32,
    can_ask: bool,
    time: f32,
) -> ButtonState {
    draw_vtext(
        vp,
        &fonts.display,
        "CLAUDIUS · AI",
        x + 16.0,
        y + 26.0,
        16.5,
        CLAUDIUS_TERRA,
    );

    // Compact Clockwork AI bust beside his header
    let bx = x + w - 42.0;
    let by = y + 40.0 + (time * 2.5).sin() * 1.8;
    draw_claudius_starburst(vp, bx, by, 22.0, time * 0.85, Color::new(0.85, 0.47, 0.34, 0.35));
    draw_panel(vp, bx - 16.0, by - 14.0, 32.0, 24.0, Color::new(0.14, 0.10, 0.12, 1.0), CLAUDIUS_TERRA);
    // Glowing amber visor eyes
    let blink = (time * 0.9).sin() > 0.97;
    if blink {
        draw_line(
            vp.sx(bx - 10.0),
            vp.sy(by - 2.0),
            vp.sx(bx - 4.0),
            vp.sy(by - 2.0),
            vp.s(2.0),
            CLAUDIUS_GLOW,
        );
        draw_line(
            vp.sx(bx + 4.0),
            vp.sy(by - 2.0),
            vp.sx(bx + 10.0),
            vp.sy(by - 2.0),
            vp.s(2.0),
            CLAUDIUS_GLOW,
        );
    } else {
        draw_circle(vp.sx(bx - 7.0), vp.sy(by - 2.0), vp.s(2.6), CLAUDIUS_GLOW);
        draw_circle(vp.sx(bx + 7.0), vp.sy(by - 2.0), vp.s(2.6), CLAUDIUS_GLOW);
    }

    let badge_txt = if scan_cooldown == 0 {
        "SCAN READY"
    } else if scan_cooldown >= 50 {
        "ODDS MODE"
    } else {
        "RECHARGING"
    };
    draw_pill(
        vp,
        &fonts.bold,
        x + 16.0,
        y + 34.0,
        104.0,
        20.0,
        badge_txt,
        PANEL_INNER,
        if scan_cooldown == 0 { EMERALD } else { CLAUDIUS_TERRA },
        if scan_cooldown == 0 { EMERALD } else { CREAM_TEXT },
        11.5,
    );

    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        comment,
        x + 16.0,
        y + 76.0,
        w - 32.0,
        14.0,
        17.5,
        CREAM_TEXT,
    );

    let btn_label = if scan_cooldown == 0 {
        "ASK CLAUDIUS + SCAN [C]"
    } else {
        "ASK CLAUDIUS (ODDS) [C]"
    };
    draw_button(
        vp,
        &fonts.bold,
        mouse,
        x + 16.0,
        y + 132.0,
        w - 32.0,
        34.0,
        btn_label,
        can_ask,
        CLAUDIUS_TERRA,
        13.5,
    )
}

/// Draws Claudius seated across the mahogany bar as the selectable AI Rival Boss.
#[allow(clippy::too_many_arguments)]
pub fn draw_claudius_rival(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    mood: WardenMood,
    warden_intox: i32,
    dialogue_visible: &str,
    time: f32,
    chaos_x: f32,
    chaos_y: f32,
    recoil: f32,
) -> ButtonState {
    let tipsy_factor = (warden_intox as f32 / 12.0).clamp(0.0, 1.0);
    let sway = (time * 1.7).sin() * (2.0 + tipsy_factor * 7.5);
    let breathe = (time * 2.4).sin() * 2.2;
    let cx = 414.0 + sway + chaos_x * 0.45 - recoil * 14.0;
    let cy = 192.0 + breathe + chaos_y * 0.45 - recoil * 6.0;

    // Rotating terracotta starburst halo behind Claudius
    let spin_speed = 0.7 + tipsy_factor * 1.8;
    draw_claudius_starburst(
        vp,
        cx,
        cy - 12.0,
        96.0,
        time * spin_speed,
        Color::new(0.851, 0.467, 0.341, 0.24),
    );

    // Brass-trimmed terracotta bartender waistcoat & crisp shirt
    let coat_col = Color::new(0.32, 0.14, 0.12, 1.0);
    let coat_dark = Color::new(0.14, 0.08, 0.09, 1.0);
    draw_triangle(
        vec2(vp.sx(cx - 100.0), vp.sy(cy + 132.0)),
        vec2(vp.sx(cx + 100.0), vp.sy(cy + 132.0)),
        vec2(vp.sx(cx), vp.sy(cy + 26.0)),
        coat_dark,
    );
    draw_rectangle(
        vp.sx(cx - 66.0),
        vp.sy(cy + 50.0),
        vp.s(132.0),
        vp.s(82.0),
        coat_col,
    );
    draw_rectangle_lines(
        vp.sx(cx - 66.0),
        vp.sy(cy + 50.0),
        vp.s(132.0),
        vp.s(82.0),
        vp.s(2.0),
        BRASS_DIM,
    );

    // Ivory shirt placket & terracotta bow-tie
    draw_triangle(
        vec2(vp.sx(cx - 22.0), vp.sy(cy + 50.0)),
        vec2(vp.sx(cx + 22.0), vp.sy(cy + 50.0)),
        vec2(vp.sx(cx), vp.sy(cy + 106.0)),
        CREAM_TEXT,
    );
    draw_triangle(
        vec2(vp.sx(cx - 16.0), vp.sy(cy + 48.0)),
        vec2(vp.sx(cx - 16.0), vp.sy(cy + 62.0)),
        vec2(vp.sx(cx), vp.sy(cy + 55.0)),
        CLAUDIUS_TERRA,
    );
    draw_triangle(
        vec2(vp.sx(cx + 16.0), vp.sy(cy + 48.0)),
        vec2(vp.sx(cx + 16.0), vp.sy(cy + 62.0)),
        vec2(vp.sx(cx), vp.sy(cy + 55.0)),
        CLAUDIUS_TERRA,
    );
    draw_circle(vp.sx(cx), vp.sy(cy + 55.0), vp.s(4.0), BRASS);

    // Clockwork neck & brass-chassis head
    draw_rectangle(
        vp.sx(cx - 12.0),
        vp.sy(cy + 26.0),
        vp.s(24.0),
        vp.s(24.0),
        BRASS_DIM,
    );
    draw_panel(
        vp,
        cx - 42.0,
        cy - 34.0,
        84.0,
        64.0,
        Color::new(0.14, 0.10, 0.12, 1.0),
        CLAUDIUS_TERRA,
    );

    // Terracotta bartender bowler hat with spinning mini starburst emblem
    draw_rectangle(
        vp.sx(cx - 48.0),
        vp.sy(cy - 40.0),
        vp.s(96.0),
        vp.s(8.0),
        coat_dark,
    );
    draw_rectangle(
        vp.sx(cx - 28.0),
        vp.sy(cy - 68.0),
        vp.s(56.0),
        vp.s(28.0),
        coat_col,
    );
    draw_rectangle_lines(
        vp.sx(cx - 28.0),
        vp.sy(cy - 68.0),
        vp.s(56.0),
        vp.s(28.0),
        vp.s(1.6),
        BRASS,
    );
    draw_claudius_starburst(vp, cx, cy - 54.0, 9.0, -time * 1.4, CLAUDIUS_TERRA);

    // Glowing amber visor screen
    draw_panel(
        vp,
        cx - 32.0,
        cy - 22.0,
        64.0,
        36.0,
        Color::new(0.06, 0.04, 0.06, 1.0),
        BRASS_DIM,
    );
    let eye_col = match mood {
        WardenMood::Shocked | WardenMood::Defeated => VIOLET_SPIRITUM,
        WardenMood::Rattled => CRIMSON_BRIGHT,
        _ => CLAUDIUS_GLOW,
    };

    if matches!(mood, WardenMood::Defeated) {
        draw_line(
            vp.sx(cx - 20.0),
            vp.sy(cy - 4.0),
            vp.sx(cx - 8.0),
            vp.sy(cy - 4.0),
            vp.s(2.4),
            MUTED_TEXT,
        );
        draw_line(
            vp.sx(cx + 8.0),
            vp.sy(cy - 4.0),
            vp.sx(cx + 20.0),
            vp.sy(cy - 4.0),
            vp.s(2.4),
            MUTED_TEXT,
        );
    } else if matches!(mood, WardenMood::Shocked) {
        draw_vtext(vp, &fonts.bold, "X", cx - 19.0, cy + 2.0, 17.0, eye_col);
        draw_vtext(vp, &fonts.bold, "X", cx + 9.0, cy + 2.0, 17.0, eye_col);
    } else {
        let eye_r = if matches!(mood, WardenMood::Rattled) { 5.5 } else { 4.8 };
        draw_circle(vp.sx(cx - 14.0), vp.sy(cy - 5.0), vp.s(eye_r), eye_col);
        draw_circle(vp.sx(cx + 14.0), vp.sy(cy - 5.0), vp.s(eye_r), eye_col);
    }

    // Animated equalizer bars at base of chassis
    for b in 0..7 {
        let h = 3.0 + ((time * 8.0 + b as f32 * 1.1).sin().abs() * 7.0);
        draw_rectangle(
            vp.sx(cx - 20.0 + b as f32 * 6.0),
            vp.sy(cy + 24.0 - h),
            vp.s(4.0),
            vp.s(h),
            CLAUDIUS_TERRA,
        );
    }

    // Orbiting dizzy stars when Claudius hits high intoxication (>= 9)
    if warden_intox >= 9 {
        for s in 0..3 {
            let a = time * 3.2 + s as f32 * 2.09;
            let sx = cx + a.cos() * 38.0;
            let sy = cy - 78.0 + a.sin() * 8.0;
            draw_circle(vp.sx(sx), vp.sy(sy), vp.s(3.5), AMBER_CANDLE);
        }
    }

    // Wide Dialogue Box beside Claudius
    let bx = 534.0 + chaos_x * 0.25;
    let by = 96.0 + chaos_y * 0.25;
    let bw = 446.0;
    let bh = 148.0;
    draw_panel(vp, bx, by, bw, bh, PANEL_DARK, CLAUDIUS_TERRA);
    draw_triangle(
        vec2(vp.sx(bx), vp.sy(by + 56.0)),
        vec2(vp.sx(bx), vp.sy(by + 74.0)),
        vec2(vp.sx(bx - 16.0), vp.sy(by + 65.0)),
        CLAUDIUS_TERRA,
    );

    draw_vtext(
        vp,
        &fonts.display,
        "CLAUDIUS · AI",
        bx + 16.0,
        by + 28.0,
        18.0,
        CLAUDIUS_TERRA,
    );

    let (mood_txt, mood_col) = claudius_mood_badge(mood);
    draw_pill(
        vp,
        &fonts.bold,
        bx + 190.0,
        by + 11.0,
        112.0,
        22.0,
        mood_txt,
        PANEL_INNER,
        mood_col,
        mood_col,
        12.0,
    );

    let replay_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        bx + bw - 96.0,
        by + 10.0,
        82.0,
        24.0,
        "VOICE",
        true,
        CLAUDIUS_GLOW,
        12.5,
    );

    draw_line(
        vp.sx(bx + 14.0),
        vp.sy(by + 40.0),
        vp.sx(bx + bw - 14.0),
        vp.sy(by + 40.0),
        vp.s(1.0),
        Color::new(0.85, 0.47, 0.34, 0.30),
    );

    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        &format!("\"{}\"", dialogue_visible),
        bx + 16.0,
        by + 66.0,
        bw - 32.0,
        18.0,
        24.0,
        CREAM_TEXT,
    );

    replay_btn
}
