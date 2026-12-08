use crate::game::engine::GameState;
use crate::game::rng::GameRng;
use crate::game::types::{Difficulty, OpponentKind, RuleBreakdown, WardenDeception};

/// Selects which unconsumed shot glass the rival (Lady Vesper or Claudius) drinks from.
///
/// If the player armed `SleightSwap` on an unconsumed glass, the rival MUST drink
/// that marked glass. Otherwise they prefer any glass they already peeked
/// (`known_to_warden`) with the lowest effective intoxication delta.
pub fn choose_warden_glass(state: &GameState, rng: &mut GameRng) -> Option<usize> {
    if let Some(forced_idx) = state.forced_warden_glass {
        if state
            .glasses
            .get(forced_idx)
            .is_some_and(|g| !g.consumed)
        {
            return Some(forced_idx);
        }
    }

    let available: Vec<usize> = state
        .glasses
        .iter()
        .enumerate()
        .filter(|(_, g)| !g.consumed)
        .map(|(i, _)| i)
        .collect();

    if available.is_empty() {
        return None;
    }

    let known: Vec<(usize, i32)> = available
        .iter()
        .copied()
        .filter(|&i| state.glasses[i].known_to_warden)
        .map(|i| (i, state.effective_drink_delta(state.glasses[i].drink, true)))
        .collect();

    if !known.is_empty() {
        let min_delta = known.iter().map(|(_, d)| *d).min().unwrap_or(0);
        let best: Vec<usize> = known
            .into_iter()
            .filter(|(_, d)| *d == min_delta)
            .map(|(i, _)| i)
            .collect();
        return Some(best[rng.gen_range(best.len())]);
    }

    Some(available[rng.gen_range(available.len())])
}

/// Chooses the opponent's asymmetric deception for the upcoming round.
pub fn choose_warden_deception(state: &GameState, rng: &mut GameRng) -> WardenDeception {
    if state.round <= 1 && state.difficulty != Difficulty::ChaosCellar {
        return WardenDeception::None;
    }

    // Punish hoarding Skull Coins with Triple Tab Order, mirroring the core tension.
    let coin_threshold = match state.difficulty {
        Difficulty::Standard => 5,
        Difficulty::HighStakes => 4,
        Difficulty::ChaosCellar => 3,
    };
    if state.coins >= coin_threshold
        && state.active_rule != RuleBreakdown::TripleTab
        && rng.chance(0.65)
    {
        return WardenDeception::TripleTabOrder;
    }

    let base_chance = match state.difficulty {
        Difficulty::Standard => 0.35,
        Difficulty::HighStakes => 0.55,
        Difficulty::ChaosCellar => 0.78,
    };
    let deception_chance = (base_chance + state.round as f32 * 0.08).min(0.92);
    if !rng.chance(deception_chance) {
        return WardenDeception::None;
    }

    match state.opponent {
        OpponentKind::LadyVesper => {
            let pool = [
                WardenDeception::VelvetSwap,
                WardenDeception::HousePour,
                WardenDeception::IronStomach,
                WardenDeception::TripleTabOrder,
                WardenDeception::FalseTell,
            ];
            pool[rng.gen_range(pool.len())]
        }
        OpponentKind::Claudius => {
            let pool = [
                WardenDeception::ContextWipe,
                WardenDeception::TokenLimit,
                WardenDeception::TemperatureSpike,
                WardenDeception::TripleTabOrder,
                WardenDeception::IronStomach,
            ];
            pool[rng.gen_range(pool.len())]
        }
    }
}
