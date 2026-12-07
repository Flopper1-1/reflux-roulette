use crate::game::engine::GameState;
use crate::game::rng::GameRng;
use crate::game::types::{RuleBreakdown, WardenDeception};

/// Selects which unconsumed shot glass Lady Vesper drinks from.
///
/// If the player armed `SleightSwap` on an unconsumed glass, Vesper is forced
/// to drink that marked glass. Otherwise she prefers any glass she already
/// peeked (`known_to_warden`) with the lowest effective intoxication delta.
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

/// Chooses Lady Vesper's asymmetric deception for the upcoming round.
pub fn choose_warden_deception(state: &GameState, rng: &mut GameRng) -> WardenDeception {
    if state.round <= 1 {
        return WardenDeception::None;
    }

    // Punish hoarding Skull Coins with Triple Tab Order, mirroring the core tension.
    if state.coins >= 5
        && state.active_rule != RuleBreakdown::TripleTab
        && rng.chance(0.65)
    {
        return WardenDeception::TripleTabOrder;
    }

    let deception_chance = (0.35 + state.round as f32 * 0.08).min(0.85);
    if !rng.chance(deception_chance) {
        return WardenDeception::None;
    }

    let pool = [
        WardenDeception::VelvetSwap,
        WardenDeception::HousePour,
        WardenDeception::IronStomach,
        WardenDeception::TripleTabOrder,
        WardenDeception::FalseTell,
    ];
    pool[rng.gen_range(pool.len())]
}
