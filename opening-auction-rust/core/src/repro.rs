//! Captura y reproducción determinista de una partida local: semilla, ajustes,
//! mazo y acciones de la interfaz. Sirve para copiar un fallo y repetirlo en un
//! test con `cargo test -p oa-core replay_repro_file -- --ignored` (`REPRO_PATH`).

use crate::engine::{
    activate_manual_ability, auction_place_bid, auto_pass_phase, check_invariants, discard_nanami,
    end_of_round_with_rng, log_initial_kenpachi_coin, on_round_resolved, pass_turn_phase,
    refresh_manual_pendings, resolve_blind_round, resolve_invoked_target_mut, resolve_target,
    rollback_current, rollback_to, AbilityState, ActivationOutcome, ResolveOutcome, Targeting,
};
use crate::state::{
    auction_pass, create_game, init_auction, is_resolved, mark_unsold, record_winner,
    starter_for_choice, Game, GameOptions,
};
use crate::GameData;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::HashSet;

fn default_version() -> u32 { 1 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReproAction {
    ResolveBlind {
        bids: [i64; 2],
        // Estado del RNG tras la puja ciega de la IA (para que replay siga la misma secuencia).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rng_state: Option<u64>,
    },
    CloseAuction { winner: Option<usize>, bid: Option<i64> },
    AuctionBid { pid: usize, requested: i64 },
    AuctionPass { pid: usize },
    // Estado exacto tras una pasada del efecto IA local (incluye RNG y targeting).
    AiSnapshot { game: Game, state: AbilityState, targeting: Option<Targeting>, seed: u64 },
    UsePending { pid: usize, pending_index: usize },
    ResolveTarget { index: usize },
    ResolveInvoked { invoked_index: usize },
    CancelTarget,
    DiscardNanami { pid: usize },
    PassTurn { pid: usize },
    Rollback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproSnapshot {
    pub game: Game,
    pub state: AbilityState,
    pub targeting: Option<Targeting>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repro {
    #[serde(default = "default_version")]
    pub version: u32,
    pub seed: u64,
    pub names: [String; 2],
    pub starter_pick: Option<usize>,
    pub options: GameOptions,
    pub pool_ids: Vec<String>,
    pub auto_pass: bool,
    #[serde(default)]
    pub vs_ai: bool,
    #[serde(default)]
    pub actions: Vec<ReproAction>,
    #[serde(default)]
    pub trace: Vec<String>,
    #[serde(default)]
    pub snapshot: Option<ReproSnapshot>,
}

#[derive(Debug)]
pub struct ReplayResult {
    pub game: Game,
    pub state: AbilityState,
    pub targeting: Option<Targeting>,
}

fn apply_auto_pass(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64, enabled: bool) {
    if enabled {
        let _ = auto_pass_phase(data, game, state, rng);
    }
}

pub fn replay(data: &GameData, repro: &Repro) -> Result<ReplayResult, String> {
    let pool: Vec<crate::CardData> = if repro.pool_ids.is_empty() {
        data.characters.clone()
    } else {
        let wanted: HashSet<&str> = repro.pool_ids.iter().map(|s| s.as_str()).collect();
        data.characters.iter().filter(|c| wanted.contains(c.id_string().as_str())).cloned().collect()
    };
    if pool.is_empty() { return Err("repro: pool vacio".to_string()); }

    let rng_cell = Cell::new(repro.seed);
    let mut rng = || {
        let mut s = rng_cell.get();
        if s == 0 { s = 0x9E3779B97F4A7C15; }
        s ^= s << 13;
        s ^= s >> 25;
        s ^= s << 27;
        rng_cell.set(s);
        ((s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    };
    let starter = starter_for_choice(repro.starter_pick, &mut rng);
    let names: Vec<&str> = repro.names.iter().map(|s| s.as_str()).collect();
    let mut game = create_game(&names, starter, &pool, &mut rng, &repro.options).map_err(|e| format!("repro al crear: {e}"))?;
    if repro.vs_ai && game.mode != "blind" {
        init_auction(&mut game);
    }
    let mut state = AbilityState::new();
    log_initial_kenpachi_coin(&game, &mut state);
    let mut targeting: Option<Targeting> = None;

    for (step, action) in repro.actions.iter().enumerate() {
        match action {
            ReproAction::ResolveBlind { bids, rng_state } => {
                let idx = game.index;
                if idx >= game.results.len() { return Err(format!("accion {} resolve_blind: index={idx} fuera de rango", step + 1)); }
                if let Some(s) = rng_state { rng_cell.set(*s); }
                game.bids[idx] = *bids;
                resolve_blind_round(data, &mut game, &mut state, &mut rng);
                if state.auto_targeting.is_none() {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
                targeting = if repro.vs_ai {
                    if state.auto_targeting.as_ref().map(|t| t.pid == 0).unwrap_or(false) {
                        state.auto_targeting.take()
                    } else {
                        None
                    }
                } else {
                    state.auto_targeting.take()
                };
            }
            ReproAction::CloseAuction { winner, bid } => {
                let idx = game.index;
                if idx >= game.results.len() { return Err(format!("accion {} close_auction: index={idx} fuera de rango", step + 1)); }
                if is_resolved(&game.results[idx]) { continue; }
                let ok = match winner {
                    Some(pid) => {
                        if *pid > 1 { return Err(format!("accion {} close_auction: pid={pid}", step + 1)); }
                        let Some(amount) = bid else { return Err(format!("accion {} close_auction: falta bid", step + 1)); };
                        game.bids[idx][*pid] = *amount;
                        record_winner(&mut game, *pid, idx, state.active_infinite[*pid])
                    }
                    None => mark_unsold(&mut game, idx),
                };
                if !ok { return Err(format!("accion {} close_auction: no se pudo registrar", step + 1)); }
                on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                refresh_manual_pendings(data, &game, &mut state);
                if state.auto_targeting.is_none() {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
                targeting = state.auto_targeting.take();
            }
            ReproAction::AuctionBid { pid, requested } => {
                if *pid > 1 { return Err(format!("accion {} auction_bid: pid={pid}", step + 1)); }
                if let Err(e) = auction_place_bid(data, &mut game, &state, *pid, *requested) {
                    return Err(format!("accion {} auction_bid: {e}", step + 1));
                }
            }
            ReproAction::AuctionPass { pid } => {
                if *pid > 1 { return Err(format!("accion {} auction_pass: pid={pid}", step + 1)); }
                let Ok((winner, amount)) = auction_pass(&game, *pid) else {
                    return Err(format!("accion {} auction_pass: no se puede cerrar la puja", step + 1));
                };
                let idx = game.index;
                game.bids[idx][winner] = amount;
                if !record_winner(&mut game, winner, idx, state.active_infinite[winner]) {
                    return Err(format!("accion {} auction_pass: no se pudo registrar", step + 1));
                }
                on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                refresh_manual_pendings(data, &game, &mut state);
                if state.auto_targeting.is_none() {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
                targeting = if state.auto_targeting.as_ref().map(|t| t.pid == *pid).unwrap_or(false) {
                    state.auto_targeting.take()
                } else {
                    None
                };
            }
            ReproAction::AiSnapshot { game: snapshot_game, state: snapshot_state, targeting: snapshot_targeting, seed } => {
                game = snapshot_game.clone();
                state = snapshot_state.clone();
                targeting = snapshot_targeting.clone();
                rng_cell.set(*seed);
            }
            ReproAction::UsePending { pid, pending_index } => {
                if *pid > 1 { return Err(format!("accion {} use_pending: pid={pid}", step + 1)); }
                match activate_manual_ability(data, &mut game, &mut state, *pid, *pending_index, &mut rng) {
                    Ok(ActivationOutcome::Direct) => {
                        if let Some(t) = state.auto_targeting.take() {
                            targeting = Some(t);
                        } else {
                            apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                        }
                    }
                    Ok(ActivationOutcome::NeedsTargeting(t)) => {
                        targeting = Some(t);
                    }
                    Err(_) => {}
                }
            }
            ReproAction::ResolveTarget { index } => {
                let Some(mut t) = targeting.take() else { return Err(format!("accion {} resolve_target sin objetivo", step + 1)); };
                match resolve_target(data, &mut game, &mut state, &mut t, *index, &mut rng) {
                    Ok(out) => {
                        let mut next = match out {
                            ResolveOutcome::Done => None,
                            ResolveOutcome::KeepTargeting => Some(t),
                        };
                        if next.is_none() {
                            if let Some(t2) = state.auto_targeting.take() { next = Some(t2); }
                        }
                        if next.is_none() {
                            apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                        }
                        targeting = next;
                    }
                    Err(_) => targeting = Some(t),
                }
            }
            ReproAction::ResolveInvoked { invoked_index } => {
                let Some(mut t) = targeting.take() else { return Err(format!("accion {} resolve_invoked sin objetivo", step + 1)); };
                let original = t.clone();
                match resolve_invoked_target_mut(data, &mut game, &mut state, &mut t, *invoked_index, &mut rng) {
                    Ok(out) => {
                        let mut next = match out {
                            ResolveOutcome::Done => None,
                            ResolveOutcome::KeepTargeting => Some(t),
                        };
                        if next.is_none() {
                            if let Some(t2) = state.auto_targeting.take() { next = Some(t2); }
                        }
                        if next.is_none() {
                            apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                        }
                        targeting = next;
                    }
                    Err(_) => targeting = Some(original),
                }
            }
            ReproAction::CancelTarget => {
                if let Some(t) = targeting.take() {
                    if t.mana_cost > 0 && !state.is_unlimited[t.pid] && t.pid <= 1 {
                        game.mana[t.pid] = (game.mana[t.pid] + t.mana_cost).min(game.max_mana[t.pid].max(1));
                    }
                }
            }
            ReproAction::DiscardNanami { pid } => {
                if *pid > 1 { return Err(format!("accion {} discard_nanami: pid={pid}", step + 1)); }
                if discard_nanami(data, &mut game, &mut state, *pid, &mut rng).is_some() {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
            }
            ReproAction::PassTurn { pid } => {
                if *pid > 1 { return Err(format!("accion {} pass_turn: pid={pid}", step + 1)); }
                if pass_turn_phase(data, &mut game, &mut state, *pid, &mut rng) {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
            }
            ReproAction::Rollback => {
                let idx = game.index;
                if idx >= game.results.len() { return Err(format!("accion {} rollback: index={idx} fuera de rango", step + 1)); }
                let resolved_current = is_resolved(&game.results[idx]) && !game.finished;
                let ok = if resolved_current {
                    rollback_to(&mut game, &mut state, idx)
                } else {
                    rollback_current(&mut game, &mut state)
                };
                if ok { targeting = None; }
            }
        }
        check_invariants(data, &game, &state).map_err(|e| format!("repro accion {} ({:?}): {e}", step + 1, action))?;
    }
    check_invariants(data, &game, &state).map_err(|e| format!("repro estado final: {e}"))?;
    Ok(ReplayResult { game, state, targeting })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::GameOptions;

    fn mini_repro() -> Repro {
        Repro {
            version: 1,
            seed: 12345,
            names: ["Ana".to_string(), "Beto".to_string()],
            starter_pick: Some(0),
            options: GameOptions {
                count: Some(2),
                starting_money: Some(20),
                starting_mana: Some(5),
                mode: Some("spoken".to_string()),
                clip_mode: Some("drop".to_string()),
                start_order: Some("loser".to_string()),
                max_items: Some(5),
                pool_label: Some("Solo habilidades".to_string()),
            },
            pool_ids: vec!["mal-7453".to_string(), "40".to_string()],
            auto_pass: false,
            vs_ai: false,
            actions: Vec::new(),
            trace: Vec::new(),
            snapshot: None,
        }
    }

    fn kuma_repro(data: &GameData) -> (Repro, usize) {
        let mut repro = mini_repro();
        let init = replay(data, &repro).expect("repro inicial");
        let kuma_idx = init.game.openings.iter().position(|c| c.id_string() == "mal-7453").expect("Kuma en el mazo");
        let rival_idx = 1 - kuma_idx;
        let mut actions = Vec::new();
        if kuma_idx == 0 {
            actions.push(ReproAction::CloseAuction { winner: Some(0), bid: Some(1) });
            actions.push(ReproAction::PassTurn { pid: 1 });
            actions.push(ReproAction::PassTurn { pid: 0 });
            actions.push(ReproAction::CloseAuction { winner: Some(1), bid: Some(1) });
            actions.push(ReproAction::UsePending { pid: 0, pending_index: 0 });
            actions.push(ReproAction::ResolveTarget { index: rival_idx });
        } else {
            actions.push(ReproAction::CloseAuction { winner: Some(1), bid: Some(1) });
            actions.push(ReproAction::PassTurn { pid: 0 });
            actions.push(ReproAction::PassTurn { pid: 1 });
            actions.push(ReproAction::CloseAuction { winner: Some(0), bid: Some(1) });
            actions.push(ReproAction::PassTurn { pid: 1 });
            actions.push(ReproAction::UsePending { pid: 0, pending_index: 0 });
            actions.push(ReproAction::ResolveTarget { index: rival_idx });
        }
        repro.actions = actions;
        (repro, rival_idx)
    }

    fn vs_ai_next_f64(cell: &Cell<u64>) -> f64 {
        let mut s = cell.get();
        if s == 0 { s = 0x9E3779B97F4A7C15; }
        s ^= s << 13;
        s ^= s >> 25;
        s ^= s << 27;
        cell.set(s);
        ((s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    }

    // Espejo reducido del efecto IA local del cliente (create_effect en main.rs).
    fn vs_ai_effect(
        data: &GameData,
        game: &mut Game,
        state: &mut AbilityState,
        targeting: Option<&Targeting>,
        rng_cell: &Cell<u64>,
        level: crate::ai::AiDifficulty,
    ) -> Option<ReproAction> {
        if game.finished { return None; }
        let seed_before = rng_cell.get();
        let mut rng = || vs_ai_next_f64(rng_cell);
        let mut changed = false;
        for _ in 0..24 {
            let idx = game.index;
            if game.finished || idx >= game.results.len() { break; }
            let resolved = is_resolved(&game.results[idx]);
            if !resolved {
                if game.mode == "blind" { break; }
                if game.auction.is_none() || game.auction.as_ref().map(|a| a.round != idx).unwrap_or(false) {
                    if init_auction(game) { changed = true; continue; } else { break; }
                }
                if game.auction.as_ref().map(|a| a.turn) == Some(1) {
                    match crate::ai::auction_choice_level(data, game, state, 1, &mut rng, level) {
                        crate::ai::AiAuctionAction::Bid(amount) => {
                            if auction_place_bid(data, game, state, 1, amount).is_err() {
                                let _ = crate::ai::apply_auction_pass(data, game, state, 1, &mut rng);
                            }
                            changed = true;
                        }
                        crate::ai::AiAuctionAction::Pass => {
                            let _ = crate::ai::apply_auction_pass(data, game, state, 1, &mut rng);
                            changed = true;
                        }
                    }
                    continue;
                }
                break;
            }
            if let Some(t) = &state.auto_targeting {
                if t.pid == 1 {
                    if crate::ai::resolve_auto_targeting(data, game, state, 1, &mut rng) { changed = true; continue; }
                }
                break;
            }
            if state.turn_active == 1 && !state.turn_passed[1] {
                if crate::ai::ai_play_phase_level(data, game, state, 1, &mut rng, level) { changed = true; continue; }
            }
            break;
        }
        let seed_after = rng_cell.get();
        if changed || seed_after != seed_before {
            Some(ReproAction::AiSnapshot {
                game: game.clone(),
                state: state.clone(),
                targeting: targeting.cloned(),
                seed: seed_after,
            })
        } else {
            None
        }
    }

    // Simula una partida local "Jugar contra la IA" con la misma secuencia de
    // acciones que registra el cliente, para comprobar que replay la replica.
    fn simulate_vs_ai(data: &GameData, base: &Repro) -> (Vec<ReproAction>, Game, AbilityState, Option<Targeting>) {
        let mut repro = base.clone();
        repro.vs_ai = true;
        repro.auto_pass = false;
        let pool: Vec<crate::CardData> = data.characters.iter()
            .filter(|c| base.pool_ids.iter().any(|id| *id == c.id_string()))
            .cloned().collect();
        let rng_cell = Cell::new(repro.seed);
        let mut rng = || vs_ai_next_f64(&rng_cell);
        let starter = starter_for_choice(repro.starter_pick, &mut rng);
        let names: Vec<&str> = repro.names.iter().map(|s| s.as_str()).collect();
        let mut game = create_game(&names, starter, &pool, &mut rng, &repro.options).expect("sim create");
        if game.mode != "blind" { init_auction(&mut game); }
        let mut state = AbilityState::new();
        log_initial_kenpachi_coin(&game, &mut state);
        let mut targeting: Option<Targeting> = None;
        let mut actions: Vec<ReproAction> = Vec::new();
        let level = crate::ai::AiDifficulty::Normal;
        let mut guard = 0;
        while !game.finished && guard < 200 {
            guard += 1;
            if let Some(snap) = vs_ai_effect(data, &mut game, &mut state, targeting.as_ref(), &rng_cell, level) {
                actions.push(snap);
                continue;
            }
            if game.finished { break; }
            let idx = game.index;
            if game.results.get(idx).map(|r| !is_resolved(r)).unwrap_or(true) {
                if game.mode == "blind" {
                    let can_bid = crate::state::can_player_win(&game, 0, idx);
                    let c0 = if can_bid {
                        let even = crate::engine::rival_even_restricted(data, &game, 0);
                        let min_bid = if even { 2 } else { 1 };
                        let v = if even { crate::engine::even_bid_for(data, &game, 0, 1, crate::state::saldo_before(&game, 0, idx)) } else { 1 };
                        crate::state::clamp_bid(&game, 0, idx, v as f64, min_bid, state.active_infinite[0])
                    } else { 0 };
                    let mut rng = || vs_ai_next_f64(&rng_cell);
                    let c1 = crate::ai::blind_bid_level(data, &game, &state, 1, &mut rng, level);
                    let rng_state = rng_cell.get();
                    game.bids[idx] = [c0, c1];
                    actions.push(ReproAction::ResolveBlind { bids: [c0, c1], rng_state: Some(rng_state) });
                    resolve_blind_round(data, &mut game, &mut state, &mut rng);
                    if state.auto_targeting.is_none() && repro.auto_pass {
                        auto_pass_phase(data, &mut game, &mut state, &mut rng);
                    }
                    targeting = if state.auto_targeting.as_ref().map(|t| t.pid == 0).unwrap_or(false) {
                        state.auto_targeting.take()
                    } else { None };
                    continue;
                }
                let Some(a) = game.auction.clone() else { break; };
                if a.round != idx || a.turn != 0 { break; }
                if a.leader.is_none() {
                    let raw = 1i64;
                    match auction_place_bid(data, &mut game, &state, 0, raw) {
                        Ok(_) => actions.push(ReproAction::AuctionBid { pid: 0, requested: raw }),
                        Err(_) => break,
                    }
                } else {
                    let Ok((winner, amount)) = auction_pass(&game, 0) else { break; };
                    game.bids[idx][winner] = amount;
                    if !record_winner(&mut game, winner, idx, state.active_infinite[winner]) { break; }
                    actions.push(ReproAction::AuctionPass { pid: 0 });
                    let mut rng = || vs_ai_next_f64(&rng_cell);
                    on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                    end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                    refresh_manual_pendings(data, &game, &mut state);
                    if state.auto_targeting.is_none() && repro.auto_pass {
                        auto_pass_phase(data, &mut game, &mut state, &mut rng);
                    }
                    targeting = if state.auto_targeting.as_ref().map(|t| t.pid == 0).unwrap_or(false) {
                        state.auto_targeting.take()
                    } else { None };
                }
                continue;
            }
            if let Some(t) = targeting.take() {
                let mut rng = || vs_ai_next_f64(&rng_cell);
                let mut resolved_target = false;
                for i in 0..game.results.len() {
                    let mut tt = t.clone();
                    if let Ok(out) = resolve_target(data, &mut game, &mut state, &mut tt, i, &mut rng) {
                        actions.push(ReproAction::ResolveTarget { index: i });
                        let mut next = match out {
                            ResolveOutcome::Done => None,
                            ResolveOutcome::KeepTargeting => Some(tt),
                        };
                        if next.is_none() {
                            if let Some(t2) = state.auto_targeting.take() { next = Some(t2); }
                        }
                        if next.is_none() && repro.auto_pass {
                            auto_pass_phase(data, &mut game, &mut state, &mut rng);
                        }
                        targeting = next;
                        resolved_target = true;
                        break;
                    }
                }
                if !resolved_target { targeting = Some(t); break; }
                continue;
            }
            if state.turn_active == 0 && !state.turn_passed[0] {
                let mut rng = || vs_ai_next_f64(&rng_cell);
                if pass_turn_phase(data, &mut game, &mut state, 0, &mut rng) {
                    actions.push(ReproAction::PassTurn { pid: 0 });
                    if repro.auto_pass {
                        auto_pass_phase(data, &mut game, &mut state, &mut rng);
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        (actions, game, state, targeting)
    }

    #[test]
    fn vs_ai_repro_replays_spoken_and_blind_full_game() {
        let data = GameData::load();
        for mode in ["spoken", "blind"] {
            let mut base = mini_repro();
            base.options.mode = Some(mode.to_string());
            base.vs_ai = true;
            let (actions, expect_game, expect_state, expect_targeting) = simulate_vs_ai(&data, &base);
            assert!(expect_game.finished, "mode {mode}: la partida simulada debe terminar");
            assert!(
                actions.iter().any(|a| matches!(a, ReproAction::AiSnapshot { .. })),
                "mode {mode}: faltan snapshots de la IA"
            );
            if mode == "spoken" {
                assert!(actions.iter().any(|a| matches!(a, ReproAction::AuctionBid { .. })), "spoken: falta AuctionBid");
                assert!(actions.iter().any(|a| matches!(a, ReproAction::AuctionPass { .. })), "spoken: falta AuctionPass");
            } else {
                assert!(
                    actions.iter().any(|a| matches!(a, ReproAction::ResolveBlind { rng_state: Some(_), .. })),
                    "blind: falta ResolveBlind con rng_state"
                );
            }
            let mut repro = base.clone();
            repro.actions = actions;
            repro.snapshot = Some(ReproSnapshot {
                game: expect_game.clone(),
                state: expect_state.clone(),
                targeting: expect_targeting.clone(),
            });
            let json = serde_json::to_string(&repro).expect("serializa repro vs IA");
            let parsed: Repro = serde_json::from_str(&json).expect("parsea repro vs IA");
            let got = replay(&data, &parsed).expect("replay vs IA");
            let want = serde_json::to_value((&expect_game, &expect_state, &expect_targeting)).unwrap();
            let actual = serde_json::to_value((&got.game, &got.state, &got.targeting)).unwrap();
            assert_eq!(actual, want, "mode {mode}: replay vs IA debe coincidir con la simulacion cliente");
        }
    }

    #[test]
    fn replay_is_deterministic_and_roundtrips_snapshot() {
        let data = GameData::load();
        let (mut repro, rival_idx) = kuma_repro(&data);
        let first = replay(&data, &repro).expect("replay valido");
        let second = replay(&data, &repro).expect("replay repetido");
        let j1 = serde_json::to_string(&(&first.game, &first.state)).unwrap();
        let j2 = serde_json::to_string(&(&second.game, &second.state)).unwrap();
        assert_eq!(j1, j2, "mismo JSON de estado en dos reproducciones");
        // La accion de Kuma debe haber eliminado la carta rival y liberado su hueco.
        assert!(first.game.results[rival_idx].destroyed);
        assert!(first.game.results[rival_idx].slot_freed, "Kuma libera el hueco");
        assert!(!crate::state::occupies_slot(&first.game.results[rival_idx], 1));

        let snap = ReproSnapshot { game: first.game.clone(), state: first.state.clone(), targeting: first.targeting.clone() };
        repro.snapshot = Some(snap);
        let json = serde_json::to_string(&repro).expect("serializa repro");
        let parsed: Repro = serde_json::from_str(&json).expect("parsea repro");
        let third = replay(&data, &parsed).expect("replay desde JSON");
        let j3 = serde_json::to_string(&(&third.game, &third.state)).unwrap();
        assert_eq!(j1, j3, "el snapshot sobrevive a JSON");
    }

    #[test]
    #[ignore]
    fn replay_repro_file() {
        let path = std::env::var("REPRO_PATH").expect("define REPRO_PATH con el JSON copiado");
        let text = std::fs::read_to_string(&path).expect("lee REPRO_PATH");
        let repro: Repro = serde_json::from_str(&text).expect("JSON de repro valido");
        let data = GameData::load();
        let result = replay(&data, &repro).expect("replay sin errores");
        check_invariants(&data, &result.game, &result.state).expect("invariantes finales");
        if let Some(snap) = &repro.snapshot {
            let got = serde_json::to_value((&result.game, &result.state, &result.targeting)).unwrap();
            let want = serde_json::to_value((&snap.game, &snap.state, &snap.targeting)).unwrap();
            assert_eq!(got, want, "el estado reproducido coincide con el snapshot copiado");
        }
        println!("repro OK: {} acciones; ronda {}; resultados {:?}", repro.actions.len(), result.game.index + 1, result.game.results.iter().map(|r| (r.winner, r.price)).collect::<Vec<_>>());
    }
}
