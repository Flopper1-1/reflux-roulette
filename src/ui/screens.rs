use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::ledger::EndingsLedger;
use crate::game::types::EndingKind;
use crate::ui::theme::{
    draw_button, draw_panel, draw_vtext, draw_vtext_centered, draw_wrapped_vtext, Viewport,
    AMBER_CANDLE, BG_VOID, BG_WALL, BRASS, BRASS_DIM, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD,
    FROST_CYAN, MUTED_TEXT, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
};

/// Actions emitted by the non-table screens and overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenAction {
    None,
    StartGame,
    OpenHowToPlay,
    OpenLedger,
    BackToTitle,
    ResumeGame,
    Quit,
}

/// Draws the atmospheric title screen of Reflux Roulette.
pub fn draw_title_screen(
    vp: Viewport,
    mouse: Vec2,
    ledger: &EndingsLedger,
    time: f32,
) -> ScreenAction {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    // Subtle candle glow behind title emblem
    let pulse = (time * 2.2).sin() * 14.0;
    draw_circle(
        vp.sx(640.0),
        vp.sy(210.0),
        vp.s(220.0 + pulse),
        Color::new(0.85, 0.45, 0.14, 0.10),
    );
    draw_circle(
        vp.sx(640.0),
        vp.sy(210.0),
        vp.s(130.0 - pulse * 0.5),
        Color::new(0.68, 0.18, 0.25, 0.12),
    );

    draw_panel(vp, 210.0, 74.0, 860.0, 210.0, PANEL_DARK, BRASS);
    draw_vtext_centered(
        vp,
        "THE PANDEMONIUM TAVERN PRESENTS",
        210.0,
        122.0,
        860.0,
        18.0,
        AMBER_CANDLE,
    );
    draw_vtext_centered(vp, "REFLUX ROULETTE", 210.0, 194.0, 860.0, 64.0, CREAM_TEXT);
    draw_vtext_centered(
        vp,
        "A High-Stakes Duel of Wits, Mystery Pours & Breaking Rules",
        210.0,
        244.0,
        860.0,
        20.0,
        BRASS,
    );

    let mut action = ScreenAction::None;

    if draw_button(
        vp,
        mouse,
        465.0,
        336.0,
        350.0,
        58.0,
        "SIT AT THE BAR (PLAY)",
        true,
        BRASS,
    ) {
        action = ScreenAction::StartGame;
    }
    if draw_button(
        vp,
        mouse,
        465.0,
        412.0,
        350.0,
        54.0,
        "HOW TO PLAY",
        true,
        AMBER_CANDLE,
    ) {
        action = ScreenAction::OpenHowToPlay;
    }
    if draw_button(
        vp,
        mouse,
        465.0,
        484.0,
        350.0,
        54.0,
        &format!("ENDINGS LEDGER ({}/7)", ledger.unlocked_count()),
        true,
        VIOLET_SPIRITUM,
    ) {
        action = ScreenAction::OpenLedger;
    }
    if draw_button(
        vp,
        mouse,
        465.0,
        556.0,
        350.0,
        50.0,
        "LEAVE TAVERN (QUIT)",
        true,
        CRIMSON_BRIGHT,
    ) {
        action = ScreenAction::Quit;
    }

    draw_vtext_centered(
        vp,
        &format!(
            "Matches Played: {}   |   Victories: {}   |   Pure Rust + Macroquad",
            ledger.games_played, ledger.wins
        ),
        0.0,
        668.0,
        1280.0,
        16.0,
        MUTED_TEXT,
    );

    action
}

/// Draws the concise 2-column How-to-Play overlay.
pub fn draw_how_to_play(vp: Viewport, mouse: Vec2, from_match: bool) -> ScreenAction {
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(0.0),
        vp.s(1280.0),
        vp.s(720.0),
        Color::new(0.02, 0.01, 0.03, 0.86),
    );
    draw_panel(vp, 110.0, 52.0, 1060.0, 616.0, PANEL_DARK, BRASS);
    draw_vtext_centered(
        vp,
        "HOW TO SURVIVE THE PANDEMONIUM TAVERN",
        110.0,
        96.0,
        1060.0,
        28.0,
        BRASS,
    );

    // Left Column: Core Loop & Rule Breakdowns
    draw_panel(vp, 140.0, 122.0, 485.0, 464.0, PANEL_INNER, BRASS_DIM);
    let mut y = 152.0;
    draw_vtext(vp, "1. SHOT-GLASS ROULETTE", 160.0, y, 19.0, AMBER_CANDLE);
    y += 24.0;
    y = draw_wrapped_vtext(
        vp,
        "Each round, the bar deals mystery glasses. The Tray Banner reveals what pours exist, \
         but not which glass holds which. Pick one glass—Lady Vesper drinks from the rest. \
         First drinker to reach 12/12 Intoxication forfeits.",
        160.0,
        y,
        445.0,
        15.5,
        20.0,
        CREAM_TEXT,
    );
    y += 14.0;
    draw_vtext(vp, "2. DYNAMIC RULE BREAKDOWNS", 160.0, y, 19.0, CRIMSON_BRIGHT);
    y += 24.0;
    y = draw_wrapped_vtext(
        vp,
        "As intoxication climbs, house rules fracture. Watch for TRIPLE TAB (3x Skull Coin gains \
         AND 3x card costs), INVERTED POUR (Water/Bitter act as +3; Absinthe/Spiritum act as +1), \
         DOUBLE SHOT, BLIND TRAY, HEAVY POUR, and TAXED TRICKS.",
        160.0,
        y,
        445.0,
        15.5,
        20.0,
        CREAM_TEXT,
    );
    y += 14.0;
    draw_vtext(vp, "3. ICE-SHARD SHOCK [S]", 160.0, y, 19.0, FROST_CYAN);
    y += 24.0;
    draw_wrapped_vtext(
        vp,
        "Pressing underworld frost snaps you back by -3 Intoxication. Using it 3 rounds in a row \
         shatters Soul Stability (Ending 6: Void Blackout). Skip one round to recover Stability to 3.",
        160.0,
        y,
        445.0,
        15.5,
        20.0,
        CREAM_TEXT,
    );

    // Right Column: Trick Cards, Deceptions & Controls
    draw_panel(vp, 655.0, 122.0, 485.0, 464.0, PANEL_INNER, BRASS_DIM);
    let mut ry = 152.0;
    draw_vtext(vp, "4. TRICK CARDS (HOTKEYS 1 - 6)", 675.0, ry, 19.0, BRASS);
    ry += 24.0;
    ry = draw_wrapped_vtext(
        vp,
        "Surviving rounds awards +2 Skull Coins (+6 under Triple Tab), and Ghost Water gives +1c. \
         Spend coins before Triple Tab hits! Use Glass Peek [1], Sleight Swap [2] to trap Vesper, \
         Spiritum Inject [3] for +5 violet fire, Dilute Pour [4], Pass the Tray [5], and Palate Cleanser [6].",
        675.0,
        ry,
        445.0,
        15.5,
        20.0,
        CREAM_TEXT,
    );
    ry += 14.0;
    draw_vtext(vp, "5. WATCH THE CRITICAL 90% ZONE", 675.0, ry, 19.0, VIOLET_SPIRITUM);
    ry += 24.0;
    ry = draw_wrapped_vtext(
        vp,
        "Drinking 196-proof Spiritum while already at 11/12 Intoxication triggers Ending 7 \
         (Sovereign's Cocktail) instantly.",
        675.0,
        ry,
        445.0,
        15.5,
        20.0,
        CREAM_TEXT,
    );
    ry += 14.0;
    draw_vtext(vp, "CONTROLS", 675.0, ry, 19.0, EMERALD);
    ry += 24.0;
    draw_wrapped_vtext(
        vp,
        "Left-Click: Pick glass or play card  |  1-6: Select Trick Card  |  S: Ice-Shard Shock  |  \
         Space/Enter: Advance Round  |  Right-Click / Esc: Cancel targeting or return",
        675.0,
        ry,
        445.0,
        15.0,
        20.0,
        MUTED_TEXT,
    );

    let btn_label = if from_match { "BACK TO MATCH [ESC]" } else { "BACK TO TITLE [ESC]" };
    if draw_button(vp, mouse, 490.0, 604.0, 300.0, 48.0, btn_label, true, BRASS)
        || is_key_pressed(KeyCode::Escape)
    {
        return if from_match {
            ScreenAction::ResumeGame
        } else {
            ScreenAction::BackToTitle
        };
    }

    ScreenAction::None
}

/// Draws the Endings Ledger Gallery displaying all 7 endings and unlock status.
pub fn draw_endings_gallery(vp: Viewport, mouse: Vec2, ledger: &EndingsLedger) -> ScreenAction {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    draw_vtext_centered(
        vp,
        &format!("ENDINGS LEDGER  ({}/7 DISCOVERED)", ledger.unlocked_count()),
        0.0,
        50.0,
        1280.0,
        32.0,
        BRASS,
    );

    for (i, ending) in EndingKind::ALL.iter().copied().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = 56.0 + col as f32 * 594.0;
        let y = 78.0 + row as f32 * 136.0;
        let w = 574.0;
        let h = 122.0;
        let unlocked = ledger.unlocked.contains(&ending);

        let border = if !unlocked {
            BRASS_DIM
        } else if ending.is_victory() {
            EMERALD
        } else {
            CRIMSON_BRIGHT
        };

        draw_panel(vp, x, y, w, h, PANEL_DARK, border);
        draw_vtext(
            vp,
            ending.title(),
            x + 16.0,
            y + 28.0,
            19.0,
            if unlocked { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_vtext(
            vp,
            if unlocked { ending.subtitle() } else { "LOCKED" },
            x + w - 165.0,
            y + 28.0,
            15.0,
            if unlocked { border } else { MUTED_TEXT },
        );

        let body = if unlocked {
            ending.epilogue()
        } else {
            ending.hint()
        };
        draw_wrapped_vtext(
            vp,
            body,
            x + 16.0,
            y + 54.0,
            w - 32.0,
            14.0,
            17.5,
            if unlocked { MUTED_TEXT } else { AMBER_CANDLE },
        );
    }

    if draw_button(
        vp,
        mouse,
        490.0,
        638.0,
        300.0,
        52.0,
        "BACK TO TITLE [ESC]",
        true,
        BRASS,
    ) || is_key_pressed(KeyCode::Escape)
    {
        return ScreenAction::BackToTitle;
    }

    ScreenAction::None
}

/// Draws the dramatic Game Over / Ending Showcase overlay on top of the finished table.
pub fn draw_ending_overlay(
    vp: Viewport,
    mouse: Vec2,
    state: &GameState,
    ending: EndingKind,
    newly_unlocked: bool,
) -> ScreenAction {
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(0.0),
        vp.s(1280.0),
        vp.s(720.0),
        Color::new(0.02, 0.01, 0.03, 0.84),
    );

    let accent = if ending.is_victory() {
        EMERALD
    } else if ending == EndingKind::MutualCollapse {
        AMBER_CANDLE
    } else {
        CRIMSON_BRIGHT
    };

    draw_panel(vp, 210.0, 108.0, 860.0, 504.0, PANEL_DARK, accent);

    if newly_unlocked {
        draw_vtext_centered(
            vp,
            "★ NEW ENDING UNLOCKED ★",
            210.0,
            146.0,
            860.0,
            20.0,
            BRASS,
        );
    }

    draw_vtext_centered(vp, ending.title(), 210.0, 198.0, 860.0, 34.0, CREAM_TEXT);
    draw_vtext_centered(vp, ending.subtitle(), 210.0, 232.0, 860.0, 20.0, accent);

    draw_panel(vp, 254.0, 256.0, 772.0, 178.0, PANEL_INNER, BRASS_DIM);
    draw_wrapped_vtext(
        vp,
        ending.epilogue(),
        278.0,
        290.0,
        724.0,
        18.0,
        25.0,
        CREAM_TEXT,
    );

    draw_vtext_centered(
        vp,
        &format!(
            "Rounds: {}   |   Your Intox: {}/12   |   Lady Vesper: {}/12   |   Ice Shocks: {}   |   Coins Left: {}",
            state.round, state.player_intox, state.warden_intox, state.total_ice_shocks, state.coins
        ),
        210.0,
        472.0,
        860.0,
        17.0,
        MUTED_TEXT,
    );

    let mut action = ScreenAction::None;
    if draw_button(vp, mouse, 260.0, 518.0, 240.0, 54.0, "REMATCH", true, BRASS) {
        action = ScreenAction::StartGame;
    }
    if draw_button(
        vp,
        mouse,
        520.0,
        518.0,
        240.0,
        54.0,
        "ENDINGS LEDGER",
        true,
        VIOLET_SPIRITUM,
    ) {
        action = ScreenAction::OpenLedger;
    }
    if draw_button(
        vp,
        mouse,
        780.0,
        518.0,
        240.0,
        54.0,
        "MAIN MENU",
        true,
        CRIMSON_BRIGHT,
    ) {
        action = ScreenAction::BackToTitle;
    }
    action
}
