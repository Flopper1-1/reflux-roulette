use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::types::{
    DrinkKind, GameMode, GamePhase, OpponentKind, RuleBreakdown, ShotGlass, TrickCard,
    WardenDeception, CRITICAL_INTOXICATION_THRESHOLD, MAX_INTOXICATION, MAX_SOUL_STABILITY,
};
use crate::ui::anim::{
    draw_frost_overlay, BannerSlam, CardBeam, GlassAnim, ShockwaveRing,
};
use crate::ui::character::draw_lady_vesper;
use crate::ui::claudius::{draw_claudius_companion, draw_claudius_rival, CLAUDIUS_TERRA};
use crate::ui::theme::{
    draw_button, draw_panel, draw_pill, draw_vtext, draw_vtext_centered, draw_wrapped_vtext,
    drink_color, point_in_rect, ChaosEffect, UiFonts, Viewport, AMBER_CANDLE, BG_MAHOGANY,
    BG_MAHOGANY_LIGHT, BG_VOID, BG_WALL, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD,
    FROST_CYAN, MUTED_TEXT, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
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

/// Identifies the currently hovered interactive region so hover SFX play once on enter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverTarget {
    None,
    Button(&'static str),
    Glass(usize),
    Card(usize),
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
    ReplayVoice,
    AskClaudius,
    ToggleBgm,
    ToggleSfx,
    OpenRules,
    BackToMenu,
}

/// Output of drawing the tavern table for one frame.
pub struct TableOutput {
    pub action: TableAction,
    pub hovered: HoverTarget,
}

/// Computes the virtual `(x, y, w, h)` hitbox of glass `idx` out of `total` glasses.
pub fn glass_rect(idx: usize, total: usize) -> (f32, f32, f32, f32) {
    let spacing = if total >= 5 { 114.0 } else { 134.0 };
    let total_w = total as f32 * spacing;
    let start_x = 640.0 - total_w * 0.5 + (spacing - 92.0) * 0.5;
    let x = start_x + idx as f32 * spacing;
    (x, 344.0, 92.0, 144.0)
}

/// Computes the virtual `(x, y, w, h)` hitbox of trick card slot `slot` (0..6).
pub fn card_rect(slot: usize) -> (f32, f32, f32, f32) {
    let card_w = 196.0;
    let gap = 12.0;
    let total_w = 6.0 * card_w + 5.0 * gap;
    let start_x = 640.0 - total_w * 0.5;
    let x = start_x + slot as f32 * (card_w + gap);
    (x, 558.0, card_w, 146.0)
}

/// Draws the candlelit tavern backdrop, shelves, mahogany counter, and ambient embers.
pub fn draw_tavern_backdrop(vp: Viewport, time: f32, chaos: ChaosEffect, particles: &[Particle]) {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    // Back liquor shelves
    for shelf_y in [120.0, 206.0, 290.0] {
        draw_rectangle(
            vp.sx(295.0 + chaos.sway_x * 0.18),
            vp.sy(shelf_y + chaos.sway_y * 0.18),
            vp.s(690.0),
            vp.s(8.0),
            Color::new(0.16, 0.09, 0.08, 0.85),
        );
    }

    // Subtle bottle silhouettes on left side of back shelves
    for i in 0..6 {
        let bx = 304.0 + i as f32 * 40.0 + chaos.sway_x * 0.18;
        if bx > 350.0 && bx < 475.0 {
            continue;
        }
        let bh = 32.0 + ((i * 19) % 16) as f32;
        let by = 120.0 - bh + chaos.sway_y * 0.18;
        let col = Color::new(0.20, 0.14, 0.18, 0.65);
        draw_rectangle(vp.sx(bx), vp.sy(by), vp.s(18.0), vp.s(bh), col);
        draw_rectangle(
            vp.sx(bx + 5.0),
            vp.sy(by - 9.0),
            vp.s(8.0),
            vp.s(9.0),
            col,
        );
    }

    // Warm flickering candles flanking the stage
    for cx in [312.0, 968.0] {
        let flicker = (time * 8.0 + cx).sin() * 2.2 + (time * 13.0).cos() * 1.4;
        let glow_r = 64.0 + flicker * 2.2;
        draw_circle(
            vp.sx(cx + chaos.sway_x * 0.25),
            vp.sy(292.0 + chaos.sway_y * 0.25),
            vp.s(glow_r),
            Color::new(0.95, 0.60, 0.18, 0.10),
        );
        draw_rectangle(
            vp.sx(cx - 7.0 + chaos.sway_x * 0.25),
            vp.sy(302.0 + chaos.sway_y * 0.25),
            vp.s(14.0),
            vp.s(30.0),
            CREAM_TEXT,
        );
        draw_circle(
            vp.sx(cx + chaos.sway_x * 0.25),
            vp.sy(294.0 + flicker * 0.35 + chaos.sway_y * 0.25),
            vp.s(6.0),
            AMBER_CANDLE,
        );
    }

    // Mahogany bar counter
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(324.0 + chaos.sway_y * 0.3),
        vp.s(1280.0),
        vp.s(216.0),
        BG_MAHOGANY,
    );
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(324.0 + chaos.sway_y * 0.3),
        vp.s(1280.0),
        vp.s(10.0),
        BG_MAHOGANY_LIGHT,
    );
    draw_line(
        vp.sx(0.0),
        vp.sy(334.0 + chaos.sway_y * 0.3),
        vp.sx(1280.0),
        vp.sy(334.0 + chaos.sway_y * 0.3),
        vp.s(2.0),
        BRASS_DIM,
    );

    // Lower card felt tray
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(540.0),
        vp.s(1280.0),
        vp.s(180.0),
        Color::new(0.060, 0.042, 0.066, 0.98),
    );
    draw_line(
        vp.sx(0.0),
        vp.sy(540.0),
        vp.sx(1280.0),
        vp.sy(540.0),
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

/// Renders the entire playable tavern table and returns user action + hover target.
#[allow(clippy::too_many_arguments)]
pub fn draw_game_table(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    state: &GameState,
    dialogue_visible: &str,
    disp_player_intox: f32,
    disp_warden_intox: f32,
    bgm_on: bool,
    sfx_on: bool,
    time: f32,
    shake: f32,
    frost_flash: f32,
    opponent_recoil: f32,
    glass_anims: &[GlassAnim],
    beams: &[CardBeam],
    rings: &[ShockwaveRing],
    banner_slam: Option<&BannerSlam>,
    particles: &[Particle],
    popups: &[FloatingPopup],
) -> TableOutput {
    let chaos = ChaosEffect::from_intox(state.player_intox, time, shake);
    draw_tavern_backdrop(vp, time, chaos, particles);

    let mut action = TableAction::None;
    let mut hovered = HoverTarget::None;

    let voice_btn = match state.opponent {
        OpponentKind::LadyVesper => draw_lady_vesper(
            vp,
            fonts,
            mouse,
            state.warden_mood,
            state.warden_intox,
            dialogue_visible,
            time,
            chaos.sway_x,
            chaos.sway_y,
            opponent_recoil,
        ),
        OpponentKind::Claudius => draw_claudius_rival(
            vp,
            fonts,
            mouse,
            state.warden_mood,
            state.warden_intox,
            dialogue_visible,
            time,
            chaos.sway_x,
            chaos.sway_y,
            opponent_recoil,
        ),
    };
    if voice_btn.hovered {
        hovered = HoverTarget::Button("voice_replay");
    }
    if voice_btn.clicked {
        action = TableAction::ReplayVoice;
    }

    // -------------------------------------------------------------------------
    // Top Header (`y: 10..84`): Round/Stage, Rule Breakdown, Deception, 2x2 Utility
    // -------------------------------------------------------------------------
    draw_panel(vp, 16.0, 10.0, 166.0, 74.0, PANEL_DARK, BRASS_DIM);
    let round_title = if state.mode == GameMode::EndlessTab {
        format!("STG {} · R{}", state.endless_stage, state.round)
    } else if state.daily_seed {
        format!("DAILY · R{}", state.round)
    } else {
        format!("ROUND {}", state.round)
    };
    draw_vtext(
        vp,
        &fonts.display,
        &round_title,
        28.0,
        41.0,
        if state.mode == GameMode::EndlessTab || state.daily_seed {
            19.0
        } else {
            24.0
        },
        BRASS,
    );
    let shots_txt = if let Some(relic) = state.active_relic {
        relic.name()
    } else if state.active_rule == RuleBreakdown::DoubleShot {
        "2 shots per side"
    } else {
        "1 shot per side"
    };
    draw_vtext(
        vp,
        &fonts.bold,
        shots_txt,
        28.0,
        68.0,
        14.0,
        if state.active_relic.is_some() {
            AMBER_CANDLE
        } else {
            MUTED_TEXT
        },
    );

    let rule_active = state.active_rule != RuleBreakdown::None;
    let rule_border = if state.active_rule == RuleBreakdown::TripleTab {
        CRIMSON_BRIGHT
    } else if rule_active {
        AMBER_CANDLE
    } else {
        BRASS_DIM
    };
    draw_panel(vp, 194.0, 10.0, 532.0, 74.0, PANEL_DARK, rule_border);
    let rule_title = if rule_active {
        format!("RULE BREAKDOWN: {}", state.active_rule.name())
    } else {
        "HOUSE RULES: STANDARD".to_owned()
    };
    draw_vtext_centered(
        vp,
        &fonts.display,
        &rule_title,
        194.0,
        38.0,
        532.0,
        21.0,
        if rule_active { rule_border } else { CREAM_TEXT },
    );
    if chaos.chromatic_dx.abs() > 0.25 && rule_active {
        draw_vtext_centered(
            vp,
            &fonts.display,
            &rule_title,
            194.0 + chaos.chromatic_dx,
            38.0,
            532.0,
            21.0,
            Color::new(0.85, 0.2, 0.8, 0.35),
        );
    }
    draw_vtext_centered(
        vp,
        &fonts.bold,
        state.active_rule.summary(),
        194.0,
        68.0,
        532.0,
        16.0,
        MUTED_TEXT,
    );

    let dec_active = state.active_deception != WardenDeception::None;
    let dec_border = if dec_active { VIOLET_SPIRITUM } else { BRASS_DIM };
    draw_panel(vp, 738.0, 10.0, 316.0, 74.0, PANEL_DARK, dec_border);
    let opp_prefix = match state.opponent {
        OpponentKind::LadyVesper => "VESPER",
        OpponentKind::Claudius => "CLAUDIUS",
    };
    draw_vtext(
        vp,
        &fonts.bold,
        &format!("{}: {}", opp_prefix, state.active_deception.name()),
        752.0,
        36.0,
        16.0,
        if dec_active { VIOLET_SPIRITUM } else { CREAM_TEXT },
    );
    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        state.active_deception.summary(),
        752.0,
        58.0,
        290.0,
        14.0,
        17.0,
        MUTED_TEXT,
    );

    // 2x2 Utility buttons (`1066..1264`)
    let bgm_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        1066.0,
        10.0,
        96.0,
        34.0,
        if bgm_on { "BGM: ON" } else { "BGM: OFF" },
        true,
        if bgm_on { EMERALD } else { MUTED_TEXT },
        14.0,
    );
    if bgm_btn.hovered {
        hovered = HoverTarget::Button("bgm");
    }
    if bgm_btn.clicked {
        action = TableAction::ToggleBgm;
    }

    let sfx_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        1168.0,
        10.0,
        96.0,
        34.0,
        if sfx_on { "SFX: ON" } else { "SFX: OFF" },
        true,
        if sfx_on { FROST_CYAN } else { MUTED_TEXT },
        14.0,
    );
    if sfx_btn.hovered {
        hovered = HoverTarget::Button("sfx");
    }
    if sfx_btn.clicked {
        action = TableAction::ToggleSfx;
    }

    let rules_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        1066.0,
        50.0,
        96.0,
        34.0,
        "RULES",
        true,
        BRASS,
        14.5,
    );
    if rules_btn.hovered {
        hovered = HoverTarget::Button("rules");
    }
    if rules_btn.clicked {
        action = TableAction::OpenRules;
    }

    let menu_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        1168.0,
        50.0,
        96.0,
        34.0,
        "MENU",
        true,
        CRIMSON_BRIGHT,
        14.5,
    );
    if menu_btn.hovered {
        hovered = HoverTarget::Button("menu");
    }
    if menu_btn.clicked {
        action = TableAction::BackToMenu;
    }

    // -------------------------------------------------------------------------
    // Left Scoreboard (`x: 16..286, y: 96..530`)
    // -------------------------------------------------------------------------
    draw_panel(vp, 16.0, 96.0, 270.0, 434.0, PANEL_DARK, BRASS_DIM);
    draw_vtext_centered(
        vp,
        &fonts.display,
        "SCOREBOARD",
        16.0,
        125.0,
        270.0,
        19.0,
        BRASS,
    );

    draw_intox_gauge(
        vp,
        fonts,
        32.0,
        142.0,
        238.0,
        "YOUR INTOXICATION",
        state.player_intox,
        disp_player_intox,
        chaos.danger_pulse,
    );
    draw_intox_gauge(
        vp,
        fonts,
        32.0,
        214.0,
        238.0,
        state.opponent.display_name(),
        state.warden_intox,
        disp_warden_intox,
        0.0,
    );

    // Soul Stability Crystals
    draw_vtext(vp, &fonts.bold, "SOUL STABILITY", 32.0, 300.0, 15.0, MUTED_TEXT);
    for i in 0..MAX_SOUL_STABILITY {
        let px = 46.0 + i as f32 * 32.0;
        let py = 324.0;
        let intact = i < state.soul_stability;
        let col = if intact {
            FROST_CYAN
        } else {
            Color::new(0.24, 0.20, 0.26, 0.7)
        };
        draw_poly(vp.sx(px), vp.sy(py), 4, vp.s(11.0), 0.0, col);
        draw_poly_lines(
            vp.sx(px),
            vp.sy(py),
            4,
            vp.s(11.0),
            0.0,
            vp.s(1.6),
            BRASS_DIM,
        );
    }
    let stab_status = match state.soul_stability {
        3 => ("3/3 STABLE", FROST_CYAN),
        2 => ("2/3 STRAINED", AMBER_CANDLE),
        1 => ("1/3 CRITICAL!", CRIMSON_BRIGHT),
        _ => ("0/3 SHATTERED", CRIMSON_BRIGHT),
    };
    draw_vtext(
        vp,
        &fonts.bold,
        stab_status.0,
        148.0,
        330.0,
        15.5,
        stab_status.1,
    );

    // Skull Coins Box + Round Income indicator
    draw_panel(vp, 32.0, 352.0, 238.0, 50.0, PANEL_INNER, BRASS_DIM);
    draw_circle(vp.sx(56.0), vp.sy(377.0), vp.s(12.0), BRASS);
    draw_circle_lines(vp.sx(56.0), vp.sy(377.0), vp.s(12.0), vp.s(1.6), CREAM_TEXT);
    draw_vtext(
        vp,
        &fonts.bold,
        &format!("{} SKULL COINS", state.coins),
        78.0,
        383.0,
        19.0,
        BRASS,
    );
    let round_income = if state.active_rule == RuleBreakdown::TripleTab {
        "+6c/r"
    } else {
        "+2c/r"
    };
    draw_vtext(
        vp,
        &fonts.bold,
        round_income,
        220.0,
        383.0,
        14.0,
        if state.active_rule == RuleBreakdown::TripleTab {
            CRIMSON_BRIGHT
        } else {
            EMERALD
        },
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
    let shock_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        32.0,
        416.0,
        238.0,
        52.0,
        "ICE-SHARD SHOCK  [S]",
        shock_ready,
        shock_accent,
        17.0,
    );
    if shock_btn.hovered {
        hovered = HoverTarget::Button("ice_shock");
    }
    if shock_btn.clicked {
        action = TableAction::UseIceShock;
    }

    let shock_hint = if state.consecutive_ice_shocks >= 2 {
        "WARNING: NEXT USE = VOID BLACKOUT!"
    } else {
        "-3 Intox | Resets if skipped 1 round"
    };
    draw_vtext_centered(
        vp,
        &fonts.bold,
        shock_hint,
        22.0,
        488.0,
        258.0,
        13.5,
        if state.consecutive_ice_shocks >= 2 {
            CRIMSON_BRIGHT
        } else {
            MUTED_TEXT
        },
    );

    if state.player_intox >= CRITICAL_INTOXICATION_THRESHOLD {
        draw_vtext_centered(
            vp,
            &fonts.bold,
            "90%+ DANGER: AVOID SPIRITUM!",
            22.0,
            514.0,
            258.0,
            14.5,
            VIOLET_SPIRITUM,
        );
    }

    // -------------------------------------------------------------------------
    // Right Panel (`x: 994..1264, y: 96..530`): Claudius Advisor / Relic + Ledger
    // -------------------------------------------------------------------------
    draw_panel(vp, 994.0, 96.0, 270.0, 434.0, PANEL_DARK, BRASS_DIM);
    if state.opponent == OpponentKind::LadyVesper {
        let can_ask = matches!(
            state.phase,
            GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
        );
        let ask_btn = draw_claudius_companion(
            vp,
            fonts,
            mouse,
            994.0,
            96.0,
            270.0,
            &state.claudius_comment,
            state.claudius_scan_cooldown,
            can_ask,
            time,
        );
        if ask_btn.hovered {
            hovered = HoverTarget::Button("ask_claudius");
        }
        if ask_btn.clicked {
            action = TableAction::AskClaudius;
        }
    } else {
        draw_vtext(
            vp,
            &fonts.display,
            "PATRON WHISPER",
            1010.0,
            124.0,
            16.5,
            AMBER_CANDLE,
        );
        draw_vtext(
            vp,
            &fonts.bold,
            &format!("- {}", state.patron_tip.patron_name),
            1010.0,
            148.0,
            14.5,
            BRASS,
        );
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            state.patron_tip.quote,
            1010.0,
            172.0,
            238.0,
            15.0,
            19.0,
            CREAM_TEXT,
        );
    }

    draw_line(
        vp.sx(1010.0),
        vp.sy(272.0),
        vp.sx(1248.0),
        vp.sy(272.0),
        vp.s(1.2),
        BRASS_DIM,
    );
    draw_vtext(
        vp,
        &fonts.display,
        "TAVERN LEDGER",
        1010.0,
        298.0,
        16.0,
        BRASS,
    );

    let mut ly = 322.0;
    let start_idx = state.log.len().saturating_sub(6);
    for entry in &state.log[start_idx..] {
        let accent = if entry.starts_with("You drank") {
            EMERALD
        } else if entry.starts_with("Lady Vesper")
            || entry.starts_with("Warden")
            || entry.starts_with("Claudius")
        {
            if entry.starts_with("Claudius Scan") {
                CLAUDIUS_TERRA
            } else {
                VIOLET_SPIRITUM
            }
        } else if entry.starts_with("Rule Breakdown")
            || entry.starts_with("Ending")
            || entry.starts_with("Chaos")
        {
            CRIMSON_BRIGHT
        } else {
            BRASS
        };
        draw_rectangle(vp.sx(1010.0), vp.sy(ly - 12.0), vp.s(3.0), vp.s(16.0), accent);
        ly = draw_wrapped_vtext(
            vp,
            &fonts.regular,
            entry,
            1020.0,
            ly,
            228.0,
            14.0,
            17.5,
            MUTED_TEXT,
        );
        ly += 5.0;
        if ly > 516.0 {
            break;
        }
    }

    // -------------------------------------------------------------------------
    // Center Tray Preview Chips (`x: 300..980, y: 264..310`)
    // -------------------------------------------------------------------------
    draw_panel(vp, 300.0, 264.0, 680.0, 44.0, PANEL_DARK, BRASS_DIM);
    let chip_count = state.tray_preview.len().max(1);
    let chip_w = ((656.0 - (chip_count as f32 - 1.0) * 8.0) / chip_count as f32).min(150.0);
    let total_chips_w = chip_count as f32 * chip_w + (chip_count as f32 - 1.0) * 8.0;
    let chip_start_x = 640.0 - total_chips_w * 0.5;
    for (i, slot) in state.tray_preview.iter().enumerate() {
        let cx = chip_start_x + i as f32 * (chip_w + 8.0);
        let (label, col) = match slot {
            Some(d) => (d.short_label(), drink_color(*d)),
            None => ("??? (Blind)", MUTED_TEXT),
        };
        draw_pill(
            vp,
            &fonts.bold,
            cx,
            272.0,
            chip_w,
            28.0,
            label,
            PANEL_INNER,
            col,
            CREAM_TEXT,
            12.5,
        );
    }

    // Center Interactive Glasses or Round Interlude
    match state.phase {
        GamePhase::SelectingGlassForCard(card) => {
            draw_panel(vp, 330.0, 506.0, 620.0, 28.0, PANEL_INNER, FROST_CYAN);
            draw_vtext_centered(
                vp,
                &fonts.bold,
                &format!(
                    "TARGETING {}: CLICK A GLASS (RIGHT-CLICK / ESC TO CANCEL)",
                    card.name().to_uppercase()
                ),
                330.0,
                525.0,
                620.0,
                14.5,
                FROST_CYAN,
            );
            if is_mouse_button_pressed(MouseButton::Right) {
                action = TableAction::CancelTargeting;
            }
        }
        GamePhase::RoundInterlude => {
            let next_btn = draw_button(
                vp,
                &fonts.display,
                mouse,
                475.0,
                394.0,
                330.0,
                66.0,
                "DEAL NEXT ROUND [SPACE]",
                true,
                BRASS,
                19.5,
            );
            if next_btn.hovered {
                hovered = HoverTarget::Button("next_round");
            }
            if next_btn.clicked {
                action = TableAction::NextRound;
            }
        }
        GamePhase::PlayerTurn => {
            draw_vtext_centered(
                vp,
                &fonts.bold,
                "CLICK A MYSTERY GLASS TO DRINK (OR KEYS Q / W / E / R / T)",
                310.0,
                524.0,
                660.0,
                13.5,
                MUTED_TEXT,
            );
        }
        GamePhase::GameOver(_) => {}
    }

    if state.phase != GamePhase::RoundInterlude {
        let total = state.glasses.len();
        for (idx, glass) in state.glasses.iter().enumerate() {
            let (gx, gy, gw, gh) = glass_rect(idx, total);
            let can_click = !glass.consumed
                && matches!(
                    state.phase,
                    GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
                );
            let glass_hovered = can_click && point_in_rect(mouse, gx, gy, gw, gh);
            if glass_hovered {
                hovered = HoverTarget::Glass(idx);
            }
            let anim = glass_anims.get(idx);
            let deal_y = anim.map_or(0.0, |a| a.deal_y_offset());
            let lift = anim.map_or(if glass_hovered { -9.0 } else { 0.0 }, |a| a.lift);
            let shuf_x = anim.map_or(0.0, |a| a.shuffle_x_offset());
            let tilt_y = anim.map_or(0.0, |a| a.drink_tilt_offset());
            let is_trapped = state.forced_warden_glass == Some(idx);

            let draw_x = gx + shuf_x + chaos.sway_x * 0.22;
            let draw_y = gy + deal_y + lift + tilt_y + chaos.sway_y * 0.22;

            draw_shot_glass(
                vp,
                fonts,
                idx,
                glass,
                draw_x,
                draw_y,
                gw,
                gh,
                glass_hovered,
                is_trapped,
                time,
            );
            if let Some(a) = anim {
                if a.flash_alpha > 0.02 {
                    draw_rectangle(
                        vp.sx(draw_x + 4.0),
                        vp.sy(draw_y + 12.0),
                        vp.s(gw - 8.0),
                        vp.s(gh - 24.0),
                        Color::new(
                            a.flash_color.r,
                            a.flash_color.g,
                            a.flash_color.b,
                            a.flash_alpha * 0.42,
                        ),
                    );
                }
            }
            if glass_hovered && is_mouse_button_pressed(MouseButton::Left) {
                action = TableAction::PickGlass(idx);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Bottom Trick Card Fan (`y: 558..704`)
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
        let card_hovered = playable && point_in_rect(mouse, cx, cy, cw, ch);
        if card_hovered {
            hovered = HoverTarget::Card(slot);
        }
        let lift = if is_selected {
            -14.0
        } else if card_hovered {
            -10.0
        } else {
            0.0
        };

        let bg = if is_selected {
            Color::new(0.18, 0.28, 0.34, 0.98)
        } else if card_hovered {
            Color::new(0.24, 0.14, 0.18, 0.98)
        } else if playable {
            PANEL_DARK
        } else {
            Color::new(0.08, 0.06, 0.08, 0.76)
        };
        let border = if is_selected {
            FROST_CYAN
        } else if card_hovered {
            BRASS
        } else if playable {
            BRASS_DIM
        } else {
            Color::new(0.28, 0.24, 0.28, 0.6)
        };

        draw_panel(vp, cx, cy + lift, cw, ch, bg, border);

        // Colored category top stripe
        let cat_col = match card {
            TrickCard::GlassPeek => FROST_CYAN,
            TrickCard::SleightSwap | TrickCard::PassTheTray => AMBER_CANDLE,
            TrickCard::SpiritumInject => VIOLET_SPIRITUM,
            TrickCard::DilutePour | TrickCard::PalateCleanser => EMERALD,
        };
        draw_rectangle(
            vp.sx(cx + 2.0),
            vp.sy(cy + lift + 2.0),
            vp.s(cw - 4.0),
            vp.s(5.0),
            cat_col,
        );

        draw_pill(
            vp,
            &fonts.bold,
            cx + 10.0,
            cy + lift + 14.0,
            30.0,
            22.0,
            &format!("{}", slot + 1),
            PANEL_INNER,
            BRASS_DIM,
            CREAM_TEXT,
            13.0,
        );

        let cost_col = if state.active_rule == RuleBreakdown::TripleTab {
            CRIMSON_BRIGHT
        } else if state.coins >= cost {
            BRASS
        } else {
            MUTED_TEXT
        };
        let cost_label = if state.active_rule == RuleBreakdown::TripleTab {
            format!("{}c (3x!)", cost)
        } else {
            format!("{}c", cost)
        };
        draw_pill(
            vp,
            &fonts.bold,
            cx + cw - 72.0,
            cy + lift + 14.0,
            62.0,
            22.0,
            &cost_label,
            PANEL_INNER,
            cost_col,
            cost_col,
            13.0,
        );

        draw_vtext_centered(
            vp,
            &fonts.bold,
            card.name(),
            cx + 6.0,
            cy + lift + 60.0,
            cw - 12.0,
            17.5,
            if playable { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            card.description(),
            cx + 12.0,
            cy + lift + 86.0,
            cw - 24.0,
            14.5,
            18.5,
            if playable {
                MUTED_TEXT
            } else {
                Color::new(0.46, 0.43, 0.46, 0.85)
            },
        );

        if card == TrickCard::PalateCleanser && state.palate_cleanser_cooldown > 0 {
            draw_pill(
                vp,
                &fonts.bold,
                cx + 48.0,
                cy + lift + ch - 26.0,
                cw - 96.0,
                20.0,
                &format!("CD: {}r", state.palate_cleanser_cooldown),
                PANEL_INNER,
                CRIMSON_BRIGHT,
                CRIMSON_BRIGHT,
                12.5,
            );
        }

        if card_hovered && is_mouse_button_pressed(MouseButton::Left) {
            action = TableAction::SelectCard(card);
        }
    }

    // Shockwave rings & Card beams
    for ring in rings {
        ring.draw(vp);
    }
    for beam in beams {
        beam.draw(vp);
    }

    // Floating popups
    for pop in popups {
        let alpha = (pop.life / pop.max_life).clamp(0.0, 1.0);
        let col = Color::new(pop.color.r, pop.color.g, pop.color.b, alpha);
        draw_vtext_centered(
            vp,
            &fonts.bold,
            &pop.text,
            pop.x - 100.0,
            pop.y,
            200.0,
            21.0,
            col,
        );
    }

    if let Some(slam) = banner_slam {
        slam.draw(vp, fonts);
    }

    draw_frost_overlay(vp, frost_flash);

    // Intoxication Haze / Danger Vignette overlay
    if chaos.vignette_alpha > 0.02 || chaos.danger_pulse > 0.01 {
        let edge_a = (chaos.vignette_alpha * 0.42 + chaos.danger_pulse).clamp(0.0, 0.65);
        let haze = Color::new(0.48, 0.05, 0.14, edge_a);
        draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(14.0), haze);
        draw_rectangle(vp.sx(0.0), vp.sy(706.0), vp.s(1280.0), vp.s(14.0), haze);
        draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(14.0), vp.s(720.0), haze);
        draw_rectangle(vp.sx(1266.0), vp.sy(0.0), vp.s(14.0), vp.s(720.0), haze);
    }

    TableOutput { action, hovered }
}

#[allow(clippy::too_many_arguments)]
fn draw_intox_gauge(
    vp: Viewport,
    fonts: &UiFonts,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    actual: i32,
    displayed: f32,
    danger_pulse: f32,
) {
    let pct = ((actual as f32 / MAX_INTOXICATION as f32) * 100.0).round() as i32;
    draw_vtext(vp, &fonts.bold, label, x, y + 16.0, 14.5, CREAM_TEXT);
    draw_vtext(
        vp,
        &fonts.bold,
        &format!("{}/{} ({}%)", actual, MAX_INTOXICATION, pct),
        x + w - 92.0,
        y + 16.0,
        14.5,
        if actual >= 10 { CRIMSON_BRIGHT } else { BRASS },
    );

    draw_panel(vp, x, y + 24.0, w, 28.0, PANEL_INNER, BRASS_DIM);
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
            vp.s(22.0),
            bar_col,
        );
    }

    for tick in 1..MAX_INTOXICATION {
        let tx = x + 3.0 + ((w - 6.0) * tick as f32 / MAX_INTOXICATION as f32);
        let tick_col = if tick == CRITICAL_INTOXICATION_THRESHOLD {
            VIOLET_SPIRITUM
        } else {
            Color::new(0.05, 0.03, 0.05, 0.72)
        };
        draw_line(
            vp.sx(tx),
            vp.sy(y + 24.0),
            vp.sx(tx),
            vp.sy(y + 52.0),
            vp.s(if tick == CRITICAL_INTOXICATION_THRESHOLD { 2.0 } else { 1.0 }),
            tick_col,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_shot_glass(
    vp: Viewport,
    fonts: &UiFonts,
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

    // Heavy glass base & coaster
    draw_rectangle(
        vp.sx(x + 12.0),
        vp.sy(y + h - 18.0),
        vp.s(w - 24.0),
        vp.s(12.0),
        Color::new(0.24, 0.20, 0.26, 0.75),
    );
    draw_rectangle_lines(
        vp.sx(x + 12.0),
        vp.sy(y + h - 18.0),
        vp.s(w - 24.0),
        vp.s(12.0),
        vp.s(1.5),
        border,
    );

    // Tapered shot glass silhouette
    let top_l = x + 6.0;
    let top_r = x + w - 6.0;
    let bot_l = x + 14.0;
    let bot_r = x + w - 14.0;
    let top_y = y + 18.0;
    let bot_y = y + h - 18.0;

    let glass_fill = if glass.consumed {
        Color::new(0.11, 0.08, 0.11, 0.35)
    } else if hovered {
        Color::new(0.24, 0.19, 0.25, 0.88)
    } else {
        Color::new(0.15, 0.11, 0.17, 0.84)
    };
    draw_triangle(
        vec2(vp.sx(top_l), vp.sy(top_y)),
        vec2(vp.sx(top_r), vp.sy(top_y)),
        vec2(vp.sx(bot_r), vp.sy(bot_y)),
        glass_fill,
    );
    draw_triangle(
        vec2(vp.sx(top_l), vp.sy(top_y)),
        vec2(vp.sx(bot_r), vp.sy(bot_y)),
        vec2(vp.sx(bot_l), vp.sy(bot_y)),
        glass_fill,
    );

    if !glass.consumed {
        let wave = (time * 3.4 + idx as f32).sin() * 2.5;
        let liq_top_y = y + 48.0 + wave;
        let liq_col = if glass.revealed_to_player {
            drink_color(glass.drink)
        } else {
            let pulse = (time * 2.8 + idx as f32).sin() * 0.05;
            Color::new(0.42 + pulse, 0.26, 0.44, 0.88)
        };
        draw_triangle(
            vec2(vp.sx(top_l + 4.0), vp.sy(liq_top_y)),
            vec2(vp.sx(top_r - 4.0), vp.sy(liq_top_y)),
            vec2(vp.sx(bot_r - 3.0), vp.sy(bot_y - 3.0)),
            liq_col,
        );
        draw_triangle(
            vec2(vp.sx(top_l + 4.0), vp.sy(liq_top_y)),
            vec2(vp.sx(bot_r - 3.0), vp.sy(bot_y - 3.0)),
            vec2(vp.sx(bot_l + 3.0), vp.sy(bot_y - 3.0)),
            liq_col,
        );

        // Rising shimmer bubbles for high-volatility pours
        if glass.revealed_to_player
            && matches!(
                glass.drink,
                DrinkKind::BrimstoneAbsinthe | DrinkKind::Spiritum
            )
        {
            for b in 0..3 {
                let phase = (time * 1.4 + b as f32 * 0.33 + idx as f32 * 0.2) % 1.0;
                let bx = x + 32.0 + b as f32 * 13.0;
                let by = (bot_y - 8.0) - phase * (bot_y - liq_top_y - 12.0);
                draw_circle(
                    vp.sx(bx),
                    vp.sy(by),
                    vp.s(2.4),
                    Color::new(1.0, 0.96, 1.0, 0.65 * (1.0 - phase)),
                );
            }
        }

        if glass.revealed_to_player {
            let tag = match glass.drink {
                DrinkKind::GhostWater => "WATER +0",
                DrinkKind::MirageTonic => "TONIC -1",
                DrinkKind::AmberBitter => "BITTER +1",
                DrinkKind::CinderRye => "RYE +2",
                DrinkKind::BrimstoneAbsinthe => "ABSIN +3",
                DrinkKind::Spiritum => "SPIRIT +5",
            };
            draw_pill(
                vp,
                &fonts.bold,
                x + 6.0,
                y + 68.0,
                w - 12.0,
                24.0,
                tag,
                PANEL_DARK,
                liq_col,
                CREAM_TEXT,
                12.5,
            );
        } else {
            draw_vtext_centered(
                vp,
                &fonts.display,
                "?",
                x,
                y + 92.0,
                w,
                34.0,
                CREAM_TEXT,
            );
        }

        if is_trapped {
            draw_pill(
                vp,
                &fonts.bold,
                x + 8.0,
                y - 4.0,
                w - 16.0,
                20.0,
                "TRAPPED",
                PANEL_DARK,
                FROST_CYAN,
                FROST_CYAN,
                12.0,
            );
        } else if glass.diluted {
            draw_pill(
                vp,
                &fonts.bold,
                x + 8.0,
                y - 4.0,
                w - 16.0,
                20.0,
                "DILUTED",
                PANEL_DARK,
                EMERALD,
                EMERALD,
                12.0,
            );
        }
    } else {
        draw_vtext_centered(vp, &fonts.bold, "EMPTY", x, y + 82.0, w, 15.0, MUTED_TEXT);
    }

    // Glass outline & rim highlight
    draw_line(
        vp.sx(top_l),
        vp.sy(top_y),
        vp.sx(top_r),
        vp.sy(top_y),
        vp.s(2.4),
        border,
    );
    draw_line(
        vp.sx(top_l),
        vp.sy(top_y),
        vp.sx(bot_l),
        vp.sy(bot_y),
        vp.s(2.0),
        border,
    );
    draw_line(
        vp.sx(top_r),
        vp.sy(top_y),
        vp.sx(bot_r),
        vp.sy(bot_y),
        vp.s(2.0),
        border,
    );

    draw_pill(
        vp,
        &fonts.bold,
        x + 26.0,
        y + h + 2.0,
        40.0,
        20.0,
        &format!("#{}", idx + 1),
        PANEL_DARK,
        if glass.consumed { BRASS_DIM } else { border },
        if glass.consumed { MUTED_TEXT } else { BRASS },
        13.0,
    );
}
