use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::ledger::EndingsLedger;
use crate::game::types::{Difficulty, DrinkKind, EndingKind, GameMode, RelicKind};
use crate::ui::claudius::{draw_claudius_starburst, CLAUDIUS_TERRA};
use crate::ui::table::HoverTarget;
use crate::ui::theme::{
    draw_button, draw_panel, draw_pill, draw_vtext, draw_vtext_centered, draw_wrapped_vtext,
    drink_color, point_in_rect, UiFonts, Viewport, AMBER_CANDLE, BG_VOID, BG_WALL, BRASS,
    BRASS_DIM, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD, FROST_CYAN, MUTED_TEXT, PANEL_DARK,
    PANEL_INNER, VIOLET_SPIRITUM,
};

/// Persistent selections in the pre-match Tavern Table Setup screen.
#[derive(Debug, Clone)]
pub struct RunSetupState {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub daily_seed: bool,
    pub relic_choices: [RelicKind; 3],
    pub selected_relic: Option<RelicKind>,
}

impl Default for RunSetupState {
    fn default() -> Self {
        Self {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            daily_seed: false,
            relic_choices: [
                RelicKind::BrassCoaster,
                RelicKind::SommelierMonocle,
                RelicKind::ClaudiusChip,
            ],
            selected_relic: Some(RelicKind::BrassCoaster),
        }
    }
}

/// Actions emitted by the non-table screens and overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenAction {
    None,
    OpenSetup,
    LaunchRun,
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

/// Draws the animated title screen of Reflux Roulette.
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
        vp.s(235.0 + pulse),
        Color::new(0.85, 0.45, 0.14, 0.11),
    );
    draw_circle(
        vp.sx(640.0),
        vp.sy(205.0),
        vp.s(140.0 - pulse * 0.5),
        Color::new(0.68, 0.18, 0.25, 0.13),
    );

    // Animated floating shot-glass silhouettes & Claudius starburst cameo
    for (idx, (gx, col)) in [
        (110.0, VIOLET_SPIRITUM),
        (1170.0, AMBER_CANDLE),
    ]
    .into_iter()
    .enumerate()
    {
        let bob = (time * 1.8 + idx as f32 * 1.7).sin() * 12.0;
        let gy = 390.0 + bob;
        draw_panel(vp, gx - 34.0, gy - 46.0, 68.0, 92.0, PANEL_DARK, col);
        draw_rectangle(
            vp.sx(gx - 28.0),
            vp.sy(gy - 10.0),
            vp.s(56.0),
            vp.s(50.0),
            Color::new(col.r, col.g, col.b, 0.45),
        );
        draw_vtext_centered(vp, &fonts.display, "?", gx - 34.0, gy + 14.0, 68.0, 28.0, CREAM_TEXT);
    }

    draw_panel(vp, 190.0, 64.0, 900.0, 214.0, PANEL_DARK, BRASS);
    draw_claudius_starburst(
        vp,
        242.0,
        112.0,
        22.0,
        time * 0.75,
        Color::new(CLAUDIUS_TERRA.r, CLAUDIUS_TERRA.g, CLAUDIUS_TERRA.b, 0.65),
    );
    draw_claudius_starburst(
        vp,
        1038.0,
        112.0,
        22.0,
        -time * 0.75,
        Color::new(CLAUDIUS_TERRA.r, CLAUDIUS_TERRA.g, CLAUDIUS_TERRA.b, 0.65),
    );

    draw_vtext_centered(
        vp,
        &fonts.bold,
        "THE PANDEMONIUM TAVERN PRESENTS",
        190.0,
        110.0,
        900.0,
        18.0,
        AMBER_CANDLE,
    );
    draw_vtext_centered(
        vp,
        &fonts.display,
        "REFLUX ROULETTE",
        190.0,
        186.0,
        900.0,
        62.0,
        CREAM_TEXT,
    );
    draw_vtext_centered(
        vp,
        &fonts.regular,
        "Featuring Lady Vesper, Claudius AI, Roguelite Relics & Endless Mode",
        190.0,
        238.0,
        900.0,
        20.0,
        BRASS,
    );

    let mut action = ScreenAction::None;
    let mut hovered = HoverTarget::None;

    let play_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        455.0,
        316.0,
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
        action = ScreenAction::OpenSetup;
    }

    let how_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        455.0,
        390.0,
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
        458.0,
        370.0,
        52.0,
        &format!("ENDINGS LEDGER ({}/8)", ledger.unlocked_count()),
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
        526.0,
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
        526.0,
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
        584.0,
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
        "MIDI Waltz + Fish Audio Voices"
    } else {
        "MIDI Waltz + Voice Synth"
    };
    draw_vtext_centered(
        vp,
        &fonts.regular,
        &format!(
            "Matches: {}   |   Wins: {}   |   Best Streak: {}   |   Endless Best: Stg {}   |   {}",
            ledger.games_played,
            ledger.wins,
            ledger.best_win_streak,
            ledger.best_endless_stage.max(1),
            voice_mode
        ),
        0.0,
        676.0,
        1280.0,
        15.5,
        MUTED_TEXT,
    );

    ScreenOutput { action, hovered }
}

/// Draws the pre-match Tavern Table Setup screen (Mode, Difficulty, Seed, Relic Draft).
pub fn draw_run_setup_screen(
    vp: Viewport,
    fonts: &UiFonts,
    mouse: Vec2,
    setup: &mut RunSetupState,
    time: f32,
) -> ScreenOutput {
    clear_background(BG_VOID);
    draw_rectangle(vp.sx(0.0), vp.sy(0.0), vp.s(1280.0), vp.s(720.0), BG_WALL);

    draw_vtext_centered(
        vp,
        &fonts.display,
        "PREPARE YOUR WAGER",
        0.0,
        54.0,
        1280.0,
        34.0,
        BRASS,
    );
    draw_vtext_centered(
        vp,
        &fonts.regular,
        "Choose a game mode, difficulty tier, and draft 1 Tavern Relic before the tray is dealt.",
        0.0,
        84.0,
        1280.0,
        17.0,
        MUTED_TEXT,
    );

    let mut action = ScreenAction::None;
    let mut hovered = HoverTarget::None;

    // 1. Game Mode Selection (`y: 108..236`)
    draw_panel(vp, 76.0, 108.0, 1128.0, 130.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(vp, &fonts.display, "1. GAME MODE", 96.0, 138.0, 18.0, AMBER_CANDLE);
    for (i, mode) in GameMode::ALL.iter().copied().enumerate() {
        let x = 96.0 + i as f32 * 370.0;
        let y = 152.0;
        let w = 350.0;
        let h = 72.0;
        let selected = setup.mode == mode;
        let card_hover = point_in_rect(mouse, x, y, w, h);
        if card_hover {
            hovered = HoverTarget::Card(i);
        }
        let border = if selected {
            if mode == GameMode::ClaudiusProtocol {
                CLAUDIUS_TERRA
            } else {
                BRASS
            }
        } else if card_hover {
            AMBER_CANDLE
        } else {
            BRASS_DIM
        };
        draw_panel(
            vp,
            x,
            y,
            w,
            h,
            if selected {
                Color::new(0.22, 0.14, 0.18, 0.98)
            } else {
                PANEL_INNER
            },
            border,
        );
        if mode == GameMode::ClaudiusProtocol {
            draw_claudius_starburst(vp, x + w - 24.0, y + 20.0, 12.0, time * 0.9, CLAUDIUS_TERRA);
        }
        draw_vtext(
            vp,
            &fonts.bold,
            mode.name(),
            x + 14.0,
            y + 24.0,
            17.5,
            if selected { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            mode.description(),
            x + 14.0,
            y + 44.0,
            w - 28.0,
            13.5,
            16.5,
            MUTED_TEXT,
        );
        if card_hover && is_mouse_button_pressed(MouseButton::Left) {
            setup.mode = mode;
        }
    }

    // 2. Difficulty & Seed Row (`y: 254..376`)
    draw_panel(vp, 76.0, 254.0, 770.0, 124.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(
        vp,
        &fonts.display,
        "2. DIFFICULTY TIER",
        96.0,
        284.0,
        18.0,
        CRIMSON_BRIGHT,
    );
    for (i, diff) in Difficulty::ALL.iter().copied().enumerate() {
        let x = 96.0 + i as f32 * 246.0;
        let y = 298.0;
        let w = 234.0;
        let h = 66.0;
        let selected = setup.difficulty == diff;
        let card_hover = point_in_rect(mouse, x, y, w, h);
        if card_hover {
            hovered = HoverTarget::Card(10 + i);
        }
        let border = if selected { CRIMSON_BRIGHT } else { BRASS_DIM };
        draw_panel(
            vp,
            x,
            y,
            w,
            h,
            if selected {
                Color::new(0.24, 0.13, 0.17, 0.98)
            } else {
                PANEL_INNER
            },
            border,
        );
        draw_vtext(
            vp,
            &fonts.bold,
            diff.name(),
            x + 12.0,
            y + 23.0,
            16.5,
            if selected { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            diff.summary(),
            x + 12.0,
            y + 42.0,
            w - 24.0,
            13.0,
            16.0,
            MUTED_TEXT,
        );
        if card_hover && is_mouse_button_pressed(MouseButton::Left) {
            setup.difficulty = diff;
        }
    }

    // Seed Toggle Card
    draw_panel(vp, 862.0, 254.0, 342.0, 124.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(vp, &fonts.display, "TAVERN SEED", 882.0, 284.0, 18.0, FROST_CYAN);
    let seed_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        882.0,
        302.0,
        302.0,
        54.0,
        if setup.daily_seed {
            "DAILY BAR SEED (FIXED)"
        } else {
            "RANDOM SHUFFLE SEED"
        },
        true,
        if setup.daily_seed { FROST_CYAN } else { BRASS },
        16.0,
    );
    if seed_btn.hovered {
        hovered = HoverTarget::Button("setup_seed");
    }
    if seed_btn.clicked {
        setup.daily_seed = !setup.daily_seed;
    }

    // 3. Draft 1 of 3 Tavern Relics (`y: 394..582`)
    draw_panel(vp, 76.0, 394.0, 1128.0, 186.0, PANEL_DARK, BRASS_DIM);
    draw_vtext(
        vp,
        &fonts.display,
        "3. DRAFT A TAVERN RELIC",
        96.0,
        426.0,
        18.0,
        EMERALD,
    );
    for (i, relic) in setup.relic_choices.iter().copied().enumerate() {
        let x = 96.0 + i as f32 * 370.0;
        let y = 442.0;
        let w = 350.0;
        let h = 118.0;
        let selected = setup.selected_relic == Some(relic);
        let card_hover = point_in_rect(mouse, x, y, w, h);
        if card_hover {
            hovered = HoverTarget::Card(20 + i);
        }
        let border = if selected { EMERALD } else { BRASS_DIM };
        draw_panel(
            vp,
            x,
            y,
            w,
            h,
            if selected {
                Color::new(0.14, 0.24, 0.20, 0.98)
            } else {
                PANEL_INNER
            },
            border,
        );
        draw_pill(
            vp,
            &fonts.bold,
            x + w - 98.0,
            y + 12.0,
            84.0,
            22.0,
            if selected { "EQUIPPED" } else { "DRAFT" },
            PANEL_DARK,
            border,
            if selected { EMERALD } else { MUTED_TEXT },
            12.0,
        );
        draw_vtext(
            vp,
            &fonts.bold,
            relic.name(),
            x + 14.0,
            y + 30.0,
            18.5,
            if selected { CREAM_TEXT } else { BRASS },
        );
        draw_wrapped_vtext(
            vp,
            &fonts.regular,
            relic.description(),
            x + 14.0,
            y + 60.0,
            w - 28.0,
            15.5,
            20.5,
            CREAM_TEXT,
        );
        if card_hover && is_mouse_button_pressed(MouseButton::Left) {
            setup.selected_relic = Some(relic);
        }
    }

    // Bottom Actions (`y: 612..670`)
    let start_btn = draw_button(
        vp,
        &fonts.display,
        mouse,
        340.0,
        612.0,
        330.0,
        58.0,
        "DEAL THE TRAY",
        true,
        BRASS,
        22.0,
    );
    if start_btn.hovered {
        hovered = HoverTarget::Button("setup_start");
    }
    if start_btn.clicked {
        action = ScreenAction::LaunchRun;
    }

    let back_btn = draw_button(
        vp,
        &fonts.bold,
        mouse,
        700.0,
        612.0,
        240.0,
        58.0,
        "BACK [ESC]",
        true,
        CRIMSON_BRIGHT,
        18.0,
    );
    if back_btn.hovered {
        hovered = HoverTarget::Button("setup_back");
    }
    if back_btn.clicked || is_key_pressed(KeyCode::Escape) {
        action = ScreenAction::BackToTitle;
    }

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
         sit. Pick a glass—Lady Vesper or Claudius drinks from the rest. First to 12/12 forfeits.",
        146.0,
        y,
        458.0,
        15.0,
        20.0,
        CREAM_TEXT,
    );
    y += 12.0;
    draw_vtext(vp, &fonts.bold, "2. CLAUDIUS AI & RELICS [C]", 146.0, y, 18.0, CLAUDIUS_TERRA);
    y += 24.0;
    y = draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Draft 1 Tavern Relic before every run. Press [C] to ask Claudius for live Bayesian risk \
         odds and a free glass scan (recharges every 2 rounds with the Claudius Chip). Challenge \
         him directly in Claudius Protocol mode for Ending 8!",
        146.0,
        y,
        458.0,
        15.0,
        20.0,
        CREAM_TEXT,
    );
    y += 12.0;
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
        15.0,
        20.0,
        CREAM_TEXT,
    );

    // Right Column
    draw_panel(vp, 656.0, 114.0, 498.0, 480.0, PANEL_INNER, BRASS_DIM);
    let mut ry = 144.0;
    draw_vtext(vp, &fonts.bold, "4. TRICK CARDS & RULE BREAKDOWNS", 676.0, ry, 18.0, BRASS);
    ry += 24.0;
    ry = draw_wrapped_vtext(
        vp,
        &fonts.regular,
        "Surviving rounds grants +2c (+6c under Triple Tab). Spend coins BEFORE Triple Tab hits! \
         Watch for Inverted Pour, Double Shot, Blind Tray, Taxed Tricks, and Claudius's Token Limit.",
        676.0,
        ry,
        458.0,
        15.0,
        20.0,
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
        "Left-Click or Q/W/E/R/T: Pick glass  |  1-6: Trick Card  |  C: Ask Claudius  |  \
         S: Ice-Shard Shock  |  M / V: Music / SFX  |  Space/Enter: Next Round",
        676.0,
        ry,
        458.0,
        15.0,
        20.0,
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

/// Draws the Endings Ledger Gallery displaying all 8 endings and career stats.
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
        &format!("ENDINGS LEDGER  ({}/8 DISCOVERED)", ledger.unlocked_count()),
        0.0,
        42.0,
        1280.0,
        28.0,
        BRASS,
    );
    draw_vtext_centered(
        vp,
        &fonts.bold,
        &format!(
            "Win Streak: {}   |   Best Streak: {}   |   Endless Best: Stage {}   |   Claudius Victories: {}",
            ledger.current_win_streak,
            ledger.best_win_streak,
            ledger.best_endless_stage.max(1),
            ledger.claudius_wins
        ),
        0.0,
        68.0,
        1280.0,
        15.0,
        CLAUDIUS_TERRA,
    );

    for (i, ending) in EndingKind::ALL.iter().copied().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = 52.0 + col as f32 * 598.0;
        let y = 84.0 + row as f32 * 134.0;
        let w = 578.0;
        let h = 120.0;
        let unlocked = ledger.unlocked.contains(&ending);

        let border = if !unlocked {
            BRASS_DIM
        } else if ending == EndingKind::ClaudiusProtocol {
            CLAUDIUS_TERRA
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
            y + 27.0,
            17.5,
            if unlocked { CREAM_TEXT } else { MUTED_TEXT },
        );
        draw_pill(
            vp,
            &fonts.bold,
            x + w - 178.0,
            y + 9.0,
            164.0,
            23.0,
            if unlocked { ending.subtitle() } else { "LOCKED" },
            PANEL_INNER,
            border,
            if unlocked { border } else { MUTED_TEXT },
            12.0,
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
            y + 52.0,
            w - 32.0,
            14.0,
            17.5,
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

    let accent = if ending == EndingKind::ClaudiusProtocol {
        CLAUDIUS_TERRA
    } else if ending.is_victory() {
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

    let relic_txt = state
        .active_relic
        .map(|r| r.name())
        .unwrap_or("None");
    draw_vtext_centered(
        vp,
        &fonts.bold,
        &format!(
            "Mode: {}   |   Rounds: {}   |   You: {}/12   |   {}: {}/12   |   Relic: {}",
            state.mode.name(),
            state.round,
            state.player_intox,
            state.opponent.short_label(),
            state.warden_intox,
            relic_txt
        ),
        200.0,
        476.0,
        880.0,
        15.5,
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
        action = ScreenAction::OpenSetup;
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
