use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::ledger::EndingsLedger;
use crate::game::types::{DrinkKind, EndingKind};
use crate::ui::table::HoverTarget;
use crate::ui::theme::{
    draw_button, draw_panel, draw_pill, draw_vtext, draw_vtext_centered, draw_wrapped_vtext,
    drink_color, UiFonts, Viewport, AMBER_CANDLE, BG_VOID, BG_WALL, BRASS, BRASS_DIM, CREAM_TEXT,
    CRIMSON_BRIGHT, EMERALD, FROST_CYAN, MUTED_TEXT, PANEL_DARK, PANEL_INNER, VIOLET_SPIRITUM,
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
    ToggleBgm,
    ToggleSfx,
    Quit,
}

/// Output of rendering a screen or modal overlay.
pub struct ScreenOutput {
    pub action: ScreenAction,
    pub hovered: HoverTarget,
}

/// Draws the atmospheric title screen of Reflux Roulette.
#[allow(clippy::too_many_arguments)]
pub fn draw_title_screen(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    ledger: &EndingsLedger,
    bgm_on: bool,
    sfx_on: bool,
    has_fish_voices: bool,
    time: f32,
) -> ScreenOutput {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    let pulse = (time * 2.2).sin() * 14.0;
    draw_circle(
        vp.sx(640.0),
        vp.sy(205.0),
        vp.s(230.0 + pulse),
        Color::new(0.85, 0.45, 0.14, 0.11),
    );
    draw_circle(
        vp.sx(640.0),
        vp.sy(205.0),
        vp.s(138.0 - pulse * 0.5),
        Color::new(0.68, 0.18, 0.25, 0.13),
    );

    draw_panel(vp, 190.0, 68.0, 900.0, 214.0, PANEL_DARK, BRASS);
    draw_vtext_centered(
        vp,
        &fonts.bold,
        "THE PANDEMONIUM TAVERN PRESENTS",
        190.0,
        114.0,
        900.0,
        18.0,
        AMBER_CANDLE,
    );
    draw_vtext_centered(
        vp,
        &fonts.display,
        "REFLUX ROULETTE",
        190.0,
        190.0,
        900.0,
        62.0,
        CREAM_TEXT,
    );
    draw_vtext_centered(
        vp,
        &fonts.regular,
        "A High-Stakes Duel of Wits, Mystery Pours & Breaking Rules",
        190.0,
        242.0,
        900.0,
        21.0,
        BRASS,
    );

    let mut action = ScreenAction::None;
    let mut hovered = HoverTarget::None;

    let play_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        455.0,
        320.0,
        370.0,
        58.0,
        "SIT AT THE BAR (PLAY)",
        true,
        BRASS,
        20.0,
    );
    if play_btn.hovered {
        hovered = HoverTarget::Button("title_play");
    }
    if play_btn.clicked {
        action = ScreenAction::StartGame;
    }

    let how_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        455.0,
        394.0,
        370.0,
        52.0,
        "HOW TO PLAY",
        true,
        AMBER_CANDLE,
        19.0,
    );
    if how_btn.hovered {
        hovered = HoverTarget::Button("title_how");
    }
    if how_btn.clicked {
        action = ScreenAction::OpenHowToPlay;
    }

    let ledger_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        455.0,
        462.0,
        370.0,
        52.0,
        &format!("ENDINGS LEDGER ({}/7)", ledger.unlocked_count()),
        true,
        VIOLET_SPIRITUM,
        19.0,
    );
    if ledger_btn.hovered {
        hovered = HoverTarget::Button("title_ledger");
    }
    if ledger_btn.clicked {
        action = ScreenAction::OpenLedger;
    }

    let bgm_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        455.0,
        530.0,
        180.0,
        44.0,
        if bgm_on { "MUSIC: ON [M]" } else { "MUSIC: OFF [M]" },
        true,
        if bgm_on { EMERALD } else { MUTED_TEXT },
        15.0,
    );
    if bgm_btn.hovered {
        hovered = HoverTarget::Button("title_bgm");
    }
    if bgm_btn.clicked {
        action = ScreenAction::ToggleBgm;
    }

    let sfx_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        645.0,
        530.0,
        180.0,
        44.0,
        if sfx_on { "SFX/VOICE: ON [V]" } else { "SFX/VOICE: OFF [V]" },
        true,
        if sfx_on { FROST_CYAN } else { MUTED_TEXT },
        15.0,
    );
    if sfx_btn.hovered {
        hovered = HoverTarget::Button("title_sfx");
    }
    if sfx_btn.clicked {
        action = ScreenAction::ToggleSfx;
    }

    let quit_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        455.0,
        588.0,
        370.0,
        48.0,
        "LEAVE TAVERN (QUIT)",
        true,
        CRIMSON_BRIGHT,
        18.0,
    );
    if quit_btn.hovered {
        hovered = HoverTarget::Button("title_quit");
    }
    if quit_btn.clicked {
        action = ScreenAction::Quit;
    }

    let voice_mode = if has_fish_voices {
        "Audio: MIDI Waltz + Fish Audio Voiced Dialogue"
    } else {
        "Audio: MIDI Waltz + Dual-Formant Voice Synth"
    };
    draw_vtext_centered(
        vp,
        &fonts.regular,
        &format!(
            "Matches Played: {}   |   Victories: {}   |   {}",
            ledger.games_played, ledger.wins, voice_mode
        ),
        0.0,
        676.0,
        1280.0,
        16.0,
        MUTED_TEXT,
    );

    ScreenOutput { action, hovered }
}

/// Draws the readable 2-column How-to-Play overlay with a Drink Color Legend.
pub fn draw_how_to_play(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    from_match: bool,
) -> ScreenOutput {
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(0.0),
        vp.s(1280.0),
        vp.s(720.0),
        Color::new(0.02, 0.01, 0.03, 0.88),
    );
    draw_panel(vp, 96.0, 42.0, 1088.0, 636.0, PANEL_DARK, BRASS);
    draw_vtext_centered(
        vp,
        &fonts.display,
        "HOW TO SURVIVE THE PANDEMONIUM TAVERN",
        96.0,
        88.0,
        1088.0,
        27.0,
        BRASS,
    );

    // Left Column
    draw_panel(vp, 126.0, 114.0, 498.0, 480.0, PANEL_INNER, BRASS_DIM);
    let mut y = 144.0;
    draw_vtext(vp, &fonts.bold, "1. SHOT-GLASS ROULETTE", 146.0, y, 18.0, AMBER_CANDLE);
    y += 24.0;
    y = draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Each round deals mystery glasses. The Tray Chips show what pours exist, not where they \
         sit. Pick a glass—Lady Vesper drinks from the rest. First to 12/12 Intoxication forfeits.",
        146.0,
        y,
        458.0,
        15.5,
        20.5,
        CREAM_TEXT,
    );
    y += 14.0;
    draw_vtext(vp, &fonts.bold, "2. DYNAMIC RULE BREAKDOWNS", 146.0, y, 18.0, CRIMSON_BRIGHT);
    y += 24.0;
    y = draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "As Intoxication climbs, house rules warp: TRIPLE TAB (3x Skull Coin gains AND 3x card \
         costs), INVERTED POUR (Water/Bitter act as +3; Absinthe/Spiritum act as +1), DOUBLE SHOT, \
         BLIND TRAY, HEAVY POUR, and TAXED TRICKS.",
        146.0,
        y,
        458.0,
        15.5,
        20.5,
        CREAM_TEXT,
    );
    y += 14.0;
    draw_vtext(vp, &fonts.bold, "3. ICE-SHARD SHOCK [S]", 146.0, y, 18.0, FROST_CYAN);
    y += 24.0;
    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Purges -3 Intoxication at zero coin cost. Using it 3 consecutive rounds/turns shatters \
         Soul Stability (Ending 6: Void Blackout). Skip one full round to restore Stability to 3/3.",
        146.0,
        y,
        458.0,
        15.5,
        20.5,
        CREAM_TEXT,
    );

    // Right Column
    draw_panel(vp, 656.0, 114.0, 498.0, 480.0, PANEL_INNER, BRASS_DIM);
    let mut ry = 144.0;
    draw_vtext(vp, &fonts.bold, "4. TRICK CARDS & ECONOMY [1 - 6]", 676.0, ry, 18.0, BRASS);
    ry += 24.0;
    ry = draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Surviving rounds grants +2 Skull Coins (+6 under Triple Tab). Spend coins BEFORE Triple \
         Tab hits! Trap Vesper with Sleight Swap [2] or spike a glass with Spiritum Inject [3].",
        676.0,
        ry,
        458.0,
        15.5,
        20.5,
        CREAM_TEXT,
    );
    ry += 12.0;
    draw_vtext(vp, &fonts.bold, "5. DRINK COLOR & PROOF LEGEND", 676.0, ry, 18.0, VIOLET_SPIRITUM);
    ry += 10.0;
    let legend = [
        DrinkKind::MirageTonic,
        DrinkKind::GhostWater,
        DrinkKind::AmberBitter,
        DrinkKind::CinderRye,
        DrinkKind::BrimstoneAbsinthe,
        DrinkKind::Spiritum,
    ];
    for (i, d) in legend.into_iter().enumerate() {
        let lx = 676.0 + (i % 2) as f32 * 230.0;
        let ly = ry + (i / 2) as f32 * 34.0;
        draw_pill(
            vp,
            &fonts.bold,
            lx,
            ly,
            218.0,
            26.0,
            d.short_label(),
            PANEL_DARK,
            drink_color(d),
            CREAM_TEXT,
            13.5,
        );
    }
    ry += 116.0;
    draw_vtext(vp, &fonts.bold, "CONTROLS & AUDIO", 676.0, ry, 18.0, EMERALD);
    ry += 24.0;
    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Left-Click or Q/W/E/R/T: Pick glass  |  1-6: Play Trick Card  |  S: Ice-Shard Shock  |  \
         M / V: Toggle Music / SFX  |  Space/Enter: Next Round  |  Right-Click / Esc: Cancel / Back",
        676.0,
        ry,
        458.0,
        15.0,
        20.5,
        MUTED_TEXT,
    );

    let btn_label = if from_match {
        "BACK TO MATCH [ESC]"
    } else {
        "BACK TO TITLE [ESC]"
    };
    let back_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        480.0,
        610.0,
        320.0,
        50.0,
        btn_label,
        true,
        BRASS,
        18.0,
    );
    let action = if back_btn.clicked || is_key_pressed(KeyCode::Escape) {
        if from_match {
            ScreenAction::ResumeGame
        } else {
            ScreenAction::BackToTitle
        }
    } else {
        ScreenAction::None
    };

    ScreenOutput {
        action,
        hovered: if back_btn.hovered {
            HoverTarget::Button("how_back")
        } else {
            HoverTarget::None
        },
    }
}

/// Draws the Endings Ledger Gallery displaying all 7 endings and unlock status.
pub fn draw_endings_gallery(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    ledger: &EndingsLedger,
) -> ScreenOutput {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    draw_vtext_centered(
        vp,
        &fonts.display,
        &format!("ENDINGS LEDGER  ({}/7 DISCOVERED)", ledger.unlocked_count()),
        0.0,
        48.0,
        1280.0,
        30.0,
        BRASS,
    );

    for (i, ending) in EndingKind::ALL.iter().copied().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = 52.0 + col as f32 * 598.0;
        let y = 76.0 + row as f32 * 136.0;
        let w = 578.0;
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
            &fonts.bold,
            ending.title(),
            x + 16.0,
            y + 28.0,
            18.0,
            if unlocked { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_pill(
            vp,
            &fonts.bold,
            x + w - 178.0,
            y + 10.0,
            164.0,
            24.0,
            if unlocked { ending.subtitle() } else { "LOCKED" },
            PANEL_INNER,
            border,
            if unlocked { border } else { MUTED_TEXT },
            12.5,
        );

        let body = if unlocked {
            ending.epilogue()
        } else {
            ending.hint()
        };
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            body,
            x + 16.0,
            y + 54.0,
            w - 32.0,
            14.5,
            18.5,
            if unlocked { MUTED_TEXT } else { AMBER_CANDLE },
        );
    }

    let back_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        490.0,
        638.0,
        300.0,
        52.0,
        "BACK TO TITLE [ESC]",
        true,
        BRASS,
        18.0,
    );
    let action = if back_btn.clicked || is_key_pressed(KeyCode::Escape) {
        ScreenAction::BackToTitle
    } else {
        ScreenAction::None
    };

    ScreenOutput {
        action,
        hovered: if back_btn.hovered {
            HoverTarget::Button("ledger_back")
        } else {
            HoverTarget::None
        },
    }
}

/// Draws the dramatic Game Over / Ending Showcase overlay on top of the finished table.
pub fn draw_ending_overlay(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    state: &GameState,
    ending: EndingKind,
    newly_unlocked: bool,
) -> ScreenOutput {
    draw_rectangle(
        vp.sx(0.0),
        vp.sy(0.0),
        vp.s(1280.0),
        vp.s(720.0),
        Color::new(0.02, 0.01, 0.03, 0.86),
    );

    let accent = if ending.is_victory() {
        EMERALD
    } else if ending == EndingKind::MutualCollapse {
        AMBER_CANDLE
    } else {
        CRIMSON_BRIGHT
    };

    draw_panel(vp, 200.0, 102.0, 880.0, 516.0, PANEL_DARK, accent);

    if newly_unlocked {
        draw_vtext_centered(
            vp,
            &fonts.bold,
            "★ NEW ENDING UNLOCKED ★",
            200.0,
            140.0,
            880.0,
            19.0,
            BRASS,
        );
    }

    draw_vtext_centered(
        vp,
        &fonts.display,
        ending.title(),
        200.0,
        192.0,
        880.0,
        32.0,
        CREAM_TEXT,
    );
    draw_vtext_centered(
        vp,
        &fonts.bold,
        ending.subtitle(),
        200.0,
        228.0,
        880.0,
        19.0,
        accent,
    );

    draw_panel(vp, 244.0, 252.0, 792.0, 186.0, PANEL_INNER, BRASS_DIM);
    draw_wrapped_vtext(
        vp,
        &fonts.regular,
        ending.epilogue(),
        268.0,
        288.0,
        744.0,
        18.0,
        25.5,
        CREAM_TEXT,
    );

    draw_vtext_centered(
        vp,
        &fonts.bold,
        &format!(
            "Rounds: {}   |   Your Intox: {}/12   |   Lady Vesper: {}/12   |   Ice Shocks: {}   |   Coins Left: {}",
            state.round, state.player_intox, state.warden_intox, state.total_ice_shocks, state.coins
        ),
        200.0,
        476.0,
        880.0,
        16.5,
        MUTED_TEXT,
    );

    let mut action = ScreenAction::None;
    let mut hovered = HoverTarget::None;

    let rematch_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        250.0,
        524.0,
        245.0,
        54.0,
        "REMATCH",
        true,
        BRASS,
        19.0,
    );
    if rematch_btn.hovered {
        hovered = HoverTarget::Button("end_rematch");
    }
    if rematch_btn.clicked {
        action = ScreenAction::StartGame;
    }

    let ledger_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        517.0,
        524.0,
        245.0,
        54.0,
        "ENDINGS LEDGER",
        true,
        VIOLET_SPIRITUM,
        18.0,
    );
    if ledger_btn.hovered {
        hovered = HoverTarget::Button("end_ledger");
    }
    if ledger_btn.clicked {
        action = ScreenAction::OpenLedger;
    }

    let menu_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        784.0,
        524.0,
        245.0,
        54.0,
        "MAIN MENU",
        true,
        CRIMSON_BRIGHT,
        18.0,
    );
    if menu_btn.hovered {
        hovered = HoverTarget::Button("end_menu");
    }
    if menu_btn.clicked {
        action = ScreenAction::BackToTitle;
    }

    ScreenOutput { action, hovered }
}
