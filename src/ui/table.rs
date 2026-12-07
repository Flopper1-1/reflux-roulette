use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::types::{
    DrinkKind, GamePhase, RuleBreakdown, ShotGlass, TrickCard, WardenDeception, MAX_INTOXICATION,
    MAX_SOUL_STABILITY,
};
use crate::ui::character::draw_lady_vesper;
use crate::ui::theme::{
    draw_button, draw_panel, draw_vtext, draw_vtext_centered, draw_wrapped_vtext, drink_color,
    point_in_rect, ChaosEffect, Viewport, AMBER_CANDLE, BG_MAHOGANY, BG_MAHOGANY_LIGHT, BG_VOID,
    BG_WALL, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD, FROST_CYAN,
    MUTED_TEXT, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
};

/// Ambient ember, frost, or spark particle.
#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Color,
}

/// Floating delta text popup over glasses or gauges.
#[derive(Debug, Clone)]
pub struct FloatingPopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: Color,
    pub life: f32,
    pub max_life: f32,
}

/// Interactive actions produced by clicking elements on the tavern table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAction {
    None,
    PickGlass(usize),
    SelectCard(TrickCard),
    CancelTargeting,
    UseIceShock,
    NextRound,
    OpenRules,
    BackToMenu,
}

/// Computes the virtual `(x, y, w, h)` hitbox of glass `idx` out of `total` glasses.
pub fn glass_rect(idx: usize, total: usize) -> (f32, f32, f32, f32) {
    let spacing = if total >= 5 { 104.0 } else { 124.0 };
    let total_w = total as f32 * spacing;
    let start_x = 640.0 - total_w * 0.5 + (spacing - 82.0) * 0.5;
    let x = start_x + idx as f32 * spacing;
    (x, 386.0, 82.0, 122.0)
}

/// Computes the virtual `(x, y, w, h)` hitbox of trick card slot `slot` (0..6).
pub fn card_rect(slot: usize) -> (f32, f32, f32, f32) {
    let card_w = 178.0;
    let gap = 14.0;
    let total_w = 6.0 * card_w + 5.0 * gap;
    let start_x = 640.0 - total_w * 0.5;
    let x = start_x + slot as f32 * (card_w + gap);
    (x, 566.0, card_w, 134.0)
}

/// Draws the candlelit tavern backdrop, shelves, mahogany counter, and ambient embers.
pub fn draw_tavern_backdrop(vp: Viewport, time: f32, chaos: ChaosEffect, particles: &[Particle]) {
    clear_background(BG_VOID);

    // Main tavern wall
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    // Back liquor shelves
    for shelf_y in [124.0, 214.0, 304.0] {
        draw_rectangle(
            vp.sx(270.0 + chaos.sway_x * 0.2),
            vp.sy(shelf_y + chaos.sway_y * 0.2),
            vp.s(740.0),
            vp.s(10.0),
            Color::new(0.16, 0.09, 0.08, 0.9),
        );
    }

    // Subtle bottle silhouettes on shelves
    for i in 0..14 {
        let bx = 290.0 + i as f32 * 51.0 + chaos.sway_x * 0.2;
        if (535.0..=745.0).contains(&bx) {
            continue; // keep space behind Lady Vesper clean
        }
        let bh = 36.0 + ((i * 17) % 18) as f32;
        let by = 124.0 - bh + chaos.sway_y * 0.2;
        let col = if i % 3 == 0 {
            Color::new(0.18, 0.28, 0.22, 0.72)
        } else if i % 3 == 1 {
            Color::new(0.28, 0.14, 0.18, 0.72)
        } else {
            Color::new(0.24, 0.19, 0.12, 0.72)
        };
        draw_rectangle(vp.sx(bx), vp.sy(by), vp.s(20.0), vp.s(bh), col);
        draw_rectangle(
            vp.sx(bx + 6.0),
            vp.sy(by - 10.0),
            vp.s(8.0),
            vp.s(10.0),
            col,
        );
    }

    // Flickering candles flanking the bar
    for cx in [318.0, 962.0] {
        let flicker = (time * 8.0 + cx).sin() * 2.5 + (time * 13.0).cos() * 1.5;
        let glow_r = 68.0 + flicker * 2.5;
        draw_circle(
            vp.sx(cx + chaos.sway_x * 0.3),
            vp.sy(326.0 + chaos.sway_y * 0.3),
            vp.s(glow_r),
            Color::new(0.95, 0.60, 0.18, 0.11),
        );
        draw_rectangle(
            vp.sx(cx - 8.0 + chaos.sway_x * 0.3),
            vp.sy(336.0 + chaos.sway_y * 0.3),
            vp.s(16.0),
            vp.s(38.0),
            CREAM_TEXT,
        );
        draw_circle(
            vp.sx(cx + chaos.sway_x * 0.3),
            vp.sy(326.0 + flicker * 0.4 + chaos.sway_y * 0.3),
            vp.s(6.5),
            AMBER_CANDLE,
        );
    }

    // Mahogany bar counter
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(374.0 + chaos.sway_y * 0.35),
        vp.s(1280.0),
        vp.s(180.0),
        BG_MAHOGANY,
    );
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(374.0 + chaos.sway_y * 0.35),
        vp.s(1280.0),
        vp.s(10.0),
        BG_MAHOGANY_LIGHT,
    );
    draw_line(
        vp.sx(0.0),
        vp.sy(384.0 + chaos.sway_y * 0.35),
        vp.sx(1280.0),
        vp.sy(384.0 + chaos.sway_y * 0.35),
        vp.s(2.0),
        BRASS_DIM,
    );

    // Lower velvet felt tray area
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(548.0),
        vp.s(1280.0),
        vp.s(172.0),
        Color::new(0.065, 0.045, 0.068, 0.98),
    );
    draw_line(
        vp.sx(0.0),
        vp.sy(548.0),
        vp.sx(1280.0),
        vp.sy(548.0),
        vp.s(2.0),
        BRASS_DIM,
    );

    // Ambient particles
    for p in particles {
        let alpha = (p.life / p.max_life).clamp(0.0, 1.0) * p.color.a;
        let col = Color::new(p.color.r, p.color.g, p.color.b, alpha);
        draw_circle(vp.sx(p.x), vp.sy(p.y), vp.s(p.size), col);
    }
}

/// Renders the entire playable tavern table and returns any triggered user action.
#[allow(clippy::too_many_arguments)]
pub fn draw_game_table(
    vp: Viewport,
    mouse: Vec2,
    state: &GameState,
    disp_player_intox: f32,
    disp_warden_intox: f32,
    time: f32,
    shake: f32,
    particles: &[Particle],
    popups: &[FloatingPopup],
) -> TableAction {
    let chaos = ChaosEffect::from_intox(state.player_intox, time, shake);
    draw_tavern_backdrop(vp, time, chaos, particles);

    // Lady Vesper portrait & dialogue
    draw_lady_vesper(
        vp,
        state.warden_mood,
        state.warden_intox,
        &state.warden_dialogue,
        time,
        chaos.sway_x,
        chaos.sway_y,
    );

    let mut action = TableAction::None;

    // -------------------------------------------------------------------------
    // Top Header: Round Badge, Rule Breakdown Banner, Warden's Deception, Menu
    // -------------------------------------------------------------------------
    draw_panel(vp, 18.0, 14.0, 168.0, 74.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(vp, &format!("ROUND {}", state.round), 32.0, 44.0, 24.0, BRASS);
    let shots_txt = if state.active_rule == RuleBreakdown::DoubleShot {
        "2 shots each"
    } else {
        "1 shot each"
    };
    draw_vtext(vp, shots_txt, 32.0, 70.0, 16.0, MUTED_TEXT);

    // Center Rule Breakdown Banner
    let rule_active = state.active_rule != RuleBreakdown::None;
    let rule_border = if state.active_rule == RuleBreakdown::TripleTab {
        CRIMSON_BRIGHT
    } else if rule_active {
        AMBER_CANDLE
    } else {
        BRASS_DIM
    };
    draw_panel(vp, 200.0, 14.0, 520.0, 74.0, PANEL_DARK, rule_border);
    let rule_title = if rule_active {
        format!("RULE BREAKDOWN: {}", state.active_rule.name())
    } else {
        "HOUSE RULES: STANDARD".to_owned()
    };
    draw_vtext_centered(
        vp,
        &rule_title,
        200.0,
        41.0,
        520.0,
        21.0,
        if rule_active { rule_border } else { CREAM_TEXT },
    );
    if chaos.chromatic_dx.abs() > 0.25 && rule_active {
        draw_vtext_centered(
            vp,
            &rule_title,
            200.0 + chaos.chromatic_dx,
            41.0,
            520.0,
            21.0,
            Color::new(0.85, 0.2, 0.8, 0.35),
        );
    }
    draw_vtext_centered(
        vp,
        state.active_rule.summary(),
        200.0,
        69.0,
        520.0,
        16.0,
        MUTED_TEXT,
    );

    // Top-right Warden's Deception Banner
    let dec_active = state.active_deception != WardenDeception::None;
    let dec_border = if dec_active { VIOLET_SPIRITUM } else { BRASS_DIM };
    draw_panel(vp, 734.0, 14.0, 344.0, 74.0, PANEL_DARK, dec_border);
    draw_vtext(
        vp,
        &format!("VESPER'S DECEPTION: {}", state.active_deception.name()),
        748.0,
        40.0,
        16.5,
        if dec_active { VIOLET_SPIRITUM } else { CREAM_TEXT },
    );
    draw_vtext(
        vp,
        state.active_deception.summary(),
        748.0,
        66.0,
        14.5,
        MUTED_TEXT,
    );

    // Top-right Utility Buttons
    if draw_button(vp, mouse, 1092.0, 14.0, 82.0, 34.0, "RULES", true, BRASS) {
        action = TableAction::OpenRules;
    }
    if draw_button(
        vp,
        mouse,
        1182.0,
        14.0,
        82.0,
        34.0,
        "MENU",
        true,
        CRIMSON_BRIGHT,
    ) {
        action = TableAction::BackToMenu;
    }

    // -------------------------------------------------------------------------
    // Left Scoreboard Panel: Intoxication Gauges, Stability, Coins, Ice-Shard
    // -------------------------------------------------------------------------
    draw_panel(vp, 18.0, 104.0, 260.0, 428.0, PANEL_DARK, BRASS_DIM);
    draw_vtext_centered(vp, "TAVERN SCOREBOARD", 18.0, 130.0, 260.0, 19.0, BRASS);

    draw_intox_gauge(
        vp,
        34.0,
        146.0,
        228.0,
        "YOUR INTOXICATION",
        state.player_intox,
        disp_player_intox,
        chaos.danger_pulse,
    );
    draw_intox_gauge(
        vp,
        34.0,
        220.0,
        228.0,
        "LADY VESPER",
        state.warden_intox,
        disp_warden_intox,
        0.0,
    );

    // Soul Stability Pips
    draw_vtext(vp, "SOUL STABILITY", 34.0, 304.0, 16.0, MUTED_TEXT);
    for i in 0..MAX_SOUL_STABILITY {
        let px = 48.0 + i as f32 * 34.0;
        let py = 326.0;
        let intact = i < state.soul_stability;
        let col = if intact {
            FROST_CYAN
        } else {
            Color::new(0.25, 0.22, 0.28, 0.7)
        };
        draw_poly(vp.sx(px), vp.sy(py), 4, vp.s(11.0), 0.0, col);
        draw_poly_lines(vp.sx(px), vp.sy(py), 4, vp.s(11.0), 0.0, vp.s(1.6), BRASS_DIM);
    }
    draw_vtext(
        vp,
        &format!("{}/3", state.soul_stability),
        162.0,
        332.0,
        17.0,
        if state.soul_stability <= 1 {
            CRIMSON_BRIGHT
        } else {
            FROST_CYAN
        },
    );

    // Skull Coins Counter
    draw_panel(vp, 34.0, 354.0, 228.0, 48.0, PANEL_INNER, BRASS_DIM);
    draw_circle(vp.sx(58.0), vp.sy(378.0), vp.s(12.0), BRASS);
    draw_circle_lines(vp.sx(58.0), vp.sy(378.0), vp.s(12.0), vp.s(1.6), CREAM_TEXT);
    draw_vtext(
        vp,
        &format!("SKULL COINS: {}", state.coins),
        80.0,
        385.0,
        20.0,
        BRASS,
    );

    // Ice-Shard Shock Button
    let shock_ready = matches!(
        state.phase,
        GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
    ) && state.player_intox > 0;
    let shock_accent = if state.consecutive_ice_shocks >= 2 {
        CRIMSON_BRIGHT
    } else {
        FROST_CYAN
    };
    if draw_button(
        vp,
        mouse,
        34.0,
        416.0,
        228.0,
        52.0,
        "ICE-SHARD SHOCK [S]",
        shock_ready,
        shock_accent,
    ) {
        action = TableAction::UseIceShock;
    }
    let shock_hint = if state.consecutive_ice_shocks >= 2 {
        "DANGER: NEXT USE = VOID BLACKOUT!"
    } else {
        "-3 Intox | Resets if skipped 1 round"
    };
    draw_vtext_centered(
        vp,
        shock_hint,
        24.0,
        488.0,
        248.0,
        14.0,
        if state.consecutive_ice_shocks >= 2 {
            CRIMSON_BRIGHT
        } else {
            MUTED_TEXT
        },
    );

    if state.player_intox >= 11 {
        draw_vtext_centered(
            vp,
            "90%+ INTOX: AVOID SPIRITUM!",
            24.0,
            512.0,
            248.0,
            14.5,
            VIOLET_SPIRITUM,
        );
    }

    // -------------------------------------------------------------------------
    // Right Panel: Patron Whisper + Compact Tavern Log
    // -------------------------------------------------------------------------
    draw_panel(vp, 1002.0, 104.0, 260.0, 428.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(vp, "PATRON WHISPER", 1018.0, 130.0, 17.5, AMBER_CANDLE);
    draw_vtext(
        vp,
        &format!("- {}", state.patron_tip.patron_name),
        1018.0,
        152.0,
        14.5,
        BRASS,
    );
    draw_wrapped_vtext(
        vp,
        state.patron_tip.quote,
        1018.0,
        174.0,
        228.0,
        14.5,
        18.0,
        CREAM_TEXT,
    );

    draw_line(
        vp.sx(1018.0),
        vp.sy(270.0),
        vp.sx(1246.0),
        vp.sy(270.0),
        vp.s(1.2),
        BRASS_DIM,
    );
    draw_vtext(vp, "TAVERN LEDGER", 1018.0, 294.0, 17.0, BRASS);
    let mut ly = 318.0;
    let start_idx = state.log.len().saturating_sub(6);
    for entry in &state.log[start_idx..] {
        ly = draw_wrapped_vtext(vp, entry, 1018.0, ly, 228.0, 13.5, 16.5, MUTED_TEXT);
        ly += 4.0;
        if ly > 515.0 {
            break;
        }
    }

    // -------------------------------------------------------------------------
    // Center Counter: Tray Preview Ribbon & Shot Glasses
    // -------------------------------------------------------------------------
    draw_panel(vp, 304.0, 326.0, 672.0, 40.0, PANEL_DARK, BRASS_DIM);
    let mut summary = String::from("TRAY CONTENTS:  ");
    for (i, slot) in state.tray_preview.iter().enumerate() {
        if i > 0 {
            summary.push_str("  |  ");
        }
        match slot {
            Some(d) => summary.push_str(d.short_label()),
            None => summary.push_str("??? (Blind)"),
        }
    }
    draw_vtext_centered(vp, &summary, 304.0, 352.0, 672.0, 15.0, CREAM_TEXT);

    // Targeting or Round Interlude Prompt Banner
    match state.phase {
        GamePhase::SelectingGlassForCard(card) => {
            draw_panel(vp, 350.0, 514.0, 580.0, 28.0, PANEL_INNER, FROST_CYAN);
            draw_vtext_centered(
                vp,
                &format!(
                    "SELECT A MYSTERY GLASS FOR {}  (RIGHT-CLICK / ESC TO CANCEL)",
                    card.name().to_uppercase()
                ),
                350.0,
                533.0,
                580.0,
                14.5,
                FROST_CYAN,
            );
            if is_mouse_button_pressed(MouseButton::Right) {
                action = TableAction::CancelTargeting;
            }
        }
        GamePhase::RoundInterlude => {
            if draw_button(
                vp,
                mouse,
                490.0,
                404.0,
                300.0,
                64.0,
                "DEAL NEXT ROUND [SPACE]",
                true,
                BRASS,
            ) {
                action = TableAction::NextRound;
            }
        }
        GamePhase::PlayerTurn | GamePhase::GameOver(_) => {}
    }

    // Draw Interactive Shot Glasses (when not in RoundInterlude overlay)
    if state.phase != GamePhase::RoundInterlude {
        let total = state.glasses.len();
        for (idx, glass) in state.glasses.iter().enumerate() {
            let (gx, gy, gw, gh) = glass_rect(idx, total);
            let can_click = !glass.consumed
                && matches!(
                    state.phase,
                    GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
                );
            let hovered = can_click && point_in_rect(mouse, gx, gy, gw, gh);
            let lift = if hovered { -9.0 } else { 0.0 };
            let is_trapped = state.forced_warden_glass == Some(idx);

            draw_shot_glass(
                vp,
                idx,
                glass,
                gx + chaos.sway_x * 0.25,
                gy + lift + chaos.sway_y * 0.25,
                gw,
                gh,
                hovered,
                is_trapped,
                time,
            );
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                action = TableAction::PickGlass(idx);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Bottom Trick Card Fan
    // -------------------------------------------------------------------------
    let selecting_card = match state.phase {
        GamePhase::SelectingGlassForCard(c) => Some(c),
        _ => None,
    };

    for (slot, card) in TrickCard::ALL.iter().copied().enumerate() {
        let (cx, cy, cw, ch) = card_rect(slot);
        let cost = state.card_cost(card);
        let playable = state.can_play_card(card).is_ok();
        let is_selected = selecting_card == Some(card);
        let hovered = playable && point_in_rect(mouse, cx, cy, cw, ch);
        let lift = if is_selected {
            -14.0
        } else if hovered {
            -10.0
        } else {
            0.0
        };

        let bg = if is_selected {
            Color::new(0.20, 0.28, 0.34, 0.98)
        } else if hovered {
            Color::new(0.22, 0.14, 0.17, 0.98)
        } else if playable {
            PANEL_DARK
        } else {
            Color::new(0.08, 0.06, 0.08, 0.72)
        };
        let border = if is_selected {
            FROST_CYAN
        } else if hovered {
            BRASS
        } else if playable {
            BRASS_DIM
        } else {
            Color::new(0.28, 0.24, 0.28, 0.6)
        };

        draw_panel(vp, cx, cy + lift, cw, ch, bg, border);

        // Hotkey & Cost badge
        draw_vtext(
            vp,
            &format!("[{}]", slot + 1),
            cx + 10.0,
            cy + lift + 22.0,
            15.0,
            MUTED_TEXT,
        );
        let cost_col = if state.active_rule == RuleBreakdown::TripleTab {
            CRIMSON_BRIGHT
        } else if state.coins >= cost {
            BRASS
        } else {
            MUTED_TEXT
        };
        draw_vtext(
            vp,
            &format!("{}c", cost),
            cx + cw - 36.0,
            cy + lift + 22.0,
            18.0,
            cost_col,
        );

        draw_vtext_centered(
            vp,
            card.name(),
            cx + 4.0,
            cy + lift + 48.0,
            cw - 8.0,
            17.5,
            if playable { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_wrapped_vtext(
            vp,
            card.description(),
            cx + 10.0,
            cy + lift + 72.0,
            cw - 20.0,
            14.0,
            17.0,
            if playable { MUTED_TEXT } else { Color::new(0.45, 0.42, 0.44, 0.8) },
        );

        if card == TrickCard::PalateCleanser && state.palate_cleanser_cooldown > 0 {
            draw_vtext_centered(
                vp,
                &format!("CD: {}r", state.palate_cleanser_cooldown),
                cx,
                cy + lift + ch - 10.0,
                cw,
                14.0,
                CRIMSON_BRIGHT,
            );
        }

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            action = TableAction::SelectCard(card);
        }
    }

    // Floating popups
    for pop in popups {
        let alpha = (pop.life / pop.max_life).clamp(0.0, 1.0);
        let col = Color::new(pop.color.r, pop.color.g, pop.color.b, alpha);
        draw_vtext_centered(vp, &pop.text, pop.x - 90.0, pop.y, 180.0, 21.0, col);
    }

    // Intoxication Haze / Danger Vignette overlay
    if chaos.vignette_alpha > 0.02 || chaos.danger_pulse > 0.01 {
        let edge_a = (chaos.vignette_alpha * 0.42 + chaos.danger_pulse).clamp(0.0, 0.65);
        let haze = Color::new(0.48, 0.05, 0.14, edge_a);
        draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(14.0), haze);
        draw_rectangle(vp.sx(0.0), vp.sy(706.0), vp.s(1280.0), vp.s(14.0), haze);
        draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(14.0), vp.s(720.0), haze);
        draw_rectangle(vp.sx(1266.0), vp.sy(0.0), vp.s(14.0), vp.s(720.0), haze);
    }

    action
}

#[allow(clippy::too_many_arguments)]
fn draw_intox_gauge(
    vp: Viewport,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    actual: i32,
    displayed: f32,
    danger_pulse: f32,
) {
    let pct = ((actual as f32 / MAX_INTOXICATION as f32) * 100.0).round() as i32;
    draw_vtext(vp, label, x, y + 16.0, 16.0, CREAM_TEXT);
    draw_vtext(
        vp,
        &format!("{}/{} ({}%)", actual, MAX_INTOXICATION, pct),
        x + w - 96.0,
        y + 16.0,
        15.5,
        if actual >= 10 { CRIMSON_BRIGHT } else { BRASS },
    );

    draw_panel(vp, x, y + 24.0, w, 26.0, PANEL_INNER, BRASS_DIM);
    let fill_frac = (displayed / MAX_INTOXICATION as f32).clamp(0.0, 1.0);
    let bar_col = if actual >= 10 {
        Color::new(
            CRIMSON_BRIGHT.r,
            CRIMSON_BRIGHT.g + danger_pulse * 0.25,
            CRIMSON_BRIGHT.b,
            1.0,
        )
    } else if actual >= 6 {
        AMBER_CANDLE
    } else {
        EMERALD
    };
    if fill_frac > 0.005 {
        draw_rectangle(
            vp.sx(x + 3.0),
            vp.sy(y + 27.0),
            vp.s((w - 6.0) * fill_frac),
            vp.s(20.0),
            bar_col,
        );
    }

    // Segment ticks (12 steps)
    for tick in 1..MAX_INTOXICATION {
        let tx = x + 3.0 + ((w - 6.0) * tick as f32 / MAX_INTOXICATION as f32);
        draw_line(
            vp.sx(tx),
            vp.sy(y + 24.0),
            vp.sx(tx),
            vp.sy(y + 50.0),
            vp.s(1.0),
            Color::new(0.05, 0.03, 0.05, 0.65),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_shot_glass(
    vp: Viewport,
    idx: usize,
    glass: &ShotGlass,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    hovered: bool,
    is_trapped: bool,
    time: f32,
) {
    let border = if glass.consumed {
        Color::new(0.32, 0.26, 0.30, 0.45)
    } else if is_trapped {
        FROST_CYAN
    } else if hovered {
        BRASS
    } else {
        BRASS_DIM
    };

    // Subtle coaster base
    draw_rectangle(
        vp.sx(x + 6.0),
        vp.sy(y + h - 10.0),
        vp.s(w - 12.0),
        vp.s(8.0),
        Color::new(0.11, 0.06, 0.06, 0.9),
    );

    // Glass body
    let glass_bg = if glass.consumed {
        Color::new(0.12, 0.09, 0.11, 0.35)
    } else if hovered {
        Color::new(0.24, 0.19, 0.24, 0.85)
    } else {
        Color::new(0.16, 0.12, 0.17, 0.80)
    };
    draw_panel(vp, x + 8.0, y + 12.0, w - 16.0, h - 22.0, glass_bg, border);

    if !glass.consumed {
        // Liquid fill
        let liq_col = if glass.revealed_to_player {
            drink_color(glass.drink)
        } else {
            let pulse = (time * 3.0 + idx as f32).sin() * 0.05;
            Color::new(0.45 + pulse, 0.28, 0.42, 0.86)
        };
        draw_rectangle(
            vp.sx(x + 12.0),
            vp.sy(y + 44.0),
            vp.s(w - 24.0),
            vp.s(h - 58.0),
            liq_col,
        );

        // Glass rim highlight
        draw_line(
            vp.sx(x + 12.0),
            vp.sy(y + 16.0),
            vp.sx(x + w - 12.0),
            vp.sy(y + 16.0),
            vp.s(2.0),
            Color::new(0.95, 0.92, 0.90, 0.45),
        );

        if glass.revealed_to_player {
            let tag = match glass.drink {
                DrinkKind::GhostWater => "WATER\n+0/+1c",
                DrinkKind::MirageTonic => "TONIC\n-1",
                DrinkKind::AmberBitter => "BITTER\n+1",
                DrinkKind::CinderRye => "RYE\n+2",
                DrinkKind::BrimstoneAbsinthe => "ABSIN\n+3",
                DrinkKind::Spiritum => "SPIRIT\n+5",
            };
            for (li, part) in tag.split('\n').enumerate() {
                draw_vtext_centered(
                    vp,
                    part,
                    x,
                    y + 72.0 + li as f32 * 18.0,
                    w,
                    15.0,
                    CREAM_TEXT,
                );
            }
        } else {
            draw_vtext_centered(vp, "?", x, y + 84.0, w, 34.0, CREAM_TEXT);
        }

        // Status badges above glass
        if is_trapped {
            draw_vtext_centered(vp, "TRAPPED", x, y + 6.0, w, 14.0, FROST_CYAN);
        } else if glass.diluted {
            draw_vtext_centered(vp, "DILUTED", x, y + 6.0, w, 14.0, EMERALD);
        }
    } else {
        draw_vtext_centered(vp, "EMPTY", x, y + 68.0, w, 15.0, MUTED_TEXT);
    }

    draw_vtext_centered(
        vp,
        &format!("#{}", idx + 1),
        x,
        y + h + 12.0,
        w,
        15.0,
        if glass.consumed { MUTED_TEXT } else { BRASS },
    );
}
