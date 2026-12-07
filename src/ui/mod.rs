pub mod character;
pub mod screens;
pub mod table;
pub mod theme;

use macroquad::prelude::*;

use crate::audio::synth::SfxKind;
use crate::audio::AudioEngine;
use crate::game::engine::GameState;
use crate::game::ledger::EndingsLedger;
use crate::game::rng::GameRng;
use crate::game::types::{DrinkKind, EndingKind, GamePhase, TrickCard, TurnEvent};
use crate::ui::screens::{
    draw_ending_overlay, draw_endings_gallery, draw_how_to_play, draw_title_screen, ScreenAction,
};
use crate::ui::table::{
    draw_game_table, glass_rect, FloatingPopup, HoverTarget, Particle, TableAction,
};
use crate::ui::theme::{
    drink_color, UiFonts, Viewport, AMBER_CANDLE, BRASS, CREAM_TEXT, CRIMSON_BRIGHT, FROST_CYAN,
    VIOLET_SPIRITUM,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveScreen {
    Title,
    Playing,
    HowToPlay { from_match: bool },
    EndingsGallery,
}

/// Top-level UI controller driving fonts, audio, typewriter dialogue, particles, and screens.
pub struct App {
    screen: ActiveScreen,
    fonts: UiFonts,
    audio: AudioEngine,
    state: GameState,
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
    time: f32,
    particles: Vec<Particle>,
    popups: Vec<FloatingPopup>,
    fx_rng: GameRng,
    should_quit: bool,
}

impl App {
    /// Initializes embedded fonts, MIDI/SFX/Fish Audio engine, and persistent ledger.
    pub async fn load() -> Self {
        let mut rng = GameRng::from_system_time();
        let seed = rng.next_u64();
        let fonts = UiFonts::load();
        let mut audio = AudioEngine::load().await;
        audio.start_bgm();

        let state = GameState::new(seed);
        let dialogue_source = state.warden_dialogue.clone();

        Self {
            screen: ActiveScreen::Title,
            fonts,
            audio,
            state,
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
            time: 0.0,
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

        if matches!(self.screen, ActiveScreen::Playing) {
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
                    ScreenAction::StartGame => {
                        self.audio.play_sfx(SfxKind::UiClick);
                        self.start_new_match();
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
                        ScreenAction::StartGame => {
                            self.audio.play_sfx(SfxKind::UiClick);
                            self.start_new_match();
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

    fn start_new_match(&mut self) {
        let seed = self.fx_rng.next_u64();
        self.state = GameState::new(seed);
        self.recorded_ending = None;
        self.newly_unlocked_ending = false;
        self.disp_player_intox = 0.0;
        self.disp_warden_intox = 0.0;
        self.shake = 0.0;
        self.particles.clear();
        self.popups.clear();
        self.screen = ActiveScreen::Playing;
        self.begin_dialogue_line();
    }

    fn begin_dialogue_line(&mut self) {
        self.dialogue_source = self.state.warden_dialogue.clone();
        self.dialogue_chars_shown = 0;
        self.typewriter_accum = 0.0;
        self.using_fish_voice_clip = self.audio.play_dialogue_cue(self.state.warden_cue);
    }

    fn update_dialogue_typewriter(&mut self, dt: f32) {
        if self.state.warden_dialogue != self.dialogue_source {
            self.begin_dialogue_line();
        }
        let total_chars = self.dialogue_source.chars().count();
        if self.dialogue_chars_shown >= total_chars {
            return;
        }
        self.typewriter_accum += dt * 46.0;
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
                    self.audio.play_voice_blip(self.state.warden_mood);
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
                    self.audio.play_voice_blip(self.state.warden_mood);
                }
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

                    let (gx, gy, gw, _) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    self.spawn_burst(cx, gy + 45.0, drink_color(drink), 16);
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
                        self.shake = 0.65;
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

                    let (gx, gy, gw, _) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    self.spawn_burst(cx, gy + 45.0, drink_color(drink), 14);
                    self.popups.push(FloatingPopup {
                        x: 414.0,
                        y: 120.0,
                        text: format!("VESPER {:+} INTOX", delta),
                        color: VIOLET_SPIRITUM,
                        life: 1.5,
                        max_life: 1.5,
                    });
                }
                TurnEvent::IceShockUsed { streak } => {
                    self.audio.play_sfx(SfxKind::IceShock);
                    self.spawn_burst(150.0, 442.0, FROST_CYAN, 24);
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
                TurnEvent::RuleChanged(rule) => {
                    self.audio.play_sfx(SfxKind::RuleBreakdown);
                    self.shake = 0.5;
                    self.popups.push(FloatingPopup {
                        x: 460.0,
                        y: 92.0,
                        text: format!("{}!", rule.name()),
                        color: AMBER_CANDLE,
                        life: 1.8,
                        max_life: 1.8,
                    });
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
                self.newly_unlocked_ending = self.ledger.record_ending(ending);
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
