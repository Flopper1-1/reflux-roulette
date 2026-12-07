use macroquad::prelude::*;

use crate::game::types::WardenMood;
use crate::ui::theme::{
    draw_panel, draw_wrapped_vtext, AMBER_CANDLE, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON,
    PANEL_DARK, Viewport,
};

/// Draws Lady Vesper, the formal gothic Tavern Warden, seated across the counter.
pub fn draw_lady_vesper(
    vp: Viewport,
    mood: WardenMood,
    warden_intox: i32,
    dialogue: &str,
    time: f32,
    chaos_x: f32,
    chaos_y: f32,
) {
    let tipsy_factor = (warden_intox as f32 / 12.0).clamp(0.0, 1.0);
    let sway = (time * 1.6).sin() * (2.5 + tipsy_factor * 8.0);
    let breathe = (time * 2.3).sin() * 2.5;
    let cx = 640.0 + sway + chaos_x * 0.55;
    let cy = 248.0 + breathe + chaos_y * 0.55;

    // Back aura behind the Warden
    let aura_col = match mood {
        WardenMood::Shocked | WardenMood::Defeated => Color::new(0.55, 0.14, 0.35, 0.18),
        WardenMood::Rattled => Color::new(0.75, 0.25, 0.18, 0.18),
        _ => Color::new(0.85, 0.55, 0.20, 0.13),
    };
    draw_circle(vp.sx(cx), vp.sy(cy + 10.0), vp.s(132.0), aura_col);

    // Formal Victorian-gothic tailcoat shoulders & torso (no suggestive styling)
    let coat_dark = Color::new(0.11, 0.08, 0.14, 1.0);
    let coat_trim = Color::new(0.24, 0.11, 0.16, 1.0);
    draw_triangle(
        vec2(vp.sx(cx - 115.0), vp.sy(cy + 150.0)),
        vec2(vp.sx(cx + 115.0), vp.sy(cy + 150.0)),
        vec2(vp.sx(cx), vp.sy(cy + 28.0)),
        coat_dark,
    );
    draw_rectangle(
        vp.sx(cx - 78.0),
        vp.sy(cy + 58.0),
        vp.s(156.0),
        vp.s(92.0),
        coat_dark,
    );

    // High velvet collar
    draw_triangle(
        vec2(vp.sx(cx - 46.0), vp.sy(cy + 58.0)),
        vec2(vp.sx(cx - 16.0), vp.sy(cy + 58.0)),
        vec2(vp.sx(cx - 38.0), vp.sy(cy + 24.0)),
        coat_trim,
    );
    draw_triangle(
        vec2(vp.sx(cx + 46.0), vp.sy(cy + 58.0)),
        vec2(vp.sx(cx + 16.0), vp.sy(cy + 58.0)),
        vec2(vp.sx(cx + 38.0), vp.sy(cy + 24.0)),
        coat_trim,
    );

    // Crisp ivory cravat & brass brooch
    draw_triangle(
        vec2(vp.sx(cx - 16.0), vp.sy(cy + 56.0)),
        vec2(vp.sx(cx + 16.0), vp.sy(cy + 56.0)),
        vec2(vp.sx(cx), vp.sy(cy + 118.0)),
        CREAM_TEXT,
    );
    draw_circle(vp.sx(cx), vp.sy(cy + 70.0), vp.s(6.5), BRASS);
    draw_circle(vp.sx(cx), vp.sy(cy + 70.0), vp.s(3.0), CRIMSON);

    // Coat lapels with brass edge lines
    draw_line(
        vp.sx(cx - 52.0),
        vp.sy(cy + 64.0),
        vp.sx(cx - 12.0),
        vp.sy(cy + 132.0),
        vp.s(2.5),
        BRASS_DIM,
    );
    draw_line(
        vp.sx(cx + 52.0),
        vp.sy(cy + 64.0),
        vp.sx(cx + 12.0),
        vp.sy(cy + 132.0),
        vp.s(2.5),
        BRASS_DIM,
    );

    // Neck & pale porcelain face
    draw_rectangle(
        vp.sx(cx - 13.0),
        vp.sy(cy + 28.0),
        vp.s(26.0),
        vp.s(30.0),
        Color::new(0.84, 0.78, 0.75, 1.0),
    );

    // Sleek dark hair behind head
    let hair_col = Color::new(0.08, 0.06, 0.11, 1.0);
    draw_circle(vp.sx(cx), vp.sy(cy - 6.0), vp.s(46.0), hair_col);
    draw_rectangle(
        vp.sx(cx - 44.0),
        vp.sy(cy - 6.0),
        vp.s(18.0),
        vp.s(54.0),
        hair_col,
    );
    draw_rectangle(
        vp.sx(cx + 26.0),
        vp.sy(cy - 6.0),
        vp.s(18.0),
        vp.s(54.0),
        hair_col,
    );

    // Face
    let face_col = Color::new(0.90, 0.85, 0.82, 1.0);
    draw_circle(vp.sx(cx), vp.sy(cy - 2.0), vp.s(36.0), face_col);

    // Subtle rosy tipsy cheek tint only when intoxicated (non-suggestive)
    if tipsy_factor > 0.35 {
        let tint_a = (tipsy_factor - 0.35) * 0.45;
        draw_circle(
            vp.sx(cx - 18.0),
            vp.sy(cy + 8.0),
            vp.s(7.5),
            Color::new(0.85, 0.32, 0.35, tint_a),
        );
        draw_circle(
            vp.sx(cx + 18.0),
            vp.sy(cy + 8.0),
            vp.s(7.5),
            Color::new(0.85, 0.32, 0.35, tint_a),
        );
    }

    // Slanted gothic top hat / Warden crown
    draw_rectangle(
        vp.sx(cx - 52.0),
        vp.sy(cy - 40.0),
        vp.s(104.0),
        vp.s(10.0),
        Color::new(0.09, 0.07, 0.12, 1.0),
    );
    draw_rectangle_lines(
        vp.sx(cx - 52.0),
        vp.sy(cy - 40.0),
        vp.s(104.0),
        vp.s(10.0),
        vp.s(1.6),
        BRASS,
    );
    draw_rectangle(
        vp.sx(cx - 30.0),
        vp.sy(cy - 86.0),
        vp.s(60.0),
        vp.s(46.0),
        Color::new(0.11, 0.08, 0.15, 1.0),
    );
    draw_rectangle(
        vp.sx(cx - 30.0),
        vp.sy(cy - 50.0),
        vp.s(60.0),
        vp.s(9.0),
        CRIMSON,
    );
    draw_circle(vp.sx(cx), vp.sy(cy - 46.0), vp.s(5.0), BRASS);

    // Expressive eyes, brows, and brass monocle
    let eye_col = match mood {
        WardenMood::Shocked | WardenMood::Defeated => Color::new(0.68, 0.40, 0.95, 1.0),
        WardenMood::Rattled => AMBER_CANDLE,
        _ => Color::new(0.82, 0.24, 0.28, 1.0),
    };
    let eye_y = cy - 4.0;
    let blink = ((time * 0.7).sin() > 0.985) && !matches!(mood, WardenMood::Shocked);
    if blink || matches!(mood, WardenMood::Defeated) {
        draw_line(
            vp.sx(cx - 20.0),
            vp.sy(eye_y),
            vp.sx(cx - 7.0),
            vp.sy(eye_y + 2.0),
            vp.s(2.4),
            hair_col,
        );
        draw_line(
            vp.sx(cx + 7.0),
            vp.sy(eye_y + 2.0),
            vp.sx(cx + 20.0),
            vp.sy(eye_y),
            vp.s(2.4),
            hair_col,
        );
    } else {
        draw_circle(vp.sx(cx - 14.0), vp.sy(eye_y), vp.s(5.0), CREAM_TEXT);
        draw_circle(vp.sx(cx + 14.0), vp.sy(eye_y), vp.s(5.0), CREAM_TEXT);
        let pupil_r = if matches!(mood, WardenMood::Shocked) { 2.0 } else { 3.3 };
        draw_circle(vp.sx(cx - 14.0), vp.sy(eye_y), vp.s(pupil_r), eye_col);
        draw_circle(vp.sx(cx + 14.0), vp.sy(eye_y), vp.s(pupil_r), eye_col);
    }

    // Brass monocle on right eye + chain
    draw_circle_lines(vp.sx(cx + 14.0), vp.sy(eye_y), vp.s(9.5), vp.s(1.8), BRASS);
    draw_line(
        vp.sx(cx + 23.0),
        vp.sy(eye_y + 3.0),
        vp.sx(cx + 30.0),
        vp.sy(cy + 34.0),
        vp.s(1.2),
        BRASS_DIM,
    );

    // Eyebrows according to mood
    let (brow_tilt_l, brow_tilt_r) = match mood {
        WardenMood::Smug => (2.0, -3.5),
        WardenMood::Intrigued => (-3.5, 2.0),
        WardenMood::Tipsy => (-1.0, -1.0),
        WardenMood::Rattled => (-4.0, -4.0),
        WardenMood::Shocked => (-6.0, -6.0),
        WardenMood::Defeated => (3.5, 3.5),
    };
    draw_line(
        vp.sx(cx - 22.0),
        vp.sy(eye_y - 11.0 + brow_tilt_l),
        vp.sx(cx - 7.0),
        vp.sy(eye_y - 12.0),
        vp.s(2.0),
        hair_col,
    );
    draw_line(
        vp.sx(cx + 7.0),
        vp.sy(eye_y - 12.0),
        vp.sx(cx + 22.0),
        vp.sy(eye_y - 11.0 + brow_tilt_r),
        vp.s(2.0),
        hair_col,
    );

    // Mouth according to mood
    let mouth_y = cy + 16.0;
    match mood {
        WardenMood::Smug | WardenMood::Intrigued => {
            draw_line(
                vp.sx(cx - 8.0),
                vp.sy(mouth_y),
                vp.sx(cx + 9.0),
                vp.sy(mouth_y - 3.0),
                vp.s(2.2),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
        }
        WardenMood::Shocked => {
            draw_circle(
                vp.sx(cx),
                vp.sy(mouth_y + 1.0),
                vp.s(5.0),
                Color::new(0.25, 0.08, 0.12, 1.0),
            );
        }
        WardenMood::Rattled | WardenMood::Defeated => {
            draw_line(
                vp.sx(cx - 8.0),
                vp.sy(mouth_y + 2.0),
                vp.sx(cx),
                vp.sy(mouth_y - 1.0),
                vp.s(2.0),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
            draw_line(
                vp.sx(cx),
                vp.sy(mouth_y - 1.0),
                vp.sx(cx + 8.0),
                vp.sy(mouth_y + 2.0),
                vp.s(2.0),
                Color::new(0.35, 0.14, 0.18, 1.0),
            );
        }
        WardenMood::Tipsy => {
            draw_line(
                vp.sx(cx - 8.0),
                vp.sy(mouth_y),
                vp.sx(cx + 8.0),
                vp.sy(mouth_y + 1.0),
                vp.s(2.0),
                Color::new(0.45, 0.16, 0.20, 1.0),
            );
        }
    }

    // Speech bubble to the right of Lady Vesper
    let bx = 776.0 + chaos_x * 0.4;
    let by = 112.0 + chaos_y * 0.4;
    let bw = 248.0;
    let bh = 118.0;
    draw_panel(vp, bx, by, bw, bh, PANEL_DARK, BRASS_DIM);
    draw_triangle(
        vec2(vp.sx(bx), vp.sy(by + 58.0)),
        vec2(vp.sx(bx), vp.sy(by + 74.0)),
        vec2(vp.sx(bx - 16.0), vp.sy(by + 68.0)),
        BRASS_DIM,
    );
    draw_wrapped_vtext(
        vp,
        &format!("Lady Vesper: \"{}\"", dialogue),
        bx + 12.0,
        by + 24.0,
        bw - 24.0,
        15.5,
        19.0,
        CREAM_TEXT,
    );
}
