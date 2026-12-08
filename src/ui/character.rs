use macroquad::prelude::*;

use crate::game::types::WardenMood;
use crate::ui::theme::{
    draw_button, draw_panel, draw_pill, draw_vtext, draw_wrapped_vtext, ButtonState, UiFonts,
    Viewport, AMBER_CANDLE, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON, CRIMSON_BRIGHT, EMERALD,
    FROST_CYAN, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
};

fn mood_badge(mood: WardenMood) -> (&'static str, Color) {
    match mood {
        WardenMood::Smug => ("SMUG", BRASS),
        WardenMood::Intrigued => ("INTRIGUED", FROST_CYAN),
        WardenMood::Tipsy => ("TIPSY", AMBER_CANDLE),
        WardenMood::Rattled => ("RATTLED", CRIMSON_BRIGHT),
        WardenMood::Shocked => ("SHOCKED", VIOLET_SPIRITUM),
        WardenMood::Defeated => ("DEFEATED", EMERALD),
    }
}

/// Draws Lady Vesper on the left-center stage and a crisp, non-overlapping
/// dialogue panel beside her with typewriter text and a voice replay button.
#[allow(clippy::too_many_arguments)]
pub fn draw_lady_vesper(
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
    let sway = (time * 1.6).sin() * (2.2 + tipsy_factor * 7.0);
    let breathe = (time * 2.3).sin() * 2.2;
    let cx = 414.0 + sway + chaos_x * 0.45 - recoil * 14.0;
    let cy = 192.0 + breathe + chaos_y * 0.45 - recoil * 6.0;

    // Back aura behind Lady Vesper
    let aura_col = match mood {
        WardenMood::Shocked | WardenMood::Defeated => Color::new(0.58, 0.16, 0.42, 0.22),
        WardenMood::Rattled => Color::new(0.78, 0.25, 0.18, 0.20),
        _ => Color::new(0.88, 0.58, 0.22, 0.15),
    };
    draw_circle(vp.sx(cx), vp.sy(cy + 8.0), vp.s(108.0), aura_col);

    // Formal Victorian-gothic tailcoat shoulders & torso (clean, non-suggestive)
    let coat_dark = Color::new(0.10, 0.075, 0.135, 1.0);
    let coat_trim = Color::new(0.26, 0.11, 0.16, 1.0);
    draw_triangle(
        vec2(vp.sx(cx - 102.0), vp.sy(cy + 132.0)),
        vec2(vp.sx(cx + 102.0), vp.sy(cy + 132.0)),
        vec2(vp.sx(cx), vp.sy(cy + 24.0)),
        coat_dark,
    );
    draw_rectangle(
        vp.sx(cx - 68.0),
        vp.sy(cy + 52.0),
        vp.s(136.0),
        vp.s(80.0),
        coat_dark,
    );

    // High velvet collar
    draw_triangle(
        vec2(vp.sx(cx - 42.0), vp.sy(cy + 52.0)),
        vec2(vp.sx(cx - 14.0), vp.sy(cy + 52.0)),
        vec2(vp.sx(cx - 34.0), vp.sy(cy + 22.0)),
        coat_trim,
    );
    draw_triangle(
        vec2(vp.sx(cx + 42.0), vp.sy(cy + 52.0)),
        vec2(vp.sx(cx + 14.0), vp.sy(cy + 52.0)),
        vec2(vp.sx(cx + 34.0), vp.sy(cy + 22.0)),
        coat_trim,
    );

    // Crisp ivory cravat & brass brooch
    draw_triangle(
        vec2(vp.sx(cx - 14.0), vp.sy(cy + 50.0)),
        vec2(vp.sx(cx + 14.0), vp.sy(cy + 50.0)),
        vec2(vp.sx(cx), vp.sy(cy + 104.0)),
        CREAM_TEXT,
    );
    draw_circle(vp.sx(cx), vp.sy(cy + 62.0), vp.s(5.8), BRASS);
    draw_circle(vp.sx(cx), vp.sy(cy + 62.0), vp.s(2.6), CRIMSON);

    // Coat lapels + double-breasted brass buttons
    draw_line(
        vp.sx(cx - 46.0),
        vp.sy(cy + 56.0),
        vp.sx(cx - 10.0),
        vp.sy(cy + 114.0),
        vp.s(2.2),
        BRASS_DIM,
    );
    draw_line(
        vp.sx(cx + 46.0),
        vp.sy(cy + 56.0),
        vp.sx(cx + 10.0),
        vp.sy(cy + 114.0),
        vp.s(2.2),
        BRASS_DIM,
    );
    for by in [82.0, 102.0] {
        draw_circle(vp.sx(cx - 26.0), vp.sy(cy + by), vp.s(2.8), BRASS);
        draw_circle(vp.sx(cx + 26.0), vp.sy(cy + by), vp.s(2.8), BRASS);
    }

    // Neck & porcelain face
    draw_rectangle(
        vp.sx(cx - 11.0),
        vp.sy(cy + 24.0),
        vp.s(22.0),
        vp.s(26.0),
        Color::new(0.84, 0.78, 0.75, 1.0),
    );

    // Sleek dark hair
    let hair_col = Color::new(0.075, 0.055, 0.105, 1.0);
    draw_circle(vp.sx(cx), vp.sy(cy - 6.0), vp.s(41.0), hair_col);
    draw_rectangle(
        vp.sx(cx - 39.0),
        vp.sy(cy - 6.0),
        vp.s(15.0),
        vp.s(48.0),
        hair_col,
    );
    draw_rectangle(
        vp.sx(cx + 24.0),
        vp.sy(cy - 6.0),
        vp.s(15.0),
        vp.s(48.0),
        hair_col,
    );

    // Face
    let face_col = Color::new(0.91, 0.86, 0.83, 1.0);
    draw_circle(vp.sx(cx), vp.sy(cy - 2.0), vp.s(32.0), face_col);

    if tipsy_factor > 0.35 {
        let tint_a = (tipsy_factor - 0.35) * 0.42;
        draw_circle(
            vp.sx(cx - 16.0),
            vp.sy(cy + 7.0),
            vp.s(6.5),
            Color::new(0.86, 0.32, 0.35, tint_a),
        );
        draw_circle(
            vp.sx(cx + 16.0),
            vp.sy(cy + 7.0),
            vp.s(6.5),
            Color::new(0.86, 0.32, 0.35, tint_a),
        );
    }

    // Gothic top hat with brass band & feather plume
    draw_triangle(
        vec2(vp.sx(cx - 28.0), vp.sy(cy - 44.0)),
        vec2(vp.sx(cx - 50.0), vp.sy(cy - 78.0)),
        vec2(vp.sx(cx - 22.0), vp.sy(cy - 54.0)),
        CRIMSON,
    );
    draw_rectangle(
        vp.sx(cx - 46.0),
        vp.sy(cy - 36.0),
        vp.s(92.0),
        vp.s(9.0),
        Color::new(0.085, 0.065, 0.115, 1.0),
    );
    draw_rectangle_lines(
        vp.sx(cx - 46.0),
        vp.sy(cy - 36.0),
        vp.s(92.0),
        vp.s(9.0),
        vp.s(1.6),
        BRASS,
    );
    draw_rectangle(
        vp.sx(cx - 26.0),
        vp.sy(cy - 76.0),
        vp.s(52.0),
        vp.s(40.0),
        Color::new(0.105, 0.075, 0.140, 1.0),
    );
    draw_rectangle(
        vp.sx(cx - 26.0),
        vp.sy(cy - 45.0),
        vp.s(52.0),
        vp.s(8.0),
        CRIMSON,
    );
    draw_circle(vp.sx(cx), vp.sy(cy - 41.0), vp.s(4.5), BRASS);

    // Expressive eyes, brows, and brass monocle
    let eye_col = match mood {
        WardenMood::Shocked | WardenMood::Defeated => VIOLET_SPIRITUM,
        WardenMood::Rattled => AMBER_CANDLE,
        _ => Color::new(0.84, 0.24, 0.28, 1.0),
    };
    let eye_y = cy - 4.0;
    let blink = ((time * 0.7).sin() > 0.985) && !matches!(mood, WardenMood::Shocked);
    if blink || matches!(mood, WardenMood::Defeated) {
        draw_line(
            vp.sx(cx - 18.0),
            vp.sy(eye_y),
            vp.sx(cx - 6.0),
            vp.sy(eye_y + 2.0),
            vp.s(2.2),
            hair_col,
        );
        draw_line(
            vp.sx(cx + 6.0),
            vp.sy(eye_y + 2.0),
            vp.sx(cx + 18.0),
            vp.sy(eye_y),
            vp.s(2.2),
            hair_col,
        );
    } else {
        draw_circle(vp.sx(cx - 12.0), vp.sy(eye_y), vp.s(4.5), CREAM_TEXT);
        draw_circle(vp.sx(cx + 12.0), vp.sy(eye_y), vp.s(4.5), CREAM_TEXT);
        let pupil_r = if matches!(mood, WardenMood::Shocked) { 1.8 } else { 3.0 };
        draw_circle(vp.sx(cx - 12.0), vp.sy(eye_y), vp.s(pupil_r), eye_col);
        draw_circle(vp.sx(cx + 12.0), vp.sy(eye_y), vp.s(pupil_r), eye_col);
    }

    draw_circle_lines(vp.sx(cx + 12.0), vp.sy(eye_y), vp.s(8.5), vp.s(1.6), BRASS);
    draw_line(
        vp.sx(cx + 20.0),
        vp.sy(eye_y + 3.0),
        vp.sx(cx + 26.0),
        vp.sy(cy + 30.0),
        vp.s(1.1),
        BRASS_DIM,
    );

    let (brow_tilt_l, brow_tilt_r) = match mood {
        WardenMood::Smug => (2.0, -3.2),
        WardenMood::Intrigued => (-3.2, 2.0),
        WardenMood::Tipsy => (-1.0, -1.0),
        WardenMood::Rattled => (-3.8, -3.8),
        WardenMood::Shocked => (-5.5, -5.5),
        WardenMood::Defeated => (3.2, 3.2),
    };
    draw_line(
        vp.sx(cx - 20.0),
        vp.sy(eye_y - 10.0 + brow_tilt_l),
        vp.sx(cx - 6.0),
        vp.sy(eye_y - 11.0),
        vp.s(1.9),
        hair_col,
    );
    draw_line(
        vp.sx(cx + 6.0),
        vp.sy(eye_y - 11.0),
        vp.sx(cx + 20.0),
        vp.sy(eye_y - 10.0 + brow_tilt_r),
        vp.s(1.9),
        hair_col,
    );

    let mouth_y = cy + 14.0;
    match mood {
        WardenMood::Smug | WardenMood::Intrigued => {
            draw_line(
                vp.sx(cx - 7.0),
                vp.sy(mouth_y),
                vp.sx(cx + 8.0),
                vp.sy(mouth_y - 2.5),
                vp.s(2.0),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
        }
        WardenMood::Shocked => {
            draw_circle(
                vp.sx(cx),
                vp.sy(mouth_y + 1.0),
                vp.s(4.5),
                Color::new(0.25, 0.08, 0.12, 1.0),
            );
        }
        WardenMood::Rattled | WardenMood::Defeated => {
            draw_line(
                vp.sx(cx - 7.0),
                vp.sy(mouth_y + 2.0),
                vp.sx(cx),
                vp.sy(mouth_y - 1.0),
                vp.s(1.9),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
            draw_line(
                vp.sx(cx),
                vp.sy(mouth_y - 1.0),
                vp.sx(cx + 7.0),
                vp.sy(mouth_y + 2.0),
                vp.s(1.9),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
        }
        WardenMood::Tipsy => {
            draw_line(
                vp.sx(cx - 7.0),
                vp.sy(mouth_y),
                vp.sx(cx + 7.0),
                vp.sy(mouth_y + 1.0),
                vp.s(1.9),
                Color::new(0.45, 0.16, 0.20, 1.0),
            );
        }
    }

    // Wide, crystal-clear Dialogue Box beside Lady Vesper (zero overlap!)
    if warden_intox >= 9 {
        for s in 0..3 {
            let a = time * 3.0 + s as f32 * 2.09;
            let sx = cx + a.cos() * 36.0;
            let sy = cy - 84.0 + a.sin() * 7.5;
            draw_circle(vp.sx(sx), vp.sy(sy), vp.s(3.2), AMBER_CANDLE);
        }
    }

    let bx = 534.0 + chaos_x * 0.25;
    let by = 96.0 + chaos_y * 0.25;
    let bw = 446.0;
    let bh = 148.0;
    draw_panel(vp, bx, by, bw, bh, PANEL_DARK, BRASS_DIM);
    draw_triangle(
        vec2(vp.sx(bx), vp.sy(by + 56.0)),
        vec2(vp.sx(bx), vp.sy(by + 74.0)),
        vec2(vp.sx(bx - 16.0), vp.sy(by + 65.0)),
        BRASS_DIM,
    );

    draw_vtext(
        vp,
        &fonts.display,
        "LADY VESPER",
        bx + 16.0,
        by + 28.0,
        18.0,
        BRASS,
    );

    let (mood_txt, mood_col) = mood_badge(mood);
    draw_pill(
        vp,
        &fonts.bold,
        bx + 178.0,
        by + 11.0,
        104.0,
        22.0,
        mood_txt,
        PANEL_INNER,
        mood_col,
        mood_col,
        12.5,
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
        FROST_CYAN,
        12.5,
    );

    draw_line(
        vp.sx(bx + 14.0),
        vp.sy(by + 40.0),
        vp.sx(bx + bw - 14.0),
        vp.sy(by + 40.0),
        vp.s(1.0),
        Color::new(0.89, 0.72, 0.36, 0.24),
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
