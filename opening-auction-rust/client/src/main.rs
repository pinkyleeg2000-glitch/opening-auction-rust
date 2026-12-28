//! Cliente web (Leptos CSR/WASM).
//! Paso 1: conexión WebSocket al `oa-server` con salas de 2 jugadores.
//! Paso 4: partida local jugable (hotseat, 2 en este dispositivo) con el
//! motor `oa-core`, misma hoja de estilos que el juego JS.

use leptos::*;
use oa_core::engine::*;
use oa_core::repro::{Repro, ReproAction, ReproSnapshot};
use oa_core::state::{create_game, Game, GameOptions};
use oa_core::{CardData, ClientAction, GameData};
use std::cell::Cell;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{MessageEvent, WebSocket};

// Efecto visual: tirada animada (dados/moneda) o toast de texto.
#[derive(Clone, PartialEq)]
struct FxAnim {
    kind: &'static str, // "dice" | "coin" | "toast"
    sides: i64,
    values: Vec<i64>,
    result: String,
    text: String,
}

// Generacion del efecto actual: las animaciones viejas no pisan a las nuevas.
thread_local! { static FX_GEN: Cell<u64> = Cell::new(0); }

fn next_fx_gen() -> u64 {
    FX_GEN.with(|c| { let v = c.get() + 1; c.set(v); v })
}

// Tirada ya resuelta que se puede animar leyendo el historial del motor.
// No vuelve a tirar nada: las caras vienen de entry.rolls (o del total antiguo).
fn roll_fx(entry: &HistoryEntry) -> Option<FxAnim> {
    let is_coin = entry.coin.is_some()
        || matches!(entry.typ.as_str(), "izuku-coin" | "todoroki-coin" | "allmight-coin");
    if is_coin {
        let heads = match &entry.coin {
            Some(c) => c.eq_ignore_ascii_case("cara"),
            None => entry.heads,
        };
        return Some(FxAnim {
            kind: "coin",
            sides: 2,
            values: vec![if heads { 1 } else { 0 }],
            result: if heads { "CARA" } else { "CRUZ" }.to_string(),
            text: String::new(),
        });
    }
    let sides = entry.sides?;
    let roll = entry.roll.or(entry.amount)?;
    let mut values = entry.rolls.clone();
    if values.is_empty() { values.push(roll); }
    Some(FxAnim { kind: "dice", sides, values, result: roll.to_string(), text: String::new() })
}

fn show_roll_fx(set_fx: WriteSignal<Option<FxAnim>>, mut anim: FxAnim, text: String) {
    let gen = next_fx_gen();
    anim.text = text;
    let n = anim.values.len().max(1) as u32;
    // La animacion termina antes del timeout; se deja ~1 s para leer el resultado.
    let total_ms = if anim.kind == "coin" { 2400 } else if anim.sides == 6 { 720 + n * 240 + 1350 } else { 720 + n * 180 + 1350 };
    set_fx.set(Some(anim));
    if let Some(window) = web_sys::window() {
        let timeout = Closure::once_into_js(move || if FX_GEN.with(|c| c.get()) == gen { set_fx.set(None); });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(timeout.unchecked_ref(), total_ms as i32);
    }
}

fn show_fx(set_fx: WriteSignal<Option<FxAnim>>, text: String) {
    // Como el JS: el toast de texto se queda ~2,8 s.
    let gen = next_fx_gen();
    set_fx.set(Some(FxAnim { kind: "toast", sides: 0, values: Vec::new(), result: String::new(), text }));
    if let Some(window) = web_sys::window() {
        let timeout = Closure::once_into_js(move || if FX_GEN.with(|c| c.get()) == gen { set_fx.set(None); });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(timeout.unchecked_ref(), 2800);
    }
}

fn roll_pips(n: i64) -> impl IntoView {
    const PIPS: [&[(u8, u8)]; 7] = [
        &[],
        &[(2, 2)],
        &[(1, 1), (3, 3)],
        &[(1, 1), (2, 2), (3, 3)],
        &[(1, 1), (1, 3), (3, 1), (3, 3)],
        &[(1, 1), (1, 3), (2, 2), (3, 1), (3, 3)],
        &[(1, 1), (1, 3), (2, 1), (2, 3), (3, 1), (3, 3)],
    ];
    PIPS[n.clamp(1, 6) as usize].iter().map(|&(r, c)| view! {
        <i class="roll-pip" style=format!("grid-row:{r};grid-column:{c}")></i>
    }).collect_view()
}

fn roll_die(value: i64, delay_ms: i32) -> impl IntoView {
    let (rx, ry) = match value {
        1 => (0, 0),
        2 => (-90, 0),
        3 => (0, -90),
        4 => (0, 90),
        5 => (90, 0),
        _ => (0, 180),
    };
    view! {
        <div class="roll-die" style=format!("--delay:{}s", delay_ms as f64 / 1000.0)>
            <div class="roll-die__toss">
                <div class="roll-cube" style=format!("--rx:{rx}deg;--ry:{ry}deg")>
                    <div class="roll-cube__face roll-face--1">{roll_pips(1)}</div>
                    <div class="roll-cube__face roll-face--2">{roll_pips(2)}</div>
                    <div class="roll-cube__face roll-face--3">{roll_pips(3)}</div>
                    <div class="roll-cube__face roll-face--4">{roll_pips(4)}</div>
                    <div class="roll-cube__face roll-face--5">{roll_pips(5)}</div>
                    <div class="roll-cube__face roll-face--6">{roll_pips(6)}</div>
                </div>
            </div>
        </div>
    }
}

fn roll_reel(value: i64, sides: i64, delay_ms: i32) -> impl IntoView {
    let sides = sides.max(2);
    let cycles = if sides >= 30 { 2 } else { 3 };
    let mut nums: Vec<i64> = Vec::new();
    for _ in 0..cycles {
        for n in 1..=sides { nums.push(n); }
    }
    nums.push(value);
    let steps = (nums.len() - 1) as i64;
    let items = nums.into_iter().map(|n| view! { <div class="roll-reel__item">{n}</div> }).collect_view();
    view! {
        <div class="roll-reel" style=format!("--end:-{}px;--delay:{}s", steps * 132, delay_ms as f64 / 1000.0)>
            <div class="roll-reel__strip">{items}</div>
        </div>
    }
}

fn roll_fx_view(a: FxAnim) -> impl IntoView {
    let n = a.values.len().max(1);
    let result_delay = if a.kind == "coin" {
        1.02
    } else if a.sides == 6 {
        (n - 1) as f64 * 0.24 + 0.95
    } else {
        (n - 1) as f64 * 0.18 + 1.05
    };
    let label = if a.kind == "coin" {
        "MONEDA".to_string()
    } else if a.sides == 6 {
        if n > 1 { format!("{} DADOS d6", n) } else { "DADO d6".to_string() }
    } else if n > 1 {
        format!("{} DADOS d{}", n, a.sides)
    } else {
        format!("DADO d{}", a.sides)
    };
    let total: i64 = a.values.iter().sum();
    let result_line = if a.kind == "coin" {
        a.result.clone()
    } else if n > 1 {
        let joined = a.values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" + ");
        if a.sides == 6 { format!("{joined} = {total} ★") } else { format!("{joined} = {total}") }
    } else if a.sides == 6 {
        format!("{total} ★")
    } else {
        total.to_string()
    };
    let doubles = a.kind == "dice" && a.sides == 6 && n > 1 && a.values.iter().all(|v| *v == a.values[0]);
    let stage = if a.kind == "coin" {
        let back = a.result == "CRUZ";
        let end = if back { "180" } else { "0" };
        view! {
            <div class="roll-coin">
                <div class="roll-coin__bounce">
                    <div class="roll-coin__disc" style=format!("--end:{end}deg")>
                        <div class="roll-coin__face roll-coin__front"><span>"★"</span><b>"CARA"</b></div>
                        <div class="roll-coin__face roll-coin__back"><span>"✦"</span><b>"CRUZ"</b></div>
                    </div>
                </div>
            </div>
        }.into_view()
    } else if a.sides == 6 {
        let dice = a.values.iter().enumerate().map(|(i, v)| roll_die(*v, i as i32 * 240)).collect_view();
        view! { <div class="roll-dice">{dice}</div> }.into_view()
    } else {
        let reels = a.values.iter().enumerate().map(|(i, v)| roll_reel(*v, a.sides, i as i32 * 180)).collect_view();
        view! { <div class="roll-dice roll-dice--reels">{reels}</div> }.into_view()
    };
    let text = a.text.clone();
    view! {
        <div class=format!("roll-fx is-{}", a.kind)>
            <div class="roll-fx__card">
                <span class="roll-fx__label">{label}</span>
                <div class="roll-fx__stage">{stage}</div>
                {doubles.then(|| view! { <span class="roll-fx__doubles">"¡DOBLES!"</span> })}
                <div class="roll-fx__result" style=format!("animation-delay:{result_delay:.2}s")>{result_line}</div>
                {(!text.is_empty()).then(|| view! { <p class="roll-fx__text">{text}</p> })}
            </div>
        </div>
    }
}

fn ws_url() -> String {
    let window = web_sys::window();
    let host = window
        .as_ref()
        .and_then(|w| w.location().hostname().ok())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    if host.ends_with(".pages.dev") {
        return "wss://subasta-anime-ws.pinkyleeg2000.workers.dev/ws".to_string();
    }
    let port = window.as_ref().and_then(|w| w.location().port().ok()).unwrap_or_default();
    if port == "3000" || host == "localhost" || host == "127.0.0.1" {
        format!("ws://{host}:3000/ws")
    } else {
        format!("wss://{host}/ws")
    }
}

fn api_rooms_url() -> String {
    let ws = ws_url();
    let base = if let Some(rest) = ws.strip_prefix("wss://") {
        format!("https://{rest}")
    } else if let Some(rest) = ws.strip_prefix("ws://") {
        format!("http://{rest}")
    } else {
        ws
    };
    format!("{}/api/rooms", base.trim_end_matches("/ws"))
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
struct OpenRoom {
    code: String,
    host: String,
    players: usize,
    capacity: usize,
}

#[derive(serde::Deserialize)]
struct OpenRoomsResponse {
    rooms: Vec<OpenRoom>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct ChatMessage {
    from: usize,
    text: String,
}

async fn fetch_open_rooms() -> Result<Vec<OpenRoom>, String> {
    let win = web_sys::window().ok_or_else(|| "No se pudieron cargar las salas".to_string())?;
    let stamp = win.performance().map(|p| p.now() as u64).unwrap_or(0);
    let url = format!("{}?t={}", api_rooms_url(), stamp);
    let resp_value = wasm_bindgen_futures::JsFuture::from(win.fetch_with_str(&url))
        .await
        .map_err(|_| "No se pudieron cargar las salas".to_string())?;
    let resp: web_sys::Response = resp_value.dyn_into().map_err(|_| "Listado de salas no válido".to_string())?;
    if !resp.ok() {
        return Err(format!("No se pudieron cargar las salas ({})", resp.status()));
    }
    let text_promise = resp.text().map_err(|_| "Listado de salas no válido".to_string())?;
    let text_value = wasm_bindgen_futures::JsFuture::from(text_promise)
        .await
        .map_err(|_| "Listado de salas no válido".to_string())?;
    let text = text_value.as_string().ok_or_else(|| "Listado de salas no válido".to_string())?;
    let parsed: OpenRoomsResponse = serde_json::from_str(&text).map_err(|_| "Listado de salas no válido".to_string())?;
    Ok(parsed.rooms)
}

fn normalize_player_name(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(20).collect()
}

fn load_user_name() -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("openingAuctionUserNameV1").ok().flatten())
        .map(|v| normalize_player_name(&v))
        .unwrap_or_default()
}

fn save_user_name(name: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("openingAuctionUserNameV1", name);
    }
}

fn copy_to_clipboard(text: String) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(win) = web_sys::window() {
            let _ = wasm_bindgen_futures::JsFuture::from(win.navigator().clipboard().write_text(&text)).await;
        }
    });
}

// Run the Clipboard API directly from a click, not from a later async task:
// mobile browsers require transient user activation.
fn copy_repro_text(text: &str, status: WriteSignal<String>) {
    let Some(win) = web_sys::window() else {
        status.set("Portapapeles no disponible. Descarga el archivo.".into());
        return;
    };
    let nav = win.navigator();
    let result = (|| -> Result<js_sys::Promise, wasm_bindgen::JsValue> {
        let clipboard = js_sys::Reflect::get(nav.as_ref(), &wasm_bindgen::JsValue::from_str("clipboard"))?;
        let write = js_sys::Reflect::get(&clipboard, &wasm_bindgen::JsValue::from_str("writeText"))?
            .dyn_into::<js_sys::Function>()?;
        write.call1(&clipboard, &wasm_bindgen::JsValue::from_str(text))?.dyn_into::<js_sys::Promise>()
    })();
    let Ok(promise) = result else {
        status.set("Portapapeles no disponible. Descarga el archivo.".into());
        return;
    };
    status.set("Copiando…".into());
    wasm_bindgen_futures::spawn_local(async move {
        let message = if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
            "Repro copiado al portapapeles."
        } else {
            "El navegador no permitió copiar. Descarga el archivo o selecciona el texto."
        };
        status.set(message.into());
    });
}

fn download_repro(text: &str) -> Result<(), wasm_bindgen::JsValue> {
    let win = web_sys::window().ok_or_else(|| wasm_bindgen::JsValue::from_str("Sin ventana"))?;
    let doc = win.document().ok_or_else(|| wasm_bindgen::JsValue::from_str("Sin documento"))?;
    let body = doc.body().ok_or_else(|| wasm_bindgen::JsValue::from_str("Sin documento activo"))?;
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let anchor = doc.create_element("a")?.dyn_into::<web_sys::HtmlAnchorElement>()?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    anchor.set_href(&url);
    anchor.set_download("repro.json");
    if let Err(e) = body.append_child(&anchor) {
        let _ = web_sys::Url::revoke_object_url(&url);
        return Err(e);
    }
    anchor.click();
    anchor.remove();
    // Safari can consume the blob asynchronously after the click.
    let cb = Closure::once_into_js(move || { let _ = web_sys::Url::revoke_object_url(&url); });
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 60_000);
    Ok(())
}

fn badge_title(data: &oa_core::GameData, effect: &str) -> String {
    data.abilities.values().find(|a| a.effect == effect).and_then(|a| a.desc.clone().or_else(|| a.label.clone())).unwrap_or_default()
}

// Recorta una puja al rango válido del jugador: saldo (o ∞ con Infinito) y,
// con Itachi rival, pujas pares desde 2 €.
fn clamp_bid_input(v: i64, min_bid: i64, max_bid: i64, even: bool) -> i64 {
    let hi = max_bid.max(min_bid);
    let mut v = v.clamp(min_bid, hi);
    if even && v % 2 != 0 {
        v = if v + 1 <= hi { v + 1 } else { v - 1 };
    }
    v.max(min_bid)
}

fn next_bid_min(base_min: i64, current: i64, has_bid: bool, even: bool) -> i64 {
    if !has_bid { return base_min.max(1); }
    let next = if even { ((current / 2) + 1) * 2 } else { current + 1 };
    next.max(base_min).max(1)
}

fn bid_limits(g: &oa_core::state::Game, data: &oa_core::GameData, st: &oa_core::engine::AbilityState, pid: usize, idx: usize) -> (i64, i64, bool, bool) {
    let even = oa_core::engine::rival_even_restricted(data, g, pid);
    let min_bid = if even { 2 } else { 1 };
    let saldo = oa_core::state::saldo_before(g, pid, idx);
    let max_bid = if st.active_infinite[pid] { 9999 } else if even { (saldo.max(0) / 2) * 2 } else { saldo.max(0) };
    let can_bid = oa_core::state::can_player_win(g, pid, idx) && max_bid >= min_bid;
    (min_bid, max_bid, even, can_bid)
}

fn can_use_now(g: &oa_core::state::Game, st: &oa_core::engine::AbilityState, pid: usize, effect: &str) -> bool {
    oa_core::engine::can_use_ability_now(g, st, pid, effect)
}

// isMovedResult (app.js:402): invocadas, robadas y movidas van al final.
fn is_moved_result(r: &oa_core::state::RoundResult) -> bool {
    r.invoked || r.stolen_makima || r.moved_from.is_some()
}

fn both_passed(st: &oa_core::engine::AbilityState) -> bool {
    st.turn_passed.iter().all(|x| *x)
}

// Misma condición que usa la vista para decidir si la partida terminó.
fn is_finished(g: &oa_core::state::Game, st: &oa_core::engine::AbilityState) -> bool {
    let turn_pending = g.results.get(g.index).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false) && !both_passed(st);
    g.finished || (oa_core::state::auction_over(g) && !turn_pending)
}

// Espejo de computeQuintWinner (app.js:1079-1087) como respaldo cuando el
// servidor aún no ha fijado instant_winner.
fn quint_winner(g: &oa_core::state::Game) -> Option<usize> {
    if g.instant_winner.is_some() {
        return g.instant_winner;
    }
    const QUINTS: [&str; 5] = ["mal-161470", "126372", "126373", "126374", "126375"];
    (0..2).find(|&pid| {
        let mut alive: Vec<String> = Vec::new();
        for (i, r) in g.results.iter().enumerate() {
            if r.winner == Some(pid) && !r.destroyed {
                if let Some(o) = g.openings.get(i) {
                    if QUINTS.contains(&o.id_string().as_str()) { alive.push(o.id_string()); }
                }
            }
        }
        for inv in &g.invoked[pid] {
            if !inv.destroyed && QUINTS.contains(&inv.card.id_string().as_str()) { alive.push(inv.card.id_string()); }
        }
        QUINTS.iter().all(|q| alive.iter().any(|a| a == q))
    })
}

// Por qué un botón ⚡ está deshabilitado, para mostrarlo en el tooltip.
fn ability_block_reason(g: &oa_core::state::Game, st: &oa_core::engine::AbilityState, pid: usize, mana: i64, effect: &str, source_destroyed: bool) -> &'static str {
    if st.silenced[pid] { return "Silenciada"; }
    if source_destroyed { return "Fuente destruida"; }
    if mana > 0 && g.mana[pid] < mana { return "Maná insuficiente"; }
    if !can_use_now(g, st, pid, effect) {
        let resolved = g.results.get(g.index).map(|r| r.winner.is_some() || r.unsold).unwrap_or(false);
        return if resolved { "Espera tu turno" } else { "Solo tras resolver la puja" };
    }
    ""
}
// Mismo saldo/elementos que updatePanels del JS: si la ronda actual ya está
// resuelta pero el índice sigue en ella, descuenta la compra y suma la carta.
fn display_saldo(g: &Game, pid: usize, idx: usize) -> i64 {
    let paid = g.results.get(idx).filter(|r| r.winner == Some(pid)).and_then(|r| r.price).unwrap_or(0);
    oa_core::state::saldo_before(g, pid, idx) - paid
}

fn display_items(g: &Game, pid: usize, idx: usize) -> i64 {
    let extra = if g.results.get(idx).map(|r| oa_core::state::occupies_slot(r, pid)).unwrap_or(false) { 1 } else { 0 };
    oa_core::state::slot_items_before(g, pid, idx) + extra
}

fn mana_icons(mana: i64, max: i64) -> String {
    let cap = max.max(0) as usize;
    let m = mana.clamp(0, max.max(0)) as usize;
    format!("{}{}", "◆".repeat(m), "◇".repeat(cap.saturating_sub(m)))
}

// Palabras clave de las descripciones con color propio (criterio: una familia
// de color por tipo de efecto). Se aplica al texto visible, no a los tooltips.
#[derive(Clone, Debug, PartialEq)]
enum DescToken {
    Text(String),
    Keyword(String, &'static str),
    Card(String, usize),
}

type CardClick = std::rc::Rc<dyn Fn(CardData)>;

fn is_word_char(c: char) -> bool { c.is_alphanumeric() || c == '_' }

fn starts_with_ci(chars: &[char], pos: usize, pat: &str) -> Option<usize> {
    let mut idx = pos;
    for pc in pat.chars() {
        let c = *chars.get(idx)?;
        if c.to_lowercase().next()? != pc.to_lowercase().next()? { return None; }
        idx += 1;
    }
    Some(idx)
}

fn keyword_class(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    let rules: &[(&str, &str)] = &[
        ("maná", "kw-mana"),
        ("mana", "kw-mana"),
        ("estrella", "kw-stars"),
        ("escudo", "kw-shield"),
        ("proteg", "kw-protect"),
        ("inmortal", "kw-immortal"),
        ("invoc", "kw-invoke"),
        ("rob", "kw-steal"),
        ("destru", "kw-destroy"),
        ("elimin", "kw-destroy"),
        ("dañ", "kw-damage"),
        ("quem", "kw-damage"),
        ("turno", "kw-turn"),
        ("ronda", "kw-turn"),
    ];
    rules.iter().find(|(stem, _)| w.starts_with(stem)).map(|(_, cls)| *cls)
}

fn desc_tokens(data: &GameData, text: &str) -> Vec<DescToken> {
    let chars: Vec<char> = text.chars().collect();
    let mut names: Vec<(String, usize, usize)> = data.characters.iter().enumerate()
        .filter(|(_, c)| c.name.chars().count() >= 3)
        .map(|(i, c)| (c.name.clone(), i, c.name.chars().count()))
        .collect();
    // Alias inequívocos: primera palabra de nombres compuestos única en el catálogo.
    let mut first_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for c in &data.characters {
        if let Some(first) = c.name.split_whitespace().next() {
            if first.chars().count() >= 3 {
                *first_counts.entry(first.to_lowercase()).or_insert(0) += 1;
            }
        }
    }
    let existing: std::collections::HashSet<String> = names.iter().map(|(n, _, _)| n.to_lowercase()).collect();
    for (i, c) in data.characters.iter().enumerate() {
        let Some(first) = c.name.split_whitespace().next() else { continue; };
        let len = first.chars().count();
        if len < 3 { continue; }
        let key = first.to_lowercase();
        if first_counts.get(&key).copied().unwrap_or(0) == 1 && !existing.contains(&key) {
            names.push((first.to_string(), i, len));
        }
    }
    names.sort_by(|a, b| b.2.cmp(&a.2));
    let mut out: Vec<DescToken> = Vec::new();
    let mut buf = String::new();
    let flush = |buf: &mut String, out: &mut Vec<DescToken>| {
        if !buf.is_empty() { out.push(DescToken::Text(std::mem::take(buf))); }
    };
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let boundary = i == 0 || !is_word_char(chars[i - 1]);
        if boundary {
            let hit = names.iter().find(|entry| {
                starts_with_ci(&chars, i, &entry.0)
                    .map(|end| end == chars.len() || !is_word_char(chars[end]))
                    .unwrap_or(false)
            }).cloned();
            if let Some((_, idx, len)) = hit {
                flush(&mut buf, &mut out);
                out.push(DescToken::Card(chars[i..i + len].iter().collect(), idx));
                i += len;
                continue;
            }
        }
        if c == '◆' {
            flush(&mut buf, &mut out);
            out.push(DescToken::Keyword("◆".to_string(), "kw-mana"));
            i += 1;
            continue;
        }
        if c == '★' {
            flush(&mut buf, &mut out);
            out.push(DescToken::Keyword("★".to_string(), "kw-stars"));
            i += 1;
            continue;
        }
        if boundary && is_word_char(c) {
            let mut j = i;
            while j < chars.len() && is_word_char(chars[j]) { j += 1; }
            let word: String = chars[i..j].iter().collect();
            if let Some(cls) = keyword_class(&word) {
                flush(&mut buf, &mut out);
                out.push(DescToken::Keyword(word, cls));
                i = j;
                continue;
            }
            buf.push_str(&word);
            i = j;
            continue;
        }
        buf.push(c);
        i += 1;
    }
    flush(&mut buf, &mut out);
    out
}

fn desc_view(data: &GameData, text: &str, on_card: &CardClick) -> impl IntoView {
    let tokens = desc_tokens(data, text);
    let cards: Vec<Option<CardData>> = tokens.iter().map(|t| match t {
        DescToken::Card(_, idx) => data.characters.get(*idx).cloned(),
        _ => None,
    }).collect();
    tokens.into_iter().zip(cards).map(|(tok, card)| match tok {
        DescToken::Text(t) => view! { <span>{t}</span> }.into_view(),
        DescToken::Keyword(t, cls) => view! { <span class=cls>{t}</span> }.into_view(),
        DescToken::Card(name, _) => {
            let cb = on_card.clone();
            let c = card.clone();
            let title = format!("Ver ficha de {name}");
            view! {
                <button type="button" class="card-link" title=title on:click=move |ev| {
                    ev.stop_propagation();
                    if let Some(card) = c.clone() { cb(card); }
                }>{name}</button>
            }.into_view()
        }
    }).collect_view()
}

// Personajes mencionados en la descripción + opciones del pool de invocación.
// La disponibilidad se calcula con el mismo criterio que el motor.
fn linked_people(data: &GameData, g: &Game, card: &CardData) -> Vec<(CardData, bool)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let own_id = card.id_string();
    if let Some(ab) = ability_for(data, card, None) {
        let desc = if ab.desc.is_empty() { ab.label.clone().unwrap_or_else(|| ab.effect.clone()) } else { ab.desc.clone() };
        for tok in desc_tokens(data, &desc) {
            if let DescToken::Card(_, idx) = tok {
                if let Some(c) = data.characters.get(idx).cloned() {
                    let id = c.id_string();
                    if id != own_id && seen.insert(id.clone()) {
                        let available = oa_core::engine::can_summon_card(g, &id);
                        out.push((c, available));
                    }
                }
            }
        }
    }
    for c in oa_core::engine::linked_pool_candidates(data, card) {
        let id = c.id_string();
        if id != own_id && seen.insert(id.clone()) {
            let available = oa_core::engine::can_summon_card(g, &id);
            out.push((c, available));
        }
    }
    out
}

fn linked_chip(card: CardData, available: bool, on_card: &CardClick) -> impl IntoView {
    let cb = on_card.clone();
    let c = card.clone();
    let name = card.name.clone();
    let image = card.image.clone();
    let title = if available { format!("Ver ficha de {name}") } else { format!("{name} ya está en la partida · ver ficha") };
    view! {
        <button type="button" class=format!("linked-person{}", if available { "" } else { " is-unavailable" }) title=title on:click=move |ev| {
            ev.stop_propagation();
            cb(c.clone());
        }>
            {(!image.is_empty()).then(|| view! { <img class="linked-person__img" src=image.clone() alt="" loading="lazy" /> })}
            <span>{name.clone()}</span>
        </button>
    }
}

fn card_extras_view(data: &GameData, g: &Game, st: &AbilityState, card: &CardData, idx: usize, on_card: &CardClick) -> impl IntoView {
    let statuses = {
        let r = g.results.get(idx).cloned().unwrap_or_default();
        let owner = r.winner.unwrap_or_else(|| if st.protected_ids.first().map(|ids| ids.contains(&card.id_string())).unwrap_or(false) { 0 } else { 1 });
        status_badges(data, g, st, owner, card, &r)
    };
    let states_view = (!statuses.is_empty()).then(|| view! {
        <ul class="stage-states">
            {statuses.into_iter().map(|(_cls, text, tip)| view! {
                <li class="stage-state"><strong>{text}</strong><span>{tip}</span></li>
            }).collect_view()}
        </ul>
    });
    let linked = linked_people(data, g, card);
    let count = linked.len();
    let chips = linked.into_iter().map(|(c, available)| linked_chip(c, available, on_card)).collect_view();
    let linked_view = if count == 0 {
        view! { <span></span> }.into_view()
    } else if count > 6 {
        view! {
            <details class="stage-linked stage-linked--more">
                <summary>{format!("Personajes vinculados · {} opciones", count)}</summary>
                <div class="stage-linked__list">{chips}</div>
            </details>
        }.into_view()
    } else {
        view! {
            <div class="stage-linked">
                <span class="stage-linked__label">"Personajes vinculados"</span>
                <div class="stage-linked__list">{chips}</div>
            </div>
        }.into_view()
    };
    view! { <div class="stage-card-extra">{states_view}{linked_view}</div> }
}

fn rand_with(seed: StoredValue<Cell<u64>>) -> impl FnMut() -> f64 {
    move || {
        // Ojo: get_value() clona la Cell; hay que mutar dentro de with_value.
        let s = seed.with_value(|cell| {
            let mut s = cell.get();
            if s == 0 {
                s = 0x9E3779B97F4A7C15;
            }
            s ^= s << 13;
            s ^= s >> 25;
            s ^= s << 27;
            cell.set(s);
            s
        });
        ((s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

// Formato competitivo (lote 55, ajustado en el 68): la baraja es todo el pool
// (la subasta no se corta a 10 cartas; sigue mientras queden cartas y alguien
// tenga hueco o saldo), 5 huecos base por jugador (los extra de habilidades
// suman), 30 €, 5 de maná, pierde-y-abre y pool Solo habilidades.
// `mode` elige puja estándar ("spoken") o a ciegas ("blind").
fn competitive_options(mode: &str, pool_len: usize) -> GameOptions {
    GameOptions {
        count: Some(pool_len),
        max_items: Some(5),
        starting_money: Some(30),
        starting_mana: Some(5),
        mode: Some(if mode == "spoken" { "spoken".to_string() } else { "blind".to_string() }),
        clip_mode: Some("drop".to_string()),
        start_order: Some("loser".to_string()),
        pool_label: Some("Solo habilidades".to_string()),
        ..Default::default()
    }
}

fn load_auto_pass() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("openingAuctionAutoPassV1").ok().flatten())
        .map(|v| v != "0" && v != "false")
        .unwrap_or(true)
}

fn save_auto_pass(enabled: bool) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("openingAuctionAutoPassV1", if enabled { "1" } else { "0" });
    }
}

fn fresh_seed() -> u64 {
    std::thread_local! { static COUNTER: Cell<u64> = Cell::new(0); }
    let n = COUNTER.with(|c| { let v = c.get().wrapping_add(1); c.set(v); v });
    let t = web_sys::window().and_then(|w| w.performance()).map(|p| p.now() as u64).unwrap_or(0);
    let s = t.wrapping_mul(0x9E3779B97F4A7C15) ^ n.wrapping_mul(0xBF58476D1CE4E5B9) ^ 0x94D049BB133111EB;
    if s == 0 { 0x9E3779B97F4A7C15 } else { s }
}

#[derive(Clone)]
struct ReproHeader {
    seed: u64,
    names: [String; 2],
    starter_pick: Option<usize>,
    options: GameOptions,
    pool_ids: Vec<String>,
    auto_pass: bool,
    vs_ai: bool,
}

fn stars_label(stars: i64) -> String {
    if stars > 5 {
        format!("{stars} ★")
    } else {
        let full = stars.clamp(0, 5) as usize;
        format!("{}{}", "★".repeat(full), "☆".repeat(5 - full))
    }
}

// Clave de orden cercana a localeCompare("es", { sensitivity: "base" }): pliega
// acentos y mayúsculas y adelanta la puntuación (’, ½…) antes que letras y
// dígitos, como la colación española.
fn collate_key(value: &str) -> Vec<(u8, char)> {
    search_key(value).chars().map(|c| (u8::from(c.is_alphabetic() || c.is_ascii_digit()), c)).collect()
}

// 39399 -> "39.399": miles con punto, como toLocaleString("es-ES").
fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 { out.push('.'); }
        out.push(ch);
    }
    if n < 0 { out.insert(0, '-'); }
    out
}


// Espejo de searchKey del JS (NFD, quitar acentos, minúsculas) con un mapa de
// acentos latinos: sin dependencia de normalización Unicode.
fn search_key(value: &str) -> String {
    value.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'ā' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'ē' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'ī' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'ō' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'ū' => 'u',
        'ñ' => 'n',
        'ç' | 'ć' | 'č' => 'c',
        'ý' | 'ÿ' => 'y',
        'š' => 's',
        'ž' => 'z',
        'ł' => 'l',
        other => other,
    }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AbilityKind {
    Attack,
    Control,
    Defense,
    Summon,
    Special,
}

impl AbilityKind {
    fn from_key(key: &str) -> Self {
        match key {
            "attack" => Self::Attack,
            "control" => Self::Control,
            "defense" => Self::Defense,
            "summon" => Self::Summon,
            _ => Self::Special,
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::Attack => "attack",
            Self::Control => "control",
            Self::Defense => "defense",
            Self::Summon => "summon",
            Self::Special => "special",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Attack => "Ataque",
            Self::Control => "Control",
            Self::Defense => "Defensa",
            Self::Summon => "Invocación",
            Self::Special => "Especial",
        }
    }
}

fn ability_kind(data: &GameData, effect: &str) -> AbilityKind {
    let key = data.effect_info.get(effect).and_then(|i| i.category.as_deref()).unwrap_or("special");
    AbilityKind::from_key(key)
}

fn ability_icon(kind: AbilityKind) -> impl IntoView {
    let class = format!("ab-kind ab-kind--{}", kind.key());
    let title = kind.label();
    let svg = match kind {
        AbilityKind::Attack => view! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14.5 3.5h6v6L9.5 20.5 3.5 14.5Z" fill="currentColor" stroke="none"/><path d="M11 7l6 6M6.5 13.5l4 4" fill="none"/></svg> }.into_view(),
        AbilityKind::Control => view! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 8h15M15 4l4 4-4 4M20 16H5M9 12l-4 4 4 4"/></svg> }.into_view(),
        AbilityKind::Defense => view! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6Z"/><path d="M9 12l2 2 4-4"/></svg> }.into_view(),
        AbilityKind::Summon => view! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2l1.9 5.6L19.5 9.5l-5.6 1.9L12 17l-1.9-5.6L4.5 9.5l5.6-1.9Z" fill="currentColor" stroke="none"/><path d="M19 16l.9 2.1L22 19l-2.1.9L19 22l-.9-2.1L16 19l2.1-.9Z" fill="currentColor" stroke="none"/></svg> }.into_view(),
        AbilityKind::Special => view! { <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8.5"/><path d="M12 6.8l1.5 3.7 3.7 1.5-3.7 1.5L12 17.2l-1.5-3.7L6.8 12l3.7-1.5Z" fill="currentColor" stroke="none"/></svg> }.into_view(),
    };
    view! { <span class=class title=title aria-label=title>{svg}</span> }
}

fn card_ability(data: &GameData, card: &CardData) -> Option<(AbilityKind, String, String)> {
    let ab = ability_for(data, card, None)?;
    let kind = ability_kind(data, &ab.effect);
    let label = ab.label.clone().unwrap_or_else(|| ab.effect.clone());
    let desc = if ab.desc.is_empty() { label.clone() } else { ab.desc.clone() };
    Some((kind, label, desc))
}

// Separa una descripción en (antes, coste de maná, después) para pintar el coste.
fn desc_parts(desc: &str) -> (String, Option<String>, String) {
    for pat in ["(Cuesta ", "(Sin coste de maná)"] {
        if let Some(i) = desc.find(pat) {
            let end = if pat == "(Sin coste de maná)" {
                i + pat.len()
            } else {
                match desc[i..].find(')') {
                    Some(j) => i + j + 1,
                    None => continue,
                }
            };
            return (desc[..i].to_string(), Some(desc[i..end].to_string()), desc[end..].to_string());
        }
    }
    (desc.to_string(), None, String::new())
}

fn mana_desc(data: &GameData, desc: &str, on_card: &CardClick) -> impl IntoView {
    let (before, cost, after) = desc_parts(desc);
    view! {
        {desc_view(data, &before, on_card)}
        {cost.map(|c| view! { <span class="mana-cost">{c}</span> })}
        {desc_view(data, &after, on_card)}
    }
}

const BADGE_SHIELD_TIP: &str = "Escudo: absorbe el próximo golpe o efecto dirigido y se rompe.";
const BADGE_PROTECT_TIP: &str = "Protegida: no puede ser objetivo de habilidades enemigas.";
const BADGE_IMMORTAL_TIP: &str = "Inmortal: no puede ser eliminada y sus ★ no bajan de 1.";
const BADGE_TAUNT_TIP: &str = "Provoca: las habilidades enemigas de un solo objetivo deben elegirla.";
const BADGE_POISON_TIP: &str = "Envenenada: pierde 1★ al final de cada ronda (mínimo 1★).";
const BADGE_BURN_TIP: &str = "Quemada: pierde 1★ al final de cada ronda durante 3 rondas.";
const BADGE_PETRIFIED_TIP: &str = "Petrificada: queda a 1★ y no puede usar su habilidad ni ganar ★ hasta que desaparezca Hancock.";
const BADGE_DESTROYED_TIP: &str = "Eliminada: no cuenta para puntos ni ocupa hueco (salvo efectos que lo indiquen).";

fn status_badges(data: &GameData, g: &Game, st: &AbilityState, pid: usize, o: &CardData, r: &oa_core::state::RoundResult) -> Vec<(&'static str, String, &'static str)> {
    let mut v = Vec::new();
    if oa_core::engine::is_petrified(g, o, r) { v.push(("history-card__badge is-petrified-badge", "🗿 Petrificada".to_string(), BADGE_PETRIFIED_TIP)); }
    if r.shield { v.push(("history-card__badge is-shield-badge", "🛡️ Escudo".to_string(), BADGE_SHIELD_TIP)); }
    if card_is_protected(st, pid, o, r) { v.push(("history-card__badge is-protected-badge", "🔒 Protegida".to_string(), BADGE_PROTECT_TIP)); }
    if oa_core::engine::is_immortal(data, o, r) { v.push(("history-card__badge is-immortal-badge", "♾ Inmortal".to_string(), BADGE_IMMORTAL_TIP)); }
    if r.taunt { v.push(("history-card__badge is-taunt-badge", "😡 Provoca".to_string(), BADGE_TAUNT_TIP)); }
    if r.poisoned { v.push(("history-card__badge is-poisoned-badge", "☠ Envenenada".to_string(), BADGE_POISON_TIP)); }
    if r.burn_turns > 0 { v.push(("history-card__badge is-burned-badge", format!("🔥 Quemada · {}", r.burn_turns), BADGE_BURN_TIP)); }
    if r.destroyed { v.push(("history-card__badge is-destroyed-badge", "✕ Eliminada".to_string(), BADGE_DESTROYED_TIP)); }
    v
}

fn status_icons(data: &GameData, g: &Game, st: &AbilityState, pid: usize, o: &CardData, r: &oa_core::state::RoundResult) -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    if r.shield { v.push(("🛡", BADGE_SHIELD_TIP)); }
    if card_is_protected(st, pid, o, r) { v.push(("🔒", BADGE_PROTECT_TIP)); }
    if oa_core::engine::is_immortal(data, o, r) { v.push(("♾", BADGE_IMMORTAL_TIP)); }
    if r.taunt { v.push(("😡", BADGE_TAUNT_TIP)); }
    if r.poisoned { v.push(("☠", BADGE_POISON_TIP)); }
    if r.burn_turns > 0 { v.push(("🔥", BADGE_BURN_TIP)); }
    if oa_core::engine::is_petrified(g, o, r) { v.push(("🗿", BADGE_PETRIFIED_TIP)); }
    v
}

fn hover_still_inside(ev: &web_sys::MouseEvent) -> bool {
    ev.current_target()
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
        .zip(ev.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()))
        .map(|(cur, rel)| cur.contains(Some(&rel)))
        .unwrap_or(false)
}

fn slot_hover_pos(ev: &web_sys::MouseEvent) -> (i32, i32) {
    let win = web_sys::window();
    let vw = win.as_ref().and_then(|w| w.inner_width().ok()).and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let vh = win.as_ref().and_then(|w| w.inner_height().ok()).and_then(|v| v.as_f64()).unwrap_or(720.0);
    const W: f64 = 240.0;
    const H: f64 = 450.0;
    const GAP: f64 = 8.0;
    let rect = ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|mut el| {
            while el.tag_name() != "BUTTON" {
                el = el.parent_element()?;
            }
            Some(el.get_bounding_client_rect())
        });
    let (left, top) = match rect {
        Some(r) => {
            let right_side = r.right() + GAP;
            let left_side = r.left() - GAP - W;
            let left = if right_side + W <= vw - GAP {
                right_side
            } else if left_side >= GAP {
                left_side
            } else {
                right_side
            };
            let top = r.top() + (r.height() - H) / 2.0;
            (left.clamp(GAP, (vw - W - GAP).max(GAP)), top.clamp(GAP, (vh - H - GAP).max(GAP)))
        }
        None => {
            let cx = ev.client_x() as f64;
            let cy = ev.client_y() as f64;
            let right_side = cx + 16.0;
            let left = if right_side + W <= vw - GAP { right_side } else { cx - 16.0 - W };
            (left.clamp(GAP, (vw - W - GAP).max(GAP)), (cy - H / 2.0).clamp(GAP, (vh - H - GAP).max(GAP)))
        }
    };
    (left.round() as i32, top.round() as i32)
}

#[derive(Clone, PartialEq)]
enum HoverSource {
    Slot { index: usize, pid: usize },
    Invoked { owner: usize, index: usize },
}

#[derive(Clone, PartialEq)]
struct HoverSlot {
    img: String,
    name: String,
    id: String,
    source: HoverSource,
    tags: Vec<(&'static str, &'static str)>,
    x: i32,
    y: i32,
}

#[component]
fn SlotHoverCard(
    data: StoredValue<GameData>,
    hover: ReadSignal<Option<HoverSlot>>,
    game: ReadSignal<Option<Game>>,
) -> impl IntoView {
    view! {
        {move || hover.get().map(|h| {
            let d = data.get_value();
            let g_opt = game.get();
            let mut card = d.characters.iter().find(|c| c.id_string() == h.id).cloned();
            let mut img = h.img.clone();
            let mut stars = d.characters.iter().position(|c| c.id_string() == h.id)
                .map(|pos| oa_core::state::base_stars_for_index(&d, pos)).unwrap_or(0);
            if let Some(g) = g_opt.as_ref() {
                match &h.source {
                    HoverSource::Slot { index, pid } => {
                        if let (Some(c), Some(r)) = (g.openings.get(*index), g.results.get(*index)) {
                            let mut rr = r.clone();
                            stars = oa_core::engine::card_stars(&d, g, c, *pid, &mut rr);
                            img = display_image(&d, g, c, Some(r));
                            card = Some(c.clone());
                        }
                    }
                    HoverSource::Invoked { owner, index } => {
                        if let Some(inv) = g.invoked.get(*owner).and_then(|v| v.get(*index)) {
                            let mut pseudo = oa_core::state::RoundResult {
                                invoked: true,
                                stars: inv.stars,
                                star_delta: inv.star_delta,
                                bonus_points: inv.bonus_points,
                                shield: inv.shield,
                                destroyed: inv.destroyed,
                                destroyed_owner: if inv.destroyed { Some(*owner) } else { None },
                                taunt: inv.taunt,
                                poisoned: inv.poisoned,
                                burn_turns: inv.burn_turns,
                                bunny_form: inv.flags.get("bunnyForm").copied().unwrap_or(0) != 0,
                                ..Default::default()
                            };
                            stars = oa_core::engine::card_stars(&d, g, &inv.card, *owner, &mut pseudo);
                            img = invoked_display_image(&d, &inv.card, pseudo.bunny_form);
                            card = Some(inv.card.clone());
                        }
                    }
                }
            }
            let name = card.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| h.name.clone());
            let ab = card.as_ref().and_then(|c| card_ability(&d, c));
            let oc: CardClick = std::rc::Rc::new(|_| {});
            view! {
                <div class="slot-hover-card" aria-hidden="true" style=format!("left: {}px; top: {}px;", h.x, h.y)>
                    {(!img.is_empty()).then(|| view! { <img src=img.clone() alt="" /> })}
                    <strong>{name}</strong>
                    <span class="slot-hover-stars">{stars_label(stars)}</span>
                    {(!h.tags.is_empty()).then(|| view! {
                        <span class="slot-hover-tags">
                            {h.tags.iter().map(|(icon, tip)| view! {
                                <span class="slot-hover-tag" aria-label=*tip>{*icon} " " {tip.split(':').next().unwrap_or(tip)}</span>
                            }).collect_view()}
                        </span>
                    })}
                    {ab.map(|(kind, label, desc)| view! {
                        <div class="slot-hover-ability">
                            <span class="slot-hover-ability__head">{ability_icon(kind)} " " {label}</span>
                            <span class="slot-hover-ability__text">{mana_desc(&d, &desc, &oc)}</span>
                        </div>
                    })}
                </div>
            }
        })}
    }
}

// Ficha rápida al pulsar un nombre de carta en una descripción.
#[component]
fn CardPreview(data: StoredValue<GameData>, preview: ReadSignal<Option<CardData>>, set_preview: WriteSignal<Option<CardData>>) -> impl IntoView {
    view! {
        {move || preview.get().map(|c| {
            let d = data.get_value();
            let pos = d.characters.iter().position(|x| x.id_string() == c.id_string()).unwrap_or(usize::MAX);
            let stars = if pos < d.characters.len() { oa_core::state::base_stars_for_index(&d, pos) } else { 0 };
            let ab = ability_for(&d, &c, None);
            let on_card: CardClick = {
                let set = set_preview;
                std::rc::Rc::new(move |nc: CardData| set.set(Some(nc)))
            };
            let ability_view = ab.map(|a| {
                let label = a.label.clone().unwrap_or_else(|| a.effect.clone());
                let desc = if a.desc.is_empty() { label.clone() } else { a.desc.clone() };
                let kind = ability_kind(&d, &a.effect);
                let oc = on_card.clone();
                view! {
                    <p class="detail-ability">
                        <strong>{ability_icon(kind)}{" "}{format!("{label} - ")}</strong>
                        {desc_view(&d, &desc, &oc)}
                        <span class="ability-meta">{kw_text(&a)}</span>
                    </p>
                }
            });
            view! {
                <div class="character-detail" on:click=move |_| set_preview.set(None)>
                    <div class="character-detail__panel" role="dialog" aria-modal="true" aria-labelledby="detail-name"
                        on:click=move |ev| ev.stop_propagation()>
                        <button class="btn btn--ghost btn--sm" type="button" on:click=move |_| set_preview.set(None)>"Cerrar"</button>
                        {(!c.image.is_empty()).then(|| view! { <img id="detail-image" src=c.image.clone() alt=c.name.clone() /> })}
                        <h3 id="detail-name">{c.name.clone()}</h3>
                        <p id="detail-anime">{c.anime.clone()}</p>
                        <p class="detail-meta">{format!("{} ★", stars)}</p>
                        {ability_view}
                    </div>
                </div>
            }
        })}
    }
}

// Espejo de displayImage del JS: Mai en traje de coneja al activar su habilidad y
// Goku Super Saiyan cuando ha muerto un compañero de su dueño. El resto, imagen base.
fn display_image(data: &GameData, game: &Game, opening: &CardData, result: Option<&oa_core::state::RoundResult>) -> String {
    let base = opening.image.clone();
    let Some(alt) = data.abilities.get(&opening.id_string()).and_then(|a| a.alt_image.clone()) else { return base };
    let Some(result) = result else { return base };
    if opening.id_string() == "127222" && result.bunny_form {
        return alt;
    }
    if opening.id_string() == "246" {
        let ssj_owner = result.winner;
        if game.results.iter().any(|e| e.destroyed && (ssj_owner.is_none() || e.destroyed_owner == ssj_owner)) {
            return alt;
        }
    }
    base
}

// Imagen de una carta invocada: Mai en traje de conejo si el flag está activo.
fn invoked_display_image(data: &GameData, opening: &CardData, bunny: bool) -> String {
    if bunny && opening.id_string() == "127222" {
        if let Some(alt) = data.abilities.get("127222").and_then(|a| a.alt_image.clone()) {
            return alt;
        }
    }
    opening.image.clone()
}

// Quién posee las cartas que toca el objetivo abierto (targetOwnerPid del JS).
fn target_owner_pid(t: &Targeting) -> usize {
    match t.effect.as_str() {
        "cavalry-charge" | "geass-transfer" => if t.phase.as_deref() == Some("enemy") { 1 - t.pid } else { t.pid },
        "protect-choice" | "swap-one-anime" | "revive-own-destroyed" | "alluka-trade-revive" | "equalize-ally-points"
        | "marco-heal" | "koro-teach" | "protect-buff" | "odokawa-discard" | "askeladd-double" | "kuroko-discount"
        | "shield-ally-choice" | "ging-bless" => t.pid,
        _ => 1 - t.pid,
    }
}

fn card_is_protected(st: &AbilityState, pid: usize, card: &CardData, result: &oa_core::state::RoundResult) -> bool {
    result.protected || st.protected_ids.get(pid).map(|ids| ids.contains(&card.id_string())).unwrap_or(false)
}

// Cabecera del modo objetivo: qué habilidad está pendiente y qué hará el
// próximo click (misma idea que el hint del historial del JS).
fn targeting_hint_text(g: &Game, t: &Targeting) -> String {
    if mandatory_targeting(&t.effect) {
        let owner = t.pid;
        let name = g.players.get(owner).map(|p| p.name.clone()).unwrap_or_else(|| format!("Jugador {}", owner + 1));
        return format!("«{}»: elige un aliado de {} para ponerle el escudo (obligatorio).", t.label, name);
    }
    if t.effect == "geass-transfer" {
        let gain = t.params.get("gain").copied().unwrap_or(1);
        let dmg = t.params.get("damage").copied().unwrap_or(1);
        return if t.phase.as_deref() == Some("enemy") {
            format!("🔴 Elige un ENEMIGO: perderá {dmg}★.")
        } else {
            format!("🟢 Elige un ALIADO: ganará +{gain}★.")
        };
    }
    let owner = target_owner_pid(t);
    let name = g.players.get(owner).map(|p| p.name.clone()).unwrap_or_else(|| format!("Jugador {}", owner + 1));
    format!("Usas «{}» · tu próximo click: elige una carta de {}.", t.label, name)
}

// Identidad del objetivo abierto: evita reabrir el menú mientras siga el mismo.
fn target_key(t: &Targeting) -> String {
    format!("{}|{}|{}|{}|{}|{}", t.pid, t.effect, t.label, t.phase.clone().unwrap_or_default(), t.remaining, t.picks.len())
}

// Objetivos que el jugador está obligado a completar antes de seguir.
fn mandatory_targeting(effect: &str) -> bool {
    effect == "shield-ally-choice"
}

// Banner compartido por local y online (historial y resultados): habilidad en
// curso, acción del próximo click y botón de cancelar.
fn target_banner<F>(g: &Game, t: &Targeting, cancel_label: &'static str, on_cancel: F) -> impl IntoView
where
    F: Fn() + Clone + 'static,
{
    let hint = targeting_hint_text(g, t);
    let desc = t.desc.trim().strip_prefix("Cuando quieras:").unwrap_or(t.desc.trim()).trim().to_string();
    let hint_class = if t.effect == "geass-transfer" {
        if t.phase.as_deref() == Some("enemy") { "history-target-hint is-take" } else { "history-target-hint is-give" }
    } else {
        "history-target-hint"
    };
    view! {
        <div class="history-target">
            <p class=hint_class>
                <span>{hint}</span>
                {(!cancel_label.is_empty()).then(|| view! { <button class="btn btn--ghost btn--sm" type="button" on:click=move |_| on_cancel()>{cancel_label}</button> })}
            </p>
            {(!desc.is_empty()).then(|| view! { <p class="history-target-desc">{desc}</p> })}
        </div>
    }
}

// Columna de colección del jugador `pid`. Si `targetable`, cada carta se puede
// pulsar para resolver el objetivo pendiente (ganada -> índice de ronda;
// invocada -> índice dentro de `g.invoked[pid]`, mismo orden que collection_entries).
fn collection_column<FW, FI>(data: &GameData, g: &Game, st: &AbilityState, pid: usize, targeting: Option<&Targeting>, on_won: FW, on_invoked: FI, on_card: CardClick) -> impl IntoView
where
    FW: Fn(usize) + Clone + 'static,
    FI: Fn(usize) + Clone + 'static,
{
    let live_entries = oa_core::engine::collection_entries(g, pid);
    let mut slot_entries: Vec<_> = live_entries.iter().filter(|e| e.index.is_some() && !is_moved_result(&e.result)).cloned().collect();
    slot_entries.sort_by_key(|e| e.index.unwrap_or(0));
    let mut moved_entries: Vec<_> = live_entries.iter().filter(|e| e.index.is_some() && is_moved_result(&e.result)).cloned().collect();
    moved_entries.sort_by_key(|e| e.index.unwrap_or(0));
    let invoked_entries: Vec<_> = live_entries.iter().filter(|e| e.index.is_none()).cloned().collect();
    let mut dead_entries: Vec<_> = oa_core::engine::destroyed_entries(g, pid);
    dead_entries.sort_by_key(|e| e.index.unwrap_or(0));
    let entries: Vec<_> = slot_entries.into_iter().chain(moved_entries).chain(invoked_entries).chain(dead_entries).collect();
    let mut total_stars = 0i64;
    let mut inv_pos = 0usize;
    let cards: Vec<_> = entries.iter().map(|e| {
        let mut r = e.result.clone();
        let stars = oa_core::engine::card_stars(data, g, &e.opening, pid, &mut r);
        total_stars += stars;
        let ab = ability_for(data, &e.opening, None);;
        let meta = if e.result.invoked {
            "Invocada · gratis".to_string()
        } else if e.result.destroyed {
            format!("Ronda {} · ✕ Eliminada", e.index.map(|i| i + 1).unwrap_or(0))
        } else {
            format!("Ronda {} · {} €", e.index.map(|i| i + 1).unwrap_or(0), e.result.price.unwrap_or(0))
        };
        let invoked_index = if e.index.is_none() { let j = inv_pos; inv_pos += 1; Some(j) } else { None };
        let allowed = targeting.map(|t| oa_core::engine::card_targetable_by_taunt(data, g, st, t, pid, e.index, invoked_index)).unwrap_or(false);
        let shown_image = if e.index.is_none() {
            invoked_display_image(data, &e.opening, e.result.bunny_form)
        } else {
            display_image(data, g, &e.opening, Some(&e.result))
        };
        let mut class = String::from("history-card");
        if e.result.destroyed { class.push_str(" is-destroyed"); }
        if e.result.shield { class.push_str(" is-shielded"); }
        if is_moved_result(&e.result) { class.push_str(" is-moved"); }
        if allowed { class.push_str(" is-targetable"); }
        let badges = status_badges(data, g, st, pid, &e.opening, &e.result);
        (class, e.opening.clone(), meta, stars, ab, e.index, invoked_index, badges, shown_image, allowed)
    }).collect();
    view! {
        <div class="history-column">
            <h3>{format!("{} · {}★", g.players[pid].name, total_stars)}</h3>
            <div class="history-items">
                {cards.into_iter().map(|(class, opening, meta, stars, ab, won_index, invoked_index, badges, shown_image, allowed)| {
                    let fw = on_won.clone();
                    let fi = on_invoked.clone();
                    let oc = on_card.clone();
                    let on_click = move |_| {
                        if !allowed { return; }
                        if let Some(i) = won_index { fw(i); } else if let Some(j) = invoked_index { fi(j); }
                    };
                    view! {
                        <article class=class on:click=on_click>
                            {(!shown_image.is_empty()).then(|| view! { <img class="history-card__image" src=shown_image.clone() alt="" /> })}
                            <div class="history-card__body">
                                <strong>{opening.name.clone()}</strong>
                                <span>{opening.anime.clone()}</span>
                                <span class="history-card__meta">{meta}</span>
                                <span class="history-card__stars">{stars_label(stars)}</span>
                                {ab.map(|a| {
                                    let label = a.label.clone().unwrap_or_else(|| a.effect.clone());
                                    let desc = if a.desc.is_empty() { label.clone() } else { a.desc.clone() };
                                    let kind = ability_kind(data, &a.effect);
                                    view! {
                                        <span class="history-card__ability">
                                            {ability_icon(kind)}{" "}{format!("{label} - ")}
                                            {mana_desc(data, &desc, &oc)}
                                            <span class="ability-meta">{kw_text(&a)}</span>
                                        </span>
                                    }
                                })}
                                {(!badges.is_empty()).then(|| view! { <span class="history-card__badges">{badges.into_iter().map(|(cls, text, tip)| view! { <span class=cls title=tip>{text}</span> }).collect_view()}</span> })}
                            </div>
                        </article>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

struct BenchCardView {
    image: String,
    name: String,
    id: String,
    title: String,
    stars: i64,
    destroyed: bool,
    is_invoked: bool,
    tags: Vec<(&'static str, &'static str)>,
    allowed: bool,
    won_index: Option<usize>,
    invoked_index: Option<usize>,
}

// Tarjetas fuera de los huecos del equipo: invocadas y movidas/robadas/cambiadas.
fn bench_rows(data: &GameData, g: &Game, st: &AbilityState, pid: usize, targeting: Option<&Targeting>) -> Vec<BenchCardView> {
    let mut rows = Vec::new();
    for (i, r) in g.results.iter().enumerate() {
        if !(r.winner == Some(pid) || (r.destroyed && r.destroyed_owner == Some(pid))) || oa_core::state::occupies_slot(r, pid) {
            continue;
        }
        let Some(o) = g.openings.get(i) else { continue; };
        let mut rr = r.clone();
        let stars = card_stars(data, g, o, pid, &mut rr);
        let tags = status_icons(data, g, st, pid, o, r);
        let allowed = targeting.map(|t| card_targetable_by_taunt(data, g, st, t, pid, Some(i), None)).unwrap_or(false);
        let ab = card_ability(data, o).map(|(_, label, desc)| format!("{label}: {desc}")).unwrap_or_default();
        let origin = if r.destroyed && r.slot_freed { "invocada \u{b7} eliminada" } else if r.stolen_makima { "robada" } else if r.invoked { "invocada" } else { "movida de equipo" };
        let title = if ab.is_empty() { format!("{} · {stars}★ · {}", o.name, origin) } else { format!("{} · {stars}★ · {} · {}", o.name, origin, ab) };
        rows.push(BenchCardView { image: display_image(data, g, o, Some(r)), name: o.name.clone(), id: o.id_string(), title, stars, destroyed: r.destroyed, is_invoked: r.invoked || r.slot_freed, tags, allowed, won_index: Some(i), invoked_index: None });
    }
    let invs = g.invoked.get(pid).map(|v| v.as_slice()).unwrap_or(&[]);
    for (j, inv) in invs.iter().enumerate() {
        let o = &inv.card;
        let mut pseudo = oa_core::state::RoundResult {
            invoked: true,
            stars: inv.stars,
            star_delta: inv.star_delta,
            bonus_points: inv.bonus_points,
            shield: inv.shield,
            destroyed: inv.destroyed,
            destroyed_owner: if inv.destroyed { Some(pid) } else { None },
            taunt: inv.taunt,
            poisoned: inv.poisoned,
            burn_turns: inv.burn_turns,
            bunny_form: inv.flags.get("bunnyForm").copied().unwrap_or(0) != 0,
            ..Default::default()
        };
        let stars = card_stars(data, g, o, pid, &mut pseudo);
        let tags = status_icons(data, g, st, pid, o, &pseudo);
        let allowed = targeting.map(|t| card_targetable_by_taunt(data, g, st, t, pid, None, Some(j))).unwrap_or(false);
        let ab = card_ability(data, o).map(|(_, label, desc)| format!("{label}: {desc}")).unwrap_or_default();
        let title = if ab.is_empty() { format!("{} · {stars}★ · invocada", o.name) } else { format!("{} · {stars}★ · invocada · {}", o.name, ab) };
        rows.push(BenchCardView { image: invoked_display_image(data, o, pseudo.bunny_form), name: o.name.clone(), id: o.id_string(), title, stars, destroyed: inv.destroyed, is_invoked: true, tags, allowed, won_index: None, invoked_index: Some(j) });
    }
    rows
}

fn bench_strip<FW, FI>(rows: Vec<BenchCardView>, on_won: FW, on_invoked: FI, set_hover: WriteSignal<Option<HoverSlot>>, owner: usize) -> impl IntoView
where
    FW: Fn(usize) + Clone + 'static,
    FI: Fn(usize) + Clone + 'static,
{
    view! {
        <div class="bench-block">
            <span class="micro-label">"Banquillo"</span>
            <div class="owned-strip owned-strip--bench">
                {rows.into_iter().map(|row| {
                    let BenchCardView { image, name, id, title, stars, destroyed, is_invoked, tags, allowed, won_index, invoked_index } = row;
                    let fw = on_won.clone();
                    let fi = on_invoked.clone();
                    let hover_img = image.clone();
                    let hover_name = name;
                    let hover_id = id;
                    let hover_source = if let Some(wi) = won_index {
                        HoverSource::Slot { index: wi, pid: owner }
                    } else {
                        HoverSource::Invoked { owner, index: invoked_index.unwrap_or(0) }
                    };
                    let hover_tags = tags.clone();
                    let on_click = move |_| {
                        if !allowed { return; }
                        if let Some(i) = won_index { fw(i); } else if let Some(j) = invoked_index { fi(j); }
                    };
                    let mut class = String::from("is-bench");
                    if destroyed { class.push_str(" is-destroyed"); }
                    if is_invoked { class.push_str(" is-invoked"); }
                    if allowed { class.push_str(" is-targetable"); }
                    view! {
                        <button aria-label=title class=class
                            on:mouseover=move |ev| { let (hx, hy) = slot_hover_pos(&ev); set_hover.set(Some(HoverSlot { img: hover_img.clone(), name: hover_name.clone(), id: hover_id.clone(), source: hover_source.clone(), tags: hover_tags.clone(), x: hx, y: hy })) }
                            on:mouseout=move |ev| { if !hover_still_inside(&ev) { set_hover.set(None); } }
                            on:click=on_click>
                            {(!image.is_empty()).then(|| view! { <img src=image.clone() alt="" /> })}
                            <span class="strip-stars">{format!("{stars}★")}</span>
                            {(!tags.is_empty()).then(|| view! { <span class="strip-shield">{tags.into_iter().map(|(icon, tip)| view! { <span class="status-icon" aria-label=tip>{icon}</span> }).collect_view()}</span> })}
                            {is_invoked.then(|| view! { <span class="strip-tag">"INV"</span> })}
                            <span>{if destroyed { "✖" } else { "" }}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

fn competitive_pool(data: &GameData) -> Vec<CardData> {
    data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect()
}

// Mesa final (opción B): al terminar de verdad la partida solo cambia la
// columna izquierda. Los paneles de jugador siguen siendo los mismos.
fn final_stage<A>(data: &GameData, g: &Game, actions: A) -> impl IntoView
where
    A: IntoView + 'static,
{
    let mut g0 = g.clone();
    let p0 = oa_core::engine::points_for_player(data, &mut g0, 0);
    let mut g1 = g.clone();
    let p1 = oa_core::engine::points_for_player(data, &mut g1, 1);
    let quint = quint_winner(g);
    let winner = quint.or_else(|| if p0 > p1 { Some(0) } else if p1 > p0 { Some(1) } else { None });
    let max_points = p0.max(p1).max(1);
    let total_rounds = g.openings.len().max(1);
    let round = (g.index + 1).min(total_rounds);
    let subtitle = if quint.is_some() {
        "Las cinco quintillizas están en el mismo lado: la subasta quedó decidida.".to_string()
    } else if winner.is_none() {
        format!("{p0} ★ para cada jugador. La puja se ha cerrado en tablas.")
    } else {
        format!("{p0} ★ frente a {p1} ★. La puja se ha cerrado y la mesa ya tiene dueño.")
    };
    let rows = [0usize, 1].into_iter().map(|pid| {
        let pts = if pid == 0 { p0 } else { p1 };
        let pct = (pts * 100 / max_points).clamp(0, 100);
        let cls = format!("final-score__row final-score__row--p{} {}", pid + 1, if winner == Some(pid) { "is-winner" } else { "" });
        view! {
            <div class=cls>
                <div class="final-score__meta">
                    <span class="final-score__name"><i></i>{g.players[pid].name.clone()}</span>
                    <strong>{format!("{pts} ★")}</strong>
                </div>
                <span class="final-score__bar"><i style=format!("width:{pct}%")></i></span>
            </div>
        }
    }).collect_view();
    let title = match winner {
        Some(pid) => view! { <h2 class="display stage-final__title">"GANA " <em>{g.players[pid].name.clone()}</em></h2> }.into_view(),
        None => view! { <h2 class="display stage-final__title">"EMPATE"</h2> }.into_view(),
    };
    view! {
        <div class="stage-final">
            <div class="stage-final__head">
                <span class="stage-final__seal" aria-hidden="true">"★"</span>
                <p class="eyebrow"><span></span>{format!("Subasta cerrada · ronda {round}/{total_rounds}")}</p>
            </div>
            {title}
            <p class="stage-final__sub">{subtitle}</p>
            <div class="final-score">{rows}</div>
            {actions}
        </div>
    }
}

#[component]
fn LocalGame(data: StoredValue<GameData>) -> impl IntoView {
    let seed = StoredValue::new(Cell::new(fresh_seed()));
    // Preparación local antes de empezar: nombres, quién abre y modo de puja.
    let (name0, set_name0) = create_signal("Jugador 1".to_string());
    let (name1, set_name1) = create_signal("Jugador 2".to_string());
    // 0 = Jugador 1, 1 = Jugador 2, 2 = aleatorio (como el setup del JS).
    let (starter, set_starter) = create_signal(2usize);
    let (mode, set_mode) = create_signal("spoken".to_string());
    let (vs_ai, set_vs_ai) = create_signal(false);
    let (ai_level, set_ai_level) = create_signal(oa_core::ai::AiDifficulty::Normal);
    let (game, set_game) = create_signal(Option::<Game>::None);
    let (astate, set_astate) = create_signal(AbilityState::new());
    let (targeting, set_targeting) = create_signal(Option::<Targeting>::None);
    let (bid0, set_bid0) = create_signal(1i64);
    let (bid1, set_bid1) = create_signal(1i64);
    let (bid_inf0, set_bid_inf0) = create_signal(false);
    let (bid_inf1, set_bid_inf1) = create_signal(false);
    let (bid_stage, set_bid_stage) = create_signal(0i64);
    let (log, set_log) = create_signal(Vec::<String>::new());
    let (fx, set_fx) = create_signal(Option::<FxAnim>::None);
    let (show_collection, set_show_collection) = create_signal(false);
    let (show_log, set_show_log) = create_signal(false);
    let (repro_export, set_repro_export) = create_signal(Option::<String>::None);
    let (repro_status, set_repro_status) = create_signal(String::new());
    let (preview_card, set_preview_card) = create_signal(Option::<CardData>::None);
    let (hover_slot, set_hover_slot) = create_signal(Option::<HoverSlot>::None);
    let (auto_target_local_key, set_auto_target_local_key) = create_signal(Option::<String>::None);
    create_effect(move |_| {
        let key = targeting.get().as_ref().map(target_key);
        match key {
            None => set_auto_target_local_key.set(None),
            Some(k) => {
                if auto_target_local_key.get_untracked().as_deref() != Some(k.as_str()) {
                    set_auto_target_local_key.set(Some(k));
                    set_show_collection.set(true);
                }
            }
        }
    });
    let (auto_pass, set_auto_pass) = create_signal(load_auto_pass());
    // Deshacer provisional de un paso en local (ver undo_local más abajo).
    let (undo_snap, set_undo_snap) = create_signal(Option::<(Game, AbilityState, u64)>::None);
    let (repro_header, set_repro_header) = create_signal(Option::<ReproHeader>::None);
    let (repro_actions, set_repro_actions) = create_signal(Vec::<ReproAction>::new());
    // Historial fiel: vuelca al registro las entradas que emite el motor (mismo
    // texto que el JS), igual que la vista online hace con el snapshot.
    let (prev_history_len, set_prev_history_len) = create_signal(0usize);
    create_effect(move |_| {
        let st = astate.get();
        let prev = prev_history_len.get_untracked();
        if st.history.len() > prev {
            let names: Vec<String> = game.get_untracked().map(|g| g.players.iter().map(|p| p.name.clone()).collect()).unwrap_or_default();
            let fresh = &st.history[prev..];
            let lines: Vec<String> = fresh.iter().map(|e| history_text(e, &names)).collect();
            set_log.update(|l| l.extend(lines));
            // Anima la última tirada nueva de dado/moneda con su valor ya calculado.
            if let Some((entry, anim)) = fresh.iter().rev().find_map(|e| roll_fx(e).map(|a| (e, a))) {
                let text = history_text(entry, &names);
                show_roll_fx(set_fx, anim, text);
            }
        }
        set_prev_history_len.set(st.history.len());
        None::<()>
    });

    // Deshacer provisional (solo partida local): foto de juego + AbilityState +
    // semilla del RNG antes de cada acción del jugador; el botón restaura la
    // última. Límites: un solo paso, sin online, y no repone la UI de pujas
    // (importes/etapa), el objetivo abierto ni las animaciones en curso.
    let save_undo = move || {
        if let Some(g) = game.get_untracked() {
            set_undo_snap.set(Some((g, astate.get_untracked(), seed.get_value().get())));
        }
    };
    let undo_local = move |_| {
        let Some((g, st, s)) = undo_snap.get_untracked() else { return };
        seed.set_value(Cell::new(s));
        set_game.set(Some(g));
        set_astate.set(st);
        set_targeting.set(None);
        set_undo_snap.set(None);
        set_repro_header.set(None);
        set_repro_actions.set(Vec::new());
        set_bid0.set(1); set_bid1.set(1);
        set_bid_inf0.set(false); set_bid_inf1.set(false);
        set_bid_stage.set(0);
        set_log.update(|l| l.push("Deshecho el último paso.".to_string()));
    };

    // Crea (o reinicia) la partida local con los ajustes de la preparación.
    let start_game = move || {
        let d = data.get_value();
        let initial_seed = fresh_seed();
        seed.set_value(Cell::new(initial_seed));
        let mut rng = rand_with(seed);
        let pick = starter.get_untracked();
        let starter_pick = if pick == 2 { None } else { Some(pick) };
        // Aleatorio: moneda al aire, como Math.random() del setup del JS.
        let starter_pid = oa_core::state::starter_for_choice(starter_pick, &mut rng);
        let m = mode.get_untracked();
        let ai_on = vs_ai.get_untracked();
        let n0 = name0.get_untracked();
        let n1 = if ai_on { "IA".to_string() } else { name1.get_untracked() };
        let pool = competitive_pool(&d);
        let options = competitive_options(&m, pool.len());
        if let Ok(mut g) = create_game(&[n0.as_str(), n1.as_str()], starter_pid, &pool, &mut rng, &options) {
            if ai_on && m != "blind" { oa_core::state::init_auction(&mut g); }
            let mut st0 = AbilityState::new();
            oa_core::engine::log_initial_kenpachi_coin(&g, &mut st0);
            let pool_ids: Vec<String> = pool.iter().map(|c| c.id_string()).collect();
            set_repro_header.set(Some(ReproHeader {
                seed: initial_seed,
                names: [n0.clone(), n1.clone()],
                starter_pick,
                options,
                pool_ids,
                auto_pass: auto_pass.get_untracked(),
                vs_ai: ai_on,
            }));
            set_repro_actions.set(Vec::new());
            set_game.set(Some(g));
            set_astate.set(st0);
            set_targeting.set(None);
            set_bid0.set(1); set_bid1.set(1);
            set_bid_inf0.set(false); set_bid_inf1.set(false);
            set_bid_stage.set(0);
            set_prev_history_len.set(0);
            set_log.set(vec![format!("Partida local: 5 huecos por jugador (los extra suman), 30 €, maná 5, puja {}.", if m == "blind" { "a ciegas" } else { "estándar" })]);
            set_show_collection.set(false);
            set_show_log.set(false);
            set_repro_export.set(None);
            set_preview_card.set(None);
            set_hover_slot.set(None);
            set_fx.set(None);
        }
    };

    let run_auto_pass = move |g: &mut Game, st: &mut AbilityState| {
        if !auto_pass.get_untracked() { return; }
        let d = data.get_value();
        let mut rng = rand_with(seed);
        let _ = oa_core::engine::auto_pass_phase(&d, g, st, &mut rng);
    };

    let resolve_round = move |_| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        let idx = g.index;
        // Sin saldo (o sin hueco) la puja vale 0: no se puede pujar 1 ni 23.
        let can0 = oa_core::state::can_player_win(&g, 0, idx);
        let can1 = oa_core::state::can_player_win(&g, 1, idx);
        let saldo0 = oa_core::state::saldo_before(&g, 0, idx);
        let saldo1 = oa_core::state::saldo_before(&g, 1, idx);
        // Con Infinito de Gojou la puja es ilimitada (como isUnlimited del JS).
        let un0 = st.active_infinite[0];
        let un1 = st.active_infinite[1];
        let raw0 = if un0 && bid_inf0.get() { 9999 } else { bid0.get() };
        let raw1 = if un1 && bid_inf1.get() { 9999 } else { bid1.get() };
        let v0 = if !un0 && oa_core::engine::rival_even_restricted(&data, &g, 0) { oa_core::engine::even_bid_for(&data, &g, 0, raw0, saldo0) } else { raw0 };
        let v1 = if !un1 && oa_core::engine::rival_even_restricted(&data, &g, 1) { oa_core::engine::even_bid_for(&data, &g, 1, raw1, saldo1) } else { raw1 };
        let c0 = if can0 { oa_core::state::clamp_bid(&g, 0, idx, v0 as f64, 1, un0) } else { 0 };
        let c1 = if can1 { oa_core::state::clamp_bid(&g, 1, idx, v1 as f64, 1, un1) } else { 0 };
        g.bids[idx] = [c0, c1];
        let rng_state = seed.get_value().get();
        set_repro_actions.update(|v| v.push(ReproAction::ResolveBlind { bids: [c0, c1], rng_state: Some(rng_state) }));
        let mut rng = rand_with(seed);
        oa_core::engine::resolve_blind_round(&data, &mut g, &mut st, &mut rng);
        if st.auto_targeting.is_none() { run_auto_pass(&mut g, &mut st); }
        let coin_targeting = st.auto_targeting.take();
        let show = |pid: usize, c: i64| if pid == 0 && un0 && bid_inf0.get_untracked() || pid == 1 && un1 && bid_inf1.get_untracked() { "∞".to_string() } else { format!("{c}€") };
        set_log.update(|l| l.push(format!("Puja {idx}: J1={} · J2={}", show(0, c0), show(1, c1))));
        save_undo();
        set_game.set(Some(g));
        set_astate.set(st);
        set_targeting.set(coin_targeting);
        set_bid0.set(1); set_bid1.set(1);
        set_bid_inf0.set(false); set_bid_inf1.set(false);
        set_bid_stage.set(0);
    };

    // Cierra la puja abierta (modo estándar): un jugador se lleva la carta a su
    // puja o queda sin vender, con los mismos pasos que la puja a ciegas.
    let close_auction = move |winner: Option<usize>| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        let idx = g.index;
        if oa_core::state::is_resolved(&g.results[idx]) { return; }
        let mut repro_bid = None;
        let ok = match winner {
            Some(pid) => {
                let (_, _, even_bid, _) = bid_limits(&g, &data, &st, pid, idx);
                let raw = if pid == 0 { bid0.get_untracked() } else { bid1.get_untracked() };
                let inf = st.active_infinite[pid] && if pid == 0 { bid_inf0.get_untracked() } else { bid_inf1.get_untracked() };
                let requested = if inf { 9999 } else if even_bid { oa_core::engine::even_bid_for(&data, &g, pid, raw, oa_core::state::saldo_before(&g, pid, idx)) } else { raw };
                let amount = if oa_core::state::can_player_win(&g, pid, idx) {
                    oa_core::state::clamp_bid(&g, pid, idx, requested as f64, 1, st.active_infinite[pid])
                } else { 0 };
                g.bids[idx][pid] = amount;
                repro_bid = Some(amount);
                oa_core::state::record_winner(&mut g, pid, idx, st.active_infinite[pid])
            }
            None => oa_core::state::mark_unsold(&mut g, idx),
        };
        if !ok {
            set_log.update(|l| l.push("No se pudo registrar esa puja. Revisa el saldo.".to_string()));
            return;
        }
        set_repro_actions.update(|v| v.push(ReproAction::CloseAuction { winner, bid: repro_bid }));
        oa_core::engine::trace_log(&mut st, format!("R{} CIERRA PUJA ganador:{:?} -> OK", idx + 1, winner));
        let mut rng = rand_with(seed);
        oa_core::engine::on_round_resolved(&data, &mut g, &mut st, idx, &mut rng);
        oa_core::engine::end_of_round_with_rng(&data, &mut g, &mut st, &mut rng);
        oa_core::engine::refresh_manual_pendings(&data, &g, &mut st);
        if st.auto_targeting.is_none() { run_auto_pass(&mut g, &mut st); }
        let coin_targeting = st.auto_targeting.take();
        save_undo();
        set_game.set(Some(g));
        set_astate.set(st);
        set_targeting.set(coin_targeting);
        set_bid0.set(1); set_bid1.set(1);
        set_bid_inf0.set(false); set_bid_inf1.set(false);
    };

    let use_pending = move |pid: usize, pending_index: usize| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        set_repro_actions.update(|v| v.push(ReproAction::UsePending { pid, pending_index }));
        let mut rng = rand_with(seed);
        match activate_manual_ability(&data, &mut g, &mut st, pid, pending_index, &mut rng) {
            Ok(ActivationOutcome::Direct) => {
                set_log.update(|l| l.push("Habilidad aplicada.".to_string()));
                show_fx(set_fx, "Habilidad aplicada".to_string());
                if let Some(t) = st.auto_targeting.take() {
                    set_targeting.set(Some(t));
                    set_show_collection.set(true);
                } else {
                    run_auto_pass(&mut g, &mut st);
                }
                save_undo();
            }
            Ok(ActivationOutcome::NeedsTargeting(t)) => {
                set_log.update(|l| l.push(format!("«{}»: elige objetivo en la franja.", t.label)));
                set_targeting.set(Some(t));
                // Como el JS: el menú de colección es la mesa de objetivos.
                set_show_collection.set(true);
                save_undo();
            }
            Err(e) => set_log.update(|l| l.push(format!("No se puede: {e}"))),
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    let click_won = move |idx: usize| {
        let data = data.get_value();
        let (Some(mut g), mut st, Some(mut t)) = (game.get(), astate.get(), targeting.get()) else { return };
        set_repro_actions.update(|v| v.push(ReproAction::ResolveTarget { index: idx }));
        let mut rng = rand_with(seed);
        match resolve_target(&data, &mut g, &mut st, &mut t, idx, &mut rng) {
            Ok(out) => {
                let mut next = match out {
                    ResolveOutcome::Done => None,
                    ResolveOutcome::KeepTargeting => Some(t),
                };
                if next.is_none() {
                    if let Some(t2) = st.auto_targeting.take() { next = Some(t2); }
                }
                if next.is_none() { run_auto_pass(&mut g, &mut st); }
                set_targeting.set(next);
                set_log.update(|l| l.push("Objetivo resuelto.".to_string()));
                save_undo();
            }
            Err(e) => {
                set_targeting.set(Some(t));
                set_log.update(|l| l.push(format!("Objetivo no válido: {e}")));
            }
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    let click_invoked = move |_pid: usize, inv_idx: usize| {
        let data = data.get_value();
        let (Some(mut g), mut st, Some(mut t)) = (game.get(), astate.get(), targeting.get()) else { return };
        set_repro_actions.update(|v| v.push(ReproAction::ResolveInvoked { invoked_index: inv_idx }));
        let mut rng = rand_with(seed);
        match oa_core::engine::resolve_invoked_target_mut(&data, &mut g, &mut st, &mut t, inv_idx, &mut rng) {
            Ok(out) => {
                let mut next = match out {
                    ResolveOutcome::Done => None,
                    ResolveOutcome::KeepTargeting => Some(t),
                };
                if next.is_none() {
                    if let Some(t2) = st.auto_targeting.take() { next = Some(t2); }
                }
                if next.is_none() { run_auto_pass(&mut g, &mut st); }
                set_targeting.set(next);
                set_log.update(|l| l.push("Invocada resuelta.".to_string()));
                save_undo();
            }
            Err(e) => set_log.update(|l| l.push(format!("Invocada no válida: {e}"))),
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    // Cancelar el objetivo (cancelTargeting del JS): devuelve el maná pagado y
    // cierra la selección. La habilidad ya se consumió al abrirse el objetivo.
    let cancel_local = move || {
        let Some(t) = targeting.get_untracked() else { return };
        if mandatory_targeting(&t.effect) { return; }
        set_repro_actions.update(|v| v.push(ReproAction::CancelTarget));
        if t.mana_cost > 0 {
            if let (Some(mut g), st) = (game.get_untracked(), astate.get_untracked()) {
                if !st.is_unlimited[t.pid] {
                    g.mana[t.pid] = (g.mana[t.pid] + t.mana_cost).min(g.max_mana[t.pid].max(1));
                    save_undo();
                    set_game.set(Some(g));
                }
            }
        }
        set_log.update(|l| l.push(format!("«{}» cancelada.", t.label)));
        set_targeting.set(None);
    };

    let discard_local = move |pid: usize| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        set_repro_actions.update(|v| v.push(ReproAction::DiscardNanami { pid }));
        let mut rng = rand_with(seed);
        match discard_nanami(&data, &mut g, &mut st, pid, &mut rng) {
            Some(paid) => { set_log.update(|l| l.push(format!("Nanami descartada: te devuelven {paid}€."))); show_fx(set_fx, "🪙 Nanami descartada".to_string()); run_auto_pass(&mut g, &mut st); save_undo(); }
            None => set_log.update(|l| l.push("Ese jugador no tiene a Nanami.".to_string())),
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    let pass_local = move |pid: usize| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        if targeting.get_untracked().as_ref().map(|t| mandatory_targeting(&t.effect)).unwrap_or(false) {
            set_log.update(|l| l.push("Primero elige a quién darle el escudo.".to_string()));
            return;
        }
        set_repro_actions.update(|v| v.push(ReproAction::PassTurn { pid }));
        let idx = g.index;
        let mut rng = rand_with(seed);
        if !oa_core::engine::pass_turn_phase(&data, &mut g, &mut st, pid, &mut rng) { return; }
        set_log.update(|l| l.push(format!("Turno pasado por {}.", g.players[pid].name)));
        run_auto_pass(&mut g, &mut st);
        save_undo();
        if g.index != idx || g.finished {
            set_log.update(|l| l.push(format!("Ambos pasaron turno: {}",
                if g.finished { "fin de la partida.".to_string() } else { format!("ronda {} lista.", g.index + 1) })));
            set_bid0.set(1); set_bid1.set(1); set_bid_stage.set(0);
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    let vs_ai_human_bid: std::rc::Rc<dyn Fn(i64)> = std::rc::Rc::new(move |raw: i64| {
        let data = data.get_value();
        let (Some(mut g), st) = (game.get(), astate.get()) else { return };
        if g.mode == "blind" || g.results.get(g.index).map(oa_core::state::is_resolved).unwrap_or(true) { return; }
        let mut rng = rand_with(seed);
        match oa_core::engine::auction_place_bid(&data, &mut g, &st, 0, raw) {
            Ok(amount) => {
                set_repro_actions.update(|v| v.push(ReproAction::AuctionBid { pid: 0, requested: raw }));
                set_log.update(|l| l.push(format!("Pujas {amount} €.")));
                save_undo();
                set_game.set(Some(g));
                set_astate.set(st);
                set_bid0.set(1);
                set_bid_inf0.set(false);
            }
            Err(e) => set_log.update(|l| l.push(format!("No se puede pujar: {e}"))),
        }
    });

    let vs_ai_human_pass: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(move || {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        let Ok((winner, amount)) = oa_core::state::auction_pass(&g, 0) else { return };
        let idx = g.index;
        g.bids[idx][winner] = amount;
        if !oa_core::state::record_winner(&mut g, winner, idx, st.active_infinite[winner]) { return; }
        set_repro_actions.update(|v| v.push(ReproAction::AuctionPass { pid: 0 }));
        let mut rng = rand_with(seed);
        oa_core::engine::on_round_resolved(&data, &mut g, &mut st, idx, &mut rng);
        oa_core::engine::end_of_round_with_rng(&data, &mut g, &mut st, &mut rng);
        oa_core::engine::refresh_manual_pendings(&data, &g, &mut st);
        if st.auto_targeting.is_none() && auto_pass.get_untracked() {
            oa_core::engine::auto_pass_phase(&data, &mut g, &mut st, &mut rng);
        }
        let human_target = if st.auto_targeting.as_ref().map(|t| t.pid == 0).unwrap_or(false) { st.auto_targeting.take() } else { None };
        save_undo();
        set_log.update(|l| l.push(format!("Te plantas: {} gana por {amount} €.", g.players[winner].name)));
        set_game.set(Some(g));
        set_astate.set(st);
        set_targeting.set(human_target);
        set_bid0.set(1);
        set_bid_stage.set(0);
    });

    let vs_ai_blind_resolve: std::rc::Rc<dyn Fn(i64)> = std::rc::Rc::new(move |raw: i64| {
        let data = data.get_value();
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        if g.mode != "blind" || g.results.get(g.index).map(oa_core::state::is_resolved).unwrap_or(true) { return; }
        let idx = g.index;
        let (min_bid, _max_bid, _even_bid, can_bid) = bid_limits(&g, &data, &st, 0, idx);
        let c0 = if can_bid {
            let un = st.active_infinite[0];
            if un && raw >= 9999 { 9999 } else {
                let even = !un && oa_core::engine::rival_even_restricted(&data, &g, 0);
                let v = if even { oa_core::engine::even_bid_for(&data, &g, 0, raw.max(1), oa_core::state::saldo_before(&g, 0, idx)) } else { raw.max(1) };
                oa_core::state::clamp_bid(&g, 0, idx, v as f64, min_bid, un)
            }
        } else { 0 };
        let mut rng = rand_with(seed);
        let c1 = oa_core::ai::blind_bid_level(&data, &g, &st, 1, &mut rng, ai_level.get_untracked());
        let rng_state = seed.get_value().get();
        g.bids[idx] = [c0, c1];
        set_repro_actions.update(|v| v.push(ReproAction::ResolveBlind { bids: [c0, c1], rng_state: Some(rng_state) }));
        oa_core::engine::resolve_blind_round(&data, &mut g, &mut st, &mut rng);
        if st.auto_targeting.is_none() && auto_pass.get_untracked() {
            oa_core::engine::auto_pass_phase(&data, &mut g, &mut st, &mut rng);
        }
        let human_target = if st.auto_targeting.as_ref().map(|t| t.pid == 0).unwrap_or(false) { st.auto_targeting.take() } else { None };
        save_undo();
        set_log.update(|l| l.push("Pujas secretas reveladas.".to_string()));
        set_game.set(Some(g));
        set_astate.set(st);
        set_targeting.set(human_target);
        set_bid0.set(1);
        set_bid_stage.set(0);
        set_bid_inf0.set(false);
    });

    let rollback_local = move |_| {
        let (Some(mut g), mut st) = (game.get(), astate.get()) else { return };
        set_repro_actions.update(|v| v.push(ReproAction::Rollback));
        let idx = g.index;
        let resolved_current = g.results.get(idx).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false) && !g.finished;
        let ok = if resolved_current { oa_core::engine::rollback_to(&mut g, &mut st, idx) } else { rollback_current(&mut g, &mut st) };
        match ok {
            true => { save_undo(); set_log.update(|l| l.push("Resultado borrado: la ronda vuelve a estar en juego.".to_string())); set_targeting.set(None); set_bid0.set(1); set_bid1.set(1); set_bid_stage.set(0); }
            false => set_log.update(|l| l.push("No hay foto de ronda para borrar todavía.".to_string())),
        }
        set_game.set(Some(g));
        set_astate.set(st);
    };

    let copy_repro_fn = std::rc::Rc::new(move || {
        let Some(h) = repro_header.get_untracked() else {
            set_repro_status.set("No hay repro disponible en esta partida. Inicia una nueva para poder registrarla.".into());
            set_repro_export.set(Some(String::new()));
            return;
        };
        let Some(g) = game.get_untracked() else { return; };
        let st = astate.get_untracked();
        let trace_start = st.trace.len().saturating_sub(200);
        let trace = st.trace[trace_start..].to_vec();
        let actions = repro_actions.get_untracked();
        let snapshot = ReproSnapshot { game: g, state: st, targeting: targeting.get_untracked() };
        let repro = Repro {
            version: 1,
            seed: h.seed,
            names: h.names,
            starter_pick: h.starter_pick,
            options: h.options,
            pool_ids: h.pool_ids,
            auto_pass: h.auto_pass,
            vs_ai: h.vs_ai,
            actions,
            trace,
            snapshot: Some(snapshot),
        };
        match serde_json::to_string(&repro) {
            Ok(text) => {
                set_repro_export.set(Some(text.clone()));
                copy_repro_text(&text, set_repro_status);
            }
            Err(e) => {
                set_repro_status.set(format!("No se pudo crear el repro: {e}"));
                set_repro_export.set(Some(String::new()));
            },
        }
    });

    create_effect(move |_| {
        if !vs_ai.get() { return; }
        let Some(mut g) = game.get() else { return; };
        if g.finished { return; }
        let mut st = astate.get();
        let data_now = data.get_value();
        let ai_lvl = ai_level.get_untracked();
        let seed_before = seed.get_value().get();
        let mut rng = rand_with(seed);
        let mut changed = false;
        for _ in 0..24 {
            let idx = g.index;
            if g.finished || idx >= g.results.len() { break; }
            let resolved = oa_core::state::is_resolved(&g.results[idx]);
            if !resolved {
                if g.mode == "blind" { break; }
                if g.auction.is_none() || g.auction.as_ref().map(|a| a.round != idx).unwrap_or(false) {
                    if oa_core::state::init_auction(&mut g) { changed = true; continue; } else { break; }
                }
                if g.auction.as_ref().map(|a| a.turn) == Some(1) {
                    if oa_core::ai::ai_play_bid_abilities_level(&data_now, &mut g, &mut st, 1, &mut rng, ai_lvl) {
                        changed = true;
                        continue;
                    }
                    match oa_core::ai::auction_choice_level(&data_now, &g, &st, 1, &mut rng, ai_lvl) {
                        oa_core::ai::AiAuctionAction::Bid(amount) => {
                            if oa_core::engine::auction_place_bid(&data_now, &mut g, &st, 1, amount).is_err() {
                                let _ = oa_core::ai::apply_auction_pass(&data_now, &mut g, &mut st, 1, &mut rng);
                            }
                            changed = true;
                        }
                        oa_core::ai::AiAuctionAction::Pass => {
                            let _ = oa_core::ai::apply_auction_pass(&data_now, &mut g, &mut st, 1, &mut rng);
                            changed = true;
                        }
                    }
                    continue;
                }
                break;
            }
            if let Some(t) = &st.auto_targeting {
                if t.pid == 1 {
                    if oa_core::ai::resolve_auto_targeting_level(&data_now, &mut g, &mut st, 1, &mut rng, ai_lvl) { changed = true; continue; }
                }
                break;
            }
            if st.turn_active == 1 && !st.turn_passed[1] {
                if oa_core::ai::ai_play_phase_level(&data_now, &mut g, &mut st, 1, &mut rng, ai_lvl) { changed = true; continue; }
            }
            break;
        }
        let seed_after = seed.get_value().get();
        if changed || seed_after != seed_before {
            set_repro_actions.update(|v| v.push(ReproAction::AiSnapshot {
                game: g.clone(),
                state: st.clone(),
                targeting: targeting.get_untracked(),
                seed: seed_after,
            }));
        }
        if changed {
            set_game.set(Some(g));
            set_astate.set(st);
        }
    });

    {
        let pass_key = pass_local.clone();
        let keydown = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            if ev.key() != " " && ev.code() != "Space" { return; }
            if let Some(target) = ev.target() {
                if let Some(el) = target.dyn_ref::<web_sys::Element>() {
                    let tag = el.tag_name().to_uppercase();
                    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT" | "BUTTON" | "A") { return; }
                    if el.get_attribute("contenteditable").is_some() { return; }
                }
            }
            if show_collection.get_untracked() || show_log.get_untracked() || repro_export.get_untracked().is_some() || preview_card.get_untracked().is_some() || targeting.get_untracked().is_some() { return; }
            let Some(g) = game.get_untracked() else { return; };
            let st = astate.get_untracked();
            if is_finished(&g, &st) { return; }
            if !g.results.get(g.index).map(oa_core::state::is_resolved).unwrap_or(false) { return; }
            if st.turn_passed.iter().all(|x| *x) { return; }
            let active = st.turn_active;
            if active > 1 || st.turn_passed[active] { return; }
            ev.prevent_default();
            pass_key(active);
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
        }
        keydown.forget();
    }

    view! {
        <div>
            {move || {
                let data = data.get_value();
                let Some(g) = game.get() else {
                    return view! {
                        <div class="setup-wrap">
                            <div class="setup-card">
                                <p class="eyebrow"><span></span>"Preparación local"</p>
                                <h2 class="display display--section">"¿Quién entra " <span class="display--accent">"en la sala?"</span></h2>
                                <p class="muted">"Formato competitivo: 5 huecos por jugador (los extra suman), 30 €, 5 de maná y clip drop."</p>
                                <div class="name-grid">
                                    <label class="name-card name-card--p1">
                                        <span class="name-card__tag"><i></i>"Jugador 1"</span>
                                        <input type="text" maxlength="18" autocomplete="off" placeholder="Jugador 1"
                                            prop:value=move || name0.get()
                                            on:input=move |ev| set_name0.set(event_target_value(&ev)) />
                                        <span class="name-card__line"></span>
                                    </label>
                                    <label class="name-card name-card--p2">
                                        <span class="name-card__tag"><i></i>"Jugador 2"</span>
                                        <input type="text" maxlength="18" autocomplete="off" placeholder="Jugador 2"
                                            prop:value=move || name1.get()
                                            on:input=move |ev| set_name1.set(event_target_value(&ev)) />
                                        <span class="name-card__line"></span>
                                    </label>
                                </div>
                                <fieldset class="starter-field">
                                    <legend>"¿Quién abre la primera puja?"</legend>
                                    <div class="starter-grid">
                                        {[(0usize, "starter-btn starter-btn--p1", "Jugador 1"), (1, "starter-btn starter-btn--p2", "Jugador 2"), (2, "starter-btn starter-btn--random", "Aleatorio")].into_iter().map(|(value, cls, label)| {
                                            view! {
                                                <button type="button" class=cls class:is-selected=move || starter.get() == value aria-pressed=move || if starter.get() == value { "true" } else { "false" } on:click=move |_| set_starter.set(value)>
                                                    <span class="starter-btn__dot"></span>
                                                    <span class="starter-btn__name">{label}</span>
                                                    <span class="starter-btn__check">"✓"</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </fieldset>
                                <div class="config-grid">
                                    <label class="config-field">
                                        <span class="micro-label">"Puja"</span>
                                        <select prop:value=move || mode.get() on:change=move |ev| set_mode.set(event_target_value(&ev))>
                                            <option value="spoken">"Estándar"</option>
                                            <option value="blind">"A ciegas"</option>
                                        </select>
                                    </label>
                                    <label class="config-field">
                                        <span class="micro-label">"Dificultad IA"</span>
                                        <select prop:value=move || ai_level.get().as_str().to_string() on:change=move |ev| set_ai_level.set(oa_core::ai::AiDifficulty::parse(&event_target_value(&ev)))>
                                            <option value="normal">"Normal"</option>
                                            <option value="easy">"Fácil"</option>
                                            <option value="hard">"Difícil"</option>
                                        </select>
                                    </label>
                                    <label class="config-field config-field--check">
                                        <span class="micro-label">"Auto-pasar turno"</span>
                                        <span class="config-check">
                                            <input type="checkbox"
                                                prop:checked=move || auto_pass.get()
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    set_auto_pass.set(checked);
                                                    save_auto_pass(checked);
                                                } />
                                            <span>"Pasar solo si no hay habilidades"</span>
                                        </span>
                                    </label>
                                    <label class="config-field config-field--check">
                                        <span class="micro-label">"Rival"</span>
                                        <span class="config-check">
                                            <input type="checkbox"
                                                prop:checked=move || vs_ai.get()
                                                on:change=move |ev| set_vs_ai.set(event_target_checked(&ev)) />
                                            <span>"Jugar contra la IA (tú eres Jugador 1)"</span>
                                        </span>
                                    </label>
                                </div>
                                <p><button class="btn btn--primary btn--xl" on:click=move |_| start_game()>"Empezar partida"</button></p>
                            </div>
                        </div>
                    }.into_view();
                };
                let st = astate.get();
                let target_now = targeting.get();
                let idx = g.index;
                let turn = oa_core::state::turn_for(&g, idx);
                let finished = is_finished(&g, &st);
                let final_done = finished && both_passed(&st);
                let cur = g.openings.get(idx).cloned();
                let next = g.openings.get(idx + 1).cloned();
                let show_next = next.is_some() && (st.peek_next.iter().any(|x| *x) || st.ulquiorra_peek.iter().any(|p| *p == Some(idx + 1)));
                let target_hint = targeting.get().map(|t| targeting_hint_text(&g, &t));
                let copy_finished = copy_repro_fn.clone();
                view! {
                    <div>
                        <div class=if final_done { "game-layout game-layout--finished" } else { "game-layout" }>
                            <section class="stage">
                                {final_done.then(|| {
                                    final_stage(&data, &g, view! {
                                        <div class="stage-final__actions">
                                            <button class="btn btn--primary" on:click=move |_| start_game()>"Volver a jugar"</button>
                                            <button class="btn btn--ghost" on:click=move |_| { if let Some(win) = web_sys::window() { let _ = win.location().reload(); } }>"Volver al inicio"</button>
                                            <button class="btn btn--quiet btn--sm" on:click=move |_| copy_finished()>"Guardar repro"</button>
                                        </div>
                                    })
                                })}
                                {(!final_done).then(|| view! {
                                    <div class="stage-top"><span class="stage-badge"><i></i>"PUJA EN CURSO"</span><span class="turn-badge">{format!("Abre la puja: {}", match turn { Some(t) => g.players[t].name.as_str(), _ => "—" })}</span></div>
                                {cur.map(|card| {
                                    let mut base = data.characters.iter().position(|c| c.id_string() == card.id_string()).map(|pos| oa_core::state::base_stars_for_index(&data, pos)).unwrap_or(0);
                                    if card.id_string() == "909" && g.results.get(idx).map(|r| r.kenpachi_coin_heads).unwrap_or(false) { base = 5; }
                                    let stars = stars_label(base);
                                    let ab = card_ability(&data, &card);
                                    let star_text = match &ab { Some((kind, label, _)) => view! { {stars} " · " {ability_icon(*kind)} " " {label.clone()} }.into_view(), None => view! { {stars} }.into_view() };
                                    let on_card: CardClick = std::rc::Rc::new(move |c: CardData| set_preview_card.set(Some(c)));
                                    let desc_view = ab.map(|(_kind, _label, desc)| {
                                        view! { <span class="opening-ability-text">{mana_desc(&data, &desc, &on_card)}</span> }
                                    });
                                    let extras = card_extras_view(&data, &g, &st, &card, idx, &on_card);
                                    view! { <div class="stage-cover">
                                        <div class="video-shell is-character">{(!card.image.is_empty()).then(|| view! { <img src=card.image.clone() alt="" class="character-image" /> })}</div>
                                        <div class="stage-info"><div class="title-reveal is-visible"><strong>{card.name.clone()}</strong><span class="title-reveal__subtitle">{card.anime.clone()}</span><span class="opening-stars">{star_text}</span><span class="opening-ability-desc">{desc_view}{extras}</span></div></div>
                                    </div> }
                                })}
                                    {show_next.then(|| { let n = next.clone().unwrap(); view! { <span class="opening-peek">"Siguiente: " {n.name.clone()}</span> } })}
                                })}
                            </section>
                        <footer class="game-footer"><div class="footer-center">{ { let resolved = oa_core::state::is_resolved(&g.results[idx]); if !final_done && resolved && !st.turn_passed.iter().all(|x| *x) { view! { <p class="turn-banner">{format!("Turno de {}: usa tus habilidades y pulsa Pasar turno", g.players[st.turn_active].name.clone())}</p> }.into_view() } else { view! { <span></span> }.into_view() } } }</div></footer>
                        <p class="game-utilities">
                            <button class="btn btn--ghost btn--sm" on:click=move |_| set_show_collection.set(true)>"Ver colección"</button>
                            {(!finished).then(|| {
                                view! {
                                    <button class="btn btn--quiet btn--sm" on:click=rollback_local>"Borrar resultado"</button>
                                    <button class="btn btn--quiet btn--sm" disabled=move || undo_snap.get().is_none() on:click=undo_local>"Deshacer"</button>
                                }
                            })}
                            {(!final_done).then(|| {
                                let copy_footer = copy_repro_fn.clone();
                                view! { <button class="btn btn--quiet btn--sm" on:click=move |_| copy_footer()>"Guardar repro"</button> }
                            })}
                            <button class="btn btn--quiet btn--sm" on:click=move |_| set_show_log.update(|v| *v = !*v)>"Registro"</button>
                            {(!final_done && !vs_ai.get() && !oa_core::state::is_resolved(&g.results[idx]) && g.mode != "blind").then(|| view! {
                                <button class="btn btn--quiet btn--sm" on:click=move |_| close_auction(None)>"Sin vender"</button>
                            })}
                        </p>
                        {move || fx.get().map(|a| {
                            if a.kind == "toast" {
                                view! { <div class="toast is-visible">{a.text}</div> }.into_view()
                            } else {
                                roll_fx_view(a).into_view()
                            }
                        })}
                        {target_hint.map(|h| view! { <p class="game-target-hint">{h}</p> })}
                        {[0usize, 1].iter().map(|&pid| {
                            let pendings = st.pending[pid].clone();
                            let rows: Vec<_> = g.results.iter().enumerate()
                                .filter(|(_, r)| oa_core::state::occupies_slot(r, pid))
                                .filter_map(|(i, r)| g.openings.get(i).map(|o| {
                                    let tags = status_icons(&data, &g, &st, pid, o, r);
                                    let allowed = target_now.as_ref().map(|t| card_targetable_by_taunt(&data, &g, &st, t, pid, Some(i), None)).unwrap_or(false);
                                    let mut rr = r.clone();
                                    let stars = oa_core::engine::card_stars(&data, &g, o, pid, &mut rr);
                                    (i, o.clone(), r.destroyed, tags, allowed, display_image(&data, &g, o, Some(r)), stars)
                                }))
                                .collect();
                            // Las movidas/invocadas no ocupan hueco ni van en la franja del equipo.
                            let won_rows = rows;
                            let bench = bench_rows(&data, &g, &st, pid, target_now.as_ref());
                            let won_count = won_rows.len() as i64;
                            let has_bench = !bench.is_empty();
                            let has_nanami = g.results.iter().zip(g.openings.iter()).any(|(r, o)| r.winner == Some(pid) && o.id_string() == "133704");
                                                        // Orden de la puja a ciegas: empieza quien abre la ronda
                            // (el mismo jugador que muestra el badge de turno).
                            let blind_first = oa_core::state::turn_for(&g, idx).unwrap_or(g.starter);
                            let first_stage: i64 = if blind_first == 0 { 0 } else { 1 };
                            let my_stage: i64 = if pid == 0 { first_stage } else { 1 - first_stage };
                            let bidding_now = if bid_stage.get() == 0 { blind_first } else if bid_stage.get() == 1 { 1 - blind_first } else { 2 };
                            view! {
                                <aside class=if pid == 0 { "player-panel player-panel--p1" } else { "player-panel player-panel--p2" }>
                                    <div class="panel-top"><span class="item-count">{format!("{} / {}", display_items(&g, pid, idx), oa_core::state::max_items_for(&g, pid))}</span></div>
                                    <h2 class="player-name">{g.players[pid].name.clone()}</h2>
                                    <div class="saldo-block"><span class="micro-label">"Saldo disponible"</span><strong class="saldo">{format!("{} €{}", display_saldo(&g, pid, idx), if st.active_infinite[pid] { " ∞" } else { "" })}</strong></div>
                                    <div class="mana-block"><span class="micro-label">"Maná"</span><strong class="mana" title=format!("{} / {}", g.mana[pid], g.max_mana[pid])>{mana_icons(g.mana[pid], g.max_mana[pid])}</strong></div>
                                    <span class="micro-label">"Habilidades"</span><div class="abilities-block">{if st.active_infinite[pid] { view! { <span class="ability-badge" title=badge_title(&data, "infinite-next")>"∞ Dinero infinito activo"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.active_double[pid] { view! { <span class="ability-badge" title=badge_title(&data, "double-points-next")>"Puntos ×2 activo"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.zona_pending[pid] { view! { <span class="ability-badge" title=badge_title(&data, "zona")>"÷2 Zona activa"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.bonus_next[pid] != 0 { view! { <span class="ability-badge" title=badge_title(&data, "bonus2-next")>{format!("{} listo (+{} ★)", if st.bonus_next_label[pid].is_empty() { "Geass".to_string() } else { st.bonus_next_label[pid].clone() }, st.bonus_next[pid])}</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.discount_next[pid] != 0 { view! { <span class="ability-badge" title=badge_title(&data, "half-fire-next")>{format!("Descuento −{} € listo", st.discount_next[pid])}</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.peek_next[pid] { view! { <span class="ability-badge" title=badge_title(&data, "peek-next")>"👀 Mira la siguiente"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.negate_armed[pid] { view! { <span class="ability-badge" title=badge_title(&data, "negate-rival-ability")>"Oscuridad lista"</span> }.into_view() } else { view! { <span></span> }.into_view() }}
                                        {pendings.into_iter().enumerate().map(|(pi, p)| {
                                            let mut rng = rand_with(seed);
                                            let _ = &mut rng;
                                            let dis_phase = !can_use_now(&g, &st, pid, &p.effect);
                                            let dis_src = oa_core::engine::pending_source_destroyed(&g, pid, &p.id);
                                            let dis_sil = st.silenced[pid];
                                            let base_mana = p.mana.unwrap_or(0);
                                            let eff = oa_core::engine::pending_mana_cost(&data, &g, &st, pid, &p);
                                            let reason = ability_block_reason(&g, &st, pid, eff, &p.effect, dis_src);
                                            let disc = if eff < base_mana { format!(" · Kuroko −{}◆", base_mana - eff) } else { String::new() };
                                            let ab_title = if reason.is_empty() { format!("{}{}", p.desc, disc) } else { format!("{} · {}{}", p.desc, reason, disc) };
                                            view! {
                                                <button class="ability-btn" title=ab_title disabled=move || { (eff > 0 && g.mana[pid] < eff) || dis_sil || dis_src || dis_phase || (vs_ai.get() && pid == 1) } on:click=move |_| use_pending(pid, pi)>
                                                    {ability_icon(ability_kind(&data, &p.effect))} " " {p.label.clone()} <span class="mana-cost">{format!("({}◆)", eff)}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                        {has_nanami.then(|| view! { <button class="ability-btn" title="Te devuelven lo que pagaste por él." disabled=!can_use_now(&g, &st, pid, "discard-nanami") || (vs_ai.get() && pid == 1) on:click=move |_| discard_local(pid)>"Descartar a Nanami"</button> })}
                                    </div>
                                    <div class="bid-block bid-block--blind"><span class="micro-label">"Puja"</span>{let resolved = oa_core::state::is_resolved(&g.results[idx]); if resolved {
                                        view! { <span class="micro-label">{if st.turn_passed[pid] { "Turno pasado ✓".to_string() } else if st.turn_active == pid { format!("Turno de {}", g.players[pid].name) } else { "Espera turno rival".to_string() }}</span> }.into_view()
                                    } else if g.mode != "blind" {
                                        if vs_ai.get() {
                                            if pid == 1 {
                                                let thinking = g.auction.as_ref().map(|a| a.round == idx && a.turn == 1).unwrap_or(false);
                                                view! { <span class="micro-label">{if thinking { "La IA está pensando..." } else { "La IA espera tu puja." }}</span> }.into_view()
                                            } else {
                                                let auction = g.auction.clone();
                                                let my_turn = auction.as_ref().map(|a| a.round == idx && a.turn == 0).unwrap_or(false);
                                                let has_bid = auction.as_ref().map(|a| a.leader.is_some()).unwrap_or(false);
                                                if !my_turn {
                                                    view! { <span class="micro-label">"La IA está pensando..."</span> }.into_view()
                                                } else {
                                                    let current = auction.as_ref().map(|a| a.amount).unwrap_or(0);
                                                    let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data, &st, 0, idx);
                                                    let min_next = next_bid_min(min_bid, current, has_bid, even_bid);
                                                    let can_raise = can_bid && min_next <= max_bid;
                                                    let inf_on = st.active_infinite[0] && bid_inf0.get();
                                                    let step = if even_bid { 2 } else { 1 };
                                                    let head_bid = vs_ai_human_bid.clone();
                                                    let click_bid = vs_ai_human_bid.clone();
                                                    let click_pass = vs_ai_human_pass.clone();
                                                    let note = if !can_bid { if display_items(&g, 0, idx) >= oa_core::state::max_items_for(&g, 0) { "Máximo de cartas alcanzado." } else { "Sin saldo para pujar." } } else if has_bid { "" } else { "Debes abrir la puja." };
                                                    view! {
                                                        <div class="bid-controls">
                                                            {st.active_infinite[0].then(|| view! { <button class=if bid_inf0.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_bid_inf0.update(|v| *v = !*v)>"∞ Infinito"</button> })}
                                                            {if inf_on { view! { <span class="bid-inf">"∞"</span> }.into_view() } else { view! {
                                                                <button class="step-btn" disabled=(!can_raise || bid0.get().max(min_next) <= min_next) on:click=move |_| set_bid0.set((bid0.get_untracked().max(min_next) - step).max(min_next))>"-"</button>
                                                                <input class="bid-input" type="number" min=min_next.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(bid0.get().max(min_next), min_next, max_bid, even_bid).to_string() on:input=move |ev| set_bid0.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_next), min_next, max_bid, even_bid)) />
                                                                <button class="step-btn" disabled=(!can_raise || bid0.get().max(min_next) >= max_bid) on:click=move |_| set_bid0.set((bid0.get_untracked().max(min_next) + step).min(max_bid))>"+"</button>
                                                            }.into_view() }}
                                                            <button class="btn btn--primary btn--sm" disabled=!can_raise && !inf_on on:click=move |_| { let amount = if st.active_infinite[0] && bid_inf0.get_untracked() { 9999 } else { clamp_bid_input(bid0.get_untracked().max(min_next), min_next, max_bid, even_bid) }; head_bid(amount); }>"Pujar"</button>
                                                            {has_bid.then(|| view! { <button class="btn btn--ghost btn--sm" on:click=move |_| click_pass()>"Me planto"</button> })}
                                                        </div>
                                                        <span class="micro-label">{if has_bid { format!("Puja actual: {current} € · mín. {min_next} €") } else { format!("Abre la puja · mín. {min_next} €") }}</span>
                                                        {(!note.is_empty()).then(|| view! { <span class="micro-label">{note}</span> })}
                                                    }.into_view()
                                                }
                                            }
                                        } else {
                                        // Puja abierta (estándar): cada jugador puja y se lleva la carta, como el JS.
                                        let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data, &st, pid, idx);
                                        let bid_read = if pid == 0 { bid0 } else { bid1 };
                                        let bid_write = if pid == 0 { set_bid0 } else { set_bid1 };
                                        let bid_inf = if pid == 0 { bid_inf0 } else { bid_inf1 };
                                        let set_bid_inf = if pid == 0 { set_bid_inf0 } else { set_bid_inf1 };
                                        let inf_on = st.active_infinite[pid] && bid_inf.get();
                                        let bid_note = if !can_bid {
                                            if display_items(&g, pid, idx) >= oa_core::state::max_items_for(&g, pid) { "Máximo de cartas alcanzado." } else { "Sin saldo para pujar." }
                                        } else if even_bid { "Itachi: pujas pares desde 2 €." } else { "" };
                                        view! { <div class="bid-controls">{st.active_infinite[pid].then(|| view! { <button class=if bid_inf.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_bid_inf.update(|v| *v = !*v)>"∞ Infinito"</button> })}{if inf_on { view! { <span class="bid-inf">"∞"</span> }.into_view() } else { view! { <button class="step-btn" disabled=(!can_bid || bid_read.get() <= min_bid) on:click=move |_| bid_write.set((bid_read.get_untracked() - if even_bid { 2 } else { 1 }).max(min_bid))>"−"</button><input class="bid-input" type="number" min=min_bid.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(bid_read.get(), min_bid, max_bid, even_bid).to_string() on:input=move |ev| bid_write.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_bid), min_bid, max_bid, even_bid)) /><button class="step-btn" disabled=(!can_bid || bid_read.get() >= max_bid) on:click=move |_| bid_write.set((bid_read.get_untracked() + if even_bid { 2 } else { 1 }).min(max_bid))>"+"</button> }.into_view() }}<button class="btn btn--win" disabled=!can_bid && !inf_on on:click=move |_| close_auction(Some(pid))>"Ganó esta puja"</button></div>{(!bid_note.is_empty()).then(|| view! { <span class="micro-label">{bid_note}</span> })} }.into_view()
                                        }
                                    } else if vs_ai.get() {
                                        if pid == 1 {
                                            view! { <span class="micro-label">"La IA tiene su puja secreta preparada."</span> }.into_view()
                                        } else {
                                            let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data, &st, 0, idx);
                                            let step = if even_bid { 2 } else { 1 };
                                            let inf_on = st.active_infinite[0] && bid_inf0.get();
                                            let resolve_blind = vs_ai_blind_resolve.clone();
                                            let note = if !can_bid { "Sin saldo o máximo de cartas: no puedes pujar." } else if even_bid { "Itachi: pujas pares desde 2 €." } else { "" };
                                            view! {
                                                <div class="bid-controls">
                                                    {st.active_infinite[0].then(|| view! { <button class=if bid_inf0.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_bid_inf0.update(|v| *v = !*v)>"∞ Infinito"</button> })}
                                                    {if inf_on { view! { <span class="bid-inf">"∞"</span> }.into_view() } else { view! {
                                                        <button class="step-btn" disabled=(!can_bid || bid0.get() <= min_bid) on:click=move |_| set_bid0.set((bid0.get_untracked() - step).max(min_bid))>"-"</button>
                                                        <input class="bid-input" type="number" min=min_bid.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(bid0.get(), min_bid, max_bid, even_bid).to_string() on:input=move |ev| set_bid0.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_bid), min_bid, max_bid, even_bid)) />
                                                        <button class="step-btn" disabled=(!can_bid || bid0.get() >= max_bid) on:click=move |_| set_bid0.set((bid0.get_untracked() + step).min(max_bid))>"+"</button>
                                                    }.into_view() }}
                                                    <button class="btn btn--primary btn--sm" disabled=!can_bid && !inf_on on:click=move |_| { let amount = if st.active_infinite[0] && bid_inf0.get_untracked() { 9999 } else { clamp_bid_input(bid0.get_untracked(), min_bid, max_bid, even_bid) }; resolve_blind(amount); }>"Confirmar puja"</button>
                                                </div>
                                                {(!note.is_empty()).then(|| view! { <span class="micro-label">{note}</span> })}
                                            }.into_view()
                                        }
                                    } else if bid_stage.get() < 2 && pid == bidding_now && !bid_limits(&g, &data, &st, pid, idx).3 {
                                        view! { <div class="bid-controls"><span class="micro-label">"Sin saldo o máximo de cartas: no puede pujar."</span><button class="btn btn--quiet btn--sm" on:click=move |_| { if bid_stage.get_untracked() == 0 { set_bid_stage.set(1); } else { resolve_round(()); } }>"Saltar puja"</button></div> }.into_view()
                                    } else if bid_stage.get() < 2 {
                                        let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data, &st, pid, idx);
                                        let bid_note = if !can_bid {
                                            if display_items(&g, pid, idx) >= oa_core::state::max_items_for(&g, pid) { "Máximo de cartas alcanzado." } else { "Sin saldo para pujar." }
                                        } else if even_bid { "Itachi: pujas pares desde 2 €." } else { "" };
                                        if pid == 0 && bid_stage.get() == first_stage {
                                            view! { <div class="bid-controls">{st.active_infinite[0].then(|| view! { <button class=if bid_inf0.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_bid_inf0.update(|v| *v = !*v)>"∞ Infinito"</button> })}{if st.active_infinite[0] && bid_inf0.get() { view! { <span class="bid-inf">"∞"</span> }.into_view() } else { view! { <button class="step-btn" disabled=!can_bid || bid0.get() <= min_bid on:click=move |_| set_bid0.set((bid0.get_untracked() - if even_bid { 2 } else { 1 }).max(min_bid))>"−"</button><input class="bid-input" type="number" min=min_bid.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(bid0.get(), min_bid, max_bid, even_bid).to_string() on:input=move |ev| set_bid0.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_bid), min_bid, max_bid, even_bid)) /><button class="step-btn" disabled=(!can_bid || bid0.get() >= max_bid) on:click=move |_| set_bid0.set((bid0.get_untracked() + if even_bid { 2 } else { 1 }).min(max_bid))>"+"</button> }.into_view() }}<button class="btn btn--win" disabled=!can_bid on:click=move |_| { set_bid0.set(clamp_bid_input(bid0.get_untracked(), min_bid, max_bid, even_bid)); if bid_stage.get_untracked() == 0 { set_bid_stage.set(1); } else { resolve_round(()); } }>"Confirmar puja"</button></div>{(!bid_note.is_empty()).then(|| view! { <span class="micro-label">{bid_note}</span> })} }.into_view()
                                        } else if pid == 1 && bid_stage.get() == my_stage {
                                            view! { <div class="bid-controls">{st.active_infinite[1].then(|| view! { <button class=if bid_inf1.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_bid_inf1.update(|v| *v = !*v)>"∞ Infinito"</button> })}{if st.active_infinite[1] && bid_inf1.get() { view! { <span class="bid-inf">"∞"</span> }.into_view() } else { view! { <button class="step-btn" disabled=!can_bid || bid1.get() <= min_bid on:click=move |_| set_bid1.set((bid1.get_untracked() - if even_bid { 2 } else { 1 }).max(min_bid))>"−"</button><input class="bid-input" type="number" min=min_bid.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(bid1.get(), min_bid, max_bid, even_bid).to_string() on:input=move |ev| set_bid1.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_bid), min_bid, max_bid, even_bid)) /><button class="step-btn" disabled=(!can_bid || bid1.get() >= max_bid) on:click=move |_| set_bid1.set((bid1.get_untracked() + if even_bid { 2 } else { 1 }).min(max_bid))>"+"</button> }.into_view() }}<button class="btn btn--win" disabled=!can_bid on:click=move |_| { set_bid1.set(clamp_bid_input(bid1.get_untracked(), min_bid, max_bid, even_bid)); if bid_stage.get_untracked() == 0 { set_bid_stage.set(1); } else { resolve_round(()); } }>"Confirmar puja"</button></div>{(!bid_note.is_empty()).then(|| view! { <span class="micro-label">{bid_note}</span> })} }.into_view()
                                        } else if bid_stage.get() > my_stage {
                                            view! { <span class="micro-label">"Puja secreta ✓"</span> }.into_view()
                                        } else {
                                            view! { <span class="micro-label">{format!("Espera la puja de {}", g.players[blind_first].name)}</span> }.into_view()
                                        }
                                    } else {
                                        view! { <span class="micro-label">"Puja confirmada ✓"</span> }.into_view()
                                    }}</div>
                                    <div class="owned-strip team-slots">
                                        {won_rows.into_iter().map(|(i, o, destroyed, tags, allowed, shown, stars)| {
                                            let ab = card_ability(&data, &o).map(|(_, label, desc)| format!("{label}: {desc}")).unwrap_or_default();
                                            let title = if ab.is_empty() { o.name.clone() } else { format!("{} · {}", o.name, ab) };
                                            let class = format!("{}{}", if destroyed { "is-destroyed" } else { "" }, if allowed { " is-targetable" } else { "" });
                                            let hover_name = o.name.clone();
                                            let hover_id = o.id_string();
                                            let hover_img = shown.clone();
                                            let hover_tags = tags.clone();
                                            let hover_source = HoverSource::Slot { index: i, pid };
                                            view! {
                                                <button aria-label=title class=class
                                                    on:mouseover=move |ev| { let (hx, hy) = slot_hover_pos(&ev); set_hover_slot.set(Some(HoverSlot { img: hover_img.clone(), name: hover_name.clone(), id: hover_id.clone(), source: hover_source.clone(), tags: hover_tags.clone(), x: hx, y: hy })) }
                                                    on:mouseout=move |ev| { if !hover_still_inside(&ev) { set_hover_slot.set(None); } }
                                                    on:click=move |_| { if allowed { click_won(i); } }>
                                                    {(!shown.is_empty()).then(|| view! { <img src=shown.clone() alt="" /> })}
                                                    <span class="strip-stars">{format!("{}★", stars)}</span>
                                                    {(!tags.is_empty()).then(|| view! { <span class="strip-states">{tags.into_iter().map(|(icon, tip)| view! { <span class="status-icon" aria-label=tip>{icon}</span> }).collect_view()}</span> })}
                                                    <span>{if destroyed { "✕" } else { "" }}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                        {(0..(oa_core::state::max_items_for(&g, pid) - won_count).max(0)).map(|_| view! { <span class="team-slot team-slot--empty" title="Hueco libre">"+"</span> }).collect_view()}
                                    </div>
                                    {has_bench.then(|| bench_strip(bench, click_won.clone(), move |j| click_invoked(pid, j), set_hover_slot, pid))}
                                    {let resolved = oa_core::state::is_resolved(&g.results[idx]);
                                     if resolved && !st.turn_passed.iter().all(|x| *x) {
                                        view! { <button class=if st.turn_active == pid { "btn btn--primary btn--sm pass-btn" } else { "btn btn--quiet btn--sm pass-btn" } disabled=st.turn_active != pid || st.turn_passed[pid] on:click=move |_| pass_local(pid)>"Pasar turno (Izuku)"</button> }.into_view()
                                     } else { view! { <span></span> }.into_view() }}
                                    <span class="panel-glow" aria-hidden="true"></span>
                                </aside>
                            }
                        }).collect_view()}
                        </div>
                    </div>
                }.into_view()
            }}
            {move || if show_collection.get() {
                let dc = data.get_value();
                let Some(gc) = game.get() else { return view! { <span></span> }.into_view(); };
                let pending_target = targeting.get();
                let stc = astate.get();
                let forced_target = pending_target.as_ref().map(|t| mandatory_targeting(&t.effect)).unwrap_or(false);
                let on_card_modal: CardClick = std::rc::Rc::new(move |c: CardData| set_preview_card.set(Some(c)));
                view! {
                    <div class="history-modal">
                        <div class="history-panel">
                            <div class="history-panel__head"><h2>"Colección e historial"</h2>{(!forced_target).then(|| view! { <button class="btn btn--quiet btn--sm" on:click=move |_| set_show_collection.set(false)>"Cerrar"</button> })}</div>
                            {pending_target.clone().map(|t| { let label = if mandatory_targeting(&t.effect) { "" } else { "Cancelar" }; target_banner(&gc, &t, label, cancel_local.clone()) })}
                            <div class="history-columns">
                                {collection_column(&dc, &gc, &stc, 0, pending_target.as_ref(), move |i| click_won(i), move |j| click_invoked(0, j), on_card_modal.clone())}
                                {collection_column(&dc, &gc, &stc, 1, pending_target.as_ref(), move |i| click_won(i), move |j| click_invoked(1, j), on_card_modal.clone())}
                            </div>
                        </div>
                    </div>
                }.into_view()
            } else { view! { <span></span> }.into_view() }}
            {move || repro_export.get().map(|text| {
                let ready = !text.is_empty();
                let for_copy = text.clone();
                let for_download = text.clone();
                view! {
                    <div class="history-modal" role="dialog" aria-modal="true" aria-label="Guardar repro">
                        <div class="history-panel">
                            <div class="history-panel__head">
                                <h2>"Guardar repro"</h2>
                                <button class="btn btn--quiet btn--sm" on:click=move |_| set_repro_export.set(None)>"Cerrar"</button>
                            </div>
                            <p role="status">{move || repro_status.get()}</p>
                            {ready.then(|| view! {
                                <div>
                                    <p>"Descarga el archivo JSON y adjúntalo al mensaje. También puedes copiarlo o seleccionar el texto."</p>
                                    <div class="game-utilities">
                                        <button class="btn btn--sm" on:click=move |_| {
                                            match download_repro(&for_download) {
                                                Ok(()) => set_repro_status.set("Descarga solicitada. Revisa tus archivos.".into()),
                                                Err(_) => set_repro_status.set("No se pudo descargar. Selecciona y copia el texto.".into()),
                                            }
                                        }>"Descargar repro.json"</button>
                                        <button class="btn btn--quiet btn--sm" on:click=move |_| copy_repro_text(&for_copy, set_repro_status)>"Copiar JSON"</button>
                                    </div>
                                    <textarea aria-label="JSON del repro" readonly=true rows="5"
                                        style="width:100%;box-sizing:border-box;font-size:16px;user-select:text;white-space:pre;"
                                        prop:value=text></textarea>
                                </div>
                            })}
                        </div>
                    </div>
                }
            })}
            {move || show_log.get().then(|| view! {
                <div class="history-modal" on:click=move |_| set_show_log.set(false)>
                    <div class="history-panel" on:click=move |ev| ev.stop_propagation()>
                        <div class="history-panel__head"><h2>"Registro de la partida"</h2><button class="btn btn--quiet btn--sm" on:click=move |_| set_show_log.set(false)>"Cerrar"</button></div>
                        <ol class="history-log">{log.get().into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ol>
                    </div>
                </div>
            })}
            <CardPreview data=data preview=preview_card set_preview=set_preview_card />
            <SlotHoverCard data=data hover=hover_slot game=game />
        </div>
    }
}

// Galería de personajes (solo ver): rejilla de todo el catálogo con buscador
// sin acentos, orden, filtros y detalle al pulsar una ficha. Espejo de
// renderGallery (app.js:6608) y del modal gallery-* del HTML, sin pools ni
// selección incluir/excluir.
#[component]
fn CharacterGallery(data: StoredValue<GameData>, set_show: WriteSignal<bool>) -> impl IntoView {
    let (search, set_search) = create_signal(String::new());
    let (sort, set_sort) = create_signal("top".to_string());
    let (gender, set_gender) = create_signal("all".to_string());
    let (only_abilities, set_only_abilities) = create_signal(false);
    let (anime_filter, set_anime_filter) = create_signal(Option::<String>::None);
    let (selected, set_selected) = create_signal(Option::<(usize, CardData)>::None);
    let rows = create_memo(move |_| {
        let query = search_key(&search.get());
        let gender = gender.get();
        let anime = anime_filter.get();
        let only = only_abilities.get();
        let sort_key = sort.get();
        data.with_value(|d| {
            let mut rows: Vec<usize> = d.characters.iter().enumerate()
                .filter(|(_, c)| match gender.as_str() {
                    "male" => c.gender == "Male",
                    "female" => c.gender == "Female",
                    "other" => c.gender != "Male" && c.gender != "Female",
                    _ => true,
                })
                .filter(|(_, c)| anime.as_ref().map(|a| a == &c.anime).unwrap_or(true))
                .filter(|(_, c)| !only || ability_for(d, c, None).is_some())
                .filter(|(_, c)| query.is_empty() || search_key(&format!("{} {}", c.name, c.anime)).contains(&query))
                .map(|(i, _)| i)
                .collect();
            match sort_key.as_str() {
                "favorites" => rows.sort_by(|a, b| d.characters[*b].favorites.cmp(&d.characters[*a].favorites).then(a.cmp(b))),
                "name" => rows.sort_by_key(|i| collate_key(&d.characters[*i].name)),
                "anime" => rows.sort_by(|a, b| collate_key(&d.characters[*a].anime).cmp(&collate_key(&d.characters[*b].anime))
                    .then(collate_key(&d.characters[*a].name).cmp(&collate_key(&d.characters[*b].name)))),
                _ => {}
            }
            rows
        })
    });
    let total = data.with_value(|d| d.characters.len());
    view! {
        <div class="gallery-modal"
            on:click=move |_| set_show.set(false)
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    if selected.get_untracked().is_some() { set_selected.set(None); } else { set_show.set(false); }
                }
            }>
            <div class="gallery-panel" role="dialog" aria-modal="true" aria-labelledby="gallery-title"
                on:click=move |ev| ev.stop_propagation()>
                <header class="gallery-head">
                    <div>
                        <p class="eyebrow"><span></span>" Catálogo actual"</p>
                        <h2 id="gallery-title">"Personajes"</h2>
                        <p class="muted">{format!("Así se ven los {total} personajes del catálogo.")}</p>
                    </div>
                    <button class="btn btn--ghost" type="button" on:click=move |_| set_show.set(false)>"Cerrar"</button>
                </header>
                <div class="gallery-tools">
                    <label for="gallery-search">"Buscar"
                        <input id="gallery-search" type="search" placeholder="Nombre o anime" autocomplete="off" autofocus=true
                            prop:value=move || search.get()
                            on:input=move |ev| set_search.set(event_target_value(&ev)) />
                    </label>
                    <label for="gallery-sort">"Ordenar"
                        <select id="gallery-sort" on:change=move |ev| set_sort.set(event_target_value(&ev))>
                            <option value="top">"Top"</option>
                            <option value="favorites">"Favoritos"</option>
                            <option value="name">"Nombre"</option>
                            <option value="anime">"Anime"</option>
                        </select>
                    </label>
                    <label for="gallery-gender">"Género"
                        <select id="gallery-gender" on:change=move |ev| set_gender.set(event_target_value(&ev))>
                            <option value="all">"Todos"</option>
                            <option value="male">"Tíos"</option>
                            <option value="female">"Tías"</option>
                            <option value="other">"Otros"</option>
                        </select>
                    </label>
                    <label class="gallery-only-abilities" for="gallery-only-abilities">
                        <input id="gallery-only-abilities" type="checkbox"
                            on:change=move |ev| set_only_abilities.set(event_target_checked(&ev)) />
                        " Solo con habilidad"
                    </label>
                    {move || anime_filter.get().map(|a| view! {
                        <span class="gallery-filter">{format!("Anime: {a}")}</span>
                        <button class="btn btn--quiet btn--sm" type="button"
                            on:click=move |_| set_anime_filter.set(None)>"Ver todos los animes"</button>
                    })}
                    <span id="gallery-count">{move || format!("{} visibles · {} en el catálogo", rows.get().len(), total)}</span>
                </div>
                <div class="gallery-grid">
                    {move || {
                        let d = data.get_value();
                        rows.get().into_iter().map(|idx| {
                            let c = d.characters[idx].clone();
                            let stars = oa_core::state::base_stars_for_index(&d, idx);
                            let ab = card_ability(&d, &c);
                            let name = c.name.clone();
                            let anime = c.anime.clone();
                            let image = c.image.clone();
                            let c_click = c.clone();
                            let c_key = c.clone();
                            let anime_click = anime.clone();
                            view! {
                                <article class="gallery-card" tabindex="0"
                                    on:click=move |_| set_selected.set(Some((idx, c_click.clone())))
                                    on:keydown=move |ev| {
                                        if ev.key() == "Enter" || ev.key() == " " {
                                            ev.prevent_default();
                                            set_selected.set(Some((idx, c_key.clone())));
                                        }
                                    }>
                                    <div class="gallery-card__cover">
                                        {(!image.is_empty()).then(|| view! { <img src=image.clone() alt=name.clone() loading="lazy" /> })}
                                        <div class="gallery-card__caption">
                                            <strong>{name.clone()}</strong>
                                            <button class="gallery-anime" type="button" title=format!("Ver todos los personajes de {anime}")
                                                on:click=move |ev| { ev.stop_propagation(); set_anime_filter.set(Some(anime_click.clone())); }
                                                on:keydown=move |ev| ev.stop_propagation()>{anime.clone()}</button>
                                        </div>
                                    </div>
                                    <div class="gallery-card__stats">
                                        <span class="gallery-card__stars" aria-label=format!("{stars} estrellas")>{ "★".repeat(stars.max(0) as usize) }</span>
                                        <span class="gallery-rank">{format!("#{}", idx + 1)}</span>
                                    </div>
                                    {ab.map(|(kind, label, desc)| view! { <span class="gallery-card__ability" title=desc>{ability_icon(kind)} " " {label}</span> })}
                                </article>
                            }
                        }).collect_view()
                    }}
                </div>
                {move || selected.get().map(|(idx, c)| {
                    let d = data.get_value();
                    let stars = oa_core::state::base_stars_for_index(&d, idx);
                    let ability_line = ability_for(&d, &c, None);
                    let on_card_gallery: CardClick = {
                        let d2 = d.clone();
                        std::rc::Rc::new(move |nc: CardData| {
                            if let Some(pos) = d2.characters.iter().position(|x| x.id_string() == nc.id_string()) {
                                set_selected.set(Some((pos, nc)));
                            }
                        })
                    };
                    let ability_view = ability_line.map(|a| {
                        let label = a.label.clone().unwrap_or_else(|| a.effect.clone());
                        let desc = if a.desc.is_empty() { label.clone() } else { a.desc.clone() };
                        let kind = ability_kind(&d, &a.effect);
                        view! { <p class="detail-ability"><strong>{ability_icon(kind)}{" "}{format!("{label} - ")}</strong>{desc_view(&d, &desc, &on_card_gallery)}<span class="ability-meta">{kw_text(&a)}</span></p> }
                    });
                    view! {
                        <div class="character-detail" on:click=move |_| set_selected.set(None)>
                            <div class="character-detail__panel" role="dialog" aria-modal="true" aria-labelledby="detail-name"
                                on:click=move |ev| ev.stop_propagation()>
                                <button class="btn btn--ghost btn--sm" type="button" on:click=move |_| set_selected.set(None)>"Cerrar"</button>
                                {(!c.image.is_empty()).then(|| view! { <img id="detail-image" src=c.image.clone() alt=c.name.clone() /> })}
                                <h3 id="detail-name">{c.name.clone()}</h3>
                                <p id="detail-anime">{c.anime.clone()}</p>
                                <p class="detail-meta">{format!("{} ★", stars)}</p>
                                {(c.favorites > 0).then(|| view! { <p class="detail-meta">{format!("Favoritos: {}", thousands(c.favorites))}</p> })}
                                {ability_view}
                            </div>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    let data = StoredValue::new(GameData::load());
    let (screen, set_screen) = create_signal("home".to_string());
    let (status, set_status) = create_signal("Sin conectar".to_string());
    let (room_code, set_room_code) = create_signal(Option::<String>::None);
    let (player, set_player) = create_signal(Option::<i64>::None);
    let (_log, set_log) = create_signal(Vec::<String>::new());
    let (join_code, set_join_code) = create_signal(String::new());
    let (socket, set_socket) = create_signal(Option::<WebSocket>::None);
    let (snap_game, set_snap_game) = create_signal(Option::<Game>::None);
    let (snap_state, set_snap_state) = create_signal(Option::<AbilityState>::None);
    let (snap_targetings, set_snap_targetings) = create_signal(Vec::<Option<Targeting>>::new());
    let (history, set_history) = create_signal(Vec::<String>::new());
    let (fx, set_fx) = create_signal(Option::<FxAnim>::None);
    let (show_collection, set_show_collection) = create_signal(false);
    let (show_log, set_show_log) = create_signal(false);
    let (preview_card, set_preview_card) = create_signal(Option::<CardData>::None);
    let (hover_slot, set_hover_slot) = create_signal(Option::<HoverSlot>::None);
    // Clave del objetivo que ya abrió el menú solo (no reabrir por snapshot).
    let (auto_target_key, set_auto_target_key) = create_signal(Option::<String>::None);
    let (show_gallery, set_show_gallery) = create_signal(false);
    let (prev_index, set_prev_index) = create_signal(-1i64);
    let (online_bid, set_online_bid) = create_signal(1i64);
    let (online_inf, set_online_inf) = create_signal(false);
    let (online_bid_sent, set_online_bid_sent) = create_signal(false);
    let (host_chat, set_host_chat) = create_signal(Vec::<ChatMessage>::new());
    let (snap_chat, set_snap_chat) = create_signal(Vec::<ChatMessage>::new());
    let (show_chat, set_show_chat) = create_signal(false);
    let (chat_draft, set_chat_draft) = create_signal(String::new());
    let (auto_pass, _set_auto_pass) = create_signal(load_auto_pass());
    let (online_auto_pass_sent, set_online_auto_pass_sent) = create_signal(Option::<String>::None);
    let (user_name, set_user_name) = create_signal(load_user_name());
    let (lobby_error, set_lobby_error) = create_signal(Option::<String>::None);
    let (joining_code, set_joining_code) = create_signal(Option::<String>::None);
    let (open_rooms_open, set_open_rooms_open) = create_signal(false);
    let (open_rooms, set_open_rooms) = create_signal(Vec::<OpenRoom>::new());
    let (rooms_loading, set_rooms_loading) = create_signal(false);
    let (rooms_error, set_rooms_error) = create_signal(Option::<String>::None);
    let (rooms_tick, set_rooms_tick) = create_signal(0u64);
    let (online_host_name, set_online_host_name) = create_signal(Option::<String>::None);
    let (online_guest_name, set_online_guest_name) = create_signal(Option::<String>::None);
    let (code_copied, set_code_copied) = create_signal(false);
    let (prev_history_len, set_prev_history_len) = create_signal(0usize);
    let (prev_pend_labels, set_prev_pend_labels) = create_signal(vec![Vec::<String>::new(), Vec::<String>::new()]);
    let (prev_destroyed, set_prev_destroyed) = create_signal(std::collections::HashSet::<usize>::new());
    let (prev_stars, set_prev_stars) = create_signal(std::collections::HashMap::<usize, i64>::new());
    let (host_game, set_host_game) = create_signal(Option::<Game>::None);
    let (host_astate, set_host_astate) = create_signal(Option::<AbilityState>::None);
    let (host_data_sig, set_host_data_sig) = create_signal(Option::<GameData>::None);
    let (host_bids, set_host_bids) = create_signal([None, None]);
    let (host_targetings, set_host_targetings) = create_signal([None, None]);
    let host_seed = StoredValue::new(Cell::new(88172645463325252u64));

    {
        let set_status = set_status;
        let set_room_code = set_room_code;
        let set_player = set_player;
        let set_log = set_log;
        let set_socket = set_socket;
        let set_snap_game = set_snap_game;
        let set_snap_state = set_snap_state;
        let set_snap_targetings = set_snap_targetings;
        let set_history = set_history;
        let set_fx = set_fx;
        let set_prev_index = set_prev_index;
        let set_screen_ws = set_screen;
        let set_lobby_error_ws = set_lobby_error;
        let set_joining_code_ws = set_joining_code;
        let set_online_host_name_ws = set_online_host_name;
        let set_online_guest_name_ws = set_online_guest_name;
        let set_code_copied_ws = set_code_copied;
        let set_host_game = set_host_game;
        let set_host_astate = set_host_astate;
        let set_host_data_sig = set_host_data_sig;
        let set_host_bids = set_host_bids;
        let set_host_targetings = set_host_targetings;
        let host_seed = host_seed;
        let host_chat = host_chat;
        let set_host_chat = set_host_chat;
        let set_snap_chat = set_snap_chat;
        match WebSocket::new(&ws_url()) {
            Ok(ws) => {
                set_socket.set(Some(ws.clone()));
                set_status.set("Conectando…".to_string());
                let onopen = Closure::wrap(Box::new(move || {
                    set_status.set("Conectado".to_string());
                }) as Box<dyn FnMut()>);
                ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
                onopen.forget();
                let onmessage = Closure::wrap(Box::new(move |event: MessageEvent| {
                    let raw = event.data().as_string().unwrap_or_default();
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) {
                        match value.get("type").and_then(|t| t.as_str()) {
                            Some("room") => {
                                if let Some(code) = value.get("code").and_then(|c| c.as_str()) {
                                    set_room_code.set(Some(code.to_string()));
                                }
                                if let Some(p) = value.get("player").and_then(|p| p.as_i64()) {
                                    set_player.set(Some(p));
                                    if p == 0 || p == 1 {
                                        set_screen_ws.set("room".to_string());
                                    }
                                }
                                if let Some(h) = value.get("host").and_then(|v| v.as_str()) {
                                    if !h.is_empty() { set_online_host_name_ws.set(Some(h.to_string())); }
                                }
                                if let Some(gname) = value.get("guest").and_then(|v| v.as_str()) {
                                    set_online_guest_name_ws.set(if gname.is_empty() { None } else { Some(gname.to_string()) });
                                }
                                set_lobby_error_ws.set(None);
                                set_joining_code_ws.set(None);
                                set_code_copied_ws.set(false);
                                set_snap_chat.set(Vec::new());
                                set_log.update(|lines| lines.push(format!("Sala creada/unida: {}", raw)));
                            }
                            Some("peer_joined") => {
                                if let Some(name) = value.get("name").and_then(|v| v.as_str()) {
                                    set_online_guest_name_ws.set(Some(name.to_string()));
                                    set_log.update(|lines| lines.push(format!("Jugador 2 unido: {}", name)));
                                }
                            }
                            Some("snapshot") => {
                                #[derive(serde::Deserialize)]
                                struct SnapState { game: Option<Game>, state: Option<AbilityState>, targetings: Vec<Option<Targeting>>, #[serde(default)] chat: Vec<ChatMessage> }
                                if let Some(state_val) = value.get("state") {
                                    if let Ok(snap) = serde_json::from_value::<SnapState>(state_val.clone()) {
                                        set_snap_chat.set(snap.chat.clone());
                                        if let Some(g) = &snap.game {
                                            let new_index = g.index as i64;
                                            let prev = prev_index.get_untracked();
                                            if new_index > prev {
                                                show_fx(set_fx, format!("Puja {} · nueva ronda", new_index + 1));
                                            }
                                            set_prev_index.set(new_index);
                                            if new_index != prev {
                                                set_online_inf.set(false);
                                                set_online_bid_sent.set(false);
                                                set_online_bid.set(1);
                                            }
                                            set_snap_game.set(Some(g.clone()));
                                        }
                                        if let Some(st) = &snap.state {
                                            set_snap_state.set(Some(st.clone()));
                                        }
                            if let Some(st2) = &snap.state {
                                let mut prev_labels = prev_pend_labels.get_untracked();
                                for pid2 in 0..2usize {
                                    let cur_labels: Vec<String> = st2.pending[pid2].iter().map(|p| p.label.clone()).collect();
                                    if cur_labels.len() < prev_labels[pid2].len() {
                                        for missing in &prev_labels[pid2][cur_labels.len()..] {
                                            let rnd2 = snap.game.as_ref().map(|g| g.index + 1).unwrap_or(1);
                                            set_history.update(|h| h.push(format!("Ronda {rnd2} · Jugador {} usa «{missing}»", pid2 + 1)));
                                        }
                                    }
                                    prev_labels[pid2] = cur_labels;
                                }
                                set_prev_pend_labels.set(prev_labels);
                            }
                            if let Some(g2) = &snap.game {
                                let data_snap = data.get_value();
                                let mut prev_stars_map = prev_stars.get_untracked();
                                let mut prev_destroyed_set = prev_destroyed.get_untracked();
                                for (idx2, r2) in g2.results.iter().enumerate() {
                                    if r2.winner.is_some() {
                                        if let Some(entry2) = g2.openings.get(idx2) {
                                            let mut rc = r2.clone();
                                            let now_stars = card_stars(&data_snap, g2, entry2, r2.winner.unwrap(), &mut rc);
                                            if let Some(&before) = prev_stars_map.get(&idx2) {
                                                if now_stars < before {
                                                    let rnd2 = idx2 + 1;
                                                    set_history.update(|h| h.push(format!("Ronda {rnd2} · «{}» pierde {}★", entry2.name, before - now_stars)));
                                                }
                                            }
                                            if r2.destroyed && !prev_destroyed_set.contains(&idx2) {
                                                let rnd2 = idx2 + 1;
                                                set_history.update(|h| h.push(format!("Ronda {rnd2} · «{}» eliminada", entry2.name)));
                                                prev_destroyed_set.insert(idx2);
                                            }
                                            prev_stars_map.insert(idx2, now_stars);
                                        }
                                    }
                                }
                                set_prev_stars.set(prev_stars_map);
                                set_prev_destroyed.set(prev_destroyed_set);
                            }
                            if let Some(st2) = &snap.state {
                                let prev_hl = prev_history_len.get_untracked();
                                if st2.history.len() > prev_hl {
                                    let players_h: Vec<String> = snap.game.as_ref().map(|g| g.players.iter().map(|p| p.name.clone()).collect()).unwrap_or_else(|| vec!["Jugador 1".to_string(), "Jugador 2".to_string()]);
                                    let fresh_h = &st2.history[prev_hl..];
                                    let new_lines: Vec<String> = fresh_h.iter().map(|e| history_text(e, &players_h)).collect();
                                    set_history.update(|h| h.extend(new_lines));
                                    if let Some((entry_h, anim_h)) = fresh_h.iter().rev().find_map(|e| roll_fx(e).map(|a| (e, a))) {
                                        let text_h = history_text(entry_h, &players_h);
                                        show_roll_fx(set_fx, anim_h, text_h);
                                    }
                                }
                                set_prev_history_len.set(st2.history.len());
                            }
set_snap_targetings.set(snap.targetings.clone());
                                        if auto_pass.get_untracked() {
                                            if let (Some(pl), Some(st_chk), Some(g_chk)) = (player.get_untracked(), snap.state.as_ref(), snap.game.as_ref()) {
                                                let my = pl as usize;
                                                let resolved = g_chk.results.get(g_chk.index).map(oa_core::state::is_resolved).unwrap_or(false);
                                                let my_tgt = snap.targetings.get(my).and_then(|o| o.as_ref());
                                                let in_phase = resolved && (st_chk.turn_active == my) && !st_chk.turn_passed[my] && my_tgt.is_none();
                                                if in_phase {
                                                    let d = data.get_value();
                                                    if !oa_core::engine::has_usable_manual(&d, g_chk, st_chk, my) {
                                                        let key = format!("{}:{}:{}:{}:{}:{}:{}", room_code.get_untracked().unwrap_or_default(), g_chk.index, st_chk.turn_round, st_chk.turn_active, st_chk.turn_passed[0], st_chk.turn_passed[1], g_chk.finished);
                                                        if online_auto_pass_sent.get_untracked().as_deref() != Some(key.as_str()) {
                                                            set_online_auto_pass_sent.set(Some(key));
                                                            if let Some(ws) = socket.get_untracked() {
                                                                let code = room_code.get_untracked().unwrap_or_default();
                                                                let action = ClientAction { kind: "pass_turn".to_string(), room: Some(code), payload: None };
                                                                if let Ok(text) = serde_json::to_string(&action) {
                                                                    let _ = ws.send_with_str(&text);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        set_log.update(|lines| lines.push("Snapshot recibido.".to_string()));
                                    } else {
                                        set_log.update(|lines| lines.push("Snapshot no válido.".to_string()));
                                    }
                                }
                            }
                            Some("host_action") => {
                                if player.get_untracked() == Some(0) {
                                    let Some(from) = value.get("from").and_then(|v| v.as_i64()).filter(|v| *v == 0 || *v == 1).map(|v| v as usize) else {
                                        set_log.update(|lines| lines.push("Acción online ignorada.".to_string()));
                                        return;
                                    };
                                    let action = value.get("action").cloned().unwrap_or(serde_json::Value::Null);
                                    let kind = action.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                    let payload = action.get("payload").cloned().unwrap_or(serde_json::Value::Null);
                                    let code_h = room_code.get_untracked().unwrap_or_default();
                                    let ws_h = socket.get_untracked();
                                    let broadcast_h = |g: &Game, st: &AbilityState, tg: &[Option<Targeting>; 2]| {
                                        if let Some(ws) = &ws_h {
                                            let public_game = oa_core::state::masked_for_broadcast(g);
                                            let snap = serde_json::json!({"type": "snapshot", "code": code_h, "state": {"game": public_game, "state": st, "targetings": tg, "chat": host_chat.get_untracked()}});
                                            let _ = ws.send_with_str(&serde_json::json!({"type": "host_snapshot", "snapshot": snap}).to_string());
                                        }
                                    };
                                    let host_err = |to: usize, message: &str| {
                                        if let Some(ws) = &ws_h {
                                            let _ = ws.send_with_str(&serde_json::json!({"type": "host_error", "to": to, "message": message}).to_string());
                                        }
                                    };
                                    match kind.as_str() {
                                        "start" => {
                                            if from != 0 {
                                                host_err(from, "Solo el Jugador 1 puede iniciar la partida.");
                                            } else {
                                            let room_data = data.get_value();
                                            let seed_u = payload.get("seed").and_then(|v| v.as_u64()).unwrap_or_else(fresh_seed);
                                            host_seed.set_value(Cell::new(seed_u ^ 0xA5A512345678u64));
                                            let mut rng_h = rand_with(host_seed);
                                            let host_pool = competitive_pool(&room_data);
                                            let host_p = online_host_name.get_untracked().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Jugador 1".to_string());
                                            let guest_p = online_guest_name.get_untracked().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Jugador 2".to_string());
                                            let starter_h = oa_core::state::starter_for_choice(None, &mut rng_h);
                                            match create_game(&[host_p.as_str(), guest_p.as_str()], starter_h, &host_pool, &mut rng_h, &competitive_options("spoken", host_pool.len())) {
                                                Ok(mut g) => {
                                                    oa_core::state::init_auction(&mut g);
                                                    let mut st0 = AbilityState::new();
                                                    oa_core::engine::log_initial_kenpachi_coin(&g, &mut st0);
                                                    let tg0: [Option<Targeting>; 2] = [None, None];
                                                    set_host_chat.set(Vec::new());
                                                    set_host_data_sig.set(Some(room_data));
                                                    set_host_game.set(Some(g.clone()));
                                                    set_host_astate.set(Some(st0.clone()));
                                                    set_host_bids.set([None, None]);
                                                    set_host_targetings.set(tg0.clone());
                                                    broadcast_h(&g, &st0, &tg0);
                                                }
                                                Err(e) => host_err(0, &e),
                                            }
                                            }
                                        }
                                        "close_auction" => {
                                            host_err(from, "La puja se resuelve por turnos.");
                                        }
                                        "auction_bid" => {
                                            if let (Some(mut g), Some(st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                let requested = payload.get("amount").and_then(|v| v.as_i64()).unwrap_or(1);
                                                match oa_core::engine::auction_place_bid(&hd, &mut g, &st, from, requested) {
                                                    Ok(_) => {
                                                        set_host_game.set(Some(g.clone()));
                                                        let tg = host_targetings.get_untracked();
                                                        broadcast_h(&g, &st, &tg);
                                                    }
                                                    Err(e) => host_err(from, &e),
                                                }
                                            } else {
                                                host_err(from, "La partida aun no ha empezado.");
                                            }
                                        }
                                        "auction_pass" => {
                                            if let (Some(mut g), Some(mut st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                match oa_core::state::auction_pass(&g, from) {
                                                    Ok((winner, amount)) => {
                                                        let idx = g.index;
                                                        if idx < g.bids.len() { g.bids[idx][winner] = amount; }
                                                        if !oa_core::state::record_winner(&mut g, winner, idx, st.active_infinite[winner]) {
                                                            host_err(from, "No se pudo registrar esa puja. Revisa el saldo.");
                                                        } else {
                                                            let mut rng_h = rand_with(host_seed);
                                                            oa_core::engine::on_round_resolved(&hd, &mut g, &mut st, idx, &mut rng_h);
                                                            oa_core::engine::end_of_round_with_rng(&hd, &mut g, &mut st, &mut rng_h);
                                                            oa_core::engine::refresh_manual_pendings(&hd, &g, &mut st);
                                                            if st.auto_targeting.is_none() {
                                                                let mut rng_ap = rand_with(host_seed);
                                                                oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                            }
                                                            let mut tg = host_targetings.get_untracked();
                                                            tg[0] = None;
                                                            tg[1] = None;
                                                            if let Some(t) = st.auto_targeting.take() {
                                                                let owner = t.pid;
                                                                tg[owner] = Some(t);
                                                            }
                                                            set_host_targetings.set(tg);
                                                            set_host_bids.set([None, None]);
                                                            oa_core::state::init_auction(&mut g);
                                                            set_host_game.set(Some(g.clone()));
                                                            set_host_astate.set(Some(st.clone()));
                                                            let tg2 = host_targetings.get_untracked();
                                                            broadcast_h(&g, &st, &tg2);
                                                        }
                                                    }
                                                    Err(e) => host_err(from, &e),
                                                }
                                            } else {
                                                host_err(from, "La partida aun no ha empezado.");
                                            }
                                        }
                                        "chat" => {
                                            if let (Some(g), Some(st)) = (host_game.get_untracked(), host_astate.get_untracked()) {
                                                let text = payload.get("text").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                                                if text.is_empty() {
                                                    host_err(from, "Escribe un mensaje.");
                                                } else if text.chars().count() > 300 {
                                                    host_err(from, "El mensaje es demasiado largo.");
                                                } else {
                                                    set_host_chat.update(|c| c.push(ChatMessage { from, text }));
                                                    let tg = host_targetings.get_untracked();
                                                    broadcast_h(&g, &st, &tg);
                                                }
                                            } else {
                                                host_err(from, "La partida aun no ha empezado.");
                                            }
                                        }
                                        "bid" => {
                                            if let (Some(mut g), Some(mut st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                let idx = g.index;
                                                let resolved = g.results.get(idx).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false);
                                                let mut bids = host_bids.get_untracked();
                                                if resolved || g.finished || bids[from].is_some() {
                                                    host_err(from, "No es el momento de pujar.");
                                                } else {
                                                    let unlimited = st.active_infinite[from];
                                                    let amount0 = payload.get("amount").and_then(|v| v.as_i64()).unwrap_or(1);
                                                    let saldo = oa_core::state::saldo_before(&g, from, idx);
                                                    let amount = if !unlimited && oa_core::engine::rival_even_restricted(&hd, &g, from) { oa_core::engine::even_bid_for(&hd, &g, from, amount0, saldo) } else { amount0 };
                                                    // Sin saldo (o sin hueco) la puja vale 0: no se puja 1 con 0 €.
                                                    let clamped = if oa_core::state::can_player_win(&g, from, idx) { oa_core::state::clamp_bid(&g, from, idx, amount as f64, 1, unlimited) } else { 0 };
                                                    if idx < g.bids.len() { g.bids[idx][from] = clamped; }
                                                    bids[from] = Some(clamped);
                                                    let other_can = oa_core::state::can_player_win(&g, 1 - from, idx);
                                                    if (bids[0].is_some() && bids[1].is_some()) || !other_can {
                                                        let mut rng_h = rand_with(host_seed);
                                                        oa_core::engine::resolve_blind_round(&hd, &mut g, &mut st, &mut rng_h);
                                                        let mut rng_ap = rand_with(host_seed);
                                                        oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                        let mut tg = host_targetings.get_untracked();
                                                        if let Some(t) = st.auto_targeting.take() {
                                                            let owner = t.pid;
                                                            tg[owner] = Some(t);
                                                        }
                                                        set_host_targetings.set(tg);
                                                        bids = [None, None];
                                                    }
                                                    set_host_bids.set(bids);
                                                    let tg = host_targetings.get_untracked();
                                                    set_host_game.set(Some(g.clone()));
                                                    set_host_astate.set(Some(st.clone()));
                                                    broadcast_h(&g, &st, &tg);
                                                }
                                            } else {
                                                host_err(from, "La partida aún no ha empezado.");
                                            }
                                        }
                                        "ability" => {
                                            if let (Some(mut g), Some(mut st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                let pending_index = payload.get("pending_index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                                                let mut rng_h = rand_with(host_seed);
                                                match activate_manual_ability(&hd, &mut g, &mut st, from, pending_index, &mut rng_h) {
                                                    Ok(ActivationOutcome::NeedsTargeting(t)) => {
                                                        let mut tg = host_targetings.get_untracked();
                                                        tg[from] = Some(t);
                                                        set_host_targetings.set(tg);
                                                        oa_core::state::init_auction(&mut g);
                                                        set_host_game.set(Some(g.clone()));
                                                        set_host_astate.set(Some(st.clone()));
                                                        let tg2 = host_targetings.get_untracked();
                                                        broadcast_h(&g, &st, &tg2);
                                                    }
                                                    Ok(ActivationOutcome::Direct) => {
                                                        let mut tg = host_targetings.get_untracked();
                                                        if let Some(t2) = st.auto_targeting.take() {
                                                            let owner = t2.pid;
                                                            tg[owner] = Some(t2);
                                                        } else {
                                                            let mut rng_ap = rand_with(host_seed);
                                                            oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                        }
                                                        oa_core::state::init_auction(&mut g);
                                                        set_host_targetings.set(tg);
                                                        set_host_game.set(Some(g.clone()));
                                                        set_host_astate.set(Some(st.clone()));
                                                        let tg2 = host_targetings.get_untracked();
                                                        broadcast_h(&g, &st, &tg2);
                                                    }
                                                    Err(e) => host_err(from, &e),
                                                }
                                            }
                                        }
                                        "resolve" => {
                                            if let (Some(mut g), Some(mut st), Some(hd), Some(t)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked(), host_targetings.get_untracked()[from].clone()) {
                                                let mut t = t;
                                                let mut rng_h = rand_with(host_seed);
                                                let outcome = if let Some(ii) = payload.get("invoked_index").and_then(|v| v.as_u64()) {
                                                    oa_core::engine::resolve_invoked_target_mut(&hd, &mut g, &mut st, &mut t, ii as usize, &mut rng_h)
                                                } else if let Some(wi) = payload.get("index").and_then(|v| v.as_u64()) {
                                                    resolve_target(&hd, &mut g, &mut st, &mut t, wi as usize, &mut rng_h)
                                                } else {
                                                    Err("resolve sin índice".to_string())
                                                };
                                                match outcome {
                                                    Ok(ResolveOutcome::Done) => {
                                                        let mut tg = host_targetings.get_untracked();
                                                        tg[from] = None;
                                                        if let Some(t2) = st.auto_targeting.take() {
                                                            let owner = t2.pid;
                                                            tg[owner] = Some(t2);
                                                        }
                                                        let mut rng_ap = rand_with(host_seed);
                                                        oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                        oa_core::state::init_auction(&mut g);
                                                        set_host_targetings.set(tg);
                                                        set_host_game.set(Some(g.clone()));
                                                        set_host_astate.set(Some(st.clone()));
                                                        let tg2 = host_targetings.get_untracked();
                                                        broadcast_h(&g, &st, &tg2);
                                                    }
                                                    Ok(ResolveOutcome::KeepTargeting) => {
                                                        let mut tg = host_targetings.get_untracked();
                                                        tg[from] = Some(t);
                                                        set_host_targetings.set(tg);
                                                        set_host_game.set(Some(g.clone()));
                                                        set_host_astate.set(Some(st.clone()));
                                                        let tg2 = host_targetings.get_untracked();
                                                        broadcast_h(&g, &st, &tg2);
                                                    }
                                                    Err(e) => {
                                                        let mut tg = host_targetings.get_untracked();
                                                        tg[from] = Some(t);
                                                        set_host_targetings.set(tg);
                                                        host_err(from, &e);
                                                    }
                                                }
                                            }
                                        }
                                        "discard_nanami" => {
                                            if let (Some(mut g), Some(mut st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                let mut rng_h = rand_with(host_seed);
                                                discard_nanami(&hd, &mut g, &mut st, from, &mut rng_h);
                                                let mut rng_ap = rand_with(host_seed);
                                                oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                oa_core::state::init_auction(&mut g);
                                                set_host_game.set(Some(g.clone()));
                                                set_host_astate.set(Some(st.clone()));
                                                let tg = host_targetings.get_untracked();
                                                broadcast_h(&g, &st, &tg);
                                            }
                                        }
                                        "pass_turn" => {
                                            if let (Some(mut g), Some(mut st), Some(hd)) = (host_game.get_untracked(), host_astate.get_untracked(), host_data_sig.get_untracked()) {
                                                let idx = g.index;
                                                let mut rng_h = rand_with(host_seed);
                                                if oa_core::engine::pass_turn_phase(&hd, &mut g, &mut st, from, &mut rng_h) {
                                                    let mut rng_ap = rand_with(host_seed);
                                                    oa_core::engine::auto_pass_phase(&hd, &mut g, &mut st, &mut rng_ap);
                                                    if g.index != idx || g.finished {
                                                        set_host_bids.set([None, None]);
                                                        set_host_targetings.set([None, None]);
                                                    }
                                                    oa_core::state::init_auction(&mut g);
                                                    set_host_game.set(Some(g.clone()));
                                                    set_host_astate.set(Some(st.clone()));
                                                    let tg = host_targetings.get_untracked();
                                                    broadcast_h(&g, &st, &tg);
                                                }
                                            }
                                        }
                                        "rollback" => {
                                            if let (Some(mut g), Some(mut st)) = (host_game.get_untracked(), host_astate.get_untracked()) {
                                                let idx = g.index;
                                                let resolved_current = g.results.get(idx).map(|r| oa_core::state::is_resolved(r)).unwrap_or(false) && !g.finished;
                                                let ok = if resolved_current { oa_core::engine::rollback_to(&mut g, &mut st, idx) } else { rollback_current(&mut g, &mut st) };
                                                if ok {
                                                    set_host_bids.set([None, None]);
                                                    set_host_targetings.set([None, None]);
                                                    oa_core::state::init_auction(&mut g);
                                                    set_host_game.set(Some(g.clone()));
                                                    set_host_astate.set(Some(st.clone()));
                                                    let tg = host_targetings.get_untracked();
                                                    broadcast_h(&g, &st, &tg);
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            Some("error") => {
                                let message = value.get("message").and_then(|m| m.as_str()).unwrap_or("error").to_string();
                                set_online_bid_sent.set(false);
                                set_lobby_error_ws.set(Some(message.clone()));
                                set_joining_code_ws.set(None);
                                set_log.update(|lines| lines.push(format!("Error: {}", message)));
                                show_fx(set_fx, format!("Error: {}", message));
                            }
                            Some("peer_left") => {
                                set_online_bid_sent.set(false);
                                let slot_left = value.get("slot").and_then(|v| v.as_i64());
                                if slot_left == Some(1) {
                                    set_online_guest_name_ws.set(None);
                                }
                                let message = if slot_left == Some(0) {
                                    "El anfitrión cerró la sala: la partida no puede continuar.".to_string()
                                } else {
                                    "El rival se ha desconectado".to_string()
                                };
                                set_status.set(message.clone());
                                set_log.update(|lines| lines.push((message.clone() + ".").to_string()));
                                show_fx(set_fx, message);
                            }
                            _ => set_log.update(|lines| lines.push(raw)),
                        }
                    } else {
                        set_log.update(|lines| lines.push(raw));
                    }
                }) as Box<dyn FnMut(MessageEvent)>);
                ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
                onmessage.forget();
                let set_status2 = set_status;
                let onclose = Closure::wrap(Box::new(move || {
                    set_status2.set("Desconectado".to_string());
                }) as Box<dyn FnMut()>);
                ws.set_onclose(Some(onclose.as_ref().unchecked_ref()));
                onclose.forget();
                let set_status3 = set_status;
                let onerror = Closure::wrap(Box::new(move || {
                    set_status3.set("Error de conexión".to_string());
                }) as Box<dyn FnMut()>);
                ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
                onerror.forget();
            }
            Err(_) => set_status.set("No se pudo abrir el WebSocket".to_string()),
        }
    }

    let send_action: std::rc::Rc<dyn Fn(&str, Option<String>, Option<serde_json::Value>)> = std::rc::Rc::new(move |kind: &str, room: Option<String>, payload: Option<serde_json::Value>| {
        if let Some(ws) = socket.get_untracked() {
            let action = ClientAction { kind: kind.to_string(), room, payload };
            if let Ok(text) = serde_json::to_string(&action) {
                let _ = ws.send_with_str(&text);
            }
        }
    });
    let send_action_sv = StoredValue::new(send_action.clone());

    {
        let key_send = send_action.clone();
        let keydown = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            if ev.key() != " " && ev.code() != "Space" { return; }
            if let Some(target) = ev.target() {
                if let Some(el) = target.dyn_ref::<web_sys::Element>() {
                    let tag = el.tag_name().to_uppercase();
                    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT" | "BUTTON" | "A") { return; }
                    if el.get_attribute("contenteditable").is_some() { return; }
                }
            }
            if screen.get_untracked() != "room" { return; }
            if show_collection.get_untracked() || show_log.get_untracked() || preview_card.get_untracked().is_some() || show_gallery.get_untracked() { return; }
            let Some(g) = snap_game.get_untracked() else { return; };
            let Some(st) = snap_state.get_untracked() else { return; };
            if is_finished(&g, &st) { return; }
            if !g.results.get(g.index).map(oa_core::state::is_resolved).unwrap_or(false) { return; }
            let Some(my) = player.get_untracked().filter(|p| *p == 0 || *p == 1).map(|p| p as usize) else { return; };
            if st.turn_active != my || st.turn_passed[my] || st.turn_passed.iter().all(|x| *x) { return; }
            if snap_targetings.get_untracked().get(my).and_then(|o| o.as_ref()).is_some() { return; }
            ev.prevent_default();
            key_send("pass_turn", room_code.get_untracked(), None);
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
        if let Some(win) = web_sys::window() {
            let _ = win.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
        }
        keydown.forget();
    }

    let send_join = send_action.clone();
    let join_room_action: std::rc::Rc<dyn Fn(String)> = std::rc::Rc::new(move |code: String| {
        let name = normalize_player_name(&user_name.get_untracked());
        if name.is_empty() {
            set_lobby_error.set(Some("Escribe tu nombre para unirte.".to_string()));
            return;
        }
        save_user_name(&name);
        set_user_name.set(name.clone());
        set_lobby_error.set(None);
        let code = code.trim().to_uppercase();
        set_joining_code.set(Some(code.clone()));
        send_join("join", Some(code), Some(serde_json::json!({"name": name})));
    });
    let join_room_sv = StoredValue::new(join_room_action);

    create_effect(move |_| {
        if !open_rooms_open.get() {
            set_rooms_loading.set(false);
            return;
        }
        let _ = rooms_tick.get();
        set_rooms_loading.set(true);
        set_rooms_error.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let result = fetch_open_rooms().await;
            if !open_rooms_open.get_untracked() { return; }
            match result {
                Ok(list) => { set_open_rooms.set(list); set_rooms_error.set(None); }
                Err(e) => set_rooms_error.set(Some(e)),
            }
            set_rooms_loading.set(false);
            let still_open = open_rooms_open;
            let set_tick = set_rooms_tick;
            let cb = Closure::once_into_js(move || {
                if still_open.get_untracked() {
                    set_tick.update(|t| *t = t.wrapping_add(1));
                }
            });
            if let Some(win) = web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 4000);
            }
        });
    });

    // Al llegar un objetivo nuevo para mí (click en ⚡), abre la colección sola.
    // La clave evita reabrirla en cada snapshot mientras siga el mismo objetivo.
    create_effect(move |_| {
        let my = player.get().map(|p| p as usize).unwrap_or(0);
        let key = snap_targetings.get().get(my).cloned().flatten().as_ref().map(target_key);
        match key {
            None => set_auto_target_key.set(None),
            Some(k) => {
                if auto_target_key.get_untracked().as_deref() != Some(k.as_str()) {
                    set_auto_target_key.set(Some(k));
                    set_show_collection.set(true);
                }
            }
        }
    });


    let name_invalid = move || normalize_player_name(&user_name.get()).is_empty();

    view! {
        <main id="app">
            {move || if screen.get() == "home" {
                view! {
            <section class="screen screen--start is-active">
                <div class="start-copy">
                    <div class="brand-line"><span class="brand-mark">"OA"</span><span class="brand-name">"Opening Auction"</span></div>
                    <p class="eyebrow"><span></span>" Anime auction"</p>
                    <h1 class="display display--hero"><span>"SUBASTA"</span><span class="display--accent">"DE ANIME"</span></h1>
                    <p class="lead">"Formato competitivo: 5 huecos por jugador (los extra suman), 30 € y 5 de maná con los personajes que tienen habilidad. Online con amigos o en esta pantalla."</p>
                    <div class="start-actions">
                        <button class="btn btn--primary btn--xl" on:click=move |_| set_screen.set("lobby".to_string())>"Preparar partida →"</button>
                        <button class="btn btn--ghost btn--xl" on:click=move |_| set_screen.set("local".to_string())>"Jugar local"</button>
                        <button class="btn btn--ghost btn--xl" on:click=move |_| set_show_gallery.set(true)>"Ver personajes"</button>
                        <span class="start-meta"><b>{data.get_value().characters.len()}</b>" personajes en el catálogo"</span>
                    </div>
                    <div class="start-foot"><span>"2 jugadores"</span><span class="dot"></span><span>"online o local"</span><span class="dot"></span><span>"formato competitivo"</span></div>
                </div>
            </section>
            {move || show_gallery.get().then(|| view! { <CharacterGallery data=data set_show=set_show_gallery /> })}
                }.into_view()
            } else {
                view! { <span></span> }.into_view()
            }}
            {move || if screen.get() == "local" {
                view! { <div><p><button class="btn btn--ghost btn--sm" on:click=move |_| set_screen.set("home".to_string())>"Volver al inicio"</button></p><LocalGame data=data.clone() /></div> }.into_view()

            } else if screen.get() == "lobby" {
                view! {
                    <section class="screen screen--lobby is-active">
                        <div class="lobby-shell">
                            <header class="lobby-topbar">
                                <button class="btn btn--ghost btn--sm lobby-back" type="button" on:click=move |_| {
                                    set_lobby_error.set(None);
                                    set_joining_code.set(None);
                                    set_screen.set("home".to_string());
                                }>"← Inicio"</button>
                                <div class="brand-line lobby-brand">
                                    <span class="brand-mark">"OA"</span>
                                    <span class="brand-name">"Opening Auction"</span>
                                </div>
                                <span class=move || format!("lobby-status{}", if status.get() == "Conectado" { " is-online" } else { "" })><i></i>{move || status.get()}</span>
                            </header>
                            <div class="lobby-heading">
                                <p class="eyebrow"><span></span>" Salas online"</p>
                                <h1 class="display lobby-title">"PREPARAR PARTIDA"</h1>
                                <p class="lobby-lead">"Guarda tu nombre, abre una sala o entra en una partida que ya está esperando rival. En online el anfitrión lleva el motor: la partida se pierde si cierra o recarga su pestaña; juega con gente de confianza."</p>
                            </div>
                            <div class="lobby-grid">
                                <section class="lobby-card lobby-card--main">
                                    <div class="lobby-card__head">
                                        <span class="lobby-ornament" aria-hidden="true">"♠"</span>
                                        <div>
                                            <span class="lobby-kicker">"Tu asiento"</span>
                                            <h2>"Jugadores"</h2>
                                        </div>
                                    </div>
                                    <label class="lobby-field" for="lobby-name">
                                        <span>"Tu nombre"</span>
                                        <input id="lobby-name" class="lobby-input" type="text" maxlength="20" placeholder="Ej. Ana" autocomplete="nickname"
                                            prop:value=move || user_name.get()
                                            on:input=move |ev| {
                                                let raw: String = event_target_value(&ev).chars().take(20).collect();
                                                set_user_name.set(raw);
                                                set_lobby_error.set(None);
                                            }
                                            on:blur=move |_| {
                                                let name = normalize_player_name(&user_name.get_untracked());
                                                set_user_name.set(name.clone());
                                                if !name.is_empty() { save_user_name(&name); }
                                            }
                                        />
                                    </label>
                                    <p class="lobby-hint">"Se guarda en este navegador para la próxima vez."</p>
                                    {move || lobby_error.get().map(|e| view! { <p class="lobby-alert" role="alert">{e}</p> })}
                                    <div class="lobby-create-row">
                                        <button class="lobby-btn lobby-btn--gold lobby-btn--big" type="button"
                                            disabled=move || name_invalid() || joining_code.get().is_some()
                                            on:click={
                                                let send_action = send_action_sv.get_value();
                                                move |_| {
                                                    let name = normalize_player_name(&user_name.get_untracked());
                                                    if name.is_empty() {
                                                        set_lobby_error.set(Some("Escribe tu nombre para crear la sala.".to_string()));
                                                        return;
                                                    }
                                                    save_user_name(&name);
                                                    set_user_name.set(name.clone());
                                                    set_lobby_error.set(None);
                                                    set_joining_code.set(Some("__create__".to_string()));
                                                    send_action("create", None, Some(serde_json::json!({"name": name})));
                                                }
                                            }
                                        >
                                            {move || if joining_code.get().as_deref() == Some("__create__") { "Creando…" } else { "Crear sala →" }}
                                        </button>
                                        <span class="lobby-or">"o únete con un código"</span>
                                    </div>
                                    <div class="lobby-join-row">
                                        <label class="lobby-field lobby-field--code" for="lobby-code">
                                            <span>"Código de sala"</span>
                                            <input id="lobby-code" class="lobby-input lobby-input--code" type="text" maxlength="6" placeholder="ABCDEF" autocomplete="off" spellcheck="false"
                                                prop:value=move || join_code.get()
                                                on:input=move |ev| {
                                                    let v: String = event_target_value(&ev).to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric()).take(6).collect();
                                                    set_join_code.set(v);
                                                    set_lobby_error.set(None);
                                                }
                                            />
                                        </label>
                                        <button class="lobby-btn lobby-btn--blue" type="button"
                                            disabled=move || name_invalid() || join_code.get().trim().is_empty() || joining_code.get().is_some()
                                            on:click={
                                                let join_room = join_room_sv.get_value();
                                                move |_| {
                                                    let code = join_code.get_untracked().trim().to_uppercase();
                                                    if code.is_empty() {
                                                        set_lobby_error.set(Some("Escribe el código de una sala.".to_string()));
                                                        return;
                                                    }
                                                    join_room(code);
                                                }
                                            }
                                        >"Unirse"</button>
                                    </div>
                                    {move || name_invalid().then(|| view! { <p class="lobby-hint lobby-hint--warn">"Escribe tu nombre para unirte a una sala."</p> })}
                                    <div class="lobby-search">
                                        <button class="lobby-search__toggle" type="button" aria-expanded=move || open_rooms_open.get().to_string()
                                            on:click=move |_| set_open_rooms_open.update(|v| *v = !*v)>
                                            <span class="lobby-search__icon" aria-hidden="true">"⌕"</span>
                                            {move || if open_rooms_open.get() { "Ocultar salas abiertas" } else { "Buscar salas" }}
                                            <span class="lobby-search__chevron" aria-hidden="true">{move || if open_rooms_open.get() { "▴" } else { "▾" }}</span>
                                        </button>
                                        {move || open_rooms_open.get().then(|| view! {
                                            <section class="lobby-rooms" aria-label="Salas abiertas">
                                                <div class="lobby-rooms__head">
                                                    <div>
                                                        <span class="lobby-kicker">"Lobby"</span>
                                                        <h3>"Salas abiertas"</h3>
                                                    </div>
                                                    <button class="lobby-link-btn" type="button" disabled=move || rooms_loading.get()
                                                        on:click=move |_| set_rooms_tick.update(|t| *t = t.wrapping_add(1))>
                                                        {move || if rooms_loading.get() { "Actualizando…" } else { "Actualizar" }}
                                                    </button>
                                                </div>
                                                {move || if let Some(err) = rooms_error.get() {
                                                    view! {
                                                        <div class="lobby-rooms__status is-error" role="alert">
                                                            <span>{err}</span>
                                                            <button class="lobby-link-btn" type="button" on:click=move |_| set_rooms_tick.update(|t| *t = t.wrapping_add(1))>"Reintentar"</button>
                                                        </div>
                                                    }.into_view()
                                                } else if rooms_loading.get() && open_rooms.get().is_empty() {
                                                    view! { <p class="lobby-rooms__status">"Cargando salas…"</p> }.into_view()
                                                } else if open_rooms.get().is_empty() {
                                                    view! { <p class="lobby-rooms__status">"No hay salas abiertas ahora mismo. Crea una y comparte el código."</p> }.into_view()
                                                } else {
                                                    view! {
                                                        <div class="lobby-room-list">
                                                            {open_rooms.get().into_iter().map(|r| {
                                                                let code = r.code.clone();
                                                                let code_for_join = code.clone();
                                                                let join_room = join_room_sv.get_value();
                                                                let busy = joining_code.get_untracked().as_deref() == Some(code.as_str());
                                                                view! {
                                                                    <div class="lobby-room">
                                                                        <span class="lobby-room__avatar" aria-hidden="true">"♟"</span>
                                                                        <div class="lobby-room__info">
                                                                            <strong>{r.host.clone()}</strong>
                                                                            <span>"Sala " <code>{r.code.clone()}</code></span>
                                                                        </div>
                                                                        <span class="lobby-room__meta">{format!("{}/{}", r.players, r.capacity)}</span>
                                                                        <button class="lobby-btn lobby-btn--gold lobby-btn--sm" type="button"
                                                                            disabled=move || name_invalid() || joining_code.get().is_some()
                                                                            on:click=move |_| join_room(code_for_join.clone())>
                                                                            {if busy { "Uniendo…" } else { "Unirse" }}
                                                                        </button>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_view()
                                                }}
                                            </section>
                                        })}
                                    </div>
                                </section>
                                <aside class="lobby-card lobby-card--info">
                                    <div class="lobby-emblem" aria-hidden="true">
                                        <span class="lobby-emblem__ring"></span>
                                        <span class="lobby-emblem__mark">"OA"</span>
                                        <span class="lobby-emblem__suit lobby-emblem__suit--a">"♠"</span>
                                        <span class="lobby-emblem__suit lobby-emblem__suit--b">"♦"</span>
                                    </div>
                                    <p class="lobby-kicker">"Opening Auction"</p>
                                    <h2 class="lobby-side-title">"La puja empieza cuando tú digas."</h2>
                                    <p class="lobby-side-text">"Crea una sala, comparte el código y que tu rival se una desde su navegador."</p>
                                    <ol class="lobby-steps">
                                        <li><span class="lobby-step__num">"1"</span><div><strong>"Elige tu nombre"</strong><span>"Se recuerda en este dispositivo."</span></div></li>
                                        <li><span class="lobby-step__num">"2"</span><div><strong>"Crea o únete a una sala"</strong><span>"También puedes buscar partidas abiertas."</span></div></li>
                                        <li><span class="lobby-step__num">"3"</span><div><strong>"Empieza la subasta"</strong><span>"El anfitrión abre la partida para los dos."</span></div></li>
                                    </ol>
                                    <div class="lobby-tags"><span>"2 jugadores"</span><span>"Puja estándar"</span><span>"5 huecos"</span></div>
                                </aside>
                            </div>
                        </div>
                    </section>
                }.into_view()
            } else if screen.get() == "room" {
                view! {
                    <div class="online-shell">{move || fx.get().map(|a| {
    if a.kind == "toast" {
        view! { <div class="toast is-visible">{a.text}</div> }.into_view()
    } else {
        roll_fx_view(a).into_view()
    }
})}
                        {move || {
                            let Some(g) = snap_game.get() else {
                                let code = room_code.get().unwrap_or_default();
                                let my_slot = player.get().map(|p| p as usize).unwrap_or(0);
                                let host_name = online_host_name.get().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| {
                                    if my_slot == 0 {
                                        let n = normalize_player_name(&user_name.get_untracked());
                                        if n.is_empty() { "Anfitrión".to_string() } else { n }
                                    } else { "Anfitrión".to_string() }
                                });
                                let guest_name = online_guest_name.get().filter(|v| !v.trim().is_empty());
                                let has_guest = guest_name.is_some();
                                return view! {
                                    <div class="waiting-shell">
                                        <header class="lobby-topbar">
                                            <button class="btn btn--ghost btn--sm lobby-back" type="button" on:click=move |_| { if let Some(win) = web_sys::window() { let _ = win.location().reload(); } }>"← Volver al inicio"</button>
                                            <div class="brand-line lobby-brand">
                                                <span class="brand-mark">"OA"</span>
                                                <span class="brand-name">"Opening Auction"</span>
                                            </div>
                                            <span class=move || format!("lobby-status{}", if status.get() == "Conectado" { " is-online" } else { "" })><i></i>{move || status.get()}</span>
                                        </header>
                                        <section class="waiting-card">
                                            <p class="eyebrow"><span></span>{if my_slot == 0 { " Eres el anfitrión" } else { " Te has unido" }}</p>
                                            <h1 class="display waiting-title">"SALA LISTA"</h1>
                                            <p class="waiting-sub">"Comparte este código con tu rival para que se una a la partida."</p>
                                            <div class="waiting-code">
                                                <span class="waiting-code__label">"Código de sala"</span>
                                                <strong>{code.clone()}</strong>
                                                <button class="lobby-btn lobby-btn--gold lobby-btn--sm" type="button"
                                                    on:click=move |_| {
                                                        if let Some(c) = room_code.get_untracked() {
                                                            copy_to_clipboard(c);
                                                            set_code_copied.set(true);
                                                        }
                                                    }>
                                                    {move || if code_copied.get() { "Copiado" } else { "Copiar código" }}
                                                </button>
                                            </div>
                                            <div class="waiting-seats">
                                                <div class="waiting-seat is-ready">
                                                    <span class="waiting-seat__num">"1"</span>
                                                    <div>
                                                        <span class="waiting-seat__role">"Anfitrión"</span>
                                                        <strong>{host_name}</strong>
                                                    </div>
                                                    <span class="waiting-seat__state">"Listo"</span>
                                                </div>
                                                <div class=if has_guest { "waiting-seat is-ready" } else { "waiting-seat is-waiting" }>
                                                    <span class="waiting-seat__num">"2"</span>
                                                    <div>
                                                        <span class="waiting-seat__role">"Rival"</span>
                                                        <strong>{if let Some(ref gname) = guest_name { gname.clone() } else { "Esperando jugador…".to_string() }}</strong>
                                                    </div>
                                                    <span class="waiting-seat__state">{if has_guest { "Listo".to_string() } else { "…".to_string() }}</span>
                                                </div>
                                            </div>
                                            {if my_slot == 0 {
                                                let can_start = has_guest;
                                                view! {
                                                    <div class="waiting-action">
                                                        <button class="lobby-btn lobby-btn--gold lobby-btn--big" type="button" disabled=!can_start
                                                            on:click={
                                                                let ss = send_action_sv.get_value();
                                                                move |_| {
                                                                    let seed = fresh_seed();
                                                                    ss("start", room_code.get_untracked(), Some(serde_json::json!({"seed": seed})));
                                                                }
                                                            }>
                                                            {if can_start { "Empezar partida →" } else { "Esperando al jugador 2…" }}
                                                        </button>
                                                    </div>
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <p class="waiting-note"><i class="lobby-pulse"></i>"Esperando a que el anfitrión empiece la partida…"</p>
                                                }.into_view()
                                            }}
                                            {move || lobby_error.get().map(|e| view! { <p class="lobby-alert" role="alert">{e}</p> })}
                                        </section>
                                    </div>
                                }.into_view();
                            };
                            let st = snap_state.get().unwrap_or_default();
                            let my_slot = player.get().map(|p| p as usize).unwrap_or(0);
                            let idx = g.index;
                            let turn = oa_core::state::turn_for(&g, idx);
                            let cur = g.openings.get(idx).cloned();
                            let next = g.openings.get(idx + 1).cloned();
                            let show_next = next.is_some() && (st.peek_next[my_slot] || st.ulquiorra_peek[my_slot] == Some(idx + 1));
                            let finished = is_finished(&g, &st);
                            let final_done = finished && both_passed(&st);
                            let my_targeting = snap_targetings.get().get(my_slot).cloned().flatten();
                            let data_clone = data.get_value();
                            // Acciones de la pantalla de resultados (mínimo: pasar
                            // turno, habilidades, Nanami y resolver objetivos).
                            let has_tgt = my_targeting.is_some();
                            view! {
                                <div class="online-game">
                                    <div class=if final_done { "game-layout game-layout--finished" } else { "game-layout" }>
                                    <section class="stage">
                                        {final_done.then(|| {
                                            let actions = if player.get() == Some(0) {
                                                let ss = send_action_sv.get_value();
                                                view! {
                                                    <div class="stage-final__actions">
                                                        <button class="btn btn--primary" on:click=move |_| { let seed = fresh_seed(); ss("start", room_code.get_untracked(), Some(serde_json::json!({"seed": seed}))); }>"Volver a jugar"</button>
                                                        <button class="btn btn--ghost" on:click=move |_| { if let Some(win) = web_sys::window() { let _ = win.location().reload(); } }>"Volver al inicio"</button>
                                                    </div>
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <div class="stage-final__actions">
                                                        <button class="btn btn--primary" disabled=true>"Esperando al anfitrión."</button>
                                                        <button class="btn btn--ghost" on:click=move |_| { if let Some(win) = web_sys::window() { let _ = win.location().reload(); } }>"Volver al inicio"</button>
                                                    </div>
                                                }.into_view()
                                            };
                                            final_stage(&data_clone, &g, actions)
                                        })}
                                        {(!final_done).then(|| view! {
                                        <div class="stage-top"><span class="stage-badge"><i></i>"PUJA EN CURSO"</span><span class="turn-badge">{if g.mode != "blind" { if let Some(a) = &g.auction { format!("Turno de puja: {}", g.players.get(a.turn).map(|p| p.name.as_str()).unwrap_or("—")) } else { "Puja por turnos".to_string() } } else { format!("Abre la puja: {}", match turn { Some(0) => "Jugador 1", Some(1) => "Jugador 2", _ => "—" }) }}</span></div>
                                        {cur.map(|card| {
                                            let mut base = data_clone.characters.iter().position(|c| c.id_string() == card.id_string()).map(|pos| oa_core::state::base_stars_for_index(&data_clone, pos)).unwrap_or(0);
                                            if card.id_string() == "909" && g.results.get(idx).map(|r| r.kenpachi_coin_heads).unwrap_or(false) { base = 5; }
                                            let stars = stars_label(base);
                                            let ab = card_ability(&data_clone, &card);
                                            let star_text = match &ab { Some((kind, label, _)) => view! { {stars} " · " {ability_icon(*kind)} " " {label.clone()} }.into_view(), None => view! { {stars} }.into_view() };
                                            let on_card: CardClick = std::rc::Rc::new(move |c: CardData| set_preview_card.set(Some(c)));
                                            let desc_view = ab.map(|(_kind, _label, desc)| {
                                                view! { <span class="opening-ability-text">{mana_desc(&data_clone, &desc, &on_card)}</span> }
                                            });
                                            let extras = card_extras_view(&data_clone, &g, &st, &card, idx, &on_card);
                                            view! { <div class="stage-cover">
                                                <div class="video-shell is-character">{(!card.image.is_empty()).then(|| view! { <img src=card.image.clone() alt="" class="character-image" /> })}</div>
                                                <div class="stage-info"><div class="title-reveal is-visible"><strong>{card.name.clone()}</strong><span class="title-reveal__subtitle">{card.anime.clone()}</span><span class="opening-stars">{star_text}</span><span class="opening-ability-desc">{desc_view}{extras}</span></div></div>
                                            </div> }
                                        })}
                                        {show_next.then(|| { let n = next.clone().unwrap(); view! { <span class="opening-peek">"Siguiente: " {n.name.clone()}</span> } })}
                                        })}
                                    </section>
                                    <span></span>
                                    { { let resolved = oa_core::state::is_resolved(&g.results[idx]); if !final_done && resolved && !st.turn_passed.iter().all(|x| *x) && my_targeting.is_none() { view! { <p class="turn-banner">{format!("Turno de {}: usa tus habilidades y pulsa Pasar turno", g.players[st.turn_active].name.clone())}</p> }.into_view() } else { view! { <span></span> }.into_view() } } }
                                    {my_targeting.clone().map(|t| view! { <p class="game-target-hint">{targeting_hint_text(&g, &t)}</p> })}
                                    <p class="game-utilities"><button class="btn btn--ghost btn--sm" on:click=move |_| set_show_collection.set(true)>"Ver colección"</button><button class="btn btn--ghost btn--sm" on:click=move |_| set_show_chat.update(|v| *v = !*v)>{move || if show_chat.get() { "Cerrar chat" } else { "Chat" }}</button>{(!final_done).then(|| { let sa = send_action_sv.get_value(); view! { <span><button class="btn btn--quiet btn--sm" on:click=move |_| sa("rollback", room_code.get_untracked(), None)>"Borrar resultado"</button></span> } })}<button class="btn btn--quiet btn--sm" on:click=move |_| set_show_log.update(|v| *v = !*v)>"Registro"</button>{(!final_done).then(|| view! { <button class="btn btn--quiet btn--sm" on:click=move |_| { if let Some(win) = web_sys::window() { let _ = win.location().reload(); } }>"Volver al inicio"</button> })}</p>
                                    {(0..2usize).map(|pid| {
                                        let pendings = st.pending[pid].clone();
                                        let rows: Vec<_> = g.results.iter().enumerate()
                                            .filter(|(_, r)| oa_core::state::occupies_slot(r, pid))
                                            .filter_map(|(i, r)| g.openings.get(i).map(|o| {
                                                let tags = status_icons(&data_clone, &g, &st, pid, o, r);
                                                let allowed = my_targeting.as_ref().map(|t| card_targetable_by_taunt(&data_clone, &g, &st, t, pid, Some(i), None)).unwrap_or(false);
                                                let mut rr = r.clone();
                                                let stars = oa_core::engine::card_stars(&data_clone, &g, o, pid, &mut rr);
                                                (i, o.clone(), r.destroyed, tags, allowed, display_image(&data_clone, &g, o, Some(r)), stars)
                                            }))
                                            .collect();
                                        // Las movidas/invocadas no ocupan hueco ni van en la franja del equipo.
                                        let won_rows = rows;
                                        let bench = bench_rows(&data_clone, &g, &st, pid, my_targeting.as_ref());
                                        let won_count = won_rows.len() as i64;
                                        let has_bench = !bench.is_empty();
                                        let has_nanami = g.results.iter().zip(g.openings.iter()).any(|(r, o)| r.winner == Some(pid) && o.id_string() == "133704");
                                                                                view! {
                                        <aside class=if pid == 0 { "player-panel player-panel--p1" } else { "player-panel player-panel--p2" }>
                                            <div class="panel-top"><span class="item-count">{format!("{} / {}", display_items(&g, pid, idx), oa_core::state::max_items_for(&g, pid))}</span></div>
                                            <h2 class="player-name">{g.players[pid].name.clone()}</h2>
                                            <div class="saldo-block"><span class="micro-label">"Saldo disponible"</span><strong class="saldo">{format!("{} €{}", display_saldo(&g, pid, idx), if st.active_infinite[pid] { " ∞" } else { "" })}</strong></div>
                                            <div class="mana-block"><span class="micro-label">"Maná"</span><strong class="mana" title=format!("{} / {}", g.mana[pid], g.max_mana[pid])>{mana_icons(g.mana[pid], g.max_mana[pid])}</strong></div>
                                                <span class="micro-label">"Habilidades"</span><div class="abilities-block">{if st.active_infinite[pid] { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "infinite-next")>"∞ Dinero infinito activo"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.active_double[pid] { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "double-points-next")>"Puntos ×2 activo"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.zona_pending[pid] { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "zona")>"÷2 Zona activa"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.bonus_next[pid] != 0 { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "bonus2-next")>{format!("{} listo (+{} ★)", if st.bonus_next_label[pid].is_empty() { "Geass".to_string() } else { st.bonus_next_label[pid].clone() }, st.bonus_next[pid])}</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.discount_next[pid] != 0 { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "half-fire-next")>{format!("Descuento −{} € listo", st.discount_next[pid])}</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.peek_next[pid] { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "peek-next")>"👀 Mira la siguiente"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{if st.negate_armed[pid] { view! { <span class="ability-badge" title=badge_title(&data.get_value(), "negate-rival-ability")>"Oscuridad lista"</span> }.into_view() } else { view! { <span></span> }.into_view() }}{pendings.into_iter().enumerate().map(|(pi, p)| {
                                                    { let sa = send_action_sv.get_value(); let dis_phase = pid != my_slot || !can_use_now(&g, &st, pid, &p.effect); let dis_src = oa_core::engine::pending_source_destroyed(&g, pid, &p.id); let dis_sil = st.silenced[pid]; let base_mana = p.mana.unwrap_or(0); let eff = oa_core::engine::pending_mana_cost(&data_clone, &g, &st, pid, &p); let reason = ability_block_reason(&g, &st, pid, eff, &p.effect, dis_src); let disc = if eff < base_mana { format!(" · Kuroko −{}◆", base_mana - eff) } else { String::new() }; let ab_title = if reason.is_empty() { format!("{}{}", p.desc, disc) } else { format!("{} · {}{}", p.desc, reason, disc) }; view! { <button class="ability-btn" title=ab_title disabled=move || { (eff > 0 && g.mana[pid] < eff) || dis_sil || dis_src || dis_phase } on:click=move |_| { sa("ability", room_code.get_untracked(), Some(serde_json::json!({"pending_index": pi}))); show_fx(set_fx, "⚡ Habilidad lanzada".to_string()); }>{ability_icon(ability_kind(&data_clone, &p.effect))} " " {p.label.clone()} <span class="mana-cost">{format!("({}◆)", eff)}</span></button> } }
                                                }).collect_view()}{has_nanami.then(|| { let sa = send_action_sv.get_value(); view! { <button class="ability-btn" title="Te devuelven lo que pagaste por él." disabled=pid != my_slot || !can_use_now(&g, &st, pid, "discard-nanami") on:click=move |_| sa("discard_nanami", room_code.get_untracked(), None)>"Descartar a Nanami"</button> } })}</div>
                                            <div class="bid-block bid-block--blind"><span class="micro-label">"Puja"</span>{let resolved = oa_core::state::is_resolved(&g.results[idx]); if resolved {
                                                view! { <span class="micro-label">{if st.turn_passed[pid] { "Turno pasado ✓".to_string() } else if st.turn_active == pid { format!("Turno de {}", g.players[pid].name) } else { "Espera turno rival".to_string() }}</span> }.into_view()
                                            } else if g.mode != "blind" {
                                                let auction = g.auction.clone();
                                                let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data_clone, &st, my_slot, idx);
                                                let has_bid = auction.as_ref().and_then(|a| a.leader).is_some();
                                                let current = auction.as_ref().map(|a| a.amount).unwrap_or(0);
                                                let my_turn = auction.as_ref().map(|a| a.round == idx && a.turn == my_slot).unwrap_or(false);
                                                let min_next = next_bid_min(min_bid, current, has_bid, even_bid);
                                                let bid_note = if !can_bid {
                                                    if display_items(&g, my_slot, idx) >= oa_core::state::max_items_for(&g, my_slot) { "Máximo de cartas alcanzado." } else { "Sin saldo para pujar." }
                                                } else if even_bid { "Itachi: pujas pares desde 2 €." } else { "" };
                                                view! { <div class="bid-controls bid-controls--turn">
                                                    {if pid != my_slot {
                                                        let leader_txt = auction.as_ref().and_then(|a| a.leader).map(|l| g.players.get(l).map(|p| p.name.clone()).unwrap_or_default()).unwrap_or_default();
                                                        view! { <span class="micro-label">{if has_bid { format!("Puja actual: {} € ({})", current, leader_txt) } else { "Aún no hay pujas.".to_string() }}</span> }.into_view()
                                                    } else if !my_turn {
                                                        let next_name = auction.as_ref().and_then(|a| g.players.get(a.turn)).map(|p| p.name.clone()).unwrap_or_default();
                                                        view! { <span class="micro-label">{format!("Turno de puja: {}", next_name)}</span> }.into_view()
                                                    } else {
                                                        let inf = st.active_infinite[my_slot] && online_inf.get();
                                                        let can_send = if inf { can_bid && current < 9999 } else { can_bid && min_next <= max_bid };
                                                        let on_pujar = send_action_sv.get_value();
                                                        let on_planto = send_action_sv.get_value();
                                                        view! {
                                                            <div class="bid-turn">
                                                                <span class="micro-label">{if has_bid { format!("Puja actual: {} € · mín. {} €", current, min_next) } else { format!("Te toca abrir la puja · mín. {} €", min_next) }}</span>
                                                                <div class="bid-controls">
                                                                    {st.active_infinite[my_slot].then(|| view! {
                                                                        <button class=if online_inf.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } type="button" on:click=move |_| set_online_inf.update(|v| *v = !*v)>"∞ Infinito"</button>
                                                                    })}
                                                                    {if inf {
                                                                        view! { <span class="bid-inf">"∞"</span> }.into_view()
                                                                    } else {
                                                                        view! {
                                                                            <button class="step-btn" type="button" disabled=(!can_bid || min_next > max_bid) on:click=move |_| set_online_bid.update(|v| *v = clamp_bid_input((*v).max(min_next) - if even_bid { 2 } else { 1 }, min_next, max_bid, even_bid))>"-"</button>
                                                                            <input class="bid-input" type="number" min=min_next.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(online_bid.get().max(min_next), min_next, max_bid, even_bid).to_string() on:input=move |ev| set_online_bid.set(clamp_bid_input(event_target_value(&ev).parse::<i64>().unwrap_or(min_next), min_next, max_bid, even_bid)) />
                                                                            <button class="step-btn" type="button" disabled=(!can_bid || min_next > max_bid) on:click=move |_| set_online_bid.update(|v| *v = clamp_bid_input((*v).max(min_next) + if even_bid { 2 } else { 1 }, min_next, max_bid, even_bid))>"+"</button>
                                                                        }.into_view()
                                                                    }}
                                                                    <button class="btn btn--win" type="button" disabled=!can_send on:click=move |_| {
                                                                        let amount = if inf { 9999 } else { clamp_bid_input(online_bid.get_untracked().max(min_next), min_next, max_bid, even_bid) };
                                                                        on_pujar("auction_bid", room_code.get_untracked(), Some(serde_json::json!({"amount": amount})));
                                                                    }>"Pujar"</button>
                                                                    {has_bid.then(|| view! {
                                                                        <button class="btn btn--quiet" type="button" on:click=move |_| { on_planto("auction_pass", room_code.get_untracked(), None); }>"Me planto"</button>
                                                                    })}
                                                                </div>
                                                            </div>
                                                        }.into_view()
                                                    }}
                                                    {(!bid_note.is_empty()).then(|| view! { <span class="micro-label">{bid_note}</span> })}
                                                </div> }.into_view()
                                            } else {
                                                let (min_bid, max_bid, even_bid, can_bid) = bid_limits(&g, &data_clone, &st, my_slot, idx);
                                                let bid_note = if !can_bid {
                                                    if display_items(&g, my_slot, idx) >= oa_core::state::max_items_for(&g, my_slot) { "Máximo de cartas alcanzado." } else { "Sin saldo para pujar." }
                                                } else if even_bid { "Itachi: pujas pares desde 2 €." } else { "" };
                                                view! { <div class="bid-controls">
                                                    {if pid == my_slot { let sa = send_action_sv.get_value(); if online_bid_sent.get() { view! { <span class="micro-label">"Puja enviada ✓"</span> }.into_view() } else { let inf = st.active_infinite[my_slot] && online_inf.get(); view! { <span>{st.active_infinite[my_slot].then(|| view! { <button class=if online_inf.get() { "btn btn--win btn--sm" } else { "btn btn--quiet btn--sm" } on:click=move |_| set_online_inf.update(|v| *v = !*v)>"∞ Infinito"</button> })}{if inf { view! { <span class="bid-inf">"∞"</span> }.into_view() } else if can_bid { view! { <input class="bid-input" type="number" min=min_bid.to_string() max=max_bid.to_string() step=if even_bid { "2" } else { "1" } prop:value=move || clamp_bid_input(online_bid.get(), min_bid, max_bid, even_bid).to_string() on:input=move |ev| set_online_bid.set(clamp_bid_input(event_target_value(&ev).parse().unwrap_or(min_bid), min_bid, max_bid, even_bid)) /> }.into_view() } else { view! { <span class="micro-label">"Sin saldo o máximo de cartas."</span> }.into_view() }}<button class="btn btn--win" disabled={!can_bid && !inf} on:click=move |_| { let amount = if inf { 9999 } else if can_bid { clamp_bid_input(online_bid.get_untracked(), min_bid, max_bid, even_bid) } else { 0 }; sa("bid", room_code.get_untracked(), Some(serde_json::json!({"amount": amount}))); set_online_bid_sent.set(true); }>{if can_bid || inf { "Pujar" } else { "Pasar puja" }}</button></span> }.into_view() } } else { view! { <span class="micro-label">{if g.mode == "blind" { "Puja secreta".to_string() } else { format!("Puja rival: {} €", g.bids.get(idx).map(|b| b[pid]).unwrap_or(0)) }}</span> }.into_view() }}
                                                    {(!bid_note.is_empty()).then(|| view! { <span class="micro-label">{bid_note}</span> })}
                                                </div> }.into_view()
                                            }}</div>
                                            <div class="owned-strip team-slots">
                                                    {won_rows.into_iter().map(|(i, o, destroyed, tags, allowed, shown, stars)| {
                                                        let sa = send_action_sv.get_value();
                                                        let ab = card_ability(&data_clone, &o).map(|(_, label, desc)| format!("{label}: {desc}")).unwrap_or_default();
                                                        let title = if ab.is_empty() { o.name.clone() } else { format!("{} · {}", o.name, ab) };
                                                        let class = format!("{}{}", if destroyed { "is-destroyed" } else { "" }, if allowed { " is-targetable" } else { "" });
                                                        let hover_name = o.name.clone();
                                                        let hover_id = o.id_string();
                                                        let hover_img = shown.clone();
                                                        let hover_tags = tags.clone();
                                                        let hover_source = HoverSource::Slot { index: i, pid };
                                                        view! {
                                                            <button aria-label=title class=class
                                                                on:mouseover=move |ev| { let (hx, hy) = slot_hover_pos(&ev); set_hover_slot.set(Some(HoverSlot { img: hover_img.clone(), name: hover_name.clone(), id: hover_id.clone(), source: hover_source.clone(), tags: hover_tags.clone(), x: hx, y: hy })) }
                                                                on:mouseout=move |ev| { if !hover_still_inside(&ev) { set_hover_slot.set(None); } }
                                                                on:click=move |_| { if allowed { sa("resolve", room_code.get_untracked(), Some(serde_json::json!({"index": i}))); } }>
                                                                {(!shown.is_empty()).then(|| view! { <img src=shown.clone() alt="" /> })}
                                                                <span class="strip-stars">{format!("{}★", stars)}</span>
                                                                {(!tags.is_empty()).then(|| view! { <span class="strip-states">{tags.into_iter().map(|(icon, tip)| view! { <span class="status-icon" aria-label=tip>{icon}</span> }).collect_view()}</span> })}
                                                                <span>{if destroyed { "✕" } else { "" }}</span>
                                                            </button>
                                                        }
                                                    }).collect_view()}
                                                    {(0..(oa_core::state::max_items_for(&g, pid) - won_count).max(0)).map(|_| view! { <span class="team-slot team-slot--empty" title="Hueco libre">"+"</span> }).collect_view()}
                                                </div>
{has_bench.then(|| {
                                                    let sw = send_action_sv.get_value();
                                                    let si = send_action_sv.get_value();
                                                    let on_w = move |i: usize| { if has_tgt { sw("resolve", room_code.get_untracked(), Some(serde_json::json!({"index": i}))); } };
                                                    let on_i = move |j: usize| { if has_tgt { si("resolve", room_code.get_untracked(), Some(serde_json::json!({"invoked_index": j}))); } };
                                                    bench_strip(bench, on_w, on_i, set_hover_slot, pid)
                                                })}
                                                {let resolved = oa_core::state::is_resolved(&g.results[idx]);
                                                 if pid == my_slot && resolved && !st.turn_passed.iter().all(|x| *x) {
                                                    let sa = send_action_sv.get_value();
                                                    view! { <button class="btn btn--primary btn--sm pass-btn" disabled=st.turn_active != pid || st.turn_passed[pid] on:click=move |_| sa("pass_turn", room_code.get_untracked(), None)>"Pasar turno (Izuku)"</button> }.into_view()
                                                 } else { view! { <span></span> }.into_view() }}
                                                <span class="panel-glow" aria-hidden="true"></span>
                                            </aside>
                                        }
                                    }).collect_view()}
                                </div>
                                </div>
                            }.into_view()
                        }}
                        {move || if show_collection.get() {
                            let dc = data.get_value();
                            let Some(gc) = snap_game.get() else { return view! { <span></span> }.into_view(); };
                            let my_target = snap_targetings.get().get(player.get().map(|p| p as usize).unwrap_or(0)).cloned().flatten();
                            let forced_target = my_target.as_ref().map(|t| mandatory_targeting(&t.effect)).unwrap_or(false);
                            let targetable = my_target.is_some();
                            let stc = snap_state.get().unwrap_or_default();
                            let on_card_modal: CardClick = std::rc::Rc::new(move |c: CardData| set_preview_card.set(Some(c)));
                            let sa = send_action_sv.get_value();
                            let sa_w = sa.clone();
                            let on_won = move |i: usize| { if targetable { sa_w("resolve", room_code.get_untracked(), Some(serde_json::json!({"index": i}))); } };
                            let sa_i = sa.clone();
                            let on_inv = move |j: usize| { if targetable { sa_i("resolve", room_code.get_untracked(), Some(serde_json::json!({"invoked_index": j}))); } };
                            view! {
                                <div class="history-modal">
                                    <div class="history-panel">
                                        <div class="history-panel__head"><h2>"Colección e historial"</h2>{(!forced_target).then(|| view! { <button class="btn btn--quiet btn--sm" on:click=move |_| set_show_collection.set(false)>"Cerrar"</button> })}</div>
                                        {my_target.clone().map(|t| { let label = if mandatory_targeting(&t.effect) { "" } else { "Cerrar" }; target_banner(&gc, &t, label, move || set_show_collection.set(false)) })}
                                        <div class="history-columns">
                                            {collection_column(&dc, &gc, &stc, 0, my_target.as_ref(), on_won.clone(), on_inv.clone(), on_card_modal.clone())}
                                            {collection_column(&dc, &gc, &stc, 1, my_target.as_ref(), on_won, on_inv, on_card_modal.clone())}
                                        </div>
                                    </div>
                                </div>
                            }.into_view()
                        } else { view! { <span></span> }.into_view() }}
                        {move || show_log.get().then(|| view! {
                            <div class="history-modal" on:click=move |_| set_show_log.set(false)>
                                <div class="history-panel" on:click=move |ev| ev.stop_propagation()>
                                    <div class="history-panel__head"><h2>"Registro de la partida"</h2><button class="btn btn--quiet btn--sm" on:click=move |_| set_show_log.set(false)>"Cerrar"</button></div>
                                    <ol class="history-log">{history.get().into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ol>
                                </div>
                            </div>
                        })}
                        {show_chat.get().then(|| {
                            let msgs = snap_chat.get();
                            let my = player.get().map(|p| p as usize).unwrap_or(0);
                            let players_chat = snap_game.get().map(|gg| gg.players).unwrap_or_default();
                            view! {
                                <aside class="chat-panel">
                                    <div class="chat-panel__head">
                                        <strong>"Chat con el rival"</strong>
                                        <button class="btn btn--quiet btn--sm" type="button" on:click=move |_| set_show_chat.set(false)>"Cerrar"</button>
                                    </div>
                                    <div class="chat-messages">
                                        {if msgs.is_empty() {
                                            view! { <p class="chat-empty">"Aún no hay mensajes."</p> }.into_view()
                                        } else {
                                            msgs.into_iter().map(|m| {
                                                let mine = m.from == my;
                                                let who = if mine { "Tú".to_string() } else { players_chat.get(m.from).map(|p| p.name.clone()).unwrap_or_else(|| "Rival".to_string()) };
                                                view! { <div class=if mine { "chat-msg is-mine" } else { "chat-msg" }><span class="chat-who">{who}</span><p>{m.text}</p></div> }
                                            }).collect_view().into_view()
                                        }}
                                    </div>
                                    <div class="chat-form">
                                        <input class="chat-input" type="text" maxlength="300" placeholder="Escribe al rival..." prop:value=move || chat_draft.get() on:input=move |ev| set_chat_draft.set(event_target_value(&ev)) on:keydown=move |ev| {
                                            if ev.key() == "Enter" {
                                                ev.prevent_default();
                                                let text = chat_draft.get_untracked().trim().to_string();
                                                if !text.is_empty() {
                                                    let sa = send_action_sv.get_value();
                                                    sa("chat", room_code.get_untracked(), Some(serde_json::json!({"text": text})));
                                                    set_chat_draft.set(String::new());
                                                }
                                            }
                                        } />
                                        <button class="btn btn--primary btn--sm" type="button" on:click=move |_| {
                                            let text = chat_draft.get_untracked().trim().to_string();
                                            if !text.is_empty() {
                                                let sa = send_action_sv.get_value();
                                                sa("chat", room_code.get_untracked(), Some(serde_json::json!({"text": text})));
                                                set_chat_draft.set(String::new());
                                            }
                                        }>"Enviar"</button>
                                    </div>
                                </aside>
                            }
                        })}
                        <SlotHoverCard data=data hover=hover_slot game=snap_game />
                    </div>
                }.into_view()
            } else {
                view! { <span></span> }.into_view()
            }}
            <CardPreview data=data preview=preview_card set_preview=set_preview_card />
        </main>
    }
}

fn main() {
    mount_to_body(|| view! { <App /> });
}

#[cfg(test)]
mod gallery_tests {
    use super::{ability_kind, bench_rows, card_is_protected, collate_key, desc_tokens, mandatory_targeting, search_key, target_owner_pid, thousands, AbilityKind, DescToken};
    use oa_core::engine::{AbilityState, Targeting};
    use oa_core::GameData;

    fn tgt(effect: &str, phase: Option<&str>) -> Targeting {
        Targeting {
            pid: 0,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: None,
            phase: phase.map(|p| p.to_string()),
            params: Default::default(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    // Mismo dueño que targetOwnerPid del JS: casi todo golpea al rival; las
    // cartas propias (proteger, curar, enseñar…) se eligen en tu columna.
    #[test]
    fn target_owner_matches_web_rules() {
        assert_eq!(target_owner_pid(&tgt("death-note", None)), 1);
        assert_eq!(target_owner_pid(&tgt("protect-choice", None)), 0);
        assert_eq!(target_owner_pid(&tgt("koro-teach", None)), 0);
        assert_eq!(target_owner_pid(&tgt("cavalry-charge", Some("ally"))), 0);
        assert_eq!(target_owner_pid(&tgt("cavalry-charge", Some("enemy"))), 1);
        assert_eq!(target_owner_pid(&tgt("geass-transfer", Some("enemy"))), 1);
        assert_eq!(target_owner_pid(&tgt("shield-ally-choice", None)), 0);
    }

    #[test]
    fn card_is_protected_reads_result_and_state_ids() {
        let data = GameData::load();
        let card = data.characters.iter().find(|c| c.id_string() == "mal-7").unwrap().clone();
        let st = AbilityState { protected_ids: vec![vec!["mal-7".to_string()], vec![]], ..Default::default() };
        let r = oa_core::state::RoundResult::default();
        assert!(card_is_protected(&st, 0, &card, &r));
        assert!(!card_is_protected(&st, 1, &card, &r));
        let mut r2 = r.clone();
        r2.protected = true;
        assert!(card_is_protected(&AbilityState::new(), 1, &card, &r2));
    }

    // Mismo criterio que searchKey del JS: "Satoru Gojō" -> "satoru gojo".
    #[test]
    fn search_key_ignores_case_and_accents() {
        assert_eq!(search_key("Satoru Gojō"), "satoru gojo");
        assert_eq!(search_key("ÁÉÍÓÚ Ü Ñ Ç Ć"), "aeiou u n c c");
        assert_eq!(search_key("Shingeki no Kyojin"), search_key("SHINGEKI NO KYOJIN"));
        assert_eq!(search_key("Rock’n ½"), "rock’n ½");
    }

    // Colación es: la puntuación pesa menos que las letras (’ antes que s).
    #[test]
    fn collate_key_matches_spanish_order() {
        assert!(collate_key("Hell’s Paradise") < collate_key("Hellsing"));
        assert!(collate_key("Naruto") < collate_key("Naruto: Shippuden"));
        assert_eq!(collate_key("Ángel"), collate_key("angel"));
    }

    // toLocaleString("es-ES") agrupa miles con punto.
    #[test]
    fn thousands_uses_spanish_grouping() {
        assert_eq!(thousands(39399), "39.399");
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(1234567), "1.234.567");
    }

    #[test]
    fn bench_rows_includes_invoked_freed_and_destroyed_cards_but_not_occupied_slots() {
        use oa_core::state::{create_game, GameOptions, InvokedCard, RoundResult};
        let data = GameData::load();
        let card = |id: &str| data.characters.iter().find(|c| c.id_string() == id).unwrap().clone();
        let catalog = vec![card("40"), card("94"), card("62"), card("17")];
        let mut seed: u64 = 7;
        let mut rng = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; seed as f64 / 4294967296.0 };
        let mut g = create_game(&["A", "B"], 0, &catalog, &mut rng, &GameOptions { count: Some(4), max_items: Some(5), ..Default::default() }).unwrap();
        g.openings = catalog;
        let freed_destroyed = RoundResult { destroyed: true, destroyed_owner: Some(0), slot_freed: true, invoked: true, unsold: true, ..Default::default() };
        let odokawa_bench = RoundResult { destroyed: true, destroyed_owner: Some(0), slot_freed: true, invoked: true, unsold: true, ..Default::default() };
        let occupied = RoundResult { winner: Some(0), stars: Some(3), ..Default::default() };
        let future = RoundResult::default();
        g.results = vec![freed_destroyed, odokawa_bench, occupied, future];
        g.invoked[0].push(InvokedCard {
            card: card("mal-145329"), flags: Default::default(), stars: Some(3), star_delta: 0, bonus_points: 0,
            shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0,
        });
        let st = AbilityState::new();
        assert!(oa_core::state::occupies_slot(&g.results[2], 0));
        assert!(!oa_core::state::occupies_slot(&g.results[0], 0));
        assert!(!oa_core::state::occupies_slot(&g.results[1], 0));
        let rows = bench_rows(&data, &g, &st, 0, None);
        assert_eq!(rows.len(), 3, "dos eliminadas liberadas + una invocada real");
        assert!(rows.iter().any(|r| r.won_index == Some(0) && r.destroyed && r.is_invoked));
        assert!(rows.iter().any(|r| r.won_index == Some(1) && r.destroyed && r.is_invoked));
        assert!(rows.iter().any(|r| r.invoked_index == Some(0) && r.is_invoked && !r.destroyed));
        assert!(rows.iter().all(|r| r.won_index != Some(2)), "la carta que ocupa hueco no va al banquillo");
    }

    #[test]
    fn desc_tokens_colors_whole_inflected_words() {
        let data = GameData::load();
        let tokens = desc_tokens(&data, "Cuando quieras: invoca un aliado; los invocados ganan 1★.");
        assert!(tokens.iter().any(|t| matches!(t, DescToken::Keyword(w, "kw-invoke") if w == "invoca")));
        assert!(tokens.iter().any(|t| matches!(t, DescToken::Keyword(w, "kw-invoke") if w == "invocados")));
        assert!(!tokens.iter().any(|t| matches!(t, DescToken::Text(w) if w.contains("dos"))));
        assert!(tokens.iter().any(|t| matches!(t, DescToken::Keyword(w, "kw-stars") if w == "★")));
    }

    #[test]
    fn desc_tokens_finds_card_names_as_whole_words() {
        let data = GameData::load();
        let tokens = desc_tokens(&data, "Marco nunca pierde estrellas; Meruem ataca.");
        let cards: Vec<&str> = tokens.iter().filter_map(|t| if let DescToken::Card(n, _) = t { Some(n.as_str()) } else { None }).collect();
        assert!(cards.contains(&"Marco"));
        assert!(cards.contains(&"Meruem"));
        let none = desc_tokens(&data, "Marcomental no es una carta.");
        assert!(!none.iter().any(|t| matches!(t, DescToken::Card(..))));
    }
    #[test]
    fn ability_kind_uses_effect_category() {
        let data = GameData::load();
        assert_eq!(ability_kind(&data, "crush-below"), AbilityKind::Attack);
        assert_eq!(ability_kind(&data, "law-swap"), AbilityKind::Control);
        assert_eq!(ability_kind(&data, "protect-choice"), AbilityKind::Defense);
        assert_eq!(ability_kind(&data, "invoke-random"), AbilityKind::Summon);
        assert_eq!(ability_kind(&data, "steal-mana"), AbilityKind::Special);
        assert_eq!(ability_kind(&data, "no-existe"), AbilityKind::Special);
        for ab in data.abilities.values() {
            assert!(data.effect_info.get(&ab.effect).and_then(|i| i.category.as_deref()).is_some(), "sin categoría: {}", ab.effect);
        }
    }

    #[test]
    fn mandatory_targeting_marks_shinji_shield_choice() {
        assert!(mandatory_targeting("shield-ally-choice"));
        assert!(!mandatory_targeting("protect-choice"));
        assert!(!mandatory_targeting("delete-random-rival"));
    }

}

#[cfg(test)]
mod kaguya_alias_tests {
    use super::*;

    #[test]
    fn desc_tokens_links_short_names_kaguya_and_miyuki() {
        let data = GameData::load();
        let tokens = desc_tokens(&data, "Miyuki se une a tu equipo; Kaguya está en juego. Shirogane es ambiguo.");
        let cards: Vec<(String, usize)> = tokens.into_iter().filter_map(|t| match t {
            DescToken::Card(name, idx) => Some((name, idx)),
            _ => None,
        }).collect();
        assert!(cards.iter().any(|(n, i)| n == "Miyuki" && data.characters[*i].id_string() == "121101"), "Miyuki linkeada: {cards:?}");
        assert!(cards.iter().any(|(n, i)| n == "Kaguya" && data.characters[*i].id_string() == "120649"), "Kaguya linkeada: {cards:?}");
        assert!(!cards.iter().any(|(n, _)| n.eq_ignore_ascii_case("Shirogane")), "Shirogane ambiguo no debe linkear: {cards:?}");
    }
}
