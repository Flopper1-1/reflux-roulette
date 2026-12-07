pub mod character;
pub mod screens;
pub mod table;
pub mod theme;

use macroquad::prelude::*;

use crate::game::engine::GameState;
use crate::game::ledger::EndingsLedger;
use crate::game::rng::GameRng;
use crate::game::types::{EndingKind, GamePhase, TrickCard, TurnEvent};
use crate::ui::screens::{
    draw_ending_overlay, draw_endings_gallery, draw_how_to_play, draw_title_screen, ScreenAction,
};
use crate::ui::table::{draw_game_table, glass_rect, FloatingPopup, Particle, TableAction};
use crate::ui::theme::{
    drink_color, AMBER_CANDLE, BRASS, CREAM_TEXT, CRIMSON_BRIGHT, FROST_CYAN, Viewport,
    VIOLET_SPIRITUM,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveScreen {
    Title,
    Playing,
    HowToPlay { from_match: bool },
    EndingsGallery,
}

/// Top-level UI controller driving animations, particles, input, and screens.
pub struct App {
    screen: ActiveScreen,
    state: GameState,
    ledger: EndingsLedger,
    recorded_ending: Option<EndingKind>,
    newly_unlocked_ending: bool,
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
    /// Initializes the UI application and loads persistent Endings Ledger progress.
    pub fn new() -> Self {
        let mut rng = GameRng::from_system_time();
        let seed = rng.next_u64();
        Self {
            screen: ActiveScreen::Title,
            state: GameState::new(seed),
            ledger: EndingsLedger::load(),
            recorded_ending: None,
            newly_unlocked_ending: false,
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

    /// Advances animations, ambient embers, and match events.
    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        self.shake = (self.shake - dt * 2.4).max(0.0);

        let lerp_speed = (dt * 7.5).min(1.0);
        self.disp_player_intox +=
            (self.state.player_intox as f32 - self.disp_player_intox) * lerp_speed;
        self.disp_warden_intox +=
            (self.state.warden_intox as f32 - self.disp_warden_intox) * lerp_speed;

        // Spawn ambient golden candle embers while playing
        if matches!(self.screen, ActiveScreen::Playing) && self.fx_rng.chance(dt * 8.0) {
            let cx = if self.fx_rng.chance(0.5) { 318.0 } else { 962.0 };
            self.particles.push(Particle {
                x: cx + (self.fx_rng.gen_range(24) as f32 - 12.0),
                y: 320.0,
                vx: (self.fx_rng.gen_range(20) as f32 - 10.0) * 0.8,
                vy: -24.0 - self.fx_rng.gen_range(24) as f32,
                life: 1.5,
                max_life: 1.5,
                size: 2.2,
                color: AMBER_CANDLE,
            });
        }

        // Update particles & floating text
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
            self.check_record_ending();
        }
    }

    /// Renders the active screen and dispatches clicked actions.
    pub fn draw(&mut self) {
        let vp = Viewport::current();
        let mouse = vp.mouse_virtual();

        match self.screen {
            ActiveScreen::Title => match draw_title_screen(vp, mouse, &self.ledger, self.time) {
                ScreenAction::StartGame => self.start_new_match(),
                ScreenAction::OpenHowToPlay => {
                    self.screen = ActiveScreen::HowToPlay { from_match: false };
                }
                ScreenAction::OpenLedger => self.screen = ActiveScreen::EndingsGallery,
                ScreenAction::Quit => self.should_quit = true,
                _ => {}
            },
            ActiveScreen::HowToPlay { from_match } => {
                match draw_how_to_play(vp, mouse, from_match) {
                    ScreenAction::ResumeGame => self.screen = ActiveScreen::Playing,
                    ScreenAction::BackToTitle => self.screen = ActiveScreen::Title,
                    _ => {}
                }
            }
            ActiveScreen::EndingsGallery => {
                if draw_endings_gallery(vp, mouse, &self.ledger) == ScreenAction::BackToTitle {
                    self.screen = ActiveScreen::Title;
                }
            }
            ActiveScreen::Playing => {
                let table_action = draw_game_table(
                    vp,
                    mouse,
                    &self.state,
                    self.disp_player_intox,
                    self.disp_warden_intox,
                    self.time,
                    self.shake,
                    &self.particles,
                    &self.popups,
                );
                self.handle_table_action(table_action);

                if let GamePhase::GameOver(ending) = self.state.phase {
                    match draw_ending_overlay(
                        vp,
                        mouse,
                        &self.state,
                        ending,
                        self.newly_unlocked_ending,
                    ) {
                        ScreenAction::StartGame => self.start_new_match(),
                        ScreenAction::OpenLedger => self.screen = ActiveScreen::EndingsGallery,
                        ScreenAction::BackToTitle => self.screen = ActiveScreen::Title,
                        _ => {}
                    }
                }
            }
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
    }

    fn handle_table_action(&mut self, action: TableAction) {
        match action {
            TableAction::None => {}
            TableAction::OpenRules => {
                self.screen = ActiveScreen::HowToPlay { from_match: true };
            }
            TableAction::BackToMenu => {
                self.screen = ActiveScreen::Title;
            }
            TableAction::CancelTargeting => {
                if matches!(self.state.phase, GamePhase::SelectingGlassForCard(_)) {
                    self.state.phase = GamePhase::PlayerTurn;
                }
            }
            TableAction::UseIceShock => {
                let _ = self.state.use_ice_shard_shock();
            }
            TableAction::NextRound => {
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
                self.state.phase = GamePhase::PlayerTurn;
            } else if !matches!(self.state.phase, GamePhase::GameOver(_)) {
                self.screen = ActiveScreen::Title;
            }
            return;
        }

        if self.state.phase == GamePhase::RoundInterlude
            && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter))
        {
            self.state.advance_round();
            return;
        }

        if is_key_pressed(KeyCode::S) {
            let _ = self.state.use_ice_shard_shock();
            return;
        }

        let keys = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
        ];
        for (i, key) in keys.into_iter().enumerate() {
            if is_key_pressed(key) {
                self.trigger_card(TrickCard::ALL[i]);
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
                    let (gx, gy, gw, _) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    let col = drink_color(drink);
                    self.spawn_burst(cx, gy + 45.0, col, 16);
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
                    let (gx, gy, gw, _) = glass_rect(glass_idx, total);
                    let cx = gx + gw * 0.5;
                    self.spawn_burst(cx, gy + 45.0, drink_color(drink), 14);
                    self.popups.push(FloatingPopup {
                        x: 640.0,
                        y: 165.0,
                        text: format!("VESPER {:+} INTOX", delta),
                        color: VIOLET_SPIRITUM,
                        life: 1.5,
                        max_life: 1.5,
                    });
                }
                TurnEvent::IceShockUsed { streak } => {
                    self.spawn_burst(148.0, 442.0, FROST_CYAN, 24);
                    self.shake = 0.75;
                    self.popups.push(FloatingPopup {
                        x: 148.0,
                        y: 160.0,
                        text: format!("-3 FROST SHOCK ({}/3)", streak),
                        color: FROST_CYAN,
                        life: 1.6,
                        max_life: 1.6,
                    });
                }
                TurnEvent::CardPlayed(card) => {
                    self.popups.push(FloatingPopup {
                        x: 640.0,
                        y: 525.0,
                        text: card.name().to_uppercase(),
                        color: BRASS,
                        life: 1.1,
                        max_life: 1.1,
                    });
                }
                TurnEvent::RuleChanged(rule) => {
                    self.shake = 0.5;
                    self.popups.push(FloatingPopup {
                        x: 460.0,
                        y: 96.0,
                        text: format!("{}!", rule.name()),
                        color: AMBER_CANDLE,
                        life: 1.8,
                        max_life: 1.8,
                    });
                }
                TurnEvent::DeceptionTriggered(dec) => {
                    self.popups.push(FloatingPopup {
                        x: 906.0,
                        y: 96.0,
                        text: dec.name().to_uppercase(),
                        color: VIOLET_SPIRITUM,
                        life: 1.6,
                        max_life: 1.6,
                    });
                }
                TurnEvent::CoinsChanged(delta) => {
                    let sign_col = if delta >= 0 { BRASS } else { MUTED_COL };
                    self.popups.push(FloatingPopup {
                        x: 148.0,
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
            }
        }
    }
}

const MUTED_COL: Color = Color::new(0.80, 0.48, 0.42, 1.0);

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
