//! Servidor autoritativo del port en Rust (paso 5).
//! - Salas de 2 jugadores por código (protocolo paso 1).
//! - Partida completa en el servidor con `oa-core`: start/bid/ability/resolve.
//! - Sirve también el cliente WASM estático (`client/dist`) en el mismo puerto.
//! Para jugar desde fuera con CGNAT se expone con un túnel saliente
//! (ver README, fase 5); este proceso solo escucha en local.

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::header,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use oa_core::engine::*;
use oa_core::state::{create_game, Game, GameOptions};
use oa_core::{make_room_code, ClientAction, GameData};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{broadcast, mpsc, Mutex};
use tower_http::services::ServeDir;

struct Room {
    tx: broadcast::Sender<String>,
    slots: [bool; 2],
    game: Option<Game>,
    astate: AbilityState,
    targetings: [Option<Targeting>; 2],
    bids_ready: [Option<i64>; 2],
    data: Option<Arc<GameData>>,
    host_name: String,
    guest_name: String,
    started: bool,
    created_at: u64,
}

fn clean_player_name(payload: Option<&serde_json::Value>, fallback: &str) -> String {
    let raw = payload
        .and_then(|p| p.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let name: String = raw.chars().take(20).collect();
    if name.is_empty() { fallback.to_string() } else { name }
}

#[derive(Clone)]
struct AppState {
    rooms: Arc<Mutex<HashMap<String, Room>>>,
    data: Arc<GameData>,
}

fn nanos_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E3779B97F4A7C15)
}

fn next_rand(state: &mut u64) -> f64 {
    let mut s = *state;
    if s == 0 {
        s = 0x9E3779B97F4A7C15;
    }
    s ^= s << 13;
    s ^= s >> 25;
    s ^= s << 27;
    *state = s;
    ((s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
}

fn snapshot_msg(code: &str, room: &Room) -> String {
    let game = room.game.as_ref().map(oa_core::state::masked_for_broadcast);
    json!({
        "type": "snapshot",
        "code": code,
        "state": {
            "game": game,
            "state": room.astate,
            "targetings": room.targetings,
        }
    })
    .to_string()
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (out_tx, mut out_rx) = mpsc::channel::<String>(64);
    tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });
    let mut my_slot: Option<usize> = None;
    let mut my_room: Option<String> = None;
    let mut rng_state: u64 = nanos_seed() ^ 0xA5A5_1234_9876_5432;
    while let Some(Ok(Message::Text(text))) = receiver.next().await {
        let Ok(action) = serde_json::from_str::<ClientAction>(&text) else { continue };
        match action.kind.as_str() {
            "create" => {
                let host_name = clean_player_name(action.payload.as_ref(), "Jugador 1");
                let created_at = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
                if my_room.is_some() {
                    let _ = out_tx.send(json!({"type": "error", "message": "Ya estás en una sala."}).to_string()).await;
                    continue;
                }
                let (code, tx) = {
                    let mut rooms = state.rooms.lock().await;
                    let mut code = String::new();
                    for attempt in 0..16u64 {
                        code = make_room_code(nanos_seed().wrapping_add(attempt * 7919));
                        if !rooms.contains_key(&code) {
                            break;
                        }
                    }
                    let (tx, _) = broadcast::channel::<String>(64);
                    rooms.insert(
                        code.clone(),
                        Room {
                            tx: tx.clone(),
                            slots: [true, false],
                            game: None,
                            astate: AbilityState::new(),
                            targetings: [None, None],
                            bids_ready: [None, None],
                            data: None,
                            host_name: host_name.clone(),
                            guest_name: String::new(),
                            started: false,
                            created_at,
                        },
                    );
                    (code, tx)
                };
                my_slot = Some(0);
                my_room = Some(code.clone());
                let mut rx = tx.subscribe();
                let out_clone = out_tx.clone();
                tokio::spawn(async move {
                    while let Ok(msg) = rx.recv().await {
                        if out_clone.send(msg).await.is_err() {
                            break;
                        }
                    }
                });
                let _ = out_tx.send(json!({"type": "room", "code": code, "player": 0, "host": host_name, "guest": ""}).to_string()).await;
            }
            "join" => {
                let guest_name = clean_player_name(action.payload.as_ref(), "Jugador 2");
                if my_room.is_some() {
                    let _ = out_tx.send(json!({"type": "error", "message": "Ya estás en una sala."}).to_string()).await;
                    continue;
                }
                let Some(code) = action.room.as_ref().map(|c| c.trim().to_uppercase()) else { continue };
                if code.is_empty() { continue; }
                let mut tx_join = None;
                let mut join_err = None;
                {
                    let mut rooms = state.rooms.lock().await;
                    if let Some(room) = rooms.get_mut(&code) {
                        if !room.slots[0] {
                            join_err = Some("sala no disponible");
                        } else if room.started || room.game.is_some() {
                            join_err = Some("la partida ya ha empezado");
                        } else if room.slots[1] {
                            join_err = Some("sala llena");
                        } else {
                            room.slots[1] = true;
                            room.guest_name = guest_name.clone();
                            tx_join = Some(room.tx.clone());
                        }
                    } else {
                        join_err = Some("sala no encontrada");
                    }
                }
                if let Some(e) = join_err {
                    let _ = out_tx.send(json!({"type": "error", "message": e}).to_string()).await;
                    continue;
                }
                let Some(tx) = tx_join else { continue };
                my_slot = Some(1);
                my_room = Some(code.clone());
                let mut rx = tx.subscribe();
                let out_clone = out_tx.clone();
                tokio::spawn(async move {
                    while let Ok(msg) = rx.recv().await {
                        if out_clone.send(msg).await.is_err() {
                            break;
                        }
                    }
                });
                let host_label = {
                    let rooms = state.rooms.lock().await;
                    rooms.get(&code).map(|r| r.host_name.clone()).unwrap_or_else(|| "Jugador 1".to_string())
                };
                let _ = out_tx.send(json!({"type": "room", "code": code, "player": 1, "host": host_label, "guest": guest_name}).to_string()).await;
                let _ = tx.send(json!({"type": "peer_joined", "slot": 1, "name": guest_name}).to_string());
            }
            "start" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                if slot != 0 {
                    let _ = out_tx.send(json!({"type": "error", "message": "solo el Jugador 1 empieza"}).to_string()).await;
                    continue;
                }
                let seed = action.payload.as_ref().and_then(|p| p.get("seed")).and_then(|s| s.as_u64()).unwrap_or_else(nanos_seed);
                let mut local_seed = seed;
                let mut rng = || next_rand(&mut local_seed);
                let (host_name, guest_name) = {
                    let rooms = state.rooms.lock().await;
                    rooms.get(&code)
                        .map(|r| (r.host_name.clone(), r.guest_name.clone()))
                        .unwrap_or_else(|| ("Jugador 1".to_string(), "Jugador 2".to_string()))
                };
                let host_name = if host_name.trim().is_empty() { "Jugador 1".to_string() } else { host_name };
                let guest_name = if guest_name.trim().is_empty() { "Jugador 2".to_string() } else { guest_name };
                let room_data = (*state.data).clone();
                let pool_cards: Vec<_> = room_data.characters.iter().filter(|c| room_data.abilities.contains_key(&c.id_string())).cloned().collect();
                let room_data = Arc::new(room_data);
                // Formato competitivo: todo el pool en la baraja (sin corte a 10)
                // y 5 huecos base por jugador; los huecos extra de habilidades
                // alargan la subasta mientras queden cartas.
                let options = GameOptions {
                    count: Some(pool_cards.len()),
                    max_items: Some(5),
                    starting_money: Some(30),
                    starting_mana: Some(5),
                    mode: Some("spoken".to_string()),
                    clip_mode: Some("drop".to_string()),
                    start_order: Some("loser".to_string()),
                    pool_label: Some("Solo habilidades".to_string()),
                    ..Default::default()
                };
                let starter = oa_core::state::starter_for_choice(None, &mut rng);
                let created = create_game(&[host_name.as_str(), guest_name.as_str()], starter, &pool_cards, &mut rng, &options);
                let mut start_err: Option<String> = None;
                let mut rooms = state.rooms.lock().await;
                if let Some(room) = rooms.get_mut(&code) {
                    match created {
                        Ok(g) => {
                            room.data = Some(room_data.clone());
                            room.started = true;
                            room.game = Some(g);
                            let mut st0 = AbilityState::new();
                            if let Some(gg) = room.game.as_ref() { oa_core::engine::log_initial_kenpachi_coin(gg, &mut st0); }
                            room.astate = st0;
                            room.targetings = [None, None];
                            room.bids_ready = [None, None];
                            let msg = snapshot_msg(&code, room);
                            let _ = room.tx.send(msg);
                            rng_state = local_seed;
                        }
                        Err(e) => start_err = Some(e),
                    }
                }
                drop(rooms);
                if let Some(e) = start_err {
                    let _ = out_tx.send(json!({"type": "error", "message": e}).to_string()).await;
                }
            }
            "close_auction" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let payload = action.payload.as_ref();
                let winner = payload.and_then(|p| p.get("winner")).and_then(|v| v.as_u64()).map(|v| v as usize).filter(|v| *v < 2);
                let amount0 = payload.and_then(|p| p.get("amount")).and_then(|v| v.as_i64()).unwrap_or(1);
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut reject: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    let mut broadcast_msg: Option<String> = None;
                    if let Some(game) = room.game.as_mut() {
                        let idx = game.index;
                        let resolved = game.results.get(idx).map(oa_core::state::is_resolved).unwrap_or(false);
                        if resolved || game.finished {
                            reject = Some("La puja ya está resuelta.".to_string());
                        } else if winner.map(|w| w != slot).unwrap_or(false) {
                            reject = Some("No puedes cerrar la puja a favor de otro jugador.".to_string());
                        } else {
                            let unlimited = room.astate.active_infinite[slot];
                            let even_bid = oa_core::engine::rival_even_restricted(&data, game, slot);
                            let ok = match winner {
                                Some(pid) => {
                                    let saldo = oa_core::state::saldo_before(game, pid, idx);
                                    let requested = if unlimited { 9999 } else if even_bid { oa_core::engine::even_bid_for(&data, game, pid, amount0, saldo) } else { amount0 };
                                    let amount = if oa_core::state::can_player_win(game, pid, idx) {
                                        oa_core::state::clamp_bid(game, pid, idx, requested as f64, 1, unlimited)
                                    } else { 0 };
                                    if idx < game.bids.len() { game.bids[idx][pid] = amount; }
                                    oa_core::state::record_winner(game, pid, idx, unlimited)
                                }
                                None => oa_core::state::mark_unsold(game, idx),
                            };
                            if !ok {
                                reject = Some("No se pudo registrar esa puja. Revisa el saldo.".to_string());
                            } else {
                                let mut rng = || next_rand(&mut rng_state);
                                on_round_resolved(&data, game, &mut room.astate, idx, &mut rng);
                                end_of_round_with_rng(&data, game, &mut room.astate, &mut rng);
                                refresh_manual_pendings(&data, game, &mut room.astate);
                                if room.astate.auto_targeting.is_none() {
                                    let mut rng_ap = || next_rand(&mut rng_state);
                                    auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                                }
                                room.bids_ready = [None, None];
                                room.targetings = [None, None];
                                if let Some(t) = room.astate.auto_targeting.take() {
                                    let owner = t.pid;
                                    room.targetings[owner] = Some(t);
                                }
                                broadcast_msg = Some(snapshot_msg(&code, room));
                            }
                        }
                    } else {
                        reject = Some("La partida aún no ha empezado.".to_string());
                    }
                    if let Some(msg) = broadcast_msg {
                        let _ = room.tx.send(msg);
                    }
                } else {
                    reject = Some("Sala no encontrada.".to_string());
                }
                drop(rooms);
                if let Some(message) = reject {
                    let _ = out_tx.send(json!({"type": "error", "message": message}).to_string()).await;
                }
            }
            "bid" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let amount0 = action.payload.as_ref().and_then(|p| p.get("amount")).and_then(|a| a.as_i64()).unwrap_or(1);
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut reject: Option<&str> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    let mut broadcast_msg: Option<String> = None;
                    if let Some(game) = room.game.as_mut() {
                        let idx = game.index;
                        let resolved = game.results.get(idx).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false);
                        // Ignora pujas durante la fase de turno, con la partida acabada o repetidas del mismo jugador.
                        if resolved || game.finished || room.bids_ready[slot].is_some() {
                            reject = Some("No es el momento de pujar.");
                        } else {
                        let saldo = oa_core::state::saldo_before(game, slot, idx);
                        let unlimited = room.astate.active_infinite[slot];
                        let amount = if !unlimited && oa_core::engine::rival_even_restricted(&data, game, slot) { oa_core::engine::even_bid_for(&data, game, slot, amount0, saldo) } else { amount0 };
                        // Sin saldo (o sin hueco) la puja vale 0: no se puja 1 con 0 €.
                        let clamped = if oa_core::state::can_player_win(game, slot, idx) { oa_core::state::clamp_bid(game, slot, idx, amount as f64, 1, unlimited) } else { 0 };
                        oa_core::engine::trace_log(&mut room.astate, format!("R{} J{} ENVIA PUJA", idx + 1, slot + 1));
                        game.bids[idx][slot] = clamped;
                        room.bids_ready[slot] = Some(clamped);
                        if (room.bids_ready[0].is_some() && room.bids_ready[1].is_some()) || !oa_core::state::can_player_win(game, 1 - slot, idx) {
                            let mut rng = || next_rand(&mut rng_state);
                            resolve_blind_round(&data, game, &mut room.astate, &mut rng);
                            let mut rng_ap = || next_rand(&mut rng_state);
                            oa_core::engine::auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                            if let Some(t) = room.astate.auto_targeting.take() {
                                let owner = t.pid;
                                room.targetings[owner] = Some(t);
                            }
                            room.bids_ready = [None, None];
                        }
                        broadcast_msg = Some(snapshot_msg(&code, room));
                        }
                    } else {
                        reject = Some("La partida aún no ha empezado.");
                    }
                    if let Some(msg) = broadcast_msg {
                        let _ = room.tx.send(msg);
                    }
                } else {
                    reject = Some("Sala no encontrada.");
                }
                drop(rooms);
                if let Some(message) = reject {
                    let _ = out_tx.send(json!({"type": "error", "message": message}).to_string()).await;
                }
            }
            "discard_nanami" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut broadcast_msg: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    if let Some(game) = room.game.as_mut() {
                        let mut rng = || next_rand(&mut rng_state);
                        let paid = discard_nanami(&data, game, &mut room.astate, slot, &mut rng);
                        oa_core::engine::trace_log(&mut room.astate, format!("J{} DESCARTA NANAMI -> {:?}", slot + 1, paid));
                        let mut rng_ap = || next_rand(&mut rng_state);
                        oa_core::engine::auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                    }
                    broadcast_msg = Some(snapshot_msg(&code, room));
                }
                drop(rooms);
                if let Some(msg) = broadcast_msg {
                    let mut rooms = state.rooms.lock().await;
                    if let Some(room) = rooms.get_mut(&code) {
                        let _ = room.tx.send(msg);
                    }
                }
            }
            "pass_turn" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut broadcast_msg: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    if let Some(game) = room.game.as_mut() {
                        let idx = game.index;
                        let mut rng = || next_rand(&mut rng_state);
                        // Solo pasa turno la ronda resuelta, la partida sigue y el jugador con el turno activo.
                        let passed = oa_core::engine::pass_turn_phase(&data, game, &mut room.astate, slot, &mut rng);
                        oa_core::engine::trace_log(&mut room.astate, format!("R{} J{} PASA TURNO -> {}", idx + 1, slot + 1, if passed { "OK" } else { "NO PERMITIDO" }));
                        if passed {
                            let mut rng_ap = || next_rand(&mut rng_state);
                            oa_core::engine::auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                            if game.index != idx || game.finished {
                                room.bids_ready = [None, None];
                                room.targetings = [None, None];
                            }
                            broadcast_msg = Some(snapshot_msg(&code, room));
                        }
                    }
                    if let Some(msg) = broadcast_msg {
                        let _ = room.tx.send(msg);
                    }
                }
            }
            "rollback" => {
                let (Some(code), Some(_slot)) = (my_room.clone(), my_slot) else { continue };
                let mut rooms = state.rooms.lock().await;
                let mut broadcast_msg: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    if let Some(game) = room.game.as_mut() {
                        let idx = game.index;
                        let resolved_current = game.results.get(idx).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false) && !game.finished;
                        let ok = if resolved_current {
                            oa_core::engine::rollback_to(game, &mut room.astate, idx)
                        } else {
                            rollback_current(game, &mut room.astate)
                        };
                        oa_core::engine::trace_log(&mut room.astate, format!("R{} J{} DESHACER -> {}", idx + 1, _slot + 1, if ok { "OK" } else { "NO PERMITIDO" }));
                        if ok {
                            room.bids_ready = [None, None];
                            room.targetings = [None, None];
                        }
                    }
                    broadcast_msg = Some(snapshot_msg(&code, room));
                }
                if let Some(msg) = broadcast_msg {
                    if let Some(room) = rooms.get(&code) {
                        let _ = room.tx.send(msg);
                    }
                }
            }
            "ability" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let pending_index = action.payload.as_ref().and_then(|p| p.get("pending_index")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut direct_err: Option<String> = None;
                let mut broadcast_msg: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    if let Some(game) = room.game.as_mut() {
                        let mut rng = || next_rand(&mut rng_state);
                        match activate_manual_ability(&data, game, &mut room.astate, slot, pending_index, &mut rng) {
                            Ok(ActivationOutcome::NeedsTargeting(t)) => {
                                room.targetings[slot] = Some(t);
                            }
                            Ok(ActivationOutcome::Direct) => {
                                let mut rng_ap = || next_rand(&mut rng_state);
                                oa_core::engine::auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                            }
                            Err(e) => direct_err = Some(e),
                        }
                        broadcast_msg = Some(snapshot_msg(&code, room));
                    }
                }
                drop(rooms);
                if let Some(e) = direct_err {
                    let _ = out_tx.send(json!({"type": "error", "message": e}).to_string()).await;
                } else if let Some(msg) = broadcast_msg {
                    let mut rooms = state.rooms.lock().await;
                    if let Some(room) = rooms.get_mut(&code) {
                        let _ = room.tx.send(msg);
                    }
                }
            }
            "resolve" => {
                let (Some(code), Some(slot)) = (my_room.clone(), my_slot) else { continue };
                let invoked_index = action.payload.as_ref().and_then(|p| p.get("invoked_index")).and_then(|v| v.as_u64());
                let won_index = action.payload.as_ref().and_then(|p| p.get("index")).and_then(|v| v.as_u64());
                let mut rooms = state.rooms.lock().await;
                let data = rooms.get(&code).and_then(|r| r.data.clone()).map(|a| (*a).clone()).unwrap_or_else(|| (*state.data).clone());
                let mut direct_err: Option<String> = None;
                let mut broadcast_msg: Option<String> = None;
                if let Some(room) = rooms.get_mut(&code) {
                    if let Some(t) = room.targetings[slot].take() {
                        if let Some(game) = room.game.as_mut() {
                            let mut t = t;
                            let mut rng = || next_rand(&mut rng_state);
                            let outcome = if let Some(ii) = invoked_index {
                                oa_core::engine::resolve_invoked_target_mut(&data, game, &mut room.astate, &mut t, ii as usize, &mut rng)
                            } else if let Some(wi) = won_index {
                                resolve_target(&data, game, &mut room.astate, &mut t, wi as usize, &mut rng)
                            } else {
                                Err("resolve sin índice".to_string())
                            };
                            match outcome {
                                Ok(ResolveOutcome::Done) => {
                                    if let Some(t2) = room.astate.auto_targeting.take() {
                                        let owner = t2.pid;
                                        room.targetings[owner] = Some(t2);
                                    }
                                    let mut rng_ap = || next_rand(&mut rng_state);
                                    oa_core::engine::auto_pass_phase(&data, game, &mut room.astate, &mut rng_ap);
                                }
                                Ok(ResolveOutcome::KeepTargeting) => {
                                    room.targetings[slot] = Some(t);
                                }
                                Err(e) => {
                                    room.targetings[slot] = Some(t);
                                    direct_err = Some(e);
                                }
                            }
                        } else {
                            room.targetings[slot] = Some(t);
                        }
                        broadcast_msg = Some(snapshot_msg(&code, room));
                    }
                }
                drop(rooms);
                if let Some(e) = direct_err {
                    let _ = out_tx.send(json!({"type": "error", "message": e}).to_string()).await;
                } else if let Some(msg) = broadcast_msg {
                    let mut rooms = state.rooms.lock().await;
                    if let Some(room) = rooms.get_mut(&code) {
                        let _ = room.tx.send(msg);
                    }
                }
            }
            _ => {}
        }
        // El reenvío de snapshots va en la tarea spawn_forwarder de create/join.
    }
    if let (Some(code), Some(slot)) = (my_room, my_slot) {
        let mut rooms = state.rooms.lock().await;
        let mut remove = false;
        if let Some(room) = rooms.get_mut(&code) {
            if slot < 2 && room.slots[slot] {
                room.slots[slot] = false;
                if slot == 1 { room.guest_name.clear(); }
                if room.slots[0] || room.slots[1] {
                    let _ = room.tx.send(json!({"type": "peer_left", "slot": slot}).to_string());
                }
                remove = !room.slots[0];
            }
        }
        if remove {
            rooms.remove(&code);
        }
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn open_rooms(State(state): State<AppState>) -> impl IntoResponse {
    let rooms = state.rooms.lock().await;
    let mut list: Vec<(&String, &Room)> = rooms
        .iter()
        .filter(|(_, r)| r.slots[0] && !r.slots[1] && !r.started && r.game.is_none())
        .collect();
    list.sort_by(|a, b| b.1.created_at.cmp(&a.1.created_at));
    let items: Vec<serde_json::Value> = list
        .into_iter()
        .map(|(code, r)| json!({
            "code": code,
            "host": if r.host_name.is_empty() { "Jugador 1" } else { r.host_name.as_str() },
            "players": 1,
            "capacity": 2,
            "createdAt": r.created_at,
        }))
        .collect();
    (
        [
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Json(json!({"rooms": items})),
    )
}

#[tokio::main]
async fn main() {
    let data = Arc::new(GameData::load());
    println!("Datos cargados: {} cartas, {} habilidades", data.characters.len(), data.abilities.len());
    let state = AppState { rooms: Arc::new(Mutex::new(HashMap::new())), data };
    let dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../client/dist");
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/rooms", get(open_rooms))
        .fallback_service(ServeDir::new(dist).append_index_html_on_directories(true))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.expect("bind 3000");
    println!("Servidor en http://127.0.0.1:3000/ws (y cliente estático en /)");
    axum::serve(listener, app).await.expect("serve");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_does_not_leak_open_blind_bid() {
        let data = GameData::load();
        let catalog: Vec<_> = data.characters.iter().take(2).cloned().collect();
        let mut seed = 7u64;
        let mut rng = || next_rand(&mut seed);
        let opts = GameOptions { count: Some(2), mode: Some("blind".to_string()), ..Default::default() };
        let mut game = create_game(&["A", "B"], 0, &catalog, &mut rng, &opts).unwrap();
        game.bids[0] = [7, 0];
        let (tx, _) = broadcast::channel::<String>(4);
        let mut room = Room {
            tx, slots: [true, true], game: Some(game), astate: AbilityState::new(), targetings: [None, None],
            bids_ready: [Some(7), None], data: None, host_name: "A".into(), guest_name: "B".into(), started: true, created_at: 0,
        };
        let v: serde_json::Value = serde_json::from_str(&snapshot_msg("ABCDEF", &room)).unwrap();
        assert_eq!(v["state"]["game"]["bids"][0], serde_json::json!([0, 0]));
        room.game.as_mut().unwrap().results[0].winner = Some(0);
        room.game.as_mut().unwrap().results[0].price = Some(7);
        let v: serde_json::Value = serde_json::from_str(&snapshot_msg("ABCDEF", &room)).unwrap();
        assert_eq!(v["state"]["game"]["bids"][0], serde_json::json!([7, 0]));
    }
}
