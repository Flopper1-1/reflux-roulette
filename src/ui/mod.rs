pub mod anim;
pub mod character;
pub mod claudius;
pub mod screens;
pub mod table;
pub mod theme;

use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::prelude::*;

use crate::audio::synth::SfxKind;
use crate::audio::AudioEngine;
use crate::game::engine::{GameState, MatchConfig};
use crate::game::ledger::EndingsLedger;
use crate::game::rng::GameRng;
use crate::game::types::{
    DrinkKind, EndingKind, GamePhase, OpponentKind, RelicKind, TrickCard, TurnEvent,
};
use crate::ui::anim::{BannerSlam, CardBeam, GlassAnim, ShockwaveRing};
use crate::ui::claudius::CLAUDIUS_TERRA;
use crate::ui::screens::{
    draw_ending_overlay, draw_endings_gallery, draw_how_to_play, draw_run_setup_screen,
    draw_title_screen, RunSetupState, ScreenAction,
};
use crate::ui::table::{
    card_rect, draw_game_table, glass_rect, FloatingPopup, HoverTarget, Particle, TableAction,
};
use crate::ui::theme::{
    drink_color, UiFonts, Viewport, AMBER_CANDLE, BRASS, CREAM_TEXT, CRIMSON_BRIGHT, EMERALD,
    FROST_CYAN, VIOLET_SPIRITUM,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveScreen {
    Title,
    RunSetup,
    Playing,
    HowToPlay { from_match: bool },
    EndingsGallery,
}

/// Top-level UI controller driving animations, Claudius, audio, relics, and screens.
pub struct App {
    screen: ActiveScreen,
    fonts: UiFonts,
    audio: AudioEngine,
    state: GameState,
    setup: RunSetupState,
    ledger: EndingsLedger,
    recorded_ending: Option<EndingKind>,
    newly_unlocked_ending: bool,
    dialogue_source: String,
    dialogue_chars_shown: usize,
    typewriter_accum: f32,
    using_fish_voice_clip: bool,
    last_hover: HoverTarget,
    disp_player_intox: f32,
    disp_warden_intox: f32,
    shake: f32,
    frost_flash: f32,
    opponent_recoil: f32,
    time: f32,
    glass_anims: Vec<GlassAnim>,
    beams: Vec<CardBeam>,
    rings: Vec<ShockwaveRing>,
    banner_slam: Option<BannerSlam>,
    particles: Vec<Particle>,
    popups: Vec<FloatingPopup>,
    fx_rng: GameRng,
    should_quit: bool,
}

impl App {
    /// Initializes embedded fonts, audio engine, and persistent Endings Ledger.
    pub async fn load() -> Self {
        let mut rng = GameRng::from_system_time();
        let seed = rng.next_u64();
        let fonts = UiFonts::load();
        let mut audio = AudioEngine::load().await;
        audio.start_bgm();

        let state = GameState::new(seed);
        let glass_anims = (0..state.glasses.len()).map(GlassAnim::new).collect();
        let dialogue_source = state.warden_dialogue.clone();

        Self {
            screen: ActiveScreen::Title,
            fonts,
            audio,
            state,
            setup: RunSetupState::default(),
            ledger: EndingsLedger::load(),
            recorded_ending: None,
            newly_unlocked_ending: false,
            dialogue_source,
            dialogue_chars_shown: 0,
            typewriter_accum: 0.0,
            using_fish_voice_clip: false,
            last_hover: HoverTarget::None,
            disp_player_intox: 0.0,
            disp_warden_intox: 0.0,
            shake: 0.0,
            frost_flash: 0.0,
            opponent_recoil: 0.0,
            time: 0.0,
            glass_anims,
            beams: Vec::new(),
            rings: Vec::new(),
            banner_slam: None,
            particles: Vec::new(),
            popups: Vec::new(),
            fx_rng: rng,
            should_quit: false,
        }
    }

    /// Returns `true` if the user chose to exit via the title screen.
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Advances animations, typewriter voice synthesis, ambient embers, and match events.
    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        self.shake = (self.shake - dt * 2.4).max(0.0);
        self.frost_flash = (self.frost_flash - dt * 2.2).max(0.0);
        self.opponent_recoil = (self.opponent_recoil - dt * 3.8).max(0.0);

        if is_key_pressed(KeyCode::M) {
            self.audio.toggle_bgm();
            self.audio.play_sfx(SfxKind::UiClick);
        }
        if is_key_pressed(KeyCode::V) {
            self.audio.toggle_sfx();
        }

        let lerp_speed = (dt * 7.5).min(1.0);
        self.disp_player_intox +=
            (self.state.player_intox as f32 - self.disp_player_intox) * lerp_speed;
        self.disp_warden_intox +=
            (self.state.warden_intox as f32 - self.disp_warden_intox) * lerp_speed;

        if matches!(self.screen, ActiveScreen::Playing) && self.fx_rng.chance(dt * 8.0) {
            let cx = if self.fx_rng.chance(0.5) { 312.0 } else { 968.0 };
            self.particles.push(Particle {
                x: cx + (self.fx_rng.gen_range(22) as f32 - 11.0),
                y: 288.0,
                vx: (self.fx_rng.gen_range(20) as f32 - 10.0) * 0.8,
                vy: -24.0 - self.fx_rng.gen_range(22) as f32,
                life: 1.4,
                max_life: 1.4,
                size: 2.2,
                color: AMBER_CANDLE,
            });
        }

        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        for pop in &mut self.popups {
            pop.y -= 28.0 * dt;
            pop.life -= dt;
        }
        self.popups.retain(|p| p.life > 0.0);

        for b in &mut self.beams {
            b.update(dt);
        }
        self.beams.retain(|b| !b.is_done());

        for r in &mut self.rings {
            r.update(dt);
        }
        self.rings.retain(|r| r.is_alive());

        if let Some(slam) = &mut self.banner_slam {
            slam.update(dt);
            if !slam.is_alive() {
                self.banner_slam = None;
            }
        }

        if matches!(self.screen, ActiveScreen::Playing) {
            if self.glass_anims.len() != self.state.glasses.len() {
                self.glass_anims = (0..self.state.glasses.len()).map(GlassAnim::new).collect();
            }
            for (idx, anim) in self.glass_anims.iter_mut().enumerate() {
                let hovered = self.last_hover == HoverTarget::Glass(idx);
                anim.update(dt, hovered);
            }
            self.handle_keyboard_shortcuts();
            self.consume_turn_events();
            self.update_dialogue_typewriter(dt);
            self.check_record_ending();
        }
    }

    /// Renders the active screen and dispatches clicked actions + hover SFX.
    pub fn draw(&mut self) {
        let vp = Viewport::current();
        let mouse = vp.mouse_virtual();

        let next_hover = match self.screen {
            ActiveScreen::Title => {
                let out = draw_title_screen(
                    vp,
                    &self.fonts,
                    mouse,
                    &self.ledger,
                    self.audio.bgm_enabled(),
                    self.audio.sfx_enabled(),
                    self.audio.has_fish_voices(),
                    self.time,
                );
                match out.action {
                    ScreenAction::OpenSetup => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.roll_setup_relics();
                        self.screen = ActiveScreen::RunSetup;
                    }
                    ScreenAction::OpenHowToPlay => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.screen = ActiveScreen::HowToPlay { from_match: false };
                    }
                    ScreenAction::OpenLedger => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.screen = ActiveScreen::EndingsGallery;
                    }
                    ScreenAction::ToggleBgm => {
                        self.audio.toggle_bgm();
                        self.audio.play_sfx(SfxKind::UiClick);
                    }
                    ScreenAction::ToggleSfx => {
                        self.audio.toggle_sfx();
                        self.audio.play_sfx(SfxKind::UiClick);
                    }
                    ScreenAction::Quit => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.should_quit = true;
                    }
                    _ => {}
                }
                out.hovered
            }
            ActiveScreen::RunSetup => {
                let out = draw_run_setup_screen(
                    vp,
                    &self.fonts,
                    mouse,
                    &mut self.setup,
                    self.time,
                );
                match out.action {
                    ScreenAction::LaunchRun => {
                        self.audio.play_sfx(SfxKind::CardPlay);
                        self.start_configured_match();
                    }
                    ScreenAction::BackToTitle => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.screen = ActiveScreen::Title;
                    }
                    _ => {}
                }
                out.hovered
            }
            ActiveScreen::HowToPlay { from_match } => {
                let out = draw_how_to_play(vp, &self.fonts, mouse, from_match);
                match out.action {
                    ScreenAction::ResumeGame => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.screen = ActiveScreen::Playing;
                    }
                    ScreenAction::BackToTitle => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.screen = ActiveScreen::Title;
                    }
                    _ => {}
                }
                out.hovered
            }
            ActiveScreen::EndingsGallery => {
                let out = draw_endings_gallery(vp, &self.fonts, mouse, &self.ledger);
                if out.action == ScreenAction::BackToTitle {
                    self.audio.play_sfx(SfxKind::UiClick);
                    self.screen = ActiveScreen::Title;
                }
                out.hovered
            }
            ActiveScreen::Playing => {
                let visible_dialogue = self.visible_dialogue();
                let table_out = draw_game_table(
                    vp,
                    &self.fonts,
                    mouse,
                    &self.state,
                    &visible_dialogue,
                    self.disp_player_intox,
                    self.disp_warden_intox,
                    self.audio.bgm_enabled(),
                    self.audio.sfx_enabled(),
                    self.time,
                    self.shake,
                    self.frost_flash,
                    self.opponent_recoil,
                    &self.glass_anims,
                    &self.beams,
                    &self.rings,
                    self.banner_slam.as_ref(),
                    &self.particles,
                    &self.popups,
                );
                let mut h = table_out.hovered;
                self.handle_table_action(table_out.action);

                if let GamePhase::GameOver(ending) = self.state.phase {
                    let out = draw_ending_overlay(
                        vp,
                        &self.fonts,
                        mouse,
                        &self.state,
                        ending,
                        self.newly_unlocked_ending,
                    );
                    h = out.hovered;
                    match out.action {
                        ScreenAction::OpenSetup => {
                            self.audio.play_sfx(SfxKind::UiClick);
                            self.roll_setup_relics();
                            self.screen = ActiveScreen::RunSetup;
                        }
                        ScreenAction::OpenLedger => {
                            self.audio.play_sfx(SfxKind::UiClick);
                            self.screen = ActiveScreen::EndingsGallery;
                        }
                        ScreenAction::BackToTitle => {
                            self.audio.play_sfx(SfxKind::UiClick);
                            self.screen = ActiveScreen::Title;
                        }
                        _ => {}
                    }
                }
                h
            }
        };

        if next_hover != self.last_hover {
            match next_hover {
                HoverTarget::None => {}
                HoverTarget::Button(_) => self.audio.play_sfx(SfxKind::UiHover),
                HoverTarget::Card(_) => self.audio.play_sfx(SfxKind::CardHover),
                HoverTarget::Glass(_) => self.audio.play_sfx(SfxKind::GlassHover),
            }
            self.last_hover = next_hover;
        }
    }

    fn roll_setup_relics(&mut self) {
        let mut pool = RelicKind::ALL.to_vec();
        self.fx_rng.shuffle(&mut pool);
        self.setup.relic_choices = [pool[0], pool[1], pool[2]];
        if !self
            .setup
            .selected_relic
            .is_some_and(|r| self.setup.relic_choices.contains(&r))
        {
            self.setup.selected_relic = Some(self.setup.relic_choices[0]);
        }
    }

    fn start_configured_match(&mut self) {
        let seed = if self.setup.daily_seed {
            let days = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() / 86_400)
                .unwrap_or(20_794);
            days.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xCAFE_BABE_1234_5678
        } else {
            self.fx_rng.next_u64()
        };

        let config = MatchConfig {
            mode: self.setup.mode,
            difficulty: self.setup.difficulty,
            relic: self.setup.selected_relic,
            seed,
            daily_seed: self.setup.daily_seed,
        };
        self.state = GameState::with_config(config);
        self.recorded_ending = None;
        self.newly_unlocked_ending = false;
        self.disp_player_intox = 0.0;
        self.disp_warden_intox = 0.0;
        self.shake = 0.0;
        self.frost_flash = 0.0;
        self.opponent_recoil = 0.0;
        self.glass_anims = (0..self.state.glasses.len()).map(GlassAnim::new).collect();
        self.beams.clear();
        self.rings.clear();
        self.banner_slam = Some(BannerSlam::new(
            self.state.mode.name().to_uppercase(),
            format!(
                "{} · {}",
                self.state.difficulty.name(),
                self.state
                    .active_relic
                    .map(|r| r.name())
                    .unwrap_or("No Relic")
            ),
            if self.state.opponent == OpponentKind::Claudius {
                CLAUDIUS_TERRA
            } else {
                BRASS
            },
        ));
        self.particles.clear();
        self.popups.clear();
        self.screen = ActiveScreen::Playing;
        self.begin_dialogue_line();
    }

    fn begin_dialogue_line(&mut self) {
        self.dialogue_source = self.state.warden_dialogue.clone();
        self.dialogue_chars_shown = 0;
        self.typewriter_accum = 0.0;
        if self.state.opponent == OpponentKind::LadyVesper {
            self.using_fish_voice_clip = self.audio.play_dialogue_cue(self.state.warden_cue);
        } else {
            self.using_fish_voice_clip = false;
        }
    }

    fn update_dialogue_typewriter(&mut self, dt: f32) {
        if self.state.warden_dialogue != self.dialogue_source {
            self.begin_dialogue_line();
        }
        let total_chars = self.dialogue_source.chars().count();
        if self.dialogue_chars_shown >= total_chars {
            return;
        }
        self.typewriter_accum += dt * 48.0;
        let step = self.typewriter_accum as usize;
        if step > 0 {
            self.typewriter_accum -= step as f32;
            let prev = self.dialogue_chars_shown;
            self.dialogue_chars_shown = (prev + step).min(total_chars);
            if !self.using_fish_voice_clip {
                let mut spoke = false;
                for (idx, ch) in self
                    .dialogue_source
                    .chars()
                    .enumerate()
                    .skip(prev)
                    .take(self.dialogue_chars_shown - prev)
                {
                    if !ch.is_whitespace() && idx % 3 == 0 {
                        spoke = true;
                        break;
                    }
                }
                if spoke {
                    if self.state.opponent == OpponentKind::Claudius {
                        self.audio.play_sfx(SfxKind::ClaudiusBlip);
                    } else {
                        self.audio.play_voice_blip(self.state.warden_mood);
                    }
                }
            }
        }
    }

    fn visible_dialogue(&self) -> String {
        self.dialogue_source
            .chars()
            .take(self.dialogue_chars_shown)
            .collect()
    }

    fn handle_table_action(&mut self, action: TableAction) {
        match action {
            TableAction::None => {}
            TableAction::OpenRules => {
                self.audio.play_sfx(SfxKind::UiClick);
                self.screen = ActiveScreen::HowToPlay { from_match: true };
            }
            TableAction::BackToMenu => {
                self.audio.play_sfx(SfxKind::UiClick);
                self.screen = ActiveScreen::Title;
            }
            TableAction::ToggleBgm => {
                self.audio.toggle_bgm();
                self.audio.play_sfx(SfxKind::UiClick);
            }
            TableAction::ToggleSfx => {
                self.audio.toggle_sfx();
                self.audio.play_sfx(SfxKind::UiClick);
            }
            TableAction::ReplayVoice => {
                self.begin_dialogue_line();
                if !self.using_fish_voice_clip {
                    if self.state.opponent == OpponentKind::Claudius {
                        self.audio.play_sfx(SfxKind::ClaudiusBlip);
                    } else {
                        self.audio.play_voice_blip(self.state.warden_mood);
                    }
                }
            }
            TableAction::AskClaudius => {
                let _ = self.state.ask_claudius();
            }
            TableAction::CancelTargeting => {
                if matches!(self.state.phase, GamePhase::SelectingGlassForCard(_)) {
                    self.audio.play_sfx(SfxKind::UiClick);
                    self.state.phase = GamePhase::PlayerTurn;
                }
            }
            TableAction::UseIceShock => {
                let _ = self.state.use_ice_shard_shock();
            }
            TableAction::NextRound => {
                self.audio.play_sfx(SfxKind::UiClick);
                self.state.advance_round();
            }
            TableAction::SelectCard(card) => {
                self.trigger_card(card);
            }
            TableAction::PickGlass(idx) => match self.state.phase {
                GamePhase::SelectingGlassForCard(card) => {
                    let _ = self.state.play_card(card, Some(idx));
                }
                GamePhase::PlayerTurn => {
                    let _ = self.state.player_pick_glass(idx);
                }
                _ => {}
            },
        }
    }

    fn trigger_card(&mut self, card: TrickCard) {
        if self.state.can_play_card(card).is_err() {
            return;
        }
        if card.needs_target_glass() {
            self.audio.play_sfx(SfxKind::UiClick);
            if self.state.phase == GamePhase::SelectingGlassForCard(card) {
                self.state.phase = GamePhase::PlayerTurn;
            } else {
                self.state.phase = GamePhase::SelectingGlassForCard(card);
            }
        } else {
            let _ = self.state.play_card(card, None);
        }
    }

    fn handle_keyboard_shortcuts(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            if matches!(self.state.phase, GamePhase::SelectingGlassForCard(_)) {
                self.audio.play_sfx(SfxKind::UiClick);
                self.state.phase = GamePhase::PlayerTurn;
            } else if !matches!(self.state.phase, GamePhase::GameOver(_)) {
                self.audio.play_sfx(SfxKind::UiClick);
                self.screen = ActiveScreen::Title;
            }
            return;
        }

        if self.state.phase == GamePhase::RoundInterlude
            && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter))
        {
            self.audio.play_sfx(SfxKind::UiClick);
            self.state.advance_round();
            return;
        }

        if is_key_pressed(KeyCode::S) {
            let _ = self.state.use_ice_shard_shock();
            return;
        }

        if is_key_pressed(KeyCode::C) && self.state.opponent == OpponentKind::LadyVesper {
            let _ = self.state.ask_claudius();
            return;
        }

        let card_keys = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
        ];
        for (i, key) in card_keys.into_iter().enumerate() {
            if is_key_pressed(key) {
                self.trigger_card(TrickCard::ALL[i]);
                return;
            }
        }

        let glass_keys = [KeyCode::Q, KeyCode::W, KeyCode::E, KeyCode::R, KeyCode::T];
        for (idx, key) in glass_keys.into_iter().enumerate() {
            if is_key_pressed(key) && idx < self.state.glasses.len() {
                match self.state.phase {
                    GamePhase::SelectingGlassForCard(card) => {
                        let _ = self.state.play_card(card, Some(idx));
                    }
                    GamePhase::PlayerTurn => {
                        let _ = self.state.player_pick_glass(idx);
                    }
                    _ => {}
                }
                break;
            }
        }
    }

    fn consume_turn_events(&mut self) {
        let events = self.state.drain_events();
        let total = self.state.glasses.len().max(1);
        for ev in events {
            match ev {
                TurnEvent::TrayDealt => {
                    self.glass_anims = (0..self.state.glasses.len()).map(GlassAnim::new).collect();
                }
                TurnEvent::TrayShuffled => {
                    self.audio.play_sfx(SfxKind::GlassSplash);
                    for a in &mut self.glass_anims {
                        a.shuffle_timer = 0.55;
                    }
                }
                TurnEvent::ClaudiusScanned { revealed_glass } => {
                    self.audio.play_sfx(SfxKind::ClaudiusScan);
                    self.rings.push(ShockwaveRing {
                        x: 1129.0,
                        y: 136.0,
                        radius: 12.0,
                        max_radius: 75.0,
                        life: 0.55,
                        max_life: 0.55,
                        color: CLAUDIUS_TERRA,
                    });
                    if let Some(idx) = revealed_glass {
                        let (gx, gy, gw, gh) = glass_rect(idx, total);
                        self.beams.push(CardBeam {
                            start_x: 1129.0,
                            start_y: 150.0,
                            end_x: gx + gw * 0.5,
                            end_y: gy + gh * 0.5,
                            progress: 0.0,
                            color: CLAUDIUS_TERRA,
                        });
                        if let Some(anim) = self.glass_anims.get_mut(idx) {
                            anim.trigger_flash(CLAUDIUS_TERRA);
                        }
                        self.rings.push(ShockwaveRing {
                            x: gx + gw * 0.5,
                            y: gy + gh * 0.5,
                            radius: 12.0,
                            max_radius: 65.0,
                            life: 0.5,
                            max_life: 0.5,
                            color: CLAUDIUS_TERRA,
                        });
                    }
                }
                TurnEvent::RelicActivated(relic) => {
                    self.popups.push(FloatingPopup {
                        x: 100.0,
                        y: 92.0,
                        text: format!("RELIC: {}", relic.name().to_uppercase()),
                        color: EMERALD,
                        life: 1.5,
                        max_life: 1.5,
                    });
                }
                TurnEvent::EndlessStageCleared { stage } => {
                    self.audio.play_sfx(SfxKind::EndingVictory);
                    self.audio.play_sfx(SfxKind::BannerSlam);
                    self.ledger.record_endless_stage(stage + 1);
                    self.banner_slam = Some(BannerSlam::new(
                        format!("STAGE {} CLEARED!", stage),
                        format!("+4 SKULL COINS · -4 INTOX · NEXT: {}", self.state.opponent.short_label()),
                        EMERALD,
                    ));
                }
                TurnEvent::PlayerDrank {
                    glass_idx,
                    drink,
                    delta,
                    coins_gained,
                } => {
                    let sfx = if drink == DrinkKind::Spiritum {
                        SfxKind::DrinkSpiritum
                    } else if delta >= 3 {
                        SfxKind::DrinkHeavy
                    } else {
                        SfxKind::DrinkMild
                    };
                    self.audio.play_sfx(sfx);
                    self.audio.play_sfx(SfxKind::GlassSplash);

                    if let Some(anim) = self.glass_anims.get_mut(glass_idx) {
                        anim.tilt_timer = 0.42;
                        anim.trigger_flash(drink_color(drink));
                    }

                    let (gx, gy, gw, gh) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    let col = drink_color(drink);
                    self.spawn_burst(cx, gy + gh * 0.45, col, 18);
                    self.rings.push(ShockwaveRing {
                        x: cx,
                        y: gy + gh * 0.45,
                        radius: 10.0,
                        max_radius: 70.0,
                        life: 0.45,
                        max_life: 0.45,
                        color: col,
                    });
                    let label = if coins_gained > 0 {
                        format!("{:+} INTOX | +{}c", delta, coins_gained)
                    } else {
                        format!("{:+} INTOX", delta)
                    };
                    self.popups.push(FloatingPopup {
                        x: cx,
                        y: gy - 10.0,
                        text: label,
                        color: if delta >= 3 { CRIMSON_BRIGHT } else { CREAM_TEXT },
                        life: 1.5,
                        max_life: 1.5,
                    });
                    if delta >= 3 {
                        self.shake = 0.68;
                    }
                }
                TurnEvent::WardenDrank {
                    glass_idx,
                    drink,
                    delta,
                } => {
                    let sfx = if drink == DrinkKind::Spiritum {
                        SfxKind::DrinkSpiritum
                    } else if delta >= 3 {
                        SfxKind::DrinkHeavy
                    } else {
                        SfxKind::DrinkMild
                    };
                    self.audio.play_sfx(sfx);

                    if let Some(anim) = self.glass_anims.get_mut(glass_idx) {
                        anim.tilt_timer = 0.42;
                        anim.trigger_flash(drink_color(drink));
                    }
                    if delta >= 2 {
                        self.opponent_recoil = 1.0;
                    }

                    let (gx, gy, gw, gh) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    self.spawn_burst(cx, gy + gh * 0.45, drink_color(drink), 14);
                    self.popups.push(FloatingPopup {
                        x: 414.0,
                        y: 120.0,
                        text: format!("{} {:+} INTOX", self.state.opponent.display_name(), delta),
                        color: if self.state.opponent == OpponentKind::Claudius {
                            CLAUDIUS_TERRA
                        } else {
                            VIOLET_SPIRITUM
                        },
                        life: 1.5,
                        max_life: 1.5,
                    });
                }
                TurnEvent::IceShockUsed { streak } => {
                    self.audio.play_sfx(SfxKind::IceShock);
                    self.frost_flash = 1.0;
                    self.spawn_burst(150.0, 442.0, FROST_CYAN, 26);
                    self.rings.push(ShockwaveRing {
                        x: 150.0,
                        y: 442.0,
                        radius: 14.0,
                        max_radius: 110.0,
                        life: 0.55,
                        max_life: 0.55,
                        color: FROST_CYAN,
                    });
                    self.shake = 0.75;
                    self.popups.push(FloatingPopup {
                        x: 150.0,
                        y: 160.0,
                        text: format!("-3 FROST SHOCK ({}/3)", streak),
                        color: FROST_CYAN,
                        life: 1.6,
                        max_life: 1.6,
                    });
                }
                TurnEvent::CardPlayed(card) => {
                    self.audio.play_sfx(SfxKind::CardPlay);
                    self.popups.push(FloatingPopup {
                        x: 640.0,
                        y: 505.0,
                        text: card.name().to_uppercase(),
                        color: BRASS,
                        life: 1.1,
                        max_life: 1.1,
                    });
                }
                TurnEvent::CardTargeted { card, target_glass } => {
                    let slot = TrickCard::ALL
                        .iter()
                        .position(|c| *c == card)
                        .unwrap_or(0);
                    let (cx, cy, cw, _) = card_rect(slot);
                    let sx = cx + cw * 0.5;
                    let sy = cy + 16.0;
                    let beam_col = match card {
                        TrickCard::GlassPeek => FROST_CYAN,
                        TrickCard::SleightSwap | TrickCard::PassTheTray => AMBER_CANDLE,
                        TrickCard::SpiritumInject => VIOLET_SPIRITUM,
                        TrickCard::DilutePour | TrickCard::PalateCleanser => EMERALD,
                    };
                    if let Some(idx) = target_glass {
                        let (gx, gy, gw, gh) = glass_rect(idx, total);
                        self.beams.push(CardBeam {
                            start_x: sx,
                            start_y: sy,
                            end_x: gx + gw * 0.5,
                            end_y: gy + gh * 0.5,
                            progress: 0.0,
                            color: beam_col,
                        });
                        if let Some(anim) = self.glass_anims.get_mut(idx) {
                            anim.trigger_flash(beam_col);
                        }
                        self.rings.push(ShockwaveRing {
                            x: gx + gw * 0.5,
                            y: gy + gh * 0.5,
                            radius: 10.0,
                            max_radius: 62.0,
                            life: 0.45,
                            max_life: 0.45,
                            color: beam_col,
                        });
                    } else {
                        let (ex, ey) = if card == TrickCard::PassTheTray {
                            (414.0, 192.0)
                        } else {
                            (150.0, 178.0)
                        };
                        self.beams.push(CardBeam {
                            start_x: sx,
                            start_y: sy,
                            end_x: ex,
                            end_y: ey,
                            progress: 0.0,
                            color: beam_col,
                        });
                    }
                }
                TurnEvent::RuleChanged(rule) => {
                    self.audio.play_sfx(SfxKind::RuleBreakdown);
                    self.audio.play_sfx(SfxKind::BannerSlam);
                    self.shake = 0.52;
                    self.banner_slam = Some(BannerSlam::new(
                        format!("RULE BREAKDOWN: {}", rule.name()),
                        rule.summary(),
                        AMBER_CANDLE,
                    ));
                }
                TurnEvent::DeceptionTriggered(dec) => {
                    self.audio.play_sfx(SfxKind::DeceptionSting);
                    self.popups.push(FloatingPopup {
                        x: 896.0,
                        y: 92.0,
                        text: dec.name().to_uppercase(),
                        color: VIOLET_SPIRITUM,
                        life: 1.6,
                        max_life: 1.6,
                    });
                }
                TurnEvent::CoinsChanged(delta) => {
                    if delta > 0 {
                        self.audio.play_sfx(SfxKind::CoinClink);
                    }
                    let sign_col = if delta >= 0 { BRASS } else { MUTED_COL };
                    self.popups.push(FloatingPopup {
                        x: 150.0,
                        y: 350.0,
                        text: format!("{:+}c", delta),
                        color: sign_col,
                        life: 1.1,
                        max_life: 1.1,
                    });
                }
            }
        }
    }

    fn spawn_burst(&mut self, x: f32, y: f32, color: Color, count: usize) {
        for _ in 0..count {
            let angle = (self.fx_rng.gen_range(360) as f32).to_radians();
            let speed = 40.0 + self.fx_rng.gen_range(120) as f32;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 20.0,
                life: 0.75,
                max_life: 0.75,
                size: 3.0 + self.fx_rng.gen_range(3) as f32,
                color,
            });
        }
    }

    fn check_record_ending(&mut self) {
        if let GamePhase::GameOver(ending) = self.state.phase {
            if self.recorded_ending != Some(ending) {
                self.recorded_ending = Some(ending);
                self.newly_unlocked_ending =
                    self.ledger.record_ending(ending, self.state.active_relic);
                self.audio.play_sfx(if ending.is_victory() {
                    SfxKind::EndingVictory
                } else {
                    SfxKind::EndingDefeat
                });
            }
        }
    }
}

const MUTED_COL: Color = Color::new(0.84, 0.50, 0.42, 1.0);
