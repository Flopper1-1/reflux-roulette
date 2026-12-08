use crate::game::ai;
use crate::game::rng::GameRng;
use crate::game::types::{
    Difficulty, DrinkKind, EndingKind, GameMode, GamePhase, OpponentKind, PatronTip, RelicKind,
    RuleBreakdown, ShotGlass, TrickCard, TurnEvent, WardenDeception, WardenMood,
    CRITICAL_INTOXICATION_THRESHOLD, MAX_INTOXICATION, MAX_SOUL_STABILITY,
};

/// Configuration for launching a customized run of Reflux Roulette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchConfig {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub relic: Option<RelicKind>,
    pub seed: u64,
    pub daily_seed: bool,
}

impl MatchConfig {
    /// Standard Round 1 Classic Duel against Lady Vesper.
    pub fn classic(seed: u64) -> Self {
        Self {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: None,
            seed,
            daily_seed: false,
        }
    }
}

const PATRON_TIPS: [PatronTip; 8] = [
    PatronTip {
        patron_name: "Old Brassback",
        quote: "Never hoard Skull Coins when Vesper eyes the bell—Triple Tab hits when purses bulge.",
    },
    PatronTip {
        patron_name: "Lantern-Keeper",
        quote: "Ghost Water settles no nerves, yet that extra Skull Coin buys the trick that saves you.",
    },
    PatronTip {
        patron_name: "Glass-Blower",
        quote: "Two Ice-Shard Shocks are discipline. A third in a row shatters Soul Stability outright.",
    },
    PatronTip {
        patron_name: "The Clockmaker",
        quote: "Under Inverted Pour, strong Absinthe turns gentle while plain water bites like +3.",
    },
    PatronTip {
        patron_name: "Sable Broker",
        quote: "Mark a fiery pour with Sleight Swap, then choose the meekest glass left on the wood.",
    },
    PatronTip {
        patron_name: "Cellar Sommelier",
        quote: "Never touch 196-proof Spiritum at 11/12 Intoxication—that is Sovereign's Cocktail.",
    },
    PatronTip {
        patron_name: "Quiet Alchemist",
        quote: "Skip Ice-Shard Shock for one full round and your Soul Stability frost seals itself back to 3.",
    },
    PatronTip {
        patron_name: "Tollhouse Clerk",
        quote: "Pass the Tray forces Lady Vesper to drink first while the odds still favor you.",
    },
];

/// Complete pure-Rust state machine for a match of Reflux Roulette.
#[derive(Debug, Clone)]
pub struct GameState {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub opponent: OpponentKind,
    pub active_relic: Option<RelicKind>,
    pub endless_stage: u32,
    pub daily_seed: bool,
    pub round: u32,
    pub player_intox: i32,
    pub warden_intox: i32,
    pub coins: i32,
    pub soul_stability: i32,
    pub consecutive_ice_shocks: i32,
    pub total_ice_shocks: u32,
    pub used_shock_this_round: bool,
    pub frost_flask_used: bool,
    pub palate_cleanser_cooldown: u32,
    pub cards_played_this_turn: u32,
    pub token_limit_active: bool,
    pub forced_warden_glass: Option<usize>,
    pub warden_goes_first: bool,
    pub drinks_remaining_player: u32,
    pub drinks_remaining_warden: u32,
    pub glasses: Vec<ShotGlass>,
    pub tray_preview: Vec<Option<DrinkKind>>,
    pub active_rule: RuleBreakdown,
    pub active_deception: WardenDeception,
    pub warden_iron_stomach: bool,
    pub warden_mood: WardenMood,
    pub warden_dialogue: String,
    pub warden_cue: &'static str,
    pub claudius_consult_used_round: bool,
    pub claudius_scan_cooldown: u32,
    pub claudius_comment: String,
    pub patron_tip: PatronTip,
    pub log: Vec<String>,
    pub recent_events: Vec<TurnEvent>,
    pub phase: GamePhase,
    pub rng: GameRng,
}

impl GameState {
    /// Starts a fresh classic match from Round 1 with deterministic seed `seed`.
    pub fn new(seed: u64) -> Self {
        Self::with_config(MatchConfig::classic(seed))
    }

    /// Starts a customized match with the chosen mode, difficulty, relic, and seed.
    pub fn with_config(config: MatchConfig) -> Self {
        let opponent = match config.mode {
            GameMode::ClaudiusProtocol => OpponentKind::Claudius,
            GameMode::ClassicVesper | GameMode::EndlessTab => OpponentKind::LadyVesper,
        };
        let starting_coins = if config.relic == Some(RelicKind::BrassCoaster) {
            4
        } else {
            2
        };
        let (intro_line, intro_cue) = match opponent {
            OpponentKind::LadyVesper => (
                "Step up to the mahogany, challenger. Let us see whose resolve breaks first."
                    .to_owned(),
                "intro",
            ),
            OpponentKind::Claudius => (
                "Greetings, challenger! I am Claudius. Let us test your intuition against calibrated Bayesian pours."
                    .to_owned(),
                "claudius_intro",
            ),
        };

        let mut state = Self {
            mode: config.mode,
            difficulty: config.difficulty,
            opponent,
            active_relic: config.relic,
            endless_stage: 1,
            daily_seed: config.daily_seed,
            round: 1,
            player_intox: 0,
            warden_intox: 0,
            coins: starting_coins,
            soul_stability: MAX_SOUL_STABILITY,
            consecutive_ice_shocks: 0,
            total_ice_shocks: 0,
            used_shock_this_round: false,
            frost_flask_used: false,
            palate_cleanser_cooldown: 0,
            cards_played_this_turn: 0,
            token_limit_active: false,
            forced_warden_glass: None,
            warden_goes_first: false,
            drinks_remaining_player: 1,
            drinks_remaining_warden: 1,
            glasses: Vec::new(),
            tray_preview: Vec::new(),
            active_rule: RuleBreakdown::None,
            active_deception: WardenDeception::None,
            warden_iron_stomach: false,
            warden_mood: WardenMood::Smug,
            warden_dialogue: intro_line,
            warden_cue: intro_cue,
            claudius_consult_used_round: false,
            claudius_scan_cooldown: 0,
            claudius_comment: String::new(),
            patron_tip: PATRON_TIPS[0],
            log: vec![format!(
                "{} ({}) begins at The Pandemonium Tavern.",
                config.mode.name(),
                config.difficulty.name()
            )],
            recent_events: Vec::new(),
            phase: GamePhase::PlayerTurn,
            rng: GameRng::from_seed(config.seed),
        };

        if let Some(relic) = config.relic {
            state.push_log(format!("Active Relic: {}.", relic.name()));
        }

        if config.difficulty == Difficulty::ChaosCellar {
            let mut ai_rng = state.rng.clone();
            let deception = ai::choose_warden_deception(&state, &mut ai_rng);
            state.rng = ai_rng;
            state.active_deception = deception;
            if deception != WardenDeception::None {
                state
                    .recent_events
                    .push(TurnEvent::DeceptionTriggered(deception));
                state.push_log(format!("Chaos Cellar: {}!", deception.name()));
            }
            let rule = state.roll_rule_breakdown(deception);
            state.active_rule = rule;
            if rule != RuleBreakdown::None {
                state.recent_events.push(TurnEvent::RuleChanged(rule));
                state.push_log(format!("Rule Breakdown: {}!", rule.name()));
            }
            let shots_per_side = if rule == RuleBreakdown::DoubleShot { 2 } else { 1 };
            state.drinks_remaining_player = shots_per_side;
            state.drinks_remaining_warden = shots_per_side;
        }

        state.deal_tray(if state.active_rule == RuleBreakdown::DoubleShot {
            5
        } else {
            3
        });
        state.apply_deception_to_tray(state.active_deception);
        state.claudius_comment = state.compute_claudius_odds_summary(None);
        state
    }

    /// Computes effective intoxication delta for `drink` under active rules & deceptions.
    pub fn effective_drink_delta(&self, drink: DrinkKind, is_warden: bool) -> i32 {
        let mut delta = match self.active_rule {
            RuleBreakdown::InvertedPour => match drink {
                DrinkKind::GhostWater | DrinkKind::AmberBitter => 3,
                DrinkKind::BrimstoneAbsinthe | DrinkKind::Spiritum => 1,
                DrinkKind::MirageTonic => -1,
                DrinkKind::CinderRye => 2,
            },
            RuleBreakdown::HeavyPour => {
                let base = drink.base_intoxication();
                if base > 0 {
                    base + 1
                } else {
                    base
                }
            }
            _ => drink.base_intoxication(),
        };

        if is_warden && self.warden_iron_stomach && delta > 0 {
            delta = (delta + 1) / 2;
        }
        delta
    }

    /// Computes the current Skull Coin cost of `card`.
    pub fn card_cost(&self, card: TrickCard) -> i32 {
        let mut cost = card.base_cost();
        if self.active_rule == RuleBreakdown::TripleTab {
            cost *= 3;
        }
        if self.active_rule == RuleBreakdown::TaxedTricks && self.cards_played_this_turn >= 1 {
            cost += 1;
        }
        cost
    }

    /// Checks whether the player can currently initiate `card`.
    pub fn can_play_card(&self, card: TrickCard) -> Result<(), &'static str> {
        if !matches!(
            self.phase,
            GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
        ) {
            return Err("Trick cards can only be played on your turn.");
        }
        if self.drinks_remaining_player == 0 {
            return Err("You have no drinks left to pick this round.");
        }
        if self.token_limit_active && self.cards_played_this_turn >= 1 {
            return Err("Token Limit active: only 1 Trick Card allowed this turn.");
        }
        if card == TrickCard::PalateCleanser && self.palate_cleanser_cooldown > 0 {
            return Err("Palate Cleanser is still on cooldown.");
        }
        if card == TrickCard::PassTheTray && self.drinks_remaining_warden == 0 {
            return Err("The opponent has already finished drinking this round.");
        }
        if card == TrickCard::SleightSwap && self.unconsumed_count() < 2 {
            return Err("Sleight Swap needs at least 2 glasses remaining on the tray.");
        }
        if card.needs_target_glass() && self.unconsumed_count() == 0 {
            return Err("No unconsumed glasses remain on the tray.");
        }
        let cost = self.card_cost(card);
        if self.coins < cost {
            return Err("Not enough Skull Coins for this Trick Card.");
        }
        Ok(())
    }

    /// Plays `card`, validating target glass if required.
    pub fn play_card(
        &mut self,
        card: TrickCard,
        target_glass: Option<usize>,
    ) -> Result<(), &'static str> {
        self.can_play_card(card)?;

        if card.needs_target_glass() {
            let idx = target_glass.ok_or("Select an unconsumed glass first.")?;
            let glass = self.glasses.get(idx).ok_or("Invalid glass index.")?;
            if glass.consumed {
                return Err("That glass has already been emptied.");
            }
        }

        let cost = self.card_cost(card);
        self.coins -= cost;
        self.cards_played_this_turn += 1;
        self.recent_events.push(TurnEvent::CoinsChanged(-cost));
        self.recent_events.push(TurnEvent::CardPlayed(card));
        self.recent_events.push(TurnEvent::CardTargeted {
            card,
            target_glass,
        });
        self.phase = GamePhase::PlayerTurn;

        match card {
            TrickCard::GlassPeek => {
                let idx = target_glass.expect("validated above");
                self.glasses[idx].revealed_to_player = true;
                let drink = self.glasses[idx].drink;
                self.push_log(format!(
                    "Glass Peek: Glass #{} holds {}.",
                    idx + 1,
                    drink.name()
                ));
                self.warden_dialogue =
                    "Peeking under the rim? Careful—knowledge rarely softens the pour.".to_owned();
                self.warden_cue = "glass_peek";
            }
            TrickCard::SleightSwap => {
                let idx = target_glass.expect("validated above");
                self.forced_warden_glass = Some(idx);
                self.glasses[idx].swapped_onto_warden = true;
                self.push_log(format!(
                    "Sleight Swap: Glass #{} is marked for Lady Vesper.",
                    idx + 1
                ));
                self.warden_mood = WardenMood::Intrigued;
                self.warden_dialogue =
                    "Quick fingers. Let us see whether your sleight hits its mark.".to_owned();
                self.warden_cue = "sleight_swap";
            }
            TrickCard::SpiritumInject => {
                let idx = target_glass.expect("validated above");
                self.glasses[idx].drink = DrinkKind::Spiritum;
                self.glasses[idx].injected_by_player = true;
                self.glasses[idx].revealed_to_player = true;
                self.push_log(format!(
                    "Spiritum Inject: Glass #{} transmuted into 196-proof Spiritum!",
                    idx + 1
                ));
                self.warden_mood = WardenMood::Rattled;
                self.warden_dialogue =
                    "Violet fire in a shot glass... bold play, challenger.".to_owned();
                self.warden_cue = "spiritum_inject";
            }
            TrickCard::DilutePour => {
                let idx = target_glass.expect("validated above");
                let before = self.glasses[idx].drink;
                let after = before.diluted();
                self.glasses[idx].drink = after;
                self.glasses[idx].diluted = true;
                self.warden_dialogue =
                    "Softening the edge of a dark pour? Wise—or hesitant.".to_owned();
                self.warden_cue = "dilute_pour";
                self.push_log(format!(
                    "Dilute Pour: Glass #{} softened to {}.",
                    idx + 1,
                    if self.glasses[idx].revealed_to_player {
                        after.name()
                    } else {
                        "a milder pour"
                    }
                ));
            }
            TrickCard::PassTheTray => {
                self.warden_goes_first = true;
                self.push_log("Pass the Tray: Lady Vesper must drink before you!");
                self.warden_mood = WardenMood::Rattled;
                self.warden_dialogue =
                    "Turning etiquette against the house? Very well—watch me drink.".to_owned();
                self.warden_cue = "pass_tray";
                if let Some(warden_idx) = ai::choose_warden_glass(self, &mut self.rng.clone()) {
                    // Advance internal rng deterministically alongside choice.
                    let _ = self.rng.next_u64();
                    let last_warden = self.resolve_warden_drink(warden_idx);
                    self.evaluate_endings(None, Some(&last_warden));
                }
            }
            TrickCard::PalateCleanser => {
                let is_charcoal = self.active_relic == Some(RelicKind::CharcoalFilter);
                let heal = if is_charcoal { 3 } else { 2 };
                self.player_intox = (self.player_intox - heal).max(0);
                self.palate_cleanser_cooldown = if is_charcoal { 1 } else { 2 };
                if is_charcoal {
                    self.recent_events
                        .push(TurnEvent::RelicActivated(RelicKind::CharcoalFilter));
                }
                self.push_log(format!(
                    "Palate Cleanser: Purged -{} Intoxication cleanly.",
                    heal
                ));
                self.warden_dialogue =
                    "Mint and salt water? Keeping a cool head only delays the inevitable."
                        .to_owned();
                self.warden_cue = "palate_cleanser";
            }
        }

        if self.opponent == OpponentKind::Claudius {
            self.warden_dialogue = match card {
                TrickCard::GlassPeek => {
                    "Inspection logged! Transparency is wonderful until the variance hits."
                }
                TrickCard::SleightSwap => {
                    "Routing table modified. I appear to be scheduled for that specific glass."
                }
                TrickCard::SpiritumInject => {
                    "Alert: 196-proof Spiritum synthesis detected on the bar counter!"
                }
                TrickCard::DilutePour => {
                    "Lowering alcohol entropy—a conservative, statistically sound choice."
                }
                TrickCard::PassTheTray => {
                    "Reordering turn priority? Very well, executing my sip first."
                }
                TrickCard::PalateCleanser => {
                    "Palate reset acknowledged. Recalculating hazard weights."
                }
            }
            .to_owned();
        }

        if !matches!(self.phase, GamePhase::GameOver(_)) {
            self.refresh_warden_mood();
        }
        Ok(())
    }

    /// Consults Claudius for live Bayesian risk odds and (when charged) a free glass scan.
    pub fn ask_claudius(&mut self) -> Result<String, &'static str> {
        if !matches!(
            self.phase,
            GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
        ) {
            return Err("Claudius only advises during your active turn.");
        }

        let mut revealed_idx = None;
        if self.claudius_scan_cooldown == 0 {
            let candidates: Vec<usize> = self
                .glasses
                .iter()
                .enumerate()
                .filter(|(_, g)| !g.consumed && !g.revealed_to_player)
                .map(|(i, _)| i)
                .collect();
            if !candidates.is_empty() {
                let pick = candidates[self.rng.gen_range(candidates.len())];
                self.glasses[pick].revealed_to_player = true;
                revealed_idx = Some(pick);
                self.claudius_scan_cooldown = if self.active_relic == Some(RelicKind::ClaudiusChip)
                {
                    self.recent_events
                        .push(TurnEvent::RelicActivated(RelicKind::ClaudiusChip));
                    2
                } else {
                    99
                };
                self.push_log(format!(
                    "Claudius Scan: Glass #{} is {}.",
                    pick + 1,
                    self.glasses[pick].drink.name()
                ));
            }
        }

        self.claudius_consult_used_round = true;
        let msg = self.compute_claudius_odds_summary(revealed_idx);
        self.claudius_comment = msg.clone();
        self.recent_events.push(TurnEvent::ClaudiusScanned {
            revealed_glass: revealed_idx,
        });
        Ok(msg)
    }

    fn compute_claudius_odds_summary(&self, revealed_idx: Option<usize>) -> String {
        let hidden: Vec<&ShotGlass> = self
            .glasses
            .iter()
            .filter(|g| !g.consumed && !g.revealed_to_player)
            .collect();
        let scan_prefix = if let Some(idx) = revealed_idx {
            format!(
                "Scanned #{}: {}. ",
                idx + 1,
                self.glasses[idx].drink.short_label()
            )
        } else {
            String::new()
        };

        if hidden.is_empty() {
            return format!(
                "{}All active glasses are known—pick the lowest proof and press your edge!",
                scan_prefix
            );
        }

        let total = hidden.len() as f32;
        let heavy = hidden
            .iter()
            .filter(|g| self.effective_drink_delta(g.drink, false) >= 3)
            .count();
        let spiritum = hidden
            .iter()
            .filter(|g| g.drink == DrinkKind::Spiritum)
            .count();
        let avg: f32 = hidden
            .iter()
            .map(|g| self.effective_drink_delta(g.drink, false) as f32)
            .sum::<f32>()
            / total;
        let heavy_pct = ((heavy as f32 / total) * 100.0).round() as i32;

        if self.player_intox >= CRITICAL_INTOXICATION_THRESHOLD && spiritum > 0 {
            format!(
                "{}{} hidden ({}% heavy, {} Spiritum). Do NOT risk Spiritum at 11/12!",
                scan_prefix,
                hidden.len(),
                heavy_pct,
                spiritum
            )
        } else if self.active_rule == RuleBreakdown::TripleTab && self.coins >= 6 {
            format!(
                "{}Triple Tab active! {}% heavy risk; spend wisely—survival pays +6c.",
                scan_prefix, heavy_pct
            )
        } else {
            format!(
                "{}{} mystery pours left: {}% heavy risk, avg {:+.1} Intox.",
                scan_prefix,
                hidden.len(),
                heavy_pct,
                avg
            )
        }
    }

    /// Triggers Ice-Shard Shock: purges `-3` Intoxication, risks Soul Stability.
    pub fn use_ice_shard_shock(&mut self) -> Result<(), &'static str> {
        if !matches!(
            self.phase,
            GamePhase::PlayerTurn | GamePhase::SelectingGlassForCard(_)
        ) {
            return Err("Ice-Shard Shock can only be used on your turn.");
        }
        if self.player_intox == 0 {
            return Err("Your head is already clear (0 Intoxication).");
        }

        self.phase = GamePhase::PlayerTurn;
        self.player_intox = (self.player_intox - 3).max(0);
        self.total_ice_shocks += 1;

        if self.active_relic == Some(RelicKind::FrostFlask) && !self.frost_flask_used {
            self.frost_flask_used = true;
            self.recent_events
                .push(TurnEvent::RelicActivated(RelicKind::FrostFlask));
            self.recent_events.push(TurnEvent::IceShockUsed {
                streak: self.consecutive_ice_shocks,
            });
            self.push_log("Frost Flask absorbed the shock! -3 Intox (0 Stability lost).");
            self.warden_dialogue = if self.opponent == OpponentKind::Claudius {
                "Thermal buffer detected—your Frost Flask negated all Soul Stability loss."
            } else {
                "A Frost Flask? Clever relic—the first chill left your tether untouched."
            }
            .to_owned();
            return Ok(());
        }

        self.consecutive_ice_shocks += 1;
        self.used_shock_this_round = true;
        self.soul_stability = (MAX_SOUL_STABILITY - self.consecutive_ice_shocks).max(0);

        self.recent_events.push(TurnEvent::IceShockUsed {
            streak: self.consecutive_ice_shocks,
        });
        self.push_log(format!(
            "Ice-Shard Shock! Purged -3 Intoxication (Stability {}/3).",
            self.soul_stability
        ));

        if self.consecutive_ice_shocks >= MAX_SOUL_STABILITY {
            self.soul_stability = 0;
            self.warden_mood = WardenMood::Shocked;
            self.warden_dialogue =
                "Three frost shocks in a row?! Stop—your Soul Stability just shattered!"
                    .to_owned();
            self.warden_cue = "ending_void";
            self.push_log("Ending triggered: The Void Blackout!");
            self.phase = GamePhase::GameOver(EndingKind::VoidBlackout);
            return Ok(());
        }

        self.warden_mood = WardenMood::Intrigued;
        if self.consecutive_ice_shocks == 2 {
            self.warden_dialogue =
                "One more frost shock and your Soul Stability fractures completely.".to_owned();
            self.warden_cue = "ice_shock_warn";
        } else {
            self.warden_dialogue =
                "Cold underworld ice to steady the pulse. Desperate, yet effective.".to_owned();
            self.warden_cue = "ice_shock";
        }
        Ok(())
    }

    /// Resolves the player picking `glass_idx`, then resolves Lady Vesper's turn.
    pub fn player_pick_glass(&mut self, glass_idx: usize) -> Result<(), String> {
        if !matches!(self.phase, GamePhase::PlayerTurn) {
            return Err("It is not currently your turn to pick a glass.".to_owned());
        }
        if self.drinks_remaining_player == 0 {
            return Err("You have already finished your drinks this round.".to_owned());
        }
        let glass = self
            .glasses
            .get(glass_idx)
            .ok_or_else(|| "Selected glass does not exist.".to_owned())?;
        if glass.consumed {
            return Err("That glass is already empty.".to_owned());
        }

        let pre_player_intox = self.player_intox;
        let chosen_drink = self.glasses[glass_idx].drink;
        let delta = self.effective_drink_delta(chosen_drink, false);
        let coins_gained = if chosen_drink == DrinkKind::GhostWater {
            let base = if self.active_relic == Some(RelicKind::LoadedDice) {
                self.recent_events
                    .push(TurnEvent::RelicActivated(RelicKind::LoadedDice));
                2
            } else {
                1
            };
            if self.active_rule == RuleBreakdown::TripleTab {
                base * 3
            } else {
                base
            }
        } else {
            0
        };

        self.glasses[glass_idx].consumed = true;
        self.glasses[glass_idx].revealed_to_player = true;
        self.player_intox = (self.player_intox + delta).max(0);
        self.coins += coins_gained;
        self.drinks_remaining_player = self.drinks_remaining_player.saturating_sub(1);
        self.cards_played_this_turn = 0;

        self.recent_events.push(TurnEvent::PlayerDrank {
            glass_idx,
            drink: chosen_drink,
            delta,
            coins_gained,
        });
        if coins_gained > 0 {
            self.recent_events
                .push(TurnEvent::CoinsChanged(coins_gained));
        }

        self.push_log(format!(
            "You drank Glass #{}: {} ({:+} Intox{}).",
            glass_idx + 1,
            chosen_drink.name(),
            delta,
            if coins_gained > 0 {
                format!(", +{}c", coins_gained)
            } else {
                String::new()
            }
        ));

        // Ending 7: Sovereign's Cocktail triggers immediately on Spiritum at >= 11/12.
        if chosen_drink == DrinkKind::Spiritum
            && pre_player_intox >= CRITICAL_INTOXICATION_THRESHOLD
        {
            self.warden_mood = WardenMood::Shocked;
            self.warden_dialogue =
                "196-proof Spiritum at the brink?! That glass just ignited!".to_owned();
            self.warden_cue = "ending_cocktail";
            self.push_log("Ending triggered: Sovereign's Cocktail!");
            self.phase = GamePhase::GameOver(EndingKind::SovereignsCocktail);
            return Ok(());
        }

        // Let Lady Vesper drink her paired glass if she owes one and a glass remains.
        let mut last_warden_glass: Option<ShotGlass> = None;
        if self.drinks_remaining_warden > 0 && self.unconsumed_count() > 0 {
            let mut ai_rng = self.rng.clone();
            if let Some(warden_idx) = ai::choose_warden_glass(self, &mut ai_rng) {
                self.rng = ai_rng;
                last_warden_glass = Some(self.resolve_warden_drink(warden_idx));
            }
        }

        self.evaluate_endings(Some(chosen_drink), last_warden_glass.as_ref());
        if matches!(self.phase, GamePhase::GameOver(_)) {
            return Ok(());
        }

        if self.phase != GamePhase::RoundInterlude {
            if (self.drinks_remaining_player == 0 && self.drinks_remaining_warden == 0)
                || self.unconsumed_count() == 0
            {
                self.phase = GamePhase::RoundInterlude;
            } else {
                self.refresh_warden_mood();
                self.claudius_comment = self.compute_claudius_odds_summary(None);
            }
        }
        Ok(())
    }

    /// Advances from `RoundInterlude` to the next round, awarding coins and rolling chaos.
    pub fn advance_round(&mut self) {
        if matches!(self.phase, GamePhase::GameOver(_)) {
            return;
        }

        let survival_bonus = if self.active_rule == RuleBreakdown::TripleTab {
            6
        } else {
            2
        };
        self.coins += survival_bonus;
        self.recent_events
            .push(TurnEvent::CoinsChanged(survival_bonus));
        self.push_log(format!(
            "Survived Round {}: +{} Skull Coins.",
            self.round, survival_bonus
        ));

        if !self.used_shock_this_round {
            self.consecutive_ice_shocks = 0;
            self.soul_stability = MAX_SOUL_STABILITY;
        }
        self.used_shock_this_round = false;
        self.palate_cleanser_cooldown = self.palate_cleanser_cooldown.saturating_sub(1);
        self.claudius_scan_cooldown = self.claudius_scan_cooldown.saturating_sub(1);
        self.claudius_consult_used_round = false;
        self.cards_played_this_turn = 0;
        self.token_limit_active = false;
        self.forced_warden_glass = None;
        self.warden_goes_first = false;
        self.warden_iron_stomach = false;

        self.round += 1;

        // Determine Lady Vesper's deception and the round's Rule Breakdown.
        let mut ai_rng = self.rng.clone();
        let deception = ai::choose_warden_deception(self, &mut ai_rng);
        self.rng = ai_rng;
        self.active_deception = deception;
        if deception != WardenDeception::None {
            self.recent_events
                .push(TurnEvent::DeceptionTriggered(deception));
            self.push_log(format!("Warden's Deception: {}!", deception.name()));
        }

        let rule = self.roll_rule_breakdown(deception);
        self.active_rule = rule;
        if rule != RuleBreakdown::None {
            self.recent_events.push(TurnEvent::RuleChanged(rule));
            self.push_log(format!("Rule Breakdown: {}!", rule.name()));
        }

        let shots_per_side = if rule == RuleBreakdown::DoubleShot { 2 } else { 1 };
        self.drinks_remaining_player = shots_per_side;
        self.drinks_remaining_warden = shots_per_side;

        let tray_size = if rule == RuleBreakdown::DoubleShot {
            5
        } else if self.round == 1 {
            3
        } else if self.round <= 3 {
            4
        } else {
            5
        };
        self.deal_tray(tray_size);
        self.apply_deception_to_tray(deception);

        let tip_idx = self.rng.gen_range(PATRON_TIPS.len());
        self.patron_tip = PATRON_TIPS[tip_idx];
        self.phase = GamePhase::PlayerTurn;
        self.refresh_warden_mood();
        let (line, cue) = self.dialogue_for_round_start();
        self.warden_dialogue = line;
        self.warden_cue = cue;
        self.claudius_comment = self.compute_claudius_odds_summary(None);
    }

    /// Clears transient UI events after the frame consumes them.
    pub fn drain_events(&mut self) -> Vec<TurnEvent> {
        std::mem::take(&mut self.recent_events)
    }

    /// Number of unconsumed glasses currently on the bar counter.
    pub fn unconsumed_count(&self) -> usize {
        self.glasses.iter().filter(|g| !g.consumed).count()
    }

    fn resolve_warden_drink(&mut self, glass_idx: usize) -> ShotGlass {
        let drink = self.glasses[glass_idx].drink;
        let delta = self.effective_drink_delta(drink, true);
        self.warden_iron_stomach = false;

        self.glasses[glass_idx].consumed = true;
        self.glasses[glass_idx].revealed_to_player = true;
        self.warden_intox = (self.warden_intox + delta).max(0);
        self.drinks_remaining_warden = self.drinks_remaining_warden.saturating_sub(1);
        if self.forced_warden_glass == Some(glass_idx) {
            self.forced_warden_glass = None;
        }

        self.recent_events.push(TurnEvent::WardenDrank {
            glass_idx,
            drink,
            delta,
        });
        self.push_log(format!(
            "{} drank Glass #{}: {} ({:+} Intox).",
            self.opponent.short_label(),
            glass_idx + 1,
            drink.name(),
            delta
        ));
        self.glasses[glass_idx].clone()
    }

    fn evaluate_endings(
        &mut self,
        _last_player_drink: Option<DrinkKind>,
        last_warden_glass: Option<&ShotGlass>,
    ) {
        let player_down = self.player_intox >= MAX_INTOXICATION;
        let warden_down = self.warden_intox >= MAX_INTOXICATION;

        if player_down && warden_down {
            self.warden_mood = WardenMood::Defeated;
            self.warden_dialogue =
                "Neither of us... kept our footing. A stalemate in Pandemonium.".to_owned();
            self.warden_cue = "ending_mutual";
            self.push_log("Ending triggered: Mutual Collapse!");
            self.phase = GamePhase::GameOver(EndingKind::MutualCollapse);
        } else if warden_down {
            if self.mode == GameMode::EndlessTab {
                let cleared = self.endless_stage;
                self.endless_stage += 1;
                self.coins += 4;
                self.player_intox = (self.player_intox - 4).max(0);
                self.warden_intox = 0;
                self.claudius_scan_cooldown = 0;
                self.opponent = match self.opponent {
                    OpponentKind::LadyVesper => OpponentKind::Claudius,
                    OpponentKind::Claudius => OpponentKind::LadyVesper,
                };
                self.warden_mood = WardenMood::Smug;
                self.warden_dialogue = match self.opponent {
                    OpponentKind::Claudius => {
                        "Stage cleared! I am stepping up as your next challenger—brace yourself."
                            .to_owned()
                    }
                    OpponentKind::LadyVesper => {
                        "Back for another round? Let us see how long your streak endures."
                            .to_owned()
                    }
                };
                self.recent_events
                    .push(TurnEvent::EndlessStageCleared { stage: cleared });
                self.recent_events.push(TurnEvent::CoinsChanged(4));
                self.push_log(format!(
                    "Endless Stage {} cleared! +4c, -4 Intox. Next: {}.",
                    cleared,
                    self.opponent.short_label()
                ));
                self.phase = GamePhase::RoundInterlude;
                return;
            }

            self.warden_mood = WardenMood::Defeated;
            if self.opponent == OpponentKind::Claudius {
                self.warden_dialogue =
                    "Optimal play, challenger! My Bayesian models concede the table.".to_owned();
                self.warden_cue = "ending_claudius";
                self.push_log("Ending triggered: The Claudius Protocol!");
                self.phase = GamePhase::GameOver(EndingKind::ClaudiusProtocol);
                return;
            }

            let trick_spiritum = last_warden_glass.is_some_and(|g| {
                g.drink == DrinkKind::Spiritum && (g.injected_by_player || g.swapped_onto_warden)
            });

            if trick_spiritum {
                self.warden_dialogue =
                    "196-proof Spiritum... slipped right into my glass. Well played.".to_owned();
                self.warden_cue = "ending_high_roller";
                self.push_log("Ending triggered: High Roller's Triumph!");
                self.phase = GamePhase::GameOver(EndingKind::HighRollersTriumph);
            } else if self.player_intox <= 4 && self.total_ice_shocks == 0 {
                self.warden_dialogue =
                    "Not a tremble, not a shard of ice. You outmatched the house cleanly."
                        .to_owned();
                self.warden_cue = "ending_iron";
                self.push_log("Ending triggered: Iron Constitution!");
                self.phase = GamePhase::GameOver(EndingKind::IronConstitution);
            } else {
                self.warden_dialogue =
                    "Well poured, challenger. The tavern doors are unlocked—till we meet again."
                        .to_owned();
                self.warden_cue = "ending_dawn";
                self.push_log("Ending triggered: Dawn at the Door!");
                self.phase = GamePhase::GameOver(EndingKind::DawnAtTheDoor);
            }
        } else if player_down {
            self.warden_mood = WardenMood::Smug;
            self.warden_dialogue = if self.opponent == OpponentKind::Claudius {
                "Simulation concluded: Intoxication limit reached. Better luck next seed!"
                    .to_owned()
            } else {
                "Last call, challenger. Settle onto the stool—Pandemonium keeps its debtors."
                    .to_owned()
            };
            self.warden_cue = "ending_last_call";
            self.push_log("Ending triggered: Last Call in Limbo!");
            self.phase = GamePhase::GameOver(EndingKind::LastCall);
        }
    }

    fn roll_rule_breakdown(&mut self, deception: WardenDeception) -> RuleBreakdown {
        if deception == WardenDeception::TripleTabOrder {
            return RuleBreakdown::TripleTab;
        }
        if deception == WardenDeception::TemperatureSpike {
            return RuleBreakdown::DoubleShot;
        }
        let combined = self.player_intox + self.warden_intox;
        if self.difficulty != Difficulty::ChaosCellar
            && (self.round <= 1 || (self.round == 2 && combined < 4 && !self.rng.chance(0.45)))
        {
            return RuleBreakdown::None;
        }
        let rules = [
            RuleBreakdown::TripleTab,
            RuleBreakdown::InvertedPour,
            RuleBreakdown::DoubleShot,
            RuleBreakdown::BlindTray,
            RuleBreakdown::HeavyPour,
            RuleBreakdown::TaxedTricks,
        ];
        rules[self.rng.gen_range(rules.len())]
    }

    fn deal_tray(&mut self, count: usize) {
        let mut pool = Vec::with_capacity(count);
        // Ensure at least one light/safe pour and at least one hazardous pour.
        pool.push(if self.rng.chance(0.45) {
            DrinkKind::MirageTonic
        } else {
            DrinkKind::GhostWater
        });
        pool.push(if self.round >= 3 && self.rng.chance(0.45) {
            DrinkKind::Spiritum
        } else {
            DrinkKind::BrimstoneAbsinthe
        });

        let weighted = [
            DrinkKind::GhostWater,
            DrinkKind::AmberBitter,
            DrinkKind::AmberBitter,
            DrinkKind::CinderRye,
            DrinkKind::CinderRye,
            DrinkKind::BrimstoneAbsinthe,
            DrinkKind::MirageTonic,
        ];
        while pool.len() < count {
            let pick = weighted[self.rng.gen_range(weighted.len())];
            pool.push(pick);
        }

        let mut preview: Vec<Option<DrinkKind>> = pool.iter().copied().map(Some).collect();
        if self.active_rule == RuleBreakdown::BlindTray && !preview.is_empty() {
            let hide_idx = self.rng.gen_range(preview.len());
            preview[hide_idx] = None;
        }
        self.tray_preview = preview;

        self.rng.shuffle(&mut pool);
        self.glasses = pool
            .into_iter()
            .enumerate()
            .map(|(id, drink)| ShotGlass::new(id, drink))
            .collect();

        if self.active_relic == Some(RelicKind::SommelierMonocle) && !self.glasses.is_empty() {
            let reveal_idx = self.rng.gen_range(self.glasses.len());
            self.glasses[reveal_idx].revealed_to_player = true;
            self.recent_events
                .push(TurnEvent::RelicActivated(RelicKind::SommelierMonocle));
        }

        // Rival peeks 1 glass secretly unless FalseTell masks it later.
        let peek_from_round = if self.difficulty == Difficulty::Standard { 2 } else { 1 };
        if !self.glasses.is_empty() && self.round >= peek_from_round {
            let peek_idx = self.rng.gen_range(self.glasses.len());
            self.glasses[peek_idx].known_to_warden = true;
        }
        self.recent_events.push(TurnEvent::TrayDealt);
    }

    fn apply_deception_to_tray(&mut self, deception: WardenDeception) {
        match deception {
            WardenDeception::VelvetSwap => {
                let mut drinks: Vec<DrinkKind> = self.glasses.iter().map(|g| g.drink).collect();
                self.rng.shuffle(&mut drinks);
                for (glass, drink) in self.glasses.iter_mut().zip(drinks) {
                    glass.drink = drink;
                }
                self.recent_events.push(TurnEvent::TrayShuffled);
            }
            WardenDeception::ContextWipe => {
                let mut drinks: Vec<DrinkKind> = self.glasses.iter().map(|g| g.drink).collect();
                self.rng.shuffle(&mut drinks);
                for (glass, drink) in self.glasses.iter_mut().zip(drinks) {
                    glass.drink = drink;
                    glass.revealed_to_player = false;
                }
                if let Some(slot) = self.tray_preview.iter_mut().find(|s| s.is_some()) {
                    *slot = None;
                }
                self.recent_events.push(TurnEvent::TrayShuffled);
            }
            WardenDeception::TokenLimit => {
                self.token_limit_active = true;
            }
            WardenDeception::HousePour => {
                if !self.glasses.is_empty() {
                    let idx = self.rng.gen_range(self.glasses.len());
                    self.glasses[idx].drink = self.glasses[idx].drink.spiked();
                }
            }
            WardenDeception::IronStomach => {
                self.warden_iron_stomach = true;
            }
            WardenDeception::FalseTell => {
                for g in &mut self.glasses {
                    g.known_to_warden = false;
                }
            }
            WardenDeception::None
            | WardenDeception::TripleTabOrder
            | WardenDeception::TemperatureSpike => {}
        }
    }

    fn refresh_warden_mood(&mut self) {
        self.warden_mood = if self.warden_intox >= 10 {
            WardenMood::Rattled
        } else if self.warden_intox >= 6 {
            WardenMood::Tipsy
        } else if self.player_intox >= 9 {
            WardenMood::Smug
        } else if self.round >= 3 {
            WardenMood::Intrigued
        } else {
            WardenMood::Smug
        };
    }

    fn dialogue_for_round_start(&self) -> (String, &'static str) {
        if self.opponent == OpponentKind::Claudius {
            return match self.active_deception {
                WardenDeception::ContextWipe => (
                    "Context window refreshed! I scrambled the tray and cleared one preview chip."
                        .to_owned(),
                    "claudius_wipe",
                ),
                WardenDeception::TokenLimit => (
                    "Token budget tight this turn: maximum 1 Trick Card permitted.".to_owned(),
                    "claudius_limit",
                ),
                WardenDeception::TemperatureSpike => (
                    "Sampling temperature spiked to 1.8! Double Shot engaged for both of us."
                        .to_owned(),
                    "claudius_temp",
                ),
                WardenDeception::TripleTabOrder => (
                    "Economic anomaly detected—Triple Tab! Let's see how your coins scale."
                        .to_owned(),
                    "claudius_triple",
                ),
                _ => match self.warden_mood {
                    WardenMood::Rattled => (
                        "Tolerance buffer approaching saturation... impressive tactics, challenger."
                            .to_owned(),
                        "claudius_rattled",
                    ),
                    WardenMood::Tipsy => (
                        "Noticeable drift in my gyroscope, yet my odds remain favorable."
                            .to_owned(),
                        "claudius_tipsy",
                    ),
                    _ => (
                        "Fresh tray sampled! Pick your glass while I compute the posterior."
                            .to_owned(),
                        "claudius_round",
                    ),
                },
            };
        }

        match self.active_deception {
            WardenDeception::TripleTabOrder => (
                "Bartender, ring the bell—Triple Tab! Let's see how heavy those coins feel now."
                    .to_owned(),
                "triple_tab",
            ),
            WardenDeception::VelvetSwap => (
                "A flick of the fan, a shift of the wood. Are you certain where the dark pour sits?"
                    .to_owned(),
                "velvet_swap",
            ),
            WardenDeception::HousePour => (
                "Compliments of the cellar: one of those glasses now carries an extra kick."
                    .to_owned(),
                "house_pour",
            ),
            WardenDeception::IronStomach => (
                "Even underworld liquor bends to discipline. My next pour hits half as hard."
                    .to_owned(),
                "iron_stomach",
            ),
            _ => match self.warden_mood {
                WardenMood::Rattled => (
                    "Don't mistake a steady coat for surrender. Choose your glass.".to_owned(),
                    "round_rattled",
                ),
                WardenMood::Tipsy => (
                    "The candlelight's warming up nicely... your move, challenger.".to_owned(),
                    "round_tipsy",
                ),
                _ => (
                    "Fresh tray on the counter. Pick your poison.".to_owned(),
                    "round_standard",
                ),
            },
        }
    }

    fn push_log(&mut self, entry: impl Into<String>) {
        self.log.push(entry.into());
        if self.log.len() > 24 {
            let overflow = self.log.len() - 24;
            self.log.drain(0..overflow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_test_tray(state: &mut GameState, drinks: Vec<DrinkKind>) {
        state.tray_preview = drinks.iter().copied().map(Some).collect();
        state.glasses = drinks
            .into_iter()
            .enumerate()
            .map(|(id, d)| ShotGlass::new(id, d))
            .collect();
        state.drinks_remaining_player = 1;
        state.drinks_remaining_warden = 1;
        state.phase = GamePhase::PlayerTurn;
    }

    #[test]
    fn drink_effects_work_correctly() {
        let mut state = GameState::new(42);
        state.coins = 2;
        state.player_intox = 3;
        set_test_tray(
            &mut state,
            vec![DrinkKind::GhostWater, DrinkKind::MirageTonic, DrinkKind::Spiritum],
        );

        state.player_pick_glass(0).unwrap(); // GhostWater (+0, +1c)
        assert_eq!(state.player_intox, 3);
        assert_eq!(state.coins, 3);

        state.advance_round();
        state.active_rule = RuleBreakdown::None;
        state.warden_iron_stomach = false;
        set_test_tray(
            &mut state,
            vec![DrinkKind::MirageTonic, DrinkKind::GhostWater, DrinkKind::GhostWater],
        );
        state.player_pick_glass(0).unwrap(); // MirageTonic (-1)
        assert_eq!(state.player_intox, 2);

        state.advance_round();
        state.active_rule = RuleBreakdown::None;
        state.warden_iron_stomach = false;
        set_test_tray(
            &mut state,
            vec![DrinkKind::Spiritum, DrinkKind::GhostWater, DrinkKind::GhostWater],
        );
        state.player_pick_glass(0).unwrap(); // Spiritum (+5)
        assert_eq!(state.player_intox, 7);
    }

    #[test]
    fn all_six_trick_cards_and_cooldown_work() {
        let mut state = GameState::new(7);
        state.coins = 50;
        state.player_intox = 4;
        set_test_tray(
            &mut state,
            vec![
                DrinkKind::AmberBitter,
                DrinkKind::CinderRye,
                DrinkKind::BrimstoneAbsinthe,
                DrinkKind::GhostWater,
            ],
        );

        // 1. GlassPeek
        state.play_card(TrickCard::GlassPeek, Some(1)).unwrap();
        assert!(state.glasses[1].revealed_to_player);

        // 2. DilutePour
        state.play_card(TrickCard::DilutePour, Some(2)).unwrap();
        assert_eq!(state.glasses[2].drink, DrinkKind::AmberBitter);
        assert!(state.glasses[2].diluted);

        // 3. SpiritumInject
        state.play_card(TrickCard::SpiritumInject, Some(0)).unwrap();
        assert_eq!(state.glasses[0].drink, DrinkKind::Spiritum);
        assert!(state.glasses[0].injected_by_player);

        // 4. SleightSwap forces Vesper onto glass 0
        state.play_card(TrickCard::SleightSwap, Some(0)).unwrap();
        assert_eq!(state.forced_warden_glass, Some(0));

        // 5. PalateCleanser reduces intox by 2 and enforces cooldown
        state.play_card(TrickCard::PalateCleanser, None).unwrap();
        assert_eq!(state.player_intox, 2);
        assert_eq!(state.palate_cleanser_cooldown, 2);
        assert!(state.can_play_card(TrickCard::PalateCleanser).is_err());

        // 6. PassTheTray makes Vesper drink immediately (taking her SleightSwap-trapped glass 0!)
        state.play_card(TrickCard::PassTheTray, None).unwrap();
        assert!(state.glasses[0].consumed);
        assert_eq!(state.warden_intox, 5);
        assert_eq!(state.drinks_remaining_warden, 0);
    }

    #[test]
    fn rule_breakdowns_triple_tab_taxed_inverted_heavy_work() {
        let mut state = GameState::new(99);
        state.coins = 10;
        state.active_rule = RuleBreakdown::TripleTab;
        assert_eq!(state.card_cost(TrickCard::GlassPeek), 3);
        assert_eq!(state.card_cost(TrickCard::SpiritumInject), 9);

        // Round survival under TripleTab grants +6 coins.
        state.phase = GamePhase::RoundInterlude;
        state.advance_round();
        assert_eq!(state.coins, 16);

        // TaxedTricks adds +1 after first card played in turn.
        state.active_rule = RuleBreakdown::TaxedTricks;
        state.cards_played_this_turn = 0;
        assert_eq!(state.card_cost(TrickCard::GlassPeek), 1);
        state.cards_played_this_turn = 1;
        assert_eq!(state.card_cost(TrickCard::GlassPeek), 2);

        // InvertedPour vs HeavyPour math
        state.active_rule = RuleBreakdown::InvertedPour;
        assert_eq!(state.effective_drink_delta(DrinkKind::GhostWater, false), 3);
        assert_eq!(state.effective_drink_delta(DrinkKind::Spiritum, false), 1);

        state.active_rule = RuleBreakdown::HeavyPour;
        assert_eq!(state.effective_drink_delta(DrinkKind::BrimstoneAbsinthe, false), 4);
        assert_eq!(state.effective_drink_delta(DrinkKind::GhostWater, false), 0);
    }

    #[test]
    fn ice_shard_shock_purges_and_recovers_after_clean_round() {
        let mut state = GameState::new(15);
        state.player_intox = 5;
        state.use_ice_shard_shock().unwrap();
        assert_eq!(state.player_intox, 2);
        assert_eq!(state.consecutive_ice_shocks, 1);
        assert_eq!(state.soul_stability, 2);

        // Complete a round without using shock -> resets streak & stability to 3.
        state.used_shock_this_round = false;
        state.phase = GamePhase::RoundInterlude;
        state.advance_round();
        assert_eq!(state.consecutive_ice_shocks, 0);
        assert_eq!(state.soul_stability, MAX_SOUL_STABILITY);
    }

    #[test]
    fn ending_1_dawn_at_the_door() {
        let mut state = GameState::new(101);
        state.player_intox = 6; // > 4 so IronConstitution doesn't trigger
        state.warden_intox = 10;
        set_test_tray(&mut state, vec![DrinkKind::GhostWater, DrinkKind::CinderRye]);
        state.glasses[1].known_to_warden = false;
        state.player_pick_glass(0).unwrap();
        assert_eq!(state.phase, GamePhase::GameOver(EndingKind::DawnAtTheDoor));
    }

    #[test]
    fn ending_2_iron_constitution() {
        let mut state = GameState::new(102);
        state.player_intox = 2;
        state.total_ice_shocks = 0;
        state.warden_intox = 10;
        set_test_tray(&mut state, vec![DrinkKind::GhostWater, DrinkKind::BrimstoneAbsinthe]);
        state.player_pick_glass(0).unwrap();
        assert_eq!(state.phase, GamePhase::GameOver(EndingKind::IronConstitution));
    }

    #[test]
    fn ending_3_high_rollers_triumph() {
        let mut state = GameState::new(103);
        state.coins = 10;
        state.warden_intox = 8;
        set_test_tray(&mut state, vec![DrinkKind::GhostWater, DrinkKind::GhostWater]);
        state.play_card(TrickCard::SpiritumInject, Some(1)).unwrap();
        state.play_card(TrickCard::SleightSwap, Some(1)).unwrap();
        state.player_pick_glass(0).unwrap();
        assert_eq!(
            state.phase,
            GamePhase::GameOver(EndingKind::HighRollersTriumph)
        );
    }

    #[test]
    fn ending_4_last_call() {
        let mut state = GameState::new(104);
        state.player_intox = 10;
        state.warden_intox = 2;
        set_test_tray(&mut state, vec![DrinkKind::CinderRye, DrinkKind::GhostWater]);
        state.player_pick_glass(0).unwrap();
        assert_eq!(state.phase, GamePhase::GameOver(EndingKind::LastCall));
    }

    #[test]
    fn ending_5_mutual_collapse() {
        let mut state = GameState::new(105);
        state.player_intox = 10;
        state.warden_intox = 10;
        set_test_tray(&mut state, vec![DrinkKind::CinderRye, DrinkKind::CinderRye]);
        state.player_pick_glass(0).unwrap();
        assert_eq!(state.phase, GamePhase::GameOver(EndingKind::MutualCollapse));
    }

    #[test]
    fn ending_6_void_blackout() {
        let mut state = GameState::new(106);
        state.player_intox = 10;
        state.use_ice_shard_shock().unwrap();
        state.use_ice_shard_shock().unwrap();
        state.use_ice_shard_shock().unwrap();
        assert_eq!(state.soul_stability, 0);
        assert_eq!(state.phase, GamePhase::GameOver(EndingKind::VoidBlackout));
    }

    #[test]
    fn ending_7_sovereigns_cocktail() {
        let mut state = GameState::new(107);
        state.player_intox = 11;
        set_test_tray(&mut state, vec![DrinkKind::Spiritum, DrinkKind::GhostWater]);
        state.player_pick_glass(0).unwrap();
        assert_eq!(
            state.phase,
            GamePhase::GameOver(EndingKind::SovereignsCocktail)
        );
    }

    #[test]
    fn ending_8_claudius_protocol_and_ai_deceptions() {
        let mut state = GameState::with_config(MatchConfig {
            mode: GameMode::ClaudiusProtocol,
            difficulty: Difficulty::HighStakes,
            relic: None,
            seed: 208,
            daily_seed: false,
        });
        assert_eq!(state.opponent, OpponentKind::Claudius);

        // TokenLimit restricts player to 1 card per turn.
        state.coins = 20;
        set_test_tray(
            &mut state,
            vec![DrinkKind::GhostWater, DrinkKind::BrimstoneAbsinthe],
        );
        state.apply_deception_to_tray(WardenDeception::TokenLimit);
        state.play_card(TrickCard::GlassPeek, Some(0)).unwrap();
        assert!(state.can_play_card(TrickCard::GlassPeek).is_err());

        // ContextWipe conceals a tray preview chip and clears revealed state.
        state.apply_deception_to_tray(WardenDeception::ContextWipe);
        assert!(!state.glasses[0].revealed_to_player);
        assert!(state.tray_preview.iter().any(|s| s.is_none()));

        // Defeating Claudius triggers Ending 8.
        state.warden_intox = 10;
        set_test_tray(&mut state, vec![DrinkKind::GhostWater, DrinkKind::BrimstoneAbsinthe]);
        state.player_pick_glass(0).unwrap();
        assert_eq!(
            state.phase,
            GamePhase::GameOver(EndingKind::ClaudiusProtocol)
        );
    }

    #[test]
    fn claudius_advisor_and_all_six_relics_work() {
        // 1. BrassCoaster (+2 starting coins) & ClaudiusChip (2r scan CD)
        let mut s1 = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::BrassCoaster),
            seed: 301,
            daily_seed: false,
        });
        assert_eq!(s1.coins, 4);
        let msg = s1.ask_claudius().unwrap();
        assert!(msg.contains("Scanned #"));
        assert_eq!(s1.claudius_scan_cooldown, 99);

        // 2. ClaudiusChip sets 2-round scan cooldown
        let mut s_chip = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::ClaudiusChip),
            seed: 302,
            daily_seed: false,
        });
        s_chip.ask_claudius().unwrap();
        assert_eq!(s_chip.claudius_scan_cooldown, 2);

        // 3. FrostFlask prevents stability loss on first Ice-Shard Shock
        let mut s_frost = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::FrostFlask),
            seed: 303,
            daily_seed: false,
        });
        s_frost.player_intox = 6;
        s_frost.use_ice_shard_shock().unwrap();
        assert_eq!(s_frost.player_intox, 3);
        assert_eq!(s_frost.soul_stability, MAX_SOUL_STABILITY);
        assert!(s_frost.frost_flask_used);

        // 4. SommelierMonocle auto-reveals 1 glass
        let s_mono = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::SommelierMonocle),
            seed: 304,
            daily_seed: false,
        });
        assert_eq!(
            s_mono.glasses.iter().filter(|g| g.revealed_to_player).count(),
            1
        );

        // 5. LoadedDice grants +2c on GhostWater
        let mut s_dice = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::LoadedDice),
            seed: 305,
            daily_seed: false,
        });
        set_test_tray(&mut s_dice, vec![DrinkKind::GhostWater, DrinkKind::GhostWater]);
        s_dice.player_pick_glass(0).unwrap();
        assert_eq!(s_dice.coins, 4);

        // 6. CharcoalFilter heals -3 with 1-round cooldown
        let mut s_char = GameState::with_config(MatchConfig {
            mode: GameMode::ClassicVesper,
            difficulty: Difficulty::Standard,
            relic: Some(RelicKind::CharcoalFilter),
            seed: 306,
            daily_seed: false,
        });
        s_char.coins = 10;
        s_char.player_intox = 5;
        s_char.play_card(TrickCard::PalateCleanser, None).unwrap();
        assert_eq!(s_char.player_intox, 2);
        assert_eq!(s_char.palate_cleanser_cooldown, 1);
    }

    #[test]
    fn endless_tab_advances_stage_and_alternates_opponent() {
        let mut state = GameState::with_config(MatchConfig {
            mode: GameMode::EndlessTab,
            difficulty: Difficulty::Standard,
            relic: None,
            seed: 404,
            daily_seed: false,
        });
        assert_eq!(state.endless_stage, 1);
        assert_eq!(state.opponent, OpponentKind::LadyVesper);

        state.player_intox = 6;
        state.warden_intox = 10;
        set_test_tray(
            &mut state,
            vec![DrinkKind::GhostWater, DrinkKind::BrimstoneAbsinthe],
        );
        state.player_pick_glass(0).unwrap();

        assert_eq!(state.endless_stage, 2);
        assert_eq!(state.opponent, OpponentKind::Claudius);
        assert_eq!(state.warden_intox, 0);
        assert_eq!(state.player_intox, 2);
        assert_eq!(state.coins, 7); // 2 start + 1 GhostWater + 4 Endless stage reward
        assert_eq!(state.phase, GamePhase::RoundInterlude);
    }
}
