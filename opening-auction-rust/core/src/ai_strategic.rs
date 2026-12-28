//! Política Hard v2: evaluación bilateral y búsqueda de esperanza de victoria.
//! No consulta las pujas secretas ni el orden futuro del mazo; las simulaciones
//! usan copias del estado, semillas privadas y las transiciones del motor.
use super::*;

type Target = (Option<usize>, Option<usize>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Manual(usize, Option<Target>),
    Nanami,
}

fn remaining(game: &Game) -> i64 {
    game.openings.len().saturating_sub(game.index + 1) as i64
}

fn slots(game: &Game, pid: usize) -> i64 {
    (max_items_for(game, pid) - slot_items_before(game, pid, game.results.len())).max(0)
}

fn money(game: &Game, pid: usize) -> i64 {
    saldo_before(game, pid, game.results.len()).max(0)
}

fn live_cards(game: &Game, pid: usize) -> Vec<CollectionEntry> {
    collection_entries(game, pid).into_iter().filter(|e| !e.result.destroyed).collect()
}

// Expected price from completed PUBLIC sales, with a prior for short games.
fn expected_price(game: &Game) -> f64 {
    let prior = (game.starting_money as f64 / game.max_items.max(1) as f64).max(1.0);
    let mut total = prior * 3.0;
    let mut n = 3.0;
    for r in game.results.iter().take(game.index + 1) {
        if let Some(price) = r.price.filter(|p| *p > 0) {
            total += price as f64;
            n += 1.0;
        }
    }
    (total / n).max(1.0)
}

fn effective_horizon(game: &Game) -> f64 {
    let supply = remaining(game);
    let capacity = slots(game, 0) + slots(game, 1);
    // Even when both boards are full there may be a final abilities phase.
    supply.min(capacity.saturating_mul(2)).min(8) as f64
}

fn final_margin(data: &GameData, game: &Game, pid: usize) -> i64 {
    let mut g = game.clone();
    let a = points_for_player(data, &mut g, 0);
    let b = points_for_player(data, &mut g, 1);
    if pid == 0 { a - b } else { b - a }
}

fn terminal_value(margin: i64) -> f64 {
    if margin > 0 { 1.0 } else if margin < 0 { 0.0 } else { 0.5 }
}

fn advantage_value(margin: f64, uncertainty: f64) -> f64 {
    0.5 + 0.5 * margin / (margin.abs() + uncertainty.max(0.5))
}

fn ability_potential(
    data: &GameData, game: &Game, state: &AbilityState, pid: usize,
    p: &PendingAbility, allies: usize, enemies: usize, horizon: f64,
) -> f64 {
    if !has_live_source(game, pid, &p.id) { return 0.0; }
    let effect = p.effect.as_str();
    let category = data.effect_info.get(effect).and_then(|i| i.category.as_deref()).unwrap_or("");
    let cost = pending_mana_cost(data, game, state, pid, p).max(0) as f64;
    let mana = game.mana[pid].max(0) as f64;
    let affordability = if state.is_unlimited[pid] || mana >= cost { 1.0 }
        else if horizon > 0.0 && cost <= game.max_mana[pid].max(0) as f64 { 0.25 }
        else { 0.0 };
    let param = |name: &str, fallback: i64| p.params.get(name).copied().unwrap_or(fallback).max(0) as f64;
    let power = match effect {
        "win-current-auction" => if horizon > 0.0 && slots(game, pid) > 0 { 4.5 } else { 0.0 },
        "extend-slots" | "expand-team-slot" => if horizon > 0.0 && money(game, pid) > 0 { 2.8 } else { 0.0 },
        "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed" | "clean-destroyed" => {
            if game.results.iter().any(|r| r.destroyed && r.destroyed_owner == Some(pid))
                || game.invoked[pid].iter().any(|r| r.destroyed) { 3.0 } else { 0.0 }
        }
        "steal-mana" => (game.mana[1-pid].max(0) as f64).min(3.0),
        "bankai" | "double-stars" | "titan-form" | "transform-five" => 2.6,
        "peek-next" | "ulquiorra-peek" | "reroll-current" => if horizon > 0.0 { 0.7 } else { 0.0 },
        _ => match category {
            "attack" => if enemies > 0 { param("damage", 3).clamp(1.0, 6.0) } else if horizon > 0.0 { 0.9 } else { 0.0 },
            "control" => if enemies > 0 { 3.5 } else if horizon > 0.0 { 0.8 } else { 0.0 },
            "defense" => if allies > 0 && (enemies > 0 || horizon > 0.0) { 1.7 } else { 0.0 },
            "summon" => 2.7,
            _ => 1.7,
        }
    };
    let repeat = if p.limit == "oncePerGame" { 1.0 } else { 1.0 + horizon.min(4.0) * 0.12 };
    let silence = if state.silenced[pid] { 0.30 } else { 1.0 };
    // Not the value of the effect itself: the option to use it later.
    power * affordability * repeat * silence * 0.40 / (1.0 + 0.10 * cost)
}

fn side_value(data: &GameData, game: &Game, state: &AbilityState, pid: usize, price: f64, horizon: f64) -> f64 {
    let cards = live_cards(game, pid);
    let enemy_count = live_cards(game, 1 - pid).len();
    let free = slots(game, pid) as f64;
    let funds = money(game, pid) as f64;
    let opportunities = free.min(remaining(game) as f64);
    // Empty slots are valuable only when there are offers AND resources left.
    // Fractional funding avoids discontinuities at arbitrary fixed reserves.
    let funded = opportunities.min(funds / price);
    let excess = (funds - funded * price).max(0.0);
    let mut value = raw_points(data, game, pid) as f64
        + funded * 3.6
        + if opportunities > 0.0 { (excess / price).min(opportunities) * 0.30 } else { 0.0 };
    if horizon > 0.0 && state.active_infinite[pid] && free > 0.0 { value += 2.8; }
    if horizon > 0.0 && state.active_double[pid] && free > 0.0 { value += 2.5; }
    if horizon > 0.0 && free > 0.0 {
        value += state.discount_next[pid].max(0) as f64 / price * 0.8;
        value += state.bonus_next[pid].max(0) as f64 * 0.7;
        value -= state.next_purchase_star_penalty[pid].max(0) as f64 * 0.7;
    }
    let pending: Vec<_> = state.pending[pid].iter()
        .filter(|p| has_live_source(game, pid, &p.id))
        .collect();
    let mut potentials: Vec<_> = pending.iter()
        .map(|p| ability_potential(data, game, state, pid, p, cards.len(), enemy_count, horizon))
        .collect();
    potentials.sort_by(|a, b| b.total_cmp(a));
    // Discount redundant abilities competing for the same mana.
    for (i, v) in potentials.into_iter().enumerate() {
        value += v / (1.0 + i as f64 * 0.25);
    }
    let mana = game.mana[pid].max(0) as f64;
    let mana_demand = pending.iter().map(|p| pending_mana_cost(data, game, state, pid, p).max(0) as f64).sum::<f64>();
    if horizon > 0.0 || !pending.is_empty() {
        value += mana.min(mana_demand + horizon * 0.8) * (0.18 + horizon.min(4.0) * 0.08);
        value += (mana - mana_demand - horizon * 0.8).max(0.0).min(4.0) * 0.05;
    }
    let threat = enemy_count > 0 || horizon > 0.0;
    for e in cards {
        let c = &e.opening;
        let r = &e.result;
        if threat {
            let protected = r.protected || state.protected_ids.get(pid).map_or(false, |ids| ids.contains(&c.id_string()));
            if r.shield { value += 0.6; }
            if protected || is_untargetable(data, c, r) || is_immortal(data, c, r) { value += 0.65; }
            if r.poisoned { value -= 0.7; }
            if r.burn_turns > 0 { value -= 0.45; }
        }
        if let Some(ab) = ability_for(data, c, None) {
            // Recurring effects already triggered this round are valued only
            // for the estimated future rounds, not counted a second time.
            let param = |key: &str, default: i64| ab.params.get(key).copied().unwrap_or(default).max(0) as f64;
            value += match ab.effect.as_str() {
                "income-per-round-end" => horizon * param("euros", 1) / price * 0.8,
                "rent-per-round" => horizon * param("amount", 1) / price * 1.35,
                "point-per-round-end" => horizon * param("points", 1) * 0.85,
                "mana-regen-turn" => horizon * game.max_mana[pid].max(0).min(6) as f64 * 0.18,
                "max-mana-per-round" | "senku-mana-round" => horizon * 0.28,
                "izuku-coin" => horizon * 0.5,
                "leftover-to-points" => (funds - funded * price).max(0.0) * param("perEuro", 1),
                "conditional-double-sakura" | "conditional-double-mihawk" | "conditional-double-chrollo" | "exodia-pair" => horizon.min(3.0) * 0.18,
                _ => 0.0,
            };
        }
    }
    value
}

fn evaluate(data: &GameData, game: &Game, state: &AbilityState, pid: usize) -> f64 {
    if let Some(winner) = game.instant_winner {
        return if winner == pid { 1.0 } else { 0.0 };
    }
    if game.finished && state.turn_passed.iter().all(|p| *p) {
        return terminal_value(final_margin(data, game, pid));
    }
    let horizon = effective_horizon(game);
    let price = expected_price(game);
    let a = side_value(data, game, state, pid, price, horizon);
    let b = side_value(data, game, state, 1 - pid, price, horizon);
    let uncertainty = 1.8 + horizon.sqrt() * 1.8;
    advantage_value(a - b, uncertainty)
}

// Undo snapshots are not part of gameplay. Avoid recursively cloning them at
// each node; keep every gameplay field, including pending copies and history.
fn light_state(s: &AbilityState) -> AbilityState {
    AbilityState {
        pending: s.pending.clone(), silenced: s.silenced,
        manual_cost_plus: s.manual_cost_plus,
        next_purchase_star_penalty: s.next_purchase_star_penalty,
        peek_next: s.peek_next, discount_next: s.discount_next,
        bonus_next: s.bonus_next, bonus_next_label: s.bonus_next_label.clone(),
        refund_next: s.refund_next, turn_round: s.turn_round, turn_active: s.turn_active,
        is_unlimited: s.is_unlimited, protected_ids: s.protected_ids.clone(),
        negated_manual_ids: s.negated_manual_ids.clone(), active_infinite: s.active_infinite,
        active_double: s.active_double, negate_armed: s.negate_armed,
        ulquiorra_peek: s.ulquiorra_peek, history: s.history.clone(),
        auto_targeting: s.auto_targeting.clone(), turn_passed: s.turn_passed,
        zona_pending: s.zona_pending, perfect_copy_armed: s.perfect_copy_armed,
        perfect_copy_queue: s.perfect_copy_queue.clone(), js_target_policy: s.js_target_policy,
        ..Default::default()
    }
}

fn scenario(game: &Game, state: &AbilityState, pid: usize, seed: u64) -> (Game, AbilityState, XorShift) {
    let mut g = game.clone();
    let mut x = XorShift(seed.max(1));
    // Never use the actual unseen order. Canonicalizing first makes the
    // sampling invariant under permutations of hidden future cards.
    let start = (g.index + 1 + if state.peek_next[pid] { 1 } else { 0 }).min(g.openings.len());
    let mut tail = g.openings[start..].to_vec();
    tail.sort_by_key(|card| card.id_string());
    let mut shuffle_rng = || x.next_f64();
    let shuffled = shuffle(&tail, &mut shuffle_rng);
    g.openings[start..].clone_from_slice(&shuffled);
    (g, light_state(state), x)
}

fn sample_seed(seed: u64, i: usize) -> u64 {
    (seed ^ (i as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)).max(1)
}

fn targets(data: &GameData, game: &Game, state: &AbilityState, t: &Targeting, pid: usize) -> Vec<Target> {
    let mut out = Vec::new();
    for owner in 0..2 {
        // The resolver for invoked cards uses this owner internally.
        let inv_owner = if matches!(t.effect.as_str(), "revive-own-destroyed" | "alluka-trade-revive") { pid } else { 1-pid };
        for (i, r) in game.results.iter().enumerate() {
            if r.winner != Some(owner) && r.destroyed_owner != Some(owner) { continue; }
            if card_targetable_by_taunt(data, game, state, t, owner, Some(i), None) {
                out.push((target_score(data, game, state, owner, Some(i), None, pid), (Some(i), None)));
            }
        }
        if owner == inv_owner {
            for j in 0..game.invoked[owner].len() {
                if card_targetable_by_taunt(data, game, state, t, owner, None, Some(j)) {
                    out.push((target_score(data, game, state, owner, None, Some(j), pid), (None, Some(j))));
                }
            }
        }
    }
    out.sort_by(|a,b| b.0.cmp(&a.0));
    out.into_iter().take(12).map(|(_, t)| t).collect()
}

fn finish_target(data: &GameData, game: &mut Game, state: &mut AbilityState, mut t: Targeting,
                 first: Option<Target>, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let mut choice = first;
    for _ in 0..16 {
        let Some((slot, invoked)) = choice.take().or_else(|| {
            // Subsequent picks are re-evaluated in the new state (not a stale index).
            targets(data, game, state, &t, pid).into_iter().next()
        }) else { return false; };
        let res = match (slot, invoked) {
            (Some(i), None) => resolve_target(data, game, state, &mut t, i, rng),
            (None, Some(i)) => resolve_invoked_target_mut(data, game, state, &mut t, i, rng),
            _ => return false,
        };
        match res {
            Ok(ResolveOutcome::Done) => return true,
            Ok(ResolveOutcome::KeepTargeting) => {}
            Err(_) => return false,
        }
    }
    false
}

fn apply(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize,
         action: Action, rng: &mut dyn FnMut() -> f64) -> bool {
    let ok = match action {
        Action::Nanami => discard_nanami(data, game, state, pid, rng).is_some(),
        Action::Manual(pos, choice) => match activate_manual_ability(data, game, state, pid, pos, rng) {
            Ok(ActivationOutcome::Direct) => true,
            Ok(ActivationOutcome::NeedsTargeting(t)) => finish_target(data, game, state, t, choice, pid, rng),
            Err(_) => false,
        },
    };
    if ok {
        resolve_auto_targeting(data, game, state, pid, rng);
    }
    ok
}


fn apply_live(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize,
              action: Action, rng: &mut dyn FnMut() -> f64) -> bool {
    // Target resolution may fail after activation has spent mana. Commit
    // only complete legal actions, including multi-target abilities.
    let before_game = game.clone();
    let before_state = state.clone();
    let ok = match action {
        Action::Nanami => discard_nanami(data, game, state, pid, rng).is_some(),
        Action::Manual(pos, choice) => match activate_manual_ability(data, game, state, pid, pos, rng) {
            Ok(ActivationOutcome::Direct) => true,
            Ok(ActivationOutcome::NeedsTargeting(t)) => finish_target(data, game, state, t, choice, pid, rng),
            Err(_) => false,
        },
    };
    if ok {
        auto_targets(data, game, state, pid, rng);
    } else {
        *game = before_game;
        *state = before_state;
    }
    ok
}

pub(super) fn auto_targets(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let mut acted = false;
    for _ in 0..16 {
        let Some(t) = state.auto_targeting.clone().filter(|t| t.pid == pid) else { break; };
        let seed = search_seed(game, state, pid);
        let mut best = None;
        let mut best_score = f64::NEG_INFINITY;
        for target in targets(data, game, state, &t, pid) {
            let mut score = 0.0;
            let mut valid = 0;
            for i in 0..2 {
                let (mut g, mut st, mut x) = scenario(game, state, pid, sample_seed(seed, i));
                st.auto_targeting.take();
                let mut sim_rng = || x.next_f64();
                if finish_target(data, &mut g, &mut st, t.clone(), Some(target), pid, &mut sim_rng) {
                    score += evaluate(data, &g, &st, pid);
                    valid += 1;
                }
            }
            if valid == 2 && score > best_score { best = Some(target); best_score = score; }
        }
        let Some(target) = best else {
            // Preserve the established fallback for rare target formats.
            return resolve_auto_targeting(data, game, state, pid, rng) || acted;
        };
        let before_g = game.clone();
        let before_s = state.clone();
        state.auto_targeting.take();
        if !finish_target(data, game, state, t, Some(target), pid, rng) {
            *game = before_g;
            *state = before_s;
            break;
        }
        acted = true;
    }
    acted
}

fn candidates(data: &GameData, game: &Game, state: &AbilityState, pid: usize,
              seed: u64, limit: usize) -> Vec<Action> {
    let mut out = Vec::new();
    let resolved = game.results.get(game.index).map(is_resolved).unwrap_or(false);
    if can_use_ability_now(game, state, pid, "discard-nanami") && has_live_source(game, pid, "133704") {
        out.push(Action::Nanami);
    }
    for (pos, p) in state.pending[pid].iter().enumerate() {
        if out.len() >= limit { break; }
        if !resolved && !BID_EFFECTS.contains(&p.effect.as_str()) { continue; }
        if !has_live_source(game, pid, &p.id) || !can_use_ability_now(game, state, pid, &p.effect) { continue; }
        if !state.is_unlimited[pid] && pending_mana_cost(data, game, state, pid, p) > game.mana[pid] { continue; }
        let (mut g, mut st, mut x) = scenario(game, state, pid, seed);
        let mut rng = || x.next_f64();
        match activate_manual_ability(data, &mut g, &mut st, pid, pos, &mut rng) {
            Ok(ActivationOutcome::Direct) => out.push(Action::Manual(pos, None)),
            Ok(ActivationOutcome::NeedsTargeting(t)) => {
                for target in targets(data, &g, &st, &t, pid) {
                    if out.len() >= limit { break; }
                    out.push(Action::Manual(pos, Some(target)));
                }
            }
            Err(_) => {}
        }
    }
    out
}

// Single-ply best response inside a rollout. Every legal transition is
// attempted on a copy; keeping resources is always a candidate.
fn quick_response(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, seed: u64) {
    let baseline = evaluate(data, game, state, pid);
    let mut best = baseline + 0.001;
    let mut chosen = None;
    for action in candidates(data, game, state, pid, seed, 10) {
        let mut g = game.clone();
        let mut st = light_state(state);
        let mut x = XorShift(seed.max(1));
        let mut rng = || x.next_f64();
        if !apply(data, &mut g, &mut st, pid, action, &mut rng) { continue; }
        let score = evaluate(data, &g, &st, pid);
        if score > best {
            best = score;
            chosen = Some((g, st));
        }
    }
    if let Some((g, st)) = chosen { *game = g; *state = st; }
}

fn close_phase(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, seed: u64, follow_up: bool) {
    if game.instant_winner.is_some() { return; }
    let mut x = XorShift(seed.max(1));
    let mut rng = || x.next_f64();
    let round = game.index;
    if state.turn_active == pid && !state.turn_passed[pid] {
        if follow_up { quick_response(data, game, state, pid, seed ^ 0xD1B54A32D192ED03); }
        pass_turn_phase(data, game, state, pid, &mut rng);
    }
    let rival = 1 - pid;
    if game.index == round && state.turn_active == rival && !state.turn_passed[rival] {
        resolve_auto_targeting(data, game, state, rival, &mut rng);
        quick_response(data, game, state, rival, seed ^ 0x94D049BB133111EB);
        pass_turn_phase(data, game, state, rival, &mut rng);
    }
}

fn phase_choice(data: &GameData, game: &Game, state: &AbilityState, pid: usize, cfg: &AiConfig) -> Option<Action> {
    let seed = search_seed(game, state, pid);
    let samples = cfg.pimc_samples.clamp(2, 4);
    let options = candidates(data, game, state, pid, seed, cfg.search_nodes.clamp(12, 36));
    if options.is_empty() { return None; }
    let mut ranked = Vec::new();
    for action in options {
        let mut score = 0.0;
        for i in 0..samples {
            let (mut g, mut st, mut x) = scenario(game, state, pid, sample_seed(seed, i));
            let mut rng = || x.next_f64();
            let base = evaluate(data, &g, &st, pid);
            score += if apply(data, &mut g, &mut st, pid, action, &mut rng) {
                evaluate(data, &g, &st, pid)
            } else { base - 0.05 };
        }
        ranked.push((score / samples as f64, action));
    }
    ranked.sort_by(|a,b| b.0.total_cmp(&a.0));
    let mut best = None;
    let mut best_ev = -1.0;
    // Compare pass against a beam of finalists. Resolve the rival's
    // strongest immediate reply; allow one extra own move for combos.
    for choice in std::iter::once(None).chain(ranked.into_iter().take(4).map(|(_, a)| Some(a))) {
        let mut ev = 0.0;
        for i in 0..samples {
            let s = sample_seed(seed, i);
            let (mut g, mut st, mut x) = scenario(game, state, pid, s);
            let mut rng = || x.next_f64();
            if let Some(action) = choice {
                if !apply(data, &mut g, &mut st, pid, action, &mut rng) {
                    ev += (evaluate(data, game, state, pid) - 0.10).max(0.0);
                    continue;
                }
            }
            close_phase(data, &mut g, &mut st, pid, s, choice.is_some() && cfg.search_depth >= 2);
            ev += evaluate(data, &g, &st, pid);
        }
        ev /= samples as f64;
        if ev > best_ev + 0.001 {
            best_ev = ev;
            best = choice;
        }
    }
    best
}

pub(super) fn play_phase(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize,
                         rng: &mut dyn FnMut() -> f64, cfg: &AiConfig) -> bool {
    let mut acted = auto_targets(data, game, state, pid, rng);
    for _ in 0..cfg.deep_searches.clamp(1, 8) {
        if game.instant_winner.is_some() || state.turn_active != pid || state.turn_passed[pid] { break; }
        let Some(action) = phase_choice(data, game, state, pid, cfg) else { break; };
        if !apply_live(data, game, state, pid, action, rng) { break; }
        acted = true;
    }
    if state.turn_active == pid && !state.turn_passed[pid] && game.instant_winner.is_none() {
        return pass_turn_phase(data, game, state, pid, rng) || acted;
    }
    acted
}

fn limits(data: &GameData, game: &Game, state: &AbilityState, pid: usize) -> (bool, i64, i64) {
    if !can_player_win(game, pid, game.index) { return (false, 1, 0); }
    let even = !state.active_infinite[pid] && rival_even_restricted(data, game, pid);
    let min = if even { 2 } else { 1 };
    let cash = saldo_before(game, pid, game.index).max(0);
    let max = if state.active_infinite[pid] { 9999 } else if even { cash / 2 * 2 } else { cash };
    (even, min, max)
}

fn model_bids(data: &GameData, game: &Game, state: &AbilityState, rival: usize, cfg: &AiConfig) -> Vec<i64> {
    let (even, min, max) = limits(data, game, state, rival);
    if max < min { return vec![0]; }
    if state.active_infinite[rival] { return vec![9999]; }
    let mut x = XorShift(search_seed(game, state, rival) ^ 0xB5297A4D);
    let mut rng = || x.next_f64();
    let mut out = Vec::new();
    for i in 0..cfg.pimc_samples.clamp(6, 12) {
        // Mix conservative, normal, aggressive, and near-pass adversaries.
        let level = match i % 4 { 0 => AiDifficulty::Easy, 1 => AiDifficulty::Normal, _ => AiDifficulty::Hard };
        let b = willingness_with(data, game, state, rival, &mut rng, level, &AiConfig::hard_v1());
        let varied = match i % 6 { 0 => b / 2, 1 => b * 3 / 4, 4 => b * 5 / 4, 5 => b * 3 / 2, _ => b };
        let v = varied.clamp(0, max);
        out.push(if even { v / 2 * 2 } else { v });
    }
    out.push(0);
    out
}

struct RoundEvaluator<'a> {
    data: &'a GameData,
    game: &'a Game,
    state: &'a AbilityState,
    pid: usize,
    seed: u64,
    cache: HashMap<(Option<usize>, i64), f64>,
}

impl<'a> RoundEvaluator<'a> {
    fn new(data: &'a GameData, game: &'a Game, state: &'a AbilityState, pid: usize) -> Self {
        Self { data, game, state, pid, seed: search_seed(game, state, pid), cache: HashMap::new() }
    }

    fn outcome(&mut self, winner: Option<usize>, price: i64) -> f64 {
        let key = (winner, if winner.is_none() { 0 } else { price });
        if let Some(v) = self.cache.get(&key) { return *v; }
        let mut total = 0.0;
        for i in 0..3 {
            let seed = sample_seed(self.seed, i);
            let (mut g, mut st, mut x) = scenario(self.game, self.state, self.pid, seed);
            let mut rng = || x.next_f64();
            let idx = g.index;
            g.bids[idx] = [0, 0];
            if let Some(w) = winner {
                g.bids[idx][w] = price;
                if !record_winner(&mut g, w, idx, st.active_infinite[w]) {
                    mark_unsold(&mut g, idx);
                }
            } else { mark_unsold(&mut g, idx); }
            on_round_resolved(self.data, &mut g, &mut st, idx, &mut rng);
            st.snapshots.clear();
            end_of_round_with_rng(self.data, &mut g, &mut st, &mut rng);
            refresh_manual_pendings(self.data, &g, &mut st);
            for p in 0..2 {
                resolve_auto_targeting(self.data, &mut g, &mut st, p, &mut rng);
            }
            // When the next auction is impossible, use actual endgame points
            // and model the final ability turns. Otherwise dormant abilities
            // and resources contribute to the positional evaluator.
            if remaining(&g) == 0 || (slots(&g, 0) == 0 && slots(&g, 1) == 0) {
                let first = st.turn_active.min(1);
                quick_response(self.data, &mut g, &mut st, first, seed);
                close_phase(self.data, &mut g, &mut st, first, seed, false);
            }
            total += evaluate(self.data, &g, &st, self.pid);
        }
        let score = total / 3.0;
        self.cache.insert(key, score);
        score
    }
}

pub(super) fn spoken(data: &GameData, game: &Game, state: &AbilityState, pid: usize, cfg: &AiConfig) -> AiAuctionAction {
    let Some(a) = game.auction.as_ref().filter(|a| a.round == game.index && a.turn == pid) else { return AiAuctionAction::Pass; };
    if game.finished || game.results.get(game.index).map(is_resolved).unwrap_or(true) { return AiAuctionAction::Pass; }
    let (even, min, max) = limits(data, game, state, pid);
    if max < min || a.leader == Some(pid) { return AiAuctionAction::Pass; }
    // The rules do not allow declining an auction with no leader.
    let next = if state.active_infinite[pid] { 9999 } else { next_min_bid(a.amount, even, min) };
    if next > max || next <= a.amount { return AiAuctionAction::Pass; }
    if a.leader.is_none() { return AiAuctionAction::Bid(next); }
    let rival = 1 - pid;
    let (r_even, r_min, r_max) = limits(data, game, state, rival);
    let mut eval = RoundEvaluator::new(data, game, state, pid);
    let pass = eval.outcome(Some(rival), a.amount);
    let win_now = eval.outcome(Some(pid), next);
    let counter = if state.active_infinite[rival] { 9999 } else { next_min_bid(next, r_even, r_min) };
    let samples = model_bids(data, game, state, rival, cfg);
    let could_counter = counter > next && counter <= r_max;
    let counter_value = if could_counter { eval.outcome(Some(rival), counter) } else { win_now };
    let ev = samples.iter().map(|cap| {
        if could_counter && *cap >= counter { counter_value } else { win_now }
    }).sum::<f64>() / samples.len() as f64;
    if ev > pass + 0.0005 { AiAuctionAction::Bid(next) } else { AiAuctionAction::Pass }
}


fn spoken_forecast(data: &GameData, game: &Game, state: &AbilityState, pid: usize, cfg: &AiConfig) -> f64 {
    if game.results.get(game.index).map(is_resolved).unwrap_or(true) || game.finished {
        return evaluate(data, game, state, pid);
    }
    let mut g = game.clone();
    if g.auction.is_none() { init_auction(&mut g); }
    let Some(a) = g.auction.as_ref() else { return evaluate(data, &g, state, pid); };
    if a.turn != pid { return evaluate(data, &g, state, pid); }
    let action = spoken(data, &g, state, pid, cfg);
    let mut eval = RoundEvaluator::new(data, &g, state, pid);
    let rival = 1 - pid;
    match action {
        AiAuctionAction::Pass => a.leader.map_or_else(|| evaluate(data, &g, state, pid), |w| eval.outcome(Some(w), a.amount)),
        AiAuctionAction::Bid(b) => {
            let (even, min, max) = limits(data, &g, state, rival);
            let counter = if state.active_infinite[rival] { 9999 } else { next_min_bid(b, even, min) };
            let own = eval.outcome(Some(pid), b);
            if counter <= b || counter > max { return own; }
            let loss = eval.outcome(Some(rival), counter);
            let samples = model_bids(data, &g, state, rival, cfg);
            samples.iter().map(|cap| if *cap >= counter { loss } else { own }).sum::<f64>() / samples.len() as f64
        }
    }
}

pub(super) fn play_bid_ability(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize,
                               rng: &mut dyn FnMut() -> f64, cfg: &AiConfig) -> bool {
    if pid > 1 || game.mode != "spoken" || game.finished
        || game.results.get(game.index).map(is_resolved).unwrap_or(true)
        || game.auction.as_ref().map(|a| a.turn) != Some(pid) { return false; }
    if !state.pending[pid].iter().any(|p| BID_EFFECTS.contains(&p.effect.as_str()))
        && !has_live_source(game, pid, "133704") { return false; }
    let seed = search_seed(game, state, pid);
    let options = candidates(data, game, state, pid, seed, 8);
    if options.is_empty() { return false; }
    let baseline = spoken_forecast(data, game, state, pid, cfg);
    let mut best = None;
    let mut best_value = baseline + 0.005;
    for action in options {
        let mut ev = 0.0;
        for i in 0..2 {
            let (mut g, mut st, mut x) = scenario(game, state, pid, sample_seed(seed, i));
            let mut sim_rng = || x.next_f64();
            if apply(data, &mut g, &mut st, pid, action, &mut sim_rng) {
                ev += spoken_forecast(data, &g, &st, pid, cfg);
            } else { ev += (baseline - 0.1).max(0.0); }
        }
        ev /= 2.0;
        if ev > best_value { best = Some(action); best_value = ev; }
    }
    best.map_or(false, |a| apply_live(data, game, state, pid, a, rng))
}

pub(super) fn blind(data: &GameData, game: &Game, state: &AbilityState, pid: usize, cfg: &AiConfig) -> i64 {
    if game.finished || game.results.get(game.index).map(is_resolved).unwrap_or(true) { return 0; }
    let (even, min, max) = limits(data, game, state, pid);
    if max < min { return 0; }
    let rival = 1 - pid;
    let mut opp = model_bids(data, game, state, rival, cfg);
    opp.sort_unstable();
    // Discrete opponent thresholds: equal means unsold, NOT a coin flip.
    let mut candidates = vec![0, min, max];
    for &b in &opp {
        let above = next_min_bid(b, even, min);
        if above <= max { candidates.push(above); }
        if b >= min && b <= max && (!even || b % 2 == 0) { candidates.push(b); }
    }
    candidates.sort_unstable();
    candidates.dedup();
    let mut eval = RoundEvaluator::new(data, game, state, pid);
    let mut best_bid = 0;
    let mut best = -1.0;
    for bid in candidates {
        let ev = opp.iter().map(|&b| {
            if bid > b { eval.outcome(Some(pid), bid) }
            else if bid < b { eval.outcome(Some(rival), b) }
            else { eval.outcome(None, 0) }
        }).sum::<f64>() / opp.len() as f64;
        if ev > best + 0.0001 {
            best = ev;
            best_bid = bid;
        }
    }
    best_bid
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(mode: &str) -> (GameData, Game, AbilityState) {
        let data = GameData::load();
        let pool: Vec<_> = data.characters.iter().take(8).cloned().collect();
        let mut rng = || 0.5;
        let opts = GameOptions { count: Some(pool.len()), max_items: Some(3), starting_money: Some(24),
            mode: Some(mode.into()), ..Default::default() };
        let game = create_game(&["A", "B"], 0, &pool, &mut rng, &opts).unwrap();
        (data, game, AbilityState::new())
    }

    #[test]
    fn actual_slots_account_for_destroyed_and_slot_modifiers() {
        let (_, mut g, _) = fixture("spoken");
        g.results[0].winner = Some(0);
        g.results[0].destroyed = true;
        g.results[0].destroyed_owner = Some(0);
        assert_eq!(slots(&g, 0), 2);
        g.team_bonus_slots[0] = 2;
        g.slot_loss[0] = 1;
        assert_eq!(slots(&g, 0), 3);
        g.results[0].slot_freed = true;
        assert_eq!(slots(&g, 0), 4);
    }

    #[test]
    fn scenarios_do_not_use_hidden_order() {
        let (_, mut g, st) = fixture("blind");
        let (a, _, _) = scenario(&g, &st, 0, 42);
        g.openings[1..].reverse();
        let (b, _, _) = scenario(&g, &st, 0, 42);
        let ids = |g: &Game| g.openings.iter().map(|c| c.id_string()).collect::<Vec<_>>();
        assert_eq!(ids(&a), ids(&b));
    }

    #[test]
    fn value_is_symmetric_and_instant_win_is_exact() {
        let (d, mut g, st) = fixture("blind");
        assert!((evaluate(&d, &g, &st, 0) + evaluate(&d, &g, &st, 1) - 1.0).abs() < 1e-9);
        g.instant_winner = Some(1);
        assert_eq!(evaluate(&d, &g, &st, 0), 0.0);
        assert_eq!(evaluate(&d, &g, &st, 1), 1.0);
    }

    #[test]
    fn legal_deterministic_bids_and_no_live_mutation() {
        let (d, mut g, st) = fixture("spoken");
        let cfg = AiConfig::hard_v2();
        init_auction(&mut g);
        let p = g.auction.as_ref().unwrap().turn;
        let action = spoken(&d, &g, &st, p, &cfg);
        let AiAuctionAction::Bid(b) = action else { panic!("must open") };
        assert!(auction_place_bid(&d, &mut g, &st, p, b).is_ok());
        g.mode = "blind".into();
        g.auction = None;
        let before = serde_json::to_string(&g).unwrap();
        let a = blind(&d, &g, &st, 0, &cfg);
        g.bids[0][1] = 17; // a secret bid must not influence the decision
        let b = blind(&d, &g, &st, 0, &cfg);
        assert_eq!(a,b);
        assert!(a >= 0 && a <= g.starting_money);
        g.bids[0][1] = 0;
        assert_eq!(serde_json::from_str::<Game>(&before).unwrap().results, g.results);
    }
}
