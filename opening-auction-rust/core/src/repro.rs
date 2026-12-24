//! Captura y reproducción determinista de una partida local: semilla, ajustes,
//! mazo y acciones de la interfaz. Sirve para copiar un fallo y repetirlo en un
//! test con `cargo test -p oa-core replay_repro_file -- --ignored` (`REPRO_PATH`).

use crate::engine::{
    activate_manual_ability, auto_pass_phase, check_invariants, discard_nanami,
    end_of_round_with_rng, log_initial_kenpachi_coin, on_round_resolved, pass_turn_phase,
    refresh_manual_pendings, resolve_blind_round, resolve_invoked_target_mut, resolve_target,
    rollback_current, rollback_to, AbilityState, ActivationOutcome, ResolveOutcome, Targeting,
};
use crate::state::{
    create_game, is_resolved, mark_unsold, record_winner, starter_for_choice, Game, GameOptions,
};
use crate::GameData;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

fn default_version() -> u32 { 1 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReproAction {
    ResolveBlind { bids: [i64; 2] },
    CloseAuction { winner: Option<usize>, bid: Option<i64> },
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

    let mut seed_state = repro.seed;
    let mut rng = || {
        let mut s = seed_state;
        if s == 0 { s = 0x9E3779B97F4A7C15; }
        s ^= s << 13;
        s ^= s >> 25;
        s ^= s << 27;
        seed_state = s;
        ((s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    };
    let starter = starter_for_choice(repro.starter_pick, &mut rng);
    let names: Vec<&str> = repro.names.iter().map(|s| s.as_str()).collect();
    let mut game = create_game(&names, starter, &pool, &mut rng, &repro.options).map_err(|e| format!("repro al crear: {e}"))?;
    let mut state = AbilityState::new();
    log_initial_kenpachi_coin(&game, &mut state);
    let mut targeting: Option<Targeting> = None;

    for (step, action) in repro.actions.iter().enumerate() {
        match action {
            ReproAction::ResolveBlind { bids } => {
                let idx = game.index;
                if idx >= game.results.len() { return Err(format!("accion {} resolve_blind: index={idx} fuera de rango", step + 1)); }
                game.bids[idx] = *bids;
                resolve_blind_round(data, &mut game, &mut state, &mut rng);
                if state.auto_targeting.is_none() {
                    apply_auto_pass(data, &mut game, &mut state, &mut rng, repro.auto_pass);
                }
                targeting = state.auto_targeting.take();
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
            ReproAction::UsePending { pid, pending_index } => {
                if *pid > 1 { return Err(format!("accion {} use_pending: pid={pid}", step + 1)); }
                match activate_manual_ability(data, &mut game, &mut state, *pid, *pending_index, &mut rng) {
                    Ok(ActivationOutcome::Direct) => {
                        if state.auto_targeting.is_none() {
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
