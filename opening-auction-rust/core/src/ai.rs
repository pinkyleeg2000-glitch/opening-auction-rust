//! IA local determinista y simulador de partidas IA vs IA.
//! Solo usa las reglas reales del motor; no añade dependencias externas.

use crate::engine::*;
use crate::state::*;
use crate::{CardData, GameData};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[path = "ai_strategic.rs"]
mod strategic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiAuctionAction {
    Bid(i64),
    Pass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiDifficulty { Easy, Normal, Hard }
impl Default for AiDifficulty { fn default() -> Self { AiDifficulty::Normal } }
impl AiDifficulty {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "easy" | "facil" => AiDifficulty::Easy,
            "hard" | "hard-v2" | "inhuman" | "dificil" => AiDifficulty::Hard,
            _ => AiDifficulty::Normal,
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self { AiDifficulty::Easy => "easy", AiDifficulty::Normal => "normal", AiDifficulty::Hard => "hard" }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    /// Enables the new win-oriented policy. Missing in older JSON => v1.
    pub strategic: bool,
    pub hard_star_value: i64,
    pub hard_bonus_scale: i64,
    pub hard_synergy_same_anime: i64,
    pub hard_synergy_slots: i64,
    pub hard_behind_divisor: i64,
    pub hard_behind_max: i64,
    pub hard_noise_span: i64,
    pub hard_noise_offset: i64,
    pub hard_value_bias: i64,
    pub hard_reserve_per_slot: i64,
    pub hard_cap_star4_num: i64,
    pub hard_cap_star4_den: i64,
    pub hard_cap_other_num: i64,
    pub hard_cap_other_den: i64,
    pub hard_denial_same_anime: i64,
    pub hard_denial_slot: i64,
    pub hard_denial_behind: i64,
    pub hard_denial_max: i64,
    pub reserve_enabled: bool,
    pub reserve_percentile: usize,
    pub reserve_star_value: i64,
    pub reserve_cutoff_offset: i64,
    pub search_depth: usize,
    pub search_nodes: usize,
    pub deep_searches: usize,
    pub pimc_samples: usize,
}
impl Default for AiConfig { fn default() -> Self { Self::hard_v1() } }
impl AiConfig {
    pub fn hard_v2() -> Self {
        Self {
            strategic: true,
            search_depth: 2,
            search_nodes: 36,
            deep_searches: 6,
            pimc_samples: 8,
            ..Self::hard_v1()
        }
    }

    pub fn for_level(level: AiDifficulty) -> Self {
        if level == AiDifficulty::Hard { Self::hard_v2() } else { Self::hard_v1() }
    }

    pub fn hard_v1() -> Self {
        Self {
            strategic: false,
            hard_star_value: 6,
            hard_bonus_scale: 1,
            hard_synergy_same_anime: 5,
            hard_synergy_slots: 4,
            hard_behind_divisor: 2,
            hard_behind_max: 6,
            hard_noise_span: 3,
            hard_noise_offset: -1,
            hard_value_bias: 2,
            hard_reserve_per_slot: 2,
            hard_cap_star4_num: 2,
            hard_cap_star4_den: 1,
            hard_cap_other_num: 3,
            hard_cap_other_den: 2,
            hard_denial_same_anime: 4,
            hard_denial_slot: 2,
            hard_denial_behind: 2,
            hard_denial_max: 8,
            reserve_enabled: true,
            reserve_percentile: 70,
            reserve_star_value: 6,
            reserve_cutoff_offset: 0,
            search_depth: 3,
            search_nodes: 120,
            deep_searches: 2,
            pimc_samples: 12,
        }
    }
}
#[derive(Debug, Clone)]
pub struct AiPolicy {
    pub difficulty: AiDifficulty,
    pub config: AiConfig,
    pub label: String,
}
impl AiPolicy {
    pub fn new(difficulty: AiDifficulty) -> Self {
        let label = if difficulty == AiDifficulty::Hard { "hard-v2" } else { difficulty.as_str() };
        Self { difficulty, config: AiConfig::for_level(difficulty), label: label.to_string() }
    }
    pub fn hard_v1() -> Self {
        Self { difficulty: AiDifficulty::Hard, config: AiConfig::hard_v1(), label: "hard-v1".to_string() }
    }
    pub fn hard_v2() -> Self {
        Self::new(AiDifficulty::Hard)
    }
    pub fn with_config(difficulty: AiDifficulty, config: AiConfig, label: String) -> Self {
        Self { difficulty, config, label }
    }
}

fn base_stars(data: &GameData, card: &CardData) -> i64 {
    data.characters
        .iter()
        .position(|c| c.id_string() == card.id_string())
        .map(|pos| base_stars_for_index(data, pos))
        .unwrap_or(0)
}

fn effect_bonus(effect: &str) -> i64 {
    match effect {
        "win-current-auction" | "revive-own-destroyed" | "alluka-trade-revive" | "transform-five" => 24,
        "steal-up-to-3-stars" | "steal-3-stars" | "delete-random-rival" | "demon-hunt" | "flame-alchemy"
        | "meruem-execute" | "psychic-destroy-weaker" | "mihawk-slash" | "saitama-punch" | "crush-below" => 16,
        "shield-ally-choice" | "protect-choice" | "protect-buff" | "expand-team-slot" | "extend-slots"
        | "invoke-random-females" | "invoke-random-male" | "invoke-random" | "rudeus-summon" | "invoke-quints"
        | "invoke-naruto" | "invoke-same-anime" | "pay5-invoke-ally" | "invoke-random-1star" => 13,
        "dice-points" | "dice-stars" | "dice-money" | "conditional-double-mihawk" | "conditional-plus1-no-kurapika"
        | "bankai" | "retumbar" => 10,
        _ => 7,
    }
}

fn ai_effect_forbidden(effect: &str) -> bool {
    matches!(effect, "send-last-won" | "switch-team-self" | "split-money" | "odokawa-discard")
}

fn ai_effect_heuristic_risky(effect: &str) -> bool {
    matches!(effect,
        "alluka-trade-revive" | "explosion-both" | "transform-own" | "netero-sacrifice"
        | "dazai-sacrifice" | "cavalry-charge" | "pay5-mana-up" | "coin-steal-money"
        | "self-taunt"
    )
}

fn card_value(data: &GameData, card: &CardData) -> i64 {
    let stars = base_stars(data, card).max(1);
    let ability = ability_for(data, card, None);
    let bonus = ability.as_ref().map(|a| effect_bonus(&a.effect)).unwrap_or(0);
    stars * 10 + bonus
}

fn ability_bid_note(data: &GameData, card: &CardData) -> i64 {
    ability_for(data, card, None).map(|a| effect_bonus(&a.effect)).unwrap_or(0)
}

/// Puja máxima razonable: estrellas y habilidad, con un pequeño ruido determinista.
fn own_animes(game: &Game, pid: usize) -> HashSet<String> {
    let mut out: HashSet<String> = HashSet::new();
    for (i, r) in game.results.iter().enumerate() {
        if r.winner == Some(pid) && !r.destroyed { if let Some(o) = game.openings.get(i) { out.insert(o.anime.to_lowercase()); } }
    }
    for inv in game.invoked.get(pid).map(|v| v.as_slice()).unwrap_or(&[]) {
        if !inv.destroyed { out.insert(inv.card.anime.to_lowercase()); }
    }
    out
}

fn hard_denial_bonus_with(data: &GameData, game: &Game, card: &CardData, pid: usize, cfg: &AiConfig) -> i64 {
    let rival = 1 - pid;
    let mut bonus = 0;
    if own_animes(game, rival).contains(&card.anime.to_lowercase()) { bonus += cfg.hard_denial_same_anime; }
    let rival_owned = game.results.iter().enumerate().filter(|(i, r)| *i != game.index && r.winner == Some(rival) && !r.destroyed).count();
    if rival_owned < game.max_items as usize { bonus += cfg.hard_denial_slot; }
    if raw_points(data, game, rival) + 2 >= raw_points(data, game, pid) { bonus += cfg.hard_denial_behind; }
    bonus.clamp(0, cfg.hard_denial_max.max(0))
}

fn hard_denial_bonus(data: &GameData, game: &Game, card: &CardData, pid: usize) -> i64 {
    hard_denial_bonus_with(data, game, card, pid, &AiConfig::default())
}

fn money_value_with(data: &GameData, game: &Game, card: &CardData, pid: usize, cfg: &AiConfig) -> i64 {
    let stars = base_stars(data, card).max(0);
    let bonus = ability_bid_note(data, card);
    let animes = own_animes(game, pid);
    let owned = game.results.iter().enumerate().filter(|(i, r)| *i != game.index && r.winner == Some(pid) && !r.destroyed).count();
    let slots_left = (game.max_items as usize).saturating_sub(owned);
    let effect = ability_for(data, card, None).map(|a| a.effect).unwrap_or_default();
    let mut val = stars.saturating_mul(cfg.hard_star_value) + bonus.saturating_mul(cfg.hard_bonus_scale) + hard_denial_bonus_with(data, game, card, pid, cfg);
    if animes.contains(&card.anime.to_lowercase()) { val += cfg.hard_synergy_same_anime; }
    if slots_left > 1 && (effect.starts_with("invoke-") || effect == "rudeus-summon" || effect == "revive-own-destroyed") { val += cfg.hard_synergy_slots; }
    val
}

fn money_value(data: &GameData, game: &Game, card: &CardData, pid: usize) -> i64 {
    money_value_with(data, game, card, pid, &AiConfig::default())
}

fn willingness_with(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty, cfg: &AiConfig) -> i64 {
    let Some(card) = game.openings.get(game.index) else { return 0; };
    let hard = level == AiDifficulty::Hard;
    let star_value = if hard { cfg.hard_star_value } else { 6 };
    let stars = base_stars(data, card).max(0);
    let bonus = ability_bid_note(data, card).saturating_mul(if hard { cfg.hard_bonus_scale } else { 1 });
    let animes = own_animes(game, pid);
    let same_anime = if hard { cfg.hard_synergy_same_anime } else { 5 };
    let slots_synergy = if hard { cfg.hard_synergy_slots } else { 4 };
    let mut synergy = 0i64;
    if animes.contains(&card.anime.to_lowercase()) { synergy += same_anime; }
    let owned = game.results.iter().enumerate().filter(|(i, r)| *i != game.index && r.winner == Some(pid) && !r.destroyed).count();
    let slots_left = (game.max_items as usize).saturating_sub(owned);
    let effect = ability_for(data, card, None).map(|a| a.effect).unwrap_or_default();
    if slots_left > 1 && (effect.starts_with("invoke-") || effect == "rudeus-summon" || effect == "revive-own-destroyed") { synergy += slots_synergy; }
    let mine = raw_points(data, game, pid);
    let rival = raw_points(data, game, 1 - pid);
    let behind_div = if hard { cfg.hard_behind_divisor.max(1) } else { 2 };
    let behind_max = if hard { cfg.hard_behind_max.max(0) } else { 6 };
    let behind = if mine < rival { ((rival - mine) / behind_div).clamp(0, behind_max) } else { 0 };
    let noise = match level {
        AiDifficulty::Easy => ((rng() * 9.0).floor() as i64) - 4,
        AiDifficulty::Normal => ((rng() * 5.0).floor() as i64) - 2,
        AiDifficulty::Hard => {
            if cfg.hard_noise_span <= 0 { 0 } else { ((rng() * cfg.hard_noise_span as f64).floor() as i64) + cfg.hard_noise_offset }
        }
    };
    let value_bias = match level { AiDifficulty::Easy => -3, AiDifficulty::Normal => 0, AiDifficulty::Hard => cfg.hard_value_bias };
    let denial = if hard { hard_denial_bonus_with(data, game, card, pid, cfg) } else { 0 };
    let raw = stars.saturating_mul(star_value) + bonus + synergy + behind + denial + noise + value_bias;
    let saldo = saldo_before(game, pid, game.index).max(0);
    if state.active_infinite[pid] { return raw.max(1).min(9999); }
    let slots_need = slots_left.max(1) as i64;
    let reserve = (slots_need - 1) * if hard { cfg.hard_reserve_per_slot } else { 2 };
    let fair = (saldo / slots_need).max(1);
    let ratio = |num: i64, den: i64| -> i64 { if den <= 0 { 0 } else { (fair.saturating_mul(num)) / den } };
    let cap = match level {
        AiDifficulty::Easy => saldo.max(1),
        AiDifficulty::Normal => (saldo - reserve).max(1).min(fair * 3),
        AiDifficulty::Hard => {
            let mult = if stars >= 4 { ratio(cfg.hard_cap_star4_num, cfg.hard_cap_star4_den) } else { ratio(cfg.hard_cap_other_num, cfg.hard_cap_other_den) };
            (saldo - reserve).max(1).min(mult.max(0))
        }
    };
    raw.max(1).min(cap.max(1))
}

fn willingness(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> i64 {
    willingness_with(data, game, state, pid, rng, level, &AiConfig::default())
}

fn next_min_bid(current: i64, even: bool, min_base: i64) -> i64 {
    let next = if even { ((current.max(0) / 2) + 1) * 2 } else { current + 1 };
    next.max(min_base)
}

/// Decide la acción de puja por turnos de la IA.
pub fn auction_choice(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> AiAuctionAction {
    auction_choice_policy(data, game, state, pid, rng, AiDifficulty::Normal, &AiConfig::default())
}

fn hard_card_quality_with(data: &GameData, card: &CardData, cfg: &AiConfig) -> i64 {
    base_stars(data, card).saturating_mul(cfg.reserve_star_value) + ability_bid_note(data, card)
}

fn hard_card_quality(data: &GameData, card: &CardData) -> i64 {
    hard_card_quality_with(data, card, &AiConfig::default())
}

thread_local! {
    static HARD_QUALITY_CACHE: std::cell::RefCell<Option<((usize, i64, i64), i64)>> = std::cell::RefCell::new(None);
}

fn hard_quality_cutoff_with(data: &GameData, cfg: &AiConfig) -> i64 {
    let pct = cfg.reserve_percentile.min(100);
    let key = (pct, cfg.reserve_star_value, cfg.reserve_cutoff_offset);
    HARD_QUALITY_CACHE.with(|cell| {
        if let Some((k, v)) = *cell.borrow() { if k == key { return v; } }
        let mut vals: Vec<i64> = data.characters.iter()
            .filter(|c| ability_for(data, c, None).is_some())
            .map(|c| hard_card_quality_with(data, c, cfg))
            .collect();
        vals.sort_unstable();
        let cut = if vals.is_empty() { i64::MIN } else {
            let idx = ((vals.len() * pct) / 100).min(vals.len().saturating_sub(1));
            vals[idx].saturating_add(cfg.reserve_cutoff_offset)
        };
        *cell.borrow_mut() = Some((key, cut));
        cut
    })
}

fn hard_quality_cutoff(data: &GameData) -> i64 {
    hard_quality_cutoff_with(data, &AiConfig::default())
}

fn hard_should_reserve_slot_with(data: &GameData, game: &Game, pid: usize, _worth: i64, cfg: &AiConfig) -> bool {
    if !cfg.reserve_enabled { return false; }
    let Some(card) = game.openings.get(game.index) else { return false; };
    let owned = game.results.iter().enumerate().filter(|(i, r)| *i != game.index && r.winner == Some(pid) && !r.destroyed).count();
    if owned >= game.max_items as usize { return false; }
    hard_card_quality_with(data, card, cfg) < hard_quality_cutoff_with(data, cfg)
}

fn hard_should_reserve_slot(data: &GameData, game: &Game, pid: usize, worth: i64) -> bool {
    hard_should_reserve_slot_with(data, game, pid, worth, &AiConfig::default())
}

pub fn auction_choice_level(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> AiAuctionAction {
    auction_choice_policy(data, game, state, pid, rng, level, &AiConfig::for_level(level))
}

pub fn auction_choice_policy(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty, cfg: &AiConfig) -> AiAuctionAction {
    if pid > 1 { return AiAuctionAction::Pass; }
    if level == AiDifficulty::Hard && cfg.strategic {
        return strategic::spoken(data, game, state, pid, cfg);
    }
    let idx = game.index;
    let Some(auction) = game.auction.as_ref().filter(|a| a.round == idx && a.turn == pid) else {
        return AiAuctionAction::Pass;
    };
    if game.finished || is_resolved(&game.results[idx]) || !can_player_win(game, pid, idx) {
        return AiAuctionAction::Pass;
    }
    let even = rival_even_restricted(data, game, pid);
    let min_base = if even { 2 } else { 1 };
    let saldo = saldo_before(game, pid, idx).max(0);
    let max_bid = if state.active_infinite[pid] { 9999 } else if even { (saldo / 2) * 2 } else { saldo };
    if max_bid < min_base { return AiAuctionAction::Pass; }
    let mut worth = willingness_with(data, game, state, pid, rng, level, cfg).min(max_bid);
    if level == AiDifficulty::Hard && hard_should_reserve_slot_with(data, game, pid, worth, cfg) {
        worth = min_base;
    }
    match auction.leader {
        None => {
            let bid = if state.active_infinite[pid] { 9999 } else { min_base };
            AiAuctionAction::Bid(bid)
        }
        Some(leader) if leader == pid => AiAuctionAction::Pass,
        Some(_) => {
            if state.active_infinite[pid] && worth >= min_base { return AiAuctionAction::Bid(9999); }
            if worth < min_base { return AiAuctionAction::Pass; }
            let next = next_min_bid(auction.amount, even, min_base);
            if next > worth || next > max_bid || next <= auction.amount { return AiAuctionAction::Pass; }
            AiAuctionAction::Bid(next)
        }
    }
}


/// Puja a ciegas de la IA. Devuelve 0 si no puede o no quiere pujar.
pub fn blind_bid(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> i64 {
    blind_bid_policy(data, game, state, pid, rng, AiDifficulty::Normal, &AiConfig::default())
}

pub fn blind_bid_level(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> i64 {
    blind_bid_policy(data, game, state, pid, rng, level, &AiConfig::for_level(level))
}

pub fn blind_bid_policy(data: &GameData, game: &Game, state: &AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty, cfg: &AiConfig) -> i64 {
    if pid > 1 { return 0; }
    if level == AiDifficulty::Hard && cfg.strategic {
        return strategic::blind(data, game, state, pid, cfg);
    }
    let idx = game.index;
    if game.finished || !can_player_win(game, pid, idx) { return 0; }
    let even = rival_even_restricted(data, game, pid);
    let min_base = if even { 2 } else { 1 };
    let saldo = saldo_before(game, pid, idx).max(0);
    let max_bid = if state.active_infinite[pid] { 9999 } else if even { (saldo / 2) * 2 } else { saldo };
    if max_bid < min_base { return 0; }
    let worth = willingness_with(data, game, state, pid, rng, level, cfg).min(max_bid);
    if worth < min_base { return 0; }
    if state.active_infinite[pid] { return 9999; }
    if level != AiDifficulty::Hard {
        let mut bid = worth;
        if even && bid % 2 != 0 { bid -= 1; }
        return bid.clamp(min_base, max_bid);
    }
    let samples = cfg.pimc_samples.max(1);
    let mut opp_bids = Vec::with_capacity(samples);
    let mut model_rng = XorShift(search_seed(game, state, 1 - pid) ^ 0xB5297A4D);
    let mut sample_rng = || model_rng.next_f64();
    for _ in 0..samples {
        let o = blind_bid_level(data, game, state, 1 - pid, &mut sample_rng, AiDifficulty::Normal);
        opp_bids.push(o.max(0));
    }
    let card = game.openings.get(game.index);
    let true_value = card.map(|c| money_value_with(data, game, c, pid, cfg)).unwrap_or(worth);
    let mut candidates = vec![min_base, if even { (worth / 2) * 2 } else { worth }];
    for &o in &opp_bids {
        let beat = if even { ((o.max(0) / 2) + 1) * 2 } else { o.max(0) + 1 };
        if beat >= min_base && beat <= worth { candidates.push(beat); }
        let just_below = if even { (o.max(0) / 2) * 2 } else { o.max(0) - 1 };
        if just_below >= min_base && just_below <= worth { candidates.push(just_below); }
    }
    candidates.sort_unstable();
    candidates.dedup();
    let mut best_bid = 0i64;
    let mut best_ev = f64::NEG_INFINITY;
    for b in candidates {
        if b < min_base || b > max_bid || b > worth || (even && b % 2 != 0) { continue; }
        let mut ev = 0.0f64;
        for &o in &opp_bids {
            if b > o { ev += (true_value - b) as f64; }
            else if b < o { ev -= 0.5; }
        }
        if ev > best_ev + 1e-9 || ((ev - best_ev).abs() <= 1e-9 && b < best_bid) {
            best_ev = ev; best_bid = b;
        }
    }
    if best_ev > 0.0 && best_bid >= min_base { best_bid.clamp(min_base, max_bid) } else { 0 }
}

/// Aplica un pase de puja por turnos: cierra la ronda, elige ganador y ejecuta el pipeline.
pub fn apply_auction_pass(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> Result<(usize, i64), String> {
    let idx = game.index;
    let (winner, amount) = crate::state::auction_pass(game, pid)?;
    game.bids[idx][winner] = amount;
    if !crate::state::record_winner(game, winner, idx, state.active_infinite[winner]) {
        return Err("No se pudo cerrar la puja.".to_string());
    }
    crate::engine::on_round_resolved(data, game, state, idx, rng);
    crate::engine::end_of_round_with_rng(data, game, state, rng);
    crate::engine::refresh_manual_pendings(data, game, state);
    Ok((winner, amount))
}

fn target_owner(t: &Targeting, pid: usize) -> usize {
    match t.effect.as_str() {
        "cavalry-charge" | "geass-transfer" => if t.phase.as_deref() == Some("enemy") { 1 - pid } else { pid },
        "protect-choice" | "swap-one-anime" | "revive-own-destroyed" | "alluka-trade-revive" | "equalize-ally-points"
        | "marco-heal" | "koro-teach" | "protect-buff" | "odokawa-discard" | "askeladd-double" | "kuroko-discount"
        | "shield-ally-choice" | "ging-bless" => pid,
        _ => 1 - pid,
    }
}

fn target_score(data: &GameData, game: &Game, state: &AbilityState, owner: usize, slot: Option<usize>, invoked: Option<usize>, pid: usize) -> i64 {
    let card = match (slot, invoked) {
        (Some(i), _) => game.openings.get(i),
        (None, Some(j)) => game.invoked.get(owner).and_then(|v| v.get(j)).map(|x| &x.card),
        _ => None,
    };
    let Some(card) = card else { return i64::MIN; };
    let ally = owner == pid;
    let threat_bonus = ability_for(data, card, None).map(|a| effect_bonus(&a.effect)).unwrap_or(0);
    let (stars, bonus) = if let Some(i) = slot {
        let mut rr = game.results.get(i).cloned().unwrap_or_default();
        (card_stars(data, game, card, owner, &mut rr), threat_bonus)
    } else if let Some(j) = invoked {
        let base = base_stars(data, card);
        let actual = game.invoked.get(owner).and_then(|v| v.get(j)).map(|inv| inv.stars.unwrap_or(base) + inv.star_delta + inv.bonus_points).unwrap_or(base);
        (actual, threat_bonus)
    } else { (base_stars(data, card), threat_bonus) };
    let mut score = stars * 10 + bonus;
    if let Some(i) = slot {
        let r = game.results.get(i);
        let alive = r.map(|x| !x.destroyed).unwrap_or(false);
        if ally && alive { score += 2; }
        if !ally { score += if alive { 4 } else { -20 }; }
        if r.map(|x| x.shield).unwrap_or(false) { score -= 3; }
        if r.map(|x| x.taunt).unwrap_or(false) && !ally { score += 2; }
        if state.protected_ids.get(owner).map(|v| v.contains(&card.id_string())).unwrap_or(false) { score -= 4; }
    } else if let Some(j) = invoked {
        if let Some(inv) = game.invoked.get(owner).and_then(|v| v.get(j)) {
            if inv.destroyed { score -= 20; }
            if inv.shield { score -= 3; }
            if inv.taunt && !ally { score += 2; }
        }
    }
    score
}

fn pick_target(data: &GameData, game: &Game, state: &AbilityState, targeting: &Targeting, actor: usize) -> Option<(Option<usize>, Option<usize>)> {
    let expected = target_owner(targeting, actor);
    let mut best: Option<(i64, Option<usize>, Option<usize>)> = None;
    let mut consider = |owner: usize, slot: Option<usize>, invoked: Option<usize>| {
        let ok = match (slot, invoked) {
            (Some(i), _) => card_targetable_by_taunt(data, game, state, targeting, owner, Some(i), None),
            (None, Some(j)) => card_targetable_by_taunt(data, game, state, targeting, owner, None, Some(j)),
            _ => false,
        };
        if !ok { return; }
        let mut score = target_score(data, game, state, owner, slot, invoked, actor);
        if owner == expected { score += 1000; }
        if best.map(|b| score > b.0).unwrap_or(true) {
            best = Some((score, slot, invoked));
        }
    };
    for owner in 0..2 {
        for i in 0..game.results.len() {
            consider(owner, Some(i), None);
        }
        for j in 0..game.invoked.get(owner).map(|v| v.len()).unwrap_or(0) {
            consider(owner, None, Some(j));
        }
    }
    best.map(|(_, s, i)| (s, i))
}

fn resolve_targeting(data: &GameData, game: &mut Game, state: &mut AbilityState, mut targeting: Targeting, actor: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    for _ in 0..16 {
        let Some((slot, invoked)) = pick_target(data, game, state, &targeting, actor) else { return false; };
        let res = match (slot, invoked) {
            (Some(i), _) => resolve_target(data, game, state, &mut targeting, i, rng),
            (None, Some(j)) => resolve_invoked_target_mut(data, game, state, &mut targeting, j, rng),
            _ => return false,
        };
        match res {
            Ok(ResolveOutcome::Done) => return true,
            Ok(ResolveOutcome::KeepTargeting) => continue,
            Err(_) => return false,
        }
    }
    false
}

/// Resuelve los objetivos automáticos pendientes de la IA (Shinji, escudos, etc.).
pub fn resolve_auto_targeting(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let mut any = false;
    for _ in 0..16 {
        let Some(t) = state.auto_targeting.clone() else { break; };
        if t.pid != pid { break; }
        state.auto_targeting.take();
        if resolve_targeting(data, game, state, t, pid, rng) {
            any = true;
        } else {
            break;
        }
    }
    any
}

fn playable_pending(data: &GameData, game: &Game, state: &AbilityState, pid: usize, tried: &HashSet<(String, String)>) -> Option<(String, String)> {
    let mut best: Option<(i64, String, String)> = None;
    for p in &state.pending[pid] {
        let key = (p.id.clone(), p.effect.clone());
        if tried.contains(&key) { continue; }
        if ai_effect_forbidden(&p.effect) || ai_effect_heuristic_risky(&p.effect) { continue; }
        if !can_use_ability_now(game, state, pid, &p.effect) { continue; }
        if !has_live_source(game, pid, &p.id) { continue; }
        let cost = pending_mana_cost(data, game, state, pid, p);
        if cost > game.mana[pid] { continue; }
        let prio = effect_bonus(&p.effect) + base_stars(data, &game.openings.iter().find(|c| c.id_string() == p.id).cloned().unwrap_or_else(|| CardData {
            id: serde_json::Value::String(p.id.clone()),
            name: String::new(), anime: String::new(), image: String::new(), gender: String::new(), favorites: 0, year: None,
        }));
        if best.as_ref().map(|b| prio > b.0).unwrap_or(true) {
            best = Some((prio, p.id.clone(), p.effect.clone()));
        }
    }
    best.map(|(_, id, effect)| (id, effect))
}

fn has_live_source(game: &Game, pid: usize, id: &str) -> bool {
    if game.openings.iter().enumerate().any(|(i, c)| c.id_string() == id && game.results.get(i).map(|r| r.winner == Some(pid) && !r.destroyed).unwrap_or(false)) {
        return true;
    }
    game.invoked.get(pid).map(|list| list.iter().any(|inv| inv.card.id_string() == id && !inv.destroyed)).unwrap_or(false)
}

fn position_score(data: &GameData, game: &Game, state: &AbilityState, pid: usize) -> i64 {
    let mine = raw_points(data, game, pid);
    let rival = raw_points(data, game, 1 - pid);
    let mut score = mine * 10 - rival * 9;
    score += game.mana[pid] * 3 + game.max_mana[pid] * 2;
    score += saldo_before(game, pid, game.results.len()) / 2;
    for (i, r) in game.results.iter().enumerate() {
        if r.winner == Some(pid) && !r.destroyed {
            if r.shield { score += 2; }
            if state.protected_ids.get(pid).map(|v| v.contains(&game.openings[i].id_string())).unwrap_or(false) { score += 2; }
        }
    }
    if state.active_infinite[pid] { score += 8; }
    if state.active_double[pid] { score += 6; }
    if game.finished {
        score += if mine > rival { 10000 } else if mine < rival { -10000 } else { 0 };
    }
    score
}

fn search_seed(game: &Game, state: &AbilityState, pid: usize) -> u64 {
    let mut h = 0x9E3779B97F4A7C15u64
        ^ (game.index as u64).wrapping_mul(0xBF58476D1CE4E5B9)
        ^ (pid as u64).wrapping_mul(0x94D049BB133111EB);
    h ^= state.history.len() as u64;
    h ^= game.mana[pid].wrapping_mul(31) as u64;
    h
}

fn legal_target_candidates(data: &GameData, game: &Game, state: &AbilityState, targeting: &Targeting, actor: usize) -> Vec<(Option<usize>, Option<usize>)> {
    let expected = target_owner(targeting, actor);
    let mut out: Vec<(i64, Option<usize>, Option<usize>)> = Vec::new();
    let mut consider = |owner: usize, slot: Option<usize>, invoked: Option<usize>| {
        let ok = match (slot, invoked) {
            (Some(i), _) => card_targetable_by_taunt(data, game, state, targeting, owner, Some(i), None),
            (None, Some(j)) => card_targetable_by_taunt(data, game, state, targeting, owner, None, Some(j)),
            _ => false,
        };
        if !ok { return; }
        let mut sc = target_score(data, game, state, owner, slot, invoked, actor);
        if owner == expected { sc += 10000; }
        out.push((sc, slot, invoked));
    };
    for owner in 0..2 {
        for i in 0..game.results.len() { consider(owner, Some(i), None); }
        for j in 0..game.invoked.get(owner).map(|v| v.len()).unwrap_or(0) { consider(owner, None, Some(j)); }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().take(4).map(|(_, s, i)| (s, i)).collect()
}

fn resolve_chosen_target(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: Targeting, slot: Option<usize>, invoked: Option<usize>, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let mut t = targeting;
    let res = match (slot, invoked) {
        (Some(i), _) => resolve_target(data, game, state, &mut t, i, rng),
        (None, Some(j)) => resolve_invoked_target_mut(data, game, state, &mut t, j, rng),
        _ => return resolve_targeting(data, game, state, t, pid, rng),
    };
    match res {
        Ok(ResolveOutcome::Done) => true,
        Ok(ResolveOutcome::KeepTargeting) => resolve_targeting(data, game, state, t, pid, rng),
        Err(_) => resolve_targeting(data, game, state, t, pid, rng),
    }
}

fn search_best_action(
    data: &GameData,
    game: &Game,
    state: &AbilityState,
    pid: usize,
    tried: &HashSet<(String, String)>,
    depth: usize,
    seed: u64,
    nodes: &mut usize,
) -> (i64, Option<(usize, Option<(Option<usize>, Option<usize>)>)>) {
    let base = position_score(data, game, state, pid);
    if depth == 0 || *nodes == 0 { return (base, None); }
    let mut best_score = base;
    let mut best_action: Option<(usize, Option<(Option<usize>, Option<usize>)>)> = None;
    let count = state.pending[pid].len();
    'pending: for pos in 0..count {
        if *nodes == 0 { break; }
        let p = state.pending[pid][pos].clone();
        let key = (p.id.clone(), p.effect.clone());
        if tried.contains(&key) { continue; }
        if ai_effect_forbidden(&p.effect) { continue; }
        if !can_use_ability_now(game, state, pid, &p.effect) { continue; }
        if !has_live_source(game, pid, &p.id) { continue; }
        if pending_mana_cost(data, game, state, pid, &p) > game.mana[pid] { continue; }
        *nodes = nodes.saturating_sub(1);
        let mut g0 = game.clone();
        let mut st0 = state.clone();
        let mut local_tried = tried.clone();
        local_tried.insert(key);
        let mut x = XorShift(seed ^ (pos as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15));
        let mut sim_rng = || x.next_f64();
        match activate_manual_ability(data, &mut g0, &mut st0, pid, pos, &mut sim_rng) {
            Err(_) => continue,
            Ok(ActivationOutcome::Direct) => {
                resolve_auto_targeting(data, &mut g0, &mut st0, pid, &mut sim_rng);
                let (sc, _) = if depth > 1 {
                    search_best_action(data, &g0, &st0, pid, &local_tried, depth - 1, seed.wrapping_add(pos as u64 * 97 + 13), nodes)
                } else {
                    (position_score(data, &g0, &st0, pid), None)
                };
                if sc > best_score { best_score = sc; best_action = Some((pos, None)); }
            }
            Ok(ActivationOutcome::NeedsTargeting(t)) => {
                let candidates = legal_target_candidates(data, &g0, &st0, &t, pid);
                if candidates.is_empty() { continue; }
                let mut best_choice: Option<(i64, (Option<usize>, Option<usize>))> = None;
                for (ci, (slot, invoked)) in candidates.into_iter().enumerate() {
                    if *nodes == 0 { break 'pending; }
                    *nodes = nodes.saturating_sub(1);
                    let mut g2 = g0.clone();
                    let mut st2 = st0.clone();
                    let mut x2 = XorShift(seed ^ (pos as u64 + 11).wrapping_mul(0x9E3779B97F4A7C15) ^ (ci as u64 + 1));
                    let mut rng2 = || x2.next_f64();
                    if !resolve_chosen_target(data, &mut g2, &mut st2, t.clone(), slot, invoked, pid, &mut rng2) { continue; }
                    resolve_auto_targeting(data, &mut g2, &mut st2, pid, &mut rng2);
                    let sc = if depth > 1 {
                        search_best_action(data, &g2, &st2, pid, &local_tried, depth - 1, seed.wrapping_add((pos * 100 + ci) as u64 * 131 + 7), nodes).0
                    } else {
                        position_score(data, &g2, &st2, pid)
                    };
                    if best_choice.as_ref().map(|b| sc > b.0).unwrap_or(true) {
                        best_choice = Some((sc, (slot, invoked)));
                    }
                }
                if let Some((sc, choice)) = best_choice {
                    if sc > best_score { best_score = sc; best_action = Some((pos, Some(choice))); }
                }
            }
        }
    }
    (best_score, best_action)
}

/// Juega el turno de habilidades de la IA y luego pasa turno. Devuelve true si actuó o pasó.
pub fn ai_play_phase(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    ai_play_phase_level(data, game, state, pid, rng, AiDifficulty::Normal)
}

pub fn ai_play_phase_level(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> bool {
    ai_play_phase_policy(data, game, state, pid, rng, level, &AiConfig::for_level(level))
}

pub fn ai_play_phase_policy(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty, cfg: &AiConfig) -> bool {
    let idx = game.index;
    if pid > 1 || game.results.get(idx).map(|r| !is_resolved(r)).unwrap_or(true) {
        return false;
    }
    if state.turn_active != pid || state.turn_passed.get(pid).copied().unwrap_or(true) {
        return false;
    }
    if level == AiDifficulty::Hard && cfg.strategic {
        return strategic::play_phase(data, game, state, pid, rng, cfg);
    }
    let mut acted = resolve_auto_targeting(data, game, state, pid, rng);
    let mut tried: HashSet<(String, String)> = HashSet::new();
    let mut deep_searches = 0usize;
    for _ in 0..24 {
        if state.turn_active != pid || state.turn_passed[pid] { break; }
        if level == AiDifficulty::Hard && deep_searches < cfg.deep_searches {
            let seed = search_seed(game, state, pid);
            let mut nodes = cfg.search_nodes;
            let (_, best) = search_best_action(data, game, state, pid, &tried, cfg.search_depth, seed, &mut nodes);
            if let Some((pos, chosen)) = best {
                if let Some(p) = state.pending[pid].get(pos).cloned() {
                    tried.insert((p.id.clone(), p.effect.clone()));
                }
                deep_searches += 1;
                match activate_manual_ability(data, game, state, pid, pos, rng) {
                    Ok(ActivationOutcome::Direct) => {
                        acted = true;
                        resolve_auto_targeting(data, game, state, pid, rng);
                    }
                    Ok(ActivationOutcome::NeedsTargeting(t)) => {
                        let ok = match chosen {
                            Some((slot, invoked)) => resolve_chosen_target(data, game, state, t, slot, invoked, pid, rng),
                            None => resolve_targeting(data, game, state, t, pid, rng),
                        };
                        acted = acted || ok;
                        resolve_auto_targeting(data, game, state, pid, rng);
                    }
                    Err(_) => {}
                }
                continue;
            }
        }
        let Some((id, effect)) = playable_pending(data, game, state, pid, &tried) else { break; };
        if level == AiDifficulty::Easy && effect_bonus(&effect) < 13 && game.mana[pid] < 5 { tried.insert((id.clone(), effect.clone())); continue; }
        tried.insert((id.clone(), effect.clone()));
        let Some(pos) = state.pending[pid].iter().position(|p| p.id == id && p.effect == effect) else { continue; };
        match activate_manual_ability(data, game, state, pid, pos, rng) {
            Ok(ActivationOutcome::Direct) => {
                acted = true;
                resolve_auto_targeting(data, game, state, pid, rng);
            }
            Ok(ActivationOutcome::NeedsTargeting(t)) => {
                let ok = resolve_targeting(data, game, state, t, pid, rng);
                acted = acted || ok;
                resolve_auto_targeting(data, game, state, pid, rng);
            }
            Err(_) => {}
        }
    }
    if state.turn_active == pid && !state.turn_passed[pid] {
        if can_use_ability_now(game, state, pid, "discard-nanami") {
            if has_live_source(game, pid, "133704") && discard_nanami(data, game, state, pid, rng).is_some() {
                acted = true;
            }
        }
    }
    if state.turn_active == pid && !state.turn_passed[pid] {
        pass_turn_phase(data, game, state, pid, rng);
        return true;
    }
    acted
}

/// Strategic automatic targeting for the client; other levels remain unchanged.
pub fn resolve_auto_targeting_level(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> bool {
    if pid > 1 { return false; }
    if level == AiDifficulty::Hard { strategic::auto_targets(data, game, state, pid, rng) }
    else { resolve_auto_targeting(data, game, state, pid, rng) }
}

/// During an open spoken auction, the hard policy can also activate abilities.
pub fn ai_play_bid_abilities_level(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64, level: AiDifficulty) -> bool {
    level == AiDifficulty::Hard && strategic::play_bid_ability(data, game, state, pid, rng, &AiConfig::hard_v2())
}

// ---------- Simulador IA vs IA ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimCardSample {
    pub id: String,
    pub name: String,
    pub anime: String,
    #[serde(default)]
    pub offered: bool,
    pub bought: bool,
    pub buyer: Option<usize>,
    pub price: Option<i64>,
    pub final_owner: Option<usize>,
    #[serde(default)]
    pub teammates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimGame {
    pub seed: u64,
    pub mode: String,
    pub winner: Option<usize>,
    pub points: [i64; 2],
    pub rounds: usize,
    pub samples: Vec<SimCardSample>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimCardAgg {
    pub id: String,
    pub name: String,
    pub anime: String,
    pub appearances: u64,
    pub bought: u64,
    pub price_sum: i64,
    pub buyer_wins: u64,
    pub owner_wins: u64,
    pub owned: u64,
    pub invoked_only: u64,
    pub team_winrate_sum: f64,
    pub team_links: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimCardReport {
    pub id: String,
    pub name: String,
    pub anime: String,
    pub appearances: u64,
    pub bought: u64,
    pub avg_price: f64,
    pub buyer_winrate: f64,
    pub owned: u64,
    pub owner_winrate: f64,
    pub team_avg_winrate: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimStats {
    pub games: u64,
    pub p0_wins: u64,
    pub p1_wins: u64,
    pub draws: u64,
    pub total_rounds: u64,
    pub total_points: [i64; 2],
    pub cards: Vec<SimCardReport>,
}

struct XorShift(u64);
impl XorShift {
    fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

fn finish_round_pipeline(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64, policies: &[AiPolicy; 2]) {
    for _ in 0..16 {
        let idx = game.index;
        let resolved = game.results.get(idx).map(is_resolved).unwrap_or(false);
        if !resolved || game.finished || state.turn_passed.iter().all(|x| *x) {
            break;
        }
        let pid = state.turn_active.min(1);
        if state.turn_passed[pid] {
            state.turn_active = 1 - pid;
            continue;
        }
        let before = game.index;
        ai_play_phase_policy(data, game, state, pid, rng, policies[pid].difficulty, &policies[pid].config);
        if game.index != before || game.finished {
            break;
        }
    }
}

/// Simula una partida completa IA vs IA con semilla reproducible.
pub fn simulate_game(data: &GameData, seed: u64, mode: &str) -> SimGame {
    simulate_game_levels(data, seed, mode, [AiDifficulty::Normal, AiDifficulty::Normal])
}

pub fn simulate_game_levels(data: &GameData, seed: u64, mode: &str, levels: [AiDifficulty; 2]) -> SimGame {
    simulate_game_policies(data, seed, mode, [AiPolicy::new(levels[0]), AiPolicy::new(levels[1])])
}

pub fn simulate_game_policies(data: &GameData, seed: u64, mode: &str, policies: [AiPolicy; 2]) -> SimGame {
    let mut rng = XorShift(if seed == 0 { 0x9E3779B97F4A7C15 } else { seed });
    let pool: Vec<CardData> = data.characters.iter().filter(|c| ability_for(data, c, None).is_some()).cloned().collect();
    let starter = (rng.next_f64() * 2.0).floor() as usize % 2;
    let mut rng_fn = || rng.next_f64();
    let opts = GameOptions {
        count: Some(pool.len()),
        starting_money: Some(30),
        starting_mana: Some(5),
        max_items: Some(5),
        mode: Some(mode.to_string()),
        clip_mode: Some("drop".to_string()),
        start_order: Some("loser".to_string()),
        pool_label: Some("Simulación".to_string()),
        ..Default::default()
    };
    let mut game = create_game(&["IA-0", "IA-1"], starter, &pool, &mut rng_fn, &opts).expect("partida sim");
    let mut state = AbilityState::new();
    let mut guard = 0usize;
    while !game.finished && guard < 4000 {
        guard += 1;
        let idx = game.index;
        if idx >= game.openings.len() { game.finished = true; break; }
        if game.results.get(idx).map(|r| !is_resolved(r)).unwrap_or(true) {
            if game.mode == "blind" {
                let b0 = blind_bid_policy(data, &game, &state, 0, &mut rng_fn, policies[0].difficulty, &policies[0].config);
                let b1 = blind_bid_policy(data, &game, &state, 1, &mut rng_fn, policies[1].difficulty, &policies[1].config);
                game.bids[idx] = [b0, b1];
                resolve_blind_round(data, &mut game, &mut state, &mut rng_fn);
            } else {
                init_auction(&mut game);
                let mut turn_guard = 0;
                while !is_resolved(&game.results[idx]) && !game.finished && turn_guard < 64 {
                    turn_guard += 1;
                    let Some(a) = game.auction.clone() else { break; };
                    if a.round != idx { break; }
                    let pid = a.turn.min(1);
                    if policies[pid].difficulty == AiDifficulty::Hard && policies[pid].config.strategic
                        && strategic::play_bid_ability(data, &mut game, &mut state, pid, &mut rng_fn, &policies[pid].config) {
                        if !is_resolved(&game.results[idx]) { init_auction(&mut game); }
                        continue;
                    }
                    match auction_choice_policy(data, &game, &state, pid, &mut rng_fn, policies[pid].difficulty, &policies[pid].config) {
                        AiAuctionAction::Bid(amount) => {
                            if auction_place_bid(data, &mut game, &state, pid, amount).is_err() {
                                if apply_auction_pass(data, &mut game, &mut state, pid, &mut rng_fn).is_err() { break; }
                            }
                        }
                        AiAuctionAction::Pass => {
                            if apply_auction_pass(data, &mut game, &mut state, pid, &mut rng_fn).is_err() {
                                mark_unsold(&mut game, idx);
                                break;
                            }
                        }
                    }
                }
            }
        }
        finish_round_pipeline(data, &mut game, &mut state, &mut rng_fn, &policies);
        if game.finished { break; }
        // Si una ronda rara quedó sin resolver, cerrar como no vendida.
        if game.results.get(idx).map(|r| !is_resolved(r)).unwrap_or(false) {
            mark_unsold(&mut game, idx);
        }
    }
    if !game.finished { game.finished = true; }
    let p0 = points_for_player(data, &mut game, 0);
    let p1 = points_for_player(data, &mut game, 1);
    let winner = game.instant_winner.or_else(|| if p0 > p1 { Some(0) } else if p1 > p0 { Some(1) } else { None });
    let mut final_owner: HashMap<String, Option<usize>> = HashMap::new();
    let mut team_ids: [Vec<String>; 2] = [Vec::new(), Vec::new()];
    for pid in 0..2 {
        for e in collection_entries(&game, pid) {
            if e.result.destroyed { continue; }
            let id = e.opening.id_string();
            if !team_ids[pid].iter().any(|x| x == &id) {
                team_ids[pid].push(id.clone());
            }
            // Si una carta fue robada, el dueño con la copia viva manda.
            final_owner.insert(id, Some(pid));
        }
    }
    let mates_for = |owner: Option<usize>, own_id: &str| -> Vec<String> {
        match owner {
            Some(pid) => team_ids[pid].iter().filter(|id| id.as_str() != own_id).cloned().collect(),
            None => Vec::new(),
        }
    };
    let mut samples = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (i, opening) in game.openings.iter().enumerate().take(game.index.saturating_add(1)) {
        let id = opening.id_string();
        if !seen.insert(id.clone()) { continue; }
        let r = game.results.get(i);
        let buyer = r.and_then(|x| x.winner);
        let owner = final_owner.get(&id).cloned().flatten();
        let teammates = mates_for(owner, &id);
        samples.push(SimCardSample {
            id,
            name: opening.name.clone(),
            anime: opening.anime.clone(),
            offered: true,
            bought: buyer.is_some(),
            buyer,
            price: if buyer.is_some() { r.and_then(|x| x.price) } else { None },
            final_owner: owner,
            teammates,
        });
    }
    for pid in 0..2 {
        for inv in &game.invoked[pid] {
            if inv.destroyed { continue; }
            let id = inv.card.id_string();
            if seen.insert(id.clone()) {
                let teammates = mates_for(Some(pid), &id);
                samples.push(SimCardSample {
                    id,
                    name: inv.card.name.clone(),
                    anime: inv.card.anime.clone(),
                    offered: false,
                    bought: false,
                    buyer: None,
                    price: None,
                    final_owner: Some(pid),
                    teammates,
                });
            }
        }
    }
    SimGame { seed, mode: mode.to_string(), winner, points: [p0, p1], rounds: game.index + 1, samples }
}

#[derive(Default)]
struct AggMap(HashMap<String, SimCardAgg>);

impl AggMap {
    fn add_game(&mut self, g: &SimGame) {
        for s in &g.samples {
            let a = self.0.entry(s.id.clone()).or_insert_with(|| SimCardAgg { id: s.id.clone(), name: s.name.clone(), anime: s.anime.clone(), ..Default::default() });
            // Aparición = carta puesta en subasta o invocada viva en una partida.
            a.appearances += 1;
            if !s.offered && s.final_owner.is_some() { a.invoked_only += 1; }
            if let Some(buyer) = s.buyer {
                a.bought += 1;
                a.price_sum += s.price.unwrap_or(0);
                if g.winner == Some(buyer) { a.buyer_wins += 1; }
            }
            if let Some(owner) = s.final_owner {
                a.owned += 1;
                if g.winner == Some(owner) { a.owner_wins += 1; }
            }
        }
    }
}

/// Agrega una lista de partidas simuladas.
pub fn aggregate(games: &[SimGame]) -> SimStats {
    let mut map = AggMap::default();
    let mut stats = SimStats { games: games.len() as u64, ..Default::default() };
    for g in games {
        match g.winner {
            Some(0) => stats.p0_wins += 1,
            Some(1) => stats.p1_wins += 1,
            _ => stats.draws += 1,
        }
        stats.total_rounds += g.rounds as u64;
        stats.total_points[0] += g.points[0];
        stats.total_points[1] += g.points[1];
        map.add_game(g);
    }
    let mut rates_by_id: HashMap<String, f64> = HashMap::new();
    for c in map.0.values() {
        if c.owned > 0 {
            rates_by_id.insert(c.id.clone(), c.owner_wins as f64 / c.owned as f64);
        }
    }
    for g in games {
        for s in &g.samples {
            if s.final_owner.is_none() { continue; }
            if let Some(a) = map.0.get_mut(&s.id) {
                for mate in &s.teammates {
                    if let Some(rate) = rates_by_id.get(mate) {
                        a.team_winrate_sum += *rate;
                        a.team_links += 1;
                    }
                }
            }
        }
    }
    let mut cards: Vec<SimCardAgg> = map.0.into_values().collect();
    cards.sort_by(|a, b| {
        let wa = if a.owned > 0 { a.owner_wins as f64 / a.owned as f64 } else { 0.0 };
        let wb = if b.owned > 0 { b.owner_wins as f64 / b.owned as f64 } else { 0.0 };
        wb.partial_cmp(&wa).unwrap_or(std::cmp::Ordering::Equal).then_with(|| b.appearances.cmp(&a.appearances)).then_with(|| a.id.cmp(&b.id))
    });
    stats.cards = cards.into_iter().map(|c| SimCardReport {
        id: c.id, name: c.name, anime: c.anime,
        appearances: c.appearances, bought: c.bought,
        avg_price: if c.bought > 0 { c.price_sum as f64 / c.bought as f64 } else { 0.0 },
        buyer_winrate: if c.bought > 0 { c.buyer_wins as f64 / c.bought as f64 } else { 0.0 },
        owned: c.owned,
        owner_winrate: if c.owned > 0 { c.owner_wins as f64 / c.owned as f64 } else { 0.0 },
        team_avg_winrate: if c.team_links > 0 { c.team_winrate_sum / c.team_links as f64 } else { 0.0 },
    }).collect();
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_simulates_full_games_both_modes() {
        let data = GameData::load();
        for mode in ["spoken", "blind"] {
            let g = simulate_game(&data, 12345, mode);
            assert!(g.rounds > 0, "sin rondas en {mode}");
            assert!(!g.samples.is_empty(), "sin muestras en {mode}");
            assert!(g.points[0] >= 0 && g.points[1] >= 0);
        }
    }

    #[test]
    fn ai_simulation_is_deterministic() {
        let data = GameData::load();
        let a = simulate_game(&data, 777, "spoken");
        let b = simulate_game(&data, 777, "spoken");
        assert_eq!(a, b);
        let c = simulate_game(&data, 778, "spoken");
        assert_ne!(a.seed, c.seed);
    }

    #[test]
    fn ai_auction_opens_with_minimum_and_passes_when_too_expensive() {
        let data = GameData::load();
        let pool: Vec<CardData> = data.characters.iter().filter(|c| ability_for(&data, c, None).is_some()).take(5).cloned().collect();
        let mut rng = || 0.5f64;
        let opts = GameOptions { count: Some(pool.len()), starting_money: Some(1), starting_mana: Some(5), max_items: Some(5), mode: Some("spoken".to_string()), clip_mode: Some("drop".to_string()), start_order: Some("loser".to_string()), ..Default::default() };
        let mut game = create_game(&["A", "B"], 0, &pool, &mut rng, &opts).expect("game");
        init_auction(&mut game);
        let state = AbilityState::new();
        let a = game.auction.clone().expect("auction");
        let act = auction_choice(&data, &game, &state, a.turn, &mut rng);
        match act {
            AiAuctionAction::Bid(v) => {
                assert!(v >= 1);
                assert!(auction_place_bid(&data, &mut game, &state, a.turn, v).is_ok());
            }
            AiAuctionAction::Pass => panic!("el primero debe pujar si puede"),
        }
    }
}

#[cfg(test)]
mod ai_level_tests {
    use super::*;
    #[test]
    fn difficulty_parse_and_leveled_simulation_deterministic() {
        assert_eq!(AiDifficulty::parse("facil"), AiDifficulty::Easy);
        assert_eq!(AiDifficulty::parse("HARD"), AiDifficulty::Hard);
        assert_eq!(AiDifficulty::default(), AiDifficulty::Normal);
        let data = GameData::load();
        let a = simulate_game_levels(&data, 11, "spoken", [AiDifficulty::Hard, AiDifficulty::Easy]);
        let b = simulate_game_levels(&data, 11, "spoken", [AiDifficulty::Hard, AiDifficulty::Easy]);
        assert_eq!(a, b);
    }

    #[test]
    fn hard_blind_pimc_is_legal_and_deterministic() {
        let data = GameData::load();
        let a = simulate_game_levels(&data, 31, "blind", [AiDifficulty::Hard, AiDifficulty::Normal]);
        let b = simulate_game_levels(&data, 31, "blind", [AiDifficulty::Hard, AiDifficulty::Normal]);
        assert_eq!(a, b);
        let ai = simulate_game_levels(&data, 31, "blind", [AiDifficulty::Hard, AiDifficulty::Hard]);
        assert!(ai.rounds > 0);
    }

    #[test]
    fn aggregate_uses_game_winners_for_rates_and_counts_unsold_appearances() {
        let mk = |winner: Option<usize>, final_owner: Option<usize>, bought: bool| SimCardSample {
            id: "x".to_string(), name: "X".to_string(), anime: "A".to_string(), offered: true,
            bought, buyer: if bought { Some(0) } else { None }, price: if bought { Some(5) } else { None }, final_owner,
            teammates: Vec::new(),
        };
        let g1 = SimGame { seed: 1, mode: "spoken".into(), winner: Some(0), points: [1, 0], rounds: 1, samples: vec![mk(Some(0), Some(0), true), mk(Some(0), None, false)] };
        let g2 = SimGame { seed: 2, mode: "spoken".into(), winner: Some(1), points: [0, 1], rounds: 1, samples: vec![mk(Some(1), Some(1), true), mk(Some(1), None, false)] };
        let st = aggregate(&[g1, g2]);
        let c = &st.cards[0];
        assert_eq!(c.appearances, 4);
        assert_eq!(c.owned, 2);
        assert!((c.buyer_winrate - 0.5).abs() < 1e-9);
        assert!((c.owner_winrate - 1.0).abs() < 1e-9);
    }
    #[test]
    fn aggregate_computes_average_owner_winrate_of_teammates() {
        let smp = |id: &str, winner: Option<usize>, owner: Option<usize>, mates: Vec<&str>| SimCardSample {
            id: id.to_string(), name: id.to_uppercase(), anime: "A".into(), offered: true,
            bought: false, buyer: None, price: None, final_owner: owner,
            teammates: mates.into_iter().map(|s| s.to_string()).collect(),
        };
        let g1 = SimGame { seed: 1, mode: "spoken".into(), winner: Some(0), points: [1, 0], rounds: 1,
            samples: vec![smp("a", Some(0), Some(0), vec!["b"]), smp("b", Some(0), Some(0), vec!["a"])] };
        let g2 = SimGame { seed: 2, mode: "spoken".into(), winner: Some(0), points: [1, 0], rounds: 1,
            samples: vec![smp("b", Some(0), Some(1), vec![])] };
        let st = aggregate(&[g1, g2]);
        let a = st.cards.iter().find(|c| c.id == "a").unwrap();
        let b = st.cards.iter().find(|c| c.id == "b").unwrap();
        assert!((a.owner_winrate - 1.0).abs() < 1e-9);
        assert!((b.owner_winrate - 0.5).abs() < 1e-9);
        assert!((a.team_avg_winrate - 0.5).abs() < 1e-9, "media de companera b");
        assert!((b.team_avg_winrate - 1.0).abs() < 1e-9, "media de companera a");
    }
    #[test]
    fn hard_reservation_threshold_is_deterministic() {
        let data = GameData::load();
        let a = simulate_game_levels(&data, 51, "spoken", [AiDifficulty::Hard, AiDifficulty::Normal]);
        let b = simulate_game_levels(&data, 51, "spoken", [AiDifficulty::Hard, AiDifficulty::Normal]);
        assert_eq!(a, b);
        assert!(a.rounds > 0);
    }
    #[test]
    fn ai_never_picks_self_harmful_effects_from_heuristic() {
        assert!(ai_effect_forbidden("send-last-won"));
        assert!(ai_effect_forbidden("switch-team-self"));
        assert!(ai_effect_forbidden("split-money"));
        assert!(ai_effect_forbidden("odokawa-discard"));
        assert!(ai_effect_heuristic_risky("alluka-trade-revive"));
        assert!(ai_effect_heuristic_risky("explosion-both"));
        assert!(ai_effect_heuristic_risky("transform-own"));
        assert!(!ai_effect_heuristic_risky("protect-buff"));
        assert!(!ai_effect_forbidden("invoke-random-females"));
    }
    #[test]
    fn data_marks_described_limits() {
        let data = GameData::load();
        for id in ["61","246","672","724","727","913","13020","13767","16342","46494","88572","88575","89198","124381","124382","127212","129131","133700","137080","170266","176754","222593","mal-4318","mal-3694","mal-14489","mal-155678","mal-1375","mal-18769","mal-2473","mal-76348","mal-8064","mal-191215"] {
            assert_eq!(data.abilities.get(id).and_then(|a| a.limit.as_deref()), Some("oncePerGame"), "limit oncePerGame de {id}");
        }
        for id in ["62","87275"] {
            assert_eq!(data.abilities.get(id).and_then(|a| a.limit.as_deref()), Some("oncePerRound"), "limit oncePerRound de {id}");
        }
    }

}




#[cfg(test)]
mod policy_config_tests {
    use super::*;
    #[test]
    fn hard_v1_config_is_the_frozen_default_snapshot() {
        let cfg = AiConfig::hard_v1();
        assert_eq!(AiConfig::default(), cfg);
        assert_eq!(cfg.hard_star_value, 6);
        assert_eq!(cfg.reserve_percentile, 70);
        assert_eq!(cfg.search_depth, 3);
        assert_eq!(cfg.search_nodes, 120);
        assert_eq!(cfg.pimc_samples, 12);
        assert_eq!(AiPolicy::hard_v1().label, "hard-v1");
        assert_eq!(AiPolicy::new(AiDifficulty::Normal).difficulty, AiDifficulty::Normal);
        assert!(!AiPolicy::hard_v1().config.strategic);
        assert!(AiPolicy::new(AiDifficulty::Hard).config.strategic);
        assert_eq!(AiPolicy::hard_v2().label, "hard-v2");
        assert!(!serde_json::from_str::<AiConfig>("{}").unwrap().strategic);
    }
}
