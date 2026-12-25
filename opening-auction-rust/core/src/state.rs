//! Reglas puras del juego — port de `state.js` del juego JS.
//! Sin habilidades ni UI: eso es el motor (paso 3) y la interfaz (paso 4).

use crate::{CardData, GameData};
use serde::{Deserialize, Serialize};

fn is_zero_i64(v: &i64) -> bool { *v == 0 }

pub const STARTING_MONEY: i64 = 20;
pub const MAX_ITEMS: i64 = 4;
pub const OPENINGS_PER_GAME: usize = 8;

pub type Rng<'a> = &'a mut dyn FnMut() -> f64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: usize,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoundResult {
    pub winner: Option<usize>,
    pub price: Option<i64>,
    pub unsold: bool,
    #[serde(rename = "paidBy", default, skip_serializing_if = "Option::is_none")]
    pub paid_by: Option<usize>,
    #[serde(rename = "stolenMakima", default, skip_serializing_if = "std::ops::Not::not")]
    pub stolen_makima: bool,
    #[serde(rename = "slotFreed", default, skip_serializing_if = "std::ops::Not::not")]
    pub slot_freed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub destroyed: bool,
    #[serde(rename = "destroyedOwner", default, skip_serializing_if = "Option::is_none")]
    pub destroyed_owner: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bid: Option<i64>,
    #[serde(rename = "kenpachiCoinFor", default, skip_serializing_if = "Option::is_none")]
    pub kenpachi_coin_for: Option<String>,
    #[serde(rename = "kenpachiCoinHeads", default, skip_serializing_if = "std::ops::Not::not")]
    pub kenpachi_coin_heads: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<i64>,
    #[serde(rename = "starDelta", default)]
    pub star_delta: i64,
    #[serde(rename = "bonusPoints", default)]
    pub bonus_points: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shield: bool,
    #[serde(rename = "copiedPassive", default, skip_serializing_if = "Option::is_none")]
    pub copied_passive: Option<String>,
    #[serde(rename = "copiedParams", default, skip_serializing_if = "Option::is_none")]
    pub copied_params: Option<std::collections::HashMap<String, i64>>,
    #[serde(rename = "doublePoints", default, skip_serializing_if = "std::ops::Not::not")]
    pub double_points: bool,
    #[serde(rename = "doubleMult", default, skip_serializing_if = "Option::is_none")]
    pub double_mult: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp: Option<i64>,
    #[serde(rename = "destroyedPrice", default, skip_serializing_if = "Option::is_none")]
    pub destroyed_price: Option<i64>,
    #[serde(rename = "movedFrom", default, skip_serializing_if = "Option::is_none")]
    pub moved_from: Option<usize>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub invoked: bool,
    #[serde(rename = "bankaiUses", default)]
    pub bankai_uses: i64,
    #[serde(rename = "starMult", default, skip_serializing_if = "is_zero_i64")]
    pub star_mult: i64,
    #[serde(rename = "kurokoDiscount", default)]
    pub kuroko_discount: i64,
    #[serde(rename = "manaTax", default)]
    pub mana_tax: i64,
    #[serde(rename = "petrifiedBy", default, skip_serializing_if = "Option::is_none")]
    pub petrified_by: Option<String>,
    #[serde(rename = "petrifiedLost", default, skip_serializing_if = "is_zero_i64")]
    pub petrified_lost: i64,
    #[serde(default, skip_serializing_if = "std::collections::HashMap::is_empty")]
    pub flags: std::collections::HashMap<String, i64>,
    #[serde(rename = "protected", default, skip_serializing_if = "std::ops::Not::not")]
    pub protected: bool,
    #[serde(rename = "bunnyForm", default, skip_serializing_if = "std::ops::Not::not")]
    pub bunny_form: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taunt: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub poisoned: bool,
    #[serde(rename = "burnTurns", default)]
    pub burn_turns: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvokedCard {
    pub card: CardData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<i64>,
    #[serde(rename = "starDelta", default)]
    pub star_delta: i64,
    #[serde(rename = "bonusPoints", default)]
    pub bonus_points: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shield: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub destroyed: bool,
    #[serde(rename = "ztRolled", default, skip_serializing_if = "std::ops::Not::not")]
    pub zt_rolled: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taunt: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub poisoned: bool,
    #[serde(rename = "burnTurns", default)]
    pub burn_turns: u8,
    #[serde(default, skip_serializing_if = "std::collections::HashMap::is_empty")]
    pub flags: std::collections::HashMap<String, i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameOptions {
    pub count: Option<usize>,
    pub starting_money: Option<i64>,
    pub starting_mana: Option<i64>,
    pub pool_label: Option<String>,
    pub mode: Option<String>,
    pub clip_mode: Option<String>,
    pub start_order: Option<String>,
    pub max_items: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuctionState {
    pub round: usize,
    pub turn: usize,
    pub leader: Option<usize>,
    pub amount: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub players: Vec<Player>,
    pub starter: usize,
    pub openings: Vec<CardData>,
    pub results: Vec<RoundResult>,
    pub bids: Vec<[i64; 2]>,
    pub starting_money: i64,
    pub money_bonus: [i64; 2],
    pub mana: [i64; 2],
    pub max_mana: [i64; 2],
    pub team_bonus_slots: [i64; 2],
    #[serde(default)]
    pub slot_loss: [i64; 2],
    #[serde(default)]
    pub planet_destroyed: bool,
    pub mode: String,
    pub clip_mode: String,
    pub start_order: String,
    #[serde(default)]
    pub pool_label: String,
    pub max_items: i64,
    pub index: usize,
    pub finished: bool,
    pub invoked: Vec<Vec<InvokedCard>>,
    #[serde(default)]
    pub instant_winner: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_history: Vec<crate::engine::HistoryEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub petrified_invoked: Vec<(String, String, i64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auction: Option<AuctionState>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlindOutcome {
    pub winner: Option<usize>,
    pub price: Option<i64>,
    pub unsold: bool,
    pub tie: bool,
    pub bids: [i64; 2],
    pub kenpachi_coin_for: Option<String>,
    pub kenpachi_coin_heads: bool,
}

#[derive(Debug, Clone)]
pub struct ItemFor {
    pub index: usize,
    pub opening: CardData,
}

#[derive(Debug, Clone)]
pub struct FinalTotal {
    pub player: Player,
    pub saldo: i64,
    pub items: Vec<ItemFor>,
}

pub fn shuffle<T: Clone>(items: &[T], rng: Rng) -> Vec<T> {
    let mut out = items.to_vec();
    if out.len() < 2 {
        return out;
    }
    for i in (1..out.len()).rev() {
        let j = ((rng() * ((i + 1) as f64)).floor() as usize).min(i);
        out.swap(i, j);
    }
    out
}

pub fn pick_openings(catalog: &[CardData], count: usize, rng: Rng) -> Result<Vec<CardData>, String> {
    if catalog.len() < count {
        return Err(format!("catalogo insuficiente: {} < {}", catalog.len(), count));
    }
    Ok(shuffle(catalog, rng).into_iter().take(count).collect())
}

pub fn create_game(
    names: &[&str],
    starter: usize,
    catalog: &[CardData],
    rng: Rng,
    options: &GameOptions,
) -> Result<Game, String> {
    if names.len() != 2 {
        return Err("createGame necesita exactamente 2 jugadores".to_string());
    }
    let count = options.count.unwrap_or(OPENINGS_PER_GAME).max(1);
    let starting_money = options.starting_money.unwrap_or(STARTING_MONEY).max(1);
    let starting_mana = options.starting_mana.unwrap_or(3).clamp(0, 9);
    let mode_raw = options.mode.clone().unwrap_or_else(|| "spoken".to_string());
    let mode = if mode_raw == "blind" { "blind" } else { "spoken" }.to_string();
    let clip_mode = match options.clip_mode.as_deref() {
        Some("random") => "random".to_string(),
        _ => "drop".to_string(),
    };
    let start_order = match options.start_order.as_deref() {
        Some("loser") => "loser".to_string(),
        _ => "alternate".to_string(),
    };
    let initial_bid: i64 = if mode == "blind" { 0 } else { 1 };
    let players = names
        .iter()
        .enumerate()
        .map(|(i, name)| Player {
            id: i,
            name: {
                let trimmed = name.trim();
                if trimmed.is_empty() { format!("Jugador {}", i + 1) } else { trimmed.to_string() }
            },
        })
        .collect();
    let openings = pick_openings(catalog, count, rng)?;
    let max_items = match options.max_items {
        Some(v) if v >= 1 => v,
        _ => ((count / 2) as i64).max(1),
    };
    let mut game = Game {
        players,
        starter: if starter == 1 { 1 } else { 0 },
        openings,
        results: vec![RoundResult::default(); count],
        bids: vec![[initial_bid, initial_bid]; count],
        starting_money,
        money_bonus: [0, 0],
        mana: [starting_mana, starting_mana],
        max_mana: [starting_mana, starting_mana],
        team_bonus_slots: [0, 0],
        slot_loss: [0, 0],
        planet_destroyed: false,
        mode,
        clip_mode,
        start_order,
        pool_label: options.pool_label.clone().unwrap_or_default(),
        max_items,
        index: 0,
        finished: false,
        invoked: vec![Vec::new(), Vec::new()],
        instant_winner: None,
        pending_history: Vec::new(),
        petrified_invoked: Vec::new(),
        auction: None,
    };
    if game.openings.first().map(|o| o.id_string() == "909").unwrap_or(false) {
        game.results[0].kenpachi_coin_for = Some("909".to_string());
        game.results[0].kenpachi_coin_heads = rng() < 0.5;
    }
    Ok(game)
}

pub fn valid_index(game: &Game, index: usize) -> bool {
    index < game.results.len()
}

fn spend_for(player_id: usize, results: &[RoundResult]) -> i64 {
    results
        .iter()
        .filter(|r| r.paid_by.unwrap_or_else(|| usize::MAX) == player_id || (r.paid_by.is_none() && r.winner == Some(player_id)))
        .map(|r| r.price.unwrap_or(0))
        .sum()
}

pub fn spent_before(game: &Game, player_id: usize, index: usize) -> i64 {
    let end = index.min(game.results.len());
    spend_for(player_id, &game.results[..end])
}

pub fn saldo_before(game: &Game, player_id: usize, index: usize) -> i64 {
    game.starting_money + game.money_bonus[player_id] - spent_before(game, player_id, index)
}

pub fn max_items_for(game: &Game, player_id: usize) -> i64 {
    let base = if game.max_items == 0 { MAX_ITEMS } else { game.max_items };
    (base + game.team_bonus_slots[player_id] - game.slot_loss[player_id]).max(0)
}

pub fn items_before(game: &Game, player_id: usize, index: usize) -> i64 {
    let end = index.min(game.results.len());
    game.results[..end].iter().filter(|r| r.winner == Some(player_id)).count() as i64
}

// Destroyed cards keep occupying a slot for their owner unless slot_freed.
// Stolen/moved cards live in the yellow strip and never occupy a slot for
// their new owner, even after being destroyed (clear_won_result preserves
// slot_freed before dropping the moved marker).
pub fn occupies_slot(r: &RoundResult, player_id: usize) -> bool {
    if r.slot_freed || r.stolen_makima {
        return false;
    }
    if r.winner == Some(player_id) {
        return r.destroyed || r.moved_from.is_none();
    }
    r.destroyed && r.destroyed_owner == Some(player_id)
}

pub fn slot_items_before(game: &Game, player_id: usize, index: usize) -> i64 {
    let end = index.min(game.results.len());
    game.results[..end].iter().filter(|r| occupies_slot(r, player_id)).count() as i64
}

pub fn can_player_win(game: &Game, player_id: usize, index: usize) -> bool {
    valid_index(game, index)
        && player_id < 2
        && slot_items_before(game, player_id, index) < max_items_for(game, player_id)
        && saldo_before(game, player_id, index) >= 1
}

pub fn eligible_players(game: &Game, index: usize) -> Vec<usize> {
    (0..2).filter(|&pid| can_player_win(game, pid, index)).collect()
}

fn turn_for_preferred(game: &Game, index: usize) -> Option<usize> {
    if game.start_order == "loser" {
        if index == 0 {
            Some(game.starter)
        } else {
            let previous = &game.results[index - 1];
            match previous.winner {
                Some(w) => Some(1 - w),
                None => turn_for_preferred(game, index - 1),
            }
        }
    } else {
        Some((game.starter + index) % 2)
    }
}

// Elección de la preparación (0, 1 o aleatorio) -> jugador que abre la
// primera puja, como el setup del JS.
pub fn starter_for_choice(choice: Option<usize>, rng: Rng) -> usize {
    match choice {
        Some(pid) if pid < 2 => pid,
        _ => if rng() < 0.5 { 0 } else { 1 },
    }
}

/// Prepara la puja por turnos de la ronda actual (solo online).
pub fn init_auction(game: &mut Game) -> bool {
    if game.finished || game.mode == "blind" {
        game.auction = None;
        return false;
    }
    let idx = game.index;
    let resolved = game.results.get(idx).map(is_resolved).unwrap_or(true);
    if resolved {
        game.auction = None;
        return false;
    }
    if game.auction.as_ref().map(|a| a.round == idx).unwrap_or(false) {
        return true;
    }
    match turn_for(game, idx) {
        Some(turn) => {
            game.auction = Some(AuctionState { round: idx, turn, leader: None, amount: 0 });
            true
        }
        None => {
            game.auction = None;
            false
        }
    }
}

/// El jugador pid se planta: devuelve el lider y su ultima puja.
pub fn auction_pass(game: &Game, pid: usize) -> Result<(usize, i64), String> {
    let Some(a) = &game.auction else { return Err("La puja por turnos no está activa.".to_string()); };
    if a.round != game.index || game.results.get(game.index).map(is_resolved).unwrap_or(true) {
        return Err("La puja ya está resuelta.".to_string());
    }
    if a.turn != pid {
        return Err("No es tu turno de puja.".to_string());
    }
    match a.leader {
        Some(leader) if a.amount >= 1 => Ok((leader, a.amount)),
        _ => Err("Debes pujar al menos 1 antes de plantearte.".to_string()),
    }
}

pub fn turn_for(game: &Game, index: usize) -> Option<usize> {
    if !valid_index(game, index) {
        return None;
    }
    let preferred = turn_for_preferred(game, index)?;
    if can_player_win(game, preferred, index) {
        Some(preferred)
    } else if can_player_win(game, 1 - preferred, index) {
        Some(1 - preferred)
    } else {
        None
    }
}

pub fn clamp_bid(game: &Game, player_id: usize, index: usize, value: f64, min: i64, unlimited: bool) -> i64 {
    let floor = (if min >= 1 { min } else { 1 }).max(0);
    if !value.is_finite() {
        return floor;
    }
    let max = if unlimited {
        i64::MAX
    } else {
        floor.max(saldo_before(game, player_id, index))
    };
    (value.floor() as i64).clamp(floor, max)
}

pub fn set_bid(game: &mut Game, player_id: usize, index: usize, value: f64, min: i64, unlimited: bool) -> Option<i64> {
    if !valid_index(game, index) || player_id >= 2 {
        return None;
    }
    let bid = clamp_bid(game, player_id, index, value, min, unlimited);
    game.bids[index][player_id] = bid;
    Some(bid)
}

pub fn reset_later(game: &mut Game, index: usize) {
    let initial_bid: i64 = if game.mode == "blind" { 0 } else { 1 };
    for i in (index + 1)..game.results.len() {
        game.results[i] = RoundResult::default();
        game.bids[i] = [initial_bid, initial_bid];
    }
}

pub fn same_result(a: &RoundResult, b: &RoundResult) -> bool {
    a.winner == b.winner && a.price == b.price && a.unsold == b.unsold
}

fn carry_kenpachi_coin(next: &mut RoundResult, previous: &RoundResult) {
    if previous.kenpachi_coin_for.as_deref() == Some("909") {
        next.kenpachi_coin_for = previous.kenpachi_coin_for.clone();
        next.kenpachi_coin_heads = previous.kenpachi_coin_heads;
    }
}

pub fn record_winner(game: &mut Game, pid: usize, index: usize, free: bool) -> bool {
    if !can_player_win(game, pid, index) {
        return false;
    }
    let bid = game.bids[index][pid];
    if bid < 1 {
        return false;
    }
    if !free && bid > saldo_before(game, pid, index) {
        return false;
    }
    let previous = game.results[index].clone();
    let mut next = if free {
        RoundResult { winner: Some(pid), price: Some(0), unsold: false, bid: Some(bid), ..Default::default() }
    } else {
        RoundResult { winner: Some(pid), price: Some(bid), unsold: false, ..Default::default() }
    };
    carry_kenpachi_coin(&mut next, &previous);
    if !same_result(&next, &previous) {
        reset_later(game, index);
    }
    game.results[index] = next;
    game.auction = None;
    true
}

pub fn clear_result(game: &mut Game, index: usize) -> bool {
    if !valid_index(game, index) {
        return false;
    }
    let previous = game.results[index].clone();
    if previous.winner.is_some() || previous.unsold {
        reset_later(game, index);
    }
    game.results[index] = RoundResult::default();
    true
}

pub fn mark_unsold(game: &mut Game, index: usize) -> bool {
    if !valid_index(game, index) {
        return false;
    }
    let previous = game.results[index].clone();
    let next = RoundResult { unsold: true, ..Default::default() };
    if same_result(&next, &previous) {
        return false;
    }
    reset_later(game, index);
    game.results[index] = next;
    game.auction = None;
    true
}

pub fn blind_outcome(game: &Game, index: usize, bids: [f64; 2]) -> Result<BlindOutcome, String> {
    let eligible = eligible_players(game, index);
    let previous = game.results.get(index).cloned().unwrap_or_default();
    let (coin_for, coin_heads) = if previous.kenpachi_coin_for.as_deref() == Some("909") {
        (previous.kenpachi_coin_for.clone(), previous.kenpachi_coin_heads)
    } else {
        (None, false)
    };
    let mut normalized = [0i64, 0];
    for &pid in &eligible {
        let value = bids[pid];
        let saldo = saldo_before(game, pid, index);
        if !value.is_finite() || value < 0.0 || value.floor() as i64 > saldo {
            return Err("La puja secreta no es válida.".to_string());
        }
        normalized[pid] = value.floor() as i64;
    }
    let with_coin = |winner: Option<usize>, price: Option<i64>, unsold: bool, tie: bool, is_winner_result: bool| BlindOutcome {
        winner,
        price,
        unsold,
        tie,
        bids: normalized,
        kenpachi_coin_for: if is_winner_result { coin_for.clone() } else { None },
        kenpachi_coin_heads: if is_winner_result { coin_heads } else { false },
    };
    if eligible.is_empty() {
        return Ok(with_coin(None, None, true, false, false));
    }
    if eligible.len() == 1 {
        let winner = eligible[0];
        let price = normalized[winner];
        if price < 1 {
            return Ok(with_coin(None, None, true, false, false));
        }
        return Ok(with_coin(Some(winner), Some(price), false, false, true));
    }
    if normalized[0] == normalized[1] {
        return Ok(with_coin(None, None, true, normalized[0] > 0, false));
    }
    let winner = if normalized[0] > normalized[1] { 0 } else { 1 };
    Ok(with_coin(Some(winner), Some(normalized[winner]), false, false, true))
}

pub fn is_resolved(result: &RoundResult) -> bool {
    result.winner.is_some() || result.unsold
}

/// Foto pública para difundir por WebSocket: en una puja ciega abierta no
/// revela las pujas ya recibidas hasta que la ronda queda resuelta.
pub fn masked_for_broadcast(game: &Game) -> Game {
    let mut out = game.clone();
    if out.mode == "blind"
        && out.results.get(out.index).map(|r| !is_resolved(r)).unwrap_or(false)
    {
        if let Some(row) = out.bids.get_mut(out.index) {
            *row = [0, 0];
        }
    }
    out
}

pub fn is_complete(game: &Game) -> bool {
    !game.results.is_empty() && game.results.iter().all(is_resolved)
}

pub fn deck_exhausted(game: &Game) -> bool {
    game.index >= game.openings.len()
        || (!game.openings.is_empty()
            && game.index == game.openings.len() - 1
            && game.results.get(game.index).map(is_resolved).unwrap_or(false))
}

pub fn auction_over(game: &Game) -> bool {
    game.finished || is_complete(game) || deck_exhausted(game)
}

pub fn final_saldo(game: &Game, player_id: usize) -> i64 {
    game.starting_money + game.money_bonus[player_id] - spend_for(player_id, &game.results)
}

pub fn items_for(game: &Game, player_id: usize) -> Vec<ItemFor> {
    game.results
        .iter()
        .enumerate()
        .filter(|(_, r)| r.winner == Some(player_id))
        .filter_map(|(i, _)| game.openings.get(i).map(|opening| ItemFor { index: i, opening: opening.clone() }))
        .collect()
}

pub fn final_totals(game: &Game) -> Vec<FinalTotal> {
    game.players
        .iter()
        .map(|player| FinalTotal {
            player: player.clone(),
            saldo: final_saldo(game, player.id),
            items: items_for(game, player.id),
        })
        .collect()
}

pub fn same_id_set(left: &[String], right: &[String]) -> bool {
    left.len() == right.len() && left.iter().all(|id| right.iter().any(|other| other == id))
}

pub fn fixed_pool_active(catalog_ids: &[String], excluded_ids: &[String], pinky_ids: &[String], full_pool_ids: &[String]) -> bool {
    let included: Vec<String> = catalog_ids.iter().filter(|id| !excluded_ids.iter().any(|e| e == *id)).cloned().collect();
    (!pinky_ids.is_empty() && same_id_set(&included, pinky_ids)) || (!full_pool_ids.is_empty() && same_id_set(&included, full_pool_ids))
}

pub fn stars_for_index(index: i64) -> i64 {
    let i = if index >= 0 { index } else { 0 };
    if i < 32 {
        5
    } else if i < 128 {
        4
    } else if i < 256 {
        3
    } else if i < 448 {
        2
    } else {
        1
    }
}

pub fn base_stars_for_index(data: &GameData, catalog_index: usize) -> i64 {
    match data.characters.get(catalog_index) {
        Some(card) => data.base_stars(&card.id_string()).unwrap_or_else(|| stars_for_index(catalog_index as i64)),
        None => stars_for_index(catalog_index as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next_f64(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 8) as f64 / (1u64 << 24) as f64
        }
    }

    fn catalog() -> Vec<CardData> {
        (0..30)
            .map(|i| CardData {
                id: serde_json::Value::Number(i.into()),
                name: format!("Carta {i}"),
                anime: "Test".to_string(),
                image: String::new(),
                gender: String::new(),
                favorites: 0,
                year: None,
            })
            .collect()
    }

    fn game_with(options: GameOptions) -> (Game, Lcg) {
        let cat = catalog();
        let mut lcg = Lcg(42);
        let game = {
            let mut rng = || lcg.next_f64();
            create_game(&["", ""], 0, &cat, &mut rng, &options).unwrap()
        };
        (game, lcg)
    }

    #[test]
    fn create_starting_mana_clamped() {
        let (game, _) = game_with(GameOptions { starting_mana: Some(5), pool_label: Some("Solo habilidades".to_string()), ..Default::default() });
        assert_eq!(game.mana, [5, 5]);
        assert_eq!(game.max_mana, [5, 5]);
        assert_eq!(game.pool_label, "Solo habilidades");
        let (game, _) = game_with(GameOptions { starting_mana: Some(99), ..Default::default() });
        assert_eq!(game.mana, [9, 9]);
        assert_eq!(game.max_mana, [9, 9]);
    }

    #[test]
    fn create_defaults() {
        let (game, _) = game_with(GameOptions::default());
        assert_eq!(game.openings.len(), 8);
        let mut ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 8);
        assert_eq!(game.players[0].name, "Jugador 1");
        assert_eq!(game.players[1].name, "Jugador 2");
        assert_eq!(game.start_order, "alternate");
        assert_eq!(game.max_items, 4);
        assert_eq!(game.bids.len(), 8);
        assert_eq!(game.bids[0], [1, 1]);
    }

    #[test]
    fn winners_slots_and_saldo() {
        let (mut game, _) = game_with(GameOptions::default());
        for i in 0..4 {
            game.bids[i] = [1, 1];
            assert!(record_winner(&mut game, 0, i, false), "winner at {i}");
        }
        assert_eq!(items_before(&game, 0, 4), 4);
        assert_eq!(slot_items_before(&game, 0, 4), 4);
        assert!(!can_player_win(&game, 0, 4));
        assert!(can_player_win(&game, 1, 4));
        assert_eq!(saldo_before(&game, 0, 4), STARTING_MONEY - 4);
        assert_eq!(final_saldo(&game, 0), STARTING_MONEY - 4);
        // El quinto opening del jugador 0 ya no puede registrarse.
        game.bids[4] = [1, 1];
        assert!(!record_winner(&mut game, 0, 4, false));
        // Cambiar un ganador anterior resetea los posteriores; re-registrar el mismo conserva.
        assert!(record_winner(&mut game, 1, 1, false));
        assert_eq!(game.results[2].winner, None);
        assert!(record_winner(&mut game, 1, 1, false));
    }

    #[test]
    fn standard_auction_keeps_offering_past_ten_while_space_allows() {
        // Formato competitivo: baraja completa (30) y 5 huecos base por jugador.
        // Con huecos extra la subasta pasa de 10 cartas mientras queden en la baraja.
        let (mut game, _) = game_with(GameOptions { count: Some(30), max_items: Some(6), ..Default::default() });
        for i in 0..11 {
            game.bids[i] = [1, 1];
            assert!(record_winner(&mut game, i % 2, i, false), "carta {i} adjudicada");
        }
        assert_eq!(slot_items_before(&game, 0, 11), 6);
        assert_eq!(slot_items_before(&game, 1, 11), 5);
        assert!(can_player_win(&game, 1, 11), "el jugador con hueco sigue pujando pasada la décima");
        assert!(!auction_over(&game), "quedan cartas en la baraja");
        // Sin huecos extra, la subasta competitiva se cierra a las 10 cartas.
        let (mut base, _) = game_with(GameOptions { count: Some(30), max_items: Some(5), ..Default::default() });
        for i in 0..10 {
            base.bids[i] = [1, 1];
            assert!(record_winner(&mut base, i % 2, i, false));
        }
        assert!(!can_player_win(&base, 0, 10));
        assert!(!can_player_win(&base, 1, 10));
    }

    #[test]
    fn record_winner_rejects_over_saldo() {
        let (mut game, _) = game_with(GameOptions::default());
        game.bids[0] = [STARTING_MONEY + 1, 0];
        assert!(!record_winner(&mut game, 0, 0, false));
        game.bids[0] = [STARTING_MONEY, 0];
        assert!(record_winner(&mut game, 0, 0, false));
        assert_eq!(final_saldo(&game, 0), 0);
    }

    #[test]
    fn free_winner_keeps_saldo() {
        let (mut game, _) = game_with(GameOptions::default());
        game.bids[0] = [999, 0];
        assert!(record_winner(&mut game, 0, 0, true));
        assert_eq!(game.results[0].price, Some(0));
        assert_eq!(game.results[0].bid, Some(999));
        assert_eq!(final_saldo(&game, 0), STARTING_MONEY);
        assert_eq!(final_saldo(&game, 1), STARTING_MONEY);
    }

    #[test]
    fn blind_outcomes() {
        let options = GameOptions { mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, _) = game_with(options);
        assert_eq!(game.bids[0], [0, 0]);
        let out = blind_outcome(&game, 0, [8.0, 5.0]).unwrap();
        assert_eq!(out.winner, Some(0));
        assert_eq!(out.price, Some(8));
        assert!(!out.unsold && !out.tie);
        assert_eq!(out.bids, [8, 5]);
        let out = blind_outcome(&game, 0, [5.0, 5.0]).unwrap();
        assert!(out.unsold && out.tie);
        let out = blind_outcome(&game, 0, [0.0, 0.0]).unwrap();
        assert!(out.unsold && !out.tie);
        // Moneda de Kenpachi conservada en la ganadora.
        game.results[0].kenpachi_coin_for = Some("909".to_string());
        game.results[0].kenpachi_coin_heads = true;
        let out = blind_outcome(&game, 0, [8.0, 5.0]).unwrap();
        assert_eq!(out.kenpachi_coin_for.as_deref(), Some("909"));
        assert!(out.kenpachi_coin_heads);
        // recordWinner también la conserva.
        game.bids[0] = [5, 0];
        assert!(record_winner(&mut game, 0, 0, false));
        assert_eq!(game.results[0].kenpachi_coin_for.as_deref(), Some("909"));
    }

    #[test]
    fn loser_order() {
        let options = GameOptions { start_order: Some("loser".to_string()), ..Default::default() };
        let (mut game, _) = game_with(options);
        assert_eq!(turn_for(&game, 0), Some(0));
        game.bids[0] = [1, 1];
        assert!(record_winner(&mut game, 0, 0, false));
        assert_eq!(turn_for(&game, 1), Some(1));
        assert!(mark_unsold(&mut game, 1));
        assert_eq!(turn_for(&game, 2), Some(1));
    }

    #[test]
    fn starter_opens_first_round() {
        // El web elige quién abre (0, 1 o aleatorio) al crear la partida.
        let (mut game, _) = game_with(GameOptions::default());
        assert_eq!(turn_for(&game, 0), Some(0));
        game.starter = 1;
        assert_eq!(turn_for(&game, 0), Some(1));
        let (mut game, _) = game_with(GameOptions { start_order: Some("loser".to_string()), ..Default::default() });
        game.starter = 1;
        assert_eq!(turn_for(&game, 0), Some(1), "pierde-y-abre también respeta al que abre");
    }

    #[test]
    fn starter_choice_resolves_random() {
        assert_eq!(starter_for_choice(Some(0), &mut || 0.9), 0);
        assert_eq!(starter_for_choice(Some(1), &mut || 0.1), 1);
        // Aleatorio: moneda al aire.
        assert_eq!(starter_for_choice(None, &mut || 0.2), 0);
        assert_eq!(starter_for_choice(None, &mut || 0.8), 1);
    }

    #[test]
    fn stars_bands() {
        assert_eq!(stars_for_index(0), 5);
        assert_eq!(stars_for_index(31), 5);
        assert_eq!(stars_for_index(32), 4);
        assert_eq!(stars_for_index(127), 4);
        assert_eq!(stars_for_index(128), 3);
        assert_eq!(stars_for_index(255), 3);
        assert_eq!(stars_for_index(256), 2);
        assert_eq!(stars_for_index(447), 2);
        assert_eq!(stars_for_index(448), 1);
        assert_eq!(stars_for_index(631), 1);
        assert_eq!(stars_for_index(-1), 5);
    }

    #[test]
    fn clamp_and_set_bid() {
        let (mut game, _) = game_with(GameOptions::default());
        assert_eq!(set_bid(&mut game, 0, 0, 999.0, 1, true), Some(999));
        assert_eq!(set_bid(&mut game, 0, 0, 999.0, 1, false), Some(STARTING_MONEY));
    }

    #[test]
    fn slots_destroyed_and_makima() {
        let (mut game, _) = game_with(GameOptions::default());
        game.results[0] = RoundResult {
            winner: Some(0),
            price: Some(7),
            paid_by: Some(1),
            ..Default::default()
        };
        assert_eq!(slot_items_before(&game, 0, 1), 1);
        assert_eq!(saldo_before(&game, 1, 1), STARTING_MONEY - 7);
        game.results[0].stolen_makima = true;
        assert_eq!(slot_items_before(&game, 0, 1), 0);
        game.results[1] = RoundResult {
            winner: Some(0),
            price: None,
            destroyed: true,
            destroyed_owner: Some(0),
            ..Default::default()
        };
        assert_eq!(slot_items_before(&game, 0, 2), 1);
        game.results[1].slot_freed = true;
        assert_eq!(slot_items_before(&game, 0, 2), 0);
    }

    #[test]
    fn max_items_and_auction_over() {
        let (mut game, _) = game_with(GameOptions { count: Some(7), ..Default::default() });
        assert_eq!(game.max_items, 3);
        let (mut one, _) = game_with(GameOptions { count: Some(8), ..Default::default() });
        assert!(!auction_over(&one));
        one.finished = true;
        assert!(auction_over(&one));
        let (mut done, _) = game_with(GameOptions { count: Some(2), ..Default::default() });
        done.bids = vec![[1, 1], [1, 1]];
        assert!(record_winner(&mut done, 0, 0, false));
        done.index = 1;
        assert!(!deck_exhausted(&done));
        assert!(record_winner(&mut done, 1, 1, false));
        assert!(deck_exhausted(&done));
        assert!(auction_over(&done));
    }

    #[test]
    fn fixed_pool() {
        let catalog: Vec<String> = (0..5).map(|i| i.to_string()).collect();
        let pinky = vec!["0".to_string(), "1".to_string()];
        let full = catalog.clone();
        assert!(fixed_pool_active(&catalog, &["2".into(), "3".into(), "4".into()], &pinky, &full));
        assert!(fixed_pool_active(&catalog, &[], &pinky, &full));
        assert!(!fixed_pool_active(&catalog, &["2".into()], &pinky, &full));
        assert!(!fixed_pool_active(&catalog, &[], &[], &[]));
    }

    #[test]
    fn money_bonus_and_unsold_totals() {
        let (mut game, _) = game_with(GameOptions::default());
        game.money_bonus[0] += 5;
        assert_eq!(saldo_before(&game, 0, 0), STARTING_MONEY + 5);
        assert!(mark_unsold(&mut game, 0));
        let totals = final_totals(&game);
        assert_eq!(totals[0].saldo, STARTING_MONEY + 5);
        assert_eq!(totals[0].items.len(), 0);
    }

    #[test]
    fn slot_loss_subtracts_capacity_and_defaults_on_old_saves() {
        let (mut game, _) = game_with(GameOptions { max_items: Some(4), ..Default::default() });
        assert_eq!(game.slot_loss, [0, 0]);
        game.slot_loss[1] = 1;
        assert_eq!(max_items_for(&game, 0), 4);
        assert_eq!(max_items_for(&game, 1), 3);
        game.team_bonus_slots[1] = 1;
        assert_eq!(max_items_for(&game, 1), 4);
        game.slot_loss[1] = 99;
        assert_eq!(max_items_for(&game, 1), 0, "nunca baja de 0");
        // Partida vieja serializada sin slot_loss -> serde default [0, 0].
        let mut value = serde_json::to_value(&game).unwrap();
        value.as_object_mut().unwrap().remove("slot_loss");
        let old: Game = serde_json::from_value(value).unwrap();
        assert_eq!(old.slot_loss, [0, 0]);
    }

    #[test]
    fn occupies_slot_moved_stolen_and_destroyed_rules() {
        let (mut game, _) = game_with(GameOptions::default());
        game.results[0] = RoundResult { winner: Some(1), price: Some(3), moved_from: Some(0), ..Default::default() };
        assert!(!occupies_slot(&game.results[0], 1));
        assert_eq!(slot_items_before(&game, 1, 1), 0);
        game.results[1] = RoundResult { winner: Some(1), price: Some(3), stolen_makima: true, ..Default::default() };
        assert!(!occupies_slot(&game.results[1], 1));
        game.results[2] = RoundResult { destroyed: true, destroyed_owner: Some(1), unsold: true, ..Default::default() };
        assert_eq!(slot_items_before(&game, 1, 3), 1, "la destruida normal ocupa hueco");
        game.results[2].slot_freed = true;
        assert_eq!(slot_items_before(&game, 1, 3), 0, "slot_freed libera el hueco");
        // Destruida que venía de una movida: clear_won_result conserva slot_freed.
        game.results[3] = RoundResult { destroyed: true, destroyed_owner: Some(0), unsold: true, slot_freed: true, ..Default::default() };
        assert_eq!(slot_items_before(&game, 0, 4), 0);
    }

    #[test]
    fn masked_for_broadcast_hides_only_open_blind_bids() {
        let (mut blind, _) = game_with(GameOptions { mode: Some("blind".to_string()), ..Default::default() });
        blind.bids[0] = [7, 0];
        let masked = masked_for_broadcast(&blind);
        assert_eq!(masked.bids[0], [0, 0], "no revela la primera puja mientras sigue abierta");
        assert_eq!(blind.bids[0], [7, 0], "el estado interno conserva la puja");
        blind.results[0] = RoundResult { winner: Some(0), price: Some(7), ..Default::default() };
        assert_eq!(masked_for_broadcast(&blind).bids[0], [7, 0], "al resolver ya se puede mostrar");
        let (mut spoken, _) = game_with(GameOptions::default());
        spoken.bids[0] = [3, 2];
        assert_eq!(masked_for_broadcast(&spoken).bids[0], [3, 2], "en puja hablada no se oculta nada");
    }
}


#[cfg(test)]
mod auction_tests {
    use super::*;

    fn game() -> Game {
        let data = GameData::load();
        let mut rng = || 0.42f64;
        create_game(&["A", "B"], 0, &data.characters[..8].to_vec(), &mut rng, &GameOptions { count: Some(4), ..Default::default() }).unwrap()
    }

    #[test]
    fn turn_auction_requires_bid_before_pass_and_clears_on_resolution() {
        let mut g = game();
        assert!(init_auction(&mut g));
        let a = g.auction.clone().unwrap();
        assert_eq!((a.round, a.turn, a.leader, a.amount), (0, 0, None, 0));
        assert!(auction_pass(&g, 0).is_err());
        g.bids[0][0] = 1;
        g.auction = Some(AuctionState { round: 0, turn: 0, leader: Some(0), amount: 1 });
        assert!(auction_pass(&g, 1).is_err(), "solo el que tiene el turno puede plantarse");
        assert_eq!(auction_pass(&g, 0).unwrap(), (0, 1));
        assert!(record_winner(&mut g, 0, 0, false));
        assert!(g.auction.is_none(), "resolver la puja limpia el turno");
    }

    #[test]
    fn init_auction_keeps_same_round_and_ignores_blind() {
        let mut g = game();
        assert!(init_auction(&mut g));
        assert_eq!(g.auction.as_ref().unwrap().turn, 0);
        g.auction.as_mut().unwrap().turn = 1;
        assert!(init_auction(&mut g), "no reinicia una puja ya abierta");
        assert_eq!(g.auction.as_ref().unwrap().turn, 1);
        g.mode = "blind".to_string();
        g.auction = Some(AuctionState { round: 0, turn: 0, leader: None, amount: 0 });
        assert!(!init_auction(&mut g));
        assert!(g.auction.is_none());
    }
}
