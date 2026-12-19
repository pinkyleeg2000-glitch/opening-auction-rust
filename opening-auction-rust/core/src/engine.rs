//! Núcleo del motor de habilidades — port de las partes genéricas de
//! `app.js` (resolución de habilidades, estrellas, daño y coste).
//! Los casos concretos por efecto (targeting, invocaciones, aura de
//! Shikamaru, copia de Chrollo…) se portan por tandas en pasos siguientes;
//! aquí solo vive la lógica compartida que usan todos.

use crate::state::{stars_for_index, Game, InvokedCard, RoundResult};
use crate::{AbilityDef, CardData, GameData};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub mod id {
    pub const SAKURA: &str = "mal-145";
    pub const MIHAWK: &str = "mal-2064";
    pub const KOMUGI: &str = "mal-14313";
    pub const AKI: &str = "137081";
    pub const MEGUMI: &str = "126635";
    pub const SANJI: &str = "305";
    pub const NARUTO: &str = "17";
    pub const ZORO: &str = "62";
    pub const MERUEM: &str = "23277";
    pub const CHROLLO: &str = "58";
    pub const KURAPIKA: &str = "28";
    pub const KAGUYA: &str = "120649";
    pub const MIYUKI: &str = "121101";
    pub const KENPACHI: &str = "909";
    pub const INUYASHA: &str = "mal-1353";
}

pub const MANUAL_EFFECTS: &[&str] = &[
    "coin-toss", "law-swap", "swap-one-anime", "transform-own", "delete-cheapest-rival",
    "delete-random-rival", "peek-next", "reroll-current", "protect-choice", "discard-delete-rival",
    "extend-slots", "explosion-both", "poison-rival-card", "protect-all-destroy-self",
    "coin-steal-money", "pay5-delete-any", "revive-own-destroyed", "steal-up-to-3-stars",
    "send-last-won", "alluka-trade-revive", "switch-team-self", "equalize-ally-points",
    "manual-dice-money", "copy-ability", "move-up-to-3-stars", "minus-two-enemies", "renji-roar",
    "pay5-invoke-ally", "split-money", "expand-team-slot", "divide-stars", "invoke-pikachu",
    "purge-invoked", "steal-mana", "silence-rival", "bankai", "retumbar", "geass-transfer",
    "invoke-puck", "steal-3-stars", "unprotect", "invoke-sukuna", "crush-below", "psychic-destroy-weaker",
    "demon-hunt", "flame-alchemy", "beerus-hakai",
    "buu-cookie", "death-note", "pochita-bite", "transform-five", "saitama-punch",
    "steal-one-star-men", "koro-teach", "galaxy-impact", "kamusari", "marco-heal", "final-flash",
    "protect-buff", "garou-hunt", "titan-form", "odokawa-discard", "askeladd-double",
    "karma-sting", "hancock-stone", "kuroko-discount", "netero-sacrifice", "rem-silence",
    "dazai-sacrifice", "bakugou-dice", "karasuma-drill", "ulquiorra-peek", "nobara-sting",
    "yumeko-roll", "chrollo-copy", "social-pressure", "star-platinum", "anti-magic", "magic-donut",
    "cavalry-charge", "win-current-auction",
    "self-taunt", "poison-strike", "taunt-burn-random", "burn-one", "burn-all-enemies",
    "fire-strike", "poison-one", "invoke-random-females", "clean-one-destroyed",
    "clean-destroyed", "newgate-quake", "switch-team-enemy", "double-stars", "roll-stars-shield",
    "bless-lowest-ally", "rival-damage", "destroy-planet",
];

pub const BID_EFFECTS: &[&str] = &[
    "peek-next", "reroll-current", "extend-slots", "discard-nanami", "ulquiorra-peek", "win-current-auction",
];

/// Equivale a `canUseAbilityNow` de app.js: qué efectos puede activar `pid` ahora.
pub fn can_use_ability_now(game: &Game, state: &AbilityState, pid: usize, effect: &str) -> bool {
    if pid > 1 {
        return false;
    }
    if MANUAL_EFFECTS.contains(&effect) && state.silenced[pid] {
        return false;
    }
    if game.finished {
        return state.turn_active == pid;
    }
    let resolved = game.results.get(game.index).map(crate::state::is_resolved).unwrap_or(false);
    if !resolved {
        return BID_EFFECTS.contains(&effect);
    }
    state.turn_active == pid
}

/// Efectos dirigidos que golpean las estrellas del objetivo: el escudo no
/// bloquea la elección, lo consume `damage_card_stars` (absorbe el golpe y da
/// su +★). Los efectos dirigidos que no hacen daño siguen bloqueados.
pub const STAR_DAMAGE_EFFECTS: &[&str] = &[
    "bakugou-dice", "beerus-hakai", "buu-cookie", "demon-hunt", "divide-stars",
    "final-flash", "garou-hunt", "karma-sting", "kamusari",
    "minus-two-enemies", "odokawa-discard", "pochita-bite", "poison-rival-card",
    "psychic-destroy-weaker", "renji-roar", "steal-3-stars", "rival-damage",
];

pub const PASSIVE_EFFECTS: &[&str] = &[
    "conditional-double-sakura", "conditional-double-mihawk", "conditional-triple-komugi",
    "conditional-plus1-no-kurapika", "conditional-double-chrollo", "combo-five",
    "dynamic-stars-sanji", "untargetable", "rival-even-bids", "immortal", "income-per-round-end",
    "rent-per-round", "kaguya-five-stars", "point-per-round-end", "leftover-to-points",
    "chika-point", "saiyan-bonus", "zenitsu-bonus", "ai-per-incorporation", "comeback-bonus",
    "mikey-vengeance", "senku-mana-round", "izuku-coin", "exodia-pair", "mana-regen-turn",
    "guts-shield", "team-plus-one", "sukuna-aura", "satan-gold", "inuyasha-reflect",
    "nagisa-observer", "asuka-rich", "shikamaru-aura",
    "ally-stars-bonus", "titan-curiosity", "precision-shot", "max-mana-per-round",
    "no-death-aura", "emperor-eye", "emperor-time", "zona", "perfect-copy", "demon-blood",
];

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedAbility {
    pub effect: String,
    pub mana: Option<i64>,
    pub params: HashMap<String, i64>,
    pub label: Option<String>,
    pub desc: String,
    pub trigger: String,
    pub limit: String,
    pub ignores_protection: bool,
}

fn json_i64(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(|v| v.as_i64().or_else(|| v.as_bool().map(i64::from)))
}

fn clamp_param(def: i64, min: i64, max: i64, value: Option<i64>) -> i64 {
    value.map(|v| v.clamp(min, max)).unwrap_or(def)
}

/// Specs de parámetros del EFFECT_INFO de un efecto: (clave, defecto, mín., máx.).
fn param_specs(data: &GameData, effect: &str) -> Vec<(String, i64, i64, i64)> {
    let mut out = Vec::new();
    if let Some(info) = data.effect_info.get(effect) {
        for spec in &info.params {
            if let Some(arr) = spec.as_array() {
                let key = arr.first().and_then(|v| v.as_str()).unwrap_or("").to_string();
                let def = arr.get(2).and_then(|v| v.as_i64()).unwrap_or(0);
                let min = arr.get(3).and_then(|v| v.as_i64()).unwrap_or(i64::MIN);
                let max = arr.get(4).and_then(|v| v.as_i64()).unwrap_or(i64::MAX);
                out.push((key, def, min, max));
            }
        }
    }
    out
}

pub fn param_default(data: &GameData, effect: &str, key: &str, fallback: i64) -> i64 {
    param_specs(data, effect)
        .iter()
        .find(|(k, _, _, _)| k == key)
        .map(|(_, def, _, _)| *def)
        .unwrap_or(fallback)
}

pub fn resolve_ability_params(
    data: &GameData,
    effect: &str,
    stock_params: Option<&Value>,
    custom_params: Option<&Value>,
) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for (key, def, min, max) in param_specs(data, effect) {
        let stock_val = stock_params.and_then(|p| json_i64(p, &key));
        let after_stock = clamp_param(def, min, max, stock_val);
        let custom_val = custom_params.and_then(|p| json_i64(p, &key));
        out.insert(key, clamp_param(after_stock, min, max, custom_val));
    }
    out
}

/// Render de plantillas: primero segmentos `<clave=0>…</clave=0>` (solo si el
/// parámetro es 0), luego `<clave>…</clave>` (solo si es > 0) y por último
/// `{clave}` con el valor del parámetro.
pub fn render_desc_template(template: &str, params: &HashMap<String, i64>) -> String {
    let zero_pass = regex_replace_segments(template, params, true);
    let gt_pass = regex_replace_segments(&zero_pass, params, false);
    let mut out = gt_pass;
    for (key, value) in params {
        out = out.replace(&format!("{{{key}}}"), &value.to_string());
    }
    out
}

fn regex_replace_segments(template: &str, params: &HashMap<String, i64>, zero: bool) -> String {
    // Sin regex externa: escaneo manual de `<clave…>…</clave…>`.
    let mut result = String::with_capacity(template.len());
    let mut rest = template;
    loop {
        let Some(open) = rest.find('<') else {
            result.push_str(rest);
            break;
        };
        let Some(close_bracket) = rest[open..].find('>') else {
            result.push_str(rest);
            break;
        };
        let tag = &rest[open + 1..open + close_bracket];
        let (key, is_zero_tag) = if let Some(stripped) = tag.strip_suffix("=0") {
            (stripped, true)
        } else {
            (tag, false)
        };
        if key.is_empty() || !key.chars().all(|c| c.is_alphanumeric() || c == '_') {
            result.push_str(&rest[..=open]);
            rest = &rest[open + 1..];
            continue;
        }
        let closing = if is_zero_tag { format!("</{key}=0>") } else { format!("</{key}>") };
        let inner_start = open + close_bracket + 1;
        let Some(end) = rest[inner_start..].find(&closing) else {
            result.push_str(rest);
            break;
        };
        if zero != is_zero_tag {
            // Esta pasada no procesa este tipo de segmento: copiarlo intacto
            // para que lo resuelva la otra pasada.
            result.push_str(&rest[..inner_start + end + closing.len()]);
            rest = &rest[inner_start + end + closing.len()..];
            continue;
        }
        let show = if zero {
            params.get(key).copied().unwrap_or(1) == 0
        } else {
            params.get(key).copied().unwrap_or(0) > 0
        };
        result.push_str(&rest[..open]);
        if show {
            result.push_str(&rest[inner_start..inner_start + end]);
        }
        rest = &rest[inner_start + end + closing.len()..];
    }
    result
}

pub fn kw_text(ability: &ResolvedAbility) -> String {
    let trigger_label = match ability.trigger.as_str() {
        "onBuy" => Some("Al comprar"),
        "onInvoke" => Some("Al invocarlo"),
        "onBuyOrInvoke" => Some("Al comprar o invocarlo"),
        "onRoundEnd" => Some("Fin de puja"),
        "duringBid" => Some("Durante una puja"),
        "endOfGame" => Some("Final de partida"),
        "onTurnEnd" => Some("Fin de turno"),
        "manual" => Some("Cuando quieras"),
        "passive" => Some("Pasiva"),
        _ => None,
    };
    let limit_label = match ability.limit.as_str() {
        "oncePerGame" => Some("1×/partida"),
        "oncePerRound" => Some("1×/ronda"),
        _ => None,
    };
    let parts: Vec<&str> = vec![
        trigger_label,
        limit_label,
        if ability.ignores_protection { Some("Ignora protección") } else { None },
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" [{}]", parts.join(" · "))
    }
}

/// Render de la descripción con nombres resueltos: {partner} sale del
/// partnerId del parámetro (Hori/Miyamura), no del valor numérico.
fn desc_with_partner(data: &GameData, template: &str, params: &HashMap<String, i64>) -> String {
    let mut t = template.to_string();
    if let Some(pid) = params.get("partnerId") {
        if let Some(card) = data.characters.iter().find(|c| c.id_string() == pid.to_string()) {
            t = t.replace("{partner}", &card.name);
        }
    }
    render_desc_template(&t, params)
}

pub fn resolve_ability_id(
    data: &GameData,
    card_id: &str,
    custom: Option<&AbilityDef>,
) -> Option<ResolvedAbility> {
    let custom = custom.or_else(|| data.baked_abilities.get(card_id));
    let stock = data.abilities.get(card_id);
    let base: &AbilityDef = match custom {
        Some(c) if !c.effect.is_empty() => c,
        _ => stock?,
    };
    let params = resolve_ability_params(
        data,
        &base.effect,
        stock.and_then(|s| s.params.as_ref()),
        custom.and_then(|c| c.params.as_ref()),
    );
    let info = data.effect_info.get(&base.effect);
    let desc = if let Some(c) = custom {
        if let Some(d) = &c.desc {
            desc_with_partner(data, d, &params)
        } else if let Some(d) = info.and_then(|i| i.desc.as_deref()) {
            desc_with_partner(data, d, &params)
        } else {
            base.desc.clone().unwrap_or_default()
        }
    } else if let Some(d) = info.and_then(|i| i.desc.as_deref()) {
        desc_with_partner(data, d, &params)
    } else {
        base.desc.clone().unwrap_or_default()
    };
    let mana_suffix = match base.mana {
        None => " (Sin coste de maná)",
        Some(m) => {
            let v = m.max(0);
            return Some(finish_ability(data, base, params, format!("{desc} (Cuesta {v} ◆)")));
        }
    };
    Some(finish_ability(data, base, params, format!("{desc}{mana_suffix}")))
}

fn finish_ability(
    data: &GameData,
    base: &AbilityDef,
    params: HashMap<String, i64>,
    desc: String,
) -> ResolvedAbility {
    let kw = data.keyword_defaults.get(&base.effect);
    let trigger = base
        .trigger
        .clone()
        .or_else(|| kw.and_then(|k| k.trigger.clone()))
        .unwrap_or_else(|| {
            if MANUAL_EFFECTS.contains(&base.effect.as_str()) {
                "manual".to_string()
            } else if PASSIVE_EFFECTS.contains(&base.effect.as_str()) {
                "passive".to_string()
            } else {
                "onBuy".to_string()
            }
        });
    let limit = base
        .limit
        .clone()
        .or_else(|| kw.and_then(|k| k.limit.clone()))
        .unwrap_or_else(|| "unlimited".to_string());
    let ignores_protection = kw.map(|k| k.ignores_protection).unwrap_or(false);
    ResolvedAbility {
        effect: base.effect.clone(),
        mana: base.mana,
        params,
        label: base.label.clone(),
        desc,
        trigger,
        limit,
        ignores_protection,
    }
}

pub fn ability_for(data: &GameData, entry: &CardData, custom: Option<&AbilityDef>) -> Option<ResolvedAbility> {
    resolve_ability_id(data, &entry.id_string(), custom)
}

pub fn param_of(data: &GameData, ability: &ResolvedAbility, key: &str) -> Option<i64> {
    if let Some(v) = ability.params.get(key) {
        return Some(*v);
    }
    param_specs(data, &ability.effect)
        .into_iter()
        .find(|(k, _, _, _)| k == key)
        .map(|(_, def, _, _)| def)
}

pub fn param_for_entry(data: &GameData, entry: &CardData, key: &str) -> Option<i64> {
    ability_for(data, entry, None).and_then(|a| param_of(data, &a, key))
}

pub fn param_for_id(data: &GameData, card_id: &str, effect: &str, key: &str) -> Option<i64> {
    if let Some(ability) = resolve_ability_id(data, card_id, None) {
        if ability.effect == effect {
            if let Some(v) = param_of(data, &ability, key) {
                return Some(v);
            }
        }
    }
    Some(param_default(data, effect, key, 0)).filter(|_| data.effect_info.contains_key(effect))
}

pub fn has_effect(data: &GameData, entry: &CardData, effect: &str) -> bool {
    ability_for(data, entry, None).map(|a| a.effect == effect).unwrap_or(false)
}

pub fn is_immortal(data: &GameData, entry: &CardData, result: &RoundResult) -> bool {
    has_effect(data, entry, "immortal") || result.copied_passive.as_deref() == Some("immortal")
}

pub fn is_untargetable(data: &GameData, entry: &CardData, result: &RoundResult) -> bool {
    has_effect(data, entry, "untargetable") || result.copied_passive.as_deref() == Some("untargetable")
}

pub fn is_marco(data: &GameData, entry: &CardData) -> bool {
    has_effect(data, entry, "marco-heal")
}

pub fn base_stars(data: &GameData, entry: &CardData) -> i64 {
    if let Some(custom) = data.base_stars(&entry.id_string()) {
        if (1..=5).contains(&custom) {
            return custom;
        }
    }
    if entry.id_string() == id::SANJI {
        return 5;
    }
    if entry.id_string() == "309" {
        return 2;
    }
    match data.characters.iter().position(|c| c.id_string() == entry.id_string()) {
        Some(idx) => stars_for_index(idx as i64),
        None => stars_for_index(0),
    }
}

#[derive(Debug, Clone)]
pub struct CollectionEntry {
    pub index: Option<usize>,
    pub opening: CardData,
    pub result: RoundResult,
}

pub fn collection_entries(game: &Game, pid: usize) -> Vec<CollectionEntry> {
    let mut out = Vec::new();
    for (i, result) in game.results.iter().enumerate() {
        if result.winner == Some(pid) {
            if let Some(opening) = game.openings.get(i) {
                out.push(CollectionEntry {
                    index: Some(i),
                    opening: opening.clone(),
                    result: result.clone(),
                });
            }
        }
    }
    for inv in &game.invoked[pid] {
        out.push(CollectionEntry {
            index: None,
            opening: inv.card.clone(),
            result: RoundResult {
                price: Some(0),
                unsold: false,
                invoked: true,
                bonus_points: inv.bonus_points,
                stars: inv.stars,
                star_delta: inv.star_delta,
                shield: inv.shield,
                destroyed: inv.destroyed,
                destroyed_owner: if inv.destroyed { Some(pid) } else { None },
                taunt: inv.taunt,
                poisoned: inv.poisoned,
                burn_turns: inv.burn_turns,
                ..Default::default()
            },
        });
    }
    out
}

pub fn collection_ids(game: &Game, pid: usize) -> HashSet<String> {
    collection_entries(game, pid)
        .into_iter()
        .filter(|e| !e.result.destroyed)
        .map(|e| e.opening.id_string())
        .collect()
}

// JS rivalEvenRestricted: el rival tiene a Itachi (14) en su colección.
pub fn rival_even_restricted(_data: &GameData, game: &Game, pid: usize) -> bool {
    collection_ids(game, 1 - pid).contains("14")
}

// JS evenBidFor: puja del rival de Itachi forzada a par, entre minBid y el cap par del saldo.
pub fn even_bid_for(data: &GameData, _game: &Game, _pid: usize, value: i64, saldo: i64) -> i64 {
    let min_bid_raw = param_for_id(data, "14", "rival-even-bids", "minBid").unwrap_or(0);
    let min_bid = if min_bid_raw == 0 { 2 } else { min_bid_raw };
    let cap = (saldo.max(0) / 2) * 2;
    let mut r = value.max(min_bid);
    if r % 2 != 0 {
        r += 1;
    }
    r.min(cap)
}

fn women_count(game: &Game, pid: usize) -> i64 {
    collection_entries(game, pid)
        .into_iter()
        .filter(|e| e.opening.gender == "Female")
        .count() as i64
}

fn copied_param(data: &GameData, result: &RoundResult, key: &str, fallback: i64) -> i64 {
    if let Some(passive) = &result.copied_passive {
        if let Some(params) = &result.copied_params {
            if let Some(v) = params.get(key) {
                return *v;
            }
        }
        return param_default(data, passive, key, fallback);
    }
    fallback
}

pub fn is_sanji_card(data: &GameData, entry: &CardData, result: &RoundResult) -> bool {
    entry.id_string() == id::SANJI
        || result.copied_passive.as_deref() == Some("dynamic-stars-sanji")
        || has_effect(data, entry, "dynamic-stars-sanji")
}

pub fn sanji_formula(data: &GameData, game: &Game, pid: usize, result: &RoundResult) -> i64 {
    let min_stars = copied_param(data, result, "minStars", 1);
    let base = copied_param(data, result, "baseStars", 5);
    let base = if base == 0 { 5 } else { base };
    let per_ally = copied_param(data, result, "perAllyWoman", 1);
    let per_rival = copied_param(data, result, "perRivalWoman", 1);
    let value = base + per_ally * women_count(game, pid) - per_rival * women_count(game, 1 - pid);
    value.max(if min_stars == 0 { 1 } else { min_stars })
}

pub fn win_stars_value(
    data: &GameData,
    game: Option<&Game>,
    entry: &CardData,
    pid: usize,
    result: Option<&RoundResult>,
) -> i64 {
    let mut stars = base_stars(data, entry) as f64;
    let mut mult = 1.0f64;
    let mut plus = 0.0f64;
    if let Some(r) = result {
        if r.double_points {
            mult = r.double_mult.map(|v| v as f64).unwrap_or_else(|| param_default(data, "double-points-next", "mult", 2) as f64);
        }
    }
    let own_ids: HashSet<String> = game.map(|g| collection_ids(g, pid)).unwrap_or_default();
    let rival_ids: HashSet<String> = game.map(|g| collection_ids(g, 1 - pid)).unwrap_or_default();
    let has_own = |card_id: &str| own_ids.contains(card_id);
    let has_rival = |card_id: &str| rival_ids.contains(card_id);

    if let Some(r) = result {
        if is_sanji_card(data, entry, r) {
            if let Some(g) = game {
                stars = sanji_formula(data, g, pid, r) as f64;
            }
        }
    }

    if (entry.id_string() == id::AKI || entry.id_string() == id::MEGUMI) && has_effect(data, entry, "combo-five") && has_own(id::AKI) && has_own(id::MEGUMI) {
        stars += param_for_id(data, &entry.id_string(), "combo-five", "bonus").unwrap_or(3) as f64;
    }

    let coin_result: Option<&RoundResult> = match result {
        Some(r) => Some(r),
        None => game.and_then(|g| g.results.get(g.index)),
    };
    if entry.id_string() == id::KENPACHI {
        if let Some(cr) = coin_result {
            if cr.kenpachi_coin_heads {
                stars = 5.0;
            }
        }
    }

    if entry.id_string() == id::NARUTO && has_own(id::SAKURA) {
        mult *= param_for_id(data, id::NARUTO, "conditional-double-sakura", "mult").unwrap_or(2) as f64;
    }
    if entry.id_string() == id::MERUEM && has_own(id::KOMUGI) {
        mult *= param_for_id(data, id::MERUEM, "conditional-triple-komugi", "mult").unwrap_or(3) as f64;
    }
    if entry.id_string() == id::ZORO && has_rival(id::MIHAWK) {
        mult *= param_for_id(data, id::ZORO, "conditional-double-mihawk", "mult").unwrap_or(2) as f64;
    }
    if entry.id_string() == id::KURAPIKA && has_rival(id::CHROLLO) {
        mult *= param_for_id(data, id::KURAPIKA, "conditional-double-chrollo", "mult").unwrap_or(2) as f64;
    }
    if entry.id_string() == id::CHROLLO && !has_rival(id::KURAPIKA) {
        plus += param_for_id(data, id::CHROLLO, "conditional-plus1-no-kurapika", "points").unwrap_or(1) as f64;
    }

    if let Some(r) = result {
        if let Some(passive) = &r.copied_passive {
            match passive.as_str() {
                "conditional-double-sakura" => {
                    if has_own(id::SAKURA) {
                        mult *= copied_param(data, r, "mult", 2) as f64;
                    }
                }
                "conditional-double-mihawk" => {
                    if has_rival(id::MIHAWK) {
                        mult *= copied_param(data, r, "mult", 2) as f64;
                    }
                }
                "conditional-triple-komugi" => {
                    if has_own(id::KOMUGI) {
                        mult *= copied_param(data, r, "mult", 3) as f64;
                    }
                }
                "conditional-plus1-no-kurapika" => {
                    if !has_rival(id::KURAPIKA) {
                        plus += copied_param(data, r, "points", 1) as f64;
                    }
                }
                "conditional-double-chrollo" => {
                    if has_rival(id::CHROLLO) {
                        mult *= copied_param(data, r, "mult", 2) as f64;
                    }
                }
                "combo-five" => {
                    if has_own(id::AKI) && has_own(id::MEGUMI) {
                        stars += copied_param(data, r, "bonus", 3) as f64;
                    }
                }
                "kaguya-five-stars" => {
                    if let Some(g) = game {
                        if collection_ids(g, 0).contains(id::KAGUYA) || collection_ids(g, 1).contains(id::KAGUYA) {
                            stars = copied_param(data, r, "stars", 5) as f64;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    ((stars * mult + plus).round() as i64).max(0)
}

pub fn ensure_card_stars(
    data: &GameData,
    game: Option<&Game>,
    entry: &CardData,
    pid: usize,
    result: &mut RoundResult,
) {
    if result.stars.is_some() {
        return;
    }
    result.stars = Some(match result.hp {
        Some(hp) => hp,
        None => win_stars_value(data, game, entry, pid, Some(result)),
    });
    result.hp = None;
}

pub fn copied_live_bonus(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &RoundResult) -> i64 {
    let Some(passive) = &result.copied_passive else {
        return 0;
    };
    match passive.as_str() {
        "zenitsu-bonus" => {
            let rival_max = crate::state::items_for(game, 1 - pid)
                .iter()
                .map(|item| item_opening_price(game, item))
                .max()
                .unwrap_or(0);
            if rival_max > result.price.unwrap_or(0) {
                copied_param(data, result, "points", 5)
            } else {
                0
            }
            .max(0)
            .min({
                let _ = entry;
                copied_param(data, result, "points", 5)
            })
        }
        "ai-per-incorporation" => {
            let per_card = copied_param(data, result, "perCard", 1);
            per_card * (collection_ids(game, pid).len() as i64 - 1).max(0)
        }
        "mikey-vengeance" => {
            let max_bonus = copied_param(data, result, "maxBonus", 3);
            let per_destroyed = copied_param(data, result, "perDestroyed", 1);
            let destroyed_total = game.results.iter().filter(|r| r.destroyed).count() as i64;
            (per_destroyed * destroyed_total).min(max_bonus)
        }
        _ => 0,
    }
}

fn item_opening_price(game: &Game, item: &crate::state::ItemFor) -> i64 {
    game.results.get(item.index).and_then(|r| r.price).unwrap_or(0)
}

pub fn card_stars(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &mut RoundResult) -> i64 {
    ensure_card_stars(data, Some(game), entry, pid, result);
    if result.destroyed {
        return result.stars.unwrap_or(0).max(0);
    }
    let legacy = result.bonus_points;
    if is_sanji_card(data, entry, result) {
        return (sanji_formula(data, game, pid, result) + result.star_delta + legacy).max(0);
    }
    let mut value = result.stars.unwrap_or(0) + result.star_delta + legacy + copied_live_bonus(data, game, entry, pid, result);
    if has_effect(data, entry, "kaguya-five-stars")
        && (collection_ids(game, 0).contains(id::KAGUYA) || collection_ids(game, 1).contains(id::KAGUYA))
    {
        let five = param_for_id(data, id::MIYUKI, "kaguya-five-stars", "stars").filter(|v| *v != 0).unwrap_or(5);
        value = value.max(five + result.star_delta + legacy);
    }
    (value + dynamic_passive_stars(data, game, entry, pid, result)).max(0)
}

thread_local! {
    // Corta la recursión Hange -> Hange al recalcular estrellas vivas.
    static TITAN_SCANNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Pasivas dinámicas: se recalculan en cada consulta, nunca se escriben en result.stars.
fn dynamic_passive_stars(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &RoundResult) -> i64 {
    let mut bonus = 0;
    let asuka_effect = has_effect(data, entry, "asuka-rich") || result.copied_passive.as_deref() == Some("asuka-rich");
    if asuka_effect {
        // Vive y su precio es estrictamente el mayor de las cartas vivas (sin empates).
        let price = result.price.unwrap_or(0);
        let strictly = game.results.iter().enumerate().all(|(i, r)| {
            r.winner.is_none()
                || r.destroyed
                || game.openings.get(i).map(|o| o.id_string() == entry.id_string()).unwrap_or(false)
                || r.price.unwrap_or(0) < price
        });
        if strictly {
            bonus += asuka_effect_points(data, entry, result);
        }
    }
    if has_effect(data, entry, "ally-stars-bonus") {
        if let Some(partner) = param_for_entry(data, entry, "partnerId") {
            if collection_ids(game, pid).contains(&partner.to_string()) {
                bonus += param_for_entry(data, entry, "bonus").unwrap_or(5);
            }
        }
    }
    if has_effect(data, entry, "titan-curiosity") && !TITAN_SCANNING.with(|c| c.get()) {
        let threshold = param_for_entry(data, entry, "thresholdStars").unwrap_or(10);
        let extra = param_for_entry(data, entry, "bonus").unwrap_or(5);
        TITAN_SCANNING.with(|c| c.set(true));
        let any = (0..2).any(|owner| {
            collection_entries(game, owner).into_iter().any(|e| {
                if e.result.destroyed {
                    return false;
                }
                let mut r = e.result;
                card_stars(data, game, &e.opening, owner, &mut r) > threshold
            })
        });
        TITAN_SCANNING.with(|c| c.set(false));
        if any {
            bonus += extra;
        }
    }
    if has_effect(data, entry, "precision-shot") {
        let per = param_for_entry(data, entry, "bonusPer").unwrap_or(3);
        let anime = entry.anime.clone();
        if !anime.is_empty() {
            let count: i64 = (0..2)
                .map(|owner| collection_entries(game, owner).into_iter().filter(|e| !e.result.destroyed && e.opening.anime == anime).count() as i64)
                .sum();
            bonus += per * count;
        }
    }
    bonus
}

fn asuka_effect_points(data: &GameData, entry: &CardData, result: &RoundResult) -> i64 {
    if result.copied_passive.as_deref() == Some("asuka-rich") {
        result.copied_params.as_ref().and_then(|p| p.get("points").copied()).unwrap_or(12)
    } else {
        param_for_entry(data, entry, "points").unwrap_or_else(|| param_default(data, "asuka-rich", "points", 12))
    }
}

pub fn add_card_stars(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &mut RoundResult, delta: i64) {
    if delta == 0 {
        return;
    }
    if delta < 0 && is_marco(data, entry) {
        return;
    }
    ensure_card_stars(data, Some(game), entry, pid, result);
    if is_sanji_card(data, entry, result) {
        result.star_delta += delta;
    } else {
        result.stars = Some(result.stars.unwrap_or(0) + delta);
    }
}

// Anya (no-death-aura): pasiva global mientras esté viva en cualquier equipo.
fn no_death_aura_active(data: &GameData, game: &Game) -> bool {
    let in_team = game.results.iter().enumerate().any(|(i, r)| {
        r.winner.is_some()
            && !r.destroyed
            && game.openings.get(i).map(|o| has_effect(data, o, "no-death-aura") || r.copied_passive.as_deref() == Some("no-death-aura")).unwrap_or(false)
    });
    in_team || game.invoked.iter().any(|list| list.iter().any(|inv| !inv.destroyed && has_effect(data, &inv.card, "no-death-aura")))
}

// La carta que llegaría a 0★ se queda a 1★; true si intercepta la muerte.
fn anya_blocks_death(data: &GameData, game: &mut Game, index: usize) -> bool {
    if !no_death_aura_active(data, game) {
        return false;
    }
    let Some(owner) = game.results[index].winner else { return false };
    let entry = game.openings[index].clone();
    let mut r = game.results[index].clone();
    let now = card_stars(data, game, &entry, owner, &mut r);
    if now != 1 {
        add_card_stars(data, game, &entry, owner, &mut r, 1 - now);
        game.results[index] = r;
    }
    true
}

// Nezuko (demon-blood): una carta muere → +6★ y escudo a un aliado vivo (1 tirada).
fn nezuko_on_death(data: &GameData, game: &mut Game, rng: &mut dyn FnMut() -> f64) {
    for pid in 0..2 {
        let nezuko = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "demon-blood")).unwrap_or(false)
        }).map(|(i, _)| i);
        let Some(ni) = nezuko else { continue };
        let entry = game.openings[ni].clone();
        let gain = param_for_entry(data, &entry, "stars").unwrap_or(6);
        let mut r = game.results[ni].clone();
        add_card_stars(data, game, &entry, pid, &mut r, gain);
        game.results[ni] = r;
        let pool: Vec<usize> = game.results.iter().enumerate().filter(|(_, r)| r.winner == Some(pid) && !r.destroyed).map(|(i, _)| i).collect();
        if !pool.is_empty() {
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            game.results[pick].shield = true;
        }
    }
}

// Punto único de destrucción de invocadas: Anya deja a 1★ y Nezuko reacciona.
fn destroy_invoked(data: &GameData, game: &mut Game, owner: usize, idx: usize, stars_now: Option<i64>, rng: &mut dyn FnMut() -> f64) -> bool {
    let entry = match game.invoked.get(owner).and_then(|l| l.get(idx)) {
        Some(e) => e.clone(),
        None => return false,
    };
    if entry.destroyed {
        return false;
    }
    if is_immortal(data, &entry.card, &RoundResult::default()) {
        return false; // la inmortalidad nunca se destruye
    }
    if no_death_aura_active(data, game) {
        let inv = &mut game.invoked[owner][idx];
        inv.stars = Some(1);
        inv.star_delta = 0;
        inv.bonus_points = 0;
        return false;
    }
    if let Some(s) = stars_now {
        game.invoked[owner][idx].stars = Some(s);
    }
    game.invoked[owner][idx].destroyed = true;
    nezuko_on_death(data, game, rng);
    true
}

// Entrada de una invocada: si «Zona» de Aomine está pendiente para ese equipo,
// la carta entra con la mitad de sus estrellas finales (mínimo 1).
fn push_invoked(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, card: CardData) -> usize {
    game.invoked[pid].push(InvokedCard { flags: Default::default(), card, stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
    let idx = game.invoked[pid].len() - 1;
    if !state.zona_pending[pid] {
        return idx;
    }
    state.zona_pending[pid] = false;
    let inv = game.invoked[pid][idx].clone();
    let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
    let now = card_stars(data, game, &inv.card, pid, &mut pseudo);
    let half = (now / 2).max(1);
    if half < now {
        if is_sanji_card(data, &inv.card, &pseudo) {
            game.invoked[pid][idx].star_delta += half - now;
        } else {
            let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, pid, Some(&pseudo)));
            game.invoked[pid][idx].stars = Some(base + half - now);
        }
    }
    log_hist(state, HistoryEntry { typ: "zona-half".to_string(), pid: Some(pid), round: game.index as i64 + 1, name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), amount: Some(half), ..Default::default() });
    idx
}

fn apply_zona_on_won(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, index: usize) {
    if !state.zona_pending[pid] {
        return;
    }
    let entry = game.openings[index].clone();
    if game.results[index].winner != Some(pid) || game.results[index].destroyed {
        return;
    }
    state.zona_pending[pid] = false;
    let mut r = game.results[index].clone();
    let now = card_stars(data, game, &entry, pid, &mut r);
    let half = (now / 2).max(1);
    if half < now {
        add_card_stars(data, game, &entry, pid, &mut r, half - now);
        game.results[index] = r;
    }
    log_hist(state, HistoryEntry { typ: "zona-half".to_string(), pid: Some(pid), round: index as i64 + 1, name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), amount: Some(half), ..Default::default() });
}

pub fn clear_won_result(data: &GameData, game: &mut Game, index: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    if index >= game.results.len() {
        return false;
    }
    if game.openings.get(index).map(|o| is_immortal(data, o, &game.results[index])).unwrap_or(false) {
        return false;
    }
    if anya_blocks_death(data, game, index) {
        return false;
    }
    let was_alive = game.results[index].winner.is_some();
    let was_moved_or_freed = game.results[index].slot_freed
        || game.results[index].moved_from.is_some()
        || game.results[index].stolen_makima;
    {
        let dying_owner = game.results[index].winner;
        let dying_id = game.openings.get(index).map(|o| o.id_string()).unwrap_or_default();
        if let Some(owner) = dying_owner {
            grant_on_card_destroyed(data, game, owner, rng);
            if dying_id == "1012" {
                restore_cookies(data, game, owner);
            }
        }
    }
    let (destroyed_owner, price, paid_by) = {
        let r = &game.results[index];
        (r.winner, r.price.unwrap_or(0), r.paid_by)
    };
    if let Some(owner) = destroyed_owner {
        if price > 0 {
            let payer = paid_by.unwrap_or(owner);
            if payer < 2 {
                game.money_bonus[payer] -= price;
            }
        }
    }
    let r = &mut game.results[index];
    r.destroyed_price = Some(price);
    r.destroyed_owner = destroyed_owner;
    r.destroyed = true;
    if was_moved_or_freed {
        r.slot_freed = true; // stolen/moved cards never occupy a slot, even dead
    }
    r.winner = None;
    r.price = None;
    r.unsold = true;
    r.bid = None;
    r.double_points = false;
    r.bonus_points = 0;
    r.stolen_makima = false;
    r.paid_by = None;
    r.moved_from = None;
    if was_alive {
        nezuko_on_death(data, game, rng);
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReflectSource {
    pub index: usize,
    pub reflecting: bool,
}

fn protected_card(protected_ids: &[Vec<String>], owner: usize, entry: &CardData, result: &RoundResult) -> bool {
    result.protected
        || protected_ids.get(owner).map(|v| v.iter().any(|x| x == &entry.id_string())).unwrap_or(false)
}

fn absorbs_directed(protected_ids: &[Vec<String>], owner: usize, entry: &CardData, result: &RoundResult) -> bool {
    result.shield || protected_card(protected_ids, owner, entry, result)
}

// Absorbe un golpe dirigido con escudo o protección: la protección no se gasta,
// el escudo sí, y el portador recibe su bono gain★. Devuelve true si absorbió.
fn absorb_directed_hit(data: &GameData, game: &mut Game, protected_ids: &[Vec<String>], index: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    if index >= game.results.len() || index >= game.openings.len() {
        return false;
    }
    let entry = game.openings[index].clone();
    let owner = match game.results[index].winner {
        Some(w) => w,
        None => return false,
    };
    let protected_now = protected_card(protected_ids, owner, &entry, &game.results[index]);
    let shielded = game.results[index].shield;
    if !protected_now && !shielded {
        return false;
    }
    let shield_broke = shielded && !protected_now;
    if shield_broke {
        game.results[index].shield = false;
    }
    let gain = param_for_entry(data, &entry, "gain")
        .unwrap_or(if has_effect(data, &entry, "kamusari") { 0 } else { 2 });
    game.pending_history.push(HistoryEntry {
        typ: if protected_now { "protected-shield".to_string() } else if gain > 0 { "guts-shield".to_string() } else { "shanks-shield".to_string() },
        pid: Some(owner),
        target_pid: Some(owner),
        round: game.index as i64 + 1,
        name: Some(entry.name.clone()),
        anime: Some(entry.anime.clone()),
        amount: Some(gain),
        ..Default::default()
    });
    let mut result = game.results[index].clone();
    add_card_stars(data, game, &entry, owner, &mut result, gain);
    game.results[index] = result;
    if shield_broke {
        trigger_shield_burst(data, game, protected_ids, owner, &entry, Some(index), rng);
    }
    true
}

// Misma absorción para una invocada (escudo en la entrada, protección en protected_ids).
fn absorb_invoked_hit(data: &GameData, game: &mut Game, protected_ids: &[Vec<String>], owner: usize, idx: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let inv = match game.invoked.get(owner).and_then(|v| v.get(idx)).cloned() {
        Some(i) => i,
        None => return false,
    };
    if inv.destroyed {
        return false;
    }
    let protected_now = protected_ids.get(owner).map(|v| v.contains(&inv.card.id_string())).unwrap_or(false);
    if !protected_now && !inv.shield {
        return false;
    }
    let shield_broke = inv.shield && !protected_now;
    if shield_broke {
        game.invoked[owner][idx].shield = false;
    }
    let gain = param_for_entry(data, &inv.card, "gain")
        .unwrap_or(if has_effect(data, &inv.card, "kamusari") { 0 } else { 2 });
    if gain != 0 {
        let inv_now = game.invoked[owner][idx].clone();
        let mut pseudo = RoundResult { invoked: true, stars: inv_now.stars, star_delta: inv_now.star_delta, bonus_points: inv_now.bonus_points, shield: inv_now.shield, ..Default::default() };
        if is_sanji_card(data, &inv_now.card, &pseudo) {
            game.invoked[owner][idx].star_delta += gain;
        } else {
            let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv_now.card, owner, Some(&pseudo)));
            game.invoked[owner][idx].stars = Some(base + gain);
        }
    }
    game.pending_history.push(HistoryEntry {
        typ: if protected_now { "protected-shield".to_string() } else if gain > 0 { "guts-shield".to_string() } else { "shanks-shield".to_string() },
        pid: Some(owner),
        target_pid: Some(owner),
        round: game.index as i64 + 1,
        name: Some(inv.card.name.clone()),
        anime: Some(inv.card.anime.clone()),
        amount: Some(gain),
        ..Default::default()
    });
    if shield_broke {
        trigger_shield_burst(data, game, protected_ids, owner, &inv.card, None, rng);
    }
    true
}

// Daño de estrellas a una invocada con las mismas reglas que damage_card_stars.
fn damage_invoked_stars(data: &GameData, game: &mut Game, protected_ids: &[Vec<String>], owner: usize, idx: usize, amount: i64, rng: &mut dyn FnMut() -> f64) -> bool {
    if amount == 0 {
        return false;
    }
    let first = match game.invoked.get(owner).and_then(|v| v.get(idx)).cloned() {
        Some(i) => i,
        None => return false,
    };
    if first.destroyed {
        return false;
    }
    if amount > 0 && is_marco(data, &first.card) {
        return false;
    }
    if amount > 0 {
        if absorb_invoked_hit(data, game, protected_ids, owner, idx, rng) {
            return false;
        }
        let cur = game.invoked[owner][idx].clone();
        if cur.destroyed {
            return false;
        }
        if is_immortal(data, &cur.card, &RoundResult::default()) {
            let now = invoked_stars_now(data, game, &cur, owner);
            if now > 1 {
                let dec = amount.min(now - 1);
                decrement_invoked_stars(data, game, owner, idx, dec);
            }
            return false;
        }
    }
    let cur = game.invoked[owner][idx].clone();
    if cur.destroyed {
        return false;
    }
    let stars_now = invoked_stars_now(data, game, &cur, owner);
    if stars_now - amount <= 0 {
        return destroy_invoked(data, game, owner, idx, Some(stars_now), rng);
    }
    decrement_invoked_stars(data, game, owner, idx, amount);
    false
}

// Byakuya (shield-burst): al perder el escudo estando viva, daña a un enemigo al azar.
fn trigger_shield_burst(data: &GameData, game: &mut Game, protected_ids: &[Vec<String>], owner: usize, source_entry: &CardData, source_index: Option<usize>, rng: &mut dyn FnMut() -> f64) {
    if !has_effect(data, source_entry, "shield-burst") {
        return;
    }
    let dmg = param_for_entry(data, source_entry, "damage").unwrap_or(4);
    let enemy = 1 - owner;
    let mut pool: Vec<TauntTarget> = Vec::new();
    for (i, r) in game.results.iter().enumerate() {
        if r.winner != Some(enemy) || r.destroyed { continue; }
        let Some(o) = game.openings.get(i) else { continue; };
        if is_untargetable(data, o, r) || is_marco(data, o) { continue; }
        pool.push(TauntTarget::Slot(i));
    }
    for (j, inv) in game.invoked[enemy].iter().enumerate() {
        if inv.destroyed || is_untargetable(data, &inv.card, &RoundResult::default()) || is_marco(data, &inv.card) { continue; }
        pool.push(TauntTarget::Invoked(j));
    }
    if pool.is_empty() {
        return;
    }
    let pick_idx = ((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1);
    let pick = pool[pick_idx];
    let (target_name, destroyed) = match pick {
        TauntTarget::Slot(i) => {
            let name = game.openings.get(i).map(|o| o.name.clone()).unwrap_or_default();
            let src = source_index.map(|si| ReflectSource { index: si, reflecting: false });
            (name, damage_card_stars(data, game, protected_ids, i, dmg, false, src, rng))
        }
        TauntTarget::Invoked(j) => {
            let name = game.invoked.get(enemy).and_then(|v| v.get(j)).map(|inv| inv.card.name.clone()).unwrap_or_default();
            (name, damage_invoked_stars(data, game, protected_ids, enemy, j, dmg, rng))
        }
    };
    let label = ability_for(data, source_entry, None).and_then(|a| a.label);
    game.pending_history.push(HistoryEntry {
        typ: "shield-burst".to_string(), pid: Some(owner), target_pid: Some(enemy),
        round: game.index as i64 + 1, label, name: Some(source_entry.name.clone()), anime: Some(source_entry.anime.clone()),
        second_name: Some(target_name), amount: Some(dmg), destroyed, effect: Some("shield-burst".to_string()), ..Default::default()
    });
}

pub fn damage_card_stars(
    data: &GameData,
    game: &mut Game,
    protected_ids: &[Vec<String>],
    index: usize,
    amount: i64,
    force: bool,
    source: Option<ReflectSource>,
    rng: &mut dyn FnMut() -> f64,
) -> bool {
    if index >= game.results.len() {
        return false;
    }
    let entry = match game.openings.get(index) {
        Some(e) => e.clone(),
        None => return false,
    };
    let owner = match game.results[index].winner {
        Some(w) => w,
        None => return false,
    };
    if game.results[index].destroyed || amount == 0 {
        return false;
    }
    if is_marco(data, &entry) && !force {
        return false;
    }
    if amount > 0 {
        if absorb_directed_hit(data, game, protected_ids, index, rng) {
            return false;
        }
        // Inmortal: nunca se destruye y sus estrellas no bajan de 1.
        if is_immortal(data, &entry, &game.results[index]) {
            let now = {
                let mut result = game.results[index].clone();
                card_stars(data, game, &entry, owner, &mut result)
            };
            if now > 1 {
                let mut result = game.results[index].clone();
                add_card_stars(data, game, &entry, owner, &mut result, -(amount.min(now - 1)));
                game.results[index] = result;
            }
            return false;
        }
    }
    let current = {
        let mut result = game.results[index].clone();
        card_stars(data, game, &entry, owner, &mut result)
    };
    if current - amount <= 0 {
        return clear_won_result(data, game, index, rng);
    }
    {
        let mut result = game.results[index].clone();
        add_card_stars(data, game, &entry, owner, &mut result, -amount);
        game.results[index] = result;
    }
    // Reflejo de Inuyasha: solo con fuente explícita (la capa de activación
    // la pasa; el fallback por targeting es cosa del motor de interacción).
    if let Some(src) = source {
        if !src.reflecting && src.index != index && src.index < game.results.len() {
            let is_inuyasha = has_effect(data, &entry, "inuyasha-reflect")
                || game.results[index].copied_passive.as_deref() == Some("inuyasha-reflect");
            if is_inuyasha {
                if let Some(src_owner) = game.results[src.index].winner {
                    let src_entry = game.openings[src.index].clone();
                    let src_result = game.results[src.index].clone();
                    if src_owner == 1 - owner && !src_result.destroyed {
                        let src_protected = protected_ids
                            .get(src_owner)
                            .map(|list| list.iter().any(|x| x == &src_entry.id_string()))
                            .unwrap_or(false)
                            || src_result.protected;
                        let mult = param_for_entry(data, &entry, "mult").unwrap_or_else(|| param_default(data, "inuyasha-reflect", "mult", 2));
                        if !src_protected {
                            damage_card_stars(
                                data,
                                game,
                                protected_ids,
                                src.index,
                                amount * mult,
                                false,
                                Some(ReflectSource { index: src.index, reflecting: true }),
                                rng,
                            );
                        }
                    }
                }
            }
        }
    }
    false
}

pub fn has_used_once(result: &RoundResult, effect: &str) -> bool {
    result.flags.get(&format!("once_{effect}")).copied().unwrap_or(0) != 0
}

pub fn mark_used_once(result: &mut RoundResult, effect: &str) {
    result.flags.insert(format!("once_{effect}"), 1);
}

pub fn has_used_round(result: &RoundResult, effect: &str, round: i64) -> bool {
    result.flags.get(&format!("round_{effect}")).copied() == Some(round)
}

pub fn mark_used_round(result: &mut RoundResult, effect: &str, round: i64) {
    result.flags.insert(format!("round_{effect}"), round);
}

pub fn ability_mana_cost(data: &GameData, entry: &CardData, result: Option<&RoundResult>) -> i64 {
    let ability = ability_for(data, entry, None);
    let stock_mana = data.abilities.get(&entry.id_string()).and_then(|a| a.mana);
    let raw = ability.as_ref().and_then(|a| a.mana).or(stock_mana);
    let mut cost = raw.map(|v| v.max(0)).unwrap_or(1);
    if let Some(ab) = &ability {
        if ab.effect == "bankai" {
            let uses = result.map(|r| r.bankai_uses).unwrap_or(0);
            let extra = param_of(data, ab, "extraMana").unwrap_or(1);
            cost += uses * extra;
        }
    }
    if let Some(r) = result {
        if r.kuroko_discount > 0 {
            cost = (cost - r.kuroko_discount).max(1);
        }
    }
    cost
}

// ---------- Capa de activación (paso 3, tanda 1) ----------

/// Busca el ítem fuente por id: primero en el equipo `pid`, luego en el rival.
/// Devuelve el índice en `results`. Con `alive_only` excluye destruidas.
pub fn ulquiorra_target_index(game: &Game, pid: usize) -> Option<usize> {
    game.openings.iter().position(|o| {
        o.id_string() == "1081"
            && game
                .results
                .get(game.openings.iter().position(|x| std::ptr::eq(x, o)).unwrap_or(usize::MAX))
                .map(|r| r.winner == Some(pid))
                .unwrap_or(false)
    }).map(|idx| idx + 1)
}

pub fn find_source_item(game: &Game, pid: usize, id: &str, alive_only: bool) -> Option<usize> {
    if id.is_empty() {
        return None;
    }
    for owner in [pid, 1 - pid] {
        for (idx, r) in game.results.iter().enumerate() {
            if r.winner == Some(owner)
                && (!alive_only || !r.destroyed)
                && game.openings.get(idx).map(|o| o.id_string() == id).unwrap_or(false)
            {
                return Some(idx);
            }
        }
    }
    None
}

pub fn is_shikamaru_blocked(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &RoundResult) -> bool {
    if entry.id_string() == "2007" {
        return false;
    }
    let holder = game
        .results
        .iter()
        .enumerate()
        .find(|(idx, r)| {
            r.winner == Some(1 - pid)
                && !r.destroyed
                && game
                    .openings
                    .get(*idx)
                    .map(|o| has_effect(data, o, "shikamaru-aura") || r.copied_passive.as_deref() == Some("shikamaru-aura"))
                    .unwrap_or(false)
        })
        .map(|(idx, _)| game.openings[idx].clone())
        .or_else(|| {
            game.invoked[1 - pid]
                .iter()
                .find(|inv| !inv.destroyed && has_effect(data, &inv.card, "shikamaru-aura"))
                .map(|inv| inv.card.clone())
        });
    let Some(holder) = holder else { return false };
    let max_stars = param_for_entry(data, &holder, "maxStars").unwrap_or_else(|| param_default(data, "shikamaru-aura", "maxStars", 2));
    let mut r = result.clone();
    card_stars(data, game, entry, pid, &mut r) <= max_stars
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PendingAbility {
    pub id: String,
    pub effect: String,
    pub label: String,
    pub desc: String,
    pub mana: Option<i64>,
    pub params: std::collections::HashMap<String, i64>,
    pub limit: String,
    pub trigger: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Targeting {
    pub pid: usize,
    pub effect: String,
    pub label: String,
    pub desc: String,
    pub source_id: Option<String>,
    pub phase: Option<String>,
    pub params: std::collections::HashMap<String, i64>,
    pub mana_cost: i64,
    pub first_index: Option<usize>,
    pub remaining: i64,
    pub picks: Vec<usize>,
}


#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_pid: Option<usize>,
    pub round: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ally_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sacrifice_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copied_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount0: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount1: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mult: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needed: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonus: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub euros: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_amount: Option<i64>,
    #[serde(default)]
    pub destroyed: bool,
    #[serde(default)]
    pub heads: bool,
    #[serde(default)]
    pub shield: bool,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub won: bool,
}

pub fn log_hist(state: &mut AbilityState, entry: HistoryEntry) {
    state.history.push(entry);
}

pub fn drain_pending_history(state: &mut AbilityState, game: &mut Game) {
    let pending = std::mem::take(&mut game.pending_history);
    state.history.extend(pending);
}

pub fn log_hist2(state: &mut AbilityState, game: &mut Game, entry: HistoryEntry) {
    drain_pending_history(state, game);
    state.history.push(entry);
}

// Opponent steals or forcibly moves a card away: old owner permanently loses
// one normal team slot; log it with the victim as pid and beneficiary targetPid.
fn record_slot_loss(
    state: &mut AbilityState,
    game: &mut Game,
    victim: usize,
    beneficiary: usize,
    entry: &CardData,
    round: i64,
    label: &str,
) {
    if victim >= 2 {
        return;
    }
    game.slot_loss[victim] = (game.slot_loss[victim] + 1).max(0);
    log_hist2(state, game, HistoryEntry {
        typ: "slot-loss".to_string(),
        pid: Some(victim),
        target_pid: Some(beneficiary),
        round,
        name: Some(entry.name.clone()),
        anime: Some(entry.anime.clone()),
        label: Some(label.to_string()),
        amount: Some(1),
        ..Default::default()
    });
}

// Espejo de discardNanami (app.js:2616-2633) sin la fase de turno de la UI:
// localiza la carta Nanami (133704) ganada por pid, la destruye y devuelve
// lo pagado a money_bonus. Devuelve el importe devuelto si la descartó.
pub fn discard_nanami(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> Option<i64> {
    // canUseAbilityNow: durante una puja sin resolver se permite a ambos;
    // en la fase de resultados solo al jugador con el turno.
    if !can_use_ability_now(game, state, pid, "discard-nanami") {
        return None;
    }
    let idx = (0..game.results.len()).find(|&i| {
        game.results[i].winner == Some(pid)
            && game.openings.get(i).is_some_and(|o| o.id_string() == "133704")
    })?;
    let entry = game.openings[idx].clone();
    let paid = game.results[idx].price.unwrap_or(0);
    let payer = game.results[idx].paid_by.unwrap_or(pid);
    if !clear_won_result(data, game, idx, rng) {
        return None;
    }
    if payer < 2 && paid > 0 {
        game.money_bonus[payer] += paid;
    }
    log_hist2(state, game, HistoryEntry {
        typ: "discard".to_string(), pid: Some(pid), round: idx as i64 + 1,
        name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), ..Default::default()
    });
    Some(paid)
}

// Moneda de Izuku al pasar turno (app.js:2679-2690): busca a Izuku Midoriya
// (89028) vivo en slot (no movido) o en invocadas de pid; cara = +1★.
pub fn pass_turn_izuku_coin(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    state.turn_passed[pid] = true;
    let slot_idx = (0..game.results.len()).find(|&i| {
        game.results[i].winner == Some(pid)
            && !game.results[i].destroyed
            && game.results[i].moved_from.is_none()
            && game.openings.get(i).is_some_and(|o| o.id_string() == "89028")
    });
    let (entry, inv_pos) = if let Some(idx) = slot_idx {
        (game.openings[idx].clone(), None)
    } else if let Some(pos) = game.invoked[pid].iter().position(|c| !c.destroyed && c.card.id_string() == "89028") {
        (game.invoked[pid][pos].card.clone(), Some(pos))
    } else {
        return false;
    };
    let heads = rng() < 0.5;
    if heads {
        if let Some(idx) = slot_idx {
            let mut r = game.results[idx].clone();
            add_card_stars(data, game, &entry, pid, &mut r, 1);
            game.results[idx] = r;
        } else if let Some(pos) = inv_pos {
            game.invoked[pid][pos].star_delta += 1;
        }
    }
    let name = if entry.name.is_empty() { "Izuku Midoriya".to_string() } else { entry.name.clone() };
    log_hist2(state, game, HistoryEntry {
        typ: "izuku-coin".to_string(), pid: Some(pid), target_pid: Some(pid),
        round: game.index as i64 + 1, label: Some("Plus Ultra".to_string()),
        name: Some(name), anime: Some(entry.anime.clone()), heads, ..Default::default()
    });
    true
}

// Log de clearCurrent (app.js:5424): al borrar/cambiar un resultado.
pub fn log_change(state: &mut AbilityState, game: &Game) {
    log_hist(state, HistoryEntry {
        typ: "change".to_string(), round: game.index as i64 + 1, ..Default::default()
    });
}

// Foto por ronda espejo de snapshotAbilities (app.js:1372): clon de Game y de
// AbilityState sin sus propias fotos, tomada al entrar en on_round_resolved.
pub fn take_snapshot(game: &Game, state: &mut AbilityState, index: usize) {
    let mut snap_state = state.clone();
    snap_state.snapshots.clear();
    let pair = (game.clone(), Box::new(snap_state));
    while state.snapshots.len() < index {
        state.snapshots.push((game.clone(), Box::new(AbilityState::default())));
    }
    if state.snapshots.len() == index {
        state.snapshots.push(pair);
    } else {
        state.snapshots[index] = pair;
    }
}

// Restaura la foto de `index` y limpia resultados/puja desde ahí (espejo de
// restoreAbilitySnapshot + clearResultsFrom + log change de clearCurrent).
pub fn rollback_to(game: &mut Game, state: &mut AbilityState, index: usize) -> bool {
    let Some((snap_game, snap_state)) = state.snapshots.get(index).cloned() else {
        return false;
    };
    let mut snaps = std::mem::take(&mut state.snapshots);
    *game = snap_game;
    *state = *snap_state;
    snaps.truncate(index);
    state.snapshots = snaps;
    for i in index..game.results.len() {
        crate::state::clear_result(game, i);
        let init = if game.mode == "blind" { 0 } else { 1 };
        game.bids[i] = [init, init];
    }
    game.pending_history.clear();
    game.index = index;
    game.finished = false;
    log_change(state, game);
    true
}

// Borra el resultado de la ronda más reciente (la actual si aún no se avanzó,
// si no la anterior resuelta), como el botón «Borrar resultado» del JS.
pub fn rollback_current(game: &mut Game, state: &mut AbilityState) -> bool {
    let target = if game.finished && !game.results.is_empty() {
        game.results.len() - 1
    } else if game.index > 0 {
        game.index - 1
    } else {
        game.index
    };
    rollback_to(game, state, target)
}

// Port literal de historyLogText (app.js:4610-4849).
pub fn history_text(entry: &HistoryEntry, players: &[String]) -> String {
    let who = entry.pid.and_then(|p| players.get(p)).cloned().unwrap_or_default();
    let target_who = entry.target_pid.and_then(|p| players.get(p)).cloned().unwrap_or_default();
    let name = entry.name.as_deref().unwrap_or("undefined");
    let label = entry.label.as_deref().unwrap_or("undefined");
    let anime_suffix = match &entry.anime {
        Some(a) if !a.is_empty() => format!(" ({a})"),
        _ => String::new(),
    };
    let opt = |v: Option<i64>| v.map(|x| x.to_string()).unwrap_or_else(|| "undefined".to_string());
    let money = |v: Option<i64>| format!("{} €", opt(v));
    let r = entry.round;
    match entry.typ.as_str() {
        "buy" => format!("Ronda {r} · {who} compró {name}{anime_suffix} por {}", if entry.free { "0 € ∞ (dinero infinito)".to_string() } else { money(entry.price) }),
        "ability" => format!("Ronda {r} · {who} gana la habilidad «{label}» con {name}"),
        "ability-auto" => format!("Ronda {r} · {who} activa «{label}» con {name}"),
        "zona-half" => format!("Ronda {r} · 🌀 Zona: «{name}» entra con {}★.", opt(entry.amount)),
        "ability-use" => format!("Ronda {r} · {who} usa «{label}»"),
        "ability-ready" => format!("Ronda {r} · {who} guarda «{label}» de {name} para usarla cuando quiera"),
        "law-swap" => format!("Ronda {r} · {who} intercambia a {name} por {} de {target_who}", entry.second_name.as_deref().unwrap_or("")),
        "slot-loss" => format!("Ronda {r} · {who} pierde {} hueco(s) de equipo: {target_who} se lleva a {name} con «{label}»", entry.amount.unwrap_or(1)),
        "stars-shield" => format!("Ronda {r} · {who} gana +{}★{} con «{label}» ({name})", entry.amount.unwrap_or(0), if entry.shield { " y un escudo" } else { "" }),
        "pitou" => format!("Ronda {r} · {who} se descarta por el rey y elimina a {name} de {target_who}"),
        "extend" => format!("Ronda {r} · {who} amplía la subasta con «{label}» (+{} hueco(s) para cada jugador)", entry.amount.unwrap_or(1)),
        "negate" => {
            let neg = if !target_who.is_empty() { target_who.as_str() } else { who.as_str() };
            format!("Ronda {r} · Oscuridad de {neg} anula «{label}» de {name}")
        }
        "steal-star" => {
            if entry.amount.map(|a| a != 0).unwrap_or(false) {
                format!("Ronda {r} · {who} quita {} punto(s) a la mejor carta del rival con «{label}» ({name})", entry.amount.unwrap().abs())
            } else {
                format!("Ronda {r} · {who} roba 1★ con «{label}» ({name})")
            }
        }
        "swap" => format!("Ronda {r} · {who} intercambia (mismo anime): {name}"),
        "transform" => format!("Ronda {r} · {who} transforma: {name}"),
        "makima" => format!("Ronda {r} · {who} roba con «{label}»: {name}"),
        "invoke" => format!("Ronda {r} · {who} invoca a {name}{anime_suffix}"),
        "quint-invoked" => format!("Ronda {r} · {who} recibe a {name} en sus invocaciones (2★ base, sin hueco)"),
        "invoked-join" => format!("Ronda {r} · {who} recibe a {name} en sus invocaciones (sin hueco)"),
        "shield-ally" => format!("Ronda {r} · {who} da un escudo a {name} con «{label}»"),
        "panda-invoked" => format!("Ronda {r} · {who} recibe a {name} en sus invocaciones (sin hueco)"),
        "quint-win" => format!("Ronda {r} · {who} reúne a las cinco quintillizas y gana la partida"),
        "zerotwo-coin" => {
            let kill_text = match &entry.name {
                Some(n) if !n.is_empty() => format!(", elimina a {n} de {target_who}"),
                _ => String::new(),
            };
            let bonus_text = match entry.bonus {
                Some(b) if b != 0 => format!(" y Hiro le da +{b}★"),
                _ => String::new(),
            };
            format!("Ronda {r} · {who} con «{label}» elimina una carta al azar{kill_text}{bonus_text}")
        }
        "ichigo-drain" => format!("Ronda {r} · {who} usa «{label}»: el rival pierde {} de maná", entry.amount.unwrap_or(1)),
        "discard" => format!("Ronda {r} · {who} descartó a {name} y recuperó lo pagado"),
        "income-end" => format!("Ronda {r} · {who} gana {} € con «{label}» ({name}) al acabar la puja", entry.amount.unwrap_or(1)),
        "senku-mana" => format!("Ronda {r} · {who} genera {} maná (actual y máximo) con «{label}» ({name}) pero gasta {} € al acabar la puja", entry.amount.unwrap_or(1), entry.cost.unwrap_or(1)),
        "rent-steal" => format!("Ronda {r} · {who} roba {} € a {target_who} con «{label}» ({name}) al acabar la puja", entry.amount.unwrap_or(1)),
        "ally-buff" => format!("Ronda {r} · {who} da +{}★ a {name} con «{label}»", entry.amount.unwrap_or(2)),
        "protect-random" => format!("Ronda {r} · {who} protege a {name} al azar con «{label}»"),
        "sasuke-switch" => format!("Ronda {r} · {who} cambia a {name} al equipo rival con «{label}»"),
        "equalize" => format!("Ronda {r} · {who} copia las estrellas de {name} con «{label}»: ahora vale {}★", opt(entry.to)),
        "dice" => {
            if entry.dice.unwrap_or(1) > 1 {
                format!("Ronda {r} · {who} tiró {}d{} con «{label}» ({name}): ¡{}!", entry.dice.unwrap_or(1), entry.sides.unwrap_or(6), opt(entry.roll))
            } else {
                format!("Ronda {r} · {who} tiró un 1d{} con «{label}» ({name}): ¡{}!", entry.sides.unwrap_or(6), opt(entry.roll))
            }
        }
        "dice-stars" => format!("Ronda {r} · {who} tiró un 1d{} con «{label}» ({name}): ¡+{}★{}!", entry.sides.unwrap_or(6), entry.roll.map(|x| x.to_string()).unwrap_or_else(|| "?".to_string()), if entry.shield { " y escudo" } else { "" }),
        "izuku-coin" => {
            if entry.heads {
                format!("Ronda {r} · {who} tira la moneda con «{label}» ({name}): ¡cara, +1★!")
            } else {
                format!("Ronda {r} · {who} tira la moneda con «{label}» ({name}): cruz, sin suerte")
            }
        }
        "refund-cost" => format!("Ronda {r} · {who} recupera {} al comprar a {name} con «{label}»", money(entry.amount)),
        "todoroki-coin" => {
            if entry.heads {
                format!("Ronda {r} · {who} usa «{label}» con {name}: cara, +{}★", entry.amount.unwrap_or(2))
            } else {
                format!("Ronda {r} · {who} usa «{label}» con {name}: cruz, +{} de maná máximo", entry.amount.unwrap_or(1))
            }
        }
        "refund-next" => format!("Ronda {r} · {who} activa «{label}» con {name}: la siguiente compra devuelve el {} %", entry.amount.unwrap_or(50)),
        "nobara-sting" => format!("Ronda {r} · {who} inflige {} de daño con «{label}» a {name} de {target_who}", entry.amount.unwrap_or(2)),
        "kazuma" => format!("Ronda {r} · {who} gana 1 € de Kazuma al empezar la puja"),
        "chika" => format!("Ronda {r} · {who} gana +{} punto(s) con Chika ({name})", entry.amount.unwrap_or(1)),
        "reroll" => {
            let lab = entry.label.as_deref().filter(|s| !s.is_empty()).unwrap_or("Velocidad del rayo");
            format!("Ronda {r} · {who} usa «{lab}» y cambia la carta: {name}")
        }
        "mai-expand" => format!("Ronda {r} · {who} usa «{label}» con {name}: +{} hueco(s) de equipo", entry.amount.unwrap_or(1)),
        "hisoka" => format!("Ronda {r} · {who} envía a {name} de {target_who} a sus invocaciones con «{label}»"),
        "karma-sting" => format!("Ronda {r} · {who} usa «{label}» y hace {} de daño a {name} de {target_who}{}", entry.amount.unwrap_or(1), if entry.destroyed { ": eliminada" } else { "" }),
        "usopp-send" => format!("Ronda {r} · {who} regala a {name} a {target_who} con «{label}»"),
        "akame-kill" => format!("Ronda {r} · {who} elimina a {name} de {target_who} con «{label}» (solo valía {} punto(s))", entry.amount.unwrap_or(1)),
        "copy-ability" => format!("Ronda {r} · {who} copia «{}» de {name} con «{label}»", entry.copied_label.as_deref().unwrap_or("")),
        "move-card" => format!("Ronda {r} · {who} mueve a {name} al equipo de {target_who} con «{label}»"),
        "switch-team-enemy" => format!("Ronda {r} · {who} cambia a {name} de {target_who} a su equipo con «{label}»"),
        "coin-steal-stars" => {
            if entry.heads {
                format!("Ronda {r} · {who} lanza la moneda con «{label}» ({name}): cara, roba {} a {target_who}", money(Some(entry.amount.unwrap_or(0))))
            } else {
                format!("Ronda {r} · {who} lanza la moneda con «{label}» ({name}): cruz, gana +{}★", entry.amount.unwrap_or(0))
            }
        }
        "newgate-quake" => format!("Ronda {r} · {who} usa «{label}»: {} carta(s) enemiga(s) al azar pierden {}★{}", entry.count.unwrap_or(0), entry.amount.unwrap_or(3), if entry.destroyed { " (destruida(s))" } else { "" }),
        "shield-burst" => format!("Ronda {r} · «{name}» pierde el escudo e inflige {}★ a {} con «{label}»", entry.amount.unwrap_or(4), entry.second_name.as_deref().unwrap_or("una carta enemiga")),
        "double-stars" => format!("Ronda {r} · {who} usa «{label}» con {name}: {}★ ×{}", opt(entry.amount), entry.mult.unwrap_or(2)),
        "minus-enemy" => format!("Ronda {r} · {who} hace perder {} estrellas a {name} de {target_who} con «{label}»", entry.amount.unwrap_or(1)),
        "divide" => format!("Ronda {r} · {who} divide las estrellas de {name} de {target_who} con «{label}»: {}★ → {}★", opt(entry.from), opt(entry.to)),
        "purge" => format!("Ronda {r} · {who} destruye con «{label}» las cartas invocadas/robadas del rival ({}): {}", opt(entry.count), entry.names.as_deref().unwrap_or("undefined")),
        "death-note" => format!("Ronda {r} · {who} elimina a {name} de {target_who} con «{label}»"),
        "pochita-bite" => {
            if entry.destroyed {
                format!("Ronda {r} · {who} muerde con «{label}» a {name} de {target_who}: eliminada")
            } else {
                format!("Ronda {r} · {who} muerde con «{label}» a {name} de {target_who}: −{}★", entry.amount.unwrap_or(1))
            }
        }
        "transform-five" => format!("Ronda {r} · {who} usa «{label}» y se transforma: {name}"),
        "saitama-punch" => format!("Ronda {r} · {who} elimina con «{label}» a {name} de {target_who}, su carta más fuerte"),
        "koro-teach" => format!("Ronda {r} · {who} usa «{label}» con Koro-sensei y multiplica las estrellas x{} de: {name}", entry.mult.unwrap_or(2)),
        "askeladd-double" => format!("Ronda {r} · {who} usa «{label}» con Askeladd y multiplica las estrellas x{} de: {name} (pagando {} €)", entry.mult.unwrap_or(2), entry.euros.unwrap_or(5)),
        "kuroko-discount" => format!("Ronda {r} · {who} abarata con «{label}» la habilidad de {name}: de {}◆ a {}◆ el resto de la partida", opt(entry.from), opt(entry.to)),
        "netero-sacrifice" => format!("Ronda {r} · {who} usa «{label}» y se elimina con {name} de {target_who} ({}★ contra {}★)", opt(entry.from), opt(entry.amount)),
        "rem-silence" => format!("Ronda {r} · {who} usa «{label}» e inutiliza la habilidad de {name} de {target_who} el resto de la partida"),
        "dazai-sacrifice" => format!("Ronda {r} · {who} usa «{label}» y se elimina con {name} de {target_who} ({}★)", entry.amount.map(|a| a.to_string()).unwrap_or_else(|| "?".to_string())),
        "hancock-stone" => format!("Ronda {r} · {who} petrifica a {name} de {target_who} con «{label}»: queda a {} estrella(s) y no puede usar su habilidad", entry.to.unwrap_or(1)),
        "steal-mana" => format!("Ronda {r} · {who} roba {} de maná a {target_who} con «{label}»", entry.amount.unwrap_or(0)),
        "silence" => format!("Ronda {r} · {who} silencia a {target_who} con «{label}»: sin habilidades de maná hasta que acabe su próximo turno"),
        "social-pressure" => format!("Ronda {r} · {who} usa «{label}»: {target_who} pierde 1 hueco de equipo"),
        "star-platinum" => format!("Ronda {r} · {who} usa «{label}»: silencia a {target_who} y su próxima compra pierde 1★"),
        "star-penalty" => format!("Ronda {r} · {who}: {name} entra con {} estrella(s) menos por Star Platinum", opt(entry.amount)),
        "anti-magic" => format!("Ronda {r} · {who} usa «{label}»: las manuales de {target_who} cuestan +1 maná"),
        "magic-donut" => format!("Ronda {r} · {who} usa «{label}»: paga 5 € y tira 1d{} = {} ({})", opt(entry.sides), opt(entry.amount), if entry.amount == Some(1) { "+1 maná máximo y actual" } else { "+1★" }),
        "cavalry-charge" => format!("Ronda {r} · {who} usa «{label}»: {} y {name} de {target_who} quedan destruidos", entry.ally_name.as_deref().unwrap_or("undefined")),
        "bankai" => format!("Ronda {r} · {who} usa «{label}» ({name}, uso {}): +{}★", opt(entry.uses), entry.amount.unwrap_or(1)),
        "crush-below" => format!("Ronda {r} · {who} usa «{label}» y destruye {} carta(s) del rival (límite {}★)", opt(entry.count), entry.limit.map(|x| x.to_string()).unwrap_or_else(|| "?".to_string())),
        "psychic-destroy" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: destruida ({}★ < {}★)", opt(entry.amount), opt(entry.limit)),
        "demon-hunt" => format!("Ronda {r} · {who} usa «{label}»: Aki pierde 1★ y {name} de {target_who} recibe 2★ de daño (tenía {}★)", opt(entry.amount)),
        "flame-alchemy" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: −2★ y queda quemada{}", if entry.destroyed { " (destruida)" } else { "" }),
        "hakai" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: {}", if entry.destroyed { "eliminada" } else { "resiste" }),
        "karasuma-drill" => format!("Ronda {r} · {who} usa «{label}»: +{} estrella(s) a todo su equipo ({} cartas)", entry.amount.unwrap_or(1), entry.count.unwrap_or(0)),
        "yumeko-roll" => {
            let won_text = if entry.won {
                format!(" ¡{}! Gana {} estrellas y un escudo.", entry.needed.unwrap_or(13), entry.stars.unwrap_or(10))
            } else {
                String::new()
            };
            format!("Ronda {r} · {who} usa «{label}»: tira 1d{} y sale {}{}", entry.sides.unwrap_or(20), entry.amount.map(|a| a.to_string()).unwrap_or_else(|| "?".to_string()), won_text)
        }
        "irina-steal" => format!("Ronda {r} · {who} roba con «{label}» {} de maná máximo a {target_who}", entry.amount.unwrap_or(1)),
        "galaxy-impact" => format!("Ronda {r} · {who} usa «{label}»: todas las cartas vivas de {target_who} pierden {} estrella(s)", entry.amount.unwrap_or(3)),
        "kamusari" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: queda con {} estrella(s)", entry.target_amount.unwrap_or(1)),
        "garou-hunt" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: eliminada ({}★, límite {}★)", entry.amount.map(|a| a.to_string()).unwrap_or_else(|| "?".to_string()), entry.limit.unwrap_or(3)),
        "bakugou-dice" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: 1d{} = {} de daño", entry.sides.unwrap_or(2), entry.amount.map(|a| a.to_string()).unwrap_or_else(|| "?".to_string())),
        "titan-form" => format!("Ronda {r} · {who} usa «{label}» con {name}: {}★ ×{}", entry.amount.map(|a| a.to_string()).unwrap_or_else(|| "?".to_string()), entry.mult.unwrap_or(3)),
        "odokawa-discard" => format!("Ronda {r} · {who} paga {} € con «{label}» y {name} y Odokawa van a sus invocaciones y se eliminan (sin ocupar hueco)", entry.amount.unwrap_or(10)),
        "final-flash" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: pierde {} estrella(s) y {} carta(s) más del rival pierden {}", entry.target_amount.unwrap_or(2), entry.count.unwrap_or(0), entry.amount.unwrap_or(1)),
        "marco-heal" => format!("Ronda {r} · {who} usa «{label}» y cura a {name} (+{}★)", entry.amount.unwrap_or(0)),
        "retumbar" => format!("Ronda {r} · {who} usa «{label}»: {} carta(s) del rival pierden {} estrella(s)", opt(entry.count), entry.amount.unwrap_or(1)),
        "geass-transfer" => format!("Ronda {r} · {who} usa «{label}»: {} gana {}★ y {name} de {target_who} pierde {}★", entry.ally_name.as_deref().unwrap_or("undefined"), entry.gain.unwrap_or(1), entry.amount.unwrap_or(1)),
        "satan-gold" => format!("Ronda {r} · {who} gana {} € con «{label}» ({name}) al comprarlo", entry.amount.unwrap_or(10)),
        "cookie-restore" => format!("Ronda {r} · al morir Majin Buu, {name} de {target_who} deja de ser galleta y recupera sus estrellas"),
        "buu-cookie" => format!("Ronda {r} · {who} convierte en galleta a {name} de {target_who} con «{label}»: sin usar su habilidad y queda con {} estrella(s) (Buu pierde {}★)", entry.target_amount.unwrap_or(1), entry.amount.unwrap_or(1)),
        "steal-3" => format!("Ronda {r} · {who} roba {} estrella(s) a {name} de {target_who} con «{label}»", entry.amount.unwrap_or(0)),
        "unprotect" => format!("Ronda {r} · {who} desprotege a {name} de {target_who} con «{label}»"),
        "protected-shield" => format!("Ronda {r} · la protección de {name} absorbe el golpe{}", entry.amount.filter(|a| *a != 0).map(|a| format!(": gana {a}★")).unwrap_or_default()),
        "guts-shield" => format!("Ronda {r} · el escudo de {name} se rompe: gana {}★", entry.amount.unwrap_or(2)),
        "shanks-shield" => format!("Ronda {r} · el escudo de {name} se rompe y absorbe el daño"),
        "team-plus" => format!("Ronda {r} · {who} usa «{label}» ({name}): todo su equipo gana {}★", entry.amount.unwrap_or(1)),
        "puck-regen" => format!("Ronda {r} · {who} recupera {} de maná con «Puck» ({name}) al empezar su turno", entry.amount.unwrap_or(1)),
        "sukuna-purge" => format!("Ronda {r} · Sukuna destruye {} invocación(es) al entrar", opt(entry.count)),
        "mana-max" => format!("Ronda {r} · {who} aumenta su maná máximo en {} con «{label}» ({name})", entry.amount.unwrap_or(1)),
        "renji-roar" => {
            if entry.destroyed {
                format!("Ronda {r} · {who} usa «{label}»: {name} de {target_who} se queda sin estrellas y es eliminada y Renji gana {}★", entry.gain.unwrap_or(1))
            } else {
                format!("Ronda {r} · {who} usa «{label}»: {name} de {target_who} pierde {} estrella(s) y Renji gana {}★", entry.amount.unwrap_or(1), entry.gain.unwrap_or(1))
            }
        }
        "jinwoo-point" => format!("Ronda {r} · {who} gana {} punto(s) con «{label}» ({name}) al acabar la puja", entry.amount.unwrap_or(1)),
        "jinwoo-shield" => format!("Ronda {r} · {who} consigue un escudo con «{label}» ({name}) al llegar a 5★"),
        "exodia-pair" => format!("Ronda {r} · {who} activa «{label}» con {} en pareja: Yami Yuugi gana {}★", entry.anime.as_deref().unwrap_or("undefined"), entry.amount.unwrap_or(10)),
        "mana-regen" => format!("Ronda {r} · {who} recupera {} de maná con «{label}» ({name}) al comprarla", entry.amount.unwrap_or(1)),
        "wiz-invoke" => format!("Ronda {r} · {who} invoca a {name} con «{label}» pagando {} €", entry.amount.unwrap_or(5)),
        "split-money" => format!("Ronda {r} · {who} divide el dinero con «{label}»: {} € / {} €", opt(entry.amount0), opt(entry.amount1)),
        "miyuki-summon" => format!("Ronda {r} · {who} invoca a {name} en el equipo de {target_who} con «{label}»"),
        "komugi-summon" => format!("Ronda {r} · {who} invoca a Meruem con «{label}»: será la siguiente carta"),
        "poison" => format!("Ronda {r} · {who} envenena a {name} de {target_who}: −{} ★", entry.amount.unwrap_or(1)),
        "taunt" => format!("Ronda {r} · {who} provoca con «{label}» ({name}): 😡 las habilidades enemigas de un solo objetivo deben elegirla"),
        "poisoned" => format!("Ronda {r} · {who} envenena a {name} de {target_who} con «{label}»: ☠ −1★ al final de cada ronda (mínimo 1★)"),
        "poison-tick" => format!("Ronda {r} · ☠ {name} de {who} pierde {}★ por veneno", entry.amount.unwrap_or(1)),
        "poison-end" => format!("Ronda {r} · el veneno de {name} de {who} termina al llegar a 1★"),
        "poison-cured" => format!("Ronda {r} · 🩺 Chopper cura el veneno de {name} de {target_who}"),
        "burned" => format!("Ronda {r} · {who} quema a {name} de {target_who} con «{label}»: 🔥 −1★ al final de cada ronda durante 3 rondas"),
        "burn-tick" => {
            if entry.destroyed {
                format!("Ronda {r} · 🔥 {name} de {who} queda calcinada y destruida por la quemadura")
            } else {
                format!("Ronda {r} · 🔥 {name} de {who} pierde {}★ por quemadura (quedan {} ronda(s))", entry.amount.unwrap_or(1), entry.count.unwrap_or(0))
            }
        }
        "poison-strike" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: −1★ y {}", if entry.destroyed { "destruida" } else { "envenenada" }),
        "fire-strike" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: −1★ y {}", if entry.destroyed { "destruida" } else { "quemada" }),
        "clean-one-destroyed" => format!("Ronda {r} · {who} limpia a {name} (eliminada): sale del tablero y libera su hueco"),
        "clean-destroyed" => format!("Ronda {r} · {who} usa «{label}»: {} carta(s) eliminada(s) salen del tablero", entry.amount.unwrap_or(0)),
        "darkness" => format!("Ronda {r} · {who} protege a todo su equipo con «{label}» y se elimina"),
        "reze-coin" => format!("Ronda {r} · {who} lanzó la moneda con «{label}»: ¡{}!", entry.coin.as_deref().unwrap_or("undefined")),
        "yor" => format!("Ronda {r} · {who} paga {} € y elimina a {name} de {target_who}", entry.amount.unwrap_or(5)),
        "revive" => format!("Ronda {r} · {who} revive a {name}"),
        "alluka" => format!("Ronda {r} · {who} usa «{label}»: revive a {name} y muere {}", entry.sacrifice_name.as_deref().unwrap_or("undefined")),
        "money-per-rival" => format!("Ronda {r} · {who} gana {} € con «{label}» ({name})", opt(entry.amount)),
        "steal-5" => format!("Ronda {r} · {who} roba {} € a {target_who} con «{label}»", opt(entry.amount)),
        "explosion" => format!("Ronda {r} · 💥Explosión! {who} borró a {name} de {target_who}"),
        "coin" => format!("Ronda {r} · {who} lanzó la moneda con {name}: ¡{}!", entry.coin.as_deref().unwrap_or("undefined")),
        "coin-delete" => format!("Ronda {r} · {who} eliminó a {name} de {target_who} (moneda: {})", entry.coin.as_deref().unwrap_or("undefined")),
        "delete" => format!("Ronda {r} · {who} borró {name} de {target_who}"),
        "steal" => format!("Ronda {r} · {who} robó {name} a {target_who}"),
        "protect" => format!("Ronda {r} · {who} protegió {name}"),
        "protect-buff" => format!("Ronda {r} · {who} protegió {name} y le dio +{}★ con «{label}»", entry.amount.unwrap_or(1)),
        "unsold" => format!("Ronda {r} · Sin vender: {name}"),
        "planet-destroyed" => format!("Ronda {r} · {who} usa «{label}» ({name}): ¡el planeta queda destruido! Cada ronda se perderá un hueco de equipo al azar"),
        "planet-slot" => format!("Ronda {r} · el planeta destruido le quita {} hueco(s) de equipo a {who}", entry.amount.unwrap_or(1)),
        "rival-damage" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: {}", if entry.destroyed { "destruida".to_string() } else { format!("recibe {}★ de daño", entry.amount.unwrap_or(2)) }),
        "one-star-purge" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who} (1★){}", if entry.destroyed { ": eliminada" } else { ": el golpe es absorbido" }),
        "change" => format!("Ronda {r} · Resultado cambiado (vuelve a estar en juego)"),
        _ => String::new(),
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AbilityState {
    pub pending: [Vec<PendingAbility>; 2],
    pub silenced: [bool; 2],
    #[serde(default)]
    pub manual_cost_plus: [i64; 2],
    #[serde(default)]
    pub next_purchase_star_penalty: [i64; 2],
    pub peek_next: [bool; 2],
    pub discount_next: [i64; 2],
    pub bonus_next: [i64; 2],
    pub bonus_next_label: [String; 2],
    pub refund_next: [i64; 2],
    pub turn_round: i64,
    pub turn_active: usize,
    pub is_unlimited: [bool; 2],
    pub protected_ids: Vec<Vec<String>>,
    pub active_infinite: [bool; 2],
    pub active_double: [bool; 2],
    pub negate_armed: [bool; 2],
    pub ulquiorra_peek: [Option<usize>; 2],
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_targeting: Option<Targeting>,
    #[serde(default)]
    pub turn_passed: [bool; 2],
    #[serde(default)]
    pub zona_pending: [bool; 2],
    #[serde(default)]
    pub perfect_copy_armed: [bool; 2],
    #[serde(default)]
    pub perfect_copy_queue: [Option<PendingAbility>; 2],
    // Política del driver de equivalencia: el harness JS no valida el dueño del
    // objetivo en resolveTarget (la UI real sí restringe), y los literales de
    // full_game_seeds_tests salen de ese harness. Solo lo activa run_full_game_opts.
    #[serde(default)]
    pub js_target_policy: bool,
    #[serde(skip)]
    pub snapshots: Vec<(Game, Box<AbilityState>)>,
}

impl AbilityState {
    pub fn new() -> Self {
        Self { protected_ids: vec![Vec::new(), Vec::new()], ..Default::default() }
    }
}

#[derive(Debug)]
pub enum ActivationOutcome {
    Direct,
    NeedsTargeting(Targeting),
}

fn source_flag(game: &Game, idx: Option<usize>, flag: &str) -> bool {
    idx.map(|i| game.results[i].flags.get(flag).copied() == Some(1)).unwrap_or(false)
}

// Coste efectivo de maná de un pendiente manual: base + extra por usos de
// Bankai + recargo de Anti-magia − descuento de Kuroko, mínimo 1 (mismo
// cálculo que la activación).
pub fn pending_mana_cost(data: &GameData, game: &Game, state: &AbilityState, pid: usize, pending: &PendingAbility) -> i64 {
    if let Some(fixed) = pending.params.get("__fixedMana") {
        return (*fixed).max(0); // copia de Kise: paga el maná efectivo del rival
    }
    let source_idx = find_source_item(game, pid, &pending.id, false);
    let mut cost = pending.mana.map(|v| v.max(0)).unwrap_or(1);
    if pending.effect == "bankai" {
        let uses = source_idx.map(|si| game.results[si].bankai_uses).unwrap_or(0);
        let extra = pending.params.get("extraMana").copied().unwrap_or_else(|| param_default(data, "bankai", "extraMana", 1));
        cost += uses * extra;
    }
    cost += state.manual_cost_plus[pid];
    if let Some(si) = source_idx {
        let off = game.results[si].kuroko_discount;
        if off > 0 {
            cost = (cost - off).max(1);
        }
    }
    cost
}

// ¿La carta `id` sigue viva en el equipo o invocadas de `pid`? (No cuenta la
// fuente copiada del rival: esas copias no deben re-añadirse como ilimitadas.)
fn living_owned(game: &Game, pid: usize, id: &str) -> bool {
    game.results.iter().enumerate().any(|(i, r)| {
        r.winner == Some(pid) && !r.destroyed && game.openings.get(i).map(|o| o.id_string() == id).unwrap_or(false)
    }) || game.invoked[pid].iter().any(|inv| !inv.destroyed && inv.card.id_string() == id)
}

pub fn pending_source_destroyed(game: &Game, pid: usize, pending_id: &str) -> bool {
    if game.invoked.get(pid).map(|v| v.iter().any(|inv| inv.card.id_string() == pending_id && inv.destroyed)).unwrap_or(false) {
        return true;
    }
    game.results.iter().enumerate().any(|(i, r)| {
        (r.winner == Some(pid) || r.destroyed_owner == Some(pid))
            && (r.destroyed || r.flags.get("cookie").copied().unwrap_or(0) != 0)
            && game.openings.get(i).map(|o| o.id_string() == pending_id).unwrap_or(false)
    })
}

fn stars_now(data: &GameData, game: &Game, i: usize, owner: usize) -> i64 {
    let o = game.openings[i].clone();
    let mut rc = game.results[i].clone();
    card_stars(data, game, &o, owner, &mut rc)
}

// Escudo/protección ya no excluyen: absorben en la resolución; la inmortalidad
// solo frena la destrucción y el suelo de estrellas.
fn rival_target_ok(data: &GameData, game: &Game, _state: &AbilityState, owner: usize, i: usize, r: &RoundResult) -> bool {
    r.winner == Some(owner) && !r.destroyed && r.moved_from.is_none() && !r.invoked && !r.stolen_makima
        && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
}

fn deletable_ok(data: &GameData, game: &Game, state: &AbilityState, owner: usize, i: usize, r: &RoundResult) -> bool {
    r.winner == Some(owner) && !r.destroyed && !r.shield
        && !state.protected_ids[owner].contains(&game.openings[i].id_string())
        && game.openings.get(i).map(|o| !is_immortal(data, o, r)).unwrap_or(false)
}

fn catalog_base_stars(data: &GameData, entry: &CardData) -> Option<i64> {
    data.characters.iter().position(|c| c.id_string() == entry.id_string())
        .map(|pos| crate::state::base_stars_for_index(data, pos))
}

fn has_own(game: &Game, pid: usize) -> bool {
    game.results.iter().any(|r| r.winner == Some(pid))
}

// Escudo/protección de las invocadas absorben en la resolución, no aquí.
fn invoked_slot_ok(data: &GameData, inv: &InvokedCard) -> bool {
    !inv.destroyed
        && !is_untargetable(data, &inv.card, &RoundResult::default())
        && !is_marco(data, &inv.card)
}

fn invoked_stars_now(data: &GameData, game: &Game, inv: &InvokedCard, owner: usize) -> i64 {
    let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, taunt: inv.taunt, poisoned: inv.poisoned, burn_turns: inv.burn_turns, ..Default::default() };
    card_stars(data, game, &inv.card, owner, &mut pseudo)
}

pub const TAUNT_TARGET_EFFECTS: &[&str] = &[
    "coin-delete", "delete-cheapest-rival", "delete-random-rival", "poison-strike", "pay5-delete-any",
    "minus-two-enemies", "renji-roar", "divide-stars", "geass-transfer", "steal-3-stars",
    "psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "beerus-hakai", "buu-cookie",
    "death-note", "pochita-bite", "saitama-punch", "kamusari", "final-flash", "garou-hunt",
    "karma-sting", "hancock-stone", "netero-sacrifice", "dazai-sacrifice", "bakugou-dice",
    "nobara-sting", "cavalry-charge", "discard-delete-rival", "burn-one", "fire-strike",
    "poison-one", "taunt-burn-random", "poison-rival-card", "rival-minus2-best", "rival-damage",
];

pub fn effect_targets_invoked(effect: &str) -> bool {
    matches!(effect,
        "poison-rival-card" | "bakugou-dice" | "revive-own-destroyed" | "alluka-trade-revive"
        | "nobara-sting" | "psychic-destroy-weaker" | "demon-hunt" | "flame-alchemy"
        | "poison-strike" | "burn-one" | "fire-strike" | "poison-one" | "clean-one-destroyed"
        | "switch-team-enemy" | "rival-damage"
    )
}

fn taunt_source_fallback(effect: &str) -> &'static str {
    match effect {
        "psychic-destroy-weaker" => "90107",
        "demon-hunt" => "137081",
        "flame-alchemy" => "68",
        "karma-sting" => "71933",
        "netero-sacrifice" => "mal-14489",
        "garou-hunt" => "89277",
        "kamusari" => "727",
        "final-flash" => "913",
        "hancock-stone" => "16342",
        "dazai-sacrifice" => "89198",
        "discard-delete-rival" => "mal-12300",
        _ => "",
    }
}

pub fn has_alive_taunter(game: &Game, owner: usize) -> bool {
    game.results.iter().enumerate().any(|(i, r)| {
        r.winner == Some(owner) && !r.destroyed && r.taunt
    }) || game.invoked.get(owner).map(|list| list.iter().any(|inv| !inv.destroyed && inv.taunt)).unwrap_or(false)
}

pub fn taunt_restriction_active(game: &Game, pid: usize, effect: &str) -> bool {
    TAUNT_TARGET_EFFECTS.contains(&effect) && has_alive_taunter(game, 1 - pid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TauntTarget {
    Slot(usize),
    Invoked(usize),
}

fn taunt_tp(data: &GameData, effect: &str, params: Option<&HashMap<String, i64>>, key: &str, def: i64) -> i64 {
    params.and_then(|m| m.get(key).copied()).unwrap_or_else(|| param_default(data, effect, key, def))
}

fn taunt_slot_legal(
    data: &GameData,
    game: &Game,
    state: &AbilityState,
    pid: usize,
    effect: &str,
    params: Option<&HashMap<String, i64>>,
    source_id: Option<&str>,
    i: usize,
) -> bool {
    let r = &game.results[i];
    let owner = 1 - pid;
    if r.winner != Some(owner) || r.destroyed || !r.taunt { return false; }
    if effect == "nobara-sting" { return false; }
    let Some(entry) = game.openings.get(i) else { return false; };
    if is_untargetable(data, entry, r) { return false; }
    if matches!(effect, "pay5-delete-any" | "delete-cheapest-rival" | "discard-delete-rival" | "saitama-punch") {
        if r.shield || is_protected(state, owner, entry, r) || is_immortal(data, entry, r) { return false; }
        if effect == "discard-delete-rival" {
            let limit = taunt_tp(data, effect, params, "maxStars", 4);
            match catalog_base_stars(data, entry) {
                Some(b) if b <= limit => {}
                _ => return false,
            }
        }
    }
    if effect == "delete-random-rival" && is_immortal(data, entry, r) { return false; }
    let src_key = source_id.filter(|s| !s.is_empty()).unwrap_or_else(|| taunt_source_fallback(effect));
    if effect == "hancock-stone" {
        if entry.gender != "Male" || is_marco(data, entry) { return false; }
        if stars_now(data, game, i, owner) <= taunt_tp(data, effect, params, "targetStars", 1) { return false; }
    }
    if effect == "garou-hunt" {
        if is_marco(data, entry) || stars_now(data, game, i, owner) > taunt_tp(data, effect, params, "starsLimit", 3) { return false; }
    }
    if effect == "kamusari" {
        if is_marco(data, entry) || stars_now(data, game, i, owner) <= taunt_tp(data, effect, params, "targetStars", 1) { return false; }
    }
    if effect == "karma-sting" {
        if is_marco(data, entry) { return false; }
        let Some(si) = find_source_item(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) >= stars_now(data, game, si, pid) { return false; }
    }
    if effect == "netero-sacrifice" {
        if is_marco(data, entry) { return false; }
        let Some(si) = find_source_item(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) <= stars_now(data, game, si, pid) { return false; }
    }
    if matches!(effect, "dazai-sacrifice" | "demon-hunt" | "flame-alchemy" | "fire-strike") && is_marco(data, entry) { return false; }
    if effect == "psychic-destroy-weaker" {
        if is_marco(data, entry) || is_protected(state, owner, entry, r) { return false; }
        let Some(si) = find_source_item(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) >= stars_now(data, game, si, pid) { return false; }
    }
    if matches!(effect, "demon-hunt" | "flame-alchemy") && is_protected(state, owner, entry, r) { return false; }
    if effect == "bakugou-dice" && (is_marco(data, entry) || is_protected(state, owner, entry, r)) { return false; }
    if effect == "cavalry-charge" && (is_marco(data, entry) || is_protected(state, owner, entry, r) || is_immortal(data, entry, r)) { return false; }
    if effect == "final-flash" && is_marco(data, entry) { return false; }
    true
}

fn taunt_invoked_legal(
    data: &GameData,
    game: &Game,
    state: &AbilityState,
    pid: usize,
    effect: &str,
    source_id: Option<&str>,
    idx: usize,
) -> bool {
    let owner = 1 - pid;
    let Some(inv) = game.invoked.get(owner).and_then(|l| l.get(idx)) else { return false; };
    if inv.destroyed || !inv.taunt { return false; }
    if !effect_targets_invoked(effect) { return false; }
    if is_untargetable(data, &inv.card, &RoundResult::default()) { return false; }
    let protected = state.protected_ids.get(owner).map(|v| v.contains(&inv.card.id_string())).unwrap_or(false);
    if matches!(effect, "psychic-destroy-weaker" | "demon-hunt" | "flame-alchemy" | "bakugou-dice" | "nobara-sting") {
        if protected || is_marco(data, &inv.card) { return false; }
    }
    if matches!(effect, "psychic-destroy-weaker" | "demon-hunt" | "flame-alchemy" | "bakugou-dice") && inv.shield { return false; }
    if effect == "psychic-destroy-weaker" {
        let src_key = source_id.filter(|s| !s.is_empty()).unwrap_or_else(|| taunt_source_fallback(effect));
        let Some(si) = find_source_item(game, pid, src_key, true) else { return false; };
        if invoked_stars_now(data, game, inv, owner) >= stars_now(data, game, si, pid) { return false; }
    }
    true
}

pub fn taunt_legal_targets(
    data: &GameData,
    game: &Game,
    state: &AbilityState,
    pid: usize,
    effect: &str,
    params: Option<&HashMap<String, i64>>,
    source_id: Option<&str>,
) -> Vec<TauntTarget> {
    if !TAUNT_TARGET_EFFECTS.contains(&effect) { return Vec::new(); }
    let owner = 1 - pid;
    let mut out = Vec::new();
    for i in 0..game.results.len() {
        if taunt_slot_legal(data, game, state, pid, effect, params, source_id, i) {
            out.push(TauntTarget::Slot(i));
        }
    }
    for idx in 0..game.invoked.get(owner).map(|v| v.len()).unwrap_or(0) {
        if taunt_invoked_legal(data, game, state, pid, effect, source_id, idx) {
            out.push(TauntTarget::Invoked(idx));
        }
    }
    out
}

pub fn card_targetable_by_taunt(
    data: &GameData,
    game: &Game,
    state: &AbilityState,
    targeting: &Targeting,
    owner: usize,
    index: Option<usize>,
    invoked_index: Option<usize>,
) -> bool {
    if targeting.effect == "shield-ally-choice" {
        if owner != targeting.pid || invoked_index.is_some() { return false; }
        let Some(i) = index else { return false; };
        let Some(r) = game.results.get(i) else { return false; };
        return r.winner == Some(targeting.pid) && !r.destroyed && !r.invoked
            && r.moved_from.is_none() && !r.stolen_makima && targeting.first_index != Some(i);
    }
    if owner != 1 - targeting.pid { return true; }
    if !taunt_restriction_active(game, targeting.pid, &targeting.effect) { return true; }
    let legal = taunt_legal_targets(data, game, state, targeting.pid, &targeting.effect, Some(&targeting.params), targeting.source_id.as_deref());
    if let Some(i) = index {
        legal.contains(&TauntTarget::Slot(i))
    } else if let Some(j) = invoked_index {
        legal.contains(&TauntTarget::Invoked(j))
    } else {
        false
    }
}

fn collect_living_enemy_targets(data: &GameData, game: &Game, pid: usize) -> Vec<TauntTarget> {
    let owner = 1 - pid;
    let mut out = Vec::new();
    for (i, r) in game.results.iter().enumerate() {
        if r.winner == Some(owner) && !r.destroyed {
            if let Some(o) = game.openings.get(i) {
                if !is_untargetable(data, o, r) {
                    out.push(TauntTarget::Slot(i));
                }
            }
        }
    }
    for idx in 0..game.invoked.get(owner).map(|v| v.len()).unwrap_or(0) {
        let inv = &game.invoked[owner][idx];
        if !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) {
            out.push(TauntTarget::Invoked(idx));
        }
    }
    out
}

fn add_invoked_stars(data: &GameData, game: &mut Game, owner: usize, idx: usize, delta: i64) {
    if delta == 0 { return; }
    let inv = match game.invoked.get(owner).and_then(|l| l.get(idx)) {
        Some(i) => i.clone(),
        None => return,
    };
    let mut pseudo = RoundResult {
        invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points,
        shield: inv.shield, taunt: inv.taunt, poisoned: inv.poisoned, burn_turns: inv.burn_turns,
        ..Default::default()
    };
    if is_sanji_card(data, &inv.card, &pseudo) {
        game.invoked[owner][idx].star_delta += delta;
    } else {
        let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
        game.invoked[owner][idx].stars = Some(base + delta);
    }
}

fn decrement_invoked_stars(data: &GameData, game: &mut Game, owner: usize, idx: usize, amount: i64) {
    if amount == 0 { return; }
    let inv = game.invoked[owner][idx].clone();
    let mut pseudo = RoundResult {
        invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points,
        shield: inv.shield, taunt: inv.taunt, poisoned: inv.poisoned, burn_turns: inv.burn_turns,
        ..Default::default()
    };
    if is_sanji_card(data, &inv.card, &pseudo) {
        game.invoked[owner][idx].star_delta -= amount;
    } else {
        let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
        game.invoked[owner][idx].stars = Some(base - amount);
    }
}

fn invoke_mark_burned_slot(data: &GameData, game: &mut Game, state: &mut AbilityState, target: usize, actor: usize, label: &str, round: i64) {
    let owner = game.results[target].winner.unwrap_or(1 - actor);
    game.results[target].burn_turns = 3;
    let name = game.openings.get(target).map(|o| o.name.clone()).unwrap_or_default();
    let anime = game.openings.get(target).map(|o| o.anime.clone()).unwrap_or_default();
    log_hist2(state, game, HistoryEntry { typ: "burned".to_string(), pid: Some(actor), target_pid: Some(owner), round, label: Some(label.to_string()), name: Some(name), anime: Some(anime), ..Default::default() });
}

fn invoke_mark_poisoned_slot(data: &GameData, game: &mut Game, state: &mut AbilityState, target: usize, actor: usize, label: &str, round: i64) {
    let _ = data;
    let owner = game.results[target].winner.unwrap_or(1 - actor);
    game.results[target].poisoned = true;
    let name = game.openings.get(target).map(|o| o.name.clone()).unwrap_or_default();
    let anime = game.openings.get(target).map(|o| o.anime.clone()).unwrap_or_default();
    log_hist2(state, game, HistoryEntry { typ: "poisoned".to_string(), pid: Some(actor), target_pid: Some(owner), round, label: Some(label.to_string()), name: Some(name), anime: Some(anime), ..Default::default() });
}

fn activate_manual_ability_inner(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    pending_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ActivationOutcome, String> {
    let pending = state
        .pending
        .get(pid)
        .and_then(|list| list.get(pending_index))
        .cloned()
        .ok_or_else(|| "Sin habilidad pendiente.".to_string())?;
    if !MANUAL_EFFECTS.contains(&pending.effect.as_str()) {
        return Err("Esa habilidad no es manual.".to_string());
    }
    if state.silenced[pid] {
        return Err("Estás silenciado: no puedes usar habilidades.".to_string());
    }
    let source_idx = find_source_item(game, pid, &pending.id, false);
    if source_flag(game, source_idx, "hancockBlocked") {
        return Err("Está petrificada: no puede usar su habilidad.".to_string());
    }
    if source_flag(game, source_idx, "abilityDisabled") {
        return Err("Está inutilizada: no puede usar su habilidad.".to_string());
    }
    if let Some(si) = source_idx {
        let entry_clone = game.openings[si].clone();
        let result_clone = game.results[si].clone();
        if is_shikamaru_blocked(data, game, &entry_clone, pid, &result_clone) {
            return Err("Está detenida por Shikamaru: no puede usar su habilidad.".to_string());
        }
        // Prechecks por efecto, ANTES de pagar.
        match pending.effect.as_str() {
            "steal-mana" => {
                if pending.limit == "oncePerGame" && has_used_once(&result_clone, "steal-mana") {
                    return Err("Manos rápidas: solo 1 vez por partida.".to_string());
                }
                if pending.limit == "oncePerRound" && has_used_round(&result_clone, "steal-mana", state.turn_round) {
                    return Err("Manos rápidas: solo 1 vez por turno.".to_string());
                }
            }
            "chrollo-copy" => {
                if pending.limit == "oncePerGame" && has_used_once(&result_clone, "chrollo-copy") {
                    return Err("Cazador de habilidades: solo 1 vez por partida.".to_string());
                }
                let has_target = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(1 - pid)
                        && !r.destroyed
                        && !r.flags.contains_key("abilityDisabled")
                        && !r.flags.contains_key("hancockBlocked")
                        && game.openings.get(i).map(|o| {
                            ability_for(data, o, None)
                                .map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()) && a.effect != "chrollo-copy")
                                .unwrap_or(false)
                        }).unwrap_or(false)
                });
                if !has_target {
                    return Err("El rival no tiene habilidades manuales disponibles que copiar.".to_string());
                }
            }
            _ => {}
        }
    }
    if (pending.effect == "reroll-current") {
        let cur = &game.results[game.index];
        if (cur.winner.is_some() || cur.unsold) {
            return Err("El reroll solo vale durante una puja sin resolver.".to_string());
        }
    }
    if (pending.effect == "ulquiorra-peek") {
        let cur = &game.results[game.index];
        let ok_flag = state.ulquiorra_peek[pid] == Some(game.index) || ulquiorra_target_index(game, pid) == Some(game.index);
        if (!ok_flag || cur.winner.is_some() || cur.unsold) {
            return Err("El cambio de Ulquiorra solo vale en la puja siguiente sin resolver.".to_string());
        }
    }
    if pending.effect == "saitama-punch" || pending.effect == "delete-cheapest-rival" {
        let owner = 1 - pid;
        let any = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(owner) && !r.destroyed && !r.shield && !state.protected_ids[owner].contains(&game.openings[i].id_string()) && game.openings.get(i).map(|o| !is_immortal(data, o, r)).unwrap_or(false)
        });
        if !any { return Err("El rival no tiene cartas eliminables.".to_string()); }
    }
    if pending.effect == "delete-random-rival" {
        let owner = 1 - pid;
        let any = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(owner) && !r.destroyed && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
        });
        if !any { return Err("El rival no tiene cartas borrables.".to_string()); }
    }
    if pending.effect == "unprotect" {
        let owner = 1 - pid;
        let any = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(owner) && (state.protected_ids[owner].contains(&game.openings[i].id_string()) || r.protected || r.shield)
        });
        if !any { return Err("El rival no tiene cartas protegidas ni con escudo.".to_string()); }
    }
    // Guardas tempranas JS :3072-3122 (lote21): sin objetivo válido no se cobra.
    if pending.effect == "askeladd-double" {
        let Some(si) = find_source_item(game, pid, &pending.id, false) else {
            return Err("Askeladd ya no está en tu equipo.".to_string());
        };
        if game.results[si].destroyed {
            return Err("Askeladd ya no está en tu equipo.".to_string());
        }
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "askeladd-double") {
            return Err("Guerrero elegido: solo 1 vez por partida.".to_string());
        }
        let cost_euros = pending.params.get("euros").copied().unwrap_or_else(|| param_default(data, "askeladd-double", "euros", 5));
        if crate::state::saldo_before(game, pid, game.results.len()) < cost_euros {
            return Err(format!("Askeladd: necesitas {cost_euros} € para elegir guerrero."));
        }
        let src_stars = stars_now(data, game, si, pid);
        let has_ally = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && r.moved_from.is_none() && !r.invoked && !r.stolen_makima
                && game.openings.get(i).map(|o| o.id_string() != pending.id).unwrap_or(false)
                && stars_now(data, game, i, pid) < src_stars
        });
        if !has_ally { return Err("Askeladd: ningún aliado vivo tiene menos estrellas que él.".to_string()); }
    }
    if pending.effect == "hancock-stone" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Hancock ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "hancock-stone") {
            return Err("Mero Mero: solo 1 vez por partida.".to_string());
        }
        let target_stars = pending.params.get("targetStars").copied().unwrap_or_else(|| param_default(data, "hancock-stone", "targetStars", 1));
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r)
                && game.openings.get(i).map(|o| o.gender == "Male").unwrap_or(false)
                && stars_now(data, game, i, owner) > target_stars
        });
        if !has { return Err("Hancock: el rival no tiene hombres vivos elegibles con más estrellas.".to_string()); }
    }
    if pending.effect == "kuroko-discount" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Kuroko ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "kuroko-discount") {
            return Err("Pase fantasma: solo 1 vez por partida.".to_string());
        }
        let has = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && r.moved_from.is_none() && !r.invoked && !r.stolen_makima && r.kuroko_discount == 0
                && game.openings.get(i).map(|o| {
                    ability_for(data, o, None)
                        .map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()) && ability_mana_cost(data, o, Some(r)) + state.manual_cost_plus[pid] >= 2)
                        .unwrap_or(false)
                }).unwrap_or(false)
        });
        if !has { return Err("Kuroko: ningún aliado tiene una habilidad manual de 2 o más de maná sin abaratar.".to_string()); }
    }
    if pending.effect == "netero-sacrifice" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Netero ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "netero-sacrifice") {
            return Err("Corazón del cazador: solo 1 vez por partida.".to_string());
        }
        let src_stars = stars_now(data, game, si, pid);
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r) && stars_now(data, game, i, owner) > src_stars
        });
        if !has { return Err("Netero: el rival no tiene cartas vivas con más estrellas que él (sin protección).".to_string()); }
    }
    if pending.effect == "dazai-sacrifice" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Dazai ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "dazai-sacrifice") {
            return Err("Indigno de ser humano: solo 1 vez por partida.".to_string());
        }
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| rival_target_ok(data, game, state, owner, i, r));
        if !has { return Err("Dazai: el rival no tiene cartas vivas elegibles (sin protección).".to_string()); }
    }
    if matches!(pending.effect.as_str(), "social-pressure" | "star-platinum" | "anti-magic" | "magic-donut" | "cavalry-charge") {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err(format!("«{}»: su carta ya no está en tu equipo.", pending.label));
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], &pending.effect) {
            return Err(format!("«{}»: solo 1 vez por partida.", pending.label));
        }
        if pending.effect == "magic-donut" && crate::state::saldo_before(game, pid, game.results.len()) < 5 {
            return Err("Donut mágico: necesitas 5 €.".to_string());
        }
        if pending.effect == "cavalry-charge" {
            let rival = 1 - pid;
            let ally = game.results.iter().any(|r| r.winner == Some(pid) && !r.destroyed);
            let enemy = game.results.iter().enumerate().any(|(i, r)| {
                r.winner == Some(rival) && !r.destroyed
                    && !state.protected_ids[rival].contains(&game.openings[i].id_string()) && !r.protected
                    && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
            });
            if !ally { return Err("Carga de caballería: no tienes aliados vivos.".to_string()); }
            if !enemy { return Err("Carga de caballería: el rival no tiene cartas elegibles.".to_string()); }
        }
    }
    if pending.effect == "rem-silence" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Rem ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "rem-silence") {
            return Err("Silencio: solo 1 vez por partida.".to_string());
        }
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r)
                && !r.flags.contains_key("abilityDisabled") && !r.flags.contains_key("hancockBlocked")
                && game.openings.get(i).map(|o| {
                    ability_for(data, o, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false)
                }).unwrap_or(false)
        });
        if !has { return Err("Rem: el rival no tiene cartas vivas con habilidad manual disponibles (sin protección).".to_string()); }
    }
    // Guardas JS :2770-3135 (lote22): sin objetivo/fuente válida no se cobra.
    {
        let rival = 1 - pid;
        let eff = pending.effect.as_str();
        let pp = |key: &str, def: i64| -> i64 {
            pending.params.get(key).copied().unwrap_or_else(|| param_default(data, eff, key, def))
        };
        let own_any = |pred: &dyn Fn(usize, &RoundResult) -> bool| -> bool {
            game.results.iter().enumerate().any(|(i, r)| r.winner == Some(pid) && pred(i, r))
        };
        let rival_any = |pred: &dyn Fn(usize, &RoundResult) -> bool| -> bool {
            game.results.iter().enumerate().any(|(i, r)| r.winner == Some(rival) && pred(i, r))
        };
        let once_used = |si: usize| -> bool {
            pending.limit == "oncePerGame" && has_used_once(&game.results[si], eff)
        };
        // Escudo/protección absorben en la resolución; la inmortalidad no excluye.
        let slot_rival_ok = |i: usize, r: &RoundResult| -> bool {
            r.winner == Some(rival) && !r.destroyed
                && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
        };
        match eff {
            "discard-delete-rival" => {
                let has_target = game.results.iter().enumerate().any(|(i, r)| {
                    deletable_ok(data, game, state, rival, i, r)
                        && catalog_base_stars(data, &game.openings[i]).map(|b| b <= pp("maxStars", 4)).unwrap_or(false)
                });
                if !has_target { return Err("Descarte: el rival no tiene cartas eliminables de 4★ o menos.".to_string()); }
                if !own_any(&|i, _| game.openings[i].id_string() == "mal-12300") {
                    return Err("Neferpitou ya no está en tu equipo.".to_string());
                }
            }
            "explosion-both" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("¡Explosión!: solo 1 vez por partida.".to_string()); }
                }
                let can_hit = pp("canHitUntargetable", 0) > 0;
                let own_idx = game.results.iter().enumerate()
                    .find(|(i, r)| r.winner == Some(pid) && game.openings.get(*i).map(|o| o.id_string() == "89361").unwrap_or(false))
                    .map(|(i, _)| i);
                let own_cand = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(pid) && Some(i) != own_idx
                        && !state.protected_ids[pid].contains(&game.openings[i].id_string())
                        && game.openings.get(i).map(|o| !is_immortal(data, o, r)).unwrap_or(false)
                });
                let rival_cand = game.results.iter().enumerate().any(|(i, r)| deletable_ok(data, game, state, rival, i, r)
                    && (can_hit || game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)));
                if !own_cand && !rival_cand { return Err("Explosión total: no hay cartas que eliminar.".to_string()); }
            }
            "swap-one-anime" => {
                if !own_any(&|i, _| game.openings[i].id_string() != "11") {
                    return Err("Tienes que elegir una de tus cartas para cambiarla.".to_string());
                }
            }
            "pay5-delete-any" | "pay5-invoke-ally" => {
                if crate::state::saldo_before(game, pid, game.results.len()) < pp("cost", 5) {
                    return Err("Saldo insuficiente.".to_string());
                }
            }
            "revive-own-destroyed" => {
                let has = game.results.iter().any(|r| r.destroyed && r.destroyed_owner == Some(pid))
                    || game.invoked[pid].iter().any(|inv| inv.destroyed);
                if !has { return Err("No tienes cartas destruidas para revivir.".to_string()); }
            }
            "poison-rival-card" | "renji-roar" | "minus-two-enemies" => {
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "karma-sting" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err("Karma ya no está en tu equipo.".to_string());
                };
                let src_stars = stars_now(data, game, si, pid);
                let has = game.results.iter().enumerate().any(|(i, r)| {
                    rival_target_ok(data, game, state, rival, i, r) && stars_now(data, game, i, rival) < src_stars
                });
                if !has { return Err("Aguijón kármico: el rival no tiene cartas vivas con menos estrellas que Karma.".to_string()); }
            }
            "steal-up-to-3-stars" => {
                let has = rival_any(&|i, r| {
                    catalog_base_stars(data, &game.openings[i]).map(|b| b <= pp("maxStars", 3)).unwrap_or(false)
                        && !state.protected_ids[rival].contains(&game.openings[i].id_string())
                        && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                });
                if !has { return Err("El rival no tiene cartas de 3★ o menos que robar.".to_string()); }
            }
            "send-last-won" => {
                let usopp_idx = game.results.iter().enumerate()
                    .find(|(i, r)| r.winner == Some(pid) && game.openings.get(*i).map(|o| o.id_string() == "724").unwrap_or(false))
                    .map(|(i, _)| i);
                let has_gift = match usopp_idx {
                    Some(ui) => game.results.iter().enumerate().any(|(i, r)| i > ui && r.winner == Some(pid)),
                    None => false,
                };
                if !has_gift { return Err("Usopp no tiene una carta posterior que regalar.".to_string()); }
            }
            "alluka-trade-revive" => {
                let has_destroyed = game.results.iter().any(|r| r.destroyed && r.destroyed_owner == Some(pid))
                    || game.invoked[pid].iter().any(|inv| inv.destroyed);
                if !has_destroyed { return Err("Nanika: no tienes cartas destruidas para revivir.".to_string()); }
                let has_sacrifice = (0..2usize).any(|owner| {
                    game.results.iter().enumerate().any(|(i, r)| {
                        r.winner == Some(owner) && !r.destroyed
                            && game.openings.get(i).map(|o| {
                                o.id_string() != "mal-52425"
                                    && !state.protected_ids[owner].contains(&o.id_string())
                                    && !is_immortal(data, o, r)
                            }).unwrap_or(false)
                    })
                });
                if !has_sacrifice { return Err("Nanika: no hay otra carta viva para sacrificar.".to_string()); }
            }
            "switch-team-self" => {
                if source_idx.is_none() { return Err("Sasuke ya no está en tu equipo.".to_string()); }
            }
            "equalize-ally-points" => {
                if !own_any(&|i, _| game.openings[i].id_string() != pending.id) {
                    return Err("Elige una carta aliada distinta de Bentham.".to_string());
                }
            }
            "copy-ability" => {
                let has = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(rival) && !r.destroyed
                        && game.openings.get(i).map(|o| o.id_string() != "85" && ability_for(data, o, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false)).unwrap_or(false)
                });
                if !has { return Err("El rival no tiene habilidades activables que copiar.".to_string()); }
            }
            "move-up-to-3-stars" => {
                let has = [0usize, 1].iter().any(|&owner| {
                    game.results.iter().enumerate().any(|(i, r)| {
                        r.winner == Some(owner) && !r.destroyed
                            && catalog_base_stars(data, &game.openings[i]).map(|b| b <= pp("maxStars", 3)).unwrap_or(false)
                            && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
                    })
                });
                if !has { return Err("Shigeo: no hay cartas vivas de 3★ o menos sin protección.".to_string()); }
            }
            "transform-own" => {
                if !own_any(&|i, _| {
                    game.openings[i].id_string() != "mal-2455"
                        && !state.protected_ids[pid].contains(&game.openings[i].id_string())
                }) {
                    return Err("No tienes cartas propias para transformar: guarda la habilidad.".to_string());
                }
            }

            "invoke-pikachu" => {
                let Some(si) = source_idx else { return Err("Ash ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Pikachu: solo 1 vez por partida.".to_string()); }
            }
            "purge-invoked" => {
                if game.invoked[rival].is_empty() { return Err("El rival no tiene invocadas.".to_string()); }
            }
            "bankai" => {
                let Some(si) = source_idx else { return Err("Ichigo ya no está en tu equipo.".to_string()) };
                if pending.limit == "oncePerRound" && has_used_round(&game.results[si], "bankai", state.turn_round) {
                    return Err("Bankai: solo 1 vez por ronda.".to_string());
                }
            }
            "expand-team-slot" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("Pata de conejo: solo 1 vez por partida.".to_string()); }
                }
            }
            "invoke-puck" | "invoke-sukuna" => {
                let Some(si) = source_idx else { return Err("El invocador ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Solo 1 vez por partida.".to_string()); }
            }
            "retumbar" => {
                if !has_own(game, rival) && game.invoked[rival].is_empty() {
                    return Err("El rival no tiene cartas.".to_string());
                }
            }
            "steal-3-stars" => {
                if let Some(si) = find_source_item(game, pid, &pending.id, false) {
                    if pending.limit == "oncePerRound" && has_used_round(&game.results[si], "steal-3-stars", state.turn_round) {
                        return Err("Kaneki: solo 1 vez por turno.".to_string());
                    }
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "extend-slots" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("Extender huecos: solo 1 vez por partida.".to_string()); }
                }
            }
            "crush-below" => {
                let Some(si) = source_idx else { return Err("El origen ya no está en tu equipo.".to_string()) };
                let limit = pp("starsLimit", 0);
                let holder_stars = stars_now(data, game, si, pid);
                let qualifies = |s: i64| if limit > 0 { s <= limit } else { s < holder_stars };
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && qualifies(stars_now(data, game, i, rival)));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv) && qualifies(invoked_stars_now(data, game, inv, rival)));
                if !has_slot && !has_inv { return Err("Crush: el rival no tiene cartas por debajo del límite.".to_string()); }
            }
            "beerus-hakai" => {
                let Some(si) = source_idx else { return Err("Beerus ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Hakai: solo 1 vez por partida.".to_string()); }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "buu-cookie" => {
                let Some(si) = source_idx else { return Err("Buu ya no está en tu equipo.".to_string()) };
                if game.results[si].destroyed || game.results[si].flags.get("cookie").copied() == Some(1) {
                    return Err("Buu: ya no puede hacer otra galleta.".to_string());
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "steal-one-star-men" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("Control: solo 1 vez por partida.".to_string()); }
                }
            }
            "pochita-bite" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("Mordida de Pochita: solo 1 vez por partida.".to_string()); }
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "transform-five" => {
                if let Some(si) = source_idx {
                    if once_used(si) { return Err("Transformación: solo 1 vez por partida.".to_string()); }
                }
            }
            "galaxy-impact" => {
                let Some(si) = source_idx else { return Err("Garp ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Onda Hamon/Galp: revisa el límite de la carta.".to_string()); }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "kamusari" => {
                let Some(si) = source_idx else { return Err("Shanks ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Kamusari: solo 1 vez por partida.".to_string()); }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "nobara-sting" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err("Nobara ya no está en tu equipo.".to_string());
                };
                if once_used(si) { return Err("Aguijón de resonancia: solo 1 vez por partida.".to_string()); }
                let has = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has { return Err("Nobara: el rival no tiene invocadas elegibles.".to_string()); }
            }
            "bakugou-dice" => {
                if find_source_item(game, pid, &pending.id, true).is_none() {
                    return Err("La fuente ya no está en tu equipo.".to_string());
                }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "garou-hunt" => {
                if find_source_item(game, pid, &pending.id, true).is_none() {
                    return Err("Garou ya no está en tu equipo.".to_string());
                }
                let limit = pp("starsLimit", 3);
                let has = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && stars_now(data, game, i, rival) <= limit);
                if !has { return Err("Garou: el rival no tiene cartas de ese nivel o menos.".to_string()); }
            }
            "psychic-destroy-weaker" => {
                let Some(si) = find_source_item(game, pid, &pending.id, false) else {
                    return Err("Kusuo ya no está en tu equipo.".to_string());
                };
                let holder_stars = stars_now(data, game, si, pid);
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && stars_now(data, game, i, rival) < holder_stars);
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv) && invoked_stars_now(data, game, inv, rival) < holder_stars);
                if !has_slot && !has_inv { return Err("Kusuo: el rival no tiene cartas elegibles con menos estrellas.".to_string()); }
            }
            "demon-hunt" | "flame-alchemy" => {
                if find_source_item(game, pid, &pending.id, false).is_none() {
                    return Err("La carta que usa la habilidad ya no está en tu equipo.".to_string());
                }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles (sin protección).".to_string()); }
            }
            "titan-form" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err("Titán ya no está en tu equipo.".to_string());
                };
                if once_used(si) { return Err("Forma titán: solo 1 vez por partida.".to_string()); }
            }
            "odokawa-discard" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err("Odokawa ya no está en tu equipo.".to_string());
                };
                if once_used(si) { return Err("Último viaje: solo 1 vez por partida.".to_string()); }
                if crate::state::saldo_before(game, pid, game.results.len()) < pp("euros", 10) {
                    return Err("Odokawa: saldo insuficiente.".to_string());
                }
                let has_ally = own_any(&|i, r| {
                    game.openings[i].id_string() != pending.id && !r.destroyed && r.moved_from.is_none()
                });
                if !has_ally { return Err("Odokawa: no tienes otra carta aliada para llevarte.".to_string()); }
            }
            "final-flash" => {
                let Some(si) = source_idx else { return Err("Vegeta ya no está en tu equipo.".to_string()) };
                if once_used(si) { return Err("Destello final: revisa el límite de la carta.".to_string()); }
                let has = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                if !has { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "marco-heal" => {
                if source_idx.is_none() { return Err("Marco ya no está en tu equipo.".to_string()); }
                let has = own_any(&|i, r| {
                    catalog_base_stars(data, &game.openings[i]).map(|b| stars_now(data, game, i, pid) < b).unwrap_or(false)
                });
                if !has { return Err("Marco: ningún aliado puede curarse.".to_string()); }
            }
            "death-note" => {
                if source_idx.is_none() { return Err("La fuente ya no está en tu equipo.".to_string()); }
            }
            "protect-buff" => {
                let Some(si) = source_idx else { return Err("Rukia ya no está en tu equipo.".to_string()) };
                if game.results[si].destroyed { return Err("Rukia ya no está en tu equipo.".to_string()); }
                let has_other = own_any(&|i, r| game.openings[i].id_string() != pending.id && !r.destroyed);
                if !has_other { return Err("Rukia: no tienes otras cartas aliadas que proteger.".to_string()); }
            }
            "newgate-quake" => {
                if source_idx.is_none() { return Err("Newgate ya no está en tu equipo.".to_string()); }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(rival) && !r.destroyed
                        && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
                });
                let has_inv = game.invoked[rival].iter().any(|inv| {
                    !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && !is_marco(data, &inv.card)
                });
                if !has_slot && !has_inv { return Err("El rival no tiene cartas a las que golpear.".to_string()); }
            }
            "switch-team-enemy" => {
                if source_idx.is_none() { return Err("Getou ya no está en tu equipo.".to_string()); }
                let max_stars = pp("maxStars", 2);
                let slot_ok = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(rival) && !r.destroyed
                        && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && stars_now(data, game, i, rival) <= max_stars).unwrap_or(false)
                });
                let inv_ok = game.invoked[rival].iter().any(|inv| {
                    !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && invoked_stars_now(data, game, inv, rival) <= max_stars
                });
                if !slot_ok && !inv_ok { return Err("Getou: el rival no tiene cartas de ese nivel o menos que puedas cambiar.".to_string()); }
            }
            "double-stars" => {
                let Some(si) = source_idx else { return Err("Annie ya no está en tu equipo.".to_string()); };
                if has_used_once(&game.results[si], "double-stars") {
                    return Err("Titán Femenino: solo 1 vez por partida.".to_string());
                }
            }
            "roll-stars-shield" => {
                if source_idx.is_none() { return Err("Yuujirou ya no está en tu equipo.".to_string()); }
            }
            "divide-stars" => {
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
                let last_round = state.turn_round == game.results.len() as i64 - 1;
                if !last_round && pending.limit == "oncePerRound" {
                    if let Some(si) = find_source_item(game, pid, &pending.id, false) {
                        if has_used_round(&game.results[si], "divide-stars", state.turn_round) {
                            return Err(format!("«{}»: solo 1 vez por ronda (sin límite en la ronda final).", pending.label));
                        }
                    }
                }
            }
            "geass-transfer" => {
                if !has_own(game, pid) || !has_own(game, rival) {
                    return Err(format!("«{}»: necesitas cartas propias y rivales.", pending.label));
                }
            }
            "bless-lowest-ally" => {
                if find_source_item(game, pid, &pending.id, true).is_none() {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                }
                let has_ally = own_any(&|_, r| !r.destroyed) || game.invoked[pid].iter().any(|inv| !inv.destroyed);
                if !has_ally { return Err(format!("«{}»: no tienes aliados vivos.", pending.label)); }
            }
            "rival-damage" | "destroy-planet" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                };
                if once_used(si) { return Err(format!("«{}»: solo 1 vez por partida.", pending.label)); }
                if eff == "rival-damage" {
                    let has_slot = rival_any(&|i, r| r.winner == Some(rival) && !r.destroyed
                        && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false));
                    let has_inv = game.invoked[rival].iter().any(|inv| !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()));
                    if !has_slot && !has_inv {
                        return Err(format!("«{}»: el rival no tiene cartas elegibles.", pending.label));
                    }
                }
            }
            _ => {}
        }
    }
    if pending.effect == "reroll-current" {
        let cur = &game.results[game.index];
        if cur.winner.is_some() || cur.unsold {
            return Err("El reroll solo vale durante una puja sin resolver.".to_string());
        }
    }
    if pending.effect == "ulquiorra-peek" {
        let cur = &game.results[game.index];
        let ok_flag = state.ulquiorra_peek[pid] == Some(game.index) || ulquiorra_target_index(game, pid) == Some(game.index);
        if !ok_flag || cur.winner.is_some() || cur.unsold {
            return Err("El cambio de Ulquiorra solo vale en la puja siguiente sin resolver.".to_string());
        }
    }
    if (pending.effect == "koro-teach") {
        let Some(si) = source_idx else {
            return Err("Koro-sensei ya no está en tu equipo.".to_string())
        };
        let koro_entry = game.openings[si].clone();
        let mut koro_r = game.results[si].clone();
        let koro_stars = card_stars(data, game, &koro_entry, pid, &mut koro_r);
        let has_ally = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && r.moved_from.is_none() && !r.invoked && !r.stolen_makima
                && game.openings.get(i).map(|o| {
                    let mut rc = r.clone();
                    card_stars(data, game, o, pid, &mut rc) < koro_stars
                }).unwrap_or(false)
        });
        if !has_ally {
            return Err("Koro-sensei: no hay cartas aliadas con menos estrellas que él.".to_string());
        }
    }
    if (pending.effect == "law-swap") {
        let law_idx = game.results.iter().enumerate()
            .find(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| o.id_string() == "13767").unwrap_or(false))
            .map(|(i, _)| i);
        let Some(li) = law_idx else {
            return Err("Law ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[li], "law-swap") {
            return Err("Intercambio de posición: solo 1 vez por partida.".to_string());
        }
    }
    if pending_source_destroyed(game, pid, &pending.id) {
        return Err("La carta fuente está destruida o convertida en galleta.".to_string());
    }
    if pending.effect == "win-current-auction" {
        let Some(si) = find_source_item(game, pid, &pending.id, true) else {
            return Err("Gojou ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "win-current-auction") {
            return Err("Infinito: solo 1 vez por partida.".to_string());
        }
        let current_ok = !game.finished
            && game.index < game.results.len()
            && !crate::state::is_resolved(&game.results[game.index]);
        if !current_ok {
            return Err("Infinito: solo vale durante una puja sin resolver.".to_string());
        }
        if !crate::state::can_player_win(game, pid, game.index) {
            return Err("Infinito: no tienes hueco o saldo para ganar la puja.".to_string());
        }
    }
    // Provocación (taunt): si hay provocadores vivos en el rival, estas
    // habilidades de un solo objetivo deben poder elegir a uno de ellos.
    if taunt_restriction_active(game, pid, &pending.effect)
        && taunt_legal_targets(data, game, state, pid, &pending.effect, Some(&pending.params), Some(&pending.id)).is_empty()
    {
        return Err(format!("😡 No puedes lanzar «{}»: la provocación enemiga no ofrece un objetivo válido.", pending.label));
    }
    {
        let eff = pending.effect.as_str();
        match eff {
            "poison-strike" | "burn-one" | "fire-strike" | "poison-one" | "burn-all-enemies" => {
                if collect_living_enemy_targets(data, game, pid).is_empty() {
                    return Err(format!("«{}»: el rival no tiene cartas elegibles.", pending.label));
                }
            }
            "taunt-burn-random" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err("Ace ya no está en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "taunt-burn-random") {
                    return Err("Puño de fuego: solo 1 vez por partida.".to_string());
                }
                let targets = if taunt_restriction_active(game, pid, "taunt-burn-random") {
                    taunt_legal_targets(data, game, state, pid, "taunt-burn-random", Some(&pending.params), Some(&pending.id))
                } else {
                    collect_living_enemy_targets(data, game, pid)
                };
                if targets.is_empty() {
                    return Err(format!("«{}»: no hay enemigos elegibles para quemar.", pending.label));
                }
            }
            "invoke-random-females" => {
                let any = data.characters.iter().any(|c| c.gender == "Female" && ability_for(data, c, None).is_some() && !already_summoned_or_owned(game, &c.id_string()));
                if !any {
                    return Err(format!("«{}»: no quedan personajes femeninos con habilidad por invocar.", pending.label));
                }
            }
            "clean-one-destroyed" => {
                let has = game.results.iter().any(|r| r.destroyed && r.destroyed_owner == Some(pid))
                    || game.invoked[pid].iter().any(|inv| inv.destroyed);
                if !has {
                    return Err(format!("«{}»: no tienes cartas eliminadas que limpiar.", pending.label));
                }
            }
            "clean-destroyed" => {
                let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                };
                if pending.limit == "oncePerGame" && has_used_once(&game.results[si], "clean-destroyed") {
                    return Err(format!("«{}»: solo 1 vez por partida.", pending.label));
                }
                let has = game.results.iter().any(|r| r.destroyed)
                    || game.invoked.iter().any(|list| list.iter().any(|inv| inv.destroyed));
                if !has {
                    return Err(format!("«{}»: no hay cartas eliminadas que limpiar.", pending.label));
                }
            }
            _ => {}
        }
    }
    // Coste desde el pendiente (como JS: ability.mana del pendiente, con
    // escalado Bankai y descuento Kuroko de la fuente si existe).
    let cost = pending_mana_cost(data, game, state, pid, &pending);
    if !state.is_unlimited[pid] && game.mana[pid] < cost {
        return Err(format!("Sin maná suficiente (necesitas {cost})."));
    }
    if !state.is_unlimited[pid] {
        game.mana[pid] -= cost;
    }
    // Kise (perfect-copy): captura la próxima manual del rival con su maná efectivo pagado.
    if state.perfect_copy_armed[1 - pid] {
        let kise_idx = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(1 - pid)
                && !r.destroyed
                && game.openings.get(*i).map(|o| has_effect(data, o, "perfect-copy") || r.copied_passive.as_deref() == Some("perfect-copy")).unwrap_or(false)
        }).map(|(i, _)| i);
        if let Some(ki) = kise_idx {
            state.perfect_copy_armed[1 - pid] = false;
            let mut params = pending.params.clone();
            params.insert("__fixedMana".to_string(), cost);
            state.perfect_copy_queue[1 - pid] = Some(PendingAbility {
                id: game.openings[ki].id_string(),
                effect: pending.effect.clone(),
                label: pending.label.clone(),
                desc: pending.desc.clone(),
                mana: Some(cost),
                params,
                limit: "unlimited".to_string(),
                trigger: "manual".to_string(),
            });
        }
    }
    // Hook Nagisa: cada activación manual pagada de su equipo le da +1★.
    {
        let nag_indices: Vec<usize> = game
            .results
            .iter()
            .enumerate()
            .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
            .filter(|(i, _)| game.openings.get(*i).map(|o| has_effect(data, o, "nagisa-observer")).unwrap_or(false))
            .map(|(i, _)| i)
            .collect();
        for idx in nag_indices {
            let entry_clone = game.openings[idx].clone();
            let mut r = game.results[idx].clone();
            add_card_stars(data, game, &entry_clone, pid, &mut r, 1);
            game.results[idx] = r;
        }
        for inv in game.invoked[pid].iter_mut() {
            if !inv.destroyed && has_effect(data, &inv.card, "nagisa-observer") {
                inv.star_delta += 1;
            }
        }
    }
    // Consumir el pendiente: las ilimitadas siguen disponibles (el JS las
    // re-renderiza cada turno); las de límite vuelven al refrescar la ronda.
    if pending_index < state.pending[pid].len() {
        let used = state.pending[pid].remove(pending_index);
        if used.limit == "unlimited" && living_owned(game, pid, &used.id) {
            state.pending[pid].push(used);
        }
    }
    state.events.push(format!("Jugador {} usa «{}»", pid + 1, pending.label));
    let p = |key: &str, def: i64| -> i64 {
        pending.params.get(key).copied().unwrap_or_else(|| param_default(data, &pending.effect, key, def))
    };
    match pending.effect.as_str() {
        "self-taunt" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err("La carta ya no está en tu equipo.".to_string());
            };
            game.results[si].taunt = true;
            let entry_c = game.openings[si].clone();
            log_hist2(state, game, HistoryEntry {
                typ: "taunt".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "bless-lowest-ally" => {
            if find_source_item(game, pid, &pending.id, true).is_none() {
                return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
            }
            let stars = p("stars", 2).max(0);
            let mut best: Option<(bool, usize, i64, CardData)> = None;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(pid) || r.destroyed { continue; }
                let Some(o) = game.openings.get(i).cloned() else { continue; };
                let s = stars_now(data, game, i, pid);
                if best.as_ref().map(|b| s < b.2).unwrap_or(true) {
                    best = Some((false, i, s, o));
                }
            }
            for idx in 0..game.invoked[pid].len() {
                let inv = game.invoked[pid][idx].clone();
                if inv.destroyed { continue; }
                let s = invoked_stars_now(data, game, &inv, pid);
                if best.as_ref().map(|b| s < b.2).unwrap_or(true) {
                    best = Some((true, idx, s, inv.card.clone()));
                }
            }
            let Some((is_inv, idx, _s, card)) = best else {
                return Err(format!("«{}»: no tienes aliados vivos.", pending.label));
            };
            if is_inv {
                add_invoked_stars(data, game, pid, idx, stars);
            } else {
                let mut r = game.results[idx].clone();
                add_card_stars(data, game, &card, pid, &mut r, stars);
                game.results[idx] = r;
            }
            log_hist2(state, game, HistoryEntry { typ: "ally-buff".to_string(), pid: Some(pid), name: Some(card.name.clone()), anime: Some(card.anime.clone()), round: game.index as i64 + 1, label: Some(pending.label.clone()), amount: Some(stars), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "destroy-planet" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
            };
            if pending.limit == "oncePerGame" { mark_used_once(&mut game.results[si], "destroy-planet"); }
            game.planet_destroyed = true;
            let e = game.openings[si].clone();
            log_hist2(state, game, HistoryEntry { typ: "planet-destroyed".to_string(), pid: Some(pid), name: Some(e.name.clone()), anime: Some(e.anime.clone()), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "taunt-burn-random" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err("Ace ya no está en tu equipo.".to_string());
            };
            if pending.limit == "oncePerGame" {
                mark_used_once(&mut game.results[si], "taunt-burn-random");
            }
            game.results[si].taunt = true;
            let src_entry = game.openings[si].clone();
            log_hist2(state, game, HistoryEntry {
                typ: "taunt".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(src_entry.name.clone()), anime: Some(src_entry.anime.clone()),
                effect: Some(pending.effect.clone()), ..Default::default()
            });
            let targets = if taunt_restriction_active(game, pid, "taunt-burn-random") {
                taunt_legal_targets(data, game, state, pid, "taunt-burn-random", Some(&pending.params), Some(&pending.id))
            } else {
                collect_living_enemy_targets(data, game, pid)
            };
            if targets.is_empty() {
                return Ok(ActivationOutcome::Direct);
            }
            let pick = ((rng() * targets.len() as f64).floor() as usize).min(targets.len() - 1);
            let owner = 1 - pid;
            match targets[pick] {
                TauntTarget::Slot(ti) => {
                    game.results[ti].burn_turns = 3;
                    let t_entry = game.openings[ti].clone();
                    log_hist2(state, game, HistoryEntry {
                        typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                        label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()),
                        effect: Some(pending.effect.clone()), ..Default::default()
                    });
                }
                TauntTarget::Invoked(inv_idx) => {
                    game.invoked[owner][inv_idx].burn_turns = 3;
                    let t_entry = game.invoked[owner][inv_idx].card.clone();
                    log_hist2(state, game, HistoryEntry {
                        typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                        label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()),
                        effect: Some(pending.effect.clone()), ..Default::default()
                    });
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "burn-all-enemies" => {
            let owner = 1 - pid;
            let slot_targets: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed
                    && game.openings.get(*i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            for ti in slot_targets {
                game.results[ti].burn_turns = 3;
                let t_entry = game.openings[ti].clone();
                log_hist2(state, game, HistoryEntry {
                    typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()),
                    effect: Some(pending.effect.clone()), ..Default::default()
                });
            }
            let inv_len = game.invoked[owner].len();
            for j in 0..inv_len {
                if game.invoked[owner][j].destroyed || is_untargetable(data, &game.invoked[owner][j].card, &RoundResult::default()) { continue; }
                game.invoked[owner][j].burn_turns = 3;
                let t_entry = game.invoked[owner][j].card.clone();
                log_hist2(state, game, HistoryEntry {
                    typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()),
                    effect: Some(pending.effect.clone()), ..Default::default()
                });
            }
            Ok(ActivationOutcome::Direct)
        }
        "invoke-random-females" => {
            let mut candidates: Vec<CardData> = data.characters.iter()
                .filter(|c| c.gender == "Female" && ability_for(data, c, None).is_some() && !already_summoned_or_owned(game, &c.id_string()))
                .cloned().collect();
            for _ in 0..3 {
                if candidates.is_empty() { break; }
                let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
                let card = candidates.remove(pick);
                push_invoked(data, game, state, pid, card.clone());
                grant_ai_on_join(data, game, pid, &card);
                fire_join_effects(data, game, state, pid, &card, rng);
                log_hist2(state, game, HistoryEntry {
                    typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                    label: Some(pending.label.clone()), name: Some(card.name.clone()), anime: Some(card.anime.clone()),
                    effect: Some(pending.effect.clone()), ..Default::default()
                });
            }
            Ok(ActivationOutcome::Direct)
        }
        "clean-destroyed" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
            };
            if pending.limit == "oncePerGame" {
                mark_used_once(&mut game.results[si], "clean-destroyed");
            }
            let mut cleaned = 0i64;
            for i in 0..game.results.len() {
                if game.results[i].destroyed {
                    game.results[i] = RoundResult { unsold: true, ..Default::default() };
                    cleaned += 1;
                }
            }
            for owner in 0..2usize {
                let before = game.invoked[owner].len();
                game.invoked[owner].retain(|inv| !inv.destroyed);
                cleaned += (before - game.invoked[owner].len()) as i64;
            }
            log_hist2(state, game, HistoryEntry {
                typ: "clean-destroyed".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(cleaned), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "steal-mana" => {
            let Some(si) = source_idx else { return Err("Marin ya no está en tu equipo.".to_string()) };
            {
                let r = &mut game.results[si];
                if pending.limit == "oncePerGame" {
                    mark_used_once(r, "steal-mana");
                } else {
                    mark_used_round(r, "steal-mana", state.turn_round);
                }
            }
            let stolen = p("amount", 1).min(game.mana[1 - pid].max(0));
            game.mana[1 - pid] -= stolen;
            log_hist2(state, game, HistoryEntry { typ: "steal-mana".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(stolen), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "bankai" => {
            let Some(si) = source_idx else { return Err("Ichigo ya no está en tu equipo.".to_string()) };
            let entry_clone = game.openings[si].clone();
            let mut r = game.results[si].clone();
            r.bankai_uses += 1;
            mark_used_round(&mut r, "bankai", state.turn_round);
            let uses = r.bankai_uses;
            let gain = p("start", 1) + (r.bankai_uses - 1) * p("step", 1);
            add_card_stars(data, game, &entry_clone, pid, &mut r, gain);
            game.results[si] = r;
            log_hist2(state, game, HistoryEntry { typ: "bankai".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(entry_clone.name.clone()), anime: Some(entry_clone.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(gain), uses: Some(uses), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "yumeko-roll" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err("Yumeko ya no está en tu equipo.".to_string());
            };
            let sides = p("sides", 13).max(2);
            let needed = p("needed", 13).max(1);
            let stars = p("stars", 10).max(0);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let src_entry = game.openings[si].clone();
            if roll == needed {
                let entry_clone = src_entry.clone();
                let mut r = game.results[si].clone();
                add_card_stars(data, game, &entry_clone, pid, &mut r, stars);
                r.shield = true;
                game.results[si] = r;
            }
            log_hist2(state, game, HistoryEntry { typ: "yumeko-roll".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(src_entry.name.clone()), anime: Some(src_entry.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(roll), sides: Some(sides), needed: Some(needed), stars: Some(stars), won: roll == needed, ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "karasuma-drill" => {
            let drill = p("stars", 1).max(0);
            let own_indices: Vec<usize> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
                .map(|(i, _)| i)
                .collect();
            let mut drill_count = own_indices.len() as i64;
            for idx in own_indices {
                let entry_clone = game.openings[idx].clone();
                let mut r = game.results[idx].clone();
                add_card_stars(data, game, &entry_clone, pid, &mut r, drill);
                game.results[idx] = r;
            }
            for inv in game.invoked[pid].iter_mut() {
                if !inv.destroyed {
                    inv.star_delta += drill;
                    drill_count += 1;
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "karasuma-drill".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(drill), count: Some(drill_count), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "extend-slots" => {
            if let Some(si) = source_idx {
                mark_used_once(&mut game.results[si], "extend-slots");
            }
            game.max_items += p("slots", 1);
            log_hist2(state, game, HistoryEntry { typ: "extend".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(p("slots", 1)), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "coin-steal-money" => {
            let heads = rng() < 0.5;
            if heads {
                game.money_bonus[pid] += p("amount", 5);
            } else {
                let saldo = crate::state::saldo_before(game, pid, game.results.len()).max(0);
                let loss = p("loseAmount", 2).min(saldo);
                game.money_bonus[pid] -= loss;
            }
            log_hist2(state, game, HistoryEntry { typ: "reze-coin".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), coin: Some(if heads { "cara".to_string() } else { "cruz".to_string() }), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "protect-all-destroy-self" => {
            let Some(si) = source_idx else { return Err("Darkness ya no está en tu equipo.".to_string()) };
            let own_ids: Vec<String> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
                .filter_map(|(i, _)| game.openings.get(i).map(|o| o.id_string()))
                .collect();
            for id in own_ids {
                if !state.protected_ids[pid].contains(&id) {
                    state.protected_ids[pid].push(id);
                }
            }
            let dark_entry = game.openings[si].clone();
            clear_won_result(data, game, si, rng);
            log_hist2(state, game, HistoryEntry { typ: "darkness".to_string(), pid: Some(pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(dark_entry.name.clone()), anime: Some(dark_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "reroll-current" | "ulquiorra-peek" => {
            let idx = game.index;
            let old_name = game.openings.get(idx).map(|c| c.name.clone()).unwrap_or_default();
            if let Some(repl) = random_pool_char(data, game, rng, &|_: &CardData| true, Some(idx)) {
                let repl_name = repl.name.clone();
                let repl_anime = repl.anime.clone();
                game.openings[idx] = repl;
                log_hist2(state, game, HistoryEntry { typ: "reroll".to_string(), pid: Some(pid), round: idx as i64 + 1, label: Some(pending.label.clone()), name: Some(format!("{old_name} → {repl_name}")), anime: Some(repl_anime), effect: Some(pending.effect.clone()), ..Default::default() });
                crate::state::clear_result(game, idx);
                let initial = if game.mode == "blind" { 0 } else { 1 };
                game.bids[idx] = [initial, initial];
            }
            if pending.effect == "ulquiorra-peek" {
                state.ulquiorra_peek[pid] = None;
            }
            Ok(ActivationOutcome::Direct)
        }
        "switch-team-self" => {
            let Some(si) = source_idx else { return Err("Sasuke ya no está en tu equipo.".to_string()) };
            let sw_entry = game.openings[si].clone();
            let r = &mut game.results[si];
            r.moved_from = Some(pid);
            r.slot_freed = true;
            move_card_result(r, 1 - pid);
            log_hist2(state, game, HistoryEntry { typ: "sasuke-switch".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(sw_entry.name.clone()), anime: Some(sw_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "silence-rival" => {
            state.silenced[1 - pid] = true;
            log_hist2(state, game, HistoryEntry { typ: "silence".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "social-pressure" => {
            if let Some(si) = source_idx { mark_used_once(&mut game.results[si], "social-pressure"); }
            game.team_bonus_slots[1 - pid] = (game.team_bonus_slots[1 - pid] - 1).max(0);
            log_hist2(state, game, HistoryEntry { typ: "social-pressure".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(1), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "star-platinum" => {
            if let Some(si) = source_idx { mark_used_once(&mut game.results[si], "star-platinum"); }
            state.silenced[1 - pid] = true;
            state.next_purchase_star_penalty[1 - pid] += 1;
            log_hist2(state, game, HistoryEntry { typ: "star-platinum".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "anti-magic" => {
            if let Some(si) = source_idx { mark_used_once(&mut game.results[si], "anti-magic"); }
            state.manual_cost_plus[1 - pid] += 1;
            log_hist2(state, game, HistoryEntry { typ: "anti-magic".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "magic-donut" => {
            let Some(si) = source_idx else { return Err("Shinobu ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[si], "magic-donut");
            game.money_bonus[pid] -= 5;
            let roll = 1 + (rng() * 2.0).floor() as i64;
            if roll == 1 {
                game.max_mana[pid] += 1;
                game.mana[pid] += 1;
            } else {
                let entry_clone = game.openings[si].clone();
                let mut r = game.results[si].clone();
                add_card_stars(data, game, &entry_clone, pid, &mut r, 1);
                game.results[si] = r;
            }
            log_hist2(state, game, HistoryEntry { typ: "magic-donut".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(roll), sides: Some(2), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "cavalry-charge" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid,
            effect: pending.effect.clone(),
            label: pending.label.clone(),
            desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()),
            phase: Some("ally".to_string()),
            params: pending.params.clone(),
            mana_cost: cost,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        })),
        "purge-invoked" => {
            let immortal_inv = |c: &InvokedCard| is_immortal(data, &c.card, &RoundResult::default());
            let purged_names: Vec<String> = game.invoked[1 - pid].iter().filter(|c| !c.destroyed && !immortal_inv(c)).map(|c| c.card.name.clone()).collect();
            let purged_count = purged_names.len() as i64;
            game.invoked[1 - pid].retain(|c| c.destroyed || immortal_inv(c)); // la inmortalidad nunca se destruye
            log_hist2(state, game, HistoryEntry { typ: "purge".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), count: Some(purged_count), names: Some(purged_names.join(", ")), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "saitama-punch" => {
            let owner = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "saitama-punch");
            let legal = if restrict { taunt_legal_targets(data, game, state, pid, "saitama-punch", Some(&pending.params), Some(&pending.id)) } else { Vec::new() };
            let mut best: Option<usize> = None;
            let mut best_stars = -1i64;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(owner) || r.destroyed || r.shield || state.protected_ids[owner].contains(&game.openings[i].id_string()) { continue; }
                if restrict && !legal.iter().any(|t| *t == TauntTarget::Slot(i)) { continue; }
                let entry_c = game.openings[i].clone();
                if is_immortal(data, &entry_c, r) || is_untargetable(data, &entry_c, r) { continue; }
                let mut rc = r.clone();
                let st = card_stars(data, game, &entry_c, owner, &mut rc);
                let better = st > best_stars || (st == best_stars && best.map(|b| r.price.unwrap_or(0) > game.results[b].price.unwrap_or(0)).unwrap_or(false));
                if better { best = Some(i); best_stars = st; }
            }
            match best {
                Some(i) => {
                    let t_entry = game.openings[i].clone();
                    clear_won_result(data, game, i, rng);
                    log_hist2(state, game, HistoryEntry { typ: "saitama-punch".to_string(), pid: Some(pid), target_pid: Some(owner), round: i as i64 + 1, label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                    Ok(ActivationOutcome::Direct)
                }
                None => Err("El rival no tiene cartas eliminables.".to_string()),
            }
        }
        "delete-cheapest-rival" => {
            let owner = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "delete-cheapest-rival");
            let legal = if restrict { taunt_legal_targets(data, game, state, pid, "delete-cheapest-rival", Some(&pending.params), Some(&pending.id)) } else { Vec::new() };
            let mut best: Option<usize> = None;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(owner) || r.destroyed || r.shield || state.protected_ids[owner].contains(&game.openings[i].id_string()) { continue; }
                if restrict && !legal.iter().any(|t| *t == TauntTarget::Slot(i)) { continue; }
                let entry_c = game.openings[i].clone();
                if is_immortal(data, &entry_c, r) || is_untargetable(data, &entry_c, r) { continue; }
                if best.map(|b| r.price.unwrap_or(0) < game.results[b].price.unwrap_or(0)).unwrap_or(true) { best = Some(i); }
            }
            match best {
                Some(i) => {
                    let t_entry = game.openings[i].clone();
                    clear_won_result(data, game, i, rng);
                    log_hist2(state, game, HistoryEntry { typ: "delete".to_string(), pid: Some(pid), target_pid: Some(owner), round: i as i64 + 1, label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                    Ok(ActivationOutcome::Direct)
                }
                None => Err("El rival no tiene cartas eliminables.".to_string()),
            }
        }
        "delete-random-rival" => {
            let owner = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "delete-random-rival");
            let legal = if restrict { taunt_legal_targets(data, game, state, pid, "delete-random-rival", Some(&pending.params), Some(&pending.id)) } else { Vec::new() };
            let pool: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| r.winner == Some(owner) && !r.destroyed && game.openings.get(*i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)).filter(|(i, _)| !restrict || legal.iter().any(|t| *t == TauntTarget::Slot(*i))).map(|(i, _)| i).collect();
            if pool.is_empty() { return Err("El rival no tiene cartas borrables.".to_string()); }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            let tid = game.openings[pick].id_string();
            if state.protected_ids[owner].contains(&tid) || game.results[pick].protected {
                // Protegida: se salva sin efecto (sin log en el core).
            } else if game.results[pick].shield {
                game.results[pick].shield = false;
                let pick_entry = game.openings[pick].clone();
                trigger_shield_burst(data, game, &state.protected_ids, owner, &pick_entry, Some(pick), rng);
            } else {
                let t_entry = game.openings[pick].clone();
                clear_won_result(data, game, pick, rng);
                log_hist2(state, game, HistoryEntry { typ: "delete".to_string(), pid: Some(pid), target_pid: Some(owner), round: pick as i64 + 1, label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "explosion-both" => {
            let owner = 1 - pid;
            let can_hit = p("canHitUntargetable", 0) > 0;
            let source_idx = find_source_item(game, pid, &pending.id, false);
            let mut pool: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed && !r.shield && !state.protected_ids[owner].contains(&game.openings[*i].id_string()) && game.openings.get(*i).map(|o| !is_immortal(data, o, r) && (can_hit || !is_untargetable(data, o, r))).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            pool.extend(game.results.iter().enumerate().filter(|(i, r)| {
                Some(*i) != source_idx && r.winner == Some(pid) && !r.destroyed && !state.protected_ids[pid].contains(&game.openings[*i].id_string()) && game.openings.get(*i).map(|o| !is_immortal(data, o, r)).unwrap_or(false)
            }).map(|(i, _)| i));
            if pool.is_empty() { return Err("No hay cartas eliminables.".to_string()); }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            if pending.limit == "oncePerGame" {
                if let Some(si) = source_idx {
                    mark_used_once(&mut game.results[si], "explosion-both");
                }
            }
            let pick_entry = game.openings[pick].clone();
            let pick_owner = game.results[pick].winner.unwrap_or(pid);
            clear_won_result(data, game, pick, rng);
            log_hist2(state, game, HistoryEntry { typ: "explosion".to_string(), pid: Some(pid), target_pid: Some(pick_owner), round: pick as i64 + 1, label: Some(pending.label.clone()), name: Some(pick_entry.name.clone()), anime: Some(pick_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "coin-toss" => {
            let heads = rng() < 0.5;
            log_hist2(state, game, HistoryEntry { typ: "coin".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some("Saitama".to_string()), effect: Some(pending.effect.clone()), coin: Some(if heads { "cara".to_string() } else { "cruz".to_string() }), ..Default::default() });
            if heads {
                Ok(ActivationOutcome::NeedsTargeting(Targeting {
                    pid,
                    effect: "coin-delete".to_string(),
                    label: pending.label.clone(),
                    desc: pending.desc.clone(),
                    source_id: Some(pending.id.clone()),
                    phase: None,
                    params: pending.params.clone(),
                    mana_cost: 0,
                    first_index: None,
                    remaining: 0,
                    picks: Vec::new(),
                }))
            } else {
                Ok(ActivationOutcome::Direct)
            }
        }
        "transform-own" => {
            let targets: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| o.id_string() != "mal-2455" && !state.protected_ids[pid].contains(&o.id_string())).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            if targets.is_empty() { return Ok(ActivationOutcome::Direct); }
            let target = targets[((rng() * targets.len() as f64).floor() as usize).min(targets.len() - 1)];
            let min_stars = p("minStars", 1);
            let repl = exchange_pool_char(data, game, rng, &|cand: &CardData| {
                ability_for(data, cand, None).is_some()
                    && data.characters.iter().position(|c| c.id_string() == cand.id_string()).map(|pos| crate::state::base_stars_for_index(data, pos) >= min_stars).unwrap_or(false)
            }, Some(target));
            if let Some(card) = repl {
                let t_name = game.openings[target].name.clone();
                let c_name = card.name.clone();
                let c_anime = card.anime.clone();
                game.openings[target] = card;
                log_hist2(state, game, HistoryEntry { typ: "transform".to_string(), pid: Some(pid), round: target as i64 + 1, label: Some(pending.label.clone()), name: Some(format!("{t_name} → {c_name}")), anime: Some(c_anime), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "peek-next" => {
            state.peek_next[pid] = true;
            log_hist2(state, game, HistoryEntry { typ: "ability-use".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "law-swap" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else { return Err("Law ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[si], "law-swap");
            Ok(ActivationOutcome::NeedsTargeting(Targeting {
                pid,
                effect: "law-swap".to_string(),
                label: pending.label.clone(),
                desc: pending.desc.clone(),
                source_id: Some(pending.id.clone()),
                phase: Some("first".to_string()),
                params: pending.params.clone(),
                mana_cost: cost,
                first_index: None,
                remaining: 0,
                picks: Vec::new(),
            }))
        }
        "send-last-won" => {
            let Some(usopp_idx) = find_source_item(game, pid, "724", true) else { return Ok(ActivationOutcome::Direct) };
            let gift = game.results.iter().enumerate().filter(|(i, r)| *i > usopp_idx && r.winner == Some(pid)).map(|(i, _)| i).max();
            if let Some(g) = gift {
                let g_entry = game.openings[g].clone();
                game.results[g].moved_from = Some(pid);
                game.results[g].slot_freed = true;
                move_card_result(&mut game.results[g], 1 - pid);
                log_hist2(state, game, HistoryEntry { typ: "usopp-send".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: g as i64 + 1, label: Some(pending.label.clone()), name: Some(g_entry.name.clone()), anime: Some(g_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "pay5-invoke-ally" => {
            let max_stars = p("maxStars", 2);
            let picked = random_pool_char(data, game, rng, &|cand: &CardData| {
                data.characters.iter().position(|c| c.id_string() == cand.id_string()).map(|pos| crate::state::base_stars_for_index(data, pos) <= max_stars).unwrap_or(false)
            }, Some(game.index));
            match picked {
                None => Ok(ActivationOutcome::Direct),
                Some(card) => {
                    game.money_bonus[pid] -= p("cost", 5);
                    let joined = card.clone();
                    grant_ai_on_join(data, game, pid, &joined);
                    push_invoked(data, game, state, pid, card);
                    fire_join_effects(data, game, state, pid, &joined, rng);
                    log_hist2(state, game, HistoryEntry { typ: "wiz-invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(joined.name.clone()), anime: Some(joined.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(p("cost", 5)), ..Default::default() });
                    Ok(ActivationOutcome::Direct)
                }
            }
        }
        "split-money" => {
            let len = game.results.len();
            let s0 = crate::state::saldo_before(game, 0, len);
            let s1 = crate::state::saldo_before(game, 1, len);
            let total = s0 + s1;
            let owner_target = total.div_euclid(2) + if total % 2 != 0 { 1 } else { 0 };
            let rival_target = total.div_euclid(2);
            game.money_bonus[pid] += owner_target - if pid == 0 { s0 } else { s1 };
            game.money_bonus[1 - pid] += rival_target - if pid == 0 { s1 } else { s0 };
            log_hist2(state, game, HistoryEntry { typ: "split-money".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount0: Some(owner_target), amount1: Some(rival_target), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "manual-dice-money" => {
            let sides = p("sides", 6).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            game.money_bonus[pid] += roll;
            log_hist2(state, game, HistoryEntry { typ: "dice".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some("Bulma".to_string()), effect: Some(pending.effect.clone()), roll: Some(roll), sides: Some(sides), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "invoke-pikachu" => {
            let Some(ash_idx) = find_source_item(game, pid, &pending.id, true) else { return Err("Ash ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[ash_idx], "invoke-pikachu");
            if let Some(pika) = data.characters.iter().find(|c| c.id_string() == "mal-3891").cloned() {
                grant_ai_on_join(data, game, pid, &pika);
                push_invoked(data, game, state, pid, pika.clone());
                fire_join_effects(data, game, state, pid, &pika, rng);
                log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(pika.name.clone()), anime: Some(pika.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "invoke-puck" => {
            let Some(emilia_idx) = find_source_item(game, pid, &pending.id, true) else { return Err("Emilia ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[emilia_idx], "invoke-puck");
            if let Some(puck) = data.characters.iter().find(|c| c.id_string() == "mal-137541").cloned() {
                grant_ai_on_join(data, game, pid, &puck);
                push_invoked(data, game, state, pid, puck.clone());
                fire_join_effects(data, game, state, pid, &puck, rng);
                log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(puck.name.clone()), anime: Some(puck.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "invoke-sukuna" => {
            let Some(yuuji_idx) = find_source_item(game, pid, &pending.id, true) else { return Err("Yuuji ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[yuuji_idx], "invoke-sukuna");
            if let Some(sukuna) = data.characters.iter().find(|c| c.id_string() == "mal-175198").cloned() {
                grant_ai_on_join(data, game, pid, &sukuna);
                push_invoked(data, game, state, pid, sukuna.clone());
                fire_join_effects(data, game, state, pid, &sukuna, rng);
                log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(sukuna.name.clone()), anime: Some(sukuna.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "newgate-quake" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else { return Err("Newgate ya no está en tu equipo.".to_string()) };
            let dmg = p("damage", 3).max(0);
            let count = p("count", 2).max(0) as usize;
            let owner = 1 - pid;
            let mut pool: Vec<TauntTarget> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(owner) || r.destroyed { continue; }
                let Some(o) = game.openings.get(i) else { continue; };
                if is_untargetable(data, o, r) || is_marco(data, o) { continue; }
                pool.push(TauntTarget::Slot(i));
            }
            for (j, inv) in game.invoked[owner].iter().enumerate() {
                if inv.destroyed || is_untargetable(data, &inv.card, &RoundResult::default()) || is_marco(data, &inv.card) { continue; }
                pool.push(TauntTarget::Invoked(j));
            }
            let reflect = Some(ReflectSource { index: si, reflecting: false });
            let mut hits: i64 = 0;
            let mut destroyed_count: i64 = 0;
            for _ in 0..count {
                if pool.is_empty() { break; }
                let pick_idx = ((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1);
                let pick = pool.remove(pick_idx);
                hits += 1;
                match pick {
                    TauntTarget::Slot(i) => {
                        if damage_card_stars(data, game, &state.protected_ids, i, dmg, false, reflect.clone(), rng) { destroyed_count += 1; }
                    }
                    TauntTarget::Invoked(j) => {
                        if damage_invoked_stars(data, game, &state.protected_ids, owner, j, dmg, rng) { destroyed_count += 1; }
                    }
                }
            }
            log_hist2(state, game, HistoryEntry {
                typ: "newgate-quake".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(dmg), count: Some(hits),
                destroyed: destroyed_count > 0, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "double-stars" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else { return Err("Annie ya no está en tu equipo.".to_string()) };
            let entry_c = game.openings[si].clone();
            let mut r = game.results[si].clone();
            let now = card_stars(data, game, &entry_c, pid, &mut r);
            let mult = p("mult", 2).max(0);
            add_card_stars(data, game, &entry_c, pid, &mut r, now * (mult - 1).max(0));
            let prev_mult = if r.star_mult > 0 { r.star_mult } else { 1 };
            r.star_mult = prev_mult.saturating_mul(mult);
            mark_used_once(&mut r, "double-stars");
            game.results[si] = r;
            log_hist2(state, game, HistoryEntry {
                typ: "double-stars".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(now), mult: Some(mult), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "roll-stars-shield" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else { return Err("Yuujirou ya no está en tu equipo.".to_string()) };
            let stars = p("stars", 67).max(0);
            let shield_gain = p("shield", 1) > 0;
            let entry_c = game.openings[si].clone();
            let mut r = game.results[si].clone();
            add_card_stars(data, game, &entry_c, pid, &mut r, stars);
            if shield_gain { r.shield = true; }
            game.results[si] = r;
            log_hist2(state, game, HistoryEntry {
                typ: "stars-shield".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()),
                name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                amount: Some(stars), shield: shield_gain, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "titan-form" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else { return Err("El titular ya no está en tu equipo.".to_string()) };
            mark_used_once(&mut game.results[si], "titan-form");
            let entry_c = game.openings[si].clone();
            let mut r = game.results[si].clone();
            let now = card_stars(data, game, &entry_c, pid, &mut r);
            let gain = now * (p("mult", 3) - 1).max(0);
            add_card_stars(data, game, &entry_c, pid, &mut r, gain);
            game.results[si] = r;
            log_hist2(state, game, HistoryEntry { typ: "titan-form".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(now), mult: Some(p("mult", 3)), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "retumbar" => {
            let source_idx = find_source_item(game, pid, &pending.id, false);
            let dmg = p("damage", 1);
            let owner = 1 - pid;
            let reflect = source_idx.map(|si| ReflectSource { index: si, reflecting: false });
            let won_indices: Vec<usize> = game.results.iter().enumerate().filter(|(_, r)| r.winner == Some(owner) && !r.destroyed).map(|(i, _)| i).collect();
            let mut hits: i64 = won_indices.len() as i64;
            let mut destroyed_count: i64 = 0;
            for idx in won_indices {
                if damage_card_stars(data, game, &state.protected_ids, idx, dmg, false, reflect.clone(), rng) { destroyed_count += 1; }
            }
            for idx in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][idx].clone();
                if inv.destroyed { continue; }
                hits += 1;
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, owner, &mut pseudo);
                if stars_now - dmg <= 0 {
                    if destroy_invoked(data, game, owner, idx, Some(stars_now), rng) { destroyed_count += 1; }
                } else if is_sanji_card(data, &inv.card, &pseudo) {
                    game.invoked[owner][idx].star_delta -= dmg;
                } else {
                    let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
                    game.invoked[owner][idx].stars = Some(base - dmg);
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "retumbar".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(dmg), count: Some(hits), destroyed: destroyed_count > 0, ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "crush-below" => {
            let Some(holder_idx) = find_source_item(game, pid, &pending.id, false) else { return Err("Ya no está en tu equipo.".to_string()) };
            let limit = p("starsLimit", 0);
            let owner = 1 - pid;
            let holder_entry = game.openings[holder_idx].clone();
            let mut holder_r = game.results[holder_idx].clone();
            let holder_stars = card_stars(data, game, &holder_entry, pid, &mut holder_r);
            let reflect = Some(ReflectSource { index: holder_idx, reflecting: false });
            let won_indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed && game.openings.get(*i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            let mut destroyed_count: i64 = 0;
            let mut shield_saved: i64 = 0;
            for idx in won_indices {
                let entry_c = game.openings[idx].clone();
                let mut rc = game.results[idx].clone();
                let target_stars = card_stars(data, game, &entry_c, owner, &mut rc);
                let qualifies = if limit > 0 { target_stars <= limit } else { target_stars < holder_stars };
                if qualifies {
                    let absorbed = absorbs_directed(&state.protected_ids, owner, &entry_c, &game.results[idx].clone());
                    if damage_card_stars(data, game, &state.protected_ids, idx, target_stars.max(1), false, reflect.clone(), rng) { destroyed_count += 1; }
                    else if absorbed { shield_saved += 1; }
                }
            }
            for idx in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][idx].clone();
                if inv.destroyed || is_immortal(data, &inv.card, &RoundResult::default()) || is_untargetable(data, &inv.card, &RoundResult::default()) { continue; } // la inmortalidad nunca se destruye
                if is_marco(data, &inv.card) { continue; }
                if absorb_invoked_hit(data, game, &state.protected_ids, owner, idx, rng) {
                    shield_saved += 1;
                    continue;
                }
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, owner, &mut pseudo);
                let qualifies = if limit > 0 { stars_now <= limit } else { stars_now < holder_stars };
                if qualifies {
                    if destroy_invoked(data, game, owner, idx, Some(stars_now), rng) { destroyed_count += 1; }
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "crush-below".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), count: Some(destroyed_count), limit: Some(if limit > 0 { limit } else { holder_stars }), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "galaxy-impact" => {
            let source_idx = find_source_item(game, pid, &pending.id, false);
            if let Some(si) = source_idx {
                mark_used_once(&mut game.results[si], "galaxy-impact");
            }
            let dmg = p("damage", 3);
            let owner = 1 - pid;
            let reflect = source_idx.map(|si| ReflectSource { index: si, reflecting: false });
            let won_indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed && game.openings.get(*i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            let mut hits: i64 = 0;
            let mut destroyed_count: i64 = 0;
            for idx in won_indices {
                let entry_c = game.openings[idx].clone();
                let absorbed = absorbs_directed(&state.protected_ids, owner, &entry_c, &game.results[idx].clone());
                if damage_card_stars(data, game, &state.protected_ids, idx, dmg, false, reflect.clone(), rng) { destroyed_count += 1; hits += 1; }
                else if !absorbed { hits += 1; }
            }
            for idx in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][idx].clone();
                if inv.destroyed || is_immortal(data, &inv.card, &RoundResult::default()) || is_untargetable(data, &inv.card, &RoundResult::default()) { continue; } // la inmortalidad nunca se destruye
                if is_marco(data, &inv.card) { continue; }
                if absorb_invoked_hit(data, game, &state.protected_ids, owner, idx, rng) {
                    continue;
                }
                hits += 1;
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, owner, &mut pseudo);
                if stars_now - dmg <= 0 {
                    if destroy_invoked(data, game, owner, idx, Some(stars_now), rng) { destroyed_count += 1; }
                } else if is_sanji_card(data, &inv.card, &pseudo) {
                    game.invoked[owner][idx].star_delta -= dmg;
                } else {
                    let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
                    game.invoked[owner][idx].stars = Some(base - dmg);
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "galaxy-impact".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(dmg), count: Some(hits), destroyed: destroyed_count > 0, ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "geass-transfer" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid,
            effect: pending.effect.clone(),
            label: pending.label.clone(),
            desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()),
            phase: Some("ally".to_string()),
            params: pending.params.clone(),
            mana_cost: cost,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        })),
        "koro-teach" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid,
            effect: pending.effect.clone(),
            label: pending.label.clone(),
            desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()),
            phase: None,
            params: pending.params.clone(),
            mana_cost: cost,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        })),
        "law-swap" => {
            if let Some(si) = source_idx {
                mark_used_once(&mut game.results[si], "law-swap");
            }
            Ok(ActivationOutcome::NeedsTargeting(Targeting {
                pid,
                effect: pending.effect.clone(),
                label: pending.label.clone(),
                desc: pending.desc.clone(),
                source_id: Some(pending.id.clone()),
                phase: Some("first".to_string()),
                params: pending.params.clone(),
                mana_cost: cost,
                first_index: None,
                remaining: 0,
                picks: Vec::new(),
            }))
        }
        "minus-two-enemies" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid,
            effect: pending.effect.clone(),
            label: pending.label.clone(),
            desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()),
            phase: None,
            params: pending.params.clone(),
            mana_cost: cost,
            first_index: None,
            remaining: p("count", 2),
            picks: Vec::new(),
        })),
        "expand-team-slot" => {
            if let Some(si) = source_idx {
                mark_used_once(&mut game.results[si], "expand-team-slot");
                game.results[si].bunny_form = true;
                let mai_entry = game.openings[si].clone();
                log_hist2(state, game, HistoryEntry { typ: "mai-expand".to_string(), pid: Some(pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(mai_entry.name.clone()), anime: Some(mai_entry.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(p("slots", 1)), ..Default::default() });
            }
            game.team_bonus_slots[pid] += p("slots", 1);
            Ok(ActivationOutcome::Direct)
        }
        "bakugou-dice" if p("aoe", 0) > 0 => {
            // Bakugou: daño en área (una tirada para todos los enemigos vivos).
            let Some(si) = source_idx else { return Err("Bakugou ya no está en tu equipo.".to_string()) };
            let sides = p("sides", 2).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let owner = 1 - pid;
            let reflect = Some(ReflectSource { index: si, reflecting: false });
            let won_indices: Vec<usize> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(owner) && !r.destroyed)
                .filter(|(i, r)| {
                    game.openings.get(*i).map(|o| {
                        !is_untargetable(data, o, r)
                            && !is_marco(data, o)
                    }).unwrap_or(false)
                })
                .map(|(i, _)| i)
                .collect();
            let mut hits: i64 = 0;
            let mut destroyed_count: i64 = 0;
            for idx in won_indices {
                let entry_c = game.openings[idx].clone();
                let absorbed = absorbs_directed(&state.protected_ids, owner, &entry_c, &game.results[idx].clone());
                if damage_card_stars(data, game, &state.protected_ids, idx, roll, false, reflect.clone(), rng) { destroyed_count += 1; hits += 1; }
                else if !absorbed { hits += 1; }
            }
            for idx in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][idx].clone();
                if inv.destroyed || is_immortal(data, &inv.card, &RoundResult::default()) || is_untargetable(data, &inv.card, &RoundResult::default()) {
                    continue; // la inmortalidad nunca se destruye
                }
                if is_marco(data, &inv.card) {
                    continue;
                }
                if absorb_invoked_hit(data, game, &state.protected_ids, owner, idx, rng) {
                    continue;
                }
                hits += 1;
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, owner, &mut pseudo);
                if stars_now - roll <= 0 {
                    if destroy_invoked(data, game, owner, idx, Some(stars_now), rng) { destroyed_count += 1; }
                } else if is_sanji_card(data, &inv.card, &pseudo) {
                    game.invoked[owner][idx].star_delta -= roll;
                } else {
                    let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
                    game.invoked[owner][idx].stars = Some(base - roll);
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "bakugou-dice".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(roll), sides: Some(sides), count: Some(hits), destroyed: destroyed_count > 0, ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "steal-one-star-men" => {
            if let Some(si) = source_idx {
                mark_used_once(&mut game.results[si], "steal-one-star-men");
            }
            let max_stars = p("maxStars", 2);
            let rival = 1 - pid;
            let targets: Vec<usize> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(rival) && !r.destroyed)
                .filter(|(i, _)| game.openings.get(*i).map(|o| base_stars(data, o) <= max_stars).unwrap_or(false))
                .map(|(i, _)| i)
                .collect();
            let stolen_entries: Vec<CardData> = targets.iter().map(|&i| game.openings[i].clone()).collect();
            for &idx in &targets {
                let target_entry = game.openings[idx].clone();
                move_card_result(&mut game.results[idx], pid);
                game.results[idx].stolen_makima = true;
                game.results[idx].slot_freed = true;
                record_slot_loss(state, game, rival, pid, &target_entry, game.index as i64 + 1, &pending.label);
            }
            let stolen_count = stolen_entries.len() as i64;
            for entry in &stolen_entries {
                grant_ai_on_join(data, game, pid, entry);
            }
            if stolen_count > 0 {
                log_hist2(state, game, HistoryEntry { typ: "makima".to_string(), pid: Some(pid), target_pid: Some(rival), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(format!("{stolen_count} carta(s) de 1-{max_stars}★")), effect: Some(pending.effect.clone()), ..Default::default() });
            }
            Ok(ActivationOutcome::Direct)
        }
        "transform-five" => {
            let Some(si) = source_idx else { return Err("Gintoki ya no está en tu equipo.".to_string()) };
            let mut seen: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
            for owner in 0..2 {
                for inv in &game.invoked[owner] {
                    seen.push(inv.card.id_string());
                }
            }
            let candidates: Vec<CardData> = data
                .characters
                .iter()
                .enumerate()
                .filter(|(pos, c)| crate::state::base_stars_for_index(data, *pos) >= 5 && !seen.contains(&c.id_string()))
                .map(|(_, c)| c.clone())
                .collect();
            if candidates.is_empty() {
                return Err("No hay carta de 5 estrellas disponible.".to_string());
            }
            let pick_idx = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
            let picked = candidates[pick_idx].clone();
            let prev_name = game.openings[si].name.clone();
            game.openings[si] = picked.clone();
            let mut r = game.results[si].clone();
            let cur = card_stars(data, game, &picked, pid, &mut r);
            if cur < 5 {
                let mut r2 = game.results[si].clone();
                add_card_stars(data, game, &picked, pid, &mut r2, 5 - cur);
                game.results[si] = r2;
            } else if cur > 5 {
                let _ = damage_card_stars(data, game, &state.protected_ids, si, cur - 5, false, None, rng);
            }
            mark_used_once(&mut game.results[si], "transform-five");
            log_hist2(state, game, HistoryEntry { typ: "transform-five".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(format!("{prev_name} → {}", picked.name.clone())), anime: Some(picked.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            if let Some(new_ability) = ability_for(data, &picked, None) {
                if MANUAL_EFFECTS.contains(&new_ability.effect.as_str()) {
                    award_manual_ability(data, state, pid, &picked, game.index as i64 + 1);
                } else {
                    apply_auto_ability_at(data, game, state, pid, si, si, rng);
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "win-current-auction" => {
            let Some(si) = find_source_item(game, pid, &pending.id, true) else {
                return Err("Gojou ya no está en tu equipo.".to_string());
            };
            mark_used_once(&mut game.results[si], "win-current-auction");
            let win_index = game.index;
            if game.bids.get(win_index).map(|b| b[pid] < 1).unwrap_or(true) {
                if let Some(row) = game.bids.get_mut(win_index) {
                    row[pid] = 1;
                } else {
                    return Err("No hay puja abierta.".to_string());
                }
            }
            if !crate::state::record_winner(game, pid, win_index, true) {
                return Err("No se pudo registrar la victoria de la puja.".to_string());
            }
            on_round_resolved(data, game, state, win_index, rng);
            end_of_round_with_rng(data, game, state, rng);
            refresh_manual_pendings(data, game, state);
            Ok(ActivationOutcome::Direct)
        }
        _ => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid,
            effect: pending.effect.clone(),
            label: pending.label.clone(),
            desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()),
            phase: None,
            params: pending.params.clone(),
            mana_cost: cost,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        })),
    }
}

fn double_mult_for(data: &GameData, game: &Game, pid: usize) -> i64 {
    let _ = pid;
    for owner in [0usize, 1] {
        for item in crate::state::items_for(game, owner) {
            let e = &game.openings[item.index];
            if has_effect(data, e, "double-points-next") {
                return param_for_entry(data, e, "mult").unwrap_or_else(|| param_default(data, "double-points-next", "mult", 2));
            }
        }
    }
    param_default(data, "double-points-next", "mult", 2)
}

pub fn refresh_quint_win(game: &mut Game, state: &mut AbilityState) -> Option<usize> {
    const QUINTS: [&str; 5] = ["mal-161470", "126372", "126373", "126374", "126375"];
    let mut winner: Option<usize> = None;
    for pid in 0..2 {
        let mut alive: Vec<String> = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if r.winner == Some(pid) && !r.destroyed {
                if let Some(o) = game.openings.get(i) {
                    if QUINTS.contains(&o.id_string().as_str()) { alive.push(o.id_string()); }
                }
            }
        }
        for inv in &game.invoked[pid] {
            if !inv.destroyed && QUINTS.contains(&inv.card.id_string().as_str()) { alive.push(inv.card.id_string()); }
        }
        if QUINTS.iter().all(|q| alive.iter().any(|a| a == q)) { winner = Some(pid); break; }
    }
    let is_new = game.instant_winner != winner;
    game.instant_winner = winner;
    if is_new {
        if let Some(w) = winner {
            let round = (game.results.len() as i64).max(1);
            log_hist2(state, game, HistoryEntry { typ: "quint-win".to_string(), pid: Some(w), round, label: Some("Las cinco quintillizas".to_string()), ..Default::default() });
        }
    }
    winner
}

fn grant_zenitsu_bonuses(data: &GameData, game: &mut Game) {
    for pid in 0..2 {
        let rival_max = crate::state::items_for(game, 1 - pid)
            .iter()
            .map(|item| item_opening_price(game, item))
            .max()
            .unwrap_or(0);
        let indices: Vec<usize> = game
            .results
            .iter()
            .enumerate()
            .filter(|(i, r)| {
                r.winner == Some(pid)
                    && !r.destroyed
                    && game.openings.get(*i).map(|o| o.id_string() == "129131").unwrap_or(false)
                    && !r.flags.contains_key("zenitsuGranted")
            })
            .map(|(i, _)| i)
            .collect();
        for idx in indices {
            if rival_max > game.results[idx].price.unwrap_or(0) {
                let points = param_for_id(data, "129131", "zenitsu-bonus", "points").unwrap_or(5);
                let entry = game.openings[idx].clone();
                let mut r = game.results[idx].clone();
                r.flags.insert("zenitsuGranted".to_string(), 1);
                add_card_stars(data, game, &entry, pid, &mut r, points);
                game.results[idx] = r;
            }
        }
    }
}

pub fn on_round_resolved(data: &GameData, game: &mut Game, state: &mut AbilityState, index: usize, rng: &mut dyn FnMut() -> f64) {
    if index >= game.openings.len() || index >= game.results.len() {
        return;
    }
    take_snapshot(game, state, index);
    state.active_infinite = [false, false];
    state.peek_next = [false, false];
    state.ulquiorra_peek = [None, None];
    state.turn_passed = [false, false];
    let Some(pid) = game.results[index].winner else {
        state.turn_active = 1 - crate::state::turn_for(game, index).unwrap_or(0);
        if game.results[index].unsold {
            let e0 = game.openings[index].clone();
            log_hist(state, HistoryEntry { typ: "unsold".to_string(), name: Some(e0.name.clone()), anime: Some(e0.anime.clone()), round: index as i64 + 1, ..Default::default() });
        }
        return;
    };
    state.turn_active = 1 - pid;
    let entry = game.openings[index].clone();
    if state.active_double[pid] {
        game.results[index].double_points = true;
        game.results[index].double_mult = Some(double_mult_for(data, game, pid));
        state.active_double[pid] = false;
        let eid = entry.id_string();
        if !state.protected_ids[pid].contains(&eid) {
            state.protected_ids[pid].push(eid);
        }
    }
    if state.bonus_next[pid] != 0 {
        game.results[index].bonus_points += state.bonus_next[pid];
        state.bonus_next[pid] = 0;
        state.bonus_next_label[pid].clear();
    }
    if state.refund_next[pid] != 0 {
        let pct = state.refund_next[pid].clamp(0, 100);
        if pct > 0 {
            let price = game.results[index].price.unwrap_or(0);
            game.results[index].price = Some((price * (100 - pct) / 100).max(0));
        }
        state.refund_next[pid] = 0;
    }
    if state.discount_next[pid] != 0 {
        let price = game.results[index].price.unwrap_or(0);
        game.results[index].price = Some((price - state.discount_next[pid]).max(0));
        state.discount_next[pid] = 0;
    }
    {
        let mut r = game.results[index].clone();
        ensure_card_stars(data, Some(game), &entry, pid, &mut r);
        if r.stars.unwrap_or(0) < 1 {
            r.stars = Some(1);
        }
        game.results[index] = r;
    }
    if state.next_purchase_star_penalty[pid] > 0 {
        let penalty = state.next_purchase_star_penalty[pid];
        state.next_purchase_star_penalty[pid] = 0;
        let cur = {
            let mut r = game.results[index].clone();
            card_stars(data, game, &entry, pid, &mut r)
        };
        let loss = penalty.min((cur - 1).max(0));
        if loss > 0 {
            let mut r = game.results[index].clone();
            add_card_stars(data, game, &entry, pid, &mut r, -loss);
            game.results[index] = r;
        }
        log_hist(state, HistoryEntry { typ: "star-penalty".to_string(), pid: Some(pid), round: index as i64 + 1, name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), amount: Some(loss), ..Default::default() });
    }
    apply_zona_on_won(data, game, state, pid, index);
    let ability_now = ability_for(data, &entry, None);
    let buy_receiver = AutoReceiver::Slot(index);
    if let Some(ab) = &ability_now {
        apply_on_buy_instant(data, game, state, pid, &entry, ab, buy_receiver, Some(index), index as i64 + 1, rng);
    }
    let is_manual = ability_now.as_ref().map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
    if is_manual {
        award_manual_ability(data, state, pid, &entry, index as i64 + 1);
    } else {
        apply_auto_ability(data, game, state, pid, index, rng);
    }
    grant_ai_on_join(data, game, pid, &entry);
    grant_zenitsu_bonuses(data, game);
    if collection_ids(game, pid).contains("121103") {
        if let Some(item) = crate::state::items_for(game, pid).into_iter().find(|it| game.openings[it.index].id_string() == "121103") {
            let idx = item.index;
            let e = game.openings[idx].clone();
            let pts = param_for_entry(data, &e, "points").unwrap_or(1);
            let mut r = game.results[idx].clone();
            add_card_stars(data, game, &e, pid, &mut r, pts);
            game.results[idx] = r;
            log_hist(state, HistoryEntry { typ: "chika".to_string(), pid: Some(pid), round: index as i64 + 1, name: Some(e.name.clone()), anime: Some(e.anime.clone()), amount: Some(pts), ..Default::default() });
        }
    }
    {
        let price = game.results[index].price;
        log_hist(state, HistoryEntry { typ: "buy".to_string(), pid: Some(pid), round: index as i64 + 1, name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), price, free: price == Some(0), ..Default::default() });
    }
    refresh_quint_win(game, state);
}

// Perfect Copy (Kise): lanza la copia cuando el rival ya no está eligiendo objetivo.
fn try_launch_perfect_copies(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
    let mut guard = 0;
    while guard < 4 {
        guard += 1;
        if state.auto_targeting.is_some() {
            break; // el dueño aún tiene un objetivo abierto (como ui.targeting en JS)
        }
        let Some(owner) = (0..2).find(|&o| state.perfect_copy_queue[o].is_some()) else { break };
        let copy = state.perfect_copy_queue[owner].take().unwrap();
        state.pending[owner].push(copy);
        let idx = state.pending[owner].len() - 1;
        if let Ok(ActivationOutcome::NeedsTargeting(t)) = activate_manual_ability_inner(data, game, state, owner, idx, rng) {
            state.auto_targeting = Some(t);
        }
        if state.pending[owner].get(idx).map(|p| p.params.contains_key("__fixedMana")).unwrap_or(false) {
            state.pending[owner].remove(idx);
        }
    }
}

pub fn activate_manual_ability(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    pending_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ActivationOutcome, String> {
    // canUseAbilityNow (app.js:2917): cada efecto solo se usa en su fase.
    // Las copias automáticas (Perfect Copy) llaman a inner directamente.
    if let Some(pending) = state.pending.get(pid).and_then(|list| list.get(pending_index)) {
        if MANUAL_EFFECTS.contains(&pending.effect.as_str()) {
            if state.silenced[pid] {
                return Err("Estás silenciado: no puedes usar habilidades.".to_string());
            }
            if !can_use_ability_now(game, state, pid, &pending.effect) {
                return Err("No es tu turno: espera a que el rival pase.".to_string());
            }
        }
    }
    let out = activate_manual_ability_inner(data, game, state, pid, pending_index, rng);
    if matches!(out, Ok(ActivationOutcome::Direct)) {
        try_launch_perfect_copies(data, game, state, rng);
    }
    out
}

pub fn award_manual_ability(data: &GameData, state: &mut AbilityState, pid: usize, entry: &CardData, round: i64) -> bool {
    let rival = 1 - pid;
    let Some(ability) = ability_for(data, entry, None) else { return false };
    if state.negate_armed[rival] {
        state.negate_armed[rival] = false;
        log_hist(state, HistoryEntry { typ: "negate".to_string(), pid: Some(pid), target_pid: Some(rival), round, label: ability.label.clone(), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some(ability.effect.clone()), ..Default::default() });
        return false;
    }
    state.pending[pid].push(PendingAbility {
        id: entry.id_string(),
        effect: ability.effect.clone(),
        label: ability.label.clone().unwrap_or_else(|| entry.name.clone()),
        desc: ability.desc.clone(),
        mana: ability.mana,
        params: ability.params.clone(),
        limit: ability.limit.clone(),
        trigger: ability.trigger.clone(),
    });
    log_hist(state, HistoryEntry { typ: "ability-ready".to_string(), pid: Some(pid), round, label: ability.label.clone(), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some(ability.effect.clone()), ..Default::default() });
    true
}

pub const MAX_JOIN_DEPTH: u8 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutoReceiver {
    Slot(usize),
    Invoked(usize, usize),
}

impl AutoReceiver {
    fn is_invoked(self) -> bool {
        matches!(self, AutoReceiver::Invoked(..))
    }
}

fn recv_add_stars(data: &GameData, game: &mut Game, entry: &CardData, pid: usize, receiver: AutoReceiver, delta: i64) {
    if delta == 0 {
        return;
    }
    if delta < 0 && is_marco(data, entry) {
        return;
    }
    match receiver {
        AutoReceiver::Slot(ridx) => {
            if ridx >= game.results.len() {
                return;
            }
            let mut r = game.results[ridx].clone();
            add_card_stars(data, game, entry, pid, &mut r, delta);
            game.results[ridx] = r;
        }
        AutoReceiver::Invoked(owner, idx) => {
            let Some(inv) = game.invoked.get(owner).and_then(|l| l.get(idx)).cloned() else { return; };
            let pseudo = RoundResult {
                invoked: true,
                stars: inv.stars,
                star_delta: inv.star_delta,
                bonus_points: inv.bonus_points,
                shield: inv.shield,
                taunt: inv.taunt,
                poisoned: inv.poisoned,
                burn_turns: inv.burn_turns,
                ..Default::default()
            };
            if is_sanji_card(data, entry, &pseudo) {
                game.invoked[owner][idx].star_delta += delta;
            } else {
                let base = match inv.stars {
                    Some(s) => s,
                    None => win_stars_value(data, Some(game), entry, owner, Some(&pseudo)),
                };
                game.invoked[owner][idx].stars = Some(base + delta);
            }
        }
    }
}

fn recv_set_shield(game: &mut Game, receiver: AutoReceiver, value: bool) {
    match receiver {
        AutoReceiver::Slot(ridx) => {
            if let Some(r) = game.results.get_mut(ridx) {
                r.shield = value;
            }
        }
        AutoReceiver::Invoked(owner, idx) => {
            if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(idx)) {
                inv.shield = value;
            }
        }
    }
}

fn recv_price(game: &Game, receiver: AutoReceiver) -> i64 {
    match receiver {
        AutoReceiver::Slot(ridx) => game.results.get(ridx).and_then(|r| r.price).unwrap_or(0),
        AutoReceiver::Invoked(..) => 0,
    }
}

fn recv_set_price(game: &mut Game, receiver: AutoReceiver, price: i64) {
    if let AutoReceiver::Slot(ridx) = receiver {
        if let Some(r) = game.results.get_mut(ridx) {
            r.price = Some(price);
        }
    }
}

fn recv_has_used_once(game: &Game, receiver: AutoReceiver, effect: &str) -> bool {
    match receiver {
        AutoReceiver::Slot(ridx) => game.results.get(ridx).map(|r| has_used_once(r, effect)).unwrap_or(false),
        AutoReceiver::Invoked(owner, idx) => game
            .invoked
            .get(owner)
            .and_then(|l| l.get(idx))
            .map(|inv| inv.flags.get(&format!("once_{effect}")).copied().unwrap_or(0) != 0)
            .unwrap_or(false),
    }
}

fn recv_mark_used_once(game: &mut Game, receiver: AutoReceiver, effect: &str) {
    match receiver {
        AutoReceiver::Slot(ridx) => {
            if let Some(r) = game.results.get_mut(ridx) {
                mark_used_once(r, effect);
            }
        }
        AutoReceiver::Invoked(owner, idx) => {
            if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(idx)) {
                inv.flags.insert(format!("once_{effect}"), 1);
            }
        }
    }
}

fn apply_on_buy_instant(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    entry: &CardData,
    ability: &ResolvedAbility,
    receiver: AutoReceiver,
    slot_index: Option<usize>,
    round: i64,
    rng: &mut dyn FnMut() -> f64,
) {
    let name = entry.name.clone();
    let anime = entry.anime.clone();
    let shield_param = param_of(data, ability, "shield").unwrap_or(0);
    if matches!(ability.effect.as_str(), "guts-shield" | "kamusari")
        || (matches!(ability.effect.as_str(), "bakugou-dice" | "protect-all-destroy-self" | "shield-burst") && shield_param > 0)
    {
        recv_set_shield(game, receiver, true);
    }
    if ability.effect == "team-plus-one" {
        let gain = param_of(data, ability, "gain").unwrap_or(1);
        let indices: Vec<usize> = game
            .results
            .iter()
            .enumerate()
            .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
            .map(|(i, _)| i)
            .collect();
        for idx in indices {
            let e = game.openings[idx].clone();
            let mut r = game.results[idx].clone();
            add_card_stars(data, game, &e, pid, &mut r, gain);
            game.results[idx] = r;
        }
        if receiver.is_invoked() {
            recv_add_stars(data, game, entry, pid, receiver, gain);
        }
        log_hist(state, HistoryEntry {
            typ: "team-plus".to_string(), pid: Some(pid), round, label: ability.label.clone(),
            name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(gain), ..Default::default()
        });
    }
    if ability.effect == "sukuna-aura" {
        sukuna_purge_others(data, game, state, pid, rng);
    }
    if ability.effect == "hancock-stone" {
        let rival = 1 - pid;
        let points = param_of(data, ability, "points").unwrap_or(1);
        let targets: Vec<usize> = game
            .results
            .iter()
            .enumerate()
            .filter(|(i, r)| r.winner == Some(rival) && game.openings.get(*i).map(|o| o.gender == "Male").unwrap_or(false))
            .map(|(i, _)| i)
            .collect();
        for i in targets {
            damage_card_stars(data, game, &state.protected_ids, i, points, false, None, rng);
        }
    }
    if ability.effect == "mana-regen-on-buy" {
        let cap = param_of(data, ability, "cap").unwrap_or(3);
        let amount = param_of(data, ability, "amount").unwrap_or(1);
        let before = game.mana[pid];
        game.mana[pid] = (before + amount).min(cap);
        if game.mana[pid] > before {
            log_hist(state, HistoryEntry {
                typ: "mana-regen".to_string(), pid: Some(pid), round, label: ability.label.clone(),
                name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(amount), ..Default::default()
            });
        }
    }
    if ability.effect == "max-mana-up" {
        let up = param_of(data, ability, "amount").unwrap_or(1);
        let cur = param_of(data, ability, "current").unwrap_or(up);
        let base_max = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid] };
        game.max_mana[pid] = base_max + up;
        game.mana[pid] += cur;
        log_hist(state, HistoryEntry {
            typ: "mana-max".to_string(), pid: Some(pid), round, label: ability.label.clone(),
            name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(up), ..Default::default()
        });
        let euros = param_of(data, ability, "euros").unwrap_or(0);
        if euros > 0 {
            game.money_bonus[pid] += euros;
            log_hist(state, HistoryEntry {
                typ: "satan-gold".to_string(), pid: Some(pid), round, label: ability.label.clone(),
                name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(euros), ..Default::default()
            });
        }
    }
    if ability.effect == "satan-gold" {
        let amount = param_of(data, ability, "amount").unwrap_or(10);
        game.money_bonus[pid] += amount;
        log_hist(state, HistoryEntry {
            typ: "satan-gold".to_string(), pid: Some(pid), round, label: ability.label.clone(),
            name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(amount), ..Default::default()
        });
    }
    if ability.effect == "ulquiorra-peek" {
        let next = slot_index.map(|si| si + 1).unwrap_or(game.index + 1);
        if next < game.openings.len() {
            state.ulquiorra_peek[pid] = Some(next);
        }
    }
}

pub fn apply_auto_ability(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> bool {
    apply_auto_ability_receiver(data, game, state, pid, Some(index), AutoReceiver::Slot(index), 0, rng)
}

// Como applyAutoAbility JS (pid, entry, index, result): la entrada sale de
// source_index, pero el resultado destino es result_index (copy-ability de
// Kakashi aplica el auto enemigo sobre el resultado de Kakashi). Con
// AutoReceiver::Invoked se ejecuta el mismo camino con la invocada como receptora.
fn apply_auto_ability_at(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    source_index: usize,
    result_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> bool {
    apply_auto_ability_receiver(data, game, state, pid, Some(source_index), AutoReceiver::Slot(result_index), 0, rng)
}

fn apply_auto_ability_receiver(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    source_index: Option<usize>,
    receiver: AutoReceiver,
    depth: u8,
    rng: &mut dyn FnMut() -> f64,
) -> bool {
    let entry = match receiver {
        AutoReceiver::Slot(ridx) => {
            let Some(si) = source_index else { return false; };
            if si >= game.openings.len() || si >= game.results.len() || ridx >= game.results.len() {
                return false;
            }
            game.openings[si].clone()
        }
        AutoReceiver::Invoked(owner, idx) => {
            let Some(inv) = game.invoked.get(owner).and_then(|l| l.get(idx)) else { return false; };
            inv.card.clone()
        }
    };
    let Some(ability) = ability_for(data, &entry, None) else { return false };
    let round = match source_index {
        Some(si) => si as i64 + 1,
        None => (game.results.len() as i64).max(1),
    };
    let p = |key: &str, def: i64| -> i64 {
        ability.params.get(key).copied().unwrap_or_else(|| param_default(data, &ability.effect, key, def))
    };
    // Oscuridad del rival: anula este auto una vez (JS app.js:1006-1017, ambas ramas consumen).
    let base = HistoryEntry {
        pid: Some(pid), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), round,
        label: ability.label.clone(), effect: Some(ability.effect.clone()), ..Default::default()
    };
    if state.negate_armed[1 - pid] {
        state.negate_armed[1 - pid] = false;
        let mut e = base.clone();
        e.typ = "negate".to_string();
        e.target_pid = Some(1 - pid);
        log_hist(state, e);
        return false;
    }
    {
        let mut e = base.clone();
        e.typ = "ability-auto".to_string();
        log_hist(state, e);
    }
    match ability.effect.as_str() {
        "peek-next" => {
            state.peek_next[pid] = true;
            true
        }
        "panda-to-invoked" | "quint-to-invoked" | "enter-as-invoked" | "chopper-aura" => {
            if let AutoReceiver::Slot(ridx) = receiver {
                game.results[ridx].moved_from = Some(pid);
                game.results[ridx].slot_freed = true;
                let mut e = base.clone();
                e.typ = match ability.effect.as_str() {
                    "panda-to-invoked" => "panda-invoked",
                    "quint-to-invoked" => "quint-invoked",
                    _ => "invoked-join",
                }
                .to_string();
                log_hist(state, e);
            }
            true
        }
        "shield-burst" => {
            if p("shield", 1) > 0 {
                recv_set_shield(game, receiver, true);
            }
            true
        }
        "coin-steal-stars" => {
            let heads = rng() < 0.5;
            if heads {
                let rival = 1 - pid;
                let amount = p("amount", 5).max(0);
                let stolen = amount.min(crate::state::saldo_before(game, rival, game.results.len()).max(0));
                if stolen != 0 {
                    game.money_bonus[pid] += stolen;
                    game.money_bonus[rival] -= stolen;
                }
                let mut e = base.clone();
                e.typ = "coin-steal-stars".to_string();
                e.target_pid = Some(rival);
                e.heads = true;
                e.amount = Some(stolen);
                log_hist(state, e);
            } else {
                let stars = p("stars", 2).max(0);
                match receiver {
                    AutoReceiver::Slot(_) => recv_add_stars(data, game, &entry, pid, receiver, stars),
                    AutoReceiver::Invoked(owner, idx) => { game.invoked[owner][idx].star_delta += stars; }
                }
                let mut e = base.clone();
                e.typ = "coin-steal-stars".to_string();
                e.target_pid = Some(pid);
                e.heads = false;
                e.amount = Some(stars);
                log_hist(state, e);
            }
            true
        }
        "mana-invoke-same-anime" => {
            let amount = p("amount", 1).max(0);
            let current = p("current", 1).max(0);
            let base_max = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid] };
            game.max_mana[pid] = base_max + amount;
            game.mana[pid] += current;
            let mut e = base.clone();
            e.typ = "mana-max".to_string();
            e.amount = Some(amount);
            log_hist(state, e);
            let anime_lower = entry.anime.to_lowercase();
            if !anime_lower.is_empty() {
                let exclude = if receiver.is_invoked() { None } else { source_index };
                if let Some(card) = random_pool_char(data, game, rng, &|cand: &CardData| cand.anime.to_lowercase() == anime_lower, exclude) {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "todoroki-coin" => {
            let heads = rng() < 0.5;
            let amount = if heads { p("stars", 2) } else { p("maxGain", 1) };
            if heads {
                recv_add_stars(data, game, &entry, pid, receiver, amount);
            } else {
                game.max_mana[pid] += amount;
            }
            log_hist(state, HistoryEntry { typ: "todoroki-coin".to_string(), heads, amount: Some(amount), ..base.clone() });
            true
        }
        "half-fire-next" => {
            state.discount_next[pid] = p("discount", 1);
            state.bonus_next[pid] = p("points", 1);
            state.bonus_next_label[pid] = "Ambidextro".to_string();
            true
        }
        "bonus2-next" => {
            state.bonus_next[pid] = p("points", 2);
            state.bonus_next_label[pid] = "Geass".to_string();
            true
        }
        "refund-on-win" => {
            state.refund_next[pid] = p("percent", 50);
            log_hist(state, HistoryEntry { typ: "refund-next".to_string(), amount: Some(state.refund_next[pid]), ..base.clone() });
            true
        }
        "infinite-next" => {
            state.active_infinite[pid] = true;
            true
        }
        "double-points-next" => {
            state.active_double[pid] = true;
            true
        }
        "negate-rival-ability" => {
            state.negate_armed[pid] = true;
            true
        }
        "dice-points" => {
            let sides = p("sides", 6).max(2);
            let dice = p("dice", 1).clamp(1, 3);
            let mut roll = 0i64;
            for _ in 0..dice {
                roll += 1 + (rng() * sides as f64).floor() as i64;
            }
            recv_add_stars(data, game, &entry, pid, receiver, roll);
            log_hist(state, HistoryEntry { typ: "dice".to_string(), roll: Some(roll), sides: Some(sides), dice: Some(dice), ..base.clone() });
            let self_burn = p("selfBurn", 0).max(0);
            if self_burn > 0 {
                match receiver {
                    AutoReceiver::Slot(ridx) => {
                        if let Some(r) = game.results.get_mut(ridx) {
                            r.burn_turns = self_burn as u8;
                        }
                    }
                    AutoReceiver::Invoked(owner, idx) => {
                        if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(idx)) {
                            inv.burn_turns = self_burn as u8;
                        }
                    }
                }
                log_hist(state, HistoryEntry { typ: "burned".to_string(), target_pid: Some(pid), ..base.clone() });
            }
            true
        }
        "crush-one-stars-on-enter" => {
            let rival = 1 - pid;
            let slot_targets: Vec<usize> = game.results.iter().enumerate()
                .filter(|(_, r)| r.winner == Some(rival) && !r.destroyed)
                .map(|(i, _)| i)
                .collect();
            for i in slot_targets {
                let Some(o) = game.openings.get(i).cloned() else { continue; };
                if is_untargetable(data, &o, &game.results[i]) || stars_now(data, game, i, rival) != 1 { continue; }
                let destroyed = damage_card_stars(data, game, &state.protected_ids, i, 1, false, None, rng);
                log_hist(state, HistoryEntry { typ: "one-star-purge".to_string(), target_pid: Some(rival), name: Some(o.name.clone()), anime: Some(o.anime.clone()), destroyed, ..base.clone() });
            }
            let inv_len = game.invoked.get(rival).map(|v| v.len()).unwrap_or(0);
            for idx in 0..inv_len {
                let Some(inv) = game.invoked.get(rival).and_then(|v| v.get(idx)).cloned() else { continue; };
                if inv.destroyed || is_untargetable(data, &inv.card, &RoundResult::default()) { continue; }
                if invoked_stars_now(data, game, &inv, rival) != 1 { continue; }
                let destroyed = damage_invoked_stars(data, game, &state.protected_ids, rival, idx, 1, rng);
                log_hist(state, HistoryEntry { typ: "one-star-purge".to_string(), target_pid: Some(rival), name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), destroyed, ..base.clone() });
            }
            true
        }
        "protect-self" => {
            let id = entry.id_string();
            if !state.protected_ids[pid].contains(&id) {
                state.protected_ids[pid].push(id);
            }
            log_hist(state, HistoryEntry { typ: "protect".to_string(), ..base.clone() });
            true
        }
        "enter-taunt" => {
            match receiver {
                AutoReceiver::Slot(ridx) => {
                    if let Some(r) = game.results.get_mut(ridx) {
                        r.taunt = true;
                    }
                }
                AutoReceiver::Invoked(owner, idx) => {
                    if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(idx)) {
                        inv.taunt = true;
                    }
                }
            }
            log_hist(state, HistoryEntry { typ: "taunt".to_string(), ..base.clone() });
            true
        }
        "ally-random-spread" => {
            let stars = p("stars", 6).max(0);
            for _ in 0..stars {
                let slots: Vec<usize> = game.results.iter().enumerate()
                    .filter(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).is_some())
                    .map(|(i, _)| i)
                    .collect();
                let invs: Vec<usize> = game.invoked.get(pid).map(|v| v.iter().enumerate()
                    .filter(|(_, inv)| !inv.destroyed)
                    .map(|(i, _)| i)
                    .collect()).unwrap_or_default();
                let total = slots.len() + invs.len();
                if total == 0 { break; }
                let pick = ((rng() * total as f64).floor() as usize).min(total - 1);
                if pick < slots.len() {
                    let i = slots[pick];
                    let card = game.openings[i].clone();
                    let mut r = game.results[i].clone();
                    add_card_stars(data, game, &card, pid, &mut r, 1);
                    game.results[i] = r;
                } else {
                    add_invoked_stars(data, game, pid, invs[pick - slots.len()], 1);
                }
            }
            log_hist(state, HistoryEntry { typ: "ally-buff".to_string(), amount: Some(stars), ..base.clone() });
            true
        }
        "shield-ally-choice" => {
            let source_slot = match receiver {
                AutoReceiver::Slot(i) => Some(i),
                AutoReceiver::Invoked(..) => None,
            };
            let has_target = game.results.iter().enumerate().any(|(i, r)| {
                r.winner == Some(pid) && !r.destroyed && !r.invoked && r.moved_from.is_none() && !r.stolen_makima && Some(i) != source_slot
            });
            if has_target {
                state.auto_targeting = Some(Targeting {
                    pid,
                    effect: "shield-ally-choice".to_string(),
                    label: ability.label.clone().unwrap_or_default(),
                    desc: ability.desc.clone(),
                    source_id: Some(entry.id_string()),
                    phase: None,
                    params: ability.params.clone(),
                    mana_cost: 0,
                    first_index: source_slot,
                    remaining: 0,
                    picks: Vec::new(),
                });
            }
            true
        }
        "dice-money" => {
            let sides = p("sides", 6).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            game.money_bonus[pid] += roll;
            log_hist(state, HistoryEntry { typ: "dice".to_string(), roll: Some(roll), sides: Some(sides), ..base.clone() });
            true
        }
        "steal-5-euros" => {
            let rival = 1 - pid;
            let stolen = p("amount", 5).min(crate::state::saldo_before(game, rival, game.results.len()).max(0));
            if stolen != 0 {
                game.money_bonus[pid] += stolen;
                game.money_bonus[rival] -= stolen;
            }
            log_hist(state, HistoryEntry { typ: "steal-5".to_string(), target_pid: Some(rival), amount: Some(stolen), ..base.clone() });
            true
        }
        "steal-1-euro" => {
            let rival = 1 - pid;
            let stolen = p("amount", 1).min(crate::state::saldo_before(game, rival, game.results.len()).max(0));
            if stolen != 0 {
                game.money_bonus[pid] += stolen;
                game.money_bonus[rival] -= stolen;
            }
            true
        }
        "rival-minus2-best" => {
            let rival = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "rival-minus2-best");
            let legal: Vec<TauntTarget> = if restrict {
                taunt_legal_targets(data, game, state, pid, "rival-minus2-best", Some(&ability.params), Some(&entry.id_string()))
            } else { Vec::new() };
            let mut best: Option<(usize, i64)> = None;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(rival) { continue; }
                if restrict && !legal.iter().any(|t| *t == TauntTarget::Slot(i)) { continue; }
                let Some(o) = game.openings.get(i) else { continue };
                let b = base_stars(data, o);
                if best.map(|(_, bb)| b > bb).unwrap_or(true) {
                    best = Some((i, b));
                }
            }
            if let Some((bi, _)) = best {
                damage_card_stars(data, game, &state.protected_ids, bi, p("points", 2), false, None, rng);
                log_hist(state, HistoryEntry { typ: "steal-star".to_string(), target_pid: Some(rival), name: Some(game.openings[bi].name.clone()), round: bi as i64 + 1, amount: Some(-p("points", 2)), ..base.clone() });
            }
            true
        }
        "money-per-rival" => {
            let count = game.results.iter().filter(|r| r.winner == Some(1 - pid)).count() as i64;
            game.money_bonus[pid] += p("perRival", 3) * count;
            log_hist(state, HistoryEntry { typ: "money-per-rival".to_string(), amount: Some(p("perRival", 3) * count), ..base.clone() });
            true
        }
        "minus1-rival-men" => {
            let rival = 1 - pid;
            let targets: Vec<usize> = game.results.iter().enumerate()
                .filter(|(i, r)| r.winner == Some(rival) && game.openings.get(*i).map(|o| o.gender == "Male").unwrap_or(false))
                .map(|(i, _)| i)
                .collect();
            for bi in targets {
                damage_card_stars(data, game, &state.protected_ids, bi, p("points", 1), false, None, rng);
            }
            true
        }
        "steal-one-star-men" => {
            let rival = 1 - pid;
            let max_stars = p("maxStars", 2);
            let targets: Vec<usize> = game.results.iter().enumerate()
                .filter(|(i, r)| r.winner == Some(rival) && game.openings.get(*i).map(|o| base_stars(data, o) <= max_stars).unwrap_or(false))
                .map(|(i, _)| i)
                .collect();
            let entries: Vec<CardData> = targets.iter().map(|&i| game.openings[i].clone()).collect();
            for &idx in &targets {
                let item = game.openings[idx].clone();
                move_card_result(&mut game.results[idx], pid);
                game.results[idx].stolen_makima = true;
                game.results[idx].slot_freed = true;
                record_slot_loss(state, game, rival, pid, &item, round, ability.label.as_deref().unwrap_or(""));
            }
            for e in &entries {
                grant_ai_on_join(data, game, pid, e);
            }
            if !targets.is_empty() {
                let mut e = base.clone();
                e.typ = "makima".to_string();
                e.target_pid = Some(rival);
                e.name = Some(format!("{} carta(s) de 1-{}★", targets.len(), max_stars));
                log_hist(state, e);
            }
            true
        }
        "star-drain-all-enemies" => {
            let enemy = 1 - pid;
            let indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(enemy) && !r.destroyed
                    && game.openings.get(*i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            for i in indices {
                damage_card_stars(data, game, &state.protected_ids, i, 1, false, None, rng);
            }
            for idx in 0..game.invoked[enemy].len() {
                let inv = game.invoked[enemy][idx].clone();
                if inv.destroyed || is_immortal(data, &inv.card, &RoundResult::default()) || is_untargetable(data, &inv.card, &RoundResult::default()) { continue; }
                if is_marco(data, &inv.card) { continue; }
                if absorb_invoked_hit(data, game, &state.protected_ids, enemy, idx, rng) { continue; }
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, enemy, &mut pseudo);
                if stars_now - 1 <= 0 {
                    destroy_invoked(data, game, enemy, idx, Some(stars_now), rng);
                } else if is_sanji_card(data, &inv.card, &pseudo) {
                    game.invoked[enemy][idx].star_delta -= 1;
                } else {
                    let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, enemy, Some(&pseudo)));
                    game.invoked[enemy][idx].stars = Some(base - 1);
                }
            }
            true
        }
        "dice-stars" => {
            let sides = p("sides", 6).max(2);
            let shield_on_max = p("shield", 1) > 0;
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let got_shield = shield_on_max && roll == sides;
            match receiver {
                AutoReceiver::Slot(ridx) => {
                    let mut r = game.results[ridx].clone();
                    add_card_stars(data, game, &entry, pid, &mut r, roll);
                    if got_shield {
                        r.shield = true;
                    }
                    game.results[ridx] = r;
                }
                AutoReceiver::Invoked(owner, idx) => {
                    game.invoked[owner][idx].star_delta += roll;
                    if got_shield {
                        game.invoked[owner][idx].shield = true;
                    }
                }
            }
            log_hist(state, HistoryEntry { typ: "dice-stars".to_string(), roll: Some(roll), sides: Some(sides), shield: got_shield, ..base.clone() });
            true
        }
        "delete-random-rival" => {
            let owner = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "delete-random-rival");
            let legal = if restrict { taunt_legal_targets(data, game, state, pid, "delete-random-rival", Some(&ability.params), Some(&entry.id_string())) } else { Vec::new() };
            let pool: Vec<usize> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(owner) && !r.destroyed)
                .filter(|(i, r)| {
                    game.openings.get(*i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                })
                .filter(|(i, _)| !restrict || legal.iter().any(|t| *t == TauntTarget::Slot(*i)))
                .map(|(i, _)| i)
                .collect();
            if pool.is_empty() {
                return false;
            }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            let target_id = game.openings[pick].id_string();
            let is_protected = state.protected_ids[owner].contains(&target_id) || game.results[pick].protected;
            if is_protected {
                // Se salva con aviso (sin log en el core).
            } else if game.results[pick].shield {
                game.results[pick].shield = false;
                let pick_entry = game.openings[pick].clone();
                trigger_shield_burst(data, game, &state.protected_ids, owner, &pick_entry, Some(pick), rng);
            } else {
                clear_won_result(data, game, pick, rng);
                log_hist(state, HistoryEntry { typ: "delete".to_string(), target_pid: Some(owner), name: Some(game.openings[pick].name.clone()), round: pick as i64 + 1, ..base.clone() });
            }
            true
        }
        "invoke-zerotwo" | "invoke-puck" => {
            let target_id = if ability.effect == "invoke-zerotwo" { "124381" } else { "mal-137541" };
            if !already_summoned_or_owned(game, target_id) {
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == target_id) {
                    let card = card.clone();
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "invoke-same-anime" => {
            let anime_lower = entry.anime.to_lowercase();
            let exclude = if receiver.is_invoked() { None } else { source_index };
            match random_pool_char(data, game, rng, &|cand: &CardData| cand.anime.to_lowercase() == anime_lower, exclude) {
                Some(card) => {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                    true
                }
                None => false,
            }
        }
        "invoke-random" => {
            let exclude = if receiver.is_invoked() { None } else { source_index };
            let current_index = if receiver.is_invoked() {
                game.index
            } else {
                source_index.unwrap_or(game.index)
            };
            let cand = pool_invoke_candidate(data, game, current_index, rng)
                .or_else(|| random_pool_char(data, game, rng, &|_: &CardData| true, exclude));
            match cand {
                Some(card) => {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                    true
                }
                None => false,
            }
        }
        "invoke-random-1star" => {
            let candidates: Vec<CardData> = data.characters.iter().enumerate()
                .filter(|(pos, c)| crate::state::base_stars_for_index(data, *pos) == 1 && ability_for(data, c, None).is_some() && !already_summoned_or_owned(game, &c.id_string()))
                .map(|(_, c)| c.clone())
                .collect();
            if candidates.is_empty() {
                true
            } else {
                let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
                let card = candidates[pick].clone();
                grant_ai_on_join(data, game, pid, &card);
                push_invoked(data, game, state, pid, card.clone());
                fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                true
            }
        }
        "delete-cheapest-rival" => {
            let owner = 1 - pid;
            let restrict = taunt_restriction_active(game, pid, "delete-cheapest-rival");
            let legal = if restrict { taunt_legal_targets(data, game, state, pid, "delete-cheapest-rival", Some(&ability.params), Some(&entry.id_string())) } else { Vec::new() };
            let mut best: Option<usize> = None;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(owner) || r.destroyed || r.shield || r.protected { continue; }
                if restrict && !legal.iter().any(|t| *t == TauntTarget::Slot(i)) { continue; }
                let Some(o) = game.openings.get(i) else { continue };
                if is_immortal(data, o, r) || state.protected_ids[owner].contains(&o.id_string()) { continue; }
                if best.map(|b| r.price.unwrap_or(0) < game.results[b].price.unwrap_or(0)).unwrap_or(true) { best = Some(i); }
            }
            match best {
                Some(i) => {
                    clear_won_result(data, game, i, rng);
                    log_hist(state, HistoryEntry { typ: "delete".to_string(), target_pid: Some(owner), name: Some(game.openings[i].name.clone()), round: i as i64 + 1, ..base.clone() });
                    true
                }
                None => false,
            }
        }
        "transform-own" => {
            let index = source_index.unwrap_or(usize::MAX);
            let targets: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| *i != index && r.winner == Some(pid) && !r.destroyed && !state.protected_ids[pid].contains(&game.openings[*i].id_string())).map(|(i, _)| i).collect();
            if targets.is_empty() { return false; }
            let target = targets[((rng() * targets.len() as f64).floor() as usize).min(targets.len() - 1)];
            let min_stars = param_of(data, &ability, "minStars").unwrap_or(1);
            let repl = exchange_pool_char(data, game, rng, &|cand: &CardData| {
                ability_for(data, cand, None).is_some()
                    && data.characters.iter().position(|c| c.id_string() == cand.id_string()).map(|pos| crate::state::base_stars_for_index(data, pos) >= min_stars).unwrap_or(false)
            }, Some(target));
            match repl {
                Some(card) => {
                    let tname = game.openings[target].name.clone();
                    let cname = card.name.clone();
                    let canime = card.anime.clone();
                    game.openings[target] = card;
                    log_hist(state, HistoryEntry { typ: "transform".to_string(), name: Some(format!("{tname} → {cname}")), anime: Some(canime), round: target as i64 + 1, ..base.clone() });
                    true
                }
                None => false,
            }
        }
        "invoke-quints" => {
            let count = p("count", 2).max(0) as usize;
            let mut rest: Vec<String> = ["mal-161470", "126372", "126373", "126374", "126375"].iter().map(|s| s.to_string()).filter(|id| !already_summoned_or_owned(game, id)).collect();
            for _ in 0..count {
                if rest.is_empty() { break; }
                let pick = ((rng() * rest.len() as f64).floor() as usize).min(rest.len() - 1);
                let qid = rest.remove(pick);
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == qid) {
                    let card = card.clone();
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "zerotwo-coin-kill" => {
            match receiver {
                AutoReceiver::Slot(ridx) => zerotwo_join_won(data, game, state, pid, ridx, rng),
                AutoReceiver::Invoked(owner, idx) => zerotwo_join_invoked(data, game, state, owner, idx, rng),
            }
            true
        }
        "protect-most-expensive" => {
            let mut items: Vec<(usize, CardData, i64)> = game.results.iter().enumerate()
                .filter(|(_, r)| r.winner == Some(pid))
                .filter_map(|(i, r)| game.openings.get(i).map(|o| (i, o.clone(), r.price.unwrap_or(0))))
                .collect();
            if receiver.is_invoked() {
                items.push((usize::MAX, entry.clone(), 0));
            }
            if !items.is_empty() {
                let mut best = 0usize;
                for i in 1..items.len() {
                    if items[i].2 > items[best].2 { best = i; }
                }
                let (idx, card, _) = items[best].clone();
                let id = card.id_string();
                if !state.protected_ids[pid].contains(&id) { state.protected_ids[pid].push(id); }
                let r = if idx == usize::MAX { base.round } else { idx as i64 + 1 };
                log_hist(state, HistoryEntry { typ: "protect".to_string(), name: Some(card.name.clone()), round: r, ..base.clone() });
            }
            true
        }
        "summon-next-meruem" => {
            if let Some(si) = source_index {
                if let Some(at) = (si + 1..game.openings.len()).find(|&i| game.openings[i].id_string() == "23277") {
                    if at > si + 1 {
                        game.openings.swap(si + 1, at);
                        log_hist(state, HistoryEntry { typ: "komugi-summon".to_string(), pid: Some(pid), round: si as i64 + 1, label: base.label.clone(), effect: base.effect.clone(), ..Default::default() });
                    }
                }
            }
            true
        }
        "protect-random-ally" => {
            let mut own: Vec<(usize, CardData)> = game.results.iter().enumerate()
                .filter(|(_, r)| r.winner == Some(pid))
                .filter_map(|(i, _)| game.openings.get(i).map(|o| (i, o.clone())))
                .collect();
            if receiver.is_invoked() {
                own.push((usize::MAX, entry.clone()));
            }
            let candidates: Vec<(usize, CardData)> = own.iter()
                .filter(|(_, o)| {
                    o.id_string() != entry.id_string()
                        && !state.protected_ids[pid].contains(&o.id_string())
                        && !is_immortal(data, o, &RoundResult::default())
                })
                .cloned()
                .collect();
            let pool: Vec<(usize, CardData)> = if !candidates.is_empty() {
                candidates
            } else {
                own.iter().filter(|(_, o)| !state.protected_ids[pid].contains(&o.id_string())).cloned().collect()
            };
            if !pool.is_empty() {
                let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)].clone();
                let id = pick.1.id_string();
                if !state.protected_ids[pid].contains(&id) { state.protected_ids[pid].push(id); }
                let r = if pick.0 == usize::MAX { base.round } else { pick.0 as i64 + 1 };
                log_hist(state, HistoryEntry { typ: "protect-random".to_string(), name: Some(pick.1.name.clone()), round: r, ..base.clone() });
            }
            true
        }
        "absolute-defense" => {
            let mut own: Vec<(usize, CardData)> = game.results.iter().enumerate()
                .filter(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).is_some())
                .map(|(i, _)| (i, game.openings[i].clone()))
                .collect();
            if receiver.is_invoked() {
                let alive = match receiver {
                    AutoReceiver::Invoked(owner, idx) => game.invoked.get(owner).and_then(|l| l.get(idx)).map(|inv| !inv.destroyed).unwrap_or(false),
                    _ => true,
                };
                if alive {
                    own.push((usize::MAX, entry.clone()));
                }
            }
            let self_index = match receiver {
                AutoReceiver::Slot(ridx) => Some(ridx),
                AutoReceiver::Invoked(..) => Some(usize::MAX),
            };
            let others: Vec<(usize, CardData)> = own.iter().filter(|(i, _)| Some(*i) != self_index).cloned().collect();
            let pool: Vec<(usize, CardData)> = if !others.is_empty() { others } else { own };
            if !pool.is_empty() {
                let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)].clone();
                if pick.0 == usize::MAX {
                    if let AutoReceiver::Invoked(owner, idx) = receiver {
                        game.invoked[owner][idx].shield = true;
                    }
                } else if let Some(r) = game.results.get_mut(pick.0) {
                    r.shield = true;
                }
                let r = if pick.0 == usize::MAX { base.round } else { pick.0 as i64 + 1 };
                log_hist(state, HistoryEntry { typ: "shield-ally".to_string(), name: Some(pick.1.name.clone()), round: r, ..base.clone() });
            }
            true
        }
        "refund-half-self" => {
            let price = recv_price(game, receiver);
            recv_set_price(game, receiver, (price * p("keepPercent", 50) / 100).max(0));
            let mana_bonus = p("manaBonus", 0).max(0);
            if mana_bonus > 0 {
                game.max_mana[pid] += mana_bonus;
                game.mana[pid] += mana_bonus;
            }
            true
        }
        "double-money" => {
            let saldo = crate::state::saldo_before(game, pid, game.results.len());
            game.money_bonus[pid] += saldo.max(0);
            true
        }
        "ichigo-mana-drain" => {
            if !recv_has_used_once(game, receiver, "ichigo-mana-drain") {
                recv_mark_used_once(game, receiver, "ichigo-mana-drain");
                let amount = p("amount", 1).max(0);
                if !state.is_unlimited[1 - pid] {
                    game.mana[1 - pid] = (game.mana[1 - pid] - amount).max(0);
                }
                log_hist(state, HistoryEntry { typ: "ichigo-drain".to_string(), target_pid: Some(1 - pid), amount: Some(amount), ..base.clone() });
            }
            true
        }
        "mana-surge" => {
            let max_up = p("maxMana", 2);
            let refill = p("refill", 2);
            let base_max = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid] };
            game.max_mana[pid] = base_max + max_up;
            game.mana[pid] += refill;
            log_hist(state, HistoryEntry { typ: "mana-max".to_string(), amount: Some(max_up), ..base.clone() });
            true
        }
        "irina-steal-max" => {
            let amount = p("amount", 1).max(0);
            let rival_max = game.max_mana[1 - pid].max(0);
            let stolen = amount.min(rival_max);
            if stolen > 0 {
                game.max_mana[1 - pid] -= stolen;
                game.mana[1 - pid] = game.mana[1 - pid].clamp(0, rival_max - stolen);
                game.max_mana[pid] += stolen;
                log_hist(state, HistoryEntry { typ: "irina-steal".to_string(), target_pid: Some(1 - pid), amount: Some(stolen), ..base.clone() });
            }
            true
        }
        "ally-random-buff" => {
            let stars = p("stars", 2);
            let mut pool: Vec<(usize, CardData)> = game.results.iter().enumerate()
                .filter(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).is_some())
                .map(|(i, _)| (i, game.openings[i].clone()))
                .collect();
            if receiver.is_invoked() {
                let alive = match receiver {
                    AutoReceiver::Invoked(owner, idx) => game.invoked.get(owner).and_then(|l| l.get(idx)).map(|inv| !inv.destroyed).unwrap_or(false),
                    _ => false,
                };
                if alive {
                    pool.push((usize::MAX, entry.clone()));
                }
            }
            if !pool.is_empty() {
                let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)].clone();
                if pick.0 == usize::MAX {
                    recv_add_stars(data, game, &entry, pid, receiver, stars);
                } else {
                    let target_entry = pick.1.clone();
                    let mut r = game.results[pick.0].clone();
                    add_card_stars(data, game, &target_entry, pid, &mut r, stars);
                    game.results[pick.0] = r;
                }
                log_hist(state, HistoryEntry { typ: "ally-buff".to_string(), name: Some(pick.1.name.clone()), anime: Some(pick.1.anime.clone()), amount: Some(stars), ..base.clone() });
            }
            true
        }
        "invoke-pochita" => {
            if !already_summoned_or_owned(game, "170266") {
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == "170266").cloned() {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "impossible-jump" => {
            if !already_summoned_or_owned(game, "mal-18769") {
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == "mal-18769").cloned() {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "summon-miyuki" => {
            if !already_summoned_or_owned(game, "121101") {
                let target_pid = if recv_price(game, receiver) < p("threshold", 15) { 1 - pid } else { pid };
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == "121101").cloned() {
                    grant_ai_on_join(data, game, target_pid, &card);
                    push_invoked(data, game, state, target_pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, target_pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "miyuki-summon".to_string(), target_pid: Some(target_pid), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "coin-toss" => {
            // Espejo de la manual y de la descripción: cara abre targeting coin-delete; cruz no hace nada.
            let heads = rng() < 0.5;
            log_hist(state, HistoryEntry { typ: "coin".to_string(), coin: Some(if heads { "cara".to_string() } else { "cruz".to_string() }), ..base.clone() });
            if heads {
                state.auto_targeting = Some(Targeting {
                    pid,
                    effect: "coin-delete".to_string(),
                    label: ability.label.clone().unwrap_or_default(),
                    desc: ability.desc.clone(),
                    source_id: None,
                    phase: None,
                    params: std::collections::HashMap::new(),
                    mana_cost: 0,
                    first_index: None,
                    remaining: 0,
                    picks: Vec::new(),
                });
            }
            true
        }
        "explosion-both" => {
            let index = source_index.unwrap_or(usize::MAX);
            let rival = 1 - pid;
            let can_hit = p("canHitUntargetable", 0) > 0;
            let mut candidates: Vec<(usize, usize)> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner == Some(rival) && !r.destroyed && !r.shield {
                    if let Some(o) = game.openings.get(i) {
                        if !state.protected_ids[rival].contains(&o.id_string()) && !is_immortal(data, o, r) && (can_hit || !is_untargetable(data, o, r)) {
                            candidates.push((i, rival));
                        }
                    }
                }
            }
            for (i, r) in game.results.iter().enumerate() {
                if r.winner == Some(pid) && i != index {
                    if let Some(o) = game.openings.get(i) {
                        if !state.protected_ids[pid].contains(&o.id_string()) {
                            candidates.push((i, pid));
                        }
                    }
                }
            }
            if !candidates.is_empty() {
                let pick = candidates[((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1)];
                let pick_entry = game.openings[pick.0].clone();
                clear_won_result(data, game, pick.0, rng);
                log_hist(state, HistoryEntry { typ: "explosion".to_string(), pid: Some(pid), target_pid: Some(pick.1), round: pick.0 as i64 + 1, label: ability.label.clone(), name: Some(pick_entry.name.clone()), anime: Some(pick_entry.anime.clone()), effect: Some(ability.effect.clone()), ..Default::default() });
            }
            true
        }
        "emperor-eye" => {
            let spread = p("spread", 5).max(0);
            let mut allies: Vec<(usize, CardData)> = game.results.iter().enumerate()
                .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
                .filter_map(|(i, _)| game.openings.get(i).map(|o| (i, o.clone())))
                .collect();
            if receiver.is_invoked() {
                let alive = match receiver {
                    AutoReceiver::Invoked(owner, idx) => game.invoked.get(owner).and_then(|l| l.get(idx)).map(|inv| !inv.destroyed).unwrap_or(false),
                    _ => false,
                };
                if alive {
                    allies.push((usize::MAX, entry.clone()));
                }
            }
            if !allies.is_empty() && spread > 0 {
                for k in 0..spread {
                    let ai = (k as usize) % allies.len();
                    let (idx, card) = allies[ai].clone();
                    if idx == usize::MAX {
                        recv_add_stars(data, game, &entry, pid, receiver, 1);
                    } else {
                        let mut r = game.results[idx].clone();
                        add_card_stars(data, game, &card, pid, &mut r, 1);
                        game.results[idx] = r;
                    }
                }
            }
            true
        }
        "zona" => {
            let used = if ability.limit == "oncePerGame" { recv_has_used_once(game, receiver, "zona") } else { false };
            if !used {
                recv_mark_used_once(game, receiver, "zona");
                state.zona_pending[1 - pid] = true;
            }
            true
        }
        "perfect-copy" => {
            let used = if ability.limit == "oncePerGame" { recv_has_used_once(game, receiver, "perfect-copy") } else { false };
            if !used {
                recv_mark_used_once(game, receiver, "perfect-copy");
                state.perfect_copy_armed[pid] = true;
            }
            true
        }
        "clean-destroyed" => {
            for i in 0..game.results.len() {
                if game.results[i].destroyed {
                    game.results[i] = RoundResult { unsold: true, ..Default::default() };
                }
            }
            for owner in 0..2usize {
                game.invoked[owner].retain(|inv| !inv.destroyed);
            }
            true
        }
        _ => false,
    }
}

// ---------- Resolución de objetivos (paso 3, tanda resolve) ----------

#[derive(Debug, Clone, PartialEq)]
pub enum ResolveOutcome {
    Done,
    KeepTargeting,
}

pub fn already_summoned_or_owned(game: &Game, id: &str) -> bool {
    // Sin duplicados en invocadas (ni siquiera destruidas) ni entre cartas ya
    // ganadas o eliminadas: una carta destruida no vuelve a la subasta.
    if game.invoked.iter().any(|list| list.iter().any(|inv| inv.card.id_string() == id)) {
        return true;
    }
    game.results
        .iter()
        .enumerate()
        .any(|(i, r)| (r.winner.is_some() || r.destroyed) && game.openings.get(i).map(|o| o.id_string() == id).unwrap_or(false))
}

pub fn random_pool_char(
    data: &GameData,
    game: &Game,
    rng: &mut dyn FnMut() -> f64,
    predicate: &dyn Fn(&CardData) -> bool,
    exclude_index: Option<usize>,
) -> Option<CardData> {
    let candidates: Vec<CardData> = game
        .openings
        .iter()
        .enumerate()
        .filter(|(i, entry)| {
            Some(*i) != exclude_index
                && predicate(entry)
                && ability_for(data, entry, None).is_some()
                && !already_summoned_or_owned(game, &entry.id_string())
        })
        .map(|(_, entry)| entry.clone())
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
    Some(candidates[pick].clone())
}

/// Reemplazos de intercambio (Edward, Cuerpo robado): solo cartas que ya
/// pasaron la subasta y tienen habilidad, sin repetir ni re-ofrecer futuras.
pub fn exchange_pool_char(
    data: &GameData,
    game: &Game,
    rng: &mut dyn FnMut() -> f64,
    predicate: &dyn Fn(&CardData) -> bool,
    exclude_index: Option<usize>,
) -> Option<CardData> {
    let candidates: Vec<CardData> = game
        .openings
        .iter()
        .enumerate()
        .filter(|(i, entry)| {
            Some(*i) != exclude_index
                && *i < game.index
                && predicate(entry)
                && ability_for(data, entry, None).is_some()
                && !already_summoned_or_owned(game, &entry.id_string())
        })
        .map(|(_, entry)| entry.clone())
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
    Some(candidates[pick].clone())
}

pub fn move_card_result(result: &mut RoundResult, to_pid: usize) {
    if result.paid_by.is_none() {
        if let Some(w) = result.winner {
            result.paid_by = Some(w);
        }
    }
    result.winner = Some(to_pid);
}

fn tparam(data: &GameData, targeting: &Targeting, key: &str, def: i64) -> i64 {
    targeting.params.get(key).copied().unwrap_or_else(|| param_default(data, &targeting.effect, key, def))
}

fn is_protected(state: &AbilityState, owner: usize, entry: &CardData, result: &RoundResult) -> bool {
    state.protected_ids.get(owner).map(|v| v.contains(&entry.id_string())).unwrap_or(false) || result.protected
}

fn revive_result(game: &mut Game, pid: usize, index: usize) {
    let price = game.results[index].destroyed_price.unwrap_or(0);
    game.money_bonus[pid] += price;
    let r = &mut game.results[index];
    r.winner = Some(pid);
    r.price = Some(price);
    r.unsold = false;
    r.destroyed = false;
    r.destroyed_owner = None;
    r.destroyed_price = None;
    r.slot_freed = false;
    r.moved_from = None;
}

fn resolve_target_inner(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    targeting: &mut Targeting,
    index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ResolveOutcome, String> {
    if index >= game.results.len() || index >= game.openings.len() {
        return Err("Índice fuera de rango.".to_string());
    }
    let pid = targeting.pid;
    let effect = targeting.effect.clone();
    let entry = game.openings[index].clone();
    let result = game.results[index].clone();
    let src_id_str = targeting.source_id.clone().unwrap_or_default();
    let stars_of = |game: &Game, entry: &CardData, owner: usize, res: &RoundResult| -> i64 {
        let mut r = res.clone();
        card_stars(data, game, entry, owner, &mut r)
    };
    let find_src = |game: &Game, default_id: &str, alive: bool| -> Option<usize> {
        find_source_item(game, pid, if src_id_str.is_empty() { default_id } else { &src_id_str }, alive)
    };
    let reflect = |si: Option<usize>| si.map(|i| ReflectSource { index: i, reflecting: false });

    // ===== Casos tempranos (antes de la guarda genérica) =====
    match effect.as_str() {
        "chrollo-copy" => {
            let si = find_source_item(game, pid, if src_id_str.is_empty() { "58" } else { &src_id_str }, true);
            let enemy_ability = ability_for(data, &entry, None);
            let valid = si.is_some()
                && enemy_ability.as_ref().map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()) && a.effect != "chrollo-copy").unwrap_or(false)
                && result.winner == Some(1 - pid)
                && !result.destroyed
                && !result.flags.contains_key("abilityDisabled")
                && !result.flags.contains_key("hancockBlocked");
            if !valid {
                return Ok(ResolveOutcome::Done);
            }
            let si = si.unwrap();
            let first_steal = !has_used_once(&game.results[si], "chrollo-copy");
            mark_used_once(&mut game.results[si], "chrollo-copy");
            let ea = enemy_ability.unwrap();
            state.pending[pid].push(PendingAbility {
                id: entry.id_string(),
                effect: ea.effect.clone(),
                label: ea.label.clone().unwrap_or_else(|| entry.name.clone()),
                desc: ea.desc.clone(),
                // Primera copia gratis; las siguientes pagan el coste de la copiada.
                mana: Some(if first_steal { 0 } else { ea.mana.unwrap_or(0).max(0) }),
                params: ea.params.clone(),
                limit: ea.limit.clone(),
                trigger: ea.trigger.clone(),
            });
            let fake_index = state.pending[pid].len() - 1;
            return match activate_manual_ability(data, game, state, pid, fake_index, rng) {
                Ok(ActivationOutcome::NeedsTargeting(t)) => {
                    *targeting = t;
                    Ok(ResolveOutcome::KeepTargeting)
                }
                Ok(ActivationOutcome::Direct) => Ok(ResolveOutcome::Done),
                Err(e) => {
                    if state.pending[pid].get(fake_index).map(|p| p.id == entry.id_string() && p.effect == ea.effect).unwrap_or(false) {
                        state.pending[pid].remove(fake_index);
                    }
                    Err(e)
                }
            };
        }
        "askeladd-double" => {
            let si = find_src(game, "13020", true).ok_or_else(|| "Askeladd ya no está en tu equipo.".to_string())?;
            if result.winner != Some(pid) || result.destroyed || result.moved_from.is_some() || result.invoked || result.stolen_makima {
                return Err("Elige una carta aliada viva que ocupe hueco.".to_string());
            }
            let src_entry = game.openings[si].clone();
            let src_stars = stars_of(game, &src_entry, pid, &game.results[si].clone());
            let tgt_stars = stars_of(game, &entry, pid, &result);
            if tgt_stars >= src_stars {
                return Err("Elige una carta aliada con menos estrellas que Askeladd.".to_string());
            }
            let euros = tparam(data, targeting, "euros", 5);
            if crate::state::saldo_before(game, pid, game.results.len()) < euros {
                return Err("Askeladd: necesitas más euros para el ritual.".to_string());
            }
            let mult = tparam(data, targeting, "mult", 2);
            mark_used_once(&mut game.results[si], "askeladd-double");
            let mut r = result.clone();
            add_card_stars(data, game, &entry, pid, &mut r, tgt_stars * (mult - 1));
            game.results[index] = r;
            game.money_bonus[pid] -= euros;
            return Ok(ResolveOutcome::Done);
        }
        "hancock-stone" => {
            let owner = 1 - pid;
            // El JS no valida el dueño del objetivo en resolveTarget (lo restringe la UI).
            if !state.js_target_policy && result.winner != Some(owner) {
                return Err("Elige una carta rival.".to_string());
            }
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            if entry.gender != "Male" {
                return Err("Solo funciona con hombres.".to_string());
            }
            let si = find_src(game, "16342", true).ok_or_else(|| "Hancock ya no está en tu equipo.".to_string())?;
            let target_stars = tparam(data, targeting, "targetStars", 1);
            let now = stars_of(game, &entry, owner, &result);
            if now <= target_stars {
                return Err("Ya tiene menos o igual estrellas que el objetivo.".to_string());
            }
            let absorbed = absorbs_directed(&state.protected_ids, owner, &entry, &result);
            mark_used_once(&mut game.results[si], "hancock-stone");
            if absorbed {
                absorb_directed_hit(data, game, &state.protected_ids, index, rng);
            } else {
                damage_card_stars(data, game, &state.protected_ids, index, now - target_stars, false, reflect(Some(si)), rng);
                game.results[index].flags.insert("hancockBlocked".to_string(), 1);
            }
            return Ok(ResolveOutcome::Done);
        }
        "kuroko-discount" => {
            let si = find_src(game, "mal-18769", true).ok_or_else(|| "Kuroko ya no está en tu equipo.".to_string())?;
            if result.winner != Some(pid) || result.destroyed || result.moved_from.is_some() || result.invoked || result.stolen_makima {
                return Err("Elige una carta aliada viva que ocupe hueco.".to_string());
            }
            let ab = ability_for(data, &entry, None).filter(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()))
                .ok_or_else(|| "Esa carta no tiene habilidad manual.".to_string())?;
            let _ = ab;
            if result.kuroko_discount > 0 {
                return Err("Su habilidad ya está abaratada.".to_string());
            }
            if ability_mana_cost(data, &entry, Some(&result)) + state.manual_cost_plus[pid] < 2 {
                return Err("Su habilidad cuesta menos de 2: no se puede abaratar.".to_string());
            }
            let amount = tparam(data, targeting, "amount", 1);
            game.results[index].kuroko_discount = amount;
            mark_used_once(&mut game.results[si], "kuroko-discount");
            return Ok(ResolveOutcome::Done);
        }
        "netero-sacrifice" | "dazai-sacrifice" => {
            let owner = 1 - pid;
            let default_id = if effect == "netero-sacrifice" { "mal-14489" } else { "89198" };
            // El JS no valida el dueño del objetivo en resolveTarget (lo restringe la UI).
            if !state.js_target_policy && result.winner != Some(owner) {
                return Err("Elige una carta rival.".to_string());
            }
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_src(game, default_id, true).ok_or_else(|| "La fuente ya no está en tu equipo.".to_string())?;
            if effect == "netero-sacrifice" {
                let src_entry = game.openings[si].clone();
                let src_stars = stars_of(game, &src_entry, pid, &game.results[si].clone());
                let tgt_stars = stars_of(game, &entry, owner, &result);
                if tgt_stars <= src_stars {
                    return Err("Solo contra quien tenga más estrellas que Netero.".to_string());
                }
            }
            let absorbed = absorbs_directed(&state.protected_ids, owner, &entry, &result);
            mark_used_once(&mut game.results[si], &effect);
            if state.js_target_policy && game.results[index].winner.is_none() && !game.results[index].destroyed {
                // JS: damageCardStars sin dueño acaba en clearWonResult (marca destruida).
                clear_won_result(data, game, index, rng);
            } else if absorbed {
                absorb_directed_hit(data, game, &state.protected_ids, index, rng);
            } else {
                damage_card_stars(data, game, &state.protected_ids, index, 999, true, reflect(Some(si)), rng);
            }
            damage_card_stars(data, game, &state.protected_ids, si, 999, true, None, rng);
            return Ok(ResolveOutcome::Done);
        }
        "rem-silence" => {
            let owner = 1 - pid;
            if result.winner != Some(owner) {
                return Err("Elige una carta rival.".to_string());
            }
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_src(game, "88575", true).ok_or_else(|| "Rem ya no está en tu equipo.".to_string())?;
            let manual_ok = ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if result.destroyed || result.moved_from.is_some() || !manual_ok || result.flags.contains_key("abilityDisabled") || result.flags.contains_key("hancockBlocked") {
                return Err("Esa carta no tiene una habilidad manual disponible.".to_string());
            }
            mark_used_once(&mut game.results[si], "rem-silence");
            if absorb_directed_hit(data, game, &state.protected_ids, index, rng) {
                return Ok(ResolveOutcome::Done);
            }
            game.results[index].flags.insert("abilityDisabled".to_string(), 1);
            return Ok(ResolveOutcome::Done);
        }
        "koro-teach" => {
            let si = find_src(game, "65643", true).ok_or_else(|| "Koro-sensei ya no está en tu equipo.".to_string())?;
            if result.winner != Some(pid) || result.destroyed {
                return Err("Elige una carta aliada viva.".to_string());
            }
            let src_entry = game.openings[si].clone();
            let src_stars = stars_of(game, &src_entry, pid, &game.results[si].clone());
            let tgt_stars = stars_of(game, &entry, pid, &result);
            if tgt_stars >= src_stars {
                return Err("Solo aliadas con menos estrellas que Koro-sensei.".to_string());
            }
            if targeting.picks.contains(&index) {
                return Err("Ya elegiste esa carta.".to_string());
            }
            let mult = tparam(data, targeting, "mult", 2);
            let mut r = result.clone();
            add_card_stars(data, game, &entry, pid, &mut r, tgt_stars * (mult - 1));
            game.results[index] = r;
            targeting.picks.push(index);
            let count = tparam(data, targeting, "count", 2);
            if targeting.picks.len() as i64 >= count {
                return Ok(ResolveOutcome::Done);
            }
            let more = game.results.iter().enumerate().any(|(i, r)| {
                r.winner == Some(pid) && !r.destroyed && !targeting.picks.contains(&i)
                    && game.openings.get(i).map(|o| {
                        let mut rc = r.clone();
                        card_stars(data, game, o, pid, &mut rc) < src_stars
                    }).unwrap_or(false)
            });
            return Ok(if more { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done });
        }
        "shield-ally-choice" => {
            if result.winner != Some(pid) || result.destroyed || result.invoked
                || result.moved_from.is_some() || result.stolen_makima
                || targeting.first_index == Some(index)
            {
                return Err("Elige una carta aliada viva distinta de la que da el escudo.".to_string());
            }
            game.results[index].shield = true;
            return Ok(ResolveOutcome::Done);
        }
        "geass-transfer" => {
            if targeting.phase.as_deref() != Some("enemy") {
                if result.winner != Some(pid) || result.destroyed {
                    return Err("Elige una carta aliada viva.".to_string());
                }
                targeting.phase = Some("enemy".to_string());
                targeting.first_index = Some(index);
                return Ok(ResolveOutcome::KeepTargeting);
            }
            let ally_idx = targeting.first_index.ok_or_else(|| "Falta la carta aliada.".to_string())?;
            if result.winner != Some(1 - pid) || result.destroyed {
                return Err("Elige una carta rival viva.".to_string());
            }
            if is_untargetable(data, &entry, &result) {
                return Err("No puede ser objetivo.".to_string());
            }
            let ally_entry = game.openings[ally_idx].clone();
            {
                let mut r = game.results[ally_idx].clone();
                add_card_stars(data, game, &ally_entry, pid, &mut r, tparam(data, targeting, "gain", 1));
                game.results[ally_idx] = r;
            }
            let src = find_source_item(game, pid, &src_id_str, false);
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(src), rng);
            return Ok(ResolveOutcome::Done);
        }
        "cavalry-charge" => {
            if targeting.phase.as_deref() != Some("enemy") {
                if result.winner != Some(pid) || result.destroyed {
                    return Err("Elige 1 aliado vivo.".to_string());
                }
                targeting.phase = Some("enemy".to_string());
                targeting.first_index = Some(index);
                return Ok(ResolveOutcome::KeepTargeting);
            }
            let Some(ally_idx) = targeting.first_index else {
                return Err("Falta la carta aliada.".to_string());
            };
            if result.winner != Some(1 - pid) || result.destroyed {
                return Err("Elige 1 enemigo vivo.".to_string());
            }
            if state.protected_ids[1 - pid].contains(&entry.id_string()) || result.protected {
                return Err("Está protegida.".to_string());
            }
            if is_untargetable(data, &entry, &result) {
                return Err("No puede ser objetivo.".to_string());
            }
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            if let Some(si) = find_src(game, "46496", false) {
                mark_used_once(&mut game.results[si], "cavalry-charge");
            }
            clear_won_result(data, game, index, rng);
            clear_won_result(data, game, ally_idx, rng);
            return Ok(ResolveOutcome::Done);
        }
        _ => {}
    }

    // ===== Guarda genérica de validez de objetivo =====
    let is_revive = matches!(effect.as_str(), "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed");
    let ally_effects = [
        "marco-heal", "protect-buff", "protect-choice", "equalize-ally-points", "odokawa-discard",
        "swap-one-anime", "revive-own-destroyed", "alluka-trade-revive", "clean-one-destroyed",
    ];
    let any_owner_effects = ["copy-ability", "move-up-to-3-stars", "law-swap"];
    let expected_owner: Option<usize> = if is_revive {
        if !(result.destroyed && result.destroyed_owner == Some(pid)) {
            return Err("No hay cartas destruidas propias para revivir.".to_string());
        }
        Some(pid)
    } else if ally_effects.contains(&effect.as_str()) {
        Some(pid)
    } else if any_owner_effects.contains(&effect.as_str()) {
        result.winner
    } else {
        Some(1 - pid)
    };
    if !is_revive {
        match expected_owner {
            Some(o) if result.winner != Some(o) => return Err("Esa carta no es un objetivo válido.".to_string()),
            None => return Err("Esa carta no es un objetivo válido.".to_string()),
            _ => {}
        }
    }
    if effect == "copy-ability" {
        let copyable = ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
        if !copyable {
            return Err("Solo se pueden copiar habilidades activables (⚡).".to_string());
        }
    }
    let owner = expected_owner.unwrap_or(pid);
    if owner == 1 - pid && taunt_restriction_active(game, pid, &effect) {
        let legal = taunt_legal_targets(data, game, state, pid, &effect, Some(&targeting.params), targeting.source_id.as_deref());
        let is_legal = game.results[index].taunt && legal.contains(&TauntTarget::Slot(index));
        if !is_legal {
            return Err("😡 Esa carta no es la provocadora: debes elegir a una carta que provoque.".to_string());
        }
    }
    let exempt_generic = matches!(effect.as_str(), "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed" | "copy-ability" | "marco-heal" | "protect-buff");
    if !exempt_generic {
        // Invulnerabilidad (untargetable) excluye; inmortal ya no: solo frena la
        // destrucción y el suelo de estrellas.
        if is_untargetable(data, &entry, &result) {
            return Err("No puede ser objetivo de habilidades.".to_string());
        }
        // Escudo/protección absorben el efecto dirigido (el escudo se gasta y el
        // portador gana su bono). Los efectos de daño lo hacen en damage_card_stars.
        if effect != "unprotect" && !STAR_DAMAGE_EFFECTS.contains(&effect.as_str()) && owner != pid
            && absorb_directed_hit(data, game, &state.protected_ids, index, rng)
        {
            // La habilidad queda absorbida pero se consume como una activación normal.
            if let Some(si) = find_source_item(game, pid, &src_id_str, false) {
                mark_used_once(&mut game.results[si], &effect);
            }
            if effect == "pay5-delete-any" {
                game.money_bonus[pid] -= tparam(data, targeting, "cost", 5);
            }
            return Ok(ResolveOutcome::Done);
        }
    }
    let protected = is_protected(state, owner, &entry, &result);
    let src_default = |default_id: &str| -> String {
        if src_id_str.is_empty() { default_id.to_string() } else { src_id_str.clone() }
    };

    match effect.as_str() {
        "coin-delete" => {
            if protected {
                return Err("Está protegida.".to_string());
            }
            clear_won_result(data, game, index, rng);
            Ok(ResolveOutcome::Done)
        }
        "law-swap" => {
            if protected {
                return Err("Está protegida y no se puede intercambiar.".to_string());
            }
            if result.destroyed {
                return Err("Está destruida.".to_string());
            }
            if result.moved_from.is_some() || result.stolen_makima || result.slot_freed {
                return Err("Esa carta no ocupa un hueco normal.".to_string());
            }
            let owner_of = |game: &Game, i: usize| game.results[i].winner.unwrap_or(pid);
            if targeting.phase.as_deref() != Some("second") {
                targeting.phase = Some("second".to_string());
                targeting.first_index = Some(index);
                return Ok(ResolveOutcome::KeepTargeting);
            }
            let first_idx = targeting.first_index.ok_or_else(|| "Falta la primera carta.".to_string())?;
            if first_idx == index {
                return Err("Elige otra carta distinta.".to_string());
            }
            let first_entry = game.openings[first_idx].clone();
            let first_result = game.results[first_idx].clone();
            if first_result.destroyed
                || first_result.moved_from.is_some()
                || first_result.stolen_makima
                || first_result.slot_freed
                || is_protected(state, owner_of(game, first_idx), &first_entry, &first_result)
            {
                return Ok(ResolveOutcome::Done);
            }
            let first_owner = owner_of(game, first_idx);
            let second_owner = owner_of(game, index);
            // Law is a position swap between normal slot cards: no yellow strip,
            // no moved marker and no slot loss; each occupies the other's slot.
            move_card_result(&mut game.results[first_idx], second_owner);
            game.results[first_idx].moved_from = None;
            game.results[first_idx].stolen_makima = false;
            game.results[first_idx].slot_freed = false;
            move_card_result(&mut game.results[index], first_owner);
            game.results[index].moved_from = None;
            game.results[index].stolen_makima = false;
            game.results[index].slot_freed = false;
            Ok(ResolveOutcome::Done)
        }
        "discard-delete-rival" => {
            if protected {
                return Err("Está protegida.".to_string());
            }
            let catalog_idx = data.characters.iter().position(|c| c.id_string() == entry.id_string()).unwrap_or(usize::MAX);
            let max_stars = tparam(data, targeting, "maxStars", 4);
            if catalog_idx != usize::MAX && crate::state::base_stars_for_index(data, catalog_idx) > max_stars {
                return Err("Tiene demasiadas estrellas base.".to_string());
            }
            let pitou_idx = find_source_item(game, pid, &src_id_str, false).filter(|&si| si != index && game.results[si].winner == Some(pid));
            clear_won_result(data, game, index, rng);
            if let Some(pi) = pitou_idx {
                clear_won_result(data, game, pi, rng);
            }
            Ok(ResolveOutcome::Done)
        }
        "swap-one-anime" => {
            if entry.id_string() == "11" {
                return Err("Edward no puede intercambiarse por otro de su anime.".to_string());
            }
            let target_anime = entry.anime.clone();
            let replacement = exchange_pool_char(data, game, rng, &|cand: &CardData| cand.anime == target_anime && ability_for(data, cand, None).is_some(), Some(index))
                .ok_or_else(|| "No hay reemplazos de ese anime disponibles.".to_string())?;
            game.openings[index] = replacement;
            Ok(ResolveOutcome::Done)
        }
        "clean-one-destroyed" => {
            game.results[index] = RoundResult { unsold: true, ..Default::default() };
            log_hist2(state, game, HistoryEntry {
                typ: "clean-one-destroyed".to_string(), pid: Some(pid), target_pid: Some(pid), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "burn-one" => {
            invoke_mark_burned_slot(data, game, state, index, pid, &targeting.label, index as i64 + 1);
            Ok(ResolveOutcome::Done)
        }
        "poison-one" => {
            invoke_mark_poisoned_slot(data, game, state, index, pid, &targeting.label, index as i64 + 1);
            Ok(ResolveOutcome::Done)
        }
        "poison-strike" => {
            let died = damage_card_stars(data, game, &state.protected_ids, index, 1, false, reflect(find_source_item(game, pid, &src_id_str, false)), rng);
            let t_name = game.openings[index].name.clone();
            let t_anime = game.openings[index].anime.clone();
            let t_owner = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(owner);
            log_hist2(state, game, HistoryEntry {
                typ: "poison-strike".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(t_name.clone()), anime: Some(t_anime.clone()),
                amount: Some(1), destroyed: died, ..Default::default()
            });
            if !died {
                invoke_mark_poisoned_slot(data, game, state, index, pid, &targeting.label, index as i64 + 1);
            }
            let _ = t_owner;
            Ok(ResolveOutcome::Done)
        }
        "fire-strike" => {
            let died = damage_card_stars(data, game, &state.protected_ids, index, 1, false, reflect(find_source_item(game, pid, &src_id_str, false)), rng);
            let t_name = game.openings[index].name.clone();
            let t_anime = game.openings[index].anime.clone();
            log_hist2(state, game, HistoryEntry {
                typ: "fire-strike".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(t_name), anime: Some(t_anime),
                amount: Some(1), destroyed: died, ..Default::default()
            });
            if !died {
                invoke_mark_burned_slot(data, game, state, index, pid, &targeting.label, index as i64 + 1);
            }
            Ok(ResolveOutcome::Done)
        }
        "poison-rival-card" => {
            let stars_now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let kill_at = tparam(data, targeting, "killAt", 1);
            if stars_now <= kill_at && !result.shield {
                clear_won_result(data, game, index, rng);
            } else {
                let si = find_source_item(game, pid, &src_id_str, false);
                damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(si), rng);
            }
            Ok(ResolveOutcome::Done)
        }
        "pay5-delete-any" => {
            if protected {
                return Err("Está protegida.".to_string());
            }
            game.money_bonus[pid] -= tparam(data, targeting, "cost", 5);
            clear_won_result(data, game, index, rng);
            Ok(ResolveOutcome::Done)
        }
        "revive-own-destroyed" => {
            revive_result(game, pid, index);
                    grant_ai_on_join(data, game, pid, &entry);
            Ok(ResolveOutcome::Done)
        }
        "karma-sting" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false).filter(|&i| i != index)
                .or_else(|| find_source_item(game, pid, "71933", false))
                .ok_or_else(|| "Karma ya no está en tu equipo.".to_string())?;
            let src_entry = game.openings[si].clone();
            let src_stars = {
                let mut r = game.results[si].clone();
                card_stars(data, game, &src_entry, pid, &mut r)
            };
            let tgt_stars = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if tgt_stars >= src_stars {
                return Err("Solo contra quien tenga menos estrellas que Karma.".to_string());
            }
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "steal-up-to-3-stars" => {
            game.results[index].stolen_makima = true;
            game.results[index].slot_freed = true;
            record_slot_loss(state, game, owner, pid, &entry, index as i64 + 1, &targeting.label);
            move_card_result(&mut game.results[index], pid);
            grant_ai_on_join(data, game, pid, &entry);
            Ok(ResolveOutcome::Done)
        }
        "alluka-trade-revive" => {
            let mut sac_candidates: Vec<usize> = Vec::new();
            for owner in 0..2usize {
                for (i, r) in game.results.iter().enumerate() {
                    if i == index || r.winner != Some(owner) || r.destroyed { continue; }
                    if let Some(o) = game.openings.get(i) {
                        if o.id_string() != "mal-52425"
                            && !is_protected(state, owner, o, r)
                            && !is_immortal(data, o, r)
                        {
                            sac_candidates.push(i);
                        }
                    }
                }
            }
            if sac_candidates.is_empty() {
                return Err("Alluka: no hay carta viva para sacrificar.".to_string());
            }
            let sac = sac_candidates[((rng() * sac_candidates.len() as f64).floor() as usize).min(sac_candidates.len() - 1)];
            revive_result(game, pid, index);
                    grant_ai_on_join(data, game, pid, &entry);
            clear_won_result(data, game, sac, rng);
            Ok(ResolveOutcome::Done)
        }
        "equalize-ally-points" => {
            let si = find_source_item(game, pid, &src_id_str, false).filter(|&i| i != index)
                .ok_or_else(|| "Bentham ya no está en tu equipo.".to_string())?;
            let src_entry = game.openings[si].clone();
            let src_stars = {
                let mut r = game.results[si].clone();
                card_stars(data, game, &src_entry, pid, &mut r)
            };
            let tgt_stars = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let delta = tgt_stars - src_stars;
            if delta >= 0 {
                let mut r = game.results[si].clone();
                add_card_stars(data, game, &src_entry, pid, &mut r, delta);
                game.results[si] = r;
            } else {
                damage_card_stars(data, game, &state.protected_ids, si, -delta, false, None, rng);
            }
            Ok(ResolveOutcome::Done)
        }
        "minus-two-enemies" => {
            let si = find_source_item(game, pid, &src_id_str, false);
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(si), rng);
            let remaining = if targeting.remaining > 0 { targeting.remaining } else { tparam(data, targeting, "count", 2) };
            if remaining > 1 {
                targeting.remaining = remaining - 1;
                let rival_alive = game.results.iter().any(|r| r.winner == Some(owner) && !r.destroyed);
                return Ok(if rival_alive { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done });
            }
            Ok(ResolveOutcome::Done)
        }
        "rival-damage" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "mal-4318", false));
            let dmg = tparam(data, targeting, "damage", 2).max(0);
            damage_card_stars(data, game, &state.protected_ids, index, dmg, false, None, rng);
            if let Some(s) = si {
                mark_used_once(&mut game.results[s], "rival-damage");
            }
            Ok(ResolveOutcome::Done)
        }
        "divide-stars" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "62", false));
            let cur = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let divisor = tparam(data, targeting, "divisor", 2).max(1);
            let to_stars = cur / divisor;
            let dmg = if to_stars <= 0 { cur.max(1) } else { cur - to_stars };
            damage_card_stars(data, game, &state.protected_ids, index, dmg, false, reflect(si), rng);
            if let Some(s) = si {
                mark_used_round(&mut game.results[s], "divide-stars", state.turn_round);
            }
            Ok(ResolveOutcome::Done)
        }
        "renji-roar" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "mal-906", false))
                .ok_or_else(|| "Renji ya no está en tu equipo.".to_string())?;
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(Some(si)), rng);
            let src_entry = game.openings[si].clone();
            let mut r = game.results[si].clone();
            add_card_stars(data, game, &src_entry, pid, &mut r, tparam(data, targeting, "gain", 1));
            game.results[si] = r;
            Ok(ResolveOutcome::Done)
        }
        "steal-3-stars" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "87275", false))
                .ok_or_else(|| "Kaneki ya no está en tu equipo.".to_string())?;
            mark_used_round(&mut game.results[si], "steal-3-stars", state.turn_round);
            let before = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let amount = tparam(data, targeting, "amount", 3);
            let died = damage_card_stars(data, game, &state.protected_ids, index, amount, false, reflect(Some(si)), rng);
            let after = if died { 0 } else { stars_of(game, &entry, owner, &game.results[index].clone()) };
            let lost = if died { before.min(amount) } else { (before - after).max(0) };
            let src_entry = game.openings[si].clone();
            let mut r = game.results[si].clone();
            add_card_stars(data, game, &src_entry, pid, &mut r, lost);
            game.results[si] = r;
            Ok(ResolveOutcome::Done)
        }
        "unprotect" => {
            let was_protected = protected;
            let was_shielded = result.shield;
            if !was_protected && !was_shielded {
                return Err("No está protegida ni tiene escudo.".to_string());
            }
            if let Some(list) = state.protected_ids.get_mut(owner) {
                list.retain(|id| id != &entry.id_string());
            }
            game.results[index].protected = false;
            game.results[index].shield = false;
            if was_shielded {
                trigger_shield_burst(data, game, &state.protected_ids, owner, &entry, Some(index), rng);
            }
            Ok(ResolveOutcome::Done)
        }
        "beerus-hakai" => {
            let si = find_source_item(game, pid, &src_id_str, false);
            if let Some(s) = si {
                mark_used_once(&mut game.results[s], "beerus-hakai");
            }
            damage_card_stars(data, game, &state.protected_ids, index, 999, true, reflect(si), rng);
            Ok(ResolveOutcome::Done)
        }
        "buu-cookie" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "1012", false))
                .ok_or_else(|| "Buu ya no está en tu equipo.".to_string())?;
            let target_stars = tparam(data, targeting, "targetStars", 1);
            let before = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            game.results[index].flags.insert("cookie".to_string(), 1);
            game.results[index].flags.insert("cookieBy".to_string(), pid as i64);
            game.results[index].flags.insert("cookieStarsLost".to_string(), before - target_stars);
            if before > target_stars {
                damage_card_stars(data, game, &state.protected_ids, index, before - target_stars, false, reflect(Some(si)), rng);
            } else if before < target_stars {
                let mut r = game.results[index].clone();
                add_card_stars(data, game, &entry, owner, &mut r, target_stars - before);
                game.results[index] = r;
            }
            damage_card_stars(data, game, &state.protected_ids, si, tparam(data, targeting, "selfDamage", 1), false, None, rng);
            Ok(ResolveOutcome::Done)
        }
        "kamusari" => {
            let target_stars = tparam(data, targeting, "targetStars", 1);
            let now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if now <= target_stars {
                return Err("Ya está en el mínimo de estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "727", false))
                .ok_or_else(|| "Shanks ya no está en tu equipo.".to_string())?;
            mark_used_once(&mut game.results[si], "kamusari");
            damage_card_stars(data, game, &state.protected_ids, index, now - target_stars, false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "bakugou-dice" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, true).or_else(|| find_source_item(game, pid, "88892", true))
                .ok_or_else(|| "Bakugou ya no está en tu equipo.".to_string())?;
            let sides = tparam(data, targeting, "sides", 2).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            damage_card_stars(data, game, &state.protected_ids, index, roll, false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "garou-hunt" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let limit = tparam(data, targeting, "starsLimit", 3);
            let now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if now > limit {
                return Err("Solo contra cartas de ese límite de estrellas o menos.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, true).or_else(|| find_source_item(game, pid, "89277", true))
                .ok_or_else(|| "Garou ya no está en tu equipo.".to_string())?;
            damage_card_stars(data, game, &state.protected_ids, index, 999, false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "psychic-destroy-weaker" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false)
                .or_else(|| find_source_item(game, pid, "90107", false))
                .ok_or_else(|| "Kusuo ya no está en tu equipo.".to_string())?;
            let holder_stars = stars_now(data, game, si, pid);
            let now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if now >= holder_stars {
                return Err("Kusuo solo destruye a quien tenga menos estrellas que él.".to_string());
            }
            damage_card_stars(data, game, &state.protected_ids, index, 999, false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "demon-hunt" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false)
                .or_else(|| find_source_item(game, pid, "137081", false))
                .ok_or_else(|| "Aki ya no está en tu equipo.".to_string())?;
            damage_card_stars(data, game, &state.protected_ids, si, 1, false, None, rng);
            damage_card_stars(data, game, &state.protected_ids, index, 2, false, reflect(Some(si)), rng);
            Ok(ResolveOutcome::Done)
        }
        "flame-alchemy" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false)
                .or_else(|| find_source_item(game, pid, "68", false))
                .ok_or_else(|| "Roy ya no está en tu equipo.".to_string())?;
            let died = damage_card_stars(data, game, &state.protected_ids, index, 2, false, reflect(Some(si)), rng);
            let t_name = game.openings[index].name.clone();
            let t_anime = game.openings[index].anime.clone();
            log_hist2(state, game, HistoryEntry {
                typ: "flame-alchemy".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(t_name), anime: Some(t_anime),
                amount: Some(2), destroyed: died, ..Default::default()
            });
            if !died {
                invoke_mark_burned_slot(data, game, state, index, pid, &targeting.label, index as i64 + 1);
            }
            Ok(ResolveOutcome::Done)
        }
        "odokawa-discard" => {
            let si = find_source_item(game, pid, &src_id_str, true).or_else(|| find_source_item(game, pid, "mal-191215", true))
                .ok_or_else(|| "Odokawa ya no está en tu equipo.".to_string())?;
            if index == si {
                return Err("Elige otra carta aliada, no a Odokawa.".to_string());
            }
            if result.winner != Some(pid) || result.destroyed || result.moved_from.is_some() || result.invoked || result.stolen_makima {
                return Err("Elige una carta aliada viva que ocupe hueco.".to_string());
            }
            let euros = tparam(data, targeting, "euros", 10);
            if crate::state::saldo_before(game, pid, game.results.len()) < euros {
                return Err("Odokawa: necesitas más euros para hacer el viaje.".to_string());
            }
            mark_used_once(&mut game.results[si], "odokawa-discard");
            game.results[index].moved_from = Some(pid);
            game.results[index].slot_freed = true;
            move_card_result(&mut game.results[index], pid);
            game.results[si].moved_from = Some(pid);
            game.results[si].slot_freed = true;
            move_card_result(&mut game.results[si], pid);
            damage_card_stars(data, game, &state.protected_ids, index, 999, true, None, rng);
            damage_card_stars(data, game, &state.protected_ids, si, 999, true, None, rng);
            game.money_bonus[pid] -= euros;
            Ok(ResolveOutcome::Done)
        }
        "final-flash" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "913", false))
                .ok_or_else(|| "Vegeta ya no está en tu equipo.".to_string())?;
            mark_used_once(&mut game.results[si], "final-flash");
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "targetDamage", 2), false, reflect(Some(si)), rng);
            let splash_dmg = tparam(data, targeting, "splashDamage", 1);
            let splash_indices: Vec<usize> = game
                .results
                .iter()
                .enumerate()
                .filter(|(i, r)| *i != index && r.winner == Some(owner) && !r.destroyed)
                .filter(|(i, r)| {
                    game.openings.get(*i).map(|o| {
                        !is_untargetable(data, o, r) && !is_marco(data, o)
                    }).unwrap_or(false)
                })
                .map(|(i, _)| i)
                .collect();
            for idx in splash_indices {
                damage_card_stars(data, game, &state.protected_ids, idx, splash_dmg, false, reflect(Some(si)), rng);
            }
            for idx in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][idx].clone();
                if inv.destroyed || is_immortal(data, &inv.card, &RoundResult::default()) || is_untargetable(data, &inv.card, &RoundResult::default()) {
                    continue; // la inmortalidad nunca se destruye
                }
                if is_marco(data, &inv.card) {
                    continue;
                }
                if absorb_invoked_hit(data, game, &state.protected_ids, owner, idx, rng) {
                    continue;
                }
                let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, ..Default::default() };
                let stars_now = card_stars(data, game, &inv.card, owner, &mut pseudo);
                if stars_now - splash_dmg <= 0 {
                    destroy_invoked(data, game, owner, idx, Some(stars_now), rng);
                } else if is_sanji_card(data, &inv.card, &pseudo) {
                    game.invoked[owner][idx].star_delta -= splash_dmg;
                } else {
                    let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &inv.card, owner, Some(&pseudo)));
                    game.invoked[owner][idx].stars = Some(base - splash_dmg);
                }
            }
            Ok(ResolveOutcome::Done)
        }
        "marco-heal" => {
            let heal_idx = data.characters.iter().position(|c| c.id_string() == entry.id_string())
                .ok_or_else(|| "Carta no encontrada.".to_string())?;
            let heal_base = crate::state::base_stars_for_index(data, heal_idx);
            let now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if now >= heal_base {
                return Err("Ya está en sus estrellas base.".to_string());
            }
            let mut r = result.clone();
            add_card_stars(data, game, &entry, owner, &mut r, heal_base - now);
            game.results[index] = r;
            Ok(ResolveOutcome::Done)
        }
        "death-note" => {
            if protected {
                return Err("Está protegida y no se puede eliminar.".to_string());
            }
            clear_won_result(data, game, index, rng);
            Ok(ResolveOutcome::Done)
        }
        "pochita-bite" => {
            let si = find_source_item(game, pid, &src_id_str, false).or_else(|| find_source_item(game, pid, "170266", false));
            if let Some(s) = si {
                mark_used_once(&mut game.results[s], "pochita-bite");
            }
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect(si), rng);
            Ok(ResolveOutcome::Done)
        }
        "copy-ability" => {
            let source_ability = ability_for(data, &entry, None).ok_or_else(|| "Sin habilidad que copiar.".to_string())?;
            if find_source_item(game, pid, "85", false).is_none() {
                return Err("Kakashi ya no puede copiar esa habilidad.".to_string());
            }
            // Solo habilidades activables (⚡): las pasivas y las de compra no se copian.
            if !MANUAL_EFFECTS.contains(&source_ability.effect.as_str()) {
                return Err("Solo se pueden copiar habilidades activables (⚡), no pasivas.".to_string());
            }
            award_manual_ability(data, state, pid, &entry, game.index as i64 + 1);
            Ok(ResolveOutcome::Done)
        }
        "move-up-to-3-stars" => {
            let from_pid = result.winner.ok_or_else(|| "Sin equipo.".to_string())?;
            game.results[index].moved_from = Some(from_pid);
            game.results[index].slot_freed = true;
            record_slot_loss(state, game, from_pid, 1 - from_pid, &entry, index as i64 + 1, &targeting.label);
            move_card_result(&mut game.results[index], 1 - from_pid);
            Ok(ResolveOutcome::Done)
        }
        "switch-team-enemy" => {
            let max_stars = tparam(data, targeting, "maxStars", 2);
            let mut rc = result.clone();
            let now = card_stars(data, game, &entry, owner, &mut rc);
            if now > max_stars {
                return Err(format!("«{}» tiene {}★: solo puedes cambiar cartas de {}★ o menos.", entry.name, now, max_stars));
            }
            let from_pid = result.winner.unwrap_or(owner);
            game.results[index].moved_from = Some(from_pid);
            game.results[index].slot_freed = true;
            record_slot_loss(state, game, from_pid, pid, &entry, index as i64 + 1, &targeting.label);
            move_card_result(&mut game.results[index], pid);
            Ok(ResolveOutcome::Done)
        }
        "protect-choice" => {
            let id = entry.id_string();
            if !state.protected_ids[pid].contains(&id) {
                state.protected_ids[pid].push(id);
            }
            let mut r = result.clone();
            r.protected = true;
            game.results[index] = r;
            Ok(ResolveOutcome::Done)
        }
        "protect-buff" => {
            let src = src_id_str.as_str();
            let self_id = if src.is_empty() { "319" } else { src };
            if entry.id_string() == self_id {
                return Err("Rukia no puede protegerse a sí misma.".to_string());
            }
            let id = entry.id_string();
            if !state.protected_ids[pid].contains(&id) {
                state.protected_ids[pid].push(id);
            }
            let mut r = result.clone();
            r.protected = true;
            add_card_stars(data, game, &entry, pid, &mut r, tparam(data, targeting, "stars", 1));
            game.results[index] = r;
            Ok(ResolveOutcome::Done)
        }
        _ => Err("Efecto aún no portado en resolve.".to_string()),
    }
}

pub fn pool_invoke_candidate(data: &GameData, game: &Game, current_index: usize, rng: &mut dyn FnMut() -> f64) -> Option<CardData> {
    let candidates: Vec<CardData> = game
        .openings
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < current_index)
        .filter(|(i, _)| !game.results.get(*i).map(|r| r.winner.is_some()).unwrap_or(false))
        .filter(|(_, o)| ability_for(data, o, None).is_some())
        .filter(|(_, o)| !already_summoned_or_owned(game, &o.id_string()))
        .map(|(_, o)| o.clone())
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
    Some(candidates[pick].clone())
}

pub fn grant_on_card_destroyed(data: &GameData, game: &mut Game, dead_owner: usize, rng: &mut dyn FnMut() -> f64) {
    for pid in 0..2 {
        let indices: Vec<usize> = game.results.iter().enumerate().filter(|(_, r)| r.winner == Some(pid)).map(|(i, _)| i).collect();
        for idx in indices {
            let entry = game.openings[idx].clone();
            let mut r = game.results[idx].clone();
            if entry.id_string() == "246" && pid == dead_owner && r.flags.get("saiyanGranted").copied() != Some(1) {
                r.flags.insert("saiyanGranted".to_string(), 1);
                let gain = param_for_id(data, "246", "saiyan-bonus", "points").unwrap_or(10);
                add_card_stars(data, game, &entry, pid, &mut r, gain);
                game.results[idx] = r;
            } else if entry.id_string() == "145341" {
                let granted = r.flags.get("mikeyGranted").copied().unwrap_or(0);
                let max_bonus = param_for_id(data, "145341", "mikey-vengeance", "maxBonus").unwrap_or(3);
                if granted < max_bonus {
                    r.flags.insert("mikeyGranted".to_string(), granted + 1);
                    let per = param_for_id(data, "145341", "mikey-vengeance", "perDestroyed").unwrap_or(1);
                    add_card_stars(data, game, &entry, pid, &mut r, per);
                    game.results[idx] = r;
                }
            }
            // Kurapika (Emperor Time): cada baja de su equipo tira 1d6 de estrellas.
            if pid == dead_owner && has_effect(data, &entry, "emperor-time") {
                let sides = param_for_entry(data, &entry, "sides").unwrap_or(6).max(2);
                let roll = 1 + (rng() * sides as f64).floor() as i64;
                let mut r2 = game.results[idx].clone();
                add_card_stars(data, game, &entry, pid, &mut r2, roll);
                game.results[idx] = r2;
                game.pending_history.push(HistoryEntry {
                    typ: "dice-stars".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                    label: Some("Emperor Time".to_string()), name: Some(entry.name.clone()),
                    anime: Some(entry.anime.clone()), roll: Some(roll), sides: Some(sides),
                    ..Default::default()
                });
            }
        }
    }
}

pub fn restore_cookies(data: &GameData, game: &mut Game, owner: usize) {
    let indices: Vec<usize> = (0..game.results.len())
        .filter(|&i| {
            let r = &game.results[i];
            r.flags.get("cookie").copied() == Some(1) && r.flags.get("cookieBy").copied() == Some(owner as i64) && !r.destroyed
        })
        .collect();
    for idx in indices {
        let lost = game.results[idx].flags.get("cookieStarsLost").copied().unwrap_or(0);
        let entry = game.openings[idx].clone();
        let win_pid = game.results[idx].winner.unwrap_or(owner);
        let mut r = game.results[idx].clone();
        if lost != 0 {
            add_card_stars(data, game, &entry, win_pid, &mut r, lost);
        }
        r.flags.remove("cookie");
        r.flags.remove("cookieBy");
        r.flags.remove("cookieStarsLost");
        game.results[idx] = r;
        game.pending_history.push(HistoryEntry {
            typ: "cookie-restore".to_string(),
            pid: Some(owner),
            target_pid: Some(win_pid),
            round: idx as i64 + 1,
            name: Some(entry.name.clone()),
            anime: Some(entry.anime.clone()),
            amount: Some(lost),
            ..Default::default()
        });
    }
}

pub fn raw_points(data: &GameData, game: &Game, pid: usize) -> i64 {
    let mut total = 0i64;
    for (i, r) in game.results.iter().enumerate() {
        if r.winner == Some(pid) {
            if let Some(entry) = game.openings.get(i) {
                let mut rc = r.clone();
                total += card_stars(data, game, entry, pid, &mut rc);
            }
        }
    }
    for inv in &game.invoked[pid] {
        let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, destroyed: inv.destroyed, destroyed_owner: if inv.destroyed { Some(pid) } else { None }, ..Default::default() };
        total += card_stars(data, game, &inv.card, pid, &mut pseudo);
    }
    total
}

pub fn points_for_player(data: &GameData, game: &mut Game, pid: usize) -> i64 {
    let mut own = raw_points(data, game, pid);
    if own < raw_points(data, game, 1 - pid) {
        if let Some(idx) = game.results.iter().position(|r| r.winner == Some(pid) && !r.destroyed && game.openings.get(game.results.iter().position(|x| std::ptr::eq(x, r)).unwrap_or(usize::MAX)).map(|o| o.id_string() == "123212").unwrap_or(false)).or_else(|| game.results.iter().enumerate().find(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| o.id_string() == "123212").unwrap_or(false)).map(|(i, _)| i)) {
            if game.results[idx].flags.get("comebackGranted").copied() != Some(1) {
                game.results[idx].flags.insert("comebackGranted".to_string(), 1);
                let gain = param_for_id(data, "123212", "comeback-bonus", "points").unwrap_or(3);
                let entry = game.openings[idx].clone();
                let mut r = game.results[idx].clone();
                add_card_stars(data, game, &entry, pid, &mut r, gain);
                game.results[idx] = r;
                own = raw_points(data, game, pid);
            }
        }
    }
    {
        let leftover_idx = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(pid)
                && !r.destroyed
                && game.openings.get(*i).map(|o| has_effect(data, o, "leftover-to-points") || r.copied_passive.as_deref() == Some("leftover-to-points")).unwrap_or(false)
        }).map(|(i, _)| i);
        if let Some(idx) = leftover_idx {
            let entry = game.openings[idx].clone();
            let per_euro = if game.results[idx].copied_passive.as_deref() == Some("leftover-to-points") {
                game.results[idx].copied_params.as_ref().and_then(|p| p.get("perEuro").copied()).unwrap_or(1)
            } else {
                param_for_entry(data, &entry, "perEuro").unwrap_or_else(|| param_default(data, "leftover-to-points", "perEuro", 1))
            };
            own += per_euro * crate::state::saldo_before(game, pid, game.results.len()).max(0);
        }
    }
    own
}

fn holder_for_effect(data: &GameData, game: &Game, owner: usize, effect: &str) -> Option<CardData> {
    for (i, r) in game.results.iter().enumerate() {
        if r.winner == Some(owner) && !r.destroyed {
            if let Some(o) = game.openings.get(i) {
                if has_effect(data, o, effect) || r.copied_passive.as_deref() == Some(effect) {
                    return Some(o.clone());
                }
            }
        }
    }
    game.invoked.get(owner).and_then(|list| list.iter().find(|inv| {
        !inv.destroyed && has_effect(data, &inv.card, effect)
    }).map(|inv| inv.card.clone()))
}

/// Estados de fin de ronda (mismo orden que `endOfRoundStates` del JS):
/// 1) Roxy (+1 maná máximo), 2) aura de Chopper (cura veneno aliado),
/// 3) ticks de veneno (-1★, mínimo 1★, nunca destruye; por equipo 0/1,
///    huecos en orden de ronda y luego invocadas), 4) ticks de quemadura
///    (-1★ por ronda; a 0★ destrucción normal) en el mismo orden.
pub fn end_of_round_states(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
    let round = game.index as i64 + 1;
    for owner in 0..2usize {
        if let Some(card) = holder_for_effect(data, game, owner, "max-mana-per-round") {
            game.max_mana[owner] += 1;
            game.mana[owner] = (game.mana[owner] + 1).min(game.max_mana[owner]);
            let label = ability_for(data, &card, None).and_then(|a| a.label).unwrap_or_else(|| "Aprendiz de maga".to_string());
            log_hist2(state, game, HistoryEntry {
                typ: "mana-max".to_string(), pid: Some(owner), round, label: Some(label),
                name: Some(card.name.clone()), anime: Some(card.anime.clone()),
                effect: Some("max-mana-per-round".to_string()), amount: Some(1), ..Default::default()
            });
        }
    }
    for owner in 0..2usize {
        if holder_for_effect(data, game, owner, "chopper-aura").is_none() { continue; }
        for i in 0..game.results.len() {
            if game.results[i].winner == Some(owner) && !game.results[i].destroyed && game.results[i].poisoned {
                game.results[i].poisoned = false;
                let (name, anime) = game.openings.get(i).map(|o| (o.name.clone(), o.anime.clone())).unwrap_or_default();
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-cured".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    label: Some("Médico de a bordo".to_string()), name: Some(name), anime: Some(anime), ..Default::default()
                });
            }
        }
        for idx in 0..game.invoked[owner].len() {
            if !game.invoked[owner][idx].destroyed && game.invoked[owner][idx].poisoned {
                game.invoked[owner][idx].poisoned = false;
                let card = game.invoked[owner][idx].card.clone();
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-cured".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    label: Some("Médico de a bordo".to_string()), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..Default::default()
                });
            }
        }
    }
    for owner in 0..2usize {
        for i in 0..game.results.len() {
            if game.results[i].winner != Some(owner) || game.results[i].destroyed || !game.results[i].poisoned { continue; }
            let entry = match game.openings.get(i) { Some(o) => o.clone(), None => continue };
            let stars_before_poison = stars_now(data, game, i, owner);
            if stars_before_poison <= 1 {
                game.results[i].poisoned = false;
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-end".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), ..Default::default()
                });
                continue;
            }
            let loss = if is_marco(data, &entry) { 0 } else { 1 };
            if loss != 0 {
                let mut r = game.results[i].clone();
                add_card_stars(data, game, &entry, owner, &mut r, -1);
                game.results[i] = r;
            }
            let stars_after = stars_now(data, game, i, owner);
            log_hist2(state, game, HistoryEntry {
                typ: "poison-tick".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), amount: Some(loss), ..Default::default()
            });
            if stars_after <= 1 {
                game.results[i].poisoned = false;
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-end".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), ..Default::default()
                });
            }
        }
        for idx in 0..game.invoked[owner].len() {
            if game.invoked[owner][idx].destroyed || !game.invoked[owner][idx].poisoned { continue; }
            let inv = game.invoked[owner][idx].clone();
            let stars_now_inv = invoked_stars_now(data, game, &inv, owner);
            if stars_now_inv <= 1 {
                game.invoked[owner][idx].poisoned = false;
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-end".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), ..Default::default()
                });
                continue;
            }
            let loss = if is_marco(data, &inv.card) { 0 } else { 1 };
            if loss != 0 { decrement_invoked_stars(data, game, owner, idx, 1); }
            let after_inv = game.invoked[owner][idx].clone();
            let stars_after = invoked_stars_now(data, game, &after_inv, owner);
            log_hist2(state, game, HistoryEntry {
                typ: "poison-tick".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), amount: Some(loss), ..Default::default()
            });
            if stars_after <= 1 {
                game.invoked[owner][idx].poisoned = false;
                log_hist2(state, game, HistoryEntry {
                    typ: "poison-end".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                    name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), ..Default::default()
                });
            }
        }
    }
    for owner in 0..2usize {
        for i in 0..game.results.len() {
            if game.results[i].winner != Some(owner) || game.results[i].destroyed { continue; }
            let turns = game.results[i].burn_turns;
            if turns == 0 { continue; }
            game.results[i].burn_turns = turns - 1;
            let entry = match game.openings.get(i) { Some(o) => o.clone(), None => continue };
            let stars_now_v = stars_now(data, game, i, owner);
            let mut destroyed = false;
            let mut loss = 0i64;
            if !is_marco(data, &entry) {
                if stars_now_v <= 1 {
                    destroyed = clear_won_result(data, game, i, rng);
                    if destroyed { game.results[i].slot_freed = true; }
                } else {
                    let mut r = game.results[i].clone();
                    add_card_stars(data, game, &entry, owner, &mut r, -1);
                    game.results[i] = r;
                    loss = 1;
                }
            }
            let remaining = game.results[i].burn_turns;
            log_hist2(state, game, HistoryEntry {
                typ: "burn-tick".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
                amount: Some(loss), count: Some(remaining as i64), destroyed, ..Default::default()
            });
        }
        for idx in 0..game.invoked[owner].len() {
            if game.invoked[owner][idx].destroyed { continue; }
            let turns = game.invoked[owner][idx].burn_turns;
            if turns == 0 { continue; }
            game.invoked[owner][idx].burn_turns = turns - 1;
            let inv = game.invoked[owner][idx].clone();
            let stars_now_inv = invoked_stars_now(data, game, &inv, owner);
            let mut destroyed = false;
            let mut loss = 0i64;
            if !is_marco(data, &inv.card) {
                if stars_now_inv <= 1 {
                    destroyed = destroy_invoked(data, game, owner, idx, Some(stars_now_inv), rng);
                } else {
                    decrement_invoked_stars(data, game, owner, idx, 1);
                    loss = 1;
                }
            }
            let remaining = game.invoked[owner].get(idx).map(|x| x.burn_turns).unwrap_or(0);
            log_hist2(state, game, HistoryEntry {
                typ: "burn-tick".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()),
                amount: Some(loss), count: Some(remaining as i64), destroyed, ..Default::default()
            });
        }
    }
    if game.planet_destroyed {
        let candidates: Vec<usize> = (0..2usize).filter(|&p| crate::state::max_items_for(game, p) > 0).collect();
        if !candidates.is_empty() {
            let pick = candidates[((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1)];
            game.slot_loss[pick] += 1;
            log_hist2(state, game, HistoryEntry {
                typ: "planet-slot".to_string(), pid: Some(pick), target_pid: Some(pick), round,
                amount: Some(1), ..Default::default()
            });
        }
    }
}

// Compatibilidad con llamadas antiguas de 3 argumentos (tests externos):
// usa un RNG determinista neutro; el cliente y las partidas usan la versión con RNG.
pub fn end_of_round(data: &GameData, game: &mut Game, state: &mut AbilityState) {
    let mut rng = || 0.5f64;
    end_of_round_with_rng(data, game, state, &mut rng);
}

pub fn end_of_round_with_rng(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
    // Income por puja de cada holder vivo (o copia pasiva de Kakashi).
    for pid in 0..2 {
        let income_indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "income-per-round-end") || r.copied_passive.as_deref() == Some("income-per-round-end")).unwrap_or(false)
        }).map(|(i, _)| i).collect();
        for idx in income_indices {
            let entry = game.openings[idx].clone();
            let copied_only = game.results[idx].copied_passive.as_deref() == Some("income-per-round-end") && !has_effect(data, &entry, "income-per-round-end");
            let euros = if copied_only {
                game.results[idx].copied_params.as_ref().and_then(|p| p.get("euros").copied()).unwrap_or(1)
            } else {
                param_for_entry(data, &entry, "euros").unwrap_or(1)
            };
            game.money_bonus[pid] += euros;
            log_hist(state, HistoryEntry { typ: "income-end".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: ability_for(data, &entry, None).and_then(|a| a.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("income-per-round-end".to_string()), amount: Some(euros), ..Default::default() });
        }
    }
    // Rent: roba el alquiler del saldo del rival.
    for pid in 0..2 {
        let rent_indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "rent-per-round") || r.copied_passive.as_deref() == Some("rent-per-round")).unwrap_or(false)
        }).map(|(i, _)| i).collect();
        for idx in rent_indices {
            let entry = game.openings[idx].clone();
            let copied_only = game.results[idx].copied_passive.as_deref() == Some("rent-per-round") && !has_effect(data, &entry, "rent-per-round");
            let amount = if copied_only {
                game.results[idx].copied_params.as_ref().and_then(|p| p.get("amount").copied()).unwrap_or(1)
            } else {
                param_for_entry(data, &entry, "amount").unwrap_or(1)
            };
            let rival_saldo = crate::state::saldo_before(game, 1 - pid, game.results.len()).max(0);
            let stolen = amount.min(rival_saldo);
            if stolen > 0 {
                game.money_bonus[pid] += stolen;
                game.money_bonus[1 - pid] -= stolen;
                log_hist(state, HistoryEntry { typ: "rent-steal".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: ability_for(data, &entry, None).and_then(|a| a.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("rent-per-round".to_string()), amount: Some(stolen), ..Default::default() });
            }
        }
    }
    // Jinwoo: +1 punto por ronda y escudo al llegar a 5★ (una vez).
    for pid in 0..2 {
        let jinwoo_idx = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "point-per-round-end") || r.copied_passive.as_deref() == Some("point-per-round-end")).unwrap_or(false)
        }).map(|(i, _)| i);
        if let Some(idx) = jinwoo_idx {
            let entry = game.openings[idx].clone();
            let pts = ability_for(data, &entry, None)
                .and_then(|ab| param_of(data, &ab, "points"))
                .or_else(|| game.results[idx].copied_params.as_ref().and_then(|p| p.get("points").copied()))
                .unwrap_or(1);
            let mut r = game.results[idx].clone();
            add_card_stars(data, game, &entry, pid, &mut r, pts);
            game.results[idx] = r;
            log_hist(state, HistoryEntry { typ: "jinwoo-point".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: ability_for(data, &entry, None).and_then(|a| a.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("point-per-round-end".to_string()), amount: Some(pts), ..Default::default() });
            if game.results[idx].flags.get("shieldEver").copied() != Some(1) {
                let entry2 = game.openings[idx].clone();
                let mut rc = game.results[idx].clone();
                if card_stars(data, game, &entry2, pid, &mut rc) >= 5 {
                    game.results[idx].shield = true;
                    game.results[idx].flags.insert("shieldEver".to_string(), 1);
                    log_hist(state, HistoryEntry { typ: "jinwoo-shield".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: ability_for(data, &entry, None).and_then(|a| a.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("point-per-round-end".to_string()), ..Default::default() });
                }
            }
        }
    }
    for pid in 0..2 {
        // Regen Puck/Miko al terminar la puja (guarda anti-doble por turno en ganadas).
        let holder_won = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "mana-regen-turn")).unwrap_or(false)
        }).map(|(i, _)| i);
        let holder_invoked = game.invoked[pid].iter().find(|inv| !inv.destroyed && has_effect(data, &inv.card, "mana-regen-turn")).map(|inv| inv.card.clone());
        let holder_entry = match (&holder_won, &holder_invoked) {
            (Some(i), _) => Some(game.openings[*i].clone()),
            (None, Some(card)) => Some(card.clone()),
            _ => None,
        };
        if let Some(entry) = holder_entry {
            let token = game.index as i64 * 2 + pid as i64;
            let already = holder_won.map(|i| game.results[i].flags.get("puckRegenTurn").copied() == Some(token)).unwrap_or(false);
            if !already {
                if let Some(i) = holder_won {
                    game.results[i].flags.insert("puckRegenTurn".to_string(), token);
                }
                let cap = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid].max(1) };
                let before = game.mana[pid];
                // Recarga siempre al máximo (no solo +1): Miko/Puck llenan el maná entero.
                game.mana[pid] = cap;
                if game.mana[pid] > before {
                    log_hist(state, HistoryEntry { typ: "puck-regen".to_string(), pid: Some(pid), round: game.index as i64 + 1, name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("mana-regen-turn".to_string()), amount: Some(game.mana[pid] - before), ..Default::default() });
                }
            }
        }
        // Senku: +maná actual y máximo pagando euros.
        let senku_indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| has_effect(data, o, "senku-mana-round") || r.copied_passive.as_deref() == Some("senku-mana-round")).unwrap_or(false)
        }).map(|(i, _)| i).collect();
        for idx in senku_indices {
            let entry = game.openings[idx].clone();
            let copied = !has_effect(data, &entry, "senku-mana-round") && game.results[idx].copied_passive.as_deref() == Some("senku-mana-round");
            let amount = if copied {
                game.results[idx].copied_params.as_ref().and_then(|p| p.get("amount")).copied().unwrap_or(1)
            } else {
                param_for_entry(data, &entry, "amount").unwrap_or_else(|| param_default(data, "senku-mana-round", "amount", 1))
            };
            let cost = if copied {
                game.results[idx].copied_params.as_ref().and_then(|p| p.get("cost")).copied().unwrap_or(1)
            } else {
                param_for_entry(data, &entry, "cost").unwrap_or_else(|| param_default(data, "senku-mana-round", "cost", 1))
            };
            if crate::state::saldo_before(game, pid, game.results.len()) >= cost {
                game.max_mana[pid] += amount;
                game.mana[pid] = (game.mana[pid] + amount).min(game.max_mana[pid]);
                game.money_bonus[pid] -= cost;
                log_hist(state, HistoryEntry { typ: "senku-mana".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: ability_for(data, &entry, None).and_then(|a| a.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()), effect: Some("senku-mana-round".to_string()), amount: Some(amount), cost: Some(cost), ..Default::default() });
            }
        }
    }
    // Exodia: con una pareja del mismo anime en tu equipo, Yami gana estrellas (una vez).
    for pid in 0..2 {
        let yami_idx = game.results.iter().enumerate().find(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && r.flags.get("exodiaDone").copied() != Some(1)
                && game.openings.get(*i).map(|o| has_effect(data, o, "exodia-pair") || r.copied_passive.as_deref() == Some("exodia-pair")).unwrap_or(false)
        }).map(|(i, _)| i);
        if let Some(idx) = yami_idx {
            let yami_entry = game.openings[idx].clone();
            let yami_id = yami_entry.id_string();
            let mut counts: Vec<(String, i64)> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(pid) || r.destroyed { continue; }
                if let Some(o) = game.openings.get(i) {
                    if o.id_string() == yami_id || o.anime.is_empty() { continue; }
                    match counts.iter_mut().find(|(a, _)| *a == o.anime) {
                        Some((_, c)) => *c += 1,
                        None => counts.push((o.anime.clone(), 1)),
                    }
                }
            }
            if let Some((pair_anime, _)) = counts.iter().find(|(_, c)| *c >= 2).cloned() {
                let copied_only = game.results[idx].copied_passive.as_deref() == Some("exodia-pair") && !has_effect(data, &yami_entry, "exodia-pair");
                let exodia_stars = if copied_only {
                    game.results[idx].copied_params.as_ref().and_then(|p| p.get("stars").copied()).unwrap_or(10)
                } else {
                    param_for_entry(data, &yami_entry, "stars").unwrap_or(10)
                };
                game.results[idx].flags.insert("exodiaDone".to_string(), 1);
                let mut r = game.results[idx].clone();
                add_card_stars(data, game, &yami_entry, pid, &mut r, exodia_stars);
                game.results[idx] = r;
                log_hist(state, HistoryEntry { typ: "exodia-pair".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: ability_for(data, &yami_entry, None).and_then(|a| a.label.clone()), name: Some(yami_entry.name.clone()), anime: Some(pair_anime), effect: Some("exodia-pair".to_string()), amount: Some(exodia_stars), ..Default::default() });
            }
        }
    }
    end_of_round_states(data, game, state, rng);
}

pub fn grant_ai_on_join(data: &GameData, game: &mut Game, pid: usize, joined: &CardData) {
    if joined.id_string() == "172759" {
        return;
    }
    let gain = param_for_id(data, "172759", "ai-per-incorporation", "perCard").unwrap_or(1);
    let indices: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(*i).map(|o| o.id_string() == "172759").unwrap_or(false)).map(|(i, _)| i).collect();
    for idx in indices {
        let entry = game.openings[idx].clone();
        let mut r = game.results[idx].clone();
        add_card_stars(data, game, &entry, pid, &mut r, gain);
        game.results[idx] = r;
    }
}

pub fn sukuna_purge_others(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> i64 {
    if no_death_aura_active(data, game) {
        return 0; // Anya: nadie muere, las invocaciones se quedan
    }
    let rival = if pid == 1 { 0 } else { 1 };
    let mut count = game.invoked[rival].len() as i64;
    game.invoked[rival].clear();
    // Tarjetas propias del rival movidas a su franja de invocaciones (quint,
    // panda, enter-as-invoked, chopper): winner=rival y movedFrom=rival.
    let len = game.results.len();
    for i in 0..len {
        let is_self_invoked = {
            let r = &game.results[i];
            !r.destroyed && r.winner == Some(rival) && r.moved_from == Some(rival)
        };
        if is_self_invoked && clear_won_result(data, game, i, rng) {
            count += 1;
        }
    }
    if count > 0 {
        log_hist2(state, game, HistoryEntry {
            typ: "sukuna-purge".to_string(), pid: Some(pid), round: game.index as i64 + 1,
            count: Some(count), ..Default::default()
        });
    }
    refresh_quint_win(game, state);
    count
}

fn zerotwo_pool_pick(data: &GameData, game: &Game, state: &AbilityState, rng: &mut dyn FnMut() -> f64) -> Option<usize> {
    // Orden del JS: itemsFor(owner) por jugador (0 y luego 1), cada uno en orden de ronda.
    let mut pool: Vec<usize> = Vec::new();
    for owner in [0usize, 1] {
        pool.extend(
            game.results
                .iter()
                .enumerate()
                .filter(|(i, r)| {
                    r.winner == Some(owner)
                        && !r.destroyed
                        && game.openings.get(*i).map(|o| o.id_string() != "124381" && !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                })
                .map(|(i, _)| i),
        );
    }
    if pool.is_empty() {
        return None;
    }
    Some(pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)])
}

fn zerotwo_resolve_pick(data: &GameData, game: &mut Game, state: &AbilityState, pick: usize, rng: &mut dyn FnMut() -> f64) -> Option<(usize, String, String)> {
    let owner = game.results[pick].winner.unwrap_or(0);
    let target_id = game.openings[pick].id_string();
    let target_name = game.openings[pick].name.clone();
    let target_anime = game.openings[pick].anime.clone();
    let is_protected = state.protected_ids[owner].contains(&target_id) || game.results[pick].protected;
    if is_protected {
        None
    } else if game.results[pick].shield {
        game.results[pick].shield = false;
        if let Some(pick_entry) = game.openings.get(pick).cloned() {
            trigger_shield_burst(data, game, &state.protected_ids, owner, &pick_entry, Some(pick), rng);
        }
        None
    } else {
        clear_won_result(data, game, pick, rng);
        Some((owner, target_name, target_anime))
    }
}

fn hiro_alive(game: &Game, pid: usize) -> bool {
    game.results.iter().enumerate().any(|(i, r)| r.winner == Some(pid) && !r.destroyed && game.openings.get(i).map(|o| o.id_string() == "mal-155678").unwrap_or(false))
        || game.invoked[pid].iter().any(|inv| !inv.destroyed && inv.card.id_string() == "mal-155678")
}

pub fn zerotwo_join_won(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, index: usize, rng: &mut dyn FnMut() -> f64) {
    if zerotwo_kill_used(game) {
        return;
    }
    game.results[index].flags.insert("ztRolled".to_string(), 1);
    let entry = game.openings[index].clone();
    let stars_bonus = param_for_entry(data, &entry, "stars").unwrap_or(1).max(0);
    let mut killed: Option<(usize, String, String)> = None;
    let mut bonus_applied = 0i64;
    if let Some(pick) = zerotwo_pool_pick(data, game, state, rng) {
        killed = zerotwo_resolve_pick(data, game, state, pick, rng);
    }
    if stars_bonus > 0 && hiro_alive(game, pid) {
        bonus_applied = stars_bonus;
        let mut r = game.results[index].clone();
        add_card_stars(data, game, &entry, pid, &mut r, stars_bonus);
        game.results[index] = r;
    }
    let (target_pid, killed_name, killed_anime) = match &killed {
        Some((o, n, a)) => (*o, Some(n.clone()), Some(a.clone())),
        None => (pid, Some(String::new()), Some(String::new())),
    };
    let round = if game.results.is_empty() { 1 } else { game.results.len() as i64 };
    log_hist2(state, game, HistoryEntry {
        typ: "zerotwo-coin".to_string(), pid: Some(pid), target_pid: Some(target_pid), round,
        label: ability_for(data, &entry, None).and_then(|a| a.label.clone()),
        name: killed_name, anime: killed_anime, bonus: Some(bonus_applied),
        ..Default::default()
    });
}

// Zero Two: 1 vez por partida, sin dado. El flag vive en la entrada ganada o en
// la invocada; se consultan ambas para no repetir la eliminación.
fn zerotwo_kill_used(game: &Game) -> bool {
    game.results.iter().any(|r| r.flags.get("ztRolled").copied() == Some(1))
        || game.invoked.iter().any(|list| list.iter().any(|c| c.zt_rolled))
}

pub fn zerotwo_join_invoked(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, inv_idx: usize, rng: &mut dyn FnMut() -> f64) {
    if zerotwo_kill_used(game) {
        return;
    }
    game.invoked[pid][inv_idx].zt_rolled = true;
    let entry = game.invoked[pid][inv_idx].card.clone();
    let stars_bonus = param_for_entry(data, &entry, "stars").unwrap_or(1).max(0);
    let mut killed: Option<(usize, String, String)> = None;
    let mut bonus_applied = 0i64;
    if let Some(pick) = zerotwo_pool_pick(data, game, state, rng) {
        killed = zerotwo_resolve_pick(data, game, state, pick, rng);
    }
    if stars_bonus > 0 && hiro_alive(game, pid) {
        bonus_applied = stars_bonus;
        game.invoked[pid][inv_idx].star_delta += stars_bonus;
    }
    let (target_pid, killed_name, killed_anime) = match &killed {
        Some((o, n, a)) => (*o, Some(n.clone()), Some(a.clone())),
        None => (pid, Some(String::new()), Some(String::new())),
    };
    let round = if game.results.is_empty() { 1 } else { game.results.len() as i64 };
    log_hist2(state, game, HistoryEntry {
        typ: "zerotwo-coin".to_string(), pid: Some(pid), target_pid: Some(target_pid), round,
        label: ability_for(data, &entry, None).and_then(|a| a.label.clone()),
        name: killed_name, anime: killed_anime, bonus: Some(bonus_applied),
        ..Default::default()
    });
}

pub fn fire_join_effects(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, entry: &CardData, rng: &mut dyn FnMut() -> f64) {
    fire_join_effects_at_depth(data, game, state, pid, entry, 1, rng);
}

fn fire_join_effects_at_depth(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    entry: &CardData,
    depth: u8,
    rng: &mut dyn FnMut() -> f64,
) {
    if depth > MAX_JOIN_DEPTH {
        return;
    }
    let joined_idx = game.invoked[pid].iter().rposition(|inv| !inv.destroyed && inv.card.id_string() == entry.id_string());
    let Some(joined_idx) = joined_idx else { return; };
    let joined_card = game.invoked[pid][joined_idx].card.clone();
    let Some(ability) = ability_for(data, &joined_card, None) else { return; };
    let round = if game.results.is_empty() { 1 } else { game.results.len() as i64 };
    let receiver = AutoReceiver::Invoked(pid, joined_idx);
    apply_on_buy_instant(data, game, state, pid, &joined_card, &ability, receiver, None, round, rng);
    if !MANUAL_EFFECTS.contains(&ability.effect.as_str()) {
        apply_auto_ability_receiver(data, game, state, pid, None, receiver, depth, rng);
    }
}

fn resolve_invoked_target_inner(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    targeting: &Targeting,
    invoked_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ResolveOutcome, String> {
    let pid = targeting.pid;
    let effect = targeting.effect.as_str();
    if !effect_targets_invoked(effect) {
        return Err("Esta habilidad no se lanza sobre invocadas.".to_string());
    }
    let is_revive = matches!(effect, "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed");
    let owner = if is_revive { pid } else { 1 - pid };
    let Some(entry) = game.invoked.get(owner).and_then(|list| list.get(invoked_index)).cloned() else {
        return Err("Esa invocación ya no está.".to_string());
    };
    if effect == "clean-one-destroyed" {
        if !entry.destroyed {
            return Err("Esa invocación no está eliminada.".to_string());
        }
        game.invoked[owner].remove(invoked_index);
        log_hist2(state, game, HistoryEntry {
            typ: "clean-one-destroyed".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
            label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
        });
        return Ok(ResolveOutcome::Done);
    }
    if entry.destroyed && !is_revive {
        return Err("Esa invocación ya está eliminada.".to_string());
    }
    if is_untargetable(data, &entry.card, &RoundResult::default()) {
        return Err(format!("«{}» no puede ser objetivo de habilidades.", entry.card.name));
    }
    if owner == 1 - pid && taunt_restriction_active(game, pid, effect) {
        let legal = taunt_legal_targets(data, game, state, pid, effect, Some(&targeting.params), targeting.source_id.as_deref());
        let is_legal = entry.taunt && legal.contains(&TauntTarget::Invoked(invoked_index));
        if !is_legal {
            return Err("😡 Esa invocación no es la provocadora: debes elegir a una carta que provoque.".to_string());
        }
    }
    let tp = |key: &str, def: i64| targeting.params.get(key).copied().unwrap_or(def);
    let mut pseudo = RoundResult {
        invoked: true,
        stars: entry.stars,
        star_delta: entry.star_delta,
        bonus_points: entry.bonus_points,
        shield: entry.shield,
        destroyed: entry.destroyed,
        destroyed_owner: if entry.destroyed { Some(owner) } else { None },
        ..Default::default()
    };
    let stars_now = card_stars(data, game, &entry.card, owner, &mut pseudo);
    match effect {
        "revive-own-destroyed" | "alluka-trade-revive" => {
            if !entry.destroyed {
                return Err("Esa invocación no está eliminada.".to_string());
            }
            if effect == "alluka-trade-revive" {
                let mut cands: Vec<usize> = Vec::new();
                for o_pid in 0..2usize {
                    for (i, r) in game.results.iter().enumerate() {
                        if r.winner != Some(o_pid) || r.destroyed { continue; }
                        if let Some(o) = game.openings.get(i) {
                            if o.id_string() != "mal-52425"
                                && !is_protected(state, o_pid, o, r)
                                && !is_immortal(data, o, r)
                            {
                                cands.push(i);
                            }
                        }
                    }
                }
                if cands.is_empty() {
                    return Err("Alluka: no hay carta viva para sacrificar.".to_string());
                }
                let pick = cands[((rng() * cands.len() as f64).floor() as usize).min(cands.len() - 1)];
                game.invoked[owner][invoked_index].destroyed = false;
                clear_won_result(data, game, pick, rng);
            } else {
                game.invoked[owner][invoked_index].destroyed = false;
            }
            let revived_card = game.invoked[owner][invoked_index].card.clone();
            grant_ai_on_join(data, game, pid, &revived_card);
            Ok(ResolveOutcome::Done)
        }
        "nobara-sting" => {
            if state.protected_ids[owner].contains(&entry.card.id_string()) || pseudo.protected || is_marco(data, &entry.card) {
                return Err(format!("«{}» está protegida y no se puede dañar.", entry.card.name));
            }
            let src_key = targeting.source_id.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "133700".to_string());
            let Some(si) = find_source_item(game, pid, &src_key, false) else {
                return Err("Nobara ya no está en tu equipo.".to_string());
            };
            if game.results[si].destroyed {
                return Err("Nobara ya no está en tu equipo.".to_string());
            }
            mark_used_once(&mut game.results[si], "nobara-sting");
            let dmg = tp("damage", 2).max(0);
            if entry.shield {
                game.invoked[owner][invoked_index].shield = false;
                trigger_shield_burst(data, game, &state.protected_ids, owner, &entry.card, None, rng);
            } else if stars_now - dmg <= 0 {
                destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            } else if is_sanji_card(data, &entry.card, &pseudo) {
                game.invoked[owner][invoked_index].star_delta -= dmg;
            } else {
                let base = entry.stars.unwrap_or(stars_now);
                game.invoked[owner][invoked_index].stars = Some(base - dmg);
            }
            Ok(ResolveOutcome::Done)
        }
        "bakugou-dice" => {
            if entry.shield || state.protected_ids[owner].contains(&entry.card.id_string()) || pseudo.protected || is_marco(data, &entry.card) {
                return Err(format!("«{}» no puede ser objetivo de esa habilidad.", entry.card.name));
            }
            let sides = tp("sides", 2).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            if stars_now - roll <= 0 {
                destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            } else if is_sanji_card(data, &entry.card, &pseudo) {
                game.invoked[owner][invoked_index].star_delta -= roll;
            } else {
                let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &entry.card, owner, Some(&pseudo)));
                game.invoked[owner][invoked_index].stars = Some(base - roll);
            }
            Ok(ResolveOutcome::Done)
        }
        "burn-one" | "poison-one" | "poison-strike" | "fire-strike" => {
            if state.protected_ids.get(owner).map(|v| v.contains(&entry.card.id_string())).unwrap_or(false) || entry.shield {
                absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng);
                return Ok(ResolveOutcome::Done);
            }
            if effect == "burn-one" {
                game.invoked[owner][invoked_index].burn_turns = 3;
                log_hist2(state, game, HistoryEntry {
                    typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
                });
            } else if effect == "poison-one" {
                game.invoked[owner][invoked_index].poisoned = true;
                log_hist2(state, game, HistoryEntry {
                    typ: "poisoned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
                });
            } else {
                let died = stars_now - 1 <= 0;
                if died {
                    destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
                } else {
                    decrement_invoked_stars(data, game, owner, invoked_index, 1);
                    if effect == "poison-strike" { game.invoked[owner][invoked_index].poisoned = true; }
                    else { game.invoked[owner][invoked_index].burn_turns = 3; }
                }
                log_hist2(state, game, HistoryEntry {
                    typ: if effect == "poison-strike" { "poison-strike" } else { "fire-strike" }.to_string(),
                    pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                    amount: Some(1), destroyed: died, ..Default::default()
                });
                if !died {
                    log_hist2(state, game, HistoryEntry {
                        typ: if effect == "poison-strike" { "poisoned" } else { "burned" }.to_string(),
                        pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                        label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
                    });
                }
            }
            Ok(ResolveOutcome::Done)
        }
        "psychic-destroy-weaker" => {
            if state.protected_ids[owner].contains(&entry.card.id_string()) || pseudo.protected {
                return Err(format!("«{}» está protegida y no se puede destruir.", entry.card.name));
            }
            if is_marco(data, &entry.card) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            if entry.shield {
                return Err("Tiene escudo.".to_string());
            }
            let src_key = targeting.source_id.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "90107".to_string());
            let si = find_source_item(game, pid, &src_key, false)
                .or_else(|| find_source_item(game, pid, "90107", false))
                .ok_or_else(|| "Kusuo ya no está en tu equipo.".to_string())?;
            let holder_stars = {
                let holder_entry = game.openings[si].clone();
                let mut holder_r = game.results[si].clone();
                card_stars(data, game, &holder_entry, pid, &mut holder_r)
            };
            if stars_now >= holder_stars {
                return Err("Kusuo solo destruye a quien tenga menos estrellas que él.".to_string());
            }
            destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            Ok(ResolveOutcome::Done)
        }
        "demon-hunt" | "flame-alchemy" => {
            if state.protected_ids[owner].contains(&entry.card.id_string()) || pseudo.protected {
                return Err(format!("«{}» está protegida y no se puede dañar.", entry.card.name));
            }
            if is_marco(data, &entry.card) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            if entry.shield {
                return Err("Tiene escudo.".to_string());
            }
            let default_id = if effect == "demon-hunt" { "137081" } else { "68" };
            let src_key = targeting.source_id.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| default_id.to_string());
            let si = find_source_item(game, pid, &src_key, false)
                .or_else(|| find_source_item(game, pid, default_id, false))
                .ok_or_else(|| "La carta que usa la habilidad ya no está en tu equipo.".to_string())?;
            if effect == "demon-hunt" {
                damage_card_stars(data, game, &state.protected_ids, si, 1, false, None, rng);
            }
            let dmg = if effect == "demon-hunt" { 2 } else { 2 };
            let died = stars_now - dmg <= 0;
            if died {
                destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            } else {
                decrement_invoked_stars(data, game, owner, invoked_index, dmg);
                if effect == "flame-alchemy" {
                    game.invoked[owner][invoked_index].burn_turns = 3;
                }
            }
            if effect == "flame-alchemy" {
                log_hist2(state, game, HistoryEntry {
                    typ: "flame-alchemy".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                    amount: Some(2), destroyed: died, ..Default::default()
                });
                if !died {
                    log_hist2(state, game, HistoryEntry {
                        typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                        label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
                    });
                }
            }
            Ok(ResolveOutcome::Done)
        }
        "rival-damage" => {
            let src_key = targeting.source_id.clone().unwrap_or_else(|| "mal-4318".to_string());
            let si = find_source_item(game, pid, &src_key, false).or_else(|| find_source_item(game, pid, "mal-4318", false));
            let dmg = tp("damage", 2).max(0);
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            if let Some(s) = si {
                mark_used_once(&mut game.results[s], "rival-damage");
            }
            Ok(ResolveOutcome::Done)
        }
        "switch-team-enemy" => {
            let max_stars = tp("maxStars", 2);
            if stars_now > max_stars {
                return Err(format!("«{}» tiene {}★: solo puedes cambiar cartas de {}★ o menos.", entry.card.name, stars_now, max_stars));
            }
            let protected = state.protected_ids.get(owner).map(|v| v.contains(&entry.card.id_string())).unwrap_or(false) || pseudo.protected;
            if protected || entry.shield {
                absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng);
                return Ok(ResolveOutcome::Done);
            }
            let moved = game.invoked[owner].remove(invoked_index);
            game.invoked[pid].push(moved);
            Ok(ResolveOutcome::Done)
        }
        _ => {
            // poison-rival-card (veneno de Akame)
            let dmg = tp("damage", 1);
            let kill_at = tp("killAt", 1);
            if stars_now <= kill_at || stars_now - dmg <= 0 {
                destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            } else if is_sanji_card(data, &entry.card, &pseudo) {
                game.invoked[owner][invoked_index].star_delta -= dmg;
            } else {
                let base = pseudo.stars.unwrap_or_else(|| win_stars_value(data, Some(game), &entry.card, owner, Some(&pseudo)));
                game.invoked[owner][invoked_index].stars = Some(base - dmg);
            }
            Ok(ResolveOutcome::Done)
        }
    }
}

pub fn resolve_target(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &mut Targeting, index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    let label = targeting.label.clone();
    let owner_pid = targeting.pid;
    let effect = targeting.effect.clone();
    let entry_before = game.openings.get(index).cloned();
    let result_before = game.results.get(index).cloned();
    let destroyed_before: Vec<bool> = game.results.iter().map(|r| r.destroyed).collect();
    let stars_before_all: Vec<Option<i64>> = game.results.iter().enumerate().map(|(i, r)| {
        game.openings.get(i).map(|e| { let p = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid); let mut rc = r.clone(); card_stars(data, game, e, p, &mut rc) })
    }).collect();
    let stars_before = match (&entry_before, &result_before) {
        (Some(e), Some(r)) => {
            let pid_b = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid);
            let mut rc = r.clone();
            Some(card_stars(data, game, e, pid_b, &mut rc))
        }
        _ => None,
    };
    let source_idx_before = targeting.source_id.as_deref().and_then(|sid| find_source_item(game, owner_pid, sid, false));
    let source_stars_before = source_idx_before.and_then(|si| {
        let e = game.openings.get(si)?;
        let mut rc = game.results.get(si)?.clone();
        Some(card_stars(data, game, e, owner_pid, &mut rc))
    });
    let first_idx = targeting.first_index;
    let first_entry_before = first_idx.and_then(|fi| game.openings.get(fi).cloned());
    let first_stars_before = first_idx.and_then(|fi| {
        let e = game.openings.get(fi)?;
        let r = game.results.get(fi)?;
        let pid_b = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid);
        let mut rc = r.clone();
        Some(card_stars(data, game, e, pid_b, &mut rc))
    });
    let out = resolve_target_inner(data, game, state, targeting, index, rng);
    if matches!(out, Ok(ResolveOutcome::Done)) {
        state.events.push(format!("Jugador {} resuelve «{}»", owner_pid + 1, label));
        if let Some(entry_b) = &entry_before {
            let result_after = game.results.get(index).cloned();
            let stars_after = result_after.as_ref().and_then(|r| {
                let pid_a = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid);
                let mut rc = r.clone();
                game.openings.get(index).map(|e| card_stars(data, game, e, pid_a, &mut rc))
            });
            let destroyed_after = result_after.as_ref().map(|r| r.destroyed).unwrap_or(false);
            let winner_before = result_before.as_ref().and_then(|r| r.winner);
            let winner_after = result_after.as_ref().and_then(|r| r.winner);
            let base = |typ: &str| HistoryEntry {
                typ: typ.to_string(),
                pid: Some(owner_pid),
                round: index as i64 + 1,
                label: Some(label.clone()),
                name: Some(entry_b.name.clone()),
                anime: Some(entry_b.anime.clone()),
                effect: Some(effect.clone()),
                ..Default::default()
            };
            let entry_log: Option<HistoryEntry> = match effect.as_str() {
                "law-swap" => {
                    let mut e = base("law-swap");
                    e.name = first_entry_before.as_ref().map(|f| f.name.clone());
                    e.second_name = Some(entry_b.name.clone());
                    e.target_pid = winner_after;
                    Some(e)
                }
                "shield-ally-choice" => { let mut e = base("shield-ally"); e.target_pid = Some(owner_pid); Some(e) }
                "rival-damage" => { let mut e = base("rival-damage"); e.target_pid = winner_before.or(Some(1 - owner_pid)); e.amount = Some(tparam(data, targeting, "damage", 2)); e.destroyed = destroyed_after; Some(e) }
                "geass-transfer" => {
                    let mut e = base("geass-transfer");
                    e.target_pid = Some(1 - owner_pid);
                    e.ally_name = first_entry_before.as_ref().map(|f| f.name.clone());
                    e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0));
                    e.gain = match (first_idx, first_stars_before) {
                        (Some(fi), Some(fb)) => game.results.get(fi).and_then(|r| {
                            let pid_a = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid);
                            let mut rc = r.clone();
                            game.openings.get(fi).map(|en| Some(card_stars(data, game, en, pid_a, &mut rc) - fb))
                        }).flatten(),
                        _ => None,
                    };
                    Some(e)
                }
                "garou-hunt" => { let mut e = base("garou-hunt"); e.target_pid = winner_before; e.amount = stars_before; e.limit = Some(tparam(data, targeting, "starsLimit", 3)); Some(e) }
                "psychic-destroy-weaker" => { let mut e = base("psychic-destroy"); e.target_pid = winner_before; e.amount = stars_before; e.limit = source_stars_before; Some(e) }
                "demon-hunt" => { let mut e = base("demon-hunt"); e.target_pid = winner_before; e.amount = stars_before; Some(e) }
                "flame-alchemy" => None,
                "kamusari" => { let mut e = base("kamusari"); e.target_pid = winner_before; e.target_amount = stars_after; Some(e) }
                "beerus-hakai" => { let mut e = base("hakai"); e.target_pid = winner_before; e.destroyed = destroyed_after; Some(e) }
                "death-note" => if destroyed_after { let mut e = base("death-note"); e.target_pid = winner_before; Some(e) } else { None }
                "marco-heal" => { let mut e = base("marco-heal"); e.target_pid = winner_before; e.amount = Some(stars_after.unwrap_or(0) - stars_before.unwrap_or(0)); Some(e) }
                "odokawa-discard" => { let mut e = base("odokawa-discard"); e.target_pid = Some(owner_pid); e.amount = Some(tparam(data, targeting, "euros", 10)); Some(e) }
                "poison-rival-card" => {
                    let mut e = if destroyed_after { base("akame-kill") } else { base("poison") };
                    e.target_pid = winner_before;
                    e.amount = if destroyed_after { Some(tparam(data, targeting, "killAt", 1)) } else { Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)) };
                    Some(e)
                }
                "revive-own-destroyed" => Some(base("revive")),
                "alluka-trade-revive" => {
                    let mut e = base("alluka");
                    e.target_pid = None;
                    e.sacrifice_name = game.results.iter().enumerate().find(|(i, r)| r.destroyed && !destroyed_before.get(*i).copied().unwrap_or(false) && Some(*i) != Some(index)).map(|(i, _)| game.openings[i].name.clone());
                    Some(e)
                }
                "steal-up-to-3-stars" => { let mut e = base("hisoka"); e.target_pid = winner_before; Some(e) }
                "equalize-ally-points" => { let mut e = base("equalize"); e.target_pid = None; e.to = stars_before; Some(e) }
                "koro-teach" => {
                    let mut e = base("koro-teach");
                    e.target_pid = Some(owner_pid);
                    e.name = Some(targeting.picks.iter().filter_map(|&pi| game.openings.get(pi).map(|o| o.name.clone())).collect::<Vec<_>>().join(", "));
                    e.mult = Some(tparam(data, targeting, "mult", 2));
                    Some(e)
                }
                "divide-stars" => { let mut e = base("divide"); e.target_pid = winner_before; e.from = stars_before; e.to = stars_after; Some(e) }
                "steal-3-stars" => {
                    let mut e = base("steal-3");
                    e.target_pid = winner_before;
                    e.amount = source_idx_before.and_then(|si| {
                        let en = game.openings.get(si)?;
                        let r = game.results.get(si)?;
                        let mut rc = r.clone();
                        Some(card_stars(data, game, en, owner_pid, &mut rc) - source_stars_before?)
                    });
                    Some(e)
                }
                "karma-sting" => { let mut e = base("karma-sting"); e.target_pid = winner_before; e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)); e.destroyed = destroyed_after; Some(e) }
                "renji-roar" => { let mut e = base("renji-roar"); e.target_pid = winner_before; e.gain = Some(tparam(data, targeting, "gain", 1)); e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)); e.destroyed = destroyed_after; Some(e) }
                "buu-cookie" => { let mut e = base("buu-cookie"); e.target_pid = winner_before; e.target_amount = stars_after; e.amount = source_idx_before.and_then(|si| { let en = game.openings.get(si)?; let r = game.results.get(si)?; let mut rc = r.clone(); Some(source_stars_before? - card_stars(data, game, en, owner_pid, &mut rc)) }); Some(e) }
                "pochita-bite" => { let mut e = base("pochita-bite"); e.target_pid = winner_before; e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)); e.destroyed = destroyed_after; Some(e) }
                "unprotect" => { let mut e = base("unprotect"); e.target_pid = winner_before; Some(e) }
                "askeladd-double" => { let mut e = base("askeladd-double"); e.target_pid = Some(owner_pid); e.amount = stars_before; e.mult = Some(tparam(data, targeting, "mult", 2)); e.euros = Some(tparam(data, targeting, "euros", 5)); Some(e) }
                "hancock-stone" => { let mut e = base("hancock-stone"); e.target_pid = winner_before; e.amount = stars_before; e.to = stars_after; Some(e) }
                "kuroko-discount" => {
                    let mut e = base("kuroko-discount");
                    e.target_pid = Some(owner_pid);
                    let off = tparam(data, targeting, "amount", 1);
                    let from_cost = ability_for(data, entry_b, None).and_then(|a| a.mana).unwrap_or(0);
                    e.amount = Some(off);
                    e.from = Some(from_cost);
                    e.to = Some((from_cost - off).max(1));
                    Some(e)
                }
                "netero-sacrifice" => { let mut e = base("netero-sacrifice"); e.target_pid = winner_before; e.amount = stars_before; e.from = source_stars_before; Some(e) }
                "dazai-sacrifice" => { let mut e = base("dazai-sacrifice"); e.target_pid = winner_before; e.amount = stars_before; Some(e) }
                "rem-silence" => { let mut e = base("rem-silence"); e.target_pid = winner_before; Some(e) }
                "copy-ability" => { let mut e = base("copy-ability"); e.target_pid = winner_before; e.copied_label = ability_for(data, entry_b, None).and_then(|a| a.label); Some(e) }
                "move-up-to-3-stars" => { let mut e = base("move-card"); e.target_pid = winner_before; Some(e) }
                "switch-team-enemy" => { let mut e = base("switch-team-enemy"); e.target_pid = winner_before; Some(e) }
                "protect-choice" => { let mut e = base("protect"); Some(e) }
                "minus-two-enemies" => { let mut e = base("minus-enemy"); e.target_pid = winner_before; e.amount = Some(tparam(data, targeting, "damage", 1)); Some(e) }
                "final-flash" => {
                    let mut e = base("final-flash");
                    e.target_pid = winner_before;
                    e.target_amount = Some(tparam(data, targeting, "targetDamage", 2));
                    e.amount = Some(tparam(data, targeting, "splashDamage", 1));
                    let mut splash_hits: i64 = 0;
                    for (i, r) in game.results.iter().enumerate() {
                        if i == index { continue; }
                        let newly_destroyed = r.destroyed && !destroyed_before.get(i).copied().unwrap_or(false);
                        let decreased = match (stars_before_all.get(i).copied().flatten(), game.openings.get(i)) {
                            (Some(b), Some(en)) => { let p = r.winner.or(r.destroyed_owner).unwrap_or(owner_pid); let mut rc = r.clone(); card_stars(data, game, en, p, &mut rc) < b }
                            _ => false,
                        };
                        if newly_destroyed || decreased { splash_hits += 1; }
                    }
                    e.count = Some(splash_hits);
                    e.destroyed = destroyed_after;
                    Some(e)
                }
                _ => None,
            };
            if let Some(e) = entry_log {
                log_hist2(state, game, e);
            }
        }
    }
    drain_pending_history(state, game);
    if matches!(out, Ok(ResolveOutcome::Done)) {
        try_launch_perfect_copies(data, game, state, rng);
    }
    out
}

pub fn resolve_invoked_target(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &Targeting, invoked_index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    let label = targeting.label.clone();
    let owner_pid = targeting.pid;
    let effect = targeting.effect.clone();
    let owner = if effect == "revive-own-destroyed" || effect == "alluka-trade-revive" { owner_pid } else { 1 - owner_pid };
    let inv_before = game.invoked.get(owner).and_then(|v| v.get(invoked_index)).cloned();
    let destroyed_before: Vec<bool> = game.results.iter().map(|r| r.destroyed).collect();
    let out = resolve_invoked_target_inner(data, game, state, targeting, invoked_index, rng);
    if matches!(out, Ok(ResolveOutcome::Done)) {
        state.events.push(format!("Jugador {} resuelve «{}»", owner_pid + 1, label));
        if let Some(inv_b) = &inv_before {
            let inv_after = game.invoked.get(owner).and_then(|v| v.get(invoked_index)).cloned();
            let base = |typ: &str| HistoryEntry {
                typ: typ.to_string(), pid: Some(owner_pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(label.clone()),
                name: Some(inv_b.card.name.clone()), anime: Some(inv_b.card.anime.clone()), effect: Some(effect.clone()),
                ..Default::default()
            };
            let entry_log: Option<HistoryEntry> = match effect.as_str() {
                "nobara-sting" => {
                    let mut e = base("nobara-sting");
                    e.amount = Some(if inv_b.shield { 0 } else { tparam(data, targeting, "damage", 2) });
                    Some(e)
                }
                "switch-team-enemy" => Some(base("switch-team-enemy")),
                "rival-damage" => {
                    let mut e = base("rival-damage");
                    e.amount = Some(tparam(data, targeting, "damage", 2));
                    e.destroyed = inv_after.as_ref().map(|v| v.destroyed).unwrap_or(false);
                    Some(e)
                }
                "bakugou-dice" => {
                    let mut e = base("bakugou-dice");
                    e.amount = inv_after.as_ref().map(|_| tparam(data, targeting, "damage", 1));
                    Some(e)
                }
                "poison-rival-card" => {
                    let destroyed_after = inv_after.as_ref().map(|v| v.destroyed).unwrap_or(false);
                    if destroyed_after { Some(base("akame-kill")) } else { Some(base("poison")) }
                }
                "revive-own-destroyed" => Some(base("revive")),
                "psychic-destroy-weaker" => Some(base("psychic-destroy")),
                "demon-hunt" => Some(base("demon-hunt")),
                "flame-alchemy" => None,
                "alluka-trade-revive" => {
                    let mut e = base("alluka");
                    e.sacrifice_name = game.results.iter().enumerate()
                        .find(|(i, r)| r.destroyed && !destroyed_before.get(*i).copied().unwrap_or(false))
                        .map(|(i, _)| game.openings[i].name.clone());
                    Some(e)
                }
                _ => None,
            };
            if let Some(e) = entry_log {
                log_hist2(state, game, e);
            }
        }
    }
    drain_pending_history(state, game);
    if matches!(out, Ok(ResolveOutcome::Done)) {
        try_launch_perfect_copies(data, game, state, rng);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{create_game, GameOptions};

    fn card_by_id(data: &GameData, card_id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == card_id).cloned().expect("carta")
    }

    fn small_game(data: &GameData, openings: Vec<CardData>) -> Game {
        let mut rng = || 0.42f64;
        let mut game = create_game(&["A", "B"], 0, &openings, &mut rng, &GameOptions { count: Some(openings.len()), ..Default::default() }).unwrap();
        game.openings = openings;
        game
    }

    #[test]
    fn resolves_stock_ability() {
        let data = GameData::load();
        let saitama = card_by_id(&data, "73935");
        let ability = ability_for(&data, &saitama, None).unwrap();
        assert_eq!(ability.effect, "saitama-punch");
        assert_eq!(ability.mana, Some(3));
        assert_eq!(ability.trigger, "manual");
    }

    #[test]
    fn win_stars_kenpachi_coin() {
        let data = GameData::load();
        let kenpachi = card_by_id(&data, id::KENPACHI);
        let filler = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![kenpachi.clone(), filler]);
        game.results[0].kenpachi_coin_for = Some("909".to_string());
        game.results[0].kenpachi_coin_heads = true;
        assert_eq!(win_stars_value(&data, Some(&game), &kenpachi, 0, None), 5);
        game.results[0].kenpachi_coin_heads = false;
        assert_eq!(win_stars_value(&data, Some(&game), &kenpachi, 0, None), base_stars(&data, &kenpachi));
    }

    #[test]
    fn card_stars_delta_and_destroyed() {
        let data = GameData::load();
        let luffy = card_by_id(&data, "40");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![luffy.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[0].star_delta = 1;
        let mut r0 = game.results[0].clone();
        assert_eq!(card_stars(&data, &game, &luffy, 0, &mut r0), 3);
        r0.destroyed = true;
        assert_eq!(card_stars(&data, &game, &luffy, 0, &mut r0), 2);
    }

    #[test]
    fn damage_shield_gains_and_lethal_occupies() {
        let data = GameData::load();
        let target = card_by_id(&data, "40");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![target.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].price = Some(4);
        game.results[0].stars = Some(3);
        game.results[0].shield = true;
        let no_prot: Vec<Vec<String>> = vec![vec![], vec![]];
        let mut rng = || 0.5;
        let died = damage_card_stars(&data, &mut game, &no_prot, 0, 2, false, None, &mut rng);
        assert!(!died);
        assert!(!game.results[0].shield);
        assert_eq!(game.results[0].stars, Some(5));
        let died = damage_card_stars(&data, &mut game, &no_prot, 0, 99, false, None, &mut rng);
        assert!(died);
        assert!(game.results[0].destroyed);
        assert_eq!(game.results[0].winner, None);
        assert_eq!(crate::state::slot_items_before(&game, 0, 2), 1);
        assert_eq!(game.money_bonus[0], -4);
    }

    #[test]
    fn damage_marco_without_force() {
        let data = GameData::load();
        let marco = data
            .characters
            .iter()
            .find(|c| has_effect(&data, c, "marco-heal"))
            .cloned()
            .expect("marco en datos");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![marco.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(3);
        let no_prot: Vec<Vec<String>> = vec![vec![], vec![]];
        let mut rng = || 0.5;
        let died = damage_card_stars(&data, &mut game, &no_prot, 0, 1, false, None, &mut rng);
        assert!(!died);
        assert_eq!(game.results[0].stars, Some(3));
        let died = damage_card_stars(&data, &mut game, &no_prot, 0, 99, true, None, &mut rng);
        assert!(died);
    }

    #[test]
    fn inuyasha_reflects_double() {
        let data = GameData::load();
        let inuyasha = card_by_id(&data, id::INUYASHA);
        let attacker = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![inuyasha.clone(), attacker.clone()]);
        game.results[0].winner = Some(1);
        game.results[0].price = Some(1);
        game.results[0].stars = Some(4);
        game.results[1].winner = Some(0);
        game.results[1].price = Some(1);
        game.results[1].stars = Some(3);
        let no_prot: Vec<Vec<String>> = vec![vec![], vec![]];
        let mut rng = || 0.5;
        let died = damage_card_stars(&data, &mut game, &no_prot, 0, 1, false, Some(ReflectSource { index: 1, reflecting: false }), &mut rng);
        assert!(!died);
        assert_eq!(game.results[0].stars, Some(3));
        assert_eq!(game.results[1].stars, Some(1));
        // Fuente protegida: no recibe el reflejo.
        let prot: Vec<Vec<String>> = vec![vec![attacker.id_string()], vec![]];
        game.results[0].stars = Some(4);
        game.results[1].stars = Some(3);
        let _ = damage_card_stars(&data, &mut game, &prot, 0, 1, false, Some(ReflectSource { index: 1, reflecting: false }), &mut rng);
        assert_eq!(game.results[1].stars, Some(3));
    }

    #[test]
    fn bankai_cost_grows_unless_extra_mana_zero() {
        let data = GameData::load();
        let ichigo = card_by_id(&data, "5");
        let mut result = RoundResult::default();
        assert_eq!(ability_mana_cost(&data, &ichigo, Some(&result)), 1);
        result.bankai_uses = 2;
        // extraMana por defecto 1 salvo que la entrada lo fije a 0 (Ichigo kuroko fijo).
        let cost = ability_mana_cost(&data, &ichigo, Some(&result));
        assert!(cost >= 1);
    }

    #[test]
    fn template_segments() {
        let mut params = HashMap::new();
        params.insert("euros".to_string(), 0);
        params.insert("starsLimit".to_string(), 3);
        let out = render_desc_template("A<euros> y {euros} €</euros> B<starsLimit> de {starsLimit} estrellas</starsLimit><starsLimit=0> menos</starsLimit=0>.", &params);
        assert_eq!(out, "A B de 3 estrellas.");
        params.insert("starsLimit".to_string(), 0);
        let out = render_desc_template("A<starsLimit> de {starsLimit}</starsLimit><starsLimit=0> menos</starsLimit=0>", &params);
        assert_eq!(out, "A menos");
    }

    fn pending(id: &str, effect: &str, mana: Option<i64>, params: &[(&str, i64)], limit: &str) -> PendingAbility {
        PendingAbility {
            id: id.to_string(),
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            mana,
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            limit: limit.to_string(),
            trigger: "manual".to_string(),
        }
    }

    #[test]
    fn karasuma_drill_pays_and_buffs() {
        let data = GameData::load();
        let karasuma = card_by_id(&data, "mal-73881");
        let ally = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![karasuma.clone(), ally.clone()]);
        while game.results.len() < 2 {
            game.results.push(RoundResult::default());
        }
        game.mana = [3, 3];
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(0);
        game.results[1].stars = Some(3);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("mal-73881", "karasuma-drill", Some(3), &[("stars", 1)], "unlimited"));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.mana[0], 0);
        assert_eq!(game.results[0].stars, Some(3));
        assert_eq!(game.results[1].stars, Some(4));
    }

    #[test]
    fn yumeko_roll_13_awards() {
        let data = GameData::load();
        let yumeko = card_by_id(&data, "121889");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![yumeko.clone(), other]);
        game.mana = [3, 3];
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("121889", "yumeko-roll", Some(1), &[("sides", 13), ("needed", 13), ("stars", 10)], "unlimited"));
        let mut rng = || 0.99f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[0].stars, Some(12));
        assert!(game.results[0].shield);
        assert_eq!(game.mana[0], 2);
    }

    #[test]
    fn steal_mana_once_per_round_rejected() {
        let data = GameData::load();
        let marin = card_by_id(&data, "133676");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![marin.clone(), other]);
        game.mana = [3, 3];
        game.results[0].winner = Some(0);
        let mut state = AbilityState::new();
        state.turn_round = 0;
        state.pending[0].push(pending("133676", "steal-mana", Some(1), &[("amount", 1)], "oncePerRound"));
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_ok());
        assert_eq!(game.mana[1], 2);
        assert_eq!(game.mana[0], 2);
        state.pending[0].push(pending("133676", "steal-mana", Some(1), &[("amount", 1)], "oncePerRound"));
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "segunda activación en el mismo turno debe rechazarse");
        assert_eq!(game.mana[1], 2);
        assert_eq!(game.mana[0], 2);
    }

    #[test]
    fn onbuy_quint_frees_slot() {
        let data = GameData::load();
        let quint = card_by_id(&data, "126373");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![quint.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].price = Some(1);
        let mut state = AbilityState::new();
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(game.results[0].slot_freed);
        assert_eq!(game.results[0].moved_from, Some(0));
        assert_eq!(crate::state::slot_items_before(&game, 0, 1), 0);
    }

    // La quintilliza comprada queda como resultado movido (franja aparte en el
    // cliente), no como invocada real de `game.invoked` y sin ocupar hueco.
    #[test]
    fn onbuy_quint_is_moved_not_a_team_slot() {
        let data = GameData::load();
        let quint = card_by_id(&data, "126373");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![quint, other]);
        game.results[0].winner = Some(0);
        game.results[0].price = Some(1);
        let mut state = AbilityState::new();
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let entries = collection_entries(&game, 0);
        let entry = entries.iter().find(|e| e.opening.id_string() == "126373").expect("sigue en la colección de su dueño");
        assert_eq!(entry.index, Some(0));
        assert_eq!(entry.result.winner, Some(0));
        assert_eq!(entry.result.moved_from, Some(0));
        assert!(entry.result.slot_freed);
        assert_eq!(crate::state::slot_items_before(&game, 0, game.results.len()), 0);
        assert!(game.invoked[0].is_empty(), "quint-to-invoked no crea una InvokedCard");
    }

    #[test]
    fn todoroki_coin_tails_and_heads() {
        let data = GameData::load();
        let todoroki = card_by_id(&data, "89220");
        let other = card_by_id(&data, "94");
        // Cruz (rng 0.9): +1 maná máximo.
        let mut game = small_game(&data, vec![todoroki.clone(), other.clone()]);
        game.max_mana = [3, 3];
        game.results[0].winner = Some(0);
        let mut state = AbilityState::new();
        let mut rng = || 0.9f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.max_mana[0], 4);
        // Cara (rng 0.1): +2 estrellas a sí mismo.
        let mut game2 = small_game(&data, vec![todoroki.clone(), other]);
        game2.max_mana = [3, 3];
        game2.results[0].winner = Some(0);
        game2.results[0].stars = Some(1);
        let mut state2 = AbilityState::new();
        let mut rng2 = || 0.1f64;
        assert!(apply_auto_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2));
        assert_eq!(game2.results[0].stars, Some(3));
    }

    fn tgt(pid: usize, effect: &str, source_id: Option<&str>, phase: Option<&str>, params: &[(&str, i64)]) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: source_id.map(|s| s.to_string()),
            phase: phase.map(|s| s.to_string()),
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    #[test]
    fn beerus_protection_and_shield_absorb_but_immortal_never_dies() {
        let data = GameData::load();
        let beerus = card_by_id(&data, "mal-76348");
        let target = card_by_id(&data, "40");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![beerus.clone(), target.clone(), other]);
        while game.results.len() < 2 {
            game.results.push(RoundResult::default());
        }
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(5);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(3);
        let mut state = AbilityState::new();
        state.protected_ids[1].push("40".to_string());
        let mut targeting = tgt(0, "beerus-hakai", Some("mal-76348"), None, &[]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert!(!game.results[1].destroyed, "la protección absorbe");
        assert!(state.protected_ids[1].contains(&"40".to_string()), "la protección no se gasta");
        assert_eq!(stars_now(&data, &game, 1, 1), 5, "3★ + 2★ de la absorción");
        // Con escudo: la guarda genérica ya no lo frena; el escudo absorbe el golpe.
        let mut game2 = small_game(&data, vec![beerus.clone(), target.clone(), card_by_id(&data, "94")]);
        while game2.results.len() < 2 {
            game2.results.push(RoundResult::default());
        }
        game2.results[0].winner = Some(0);
        game2.results[0].stars = Some(5);
        game2.results[1].winner = Some(1);
        game2.results[1].stars = Some(3);
        game2.results[1].shield = true;
        let mut state2 = AbilityState::new();
        let mut targeting2 = tgt(0, "beerus-hakai", Some("mal-76348"), None, &[]);
        let mut rng2 = || 0.5f64;
        let out2 = resolve_target(&data, &mut game2, &mut state2, &mut targeting2, 1, &mut rng2).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        assert!(!game2.results[1].destroyed);
        assert!(!game2.results[1].shield);
        let mut r = game2.results[1].clone();
        assert_eq!(card_stars(&data, &game2, &target, 1, &mut r), 5, "3★ + 2★ del escudo, sin daño");
        // Inmortal: nunca se destruye y sus estrellas no bajan de 1.
        let immortal = data.characters.iter().find(|c| has_effect(&data, c, "immortal")).cloned().expect("carta inmortal");
        let mut game3 = small_game(&data, vec![beerus.clone(), immortal.clone(), card_by_id(&data, "94")]);
        while game3.results.len() < 2 {
            game3.results.push(RoundResult::default());
        }
        game3.results[0].winner = Some(0);
        game3.results[0].stars = Some(5);
        game3.results[1].winner = Some(1);
        game3.results[1].stars = Some(1);
        let mut state3 = AbilityState::new();
        let mut targeting3 = tgt(0, "beerus-hakai", Some("mal-76348"), None, &[]);
        let mut rng3 = || 0.5f64;
        let out3 = resolve_target(&data, &mut game3, &mut state3, &mut targeting3, 1, &mut rng3).unwrap();
        assert!(matches!(out3, ResolveOutcome::Done));
        assert!(!game3.results[1].destroyed, "el inmortal no muere ni con Hakai");
        assert_eq!(stars_now(&data, &game3, 1, 1), 1, "suelo de 1★");
    }

    #[test]
    fn renji_shield_absorbs_and_mana_stays_spent() {
        let data = GameData::load();
        let renji = card_by_id(&data, "mal-906");
        let guts = card_by_id(&data, "422");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![renji.clone(), guts.clone(), other]);
        game.mana = [3, 3];
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(3);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(4);
        game.results[1].shield = true;
        let mut state = AbilityState::new();
        state.pending[0].push(pending("mal-906", "renji-roar", Some(2), &[("damage", 1), ("gain", 1)], "unlimited"));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert_eq!(game.mana[0], 1, "el maná se paga al activar");
        let mut targeting = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        let step = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(step, ResolveOutcome::Done));
        assert_eq!(game.mana[0], 1, "el maná gastado no se devuelve");
        assert!(!game.results[1].shield);
        let mut r = game.results[1].clone();
        assert_eq!(card_stars(&data, &game, &guts, 1, &mut r), 6, "Guts +2★ y sin daño");
        let mut r0 = game.results[0].clone();
        assert_eq!(card_stars(&data, &game, &renji, 0, &mut r0), 4, "Renji gana 1★");
    }

    #[test]
    fn directed_non_damage_effect_absorbed_by_shield() {
        let data = GameData::load();
        let law = card_by_id(&data, "13767");
        let target = card_by_id(&data, "40");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![law, target.clone(), other]);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(3);
        game.results[1].shield = true;
        let mut state = AbilityState::new();
        let mut targeting = tgt(0, "law-swap", Some("13767"), Some("first"), &[]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done), "la habilidad queda absorbida");
        assert!(!game.results[1].destroyed);
        assert!(!game.results[1].shield, "el escudo se gasta");
        assert_eq!(stars_now(&data, &game, 1, 1), 5, "3★ + 2★ del bono del escudo");
    }

    #[test]
    fn star_drain_shield_absorbs_via_damage() {
        let data = GameData::load();
        let inosuke = card_by_id(&data, "129130");
        let guts = card_by_id(&data, "422");
        let other = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![inosuke, guts, other]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(2);
        game.results[1].shield = true;
        let mut state = AbilityState::new();
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(!game.results[1].shield);
        let mut r = game.results[1].clone();
        assert_eq!(card_stars(&data, &game, &game.openings[1], 1, &mut r), 4, "2★ + 2★ del escudo, sin daño");
    }

    #[test]
    fn steal3_marks_round_and_transfers() {
        let data = GameData::load();
        let kaneki = card_by_id(&data, "87275");
        let target = card_by_id(&data, "94");
        let filler = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![kaneki.clone(), target.clone(), filler]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(4);
        let mut state = AbilityState::new();
        let mut targeting = tgt(0, "steal-3-stars", Some("87275"), None, &[("amount", 3)]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.results[1].stars, Some(1));
        assert_eq!(game.results[0].stars, Some(5));
        assert!(has_used_round(&game.results[0], "steal-3-stars", 0));
    }

    #[test]
    fn geass_two_phases() {
        let data = GameData::load();
        let geass_id = data.abilities.iter().find(|(_, a)| a.effect == "geass-transfer").unwrap().0.clone();
        let geass = card_by_id(&data, &geass_id);
        let ally = card_by_id(&data, "40");
        let enemy = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![geass.clone(), ally.clone(), enemy.clone()]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(0);
        game.results[1].stars = Some(2);
        game.results[2].winner = Some(1);
        game.results[2].stars = Some(3);
        let mut state = AbilityState::new();
        let mut targeting = tgt(0, "geass-transfer", Some(&geass_id), Some("ally"), &[("gain", 1), ("damage", 1)]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::KeepTargeting));
        assert_eq!(targeting.phase.as_deref(), Some("enemy"));
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 2, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.results[1].stars, Some(3));
        assert_eq!(game.results[2].stars, Some(2));
    }

    #[test]
    fn law_swap_two_phases() {
        let data = GameData::load();
        let law = card_by_id(&data, "13767");
        let a = card_by_id(&data, "40");
        let b = card_by_id(&data, "94");
        let mut game = small_game(&data, vec![law.clone(), a.clone(), b.clone()]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(0);
        game.results[1].stars = Some(2);
        game.results[2].winner = Some(1);
        game.results[2].stars = Some(3);
        let mut state = AbilityState::new();
        let mut targeting = tgt(0, "law-swap", Some("13767"), Some("first"), &[]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::KeepTargeting));
        assert_eq!(targeting.phase.as_deref(), Some("second"));
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 2, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.results[1].winner, Some(1));
        assert_eq!(game.results[2].winner, Some(0));
    }

    #[test]
    fn chrollo_copies_karma_sting() {
        let data = GameData::load();
        let chrollo = card_by_id(&data, "58");
        let karma_id = data.abilities.iter().find(|(_, a)| a.effect == "karma-sting").unwrap().0.clone();
        let karma = card_by_id(&data, &karma_id);
        let weak = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![chrollo.clone(), karma.clone(), weak.clone()]);
        game.mana = [3, 3];
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(3);
        game.results[2].winner = Some(1);
        game.results[2].stars = Some(1);
        let mut state = AbilityState::new();
        let mut targeting = tgt(0, "chrollo-copy", Some("58"), None, &[]);
        let mut rng = || 0.5f64;
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::KeepTargeting));
        assert_eq!(targeting.effect, "karma-sting");
        assert!(has_used_once(&game.results[0], "chrollo-copy"));
        let out = resolve_target(&data, &mut game, &mut state, &mut targeting, 2, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert!(game.results[2].destroyed);
    }

    fn hooks_game(data: &GameData, openings: Vec<CardData>) -> Game {
        let mut g = small_game(data, openings);
        g.mana = [3, 3];
        g.max_mana = [3, 3];
        g
    }

    #[test]
    fn mikey_hook_grants_per_destruction() {
        let data = GameData::load();
        let mikey = card_by_id(&data, "145341");
        let v1 = card_by_id(&data, "40");
        let v2 = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![mikey.clone(), v1.clone(), v2.clone()]);
        while game.results.len() < 3 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(1);
        game.results[1].price = Some(3);
        game.results[2].winner = Some(1);
        game.results[2].price = Some(3);
        let mut rng = || 0.5;
        clear_won_result(&data, &mut game, 1, &mut rng);
        assert_eq!(game.results[0].stars, Some(4));
        clear_won_result(&data, &mut game, 2, &mut rng);
        assert_eq!(game.results[0].stars, Some(6));
    }

    #[test]
    fn emperor_time_rolls_on_team_elimination() {
        let data = GameData::load();
        let kurapika = card_by_id(&data, "28");
        let ally = card_by_id(&data, "40");
        let rival = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![kurapika.clone(), ally.clone(), rival.clone()]);
        while game.results.len() < 3 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(0);
        game.results[2].winner = Some(1);
        let mut rng = || 0.5; // 1d6 = 4
        clear_won_result(&data, &mut game, 1, &mut rng);
        assert_eq!(game.results[0].stars, Some(6), "Kurapika 2 + 4 del dado por la baja aliada");
        // Una baja rival no le da estrellas.
        clear_won_result(&data, &mut game, 2, &mut rng);
        assert_eq!(game.results[0].stars, Some(6));
    }

    #[test]
    fn saiyan_hook_and_buu_cookies() {
        let data = GameData::load();
        let goku = card_by_id(&data, "246");
        let buu = card_by_id(&data, "1012");
        let ally = card_by_id(&data, "40");
        let rival = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![goku.clone(), buu.clone(), ally.clone(), rival.clone()]);
        while game.results.len() < 4 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(0);
        game.results[1].stars = Some(4);
        game.results[2].winner = Some(0);
        game.results[2].stars = Some(2);
        game.results[2].flags.insert("cookie".to_string(), 1);
        game.results[2].flags.insert("cookieBy".to_string(), 0);
        game.results[2].flags.insert("cookieStarsLost".to_string(), 2);
        game.results[3].winner = Some(1);
        game.results[3].price = Some(3);
        game.results[3].stars = Some(2);
        let mut rng = || 0.5;
        clear_won_result(&data, &mut game, 3, &mut rng);
        assert_eq!(game.results[0].stars, Some(2));
        clear_won_result(&data, &mut game, 1, &mut rng);
        assert_eq!(game.results[0].stars, Some(12));
        assert_eq!(game.results[2].stars, Some(4));
        assert_eq!(game.results[2].flags.get("cookie"), None);
    }

    #[test]
    fn points_comeback_and_asuka() {
        let data = GameData::load();
        let ayano = card_by_id(&data, "123212");
        let asuka = card_by_id(&data, "94");
        let big = card_by_id(&data, "40");
        let mut game = hooks_game(&data, vec![ayano.clone(), big.clone()]);
        game.results[0].winner = Some(0);
        game.results[0].price = Some(1);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(1);
        game.results[1].price = Some(9);
        game.results[1].stars = Some(5);
        assert_eq!(points_for_player(&data, &mut game, 0), 5);
        assert_eq!(points_for_player(&data, &mut game, 0), 5);
        let mut game2 = hooks_game(&data, vec![asuka.clone(), big.clone()]);
        game2.results[0].winner = Some(0);
        game2.results[0].price = Some(10);
        game2.results[0].stars = Some(2);
        game2.results[1].winner = Some(1);
        game2.results[1].price = Some(3);
        game2.results[1].stars = Some(5);
        assert_eq!(points_for_player(&data, &mut game2, 0), 14);
        assert_eq!(points_for_player(&data, &mut game2, 0), 14);
    }

    #[test]
    fn end_of_round_regen_income_senku() {
        let data = GameData::load();
        let puck = card_by_id(&data, "mal-137541");
        let kazuma = card_by_id(&data, "89364");
        let senku = card_by_id(&data, "124142");
        let mut game = hooks_game(&data, vec![puck.clone(), kazuma.clone(), senku.clone()]);
        while game.results.len() < 3 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        game.results[2].winner = Some(1);
        game.mana = [1, 1];
        game.max_mana = [3, 3];
        let mut state = AbilityState::new();
        let mut rng = || 0.5f64;
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana[0], 3);
        assert_eq!(game.max_mana[1], 4);
        assert_eq!(game.mana[1], 2);
        assert_eq!(game.money_bonus[1], 0);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana[0], 3);
    }

    #[test]
    fn activate_reroll_switch_silence_purge() {
        let data = GameData::load();
        let sasuke = card_by_id(&data, "13");
        let other = card_by_id(&data, "94");
        let luffy = card_by_id(&data, "40");
        let mut game = hooks_game(&data, vec![other.clone(), luffy.clone()]);
        let mut state = AbilityState::new();
        state.pending[0].push(PendingAbility { id: "27".into(), effect: "reroll-current".into(), label: String::new(), desc: String::new(), mana: Some(1), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.openings[0].id_string(), "40");
        let mut game2 = hooks_game(&data, vec![sasuke.clone(), other.clone()]);
        game2.results[0].winner = Some(0);
        game2.max_items = 1;
        game2.results[1].winner = Some(1);
        let mut state2 = AbilityState::new();
        state2.pending[0].push(PendingAbility { id: "13".into(), effect: "switch-team-self".into(), label: String::new(), desc: String::new(), mana: Some(2), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng2 = || 0.5f64;
        game2.index = 1;
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        assert!(matches!(out2, ActivationOutcome::Direct));
        assert_eq!(game2.results[0].winner, Some(1));
        assert_eq!(game2.results[0].moved_from, Some(0));
        assert!(game2.results[0].slot_freed);
        assert_eq!(game2.slot_loss, [0, 0]);
        assert_eq!(game2.mana, [1, 3]);
        game2.mana = [3, 3];
        let mut state3 = AbilityState::new();
        state3.pending[0].push(PendingAbility { id: "13".into(), effect: "silence-rival".into(), label: String::new(), desc: String::new(), mana: Some(2), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        game2.invoked[1].push(crate::state::InvokedCard { flags: Default::default(), card: other.clone(), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game2.invoked[1].push(crate::state::InvokedCard { flags: Default::default(), card: luffy.clone(), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: true, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        state3.pending[0].push(PendingAbility { id: "13".into(), effect: "purge-invoked".into(), label: String::new(), desc: String::new(), mana: Some(0), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng3 = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game2, &mut state3, 0, 0, &mut rng3).is_ok());
        assert!(state3.silenced[1]);
        assert!(activate_manual_ability(&data, &mut game2, &mut state3, 0, 0, &mut rng3).is_ok());
        assert_eq!(game2.invoked[1].len(), 1);
        assert!(game2.invoked[1][0].destroyed);
    }

    #[test]
    fn apply_auto_invokes_and_transforms() {
        let data = GameData::load();
        let hiro = card_by_id(&data, "mal-155678");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![hiro.clone(), other.clone()]);
        game.results[0].winner = Some(0);
        let mut state = AbilityState::new();
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "124381");
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
    }

    #[test]
    fn zerotwo_join_kills_and_no_retrigger() {
        let data = GameData::load();
        let zero = card_by_id(&data, "124381");
        let hiro = card_by_id(&data, "mal-155678");
        let v1 = card_by_id(&data, "40");
        let v2 = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![zero.clone(), hiro.clone(), v1.clone(), v2.clone()]);
        while game.results.len() < 4 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.results[1].winner = Some(0);
        game.results[1].stars = Some(2);
        game.results[2].winner = Some(1);
        game.results[2].stars = Some(2);
        game.results[2].price = Some(3);
        game.results[3].winner = Some(1);
        game.results[3].stars = Some(2);
        game.results[3].price = Some(3);
        let mut state = AbilityState::new();
        let mut rng = || 0.99f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(game.results[3].destroyed);
        assert!(!game.results[2].destroyed);
        assert_eq!(game.results[0].stars, Some(3));
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(!game.results[2].destroyed);
        assert_eq!(game.results[0].stars, Some(3));
    }

    #[test]
    fn fire_join_dice_stars_max_shields() {
        let data = GameData::load();
        let thor_id = "mal-10138".to_string();
        let thor = card_by_id(&data, &thor_id);
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![thor.clone(), other.clone()]);
        game.invoked[0].push(crate::state::InvokedCard { flags: Default::default(), card: thor.clone(), stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut state = AbilityState::new();
        let mut rng = || 0.99f64;
        fire_join_effects(&data, &mut game, &mut state, 0, &thor, &mut rng);
        assert_eq!(game.invoked[0][0].star_delta, 6);
        assert!(game.invoked[0][0].shield);
    }

    #[test]
    fn activate_saitama_kills_strongest() {
        let data = GameData::load();
        let saitama = card_by_id(&data, "73935");
        let weak = card_by_id(&data, "40");
        let strong = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![saitama.clone(), weak.clone(), strong.clone()]);
        while game.results.len() < 3 { game.results.push(RoundResult::default()); }
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        game.results[1].price = Some(2);
        game.results[1].stars = Some(3);
        game.results[2].winner = Some(1);
        game.results[2].price = Some(1);
        game.results[2].stars = Some(5);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("73935", "saitama-punch", Some(3), &[], "unlimited"));
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_ok());
        assert!(game.results[2].destroyed);
        assert!(!game.results[1].destroyed);
    }

    #[test]
    fn pay5_no_candidate_no_charge() {
        let data = GameData::load();
        let sasuke = card_by_id(&data, "13");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![sasuke.clone(), other.clone()]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("13", "pay5-invoke-ally", Some(0), &[("cost", 5), ("maxStars", 2)], "unlimited"));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.money_bonus[0], 0);
        assert!(game.invoked[0].is_empty());
    }

    #[test]
    fn peek_next_sets_flag() {
        let data = GameData::load();
        let sasuke = card_by_id(&data, "13");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![sasuke.clone(), other.clone()]);
        game.results[0].winner = Some(0);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("13", "peek-next", Some(0), &[], "unlimited"));
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_ok());
        assert!(state.peek_next[0]);
    }

    fn tgt2(pid: usize, effect: &str, source_id: Option<&str>, params: &[(&str, i64)]) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: source_id.map(|s| s.to_string()),
            phase: None,
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    fn inv_card(card: &CardData, stars: Option<i64>, shield: bool, destroyed: bool) -> crate::state::InvokedCard {
        crate::state::InvokedCard { flags: Default::default(), card: card.clone(), stars, star_delta: 0, bonus_points: 0, shield, destroyed, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 }
    }

    #[test]
    fn bakugou_invoked_damage() {
        let data = GameData::load();
        let bakugou = card_by_id(&data, "88892");
        let target = card_by_id(&data, "40");
        let mut game = hooks_game(&data, vec![bakugou.clone(), target.clone()]);
        game.results[0].winner = Some(0);
        game.invoked[1].push(inv_card(&target, Some(3), false, false));
        let mut state = AbilityState::new();
        let targeting = tgt2(0, "bakugou-dice", Some("88892"), &[("sides", 2)]);
        let mut rng = || 0.99f64;
        let out = resolve_invoked_target(&data, &mut game, &mut state, &targeting, 0, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.invoked[1][0].stars, Some(1));
        assert!(!game.invoked[1][0].destroyed);
    }

    #[test]
    fn nobara_shield_and_lethal() {
        let data = GameData::load();
        let nobara = card_by_id(&data, "133700");
        let target = card_by_id(&data, "40");
        let mut game = hooks_game(&data, vec![nobara.clone(), target.clone()]);
        game.results[0].winner = Some(0);
        game.invoked[1].push(inv_card(&target, Some(3), true, false));
        game.invoked[1].push(inv_card(&target, Some(1), false, false));
        let mut state = AbilityState::new();
        let targeting = tgt2(0, "nobara-sting", Some("133700"), &[("damage", 2)]);
        let mut rng = || 0.5f64;
        assert!(resolve_invoked_target(&data, &mut game, &mut state, &targeting, 0, &mut rng).is_ok());
        assert!(!game.invoked[1][0].shield);
        assert_eq!(game.invoked[1][0].stars, Some(3));
        assert!(!game.invoked[1][0].destroyed);
        let mut state2 = AbilityState::new();
        assert!(resolve_invoked_target(&data, &mut game, &mut state2, &targeting, 1, &mut rng).is_ok());
        assert!(game.invoked[1][1].destroyed);
        assert_eq!(game.invoked[1][1].stars, Some(1));
    }

    #[test]
    fn revive_invoked_tanjiro() {
        let data = GameData::load();
        let tanjiro = card_by_id(&data, "40");
        let target = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![tanjiro.clone(), target.clone()]);
        game.results[0].winner = Some(0);
        game.invoked[0].push(inv_card(&target, Some(2), false, true));
        let mut state = AbilityState::new();
        let targeting = tgt2(0, "revive-own-destroyed", Some("5943"), &[]);
        let mut rng = || 0.5f64;
        let out = resolve_invoked_target(&data, &mut game, &mut state, &targeting, 0, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert!(!game.invoked[0][0].destroyed);
        assert_eq!(game.invoked[0][0].stars, Some(2));
    }

    #[test]
    fn activate_geass_setup_phase_ally() {
        let data = GameData::load();
        let geass = card_by_id(&data, "417");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![geass.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        let mut state = AbilityState::new();
        state.pending[0].push(PendingAbility { id: "417".into(), effect: "geass-transfer".into(), label: String::new(), desc: String::new(), mana: Some(1), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => assert_eq!(t.phase.as_deref(), Some("ally")),
            _ => panic!("geass debe devolver NeedsTargeting"),
        }
    }

    #[test]
    fn activate_law_marks_used_and_phase_first() {
        let data = GameData::load();
        let law = card_by_id(&data, "13767");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![law.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        let mut state = AbilityState::new();
        state.pending[0].push(PendingAbility { id: "13767".into(), effect: "law-swap".into(), label: String::new(), desc: String::new(), mana: Some(3), params: std::collections::HashMap::new(), limit: "oncePerGame".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => assert_eq!(t.phase.as_deref(), Some("first")),
            _ => panic!("law debe devolver NeedsTargeting"),
        }
        assert!(has_used_once(&game.results[0], "law-swap"));
    }

    #[test]
    fn activate_koro_without_ally_rejected_no_pay() {
        let data = GameData::load();
        let koro = card_by_id(&data, "65643");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![koro.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(5);
        game.results[1].winner = Some(1);
        game.results[1].stars = Some(1);
        let mut state = AbilityState::new();
        state.pending[0].push(PendingAbility { id: "65643".into(), effect: "koro-teach".into(), label: String::new(), desc: String::new(), mana: Some(2), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana[0], 3);
        game.results[1].winner = Some(0);
        match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => assert!(t.picks.is_empty()),
            _ => panic!("koro debe devolver NeedsTargeting"),
        }
    }

    #[test]
    fn activate_minus_two_remaining_two() {
        let data = GameData::load();
        let dofla = card_by_id(&data, "2754");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![dofla.clone(), other]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        let mut state = AbilityState::new();
        state.pending[0].push(PendingAbility { id: "2754".into(), effect: "minus-two-enemies".into(), label: String::new(), desc: String::new(), mana: Some(2), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => assert_eq!(t.remaining, 2),
            _ => panic!("minus-two debe devolver NeedsTargeting"),
        }
    }
}

#[cfg(test)]
mod e2e_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn full_game_simulation_completes() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut seed: u64 = 0x12345678;
        let mut rng = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ((seed >> 11) as f64) / ((1u64 << 53) as f64)
        };
        let opts = GameOptions { count: Some(12), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut state = AbilityState::new();
        let mut steps = 0;
        while !auction_over(&game) && steps < 500 {
            steps += 1;
            let idx = game.index;
            if idx >= game.openings.len() { break; }
            let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            game.bids[idx] = [b0, b1];
            if b0 == b1 {
                mark_unsold(&mut game, idx);
            } else {
                let w = if b0 > b1 { 0 } else { 1 };
                if record_winner(&mut game, w, idx, false) {
                    let pct = state.refund_next[w];
                    if pct > 0 {
                        if let Some(p) = game.results[idx].price { game.results[idx].price = Some((p * (100 - pct) / 100).max(0)); }
                        state.refund_next[w] = 0;
                    }
                    let disc = state.discount_next[w];
                    if disc != 0 {
                        if let Some(p) = game.results[idx].price { game.results[idx].price = Some((p - disc).max(0)); }
                        state.discount_next[w] = 0;
                    }
                    let bonus = state.bonus_next[w];
                    if bonus != 0 {
                        let entry = game.openings[idx].clone();
                        let mut r = game.results[idx].clone();
                        add_card_stars(&data, &game, &entry, w, &mut r, bonus);
                        game.results[idx] = r;
                        state.bonus_next[w] = 0;
                    }
                    let entry = game.openings[idx].clone();
                    let is_manual = ability_for(&data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
                    if is_manual {
                        award_manual_ability(&data, &mut state, w, &entry, idx as i64 + 1);
                    } else {
                        apply_auto_ability(&data, &mut game, &mut state, w, idx, &mut rng);
                    }
                } else {
                    mark_unsold(&mut game, idx);
                }
            }
            end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
            if auction_over(&game) {
                game.finished = true;
                break;
            }
            if idx + 1 < game.openings.len() {
                game.index = idx + 1;
            } else {
                break;
            }
        }
        assert!(auction_over(&game), "la partida simulada debe terminar");
        assert!(game.results.iter().all(is_resolved));
        assert!(points_for_player(&data, &mut game, 0) >= 0);
        assert!(points_for_player(&data, &mut game, 1) >= 0);
    }
}

#[cfg(test)]
mod equivalence_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn seeded_shuffle_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut state: u64 = 7;
        let mut rng = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            state as f64 / 4294967296.0
        };
        let opts = GameOptions::default();
        let game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71"]);
        assert_eq!(game.max_items, 4);
    }

    #[test]
    fn seeded_full_trace_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(12), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut state = AbilityState::new();
        let mut steps = 0;
        while !auction_over(&game) && steps < 500 {
            steps += 1;
            let idx = game.index;
            if idx >= game.openings.len() {
                break;
            }
            let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            game.bids[idx] = [b0, b1];
            if b0 == b1 {
                mark_unsold(&mut game, idx);
            } else {
                let w = if b0 > b1 { 0 } else { 1 };
                if record_winner(&mut game, w, idx, false) {
                    let pct = state.refund_next[w];
                    if pct > 0 {
                        if let Some(p) = game.results[idx].price {
                            game.results[idx].price = Some((p * (100 - pct) / 100).max(0));
                        }
                        state.refund_next[w] = 0;
                    }
                    let disc = state.discount_next[w];
                    if disc != 0 {
                        if let Some(p) = game.results[idx].price {
                            game.results[idx].price = Some((p - disc).max(0));
                        }
                        state.discount_next[w] = 0;
                    }
                    let bonus = state.bonus_next[w];
                    if bonus != 0 {
                        let entry = game.openings[idx].clone();
                        let mut r = game.results[idx].clone();
                        add_card_stars(&data, &game, &entry, w, &mut r, bonus);
                        game.results[idx] = r;
                        state.bonus_next[w] = 0;
                    }
                    let entry = game.openings[idx].clone();
                    let is_manual = ability_for(&data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
                    if !is_manual {
                        apply_auto_ability(&data, &mut game, &mut state, w, idx, &mut rng);
                    }
                } else {
                    mark_unsold(&mut game, idx);
                }
            }
            if auction_over(&game) {
                break;
            }
            if idx + 1 < game.openings.len() {
                game.index = idx + 1;
            } else {
                break;
            }
        }
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, -1, 0, -1, 0, 0, 0, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 4);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 12);
        assert_eq!(points_for_player(&data, &mut game, 0), 30);
        assert_eq!(points_for_player(&data, &mut game, 1), 15);
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71", "127691", "40882", "137079", "127212"]);
    }
}

#[cfg(test)]
mod equivalence_trace_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn seeded_trace_matches_js_state() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut state: u64 = 7;
        let mut rng = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            state as f64 / 4294967296.0
        };
        let opts = GameOptions::default();
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71"]);
        assert_eq!(game.max_items, 4);
        assert_eq!(game.bids[0], [1, 1]);
        assert_eq!(turn_for(&game, 0), Some(0));
        game.bids[0] = [5, 3];
        assert!(record_winner(&mut game, 0, 0, false));
        assert_eq!(saldo_before(&game, 0, 1), 15);
        assert_eq!(saldo_before(&game, 1, 1), 20);
        assert_eq!(turn_for(&game, 1), Some(1));
        let out = blind_outcome(&game, 1, [8.0, 5.0]).unwrap();
        assert_eq!(out.winner, Some(0));
        assert_eq!(out.price, Some(8));
        assert!(!out.unsold && !out.tie);
        assert_eq!(out.bids, [8, 5]);
        let tie = blind_outcome(&game, 1, [4.0, 4.0]).unwrap();
        assert_eq!(tie.winner, None);
        assert_eq!(tie.price, None);
        assert!(tie.unsold && tie.tie);
        assert_eq!(tie.bids, [4, 4]);
        assert_eq!(clamp_bid(&game, 0, 1, 999.0, 1, false), 15);
    }
}

#[cfg(test)]
mod trace_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn seeded_full_trace_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(12), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        while !auction_over(&game) {
            let idx = game.index;
            if idx >= game.openings.len() { break; }
            let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            game.bids[idx] = [b0, b1];
            if b0 == b1 { mark_unsold(&mut game, idx); } else {
                let w = if b0 > b1 { 0 } else { 1 };
                if !record_winner(&mut game, w, idx, false) { mark_unsold(&mut game, idx); }
            }
            if auction_over(&game) { break; }
            if idx + 1 < game.openings.len() { game.index = idx + 1; } else { break; }
        }
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, -1, 0, -1, 0, 0, 0, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 4);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 12);
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71", "127691", "40882", "137079", "127212"]);
    }
}

#[cfg(test)]
mod directed_trace_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn seeded_directed_trace_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(12), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut state = AbilityState::new();
        let mut stuck = 0usize;
        let mut steps = 0;
        while !auction_over(&game) && steps < 500 {
            steps += 1;
            let idx = game.index;
            if idx >= game.openings.len() {
                break;
            }
            let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            game.bids[idx] = [b0, b1];
            if b0 == b1 {
                mark_unsold(&mut game, idx);
            } else {
                let w = if b0 > b1 { 0 } else { 1 };
                if record_winner(&mut game, w, idx, false) {
                    let pct = state.refund_next[w];
                    if pct > 0 {
                        if let Some(p) = game.results[idx].price {
                            game.results[idx].price = Some((p * (100 - pct) / 100).max(0));
                        }
                        state.refund_next[w] = 0;
                    }
                    let disc = state.discount_next[w];
                    if disc != 0 {
                        if let Some(p) = game.results[idx].price {
                            game.results[idx].price = Some((p - disc).max(0));
                        }
                        state.discount_next[w] = 0;
                    }
                    let bonus = state.bonus_next[w];
                    if bonus != 0 {
                        let entry = game.openings[idx].clone();
                        let mut r = game.results[idx].clone();
                        add_card_stars(&data, &game, &entry, w, &mut r, bonus);
                        game.results[idx] = r;
                        state.bonus_next[w] = 0;
                    }
                    let entry = game.openings[idx].clone();
                    let is_manual = ability_for(&data, &entry, None)
                        .map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()))
                        .unwrap_or(false);
                    if is_manual {
                        award_manual_ability(&data, &mut state, w, &entry, idx as i64 + 1);
                    } else {
                        apply_auto_ability(&data, &mut game, &mut state, w, idx, &mut rng);
                    }
                    state.turn_active = w;
                    let mut guard = 0usize;
                    while !state.pending[w].is_empty() && guard < 40 {
                        guard += 1;
                        let before_len = state.pending[w].len();
                        match activate_manual_ability(&data, &mut game, &mut state, w, 0, &mut rng) {
                            Ok(ActivationOutcome::NeedsTargeting(mut t)) => {
                                let mut resolved = false;
                                for i in 0..game.openings.len() {
                                    if matches!(resolve_target(&data, &mut game, &mut state, &mut t, i, &mut rng), Ok(ResolveOutcome::Done)) {
                                        resolved = true;
                                        break;
                                    }
                                }
                                if !resolved {
                                    for j in 0..game.invoked[1 - w].len() {
                                        if matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, j, &mut rng), Ok(ResolveOutcome::Done)) {
                                            resolved = true;
                                            break;
                                        }
                                    }
                                }
                                if !resolved {
                                    stuck += 1;
                                }
                            }
                            Ok(ActivationOutcome::Direct) => {}
                            Err(_) => {
                                if state.pending[w].len() >= before_len && !state.pending[w].is_empty() {
                                    state.pending[w].remove(0);
                                }
                            }
                        }
                        if state.pending[w].len() >= before_len && !state.pending[w].is_empty() {
                            state.pending[w].remove(0);
                        }
                    }
                } else {
                    mark_unsold(&mut game, idx);
                }
            }
            if auction_over(&game) {
                game.finished = true;
                break;
            }
            if idx + 1 < game.openings.len() {
                game.index = idx + 1;
            } else {
                break;
            }
        }
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, -1, 0, -1, 0, 0, 0, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 4);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 12);
        let pts = (points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1));
        assert_eq!(pts, (33, 15));
        assert_eq!(stuck, 0);
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71", "127691", "40882", "137079", "127212"]);
    }
}

#[cfg(test)]
mod batch1_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn holder_by_effect(data: &GameData, effect: &str) -> CardData {
        let id = data.abilities.iter().find(|(_, a)| a.effect == effect).map(|(k, _)| k.clone()).unwrap();
        card(data, &id)
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
            if c.id_string() == "40" && winner == &Some(1) && c.name == "__never__" { }
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
                let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: std::collections::HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    #[test]
    fn batch_garou() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "garou-hunt");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "garou-hunt", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 5]);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(winners, vec![0, -1, 1]);
        assert_eq!(money, vec![0, -1]);
        let mut t2 = tgt(0, "garou-hunt", &hid);
        assert!(resolve_target(&data, &mut game, &mut state, &mut t2, 2, &mut rng).is_err());
    }

    #[test]
    fn kusuo_destroy_weaker_enemy() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "90107"), Some(0), 4, false), (card(&data, "40"), Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "psychic-destroy-weaker", "90107");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].destroyed);
        assert_eq!(game.results[1].winner, None);
    }

    #[test]
    fn kusuo_respects_protection() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "90107"), Some(0), 4, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        state.protected_ids[1].push("40".to_string());
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "psychic-destroy-weaker", "90107");
        let out = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done), "la protección absorbe en vez de bloquear la elección");
        assert!(!game.results[1].destroyed);
        assert_eq!(stars_now(&data, &game, 1, 1), 4, "2★ + 2★ de la protección");
        assert!(state.protected_ids[1].contains(&"40".to_string()), "la protección no se gasta");
        // Una carta con más estrellas que Kusuo tampoco es elegible.
        let mut t2 = tgt(0, "psychic-destroy-weaker", "90107");
        assert!(resolve_target(&data, &mut game, &mut state, &mut t2, 2, &mut rng).is_err());
        assert!(!game.results[2].destroyed);
    }

    #[test]
    fn untargetable_cannot_be_chosen() {
        let data = GameData::load();
        let unt = data.characters.iter().find(|c| has_effect(&data, c, "untargetable")).cloned().expect("carta intocable");
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "90107"), Some(0), 4, false), (unt, Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "psychic-destroy-weaker", "90107");
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).is_err(), "la invulnerable no es seleccionable");
        assert!(!game.results[1].destroyed);
    }

    #[test]
    fn invoked_shield_absorbs_with_gain_and_protection_persists() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "129130"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "422"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: true, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "94"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        state.protected_ids[1].push("94".to_string());
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(!game.invoked[1][0].shield, "el escudo se gasta");
        assert_eq!(game.invoked[1][0].stars, Some(4), "absorbe y gana +2★");
        assert_eq!(game.invoked[1][1].stars, Some(4), "la protección absorbe y gana +2★");
        assert!(state.protected_ids[1].contains(&"94".to_string()), "la protección no se gasta");
    }

    #[test]
    fn purge_invoked_keeps_immortal() {
        let data = GameData::load();
        let immortal = data.characters.iter().find(|c| has_effect(&data, c, "immortal")).cloned().expect("carta inmortal");
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 2, false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "422"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: immortal.clone(), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        state.pending[0].push(PendingAbility { id: "40".into(), effect: "purge-invoked".into(), label: String::new(), desc: String::new(), mana: None, params: HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.invoked[1].len(), 1, "solo sobrevive la inmortal");
        assert_eq!(game.invoked[1][0].card.id_string(), immortal.id_string());
    }

    #[test]
    fn law_swap_own_shield_not_consumed() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "13767"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, true)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "law-swap", "13767");
        let out = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::KeepTargeting));
        assert!(game.results[1].shield, "el escudo propio no se consume");
        assert_eq!(t.phase.as_deref(), Some("second"));
    }

    #[test]
    fn immortal_is_targetable() {
        let data = GameData::load();
        let immortal = data.characters.iter().find(|c| has_effect(&data, c, "immortal")).cloned().expect("carta inmortal");
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "13767"), Some(0), 2, false), (immortal, Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "law-swap", "13767");
        let out = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::KeepTargeting), "la inmortal sí es elegible");
        assert_eq!(t.phase.as_deref(), Some("second"));
    }

    #[test]
    fn kusuo_destroy_weaker_invoked() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "90107"), Some(0), 4, false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "94"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut rng = || 0.5f64;
        let t = tgt(0, "psychic-destroy-weaker", "90107");
        assert!(matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.invoked[1][0].destroyed);
    }

    #[test]
    fn aki_hunt_damage() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "137081"), Some(0), 2, false), (card(&data, "40"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "demon-hunt", "137081");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_now(&data, &game, 0, 0), 1);
        assert_eq!(stars_now(&data, &game, 1, 1), 3);
    }

    #[test]
    fn roy_flame_shield() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "68"), Some(0), 2, false), (card(&data, "40"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "flame-alchemy", "68");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_now(&data, &game, 1, 1), 3);
        assert_eq!(game.results[1].burn_turns, 3);
        assert!(!game.results[0].shield);
    }

    #[test]
    fn batch_kamusari() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "kamusari");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 3, false), (card(&data, "40"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "kamusari", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![3, 1]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(money, vec![0, 0]);
    }

    #[test]
    fn batch_beerus() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-76348"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 3, true)], 7);
        state.protected_ids[1].push("40".to_string());
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "beerus-hakai", "mal-76348");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5, 3], "la protección absorbe y da +2★");
        assert_eq!(destroyed, vec![false, false, false]);
        assert_eq!(winners, vec![0, 1, 1]);
        assert_eq!(money, vec![0, 0]);
        let mut t2 = tgt(0, "beerus-hakai", "mal-76348");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t2, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(!game.results[2].destroyed);
        assert!(!game.results[2].shield);
        assert_eq!(stars_now(&data, &game, 2, 1), 5, "3★ + 2★ del escudo");
    }

    #[test]
    fn batch_netero() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-14489"), Some(0), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "netero-sacrifice", "mal-14489");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5]);
        assert_eq!(destroyed, vec![true, true]);
        assert_eq!(winners, vec![-1, -1]);
        assert_eq!(money, vec![-1, -1]);
    }

    #[test]
    fn batch_deathnote() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "death-note");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 2, false)], 7);
        state.protected_ids[1].push("40".to_string());
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "death-note", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars0, destroyed0, winners0, money0) = snap(&data, &game);
        assert_eq!(stars0, vec![2, 5, 2], "la protección absorbe y da +2★");
        assert_eq!(destroyed0, vec![false, false, false]);
        assert_eq!(winners0, vec![0, 1, 1]);
        assert_eq!(money0, vec![0, 0]);
        assert!(state.protected_ids[1].contains(&"40".to_string()), "la protección no se gasta");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5, 2]);
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 1, -1]);
        assert_eq!(money, vec![0, -1]);
    }

    #[test]
    fn batch_marcoheal() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "marco-heal");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 2, false), (card(&data, "40"), Some(0), 1, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "marco-heal", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5]);
        assert_eq!(winners, vec![0, 0]);
    }

    #[test]
    fn batch_koro() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "65643"), Some(0), 4, false), (card(&data, "40"), Some(0), 1, false), (card(&data, "94"), Some(0), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "koro-teach", "65643");
        let out1 = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out1, ResolveOutcome::KeepTargeting));
        let out2 = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 2, 4]);
    }

    #[test]
    fn batch_dicestars() {
        let data = GameData::load();
        let holder = card(&data, "mal-10138");
        let (mut game, mut state, seed_state) = setup(&data, vec![(holder.clone(), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![8, 3]);
        assert!(game.results[0].shield);
    }

    #[test]
    fn batch_zerotwo() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "124381"), Some(0), 3, false), (card(&data, "mal-155678"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false)], 1000);
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![4, 2, 2]);
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 0, -1]);
        assert_eq!(money, vec![0, -1]);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars2, destroyed2, winners2, money2) = snap(&data, &game);
        assert_eq!(stars2, stars);
        assert_eq!(destroyed2, destroyed);
        assert_eq!(winners2, winners);
        assert_eq!(money2, money);
    }
}

#[cfg(test)]
mod batch2_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn holder_by_effect(data: &GameData, effect: &str) -> CardData {
        let id = data.abilities.iter().find(|(_, a)| a.effect == effect).map(|(k, _)| k.clone()).unwrap();
        card(data, &id)
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: std::collections::HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    #[test]
    fn batch_askeladd() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "13020"), Some(0), 4, false), (card(&data, "40"), Some(0), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "askeladd-double", "13020");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, money) = snap(&data, &game);
        assert_eq!(stars, vec![4, 4]);
        assert_eq!(money, vec![-5, 0]);
    }

    #[test]
    fn batch_hancock() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "16342"), Some(0), 2, false), (card(&data, "40"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "hancock-stone", "16342");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 1]);
        assert_eq!(game.results[1].flags.get("hancockBlocked"), Some(&1));
    }

    #[test]
    fn batch_kuroko() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-18769"), Some(0), 2, false), (card(&data, "13767"), Some(0), 3, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "kuroko-discount", "mal-18769");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(game.results[1].kuroko_discount, 1);
    }

    #[test]
    fn batch_dazai() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "89198"), Some(0), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "dazai-sacrifice", "89198");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5]);
        assert_eq!(destroyed, vec![true, true]);
        assert_eq!(winners, vec![-1, -1]);
        assert_eq!(money, vec![-1, -1]);
    }

    #[test]
    fn batch_rem() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "88575"), Some(0), 2, false), (card(&data, "65643"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "rem-silence", "88575");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 4]);
        assert_eq!(game.results[1].flags.get("abilityDisabled"), Some(&1));
    }

    #[test]
    fn batch_geass() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "geass-transfer");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 3, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "geass-transfer", &hid);
        let out1 = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out1, ResolveOutcome::KeepTargeting));
        let (mid, _d, _w, _m) = snap(&data, &game);
        assert_eq!(mid, vec![3, 2, 4]);
        let out2 = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3, 3]);
    }

    #[test]
    fn batch_law() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "13767"), Some(0), 4, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "law-swap", "13767");
        let out1 = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out1, ResolveOutcome::KeepTargeting));
        let out2 = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 2, 5]);
        assert_eq!(winners, vec![0, 1, 0]);
        assert_eq!(game.results[1].moved_from, None);
        assert_eq!(game.results[2].moved_from, None);
    }

    #[test]
    fn batch_copy_auto() {
        let data = GameData::load();
        // Copiar una habilidad auto (dice-stars) ya no se permite: solo activables.
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), 2, false), (card(&data, "mal-10138"), Some(1), 3, false)], 7);
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        let mut t = tgt(0, "copy-ability", "85");
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).is_err());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        // Copiar una manual sí: la habilidad copiada queda pendiente para usarla.
        let (mut game2, mut state2, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), 2, false), (card(&data, "27"), Some(1), 3, false)], 7);
        let mut rng2 = || 0.5f64;
        let mut t2 = tgt(0, "copy-ability", "85");
        assert!(matches!(resolve_target(&data, &mut game2, &mut state2, &mut t2, 1, &mut rng2), Ok(ResolveOutcome::Done)));
        assert!(state2.pending[0].iter().any(|p| p.effect == "reroll-current"));
    }

    #[test]
    fn batch_divide() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "62"), Some(0), 3, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "divide-stars", "62");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2]);
    }
}

#[cfg(test)]
mod batch3_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn holder_by_effect(data: &GameData, effect: &str) -> CardData {
        let id = data.abilities.iter().find(|(_, a)| a.effect == effect).map(|(k, _)| k.clone()).unwrap();
        card(data, &id)
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: std::collections::HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    fn mark_destroyed(game: &mut Game, idx: usize, owner: usize, price: i64) {
        game.results[idx].destroyed = true;
        game.results[idx].destroyed_owner = Some(owner);
        game.results[idx].destroyed_price = Some(price);
        game.results[idx].winner = None;
    }

    #[test]
    fn batch_swap_one_anime() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "62"), None, 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.index = 2;
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        let mut t = tgt(0, "swap-one-anime", &holder_by_effect(&data, "swap-one-anime").id_string());
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["62", "62", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3, 3]);
        assert_eq!(winners, vec![0, -1, 1]);
    }

    #[test]
    fn batch_poison_kill() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "63351"), Some(0), 2, false), (card(&data, "40"), Some(1), 1, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "poison-rival-card", "63351");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 1]);
        assert_eq!(destroyed, vec![false, true]);
        assert_eq!(winners, vec![0, -1]);
        assert_eq!(money, vec![0, -1]);
    }

    #[test]
    fn batch_poison_damage() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "63351"), Some(0), 2, false), (card(&data, "40"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "poison-rival-card", "63351");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(destroyed, vec![false, false]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(money, vec![0, 0]);
    }

    #[test]
    fn batch_pay5() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "138102"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "pay5-delete-any", "138102");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(destroyed, vec![false, true]);
        assert_eq!(winners, vec![0, -1]);
        assert_eq!(money, vec![-5, -1]);
    }

    #[test]
    fn batch_pay5_protected() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "138102"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false)], 7);
        state.protected_ids[1].push("40".to_string());
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "pay5-delete-any", "138102");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5], "la protección absorbe y da +2★");
        assert_eq!(destroyed, vec![false, false]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(money, vec![-5, 0], "el coste se paga aunque el efecto quede absorbido");
    }

    #[test]
    fn batch_revive() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "126071"), Some(0), 2, false), (card(&data, "94"), None, 3, false)], 7);
        mark_destroyed(&mut game, 1, 0, 3);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "revive-own-destroyed", "126071");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 15]);
        assert_eq!(destroyed, vec![false, false]);
        assert_eq!(winners, vec![0, 0]);
        assert_eq!(money, vec![3, 0]);
        assert_eq!(game.results[1].price, Some(3));
    }

    #[test]
    fn batch_steal_up_to() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "172759"), Some(0), 2, false), (card(&data, "31"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "steal-up-to-3-stars", "31");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 3]);
        assert_eq!(winners, vec![0, 0, 0]);
        assert_eq!(money, vec![0, 0]);
        assert!(game.results[2].stolen_makima);
    }

    #[test]
    fn batch_alluka() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), None, 3, false), (card(&data, "62"), Some(0), 2, false), (card(&data, "94"), Some(0), 3, false)], 7);
        mark_destroyed(&mut game, 0, 0, 2);
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        let mut t = tgt(0, "alluka-trade-revive", "mal-52425");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 3]);
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 0, -1]);
        assert_eq!(money, vec![1, 0]);
        assert_eq!(game.results[0].price, Some(2));
    }

    #[test]
    fn batch_equalize() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-4875"), Some(0), 2, false), (card(&data, "40"), Some(0), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "equalize-ally-points", "mal-4875");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 5]);
        assert_eq!(winners, vec![0, 0]);
    }

    #[test]
    fn batch_minus_two() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "2754"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "minus-two-enemies", "2754");
        t.remaining = 2;
        let out1 = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(out1, ResolveOutcome::KeepTargeting));
        assert_eq!(t.remaining, 1);
        let (mid, _d, _w, _m) = snap(&data, &game);
        assert_eq!(mid, vec![2, 2, 4]);
        let out2 = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        let (stars, _d2, winners, _m2) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(winners, vec![0, 1, 1]);
    }

    #[test]
    fn batch_steal3() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "87275"), Some(0), 2, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "steal-3-stars", "87275");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![5, 2]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(money, vec![0, 0]);
    }
}

#[cfg(test)]
mod batch4_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn holder_by_effect(data: &GameData, effect: &str) -> CardData {
        let id = data.abilities.iter().find(|(_, a)| a.effect == effect).map(|(k, _)| k.clone()).unwrap();
        card(data, &id)
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: std::collections::HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    #[test]
    fn batch_karma() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "71933"), Some(0), 4, false), (card(&data, "40"), Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "karma-sting", "71933");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 1]);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_renji() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "renji-roar");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 2, false), (card(&data, "94"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "renji-roar", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3]);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_unprotect() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, true)], 7);
        state.protected_ids[1].push("94".to_string());
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "unprotect", "89334");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert!(state.protected_ids[1].is_empty());
        assert!(!game.results[1].shield);
    }

    #[test]
    fn batch_buu_cookie() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "1012"), Some(0), 3, false), (card(&data, "40"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "buu-cookie", "1012");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 1]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.results[1].flags.get("cookie"), Some(&1));
        assert_eq!(game.results[1].flags.get("cookieBy"), Some(&0));
        assert_eq!(game.results[1].flags.get("cookieStarsLost"), Some(&3));
    }

    #[test]
    fn batch_final_flash() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "913"), Some(0), 3, false), (card(&data, "94"), Some(1), 4, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "727"), Some(1), 3, false)], 7);
        state.protected_ids[1].push("727".to_string());
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "final-flash", "913");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 2, 3]);
        assert_eq!(winners, vec![0, 1, 1, 1]);
        assert_eq!(state.protected_ids[1], vec!["727".to_string()]);
    }

    #[test]
    fn batch_pochita() {
        let data = GameData::load();
        let holder = holder_by_effect(&data, "pochita-bite");
        let (mut game, mut state, _) = setup(&data, vec![(holder.clone(), Some(0), 3, false), (card(&data, "94"), Some(1), 4, false)], 7);
        let mut rng = || 0.5f64;
        let hid = holder.id_string();
        let mut t = tgt(0, "pochita-bite", &hid);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3]);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_protect_buff() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "6"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "protect-buff", "6");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 0]);
        assert_eq!(state.protected_ids[0], vec!["40".to_string()]);
    }

    #[test]
    fn batch_bakugou_dice() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "72921"), Some(0), 5, false), (card(&data, "94"), Some(1), 5, false)], 7);
        let mut s = seed_state;
        let mut rng = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        };
        let mut t = tgt(0, "bakugou-dice", "72921");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_odokawa() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-191215"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "odokawa-discard", "mal-191215");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 15]);
        assert_eq!(destroyed, vec![true, true, false]);
        assert_eq!(winners, vec![-1, -1, 1]);
        assert_eq!(money, vec![-12, 0]);
        assert!(game.results[0].slot_freed);
        assert!(game.results[1].slot_freed);
        assert!(!game.results[2].slot_freed);
        assert_eq!(game.results[0].moved_from, None);
        assert_eq!(game.results[1].moved_from, None);
    }
}

#[cfg(test)]
mod batch5_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: std::collections::HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    fn pend(state: &mut AbilityState, id: &str, effect: &str, mana: i64) {
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: std::collections::HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() });
    }

    #[test]
    fn batch_protect_choice() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "71"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "protect-choice", "71");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2]);
        assert_eq!(winners, vec![0, 0]);
        assert_eq!(state.protected_ids[0], vec!["40".to_string()]);
    }

    #[test]
    fn batch_move_up() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "89616"), Some(0), 3, false), (card(&data, "40"), Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "move-up-to-3-stars", "89616");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2]);
        assert_eq!(winners, vec![0, 0]);
        assert_eq!(game.results[1].moved_from, Some(1));
    }

    #[test]
    fn batch_discard_delete() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "mal-12300"), Some(0), 2, false), (card(&data, "94"), Some(1), 2, false)], 7);
        let mut rng = || 0.5f64;
        let mut t = tgt(0, "discard-delete-rival", "mal-12300");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (_stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![true, true]);
        assert_eq!(winners, vec![-1, -1]);
        assert_eq!(money, vec![-1, -1]);
    }

    #[test]
    fn batch_switch_team() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "13"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pend(&mut state, "13", "switch-team-self", 2);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![1, 1]);
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(game.slot_loss, [0, 0], "Sasuke libera su hueco sin perder hueco");
        assert_eq!(crate::state::slot_items_before(&game, 0, 2), 0);
        assert_eq!(crate::state::slot_items_before(&game, 1, 2), 1, "Sasuke va a la franja amarilla del rival");
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_send_last_won() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "724"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(0), 3, false), (card(&data, "727"), Some(1), 3, false)], 7);
        pend(&mut state, "724", "send-last-won", 0);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3, 3]);
        assert_eq!(winners, vec![0, 0, 1, 1]);
        assert_eq!(game.results[2].moved_from, Some(0));
        assert!(game.results[2].slot_freed);
        assert_eq!(game.slot_loss, [0, 0], "Usopp no pierde hueco");
        assert_eq!(crate::state::slot_items_before(&game, 0, 4), 2, "Usopp libera su hueco");
        assert_eq!(crate::state::slot_items_before(&game, 1, 4), 1, "la regalada no ocupa hueco rival");
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn batch_split_money() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-725"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[1].price = Some(3);
        game.results[2].price = Some(6);
        pend(&mut state, "mal-725", "split-money", 3);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 15]);
        assert_eq!(winners, vec![0, 0, 1]);
        assert_eq!(money, vec![-1, 1]);
        assert_eq!(game.mana, [0, 3]);
    }

    #[test]
    fn batch_explosion_both() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89361"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pend(&mut state, "89361", "explosion-both", 2);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(winners, vec![0, -1, 1]);
        assert_eq!(money, vec![-1, 0]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_transform_own() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-2455"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "62"), None, 3, false), (card(&data, "727"), None, 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        // Solo se intercambia con cartas ya pasadas por la subasta (sin repetir futuras).
        game.index = 3;
        game.results[3].winner = Some(1);
        game.results[3].price = Some(1);
        pend(&mut state, "mal-2455", "transform-own", 2);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["mal-2455", "62", "62", "727", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3, 3, 3]);
        assert_eq!(winners, vec![0, 0, -1, 1, 1]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_steal_one_star_men() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "172759"), Some(0), 2, false), (card(&data, "137080"), Some(0), 2, false), (card(&data, "73883"), Some(1), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pend(&mut state, "137080", "steal-one-star-men", 1);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 2, 3]);
        assert_eq!(winners, vec![0, 0, 0, 1]);
        assert!(game.results[2].stolen_makima);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_steal_one_star_men_declares_mana() {
        let data = GameData::load();
        let entry = card(&data, "137080");
        let ability = ability_for(&data, &entry, None).unwrap();
        assert_eq!(ability.mana, Some(1), "Control declara su maná explícito");
        assert!(ability.desc.contains("Cuesta 1 ◆"), "la ficha muestra el coste real: {}", ability.desc);
    }
}

#[cfg(test)]
mod batch6_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    #[test]
    fn batch_silence_rival() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-245"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false)], 7);
        pendp(&mut state, "mal-245", "silence-rival", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(money, vec![0, 0]);
        assert_eq!(state.silenced, [false, true]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_galaxy_joseph() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "6356"), Some(0), 2, false), (card(&data, "94"), Some(1), 4, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "727"), Some(1), 3, false)], 7);
        state.protected_ids[1].push("727".to_string());
        pendp(&mut state, "6356", "galaxy-impact", 2, vec![("damage", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3, 1, 3]);
        assert_eq!(winners, vec![0, 1, 1, 1]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_crush_madara() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "53901"), Some(0), 4, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "94"), Some(1), 5, false), (card(&data, "62"), Some(1), 3, false)], 7);
        game.mana = [5, 5];
        pendp(&mut state, "53901", "crush-below", 5, vec![("starsLimit", 3)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![4, 2, 5, 3]);
        assert_eq!(destroyed, vec![false, true, false, true]);
        assert_eq!(winners, vec![0, -1, 1, -1]);
        assert_eq!(money, vec![0, -2]);
        assert_eq!(game.mana, [0, 5]);
    }

    #[test]
    fn batch_saitama() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "73935"), Some(0), 5, false), (card(&data, "94"), Some(1), 3, false), (card(&data, "40"), Some(1), 5, false)], 7);
        game.results[1].price = Some(5);
        game.results[2].price = Some(1);
        pendp(&mut state, "73935", "saitama-punch", 3, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(winners, vec![0, -1, 1]);
        assert_eq!(money, vec![0, -5]);
        assert_eq!(game.mana, [0, 3]);
    }

    #[test]
    fn batch_delete_cheapest_fab() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false), (card(&data, "727"), Some(1), 3, false)], 7);
        game.results[1].price = Some(5);
        game.results[2].price = Some(2);
        pendp(&mut state, "40", "delete-cheapest-rival", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 1, -1]);
        assert_eq!(money, vec![0, -2]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_steal_mana() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "133676"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "133676", "steal-mana", 1, vec![("amount", 2)], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.mana, [2, 1]);
    }

    #[test]
    fn batch_peek_next_fab() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "40", "peek-next", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert!(state.peek_next[0]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_extend_slots() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "176754"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false)], 7);
        assert_eq!(game.max_items, 1);
        pendp(&mut state, "176754", "extend-slots", 0, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2]);
        assert_eq!(winners, vec![0, 0]);
        assert_eq!(game.max_items, 2);
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn batch_manual_dice_money() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-678"), Some(0), 2, false)], 7);
        pendp(&mut state, "mal-678", "manual-dice-money", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2]);
        assert_eq!(winners, vec![0]);
        assert_eq!(money, vec![2, 0]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn megumin_explosion_hits_untargetable() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "89361"), Some(0), 2, false), (card(&data, "90169"), Some(1), 2, false), (card(&data, "40"), Some(0), 2, false)], 7);
        pendp(&mut state, "89361", "explosion-both", 2, vec![("canHitUntargetable", 1)], "unlimited");
        let mut rng = || 0.0f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, winners, _money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(winners, vec![0, -1, 0]);
    }

    #[test]
    fn megumin_explosion_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "89361"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = || 0.0f64;
        pendp(&mut state, "89361", "explosion-both", 1, vec![("canHitUntargetable", 1)], "oncePerGame");
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        pendp(&mut state, "89361", "explosion-both", 1, vec![("canHitUntargetable", 1)], "oncePerGame");
        game.mana = [9, 3];
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "segunda activación en la misma partida debe rechazarse");
        assert!(second.unwrap_err().contains("Explosión"), "el motivo debe ser el límite, no el maná");
        assert_eq!(game.mana, [9, 3]);
        assert_eq!(game.results.iter().filter(|r| r.destroyed).count(), 1, "solo explota una vez");
    }

    #[test]
    fn megumi_invokes_random_1star() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "126635"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let candidates: Vec<CardData> = data.characters.iter().enumerate()
            .filter(|(pos, c)| crate::state::base_stars_for_index(&data, *pos) == 1 && ability_for(&data, c, None).is_some() && !already_summoned_or_owned(&game, &c.id_string()))
            .map(|(_, c)| c.clone())
            .collect();
        let k = candidates.iter().position(|c| {
            ability_for(&data, c, None).map(|a| !matches!(a.effect.as_str(), "dice-money" | "dice-stars" | "ally-random-buff" | "zerotwo-coin-kill")).unwrap_or(true)
        }).unwrap();
        let n = candidates.len();
        let mut calls = 0;
        let mut rng = || { calls += 1; (k as f64 + 0.5) / n as f64 };
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(calls, 1);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), candidates[k].id_string());
    }

    #[test]
    fn spike_refund_half_adds_mana() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "1"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(7);
        game.mana = [2, 3];
        game.max_mana = [3, 3];
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].price, Some(3));
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [4, 3]);
    }

    #[test]
    fn inosuke_drains_all_enemies() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "129130"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "62"), Some(1), 3, false), (card(&data, "94"), Some(1), 2, true), (card(&data, "17"), Some(1), 1, false)], 7);
        state.protected_ids[1].push("62".to_string());
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "727"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, destroyed, winners, _money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 5, 4, 1], "la protegida absorbe y da +2★");
        assert_eq!(destroyed, vec![false, false, false, false, true]);
        assert_eq!(winners, vec![0, 1, 1, 1, -1]);
        assert!(!game.results[3].shield);
        assert_eq!(game.invoked[1][0].stars, Some(1));
    }
}

#[cfg(test)]
mod batch7_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    fn ids(game: &Game) -> Vec<String> {
        game.openings.iter().map(|c| c.id_string()).collect()
    }

    #[test]
    fn batch_reroll_current() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), None, 2, false), (card(&data, "27"), Some(0), 2, false), (card(&data, "62"), None, 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "27", "reroll-current", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(ids(&game), vec!["62", "27", "62", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 2, 3, 3]);
        assert_eq!(winners, vec![-1, 0, -1, 1]);
        assert_eq!(game.bids[0], [1, 1]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_ulquiorra_peek() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), None, 2, false), (card(&data, "1081"), Some(0), 2, false), (card(&data, "62"), None, 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        state.ulquiorra_peek[0] = Some(0);
        pendp(&mut state, "1081", "ulquiorra-peek", 0, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(ids(&game), vec!["62", "1081", "62", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 2, 3, 3]);
        assert_eq!(winners, vec![-1, 0, -1, 1]);
        assert_eq!(game.bids[0], [1, 1]);
        assert_eq!(state.ulquiorra_peek[0], None);
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn batch_protect_all() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89363"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "89363", "protect-all-destroy-self", 1, vec![("shield", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(destroyed, vec![true, false, false]);
        assert_eq!(winners, vec![-1, 0, 1]);
        assert_eq!(money, vec![-1, 0]);
        assert_eq!(state.protected_ids[0], vec!["89363".to_string(), "40".to_string()]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_bankai_x2() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "5"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        for _ in 0..2 {
            pendp(&mut state, "5", "bankai", 1, vec![("extraMana", 0)], "unlimited");
            let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
            assert!(matches!(out, ActivationOutcome::Direct));
        }
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.results[0].bankai_uses, 2);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn bankai_once_per_round() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "5"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        pendp(&mut state, "5", "bankai", 1, vec![("extraMana", 0)], "oncePerRound");
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[0].bankai_uses, 1);
        pendp(&mut state, "5", "bankai", 1, vec![("extraMana", 0)], "oncePerRound");
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "segunda activación en la misma ronda debe rechazarse");
        assert_eq!(game.results[0].bankai_uses, 1);
        assert_eq!(game.mana, [2, 3]);
        // En la ronda siguiente el mismo pendiente vuelve a poder usarse.
        state.turn_round = 1;
        let third = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(third.is_ok(), "en otra ronda debe permitirse");
        assert_eq!(game.results[0].bankai_uses, 2);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_titan_form() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "46494"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "46494", "titan-form", 3, vec![("mult", 3)], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![6, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.mana, [0, 3]);
    }

    #[test]
    fn batch_retumbar() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40882"), Some(0), 2, false), (card(&data, "94"), Some(1), 1, false), (card(&data, "62"), Some(1), 3, false)], 7);
        pendp(&mut state, "40882", "retumbar", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 1, 2]);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(winners, vec![0, -1, 1]);
        assert_eq!(money, vec![0, -1]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_yumeko_roll() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121889"), Some(0), 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "121889", "yumeko-roll", 1, vec![("sides", 13), ("needed", 13), ("stars", 10)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert!(!game.results[0].shield);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_karasuma_drill() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-73881"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        pendp(&mut state, "mal-73881", "karasuma-drill", 3, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3, 3]);
        assert_eq!(winners, vec![0, 0, 1]);
        assert_eq!(game.invoked[0][0].star_delta, 1);
        assert_eq!(game.invoked[0][0].stars, Some(2));
        assert_eq!(game.mana, [0, 3]);
    }

    #[test]
    fn batch_nobara_sting() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "133700"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(4), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let t = Targeting { pid: 0, effect: "nobara-sting".into(), label: String::new(), desc: String::new(), source_id: Some("133700".into()), phase: None, params: std::collections::HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() };
        let mut rng = lcg(seed_state);
        let out = resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.invoked[1][0].stars, Some(2));
        assert!(!game.invoked[1][0].destroyed);
        assert_eq!(game.mana, [3, 3]);
    }
}

#[cfg(test)]
mod batch8_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    fn ids(game: &Game) -> Vec<String> {
        game.openings.iter().map(|c| c.id_string()).collect()
    }

    fn inv(data: &GameData, id: &str, stars: i64, destroyed: bool) -> InvokedCard {
        InvokedCard { flags: Default::default(), card: card(data, id), stars: Some(stars), star_delta: 0, bonus_points: 0, shield: false, destroyed, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 }
    }

    #[test]
    fn batch_delete_random() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "45627"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "94"), Some(1), 3, true)], 7);
        pendp(&mut state, "45627", "delete-random-rival", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(destroyed, vec![false, false, false]);
        assert_eq!(winners, vec![0, 1, 1]);
        assert_eq!(money, vec![0, 0]);
        assert!(!game.results[2].shield);
        assert!(!game.results[1].shield);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_pay5_invoke() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-123868"), Some(0), 2, false), (card(&data, "73883"), None, 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "mal-123868", "pay5-invoke-ally", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(winners, vec![0, -1, 1]);
        assert_eq!(money, vec![-5, 0]);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "73883");
        assert_eq!(game.invoked[0][0].stars, None);
        assert!(!game.invoked[0][0].destroyed);
        assert_eq!(game.mana, [1, 2]);
    }

    #[test]
    fn batch_expand_team_slot() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "127222"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "127222", "expand-team-slot", 2, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.team_bonus_slots, [1, 0]);
        assert!(game.results[0].bunny_form);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn mai_slot_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "127222"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        pendp(&mut state, "127222", "expand-team-slot", 2, vec![], "oncePerGame");
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.team_bonus_slots, [1, 0]);
        pendp(&mut state, "127222", "expand-team-slot", 2, vec![], "oncePerGame");
        game.mana = [9, 3];
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "segunda activación en la misma partida debe rechazarse");
        assert!(second.unwrap_err().contains("Pata de conejo"), "el motivo debe ser el límite, no el maná");
        assert_eq!(game.team_bonus_slots, [1, 0]);
        assert_eq!(game.mana, [9, 3]);
    }

    #[test]
    fn batch_invoke_pikachu() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-2473"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "mal-2473", "invoke-pikachu", 0, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "mal-3891");
        assert_eq!(game.invoked[0][0].stars, None);
        assert_eq!(game.mana, [4, 3]);
        assert_eq!(game.max_mana, [4, 3]);
    }

    #[test]
    fn batch_purge_invoked() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.invoked[1].push(inv(&data, "62", 3, false));
        game.invoked[1].push(inv(&data, "727", 3, true));
        pendp(&mut state, "40", "purge-invoked", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.invoked[1].len(), 1);
        assert_eq!(game.invoked[1][0].card.id_string(), "727");
        assert!(game.invoked[1][0].destroyed);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_invoke_puck() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "88572"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "88572", "invoke-puck", 1, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "mal-137541");
        assert_eq!(game.invoked[0][0].stars, None);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_invoke_sukuna() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "127212"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.invoked[0].push(inv(&data, "62", 3, false));
        game.invoked[1].push(inv(&data, "727", 3, false));
        game.invoked[1].push(inv(&data, "40", 3, true));
        pendp(&mut state, "127212", "invoke-sukuna", 2, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.invoked[0].len(), 2);
        assert_eq!(game.invoked[0][1].card.id_string(), "mal-175198");
        assert!(game.invoked[1].is_empty());
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_transform_five() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "672"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "672", "transform-five", 2, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(ids(&game), vec!["mal-76348", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
        assert_eq!(winners, vec![0, 1]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(state.pending[0].len(), 1);
        assert_eq!(state.pending[0][0].id, "mal-76348");
        assert_eq!(state.pending[0][0].effect, "beerus-hakai");
    }

    #[test]
    fn batch_chrollo_copy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "58"), Some(0), 2, false), (card(&data, "mal-245"), Some(1), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        pendp(&mut state, "58", "chrollo-copy", 0, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut t = match out { ActivationOutcome::NeedsTargeting(t) => t, other => panic!("expected NeedsTargeting, got {:?}", matches!(other, ActivationOutcome::Direct)) };
        let resolved = resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
        assert!(matches!(resolved, ResolveOutcome::Done));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(winners, vec![0, 1, 1]);
        assert_eq!(state.silenced, [false, true]);
        assert_eq!(game.mana, [3, 3]);
        assert!(has_used_once(&game.results[0], "chrollo-copy"));
    }
}

#[cfg(test)]
mod batch9_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    #[test]
    fn batch_ulquiorra_auto() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "1081"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.ulquiorra_peek, [Some(1), None]);
    }

    #[test]
    fn batch_todoroki_coin_tails() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89220"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(game.max_mana, [4, 3]);
    }

    #[test]
    fn batch_refund_on_win() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-226939"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.refund_next, [50, 0]);
    }

    #[test]
    fn batch_infinite_next() {
        let mut data = GameData::load();
        if let Some(a) = data.abilities.get_mut("127691") {
            a.effect = "infinite-next".to_string();
            a.params = None;
        }
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "127691"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.active_infinite, [true, false]);
    }

    #[test]
    fn batch_double_points_next() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.active_double, [true, false]);
    }

    #[test]
    fn batch_negate_arm() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-3331"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.negate_armed, [true, false]);
    }

    #[test]
    fn batch_negate_voids() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        state.negate_armed = [false, true];
        let mut rng = lcg(seed_state);
        assert!(!apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.active_double, [false, false]);
        assert_eq!(state.negate_armed, [false, false]);
    }

    #[test]
    fn batch_dice_points() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "17"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 3]);
        assert_eq!(game.results[0].burn_turns, 3);
    }

    #[test]
    fn batch_dice_money() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "30"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.money_bonus, [6, 0]);
    }

    #[test]
    fn batch_steal_5_euros() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "723"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(1);
        game.results[1].price = Some(3);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.money_bonus, [5, -5]);
    }
}

#[cfg(test)]
mod batch10_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn ids(game: &Game) -> Vec<String> {
        game.openings.iter().map(|c| c.id_string()).collect()
    }

    #[test]
    fn batch_protect_most_expensive() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40881"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(1);
        game.results[1].price = Some(5);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.protected_ids[0], vec!["40".to_string()]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(winners, vec![0, 0, 1]);
    }

    #[test]
    fn batch_summon_next_meruem() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-14313"), Some(0), 2, false), (card(&data, "94"), None, 3, false), (card(&data, "23277"), None, 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(ids(&game), vec!["mal-14313".to_string(), "23277".to_string(), "94".to_string()]);
    }

    #[test]
    fn batch_protect_random_ally() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-7"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "62"), Some(0), 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.protected_ids[0], vec!["62".to_string()]);
    }

    #[test]
    fn batch_refund_half_self() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "35252"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(4);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].price, Some(0));
    }

    #[test]
    fn batch_double_money() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-29"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(3);
        game.results[1].price = Some(2);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.money_bonus, [17, 0]);
    }

    #[test]
    fn batch_ichigo_mana_drain() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "124382"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.mana, [3, 2]);
        assert!(has_used_once(&game.results[0], "ichigo-mana-drain"));
    }

    #[test]
    fn batch_irina_steal_max() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "73883"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.max_mana, [4, 2]);
        assert_eq!(game.mana, [3, 2]);
    }

    #[test]
    fn batch_ally_random_buff() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-138197"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "62"), Some(0), 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 5, 3]);
    }

    #[test]
    fn batch_invoke_pochita() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "130102"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "170266");
        assert!(game.invoked[1].is_empty());
    }

    #[test]
    fn batch_summon_miyuki() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "120649"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(1);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(game.invoked[0].is_empty());
        assert_eq!(game.invoked[1].len(), 1);
        assert_eq!(game.invoked[1][0].card.id_string(), "121101");
    }
}

#[cfg(test)]
mod batch11_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn inv(data: &GameData, id: &str, stars: i64) -> InvokedCard {
        InvokedCard { flags: Default::default(), card: card(data, id), stars: Some(stars), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 }
    }

    #[test]
    fn batch_team_plus_one() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "126824"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 3, 3]);
        assert_eq!(winners, vec![0, 0, 1]);
    }

    #[test]
    fn batch_satan_gold() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "9377"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.money_bonus, [10, 0]);
    }

    #[test]
    fn batch_max_mana_up_kurisu() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "34470"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.max_mana, [6, 3]);
        assert_eq!(game.mana, [6, 3]);
    }

    #[test]
    fn batch_max_mana_up_hitori() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "257562"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.mana, [4, 3]);
        assert_eq!(game.money_bonus, [1, 0]);
    }

    #[test]
    fn batch_kamusari_shield() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "727"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[0].shield);
        assert_eq!(state.pending[0].len(), 1);
        assert_eq!(state.pending[0][0].effect, "kamusari");
    }

    #[test]
    fn batch_guts_shield() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "422"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[0].shield);
        assert!(state.pending[0].is_empty());
    }

    #[test]
    fn batch_active_double() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        state.active_double[0] = true;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[0].double_points);
        assert_eq!(game.results[0].double_mult, Some(2));
        assert_eq!(state.protected_ids[0], vec!["40".to_string()]);
        assert!(state.active_double[0]);
    }

    #[test]
    fn batch_bonus_next() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "94"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false)], 7);
        state.bonus_next[0] = 3;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.results[0].bonus_points, 3);
        assert_eq!(state.bonus_next[0], 0);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
    }

    #[test]
    fn batch_grant_ai() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "172759"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 3]);
    }

    #[test]
    fn batch_sukuna_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-175198"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.invoked[0].push(inv(&data, "62", 2));
        game.invoked[1].push(inv(&data, "727", 3));
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "62");
        assert!(game.invoked[1].is_empty());
    }

    #[test]
    fn batch_zenitsu() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "129131"), Some(0), 2, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 2, false)], 7);
        game.results[0].price = Some(1);
        game.results[1].price = Some(5);
        game.results[2].price = Some(1);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![7, 3, 2]);
        assert_eq!(game.results[0].flags.get("zenitsuGranted"), Some(&1));
    }

    #[test]
    fn batch_chika() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121103"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 3]);
    }
}

#[cfg(test)]
mod batch12_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    #[test]
    fn batch_invoke_quints() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-159332"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let ids: Vec<String> = game.invoked[0].iter().map(|i| i.card.id_string()).collect();
        assert_eq!(ids, vec!["126375", "126373"]);
        assert!(game.invoked[1].is_empty());
    }

    #[test]
    fn batch_todoroki_heads() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89220"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 8);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 3]);
        assert_eq!(game.max_mana, [3, 3]);
    }

    #[test]
    fn batch_yumeko_13() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121889"), Some(0), 3, false), (card(&data, "94"), Some(1), 3, false)], 30);
        pendp(&mut state, "121889", "yumeko-roll", 1, vec![("sides", 13), ("needed", 13), ("stars", 10)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![13, 3]);
        assert!(game.results[0].shield);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_bakugou_aoe() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "88892"), Some(0), 2, false), (card(&data, "94"), Some(1), 4, false), (card(&data, "40"), Some(1), 3, false)], 7);
        game.mana = [5, 5];
        state.protected_ids[1].push("40".to_string());
        pendp(&mut state, "88892", "bakugou-dice", 4, vec![("sides", 2), ("aoe", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 5], "la protegida absorbe y da +2★");
        assert_eq!(game.mana, [1, 5]);
    }

    #[test]
    fn batch_bakugou_aoe_follows_param() {
        let data = GameData::load();
        // aoe: 1 en una carta que no es 88892 -> daño en área sin targeting.
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "72921"), Some(0), 5, false), (card(&data, "94"), Some(1), 5, false)], 7);
        game.mana = [5, 5];
        pendp(&mut state, "72921", "bakugou-dice", 2, vec![("sides", 6), ("aoe", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct), "con aoe debe resolver en área");

        // 88892 sin aoe -> daño dirigido (pide objetivo).
        let (mut game2, mut state2, seed2) = setup(&data, vec![(card(&data, "88892"), Some(0), 2, false), (card(&data, "94"), Some(1), 4, false)], 7);
        game2.mana = [5, 5];
        pendp(&mut state2, "88892", "bakugou-dice", 4, vec![("sides", 2)], "unlimited");
        let mut rng2 = lcg(seed2);
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        assert!(matches!(out2, ActivationOutcome::NeedsTargeting(_)), "sin aoe debe pedir objetivo");
    }

    #[test]
    fn batch_galaxy_garp() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-8064"), Some(0), 3, false), (card(&data, "94"), Some(1), 4, false), (card(&data, "40"), Some(1), 3, false)], 7);
        game.mana = [5, 5];
        state.protected_ids[1].push("40".to_string());
        pendp(&mut state, "mal-8064", "galaxy-impact", 5, vec![("damage", 3)], "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 1, 5], "la protegida absorbe y da +2★");
        assert_eq!(game.mana, [0, 5]);
    }

    #[test]
    fn batch_crush_griffith() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "424"), Some(0), 5, false), (card(&data, "40"), Some(1), 3, false), (card(&data, "94"), Some(1), 5, false), (card(&data, "62"), Some(1), 4, false)], 7);
        game.mana = [5, 5];
        pendp(&mut state, "424", "crush-below", 4, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, _w, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true, false, true]);
        assert_eq!(money, vec![0, -2]);
        assert_eq!(game.mana, [1, 5]);
    }

    #[test]
    fn batch_crush_tatsumaki() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "81929"), Some(0), 3, false), (card(&data, "40"), Some(1), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.mana = [5, 5];
        pendp(&mut state, "81929", "crush-below", 5, vec![("starsLimit", 2)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (_stars, destroyed, _w, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true, false]);
        assert_eq!(money, vec![0, -1]);
        assert_eq!(game.mana, [0, 5]);
    }

    #[test]
    fn batch_panda_auto() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-164476"), Some(0), 3, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        let (_s, _d, winners, _m) = snap(&data, &game);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_quint_auto() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "126372"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        let (_s, _d, winners, _m) = snap(&data, &game);
        assert_eq!(winners, vec![0, 1]);
    }
}

#[cfg(test)]
mod batch13_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    #[test]
    fn batch_income_per_round() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "94"), Some(1), 3, false), (card(&data, "89362"), Some(0), 2, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [2, 0]);
    }

    #[test]
    fn batch_rent_per_round() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "128106"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[1].price = Some(3);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [1, -1]);
    }

    #[test]
    fn batch_jinwoo_point() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-174185"), Some(0), 4, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
        assert!(game.results[0].shield);
    }

    #[test]
    fn batch_senku_round() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "124142"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana, [4, 3]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.money_bonus, [-2, 0]);
    }

    #[test]
    fn batch_puck_regen() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "125886"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.mana = [1, 3];
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        // Miko rellena al máximo, no solo +1.
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn batch_exodia_pair() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-1375"), Some(0), 2, false), (card(&data, "40"), Some(0), 1, false), (card(&data, "727"), Some(0), 1, false), (card(&data, "94"), Some(1), 3, false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 3, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 1, 1, 3]);
        assert_eq!(game.results[0].flags.get("exodiaDone").copied(), Some(1));
    }

    #[test]
    fn batch_leftover_points() {
        let data = GameData::load();
        let (mut game, mut _state, _seed_state) = setup(&data, vec![(card(&data, "136837"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.results[0].price = Some(3);
        game.results[1].price = Some(2);
        assert_eq!(points_for_player(&data, &mut game, 0), 19);
    }

    #[test]
    fn batch_comeback_points() {
        let data = GameData::load();
        let (mut game, mut _state, _seed_state) = setup(&data, vec![(card(&data, "123212"), Some(0), 1, false), (card(&data, "94"), Some(1), 5, false)], 7);
        assert_eq!(points_for_player(&data, &mut game, 0), 4);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 5]);
    }

    #[test]
    fn batch_asuka_points() {
        let data = GameData::load();
        let (mut game, mut _state, _seed_state) = setup(&data, vec![(card(&data, "94"), Some(0), 2, false), (card(&data, "40"), Some(0), 2, false), (card(&data, "62"), Some(1), 3, false)], 7);
        game.results[0].price = Some(10);
        game.results[1].price = Some(3);
        game.results[2].price = Some(5);
        assert_eq!(points_for_player(&data, &mut game, 0), 16);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![14, 2, 3]);
    }

    #[test]
    fn batch_delete_cheapest_auto() {
        let mut data = GameData::load();
        {
            let mut ab = data.abilities.get("40").unwrap().clone();
            ab.effect = "delete-cheapest-rival".to_string();
            ab.params = None;
            data.abilities.insert("40".to_string(), ab);
        }
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), 2, false), (card(&data, "94"), Some(1), 3, false), (card(&data, "727"), Some(1), 3, false)], 7);
        game.results[1].price = Some(5);
        game.results[2].price = Some(2);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (_s, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 1, -1]);
        assert_eq!(money, vec![0, -2]);
    }
}

#[cfg(test)]
mod batch14_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    #[test]
    fn batch_naruto_own() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "17"), Some(0), None, false), (card(&data, "mal-145"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![10, 2, 3]);
    }

    #[test]
    fn batch_naruto_other() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "40"), Some(0), None, false), (card(&data, "17"), Some(0), None, false), (card(&data, "mal-145"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 10, 2, 3]);
    }

    #[test]
    fn batch_combo_megumi_no_bonus() {
        // Ni Megumi ni Aki conservan combo-five (lote 68): sin bonus de combo.
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "126635"), Some(0), None, false), (card(&data, "137081"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 4, 3]);
    }

    #[test]
    fn batch_combo_other() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "40"), Some(0), None, false), (card(&data, "137081"), Some(0), None, false), (card(&data, "126635"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 4, 4, 3]);
    }

    #[test]
    fn batch_sanji_double_destroyed() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "305"), None, None, false), (card(&data, "94"), Some(0), Some(3), false), (card(&data, "40"), Some(1), Some(3), false)], 7);
        game.results[0].destroyed = true;
        game.results[0].destroyed_owner = Some(0);
        game.results[0].double_points = true;
        let (stars, destroyed, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 3, 3]);
        assert_eq!(destroyed, vec![true, false, false]);
        assert_eq!(winners, vec![-1, 0, 1]);
    }

    #[test]
    fn batch_copied_sakura_absent() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("conditional-double-sakura".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
    }

    #[test]
    fn batch_copied_combo_absent() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("combo-five".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
    }

    #[test]
    fn batch_copied_combo_present() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "137081"), Some(0), None, false), (card(&data, "126635"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("combo-five".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![8, 4, 4, 3]);
    }

    #[test]
    fn batch_copied_mihawk_absent() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("conditional-double-mihawk".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
    }

    #[test]
    fn batch_copied_plus1_with_kurapika() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "28"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("conditional-plus1-no-kurapika".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
    }

    #[test]
    fn batch_team_plus_sanji() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "126824"), Some(0), Some(2), false), (card(&data, "305"), Some(0), Some(5), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 6, 3]);
    }

    #[test]
    fn batch_marco_add_negative() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "mal-9323"), Some(0), Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let entry = game.openings[0].clone();
        let mut r = game.results[0].clone();
        add_card_stars(&data, &game, &entry, 0, &mut r, -1);
        assert_eq!(r.stars, Some(3));
        assert_eq!(card_stars(&data, &game, &entry, 0, &mut r), 3);
    }
}

#[cfg(test)]
mod batch15_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    fn ids(game: &Game) -> Vec<String> {
        game.openings.iter().map(|c| c.id_string()).collect()
    }

    #[test]
    fn batch_coin_steal_heads() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "148740"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 8);
        pendp(&mut state, "148740", "coin-steal-money", 1, vec![("amount", 5), ("loseAmount", 2)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(out, Ok(ActivationOutcome::Direct)));
        assert_eq!(game.money_bonus, [5, 0]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_coin_steal_tails() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "148740"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "148740", "coin-steal-money", 1, vec![("amount", 5), ("loseAmount", 2)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(out, Ok(ActivationOutcome::Direct)));
        assert_eq!(game.money_bonus, [-2, 0]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_coin_toss_delete() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 8);
        pendp(&mut state, "40", "coin-toss", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        let mut t = match out {
            Ok(ActivationOutcome::NeedsTargeting(t)) => t,
            _ => panic!("se esperaba NeedsTargeting coin-delete"),
        };
        assert_eq!(t.effect, "coin-delete");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (_stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true]);
        assert_eq!(winners, vec![0, -1]);
        assert_eq!(money, vec![0, -1]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_stark_shield_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "184313"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[0].shield);
        assert_eq!(state.pending[0].len(), 1);
        assert_eq!(state.pending[0][0].effect, "bakugou-dice");
        assert_eq!(state.pending[0][0].id, "184313");
    }

    #[test]
    fn batch_darkness_shield_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89363"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(!game.results[0].shield);
        assert_eq!(state.pending[0].len(), 1);
        assert_eq!(state.pending[0][0].effect, "self-taunt");
    }

    #[test]
    fn batch_invoke_same_anime() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-138312"), Some(0), Some(2), false), (card(&data, "136844"), None, Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "136844");
        assert!(game.invoked[1].is_empty());
    }

    #[test]
    fn batch_invoke_random() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "62"), None, Some(3), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "mal-144582"), Some(0), Some(2), false)], 7);
        game.index = 2;
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 2, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "62");
    }

    #[test]
    fn batch_delete_random_auto() {
        let mut data = GameData::load();
        if let Some(a) = data.abilities.get_mut("40") {
            a.effect = "delete-random-rival".to_string();
            a.params = None;
        }
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(2), false), (card(&data, "727"), Some(1), Some(3), true)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, destroyed, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(destroyed, vec![false, false, false]);
        assert!(!game.results[2].shield);
    }

    #[test]
    fn batch_transform_own_auto() {
        let mut data = GameData::load();
        if let Some(a) = data.abilities.get_mut("40") {
            a.effect = "transform-own".to_string();
            a.params = None;
        }
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "62"), Some(0), Some(2), false), (card(&data, "727"), Some(0), Some(2), false), (card(&data, "94"), None, Some(3), false)], 9);
        game.index = 4;
        state.protected_ids[0].push("62".to_string());
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(ids(&game), vec!["40", "62", "94", "94"]);
    }

    #[test]
    fn batch_zoro_mihawk() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "62"), Some(0), None, false), (card(&data, "mal-2064"), Some(1), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![10, 2, 3]);
    }

    #[test]
    fn batch_meruem_komugi() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "23277"), Some(0), None, false), (card(&data, "mal-14313"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 1, 3]);
    }

    #[test]
    fn batch_kurapika_chrollo() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "28"), Some(0), None, false), (card(&data, "58"), Some(1), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![10, 4, 3]);
    }

    #[test]
    fn batch_sanji_copied() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "94"), Some(0), Some(3), false), (card(&data, "40"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("dynamic-stars-sanji".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![6, 3, 3]);
    }
}

#[cfg(test)]
mod batch16_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
                let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    #[test]
    fn batch_coin_toss_auto_heads() {
        let mut data = GameData::load();
        data.abilities.get_mut("40").unwrap().effect = "coin-toss".to_string();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 8);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let mut t = state.auto_targeting.take().expect("coin-delete targeting");
        assert_eq!(t.effect, "coin-delete");
        assert_eq!(game.money_bonus, [0, 0]);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3]);
        assert_eq!(destroyed, vec![false, true]);
        assert_eq!(winners, vec![0, -1]);
        assert_eq!(money, vec![0, -1]);
    }

    #[test]
    fn batch_coin_toss_auto_tails() {
        let mut data = GameData::load();
        data.abilities.get_mut("40").unwrap().effect = "coin-toss".to_string();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(state.auto_targeting.is_none(), "cruz no abre targeting");
        assert_eq!(game.money_bonus, [0, 0], "cruz no drena el dinero");
    }

    #[test]
    fn batch_copied_live_zenitsu() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "129131"), Some(1), Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].price = Some(5);
        game.results[0].copied_passive = Some("zenitsu-bonus".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![10, 3, 3]);
    }

    #[test]
    fn batch_copied_live_ai() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "172759"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(5), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("ai-per-incorporation".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![7, 2, 5, 3]);
    }

    #[test]
    fn batch_copied_live_mikey() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "40"), None, Some(2), false), (card(&data, "62"), None, Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].destroyed = true;
        game.results[1].destroyed_owner = Some(0);
        game.results[2].destroyed = true;
        game.results[2].destroyed_owner = Some(1);
        game.results[0].copied_passive = Some("mikey-vengeance".to_string());
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![7, 2, 3, 3]);
    }

    #[test]
    fn batch_income_copied() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("income-per-round-end".to_string());
        let mut m = std::collections::HashMap::new();
        m.insert("euros".to_string(), 2);
        game.results[0].copied_params = Some(m);
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [2, 0]);
    }

    #[test]
    fn batch_rent_copied() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].price = Some(3);
        game.results[0].copied_passive = Some("rent-per-round".to_string());
        let mut m = std::collections::HashMap::new();
        m.insert("amount".to_string(), 2);
        game.results[0].copied_params = Some(m);
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [2, -2]);
    }

    #[test]
    fn batch_jinwoo_copied() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), Some(4), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("point-per-round-end".to_string());
        let mut m = std::collections::HashMap::new();
        m.insert("points".to_string(), 2);
        game.results[0].copied_params = Some(m);
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![6, 3]);
        assert!(game.results[0].shield);
        assert_eq!(game.results[0].flags.get("shieldEver").copied(), Some(1));
    }

    #[test]
    fn batch_puck_invoked() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "mal-137541"), stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.mana[0] = 1;
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn batch_peek_next_auto() {
        let mut data = GameData::load();
        data.abilities.get_mut("40").unwrap().effect = "peek-next".to_string();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(state.peek_next[0]);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert!(!state.peek_next[0]);
    }

    #[test]
    fn batch_bakugou_no_shield_buy() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "88892"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(!game.results[0].shield);
        assert_eq!(state.pending[0].len(), 1);
        assert_eq!(state.pending[0][0].effect, "bakugou-dice");
    }
}

#[cfg(test)]
mod batch17_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
                let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    #[test]
    fn batch_invoke_zerotwo_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-155678"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 8);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "124381");
        assert!(game.invoked[1].is_empty());
        let (stars, destroyed, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3]);
        // Sin dado: la primera entrada de Zero Two elimina una carta al azar (aquí Hiro).
        assert_eq!(destroyed, vec![true, false, false]);
        assert_eq!(winners, vec![-1, 0, 1]);
    }

    #[test]
    fn batch_exodia_copied() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(1), false), (card(&data, "727"), Some(0), Some(1), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("exodia-pair".to_string());
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 3, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 1, 1, 3]);
        assert_eq!(game.results[0].flags.get("exodiaDone").copied(), Some(1));
    }

    #[test]
    fn batch_puck_won_and_invoked() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "125886"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "mal-137541"), stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.mana[0] = 1;
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.results[0].flags.get("puckRegenTurn").copied(), Some(0));
    }

    #[test]
    fn batch_copied_live_zenitsu_custom() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "129131"), Some(1), Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("zenitsu-bonus".to_string());
        let mut m = std::collections::HashMap::new();
        m.insert("points".to_string(), 1);
        game.results[0].copied_params = Some(m);
        game.results[1].price = Some(5);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![6, 3, 3]);
    }

    #[test]
    fn batch_copied_live_mikey_custom() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "85"), Some(0), None, false), (card(&data, "40"), None, Some(2), false), (card(&data, "62"), None, Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("mikey-vengeance".to_string());
        let mut m = std::collections::HashMap::new();
        m.insert("maxBonus".to_string(), 1);
        m.insert("perDestroyed".to_string(), 2);
        game.results[0].copied_params = Some(m);
        game.results[1].destroyed = true;
        game.results[1].destroyed_owner = Some(0);
        game.results[2].destroyed = true;
        game.results[2].destroyed_owner = Some(1);
        let (stars, destroyed, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![6, 2, 3, 3]);
        assert_eq!(destroyed, vec![false, true, true, false]);
        assert_eq!(winners, vec![0, -1, -1, 1]);
    }

    #[test]
    fn batch_saiyan_hook() {
        let data = GameData::load();
        let (mut game, _state, _seed) = setup(&data, vec![(card(&data, "246"), Some(0), Some(2), false), (card(&data, "145341"), Some(1), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "62"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.5;
        clear_won_result(&data, &mut game, 2, &mut rng);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![12, 4, 2, 2, 3]);
        assert_eq!(game.results[0].flags.get("saiyanGranted").copied(), Some(1));
        assert_eq!(game.results[1].flags.get("mikeyGranted").copied(), Some(1));
        clear_won_result(&data, &mut game, 3, &mut rng);
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![12, 6, 2, 2, 3]);
        assert_eq!(destroyed, vec![false, false, true, true, false]);
        assert_eq!(winners, vec![0, 1, -1, -1, 1]);
        assert_eq!(money, vec![-2, 0]);
        assert_eq!(game.results[1].flags.get("mikeyGranted").copied(), Some(2));
        assert_eq!(game.results[0].flags.get("saiyanGranted").copied(), Some(1));
    }

    #[test]
    fn batch_shikamaru_block_low() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "2007"), Some(1), Some(2), false), (card(&data, "mal-245"), Some(0), Some(2), false)], 7);
        pendp(&mut state, "mal-245", "silence-rival", 2, vec![], "unlimited");
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(out.is_err());
        assert_eq!(game.mana, [3, 3]);
        assert!(!state.silenced[1]);
    }

    #[test]
    fn batch_shikamaru_allow_high() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "2007"), Some(1), Some(2), false), (card(&data, "mal-245"), Some(0), Some(3), false)], 7);
        pendp(&mut state, "mal-245", "silence-rival", 2, vec![], "unlimited");
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(out, Ok(ActivationOutcome::Direct)));
        assert!(state.silenced[1]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_rival_even_bid() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "14"), Some(1), Some(2), false), (card(&data, "40"), Some(0), Some(2), false)], 7);
        assert!(rival_even_restricted(&data, &game, 0));
        assert!(!rival_even_restricted(&data, &game, 1));
        assert_eq!(even_bid_for(&data, &game, 0, 3, 20), 4);
        assert_eq!(even_bid_for(&data, &game, 0, 1, 20), 2);
        assert_eq!(even_bid_for(&data, &game, 0, 7, 20), 8);
        assert_eq!(even_bid_for(&data, &game, 0, 19, 20), 20);
        assert_eq!(even_bid_for(&data, &game, 0, 25, 20), 20);
        assert_eq!(even_bid_for(&data, &game, 0, 3, 9), 4);
    }

    #[test]
    fn batch_stark_dice_manual() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "184313"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        pendp(&mut state, "184313", "bakugou-dice", 3, vec![("sides", 6), ("shield", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut t = match out { ActivationOutcome::NeedsTargeting(t) => t, _ => panic!("se esperaba targeting") };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(destroyed, vec![false, true]);
        assert_eq!(stars, vec![2, 5]);
        assert_eq!(winners, vec![0, -1]);
        assert_eq!(money, vec![0, -1]);
        assert_eq!(game.mana, [0, 3]);
    }
}

#[cfg(test)]
mod batch18_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        state.pending[0].push(PendingAbility {
            id: id.to_string(),
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            mana: Some(mana),
            params: params.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            limit: limit.to_string(),
            trigger: "manual".to_string(),
        });
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn params_map(pairs: Vec<(&str, i64)>) -> std::collections::HashMap<String, i64> {
        pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }

    #[test]
    fn batch_invoke_zerotwo_copy() {
        // Copiar una habilidad auto de invocación (invoke-zerotwo) ya no vale.
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "mal-155678"), Some(1), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        let mut t = Targeting { pid: 0, effect: "copy-ability".to_string(), label: "Copia".to_string(), desc: String::new(), source_id: None, phase: None, params: std::collections::HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() };
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).is_err());
        assert!(game.invoked[0].is_empty());
        assert_eq!(game.results[2].destroyed, false);
    }

    #[test]
    fn batch_senku_copied() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("senku-mana-round".to_string());
        game.results[0].copied_params = Some(params_map(vec![("amount", 2), ("cost", 1)]));
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.max_mana, [5, 3]);
        assert_eq!(game.mana, [5, 3]);
        assert_eq!(game.money_bonus, [-1, 0]);
    }

    #[test]
    fn batch_puck_token_double() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "125886"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.mana = [1, 3];
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.results[0].flags.get("puckRegenTurn").copied(), Some(0));
    }

    #[test]
    fn batch_jinwoo_copied_default() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(4), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("point-per-round-end".to_string());
        game.results[0].copied_params = Some(std::collections::HashMap::new());
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![5, 3]);
        assert!(game.results[0].shield);
        assert_eq!(game.results[0].flags.get("shieldEver").copied(), Some(1));
    }

    #[test]
    fn batch_exodia_copied_custom() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(1), false), (card(&data, "727"), Some(0), Some(1), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("exodia-pair".to_string());
        game.results[0].copied_params = Some(params_map(vec![("stars", 3)]));
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 3, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        let (stars, _, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![5, 1, 1, 3]);
        assert_eq!(game.results[0].flags.get("exodiaDone").copied(), Some(1));
    }

    #[test]
    fn batch_shikamaru_invoked_block() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "mal-245"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "2007"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        pendp(&mut state, "mal-245", "silence-rival", 2, vec![], "unlimited");
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(out.is_err());
        assert_eq!(game.mana, [3, 3]);
        assert!(!state.silenced[1]);
    }

    #[test]
    fn batch_income_copied_default() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("income-per-round-end".to_string());
        game.results[0].copied_params = Some(std::collections::HashMap::new());
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [1, 0]);
    }

    #[test]
    fn batch_rent_copied_zero() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].copied_passive = Some("rent-per-round".to_string());
        game.results[0].copied_params = Some(params_map(vec![("amount", 2)]));
        game.results[1].price = Some(3);
        game.money_bonus = [0, -17];
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.money_bonus, [0, -17]);
    }
}

#[cfg(test)]
mod full_game_tests {
    use super::*;
    use crate::state::*;

    #[test]
    fn seeded_full_game_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().take(40).cloned().collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(12), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        let mut state = AbilityState::new();
        let mut stuck = 0usize;
        let mut steps = 0;
        while !auction_over(&game) && steps < 500 {
            steps += 1;
            let idx = game.index;
            if idx >= game.openings.len() {
                break;
            }
            let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
            game.bids[idx] = [b0, b1];
            state.turn_round = idx as i64;
            if b0 == b1 {
                mark_unsold(&mut game, idx);
                on_round_resolved(&data, &mut game, &mut state, idx, &mut rng);
                end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
            } else {
                let w = if b0 > b1 { 0 } else { 1 };
                if record_winner(&mut game, w, idx, false) {
                    on_round_resolved(&data, &mut game, &mut state, idx, &mut rng);
                    end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
                    state.turn_active = w;
                    let mut guard = 0usize;
                    while !state.pending[w].is_empty() && guard < 40 {
                        guard += 1;
                        let before_len = state.pending[w].len();
                        match activate_manual_ability(&data, &mut game, &mut state, w, 0, &mut rng) {
                            Ok(ActivationOutcome::NeedsTargeting(mut t)) => {
                                let mut resolved = false;
                                for i in 0..game.openings.len() {
                                    if matches!(resolve_target(&data, &mut game, &mut state, &mut t, i, &mut rng), Ok(ResolveOutcome::Done)) {
                                        resolved = true;
                                        break;
                                    }
                                }
                                if !resolved {
                                    for j in 0..game.invoked[1 - w].len() {
                                        if matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, j, &mut rng), Ok(ResolveOutcome::Done)) {
                                            resolved = true;
                                            break;
                                        }
                                    }
                                }
                                if !resolved {
                                    stuck += 1;
                                }
                            }
                            Ok(ActivationOutcome::Direct) => {}
                            Err(_) => {
                                if state.pending[w].len() >= before_len && !state.pending[w].is_empty() {
                                    state.pending[w].remove(0);
                                }
                            }
                        }
                        if state.pending[w].len() >= before_len && !state.pending[w].is_empty() {
                            state.pending[w].remove(0);
                        }
                    }
                } else {
                    mark_unsold(&mut game, idx);
                    on_round_resolved(&data, &mut game, &mut state, idx, &mut rng);
                    end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
                }
            }
            if auction_over(&game) {
                game.finished = true;
                break;
            }
            if idx + 1 < game.openings.len() {
                game.index = idx + 1;
            } else {
                break;
            }
        }
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, -1, 0, -1, 0, 0, 0, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 4);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 12);
        let pts = (points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1));
        assert_eq!(pts, (33, 15));
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["89334", "127222", "27", "89616", "80", "417", "89361", "71", "127691", "40882", "137079", "127212"]);
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() {
                break;
            }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(&data, &game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
        }
        assert_eq!(stars, vec![3, 6, 8, 4, 5, 5, 4, 5, 5, 5, 5, 5]);
        assert_eq!(destroyed, vec![false; 12]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 6);
        assert!(game.invoked[0].is_empty());
        assert!(game.invoked[1].is_empty());
        assert_eq!(state.protected_ids, vec![vec!["27".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }
}

#[cfg(test)]
// Espejo del bucle de targeting de tests/gen-full-game.js: intenta resolver el
// objetivo pendiente contra huecos y luego invocadas, continuando con el nuevo
// targeting si una resolución abre otro (p. ej. la copia de Kise).
fn resolve_open_targeting(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    rng: &mut dyn FnMut() -> f64,
    w: usize,
    first: Targeting,
) -> Option<Targeting> {
    let mut current = Some(first);
    for i in 0..game.openings.len() {
        let Some(mut t) = current.take() else { break };
        match resolve_target(data, game, state, &mut t, i, rng) {
            Ok(ResolveOutcome::Done) => current = state.auto_targeting.take(),
            _ => current = Some(t),
        }
    }
    if current.is_some() {
        for j in 0..game.invoked[1 - w].len() {
            let Some(t) = current.take() else { break };
            match resolve_invoked_target(data, game, state, &t, j, rng) {
                Ok(ResolveOutcome::Done) => current = state.auto_targeting.take(),
                _ => current = Some(t),
            }
        }
    }
    current
}

#[cfg(test)]
mod full_game_seeds_tests {
    use super::*;
    use crate::state::*;

    fn run_full_game(data: &GameData, catalog: &[CardData], seed_val: u64, count: usize) -> (Game, AbilityState, usize) {
        run_full_game_opts(data, catalog, seed_val, GameOptions { count: Some(count), ..Default::default() })
    }

    fn run_full_game_opts(data: &GameData, catalog: &[CardData], seed_val: u64, opts: GameOptions) -> (Game, AbilityState, usize) {
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let mut game = create_game(&["Ana", "Beto"], 0, catalog, &mut rng, &opts).unwrap();
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        let mut state = AbilityState::new();
        // Replica la política de targeting del harness JS (ver campo).
        state.js_target_policy = true;
        let mut stuck = 0usize;
        let mut steps = 0;
        while !auction_over(&game) && steps < 500 {
            steps += 1;
            let idx = game.index;
            if idx >= game.openings.len() {
                break;
            }
            state.turn_round = idx as i64;
            let blind = game.mode == "blind";
            let w_opt: Option<usize>;
            if blind {
                let raw0 = (rng() * 5.0).floor() as i64;
                let raw1 = (rng() * 5.0).floor() as i64;
                let val0 = if can_player_win(&game, 0, idx) { raw0.min(saldo_before(&game, 0, idx)) } else { 0 };
                let val1 = if can_player_win(&game, 1, idx) { raw1.min(saldo_before(&game, 1, idx)) } else { 0 };
                let outcome = blind_outcome(&game, idx, [val0 as f64, val1 as f64]).unwrap();
                game.bids[idx] = outcome.bids;
                w_opt = outcome.winner;
                if let Some(w) = w_opt {
                    if let Some(p) = outcome.price { game.bids[idx][w] = p; }
                }
            } else {
                let b0 = clamp_bid(&game, 0, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
                let b1 = clamp_bid(&game, 1, idx, 1.0 + (rng() * 3.0).floor(), 1, false);
                game.bids[idx] = [b0, b1];
                w_opt = if b0 == b1 { None } else { Some(if b0 > b1 { 0 } else { 1 }) };
            }
            if w_opt.is_none() {
                mark_unsold(&mut game, idx);
                on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
            } else {
                let w = w_opt.unwrap();
                if record_winner(&mut game, w, idx, false) {
                    on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                    end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                    state.turn_active = w;
                    let mut guard = 0usize;
                    let mut leftover: Option<Targeting> = None;
                    while !state.pending[w].is_empty() && guard < 40 {
                        guard += 1;
                        let before_len = state.pending[w].len();
                        // ui.targeting de JS persiste entre activaciones y lo nuevo lo sustituye.
                        if let Some(t) = leftover.take() {
                            state.auto_targeting = Some(t);
                        }
                        let out = activate_manual_ability(data, &mut game, &mut state, w, 0, &mut rng);
                        if let Ok(ActivationOutcome::NeedsTargeting(t)) = out {
                            state.auto_targeting = Some(t);
                        }
                        if let Some(t) = state.auto_targeting.take() {
                            match resolve_open_targeting(data, &mut game, &mut state, &mut rng, w, t) {
                                Some(t2) => {
                                    stuck += 1;
                                    leftover = Some(t2);
                                }
                                None => {}
                            }
                        }
                        if state.pending[w].len() >= before_len && !state.pending[w].is_empty() {
                            state.pending[w].remove(0);
                        }
                    }
                    if let Some(t) = leftover {
                        state.auto_targeting = Some(t);
                    }
                } else {
                    mark_unsold(&mut game, idx);
                    on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                    end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                }
            }
            if auction_over(&game) {
                game.finished = true;
                break;
            }
            if idx + 1 < game.openings.len() {
                game.index = idx + 1;
            } else {
                break;
            }
        }
        (game, state, stuck)
    }

    fn snap_all(data: &GameData, game: &Game) -> (Vec<String>, Vec<i64>, Vec<bool>) {
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() {
                break;
            }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
        }
        (ids, stars, destroyed)
    }

    fn invoked_ids(game: &Game) -> Vec<Vec<String>> {
        game.invoked.iter().map(|arr| arr.iter().map(|c| c.card.id_string()).collect()).collect()
    }

    #[test]
    fn full_game_seed42_all_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let (mut game, state, stuck) = run_full_game(&data, &catalog, 42, 30);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 0, 1, -1, -1, 1, 0, 1, 1, 0, 1, -1, 0, 0, 1, 0, 1, -1, -1, -1, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 42));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-19566", "94", "908", "mal-148622", "88892", "1086", "8439", "mal-206725", "129330", "45627", "mal-174185", "mal-193421", "mal-144561", "mal-149296", "40", "mal-18770", "131106", "89226", "mal-2767", "16342", "mal-145", "mal-20594", "89277", "mal-1694", "mal-3891", "34470", "mal-2749", "mal-99035", "mal-7467", "127445"]);
        assert_eq!(stars, vec![1, 3, 3, 2, 4, 3, 2, 2, 3, 5, 22, 2, 1, 1, 5, 2, 4, 3, 2, 4, 2, 2, 4, 2, 2, 5, 1, 1, 1, 2]);
        let mut exp_destroyed = vec![false; 30];
        exp_destroyed[3] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [0, -2]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 15);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-18769".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["131106".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed99_abilities_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let (mut game, state, stuck) = run_full_game(&data, &catalog, 99, 20);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, 0, -1, -1, 1, 0, -1, -1, 0, -1, 0, 0, -1, -1, 0, -1, -1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 8);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 18);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (39, 3));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["123212", "mal-138197", "136070", "mal-16412", "mal-29", "mal-9323", "136844", "126373", "89277", "6", "64769", "65645", "mal-907", "71", "mal-191215", "89362", "mal-21332", "mal-137541", "73935", "17"]);
        assert_eq!(stars, vec![5, 2, 4, 1, 2, 3, 2, 2, 4, 3, 3, 3, 4, 5, 1, 3, 2, 1, 5, 10]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [10, 0]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["123212".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed123_top20_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(20);
        assert_eq!(catalog.len(), 20);
        let (mut game, state, stuck) = run_full_game(&data, &catalog, 123, 20);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, -1, 0, -1, 0, -1, 0, 0, -1, 1, 0, 0, -1, 0, 1, 1, 0, 1, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 2);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (46, 28));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["45627", "176754", "89334", "mal-10138", "40881", "87275", "71", "88572", "422", "40882", "62", "34470", "27", "126824", "137080", "14", "40", "127691", "417", "mal-497"]);
        assert_eq!(stars, vec![2, 5, 3, 8, 5, 6, 5, 5, 5, 5, 6, 4, 5, 5, 5, 5, 5, 5, 10, 2]);
        let mut exp_destroyed = vec![false; 20];
        exp_destroyed[2] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [0, -2]);
        assert_eq!(game.mana, [6, 1]);
        assert_eq!(game.max_mana, [6, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-137541".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["417".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed777_blind_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        let opts = GameOptions { count: Some(24), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 777, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, -1, 0, 0, 1, 0, 1, -1, 1, 0, 0, 1, 1, 0, -1, -1, -1, -1, 0, 1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (18, 23));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["122189", "mal-124049", "89362", "134167", "mal-226939", "126635", "mal-145327", "140856", "mal-1901", "mal-199940", "125168", "mal-5103", "mal-182379", "88575", "mal-76348", "mal-1694", "120974", "mal-160103", "mal-164485", "mal-64", "mal-73881", "46496", "136071", "67069"]);
        assert_eq!(stars, vec![2, 1, 3, 4, 1, 5, 1, 4, 1, 2, 3, 2, 2, 5, 5, 2, 3, 1, 1, 2, 3, 3, 3, 3]);
        let mut exp_destroyed = vec![false; 24];
        exp_destroyed[1] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [0, -2]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["mal-137541".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed555_custom30_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(25), starting_money: Some(30), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 555, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, 1, -1, -1, -1, 0, 1, -1, -1, 1, -1, -1, 1, 1, 0, -1, 0, 1, -1, 0, -1, 1, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 16);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 8);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 31));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["7373", "10529", "22055", "908", "141061", "145341", "67067", "36765", "222594", "65865", "65645", "75216", "136837", "121104", "123285", "46484", "309", "125659", "168774", "126372", "261674", "12", "458", "63351", "246"]);
        assert_eq!(stars, vec![1, 3, 3, 3, 4, 4, 4, 3, 3, 3, 5, 3, 3, 4, 4, 3, 2, 4, 3, 2, 3, 3, 3, 3, 5]);
        assert_eq!(destroyed, vec![false; 25]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed2024_top100_12eur_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(30), starting_money: Some(12), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 2024, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, -1, 1, -1, 0, 1, 1, 0, 1, -1, 0, -1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (18, 24));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["129131", "137079", "5", "89198", "84677", "40", "17", "120649", "mal-19565", "88892", "22037", "mal-22369", "417", "53901", "6356", "89028", "130050", "127691", "124142", "123962", "126824", "124381", "mal-497", "422", "126635", "66171", "134167", "71121", "71", "4003"]);
        assert_eq!(stars, vec![4, 5, 4, 4, 4, 5, 7, 5, 2, 4, 3, 1, 5, 5, 4, 4, 4, 5, 4, 5, 5, 4, 2, 5, 4, 4, 4, 4, 5, 4]);
        assert_eq!(destroyed, vec![false; 30]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "121101");
        assert_eq!(game.invoked[0][0].stars, None);
        assert_eq!(game.max_items, 15);
        assert_eq!(invoked_ids(&game), vec![vec!["121101".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["mal-19565".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed2026_all40_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        let opts = GameOptions { count: Some(40), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 2026, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, -1, -1, -1, 1, -1, 1, -1, 1, -1, 1, -1, -1, 1, 0, 0, -1, 0, 0, -1, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 14));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-907", "mal-122365", "mal-497", "89198", "mal-174145", "601", "40", "mal-18473", "1120", "mal-1907", "203384", "89028", "89221", "266041", "mal-144561", "122687", "260328", "mal-149624", "46496", "mal-103409", "mal-208263", "176754", "83797", "40881", "184313", "mal-195230", "mal-94239", "88573", "mal-1168", "mal-19565", "88350", "mal-151722", "129130", "mal-8631", "246", "mal-10499", "71267", "51347", "83017", "12064"]);
        assert_eq!(stars, vec![4, 1, 2, 4, 1, 3, 5, 1, 3, 1, 3, 4, 3, 2, 1, 2, 2, 1, 3, 1, 1, 5, 3, 5, 3, 1, 1, 4, 2, 1, 4, 1, 4, 1, 5, 2, 4, 3, 2, 3]);
        let mut exp_destroyed = vec![false; 40];
        exp_destroyed[2] = true;
        exp_destroyed[4] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-2, -3]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 21);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["122687".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed888_abilities_blind30_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(25), starting_money: Some(30), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 888, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, -1, -1, 1, -1, -1, 0, 0, 1, 0, -1, 1, -1, 1, -1, 1, 0, 0, -1, 1, 0, 1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (34, 39));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["145341", "17", "13", "66171", "88350", "1081", "124142", "417", "154224", "5", "mal-906", "136070", "mal-4875", "mal-145329", "mal-18769", "mal-29", "45627", "71121", "137079", "mal-2951", "65645", "71", "mal-2473", "mal-9323", "61"]);
        assert_eq!(stars, vec![4, 10, 4, 4, 4, 3, 4, 7, 3, 4, 3, 4, 2, 2, 2, 2, 5, 4, 5, 1, 4, 5, 2, 3, 4]);
        let mut exp_destroyed = vec![false; 25];
        exp_destroyed[11] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [2, -5]);
        assert_eq!(game.mana, [0, 20]);
        assert_eq!(game.max_mana, [3, 25]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["mal-3891".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 1);
    }

    #[test]
    fn full_game_seed5555_pinky_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap();
        let pinky_ids: Vec<String> = pinky_part.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, s)| s.to_string()).filter(|s| !s.is_empty()).collect();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| pinky_ids.contains(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(20), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 5555, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 0, 1, 1, 0, -1, 0, -1, -1, 0, -1, -1, -1, -1, -1, 1, -1, -1, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 11);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 7);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (7, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["46494", "mal-2767", "172759", "mal-2159", "mal-91975", "mal-193421", "723", "mal-3149", "144596", "mal-7453", "35253", "mal-3179", "mal-148495", "67329", "1", "mal-67325", "mal-123868", "14", "mal-143981", "64769"]);
        assert_eq!(stars, vec![4, 1, 5, 3, 1, 2, 3, 2, 2, 1, 3, 1, 1, 3, 4, 2, 2, 5, 1, 3]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [5, -5]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed31415_abilities_spoken25_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(30), starting_money: Some(25), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 31415, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 0, 0, 1, -1, -1, 1, 0, 0, 0, 0, 0, 0, 1, -1, -1, 1, 1, -1, 1, 0, 1, 0, 1, -1, -1, 0, 1, 1, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 8);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (49, 44));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-159332", "89361", "13767", "mal-29", "5", "121103", "137080", "16342", "86", "724", "88573", "64769", "1261", "123212", "mal-175198", "246", "88572", "9377", "88575", "176754", "40881", "120649", "mal-22253", "mal-907", "126372", "61", "mal-10138", "mal-3891", "88350", "68"]);
        assert_eq!(stars, vec![1, 4, 4, 1, 4, 4, 5, 4, 4, 3, 4, 3, 1, 7, 2, 5, 5, 1, 4, 5, 5, 5, 5, 4, 2, 4, 3, 2, 4, 4]);
        let mut exp_destroyed = vec![false; 30];
        exp_destroyed[0] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [10, 10]);
        assert_eq!(game.mana, [4, 4]);
        assert_eq!(game.max_mana, [5, 6]);
        assert_eq!(game.max_items, 16);
        assert_eq!(invoked_ids(&game), vec![vec!["126375".to_string(), "126374".to_string(), "121101".to_string()], vec!["mal-137541".to_string()]]);
        assert_eq!(state.protected_ids, vec![vec!["86".to_string(), "89361".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed7777_pinky_blind_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap();
        let pinky_ids: Vec<String> = pinky_part.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, s)| s.to_string()).filter(|s| !s.is_empty()).collect();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| pinky_ids.contains(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(25), starting_money: Some(20), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 7777, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 0, 1, -1, 1, 1, 0, 1, 1, 1, -1, 0, 0, 1, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 26));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["908", "30", "144596", "mal-87201", "85", "mal-81853", "73935", "17", "mal-463", "mal-213159", "mal-4945", "mal-64847", "mal-164485", "5", "65643", "mal-226939", "mal-725", "75216", "12064", "88350", "5187", "mal-13784", "6356", "mal-4201", "81929"]);
        assert_eq!(stars, vec![3, 4, 2, 1, 5, 2, 5, 8, 2, 2, 2, 2, 1, 5, 5, 1, 1, 3, 3, 4, 3, 2, 4, 1, 5]);
        let mut exp_destroyed = vec![false; 25];
        exp_destroyed[4] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-1, 3]);
        assert_eq!(game.mana, [2, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed606_custom15_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(35), starting_money: Some(15), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 606, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, -1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 28);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (55, 16));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["2219", "88348", "65865", "83797", "81929", "22055", "6", "121101", "2007", "89362", "75216", "5189", "12064", "67329", "121724", "261674", "913", "55131", "10529", "2", "284157", "58", "70069", "36765", "46484", "309", "183965", "125659", "36828", "71933", "63351", "148740", "65643", "12", "23277"]);
        assert_eq!(stars, vec![6, 2, 3, 3, 4, 2, 2, 3, 3, 3, 3, 3, 3, 3, 4, 3, 4, 3, 3, 3, 3, 5, 3, 3, 3, 2, 3, 4, 4, 4, 3, 4, 5, 3, 4]);
        assert_eq!(destroyed, vec![false; 35]);
        assert_eq!(game.money_bonus, [52, 0]);
        assert_eq!(game.mana, [0, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 17);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["2219".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed9090_custom_blind18_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(22), starting_money: Some(18), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 9090, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, 1, -1, 1, 0, 0, 1, -1, 0, 1, 1, 0, -1, 1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (18, 19));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["75216", "162722", "121724", "67329", "309", "83797", "65865", "65645", "434", "71611", "210", "138101", "88349", "67067", "723", "141060", "7373", "124440", "71267", "1086", "88348", "89364"]);
        assert_eq!(stars, vec![3, 3, 4, 3, 2, 3, 3, 3, 3, 3, 3, 4, 3, 4, 3, 3, 3, 4, 4, 3, 3, 4]);
        assert_eq!(destroyed, vec![false; 22]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed31337_top100_blind22_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(28), starting_money: Some(22), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 31337, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, 0, 1, 1, -1, -1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (33, 47));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["121102", "257562", "64771", "188783", "85", "68", "134167", "73935", "126071", "89198", "31", "mal-10138", "89334", "17", "126635", "126824", "46494", "64769", "137080", "89361", "13020", "89616", "129131", "62", "22036", "66171", "133676", "84677"]);
        assert_eq!(stars, vec![4, 5, 6, 5, 6, 4, 4, 5, 6, 4, 4, 5, 4, 11, 4, 6, 4, 3, 5, 4, 4, 5, 4, 5, 4, 4, 3, 4]);
        assert_eq!(destroyed, vec![false; 28]);
        assert_eq!(game.money_bonus, [1, 0]);
        assert_eq!(game.mana, [1, 2]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 14);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-187463".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed60606_all_spoken50_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let opts = GameOptions { count: Some(12), starting_money: Some(50), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 60606, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 0, -1, 0, -1, 1, -1, 0, -1, -1, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 38);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 46);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (9, 3));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-165831", "mal-2792", "38005", "458", "mal-150596", "mal-5833", "67327", "mal-187463", "13767", "mal-18938", "mal-7", "mal-94239"]);
        assert_eq!(stars, vec![1, 1, 4, 3, 2, 1, 4, 1, 4, 2, 2, 4]);
        assert_eq!(destroyed, vec![false; 12]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 6);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["mal-5833".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed424242_pinky_blind18_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap();
        let pinky_ids: Vec<String> = pinky_part.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, s)| s.to_string()).filter(|s| !s.is_empty()).collect();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| pinky_ids.contains(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(30), mode: Some("blind".to_string()), starting_money: Some(18), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 424242, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 0, 1, 1, -1, 0, 0, 1, 0, 0, 1, 1, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 16));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-2752", "674", "mal-81935", "mal-722", "4004", "mal-171969", "136070", "40882", "90181", "162722", "89334", "89249", "mal-148622", "mal-18938", "127445", "mal-1251", "mal-678", "mal-3936", "mal-69", "127278", "mal-52425", "mal-168650", "36828", "mal-95985", "mal-226939", "89198", "mal-906", "127222", "mal-10498", "mal-2473"]);
        assert_eq!(stars, vec![1, 3, 2, 2, 4, 2, 4, 5, 2, 3, 3, 2, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 4, 2, 1, 4, 2, 5, 2, 2]);
        assert_eq!(destroyed, vec![false; 30]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 15);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed8675309_abilities_spoken35_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(28), starting_money: Some(35), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 8675309, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, 0, 1, -1, 1, 1, -1, -1, -1, 1, 0, -1, 1, -1, -1, -1, -1, -1, -1, 1, 1, 1, -1, 1, -1, 1, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 27);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (10, 54));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["126071", "123962", "124382", "64771", "424", "2751", "309", "66171", "90169", "127691", "136837", "mal-137915", "mal-18770", "257562", "mal-155678", "138102", "28", "40882", "13", "133704", "46494", "22036", "184313", "672", "86", "mal-16412", "mal-118741", "121101"]);
        assert_eq!(stars, vec![2, 5, 1, 9, 4, 4, 2, 4, 5, 5, 3, 2, 2, 3, 1, 4, 5, 5, 4, 4, 4, 9, 3, 4, 4, 1, 5, 3]);
        let mut exp_destroyed = vec![false; 28];
        exp_destroyed[14] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [4, -2]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 4]);
        assert_eq!(game.max_items, 14);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["124381".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["86".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed2027_custom_spoken8_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().skip(100).take(90).cloned().collect();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(18), starting_money: Some(8), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 2027, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, -1, 1, 1, -1, 0, -1, 0, 0, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (9, 9));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["157115", "1086", "4004", "88937", "83797", "46484", "2", "127221", "55131", "309", "7373", "218648", "434", "12064", "121889", "123285", "210", "908"]);
        assert_eq!(stars, vec![4, 3, 4, 3, 3, 3, 3, 4, 3, 2, 3, 3, 3, 3, 3, 4, 3, 3]);
        assert_eq!(destroyed, vec![false; 18]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed111111_top100_blind10_matches_js() {
        let data = GameData::load();
        let mut catalog = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(20), starting_money: Some(10), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 111111, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 1, 1, 0, 0, 0, -1, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 21));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["88572", "17", "127222", "89220", "6356", "71121", "mal-251", "133676", "mal-497", "66171", "188783", "137081", "127518", "133704", "127212", "89616", "73935", "125886", "133700", "38005"]);
        assert_eq!(stars, vec![5, 12, 4, 5, 4, 9, 1, 3, 2, 4, 4, 4, 4, 4, 5, 5, 5, 2, 3, 4]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed222222_all_spoken42_matches_js() {
        let data = GameData::load();
        let catalog = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let opts = GameOptions { count: Some(25), starting_money: Some(7), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 222222, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, 1, 0, 0, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (4, 8));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-103415", "6356", "87275", "mal-463", "89223", "73979", "88572", "mal-150775", "1259", "88951", "9377", "122687", "72921", "37832", "mal-167031", "mal-69", "mal-64847", "mal-136805", "2423", "2072", "88346", "mal-160103", "75216", "mal-904", "89221"]);
        assert_eq!(stars, vec![2, 4, 3, 2, 2, 3, 5, 2, 4, 3, 1, 2, 5, 3, 1, 2, 2, 1, 3, 3, 2, 1, 3, 1, 3]);
        assert_eq!(destroyed, vec![false; 25]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed333333_pinky_spoken40_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(15), starting_money: Some(40), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 333333, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 0, 1, 0, 1, 0, 0, 1, -1, 0, 0, -1, 0, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 21);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 28);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (18, 13));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["121889", "mal-155435", "138100", "260329", "87275", "mal-1089", "mal-81853", "424", "mal-905", "89103", "6", "2007", "138101", "mal-83801", "137079"]);
        assert_eq!(stars, vec![3, 2, 3, 3, 3, 1, 2, 4, 1, 3, 3, 3, 4, 2, 5]);
        assert_eq!(destroyed, vec![false; 15]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 7);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["mal-155435".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed13579_abilities_blind15_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(18), starting_money: Some(15), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 13579, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, 1, 1, 0, 0, -1, 1, -1, 0, 0, 1, 1, -1, 0, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 16));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["4003", "28", "1259", "66173", "40881", "84677", "85", "257562", "mal-137541", "mal-10499", "121101", "mal-2159", "mal-1892", "mal-18769", "5187", "mal-2951", "2751", "mal-2473"]);
        assert_eq!(stars, vec![4, 2, 4, 4, 5, 4, 5, 3, 1, 2, 3, 3, 2, 2, 3, 1, 4, 2]);
        assert_eq!(destroyed, vec![false; 18]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["66173".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed24680_all_spoken9_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let opts = GameOptions { count: Some(22), starting_money: Some(9), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 24680, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, 0, 1, 0, -1, 0, -1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (11, 8));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["89220", "121101", "162722", "mal-4945", "154224", "87655", "mal-2882", "mal-2819", "2754", "268676", "1086", "mal-8456", "mal-90181", "306", "133700", "390", "144594", "mal-19567", "mal-174145", "83017", "170266", "mal-1095"]);
        assert_eq!(stars, vec![3, 3, 2, 2, 5, 3, 1, 2, 3, 3, 3, 1, 1, 3, 3, 2, 2, 1, 1, 2, 3, 1]);
        assert_eq!(destroyed, vec![false; 22]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed97531_pinky_blind28_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(18), starting_money: Some(28), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 97531, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, -1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 4);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 25));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-1168", "mal-208263", "mal-83801", "mal-174145", "45887", "mal-18938", "mal-93273", "136837", "mal-463", "172759", "mal-2951", "mal-4601", "mal-193421", "1", "125659", "mal-464", "mal-732", "127222"]);
        assert_eq!(stars, vec![2, 1, 2, 1, 3, 2, 2, 3, 2, 8, 1, 2, 2, 4, 4, 2, 2, 5]);
        assert_eq!(destroyed, vec![false; 18]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 4]);
        assert_eq!(game.max_mana, [3, 4]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed777777_top100_spoken16_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(22), starting_money: Some(16), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 777777, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, -1, -1, 0, 0, 1, -1, -1, -1, 1, 1, 1, 1, -1, -1, -1, 1, 0, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (23, 34));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["88572", "40881", "90169", "30", "126635", "87275", "17", "127222", "mal-251", "66171", "89028", "126071", "45627", "417", "22037", "133704", "88573", "34470", "137080", "22036", "27", "121103"]);
        assert_eq!(stars, vec![5, 5, 5, 4, 4, 3, 10, 5, 1, 4, 4, 5, 5, 5, 3, 4, 4, 5, 5, 4, 5, 4]);
        let mut exp_destroyed = vec![false; 22];
        exp_destroyed[7] = true;
        exp_destroyed[8] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-5, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 6]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-137541".to_string(), "mal-94239".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed314159_abilities_blind40_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(16), starting_money: Some(40), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 314159, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 0, 1, 0, 1, 0, -1, 0, 0, 1, -1, -1, -1, 0, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 17);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 27);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (24, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["30", "136844", "133676", "mal-14313", "126375", "87275", "27", "126373", "62", "23602", "mal-2473", "mal-123868", "913", "138102", "88350", "723"]);
        assert_eq!(stars, vec![1, 2, 3, 1, 2, 6, 5, 2, 5, 4, 2, 2, 4, 4, 4, 3]);
        assert_eq!(destroyed, vec![false; 16]);
        assert_eq!(game.money_bonus, [0, 1]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [6, 4]);
        assert_eq!(game.max_items, 8);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed271828_all_spoken11_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let opts = GameOptions { count: Some(35), starting_money: Some(11), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 271828, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, -1, 1, -1, -1, 0, -1, 1, -1, 1, 0, 0, -1, 1, -1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (13, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-127643", "mal-62481", "mal-76816", "mal-15", "10529", "124382", "66173", "mal-166438", "mal-166944", "245466", "126378", "81929", "mal-151722", "123212", "67065", "6356", "306", "mal-5103", "mal-269", "mal-463", "727", "75", "mal-3936", "mal-64", "36765", "53901", "724", "260329", "2", "210", "72921", "mal-161287", "mal-187499", "mal-208263", "mal-65237"]);
        assert_eq!(stars, vec![1, 2, 1, 2, 3, 4, 4, 2, 1, 3, 3, 5, 1, 4, 4, 4, 3, 2, 2, 2, 5, 3, 1, 2, 3, 5, 3, 3, 3, 3, 5, 1, 1, 1, 1]);
        assert_eq!(destroyed, vec![false; 35]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 17);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed112233_pinky_blind14_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(24), starting_money: Some(14), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 112233, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 0, 0, 1, 1, 1, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (16, 11));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-3908", "58", "mal-3331", "mal-151156", "mal-3179", "674", "mal-161287", "mal-142314", "723", "45887", "89363", "13020", "35253", "mal-95985", "mal-178609", "51347", "2535", "123285", "136070", "183965", "mal-67333", "mal-1900", "mal-1095", "89616"]);
        assert_eq!(stars, vec![1, 5, 3, 5, 1, 3, 1, 2, 3, 3, 3, 4, 3, 2, 2, 3, 3, 4, 4, 3, 1, 2, 1, 5]);
        assert_eq!(destroyed, vec![false; 24]);
        assert_eq!(game.money_bonus, [1, -1]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed998877_abilities_spoken26_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(22), starting_money: Some(26), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 998877, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, 0, 1, 1, 1, -1, 0, -1, 0, 1, 1, -1, 1, 0, 1, 0, 1, 0, 0, -1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 2);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (37, 34));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-123868", "mal-187463", "58", "1", "16342", "66171", "mal-137915", "121103", "89", "89616", "88572", "mal-22253", "73883", "64769", "mal-8064", "mal-3891", "89277", "mal-10498", "724", "mal-2473", "128106", "45627"]);
        assert_eq!(stars, vec![2, 1, 1, 4, 4, 4, 2, 11, 4, 5, 5, 5, 2, 3, 4, 2, 4, 6, 3, 2, 3, 5]);
        let mut exp_destroyed = vec![false; 22];
        exp_destroyed[1] = true;
        exp_destroyed[12] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-3, -3]);
        assert_eq!(game.mana, [1, 8]);
        assert_eq!(game.max_mana, [3, 8]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-3891".to_string()], vec!["mal-137541".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed445566_top100_blind6_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(18), starting_money: Some(6), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 445566, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (10, 7));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["129131", "133676", "64769", "4003", "94", "64771", "138102", "90107", "127518", "40882", "46496", "89028", "133704", "mal-175198", "124382", "127212", "89198", "123212"]);
        assert_eq!(stars, vec![4, 3, 3, 4, 3, 3, 4, 4, 4, 5, 3, 4, 4, 2, 4, 5, 4, 4]);
        assert_eq!(destroyed, vec![false; 18]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [2, 2]);
        assert_eq!(game.max_mana, [5, 3]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed20240229_top100_spoken13_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(24), starting_money: Some(13), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 20240229, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, -1, -1, -1, 0, 0, 1, 0, 0, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (27, 13));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["40881", "13020", "127518", "mal-251", "127691", "89334", "mal-147", "120649", "257562", "129131", "23602", "90107", "88892", "66171", "5", "133704", "176754", "22036", "138100", "422", "89361", "133676", "34470", "130050"]);
        assert_eq!(stars, vec![5, 4, 4, 1, 5, 3, 2, 5, 3, 9, 4, 4, 4, 4, 4, 4, 5, 4, 3, 5, 4, 3, 5, 4]);
        let mut exp_destroyed = vec![false; 24];
        exp_destroyed[3] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-1, -5]);
        assert_eq!(game.mana, [4, 2]);
        assert_eq!(game.max_mana, [4, 4]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![vec!["121101".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["40881".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed555555_custom_blind24_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(20), starting_money: Some(24), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 555555, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, 0, 1, 0, -1, 1, 1, 1, 0, -1, 0, -1, 0, 1, 0, 0, 0, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (39, 22));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["36828", "87277", "133699", "67327", "145341", "36765", "89225", "908", "65645", "121724", "2", "71267", "121700", "2072", "141060", "123285", "136071", "246", "45887", "88349"]);
        assert_eq!(stars, vec![4, 3, 3, 4, 6, 3, 3, 3, 3, 4, 3, 4, 1, 3, 3, 4, 3, 5, 3, 3]);
        let mut exp_destroyed = vec![false; 20];
        exp_destroyed[12] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [0, -1]);
        assert_eq!(game.mana, [0, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed909091_pinky_spoken50_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(16), starting_money: Some(50), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 909091, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, 0, -1, 0, 0, 1, 0, 1, -1, -1, 1, 0, -1, 1, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 39);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 35);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (11, 12));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["140856", "mal-124732", "mal-148622", "284157", "36820", "58", "mal-174748", "31", "mal-174038", "88348", "1555", "88575", "mal-1374", "127445", "137975", "mal-153798"]);
        assert_eq!(stars, vec![3, 2, 2, 3, 2, 2, 2, 4, 1, 3, 3, 4, 1, 2, 3, 2]);
        assert_eq!(destroyed, vec![false; 16]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 8);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed777000_abilities_spoken18_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(24), starting_money: Some(18), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 777000, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, 1, 0, 0, -1, -1, -1, 0, 0, 1, 1, 0, 0, 1, -1, 1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (30, 21));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["13", "mal-118741", "4003", "120649", "137079", "mal-191215", "13767", "90107", "88575", "136070", "mal-123868", "128106", "2072", "23602", "mal-7", "309", "mal-725", "3180", "11", "22036", "mal-174185", "176754", "136844", "mal-8064"]);
        assert_eq!(stars, vec![5, 4, 4, 5, 5, 1, 4, 4, 4, 4, 2, 3, 3, 4, 2, 2, 1, 3, 5, 4, 2, 5, 2, 4]);
        assert_eq!(destroyed, vec![false; 24]);
        assert_eq!(game.money_bonus, [-2, 2]);
        assert_eq!(game.mana, [0, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["121101".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["mal-123868".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed888000_pinky_blind12_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(26), starting_money: Some(12), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 888000, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 0, 0, 1, 0, 1, 0, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (12, 15));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-2820", "121103", "mal-128917", "mal-144582", "mal-113609", "mal-497", "mal-7467", "28", "2423", "mal-155273", "81931", "mal-124753", "727", "46496", "13020", "136837", "mal-174145", "31", "126378", "184311", "mal-2672", "157115", "264529", "908", "mal-1375", "mal-3908"]);
        assert_eq!(stars, vec![2, 8, 1, 2, 2, 2, 1, 5, 3, 2, 2, 1, 5, 3, 4, 3, 1, 4, 3, 2, 1, 4, 3, 3, 2, 1]);
        assert_eq!(destroyed, vec![false; 26]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 13);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["13020".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed999000_top100_spoken33_matches_js() {
        let data = GameData::load();
        let mut catalog: Vec<CardData> = data.characters.clone();
        catalog.sort_by(|a, b| b.favorites.cmp(&a.favorites));
        catalog.truncate(100);
        assert_eq!(catalog.len(), 100);
        let opts = GameOptions { count: Some(18), starting_money: Some(33), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 999000, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, -1, -1, 1, 0, 0, 0, -1, 0, 0, -1, 0, -1, 0, 1, 1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 15);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 23);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (26, 22));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["22036", "85", "89028", "13", "4003", "22037", "305", "mal-19565", "67065", "84677", "123212", "126071", "127518", "284157", "64769", "28", "46494", "mal-251"]);
        assert_eq!(stars, vec![9, 5, 4, 4, 4, 2, 8, 1, 4, 4, 4, 5, 4, 3, 3, 5, 4, 1]);
        assert_eq!(destroyed, vec![false; 18]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [5, 0]);
        assert_eq!(game.max_mana, [5, 3]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed4242424_all_spoken14_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 633);
        let opts = GameOptions { count: Some(20), starting_money: Some(14), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 4242424, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 1, 0, -1, 1, 1, 0, 1, 0, 0, -1, 0, -1, -1, 0, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-651", "mal-138197", "mal-95985", "63351", "mal-1089", "mal-2819", "mal-1084", "40", "89103", "mal-19565", "1111", "908", "422", "127221", "mal-152154", "mal-140046", "mal-463", "80", "mal-15", "mal-151156"]);
        assert_eq!(stars, vec![2, 1, 2, 3, 1, 2, 2, 5, 3, 2, 4, 3, 5, 4, 1, 2, 2, 5, 2, 5]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["mal-19565".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed11223344_abilities_blind21_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(20), starting_money: Some(21), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 11223344, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, -1, 0, 1, 1, 1, -1, 0, 0, 1, 1, -1, -1, 0, 0, 0, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (23, 33));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["121889", "73935", "mal-7", "129130", "mal-76348", "mal-907", "40", "mal-18769", "417", "mal-191215", "mal-1375", "62", "mal-22253", "mal-3694", "mal-94239", "184313", "2007", "mal-159332", "64771", "mal-245"]);
        assert_eq!(stars, vec![3, 5, 2, 4, 5, 4, 5, 2, 5, 1, 14, 5, 2, 4, 7, 3, 3, 1, 3, 2]);
        let mut exp_destroyed = vec![false; 20];
        exp_destroyed[0] = true;
        exp_destroyed[1] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [-4, -4]);
        assert_eq!(game.mana, [0, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["mal-1375".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed99887766_custom_spoken9_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(24), starting_money: Some(9), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 99887766, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, -1, -1, 0, -1, -1, -1, 1, 1, -1, -1, -1, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (7, 14));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["913", "65865", "121101", "77605", "222594", "284157", "58", "46484", "145341", "63351", "162722", "168774", "123285", "36828", "207", "12064", "67327", "148740", "136071", "67329", "121700", "2072", "13767", "138101"]);
        assert_eq!(stars, vec![1, 3, 3, 3, 3, 3, 5, 3, 4, 3, 3, 3, 4, 4, 3, 3, 4, 4, 3, 3, 3, 3, 4, 4]);
        assert_eq!(destroyed, vec![false; 24]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed1351357_pinky_spoken24_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap_or(pinky_src);
        let mut catalog: Vec<CardData> = Vec::new();
        {
            let mut in_str = false;
            let mut cur = String::new();
            let mut ids: Vec<String> = Vec::new();
            for ch in pinky_part.chars() {
                match ch {
                    '"' => {
                        if in_str { ids.push(cur.clone()); cur.clear(); }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(ch),
                    _ => {}
                }
            }
            let wanted: std::collections::HashSet<String> = ids.into_iter().collect();
            catalog = data.characters.iter().filter(|c| wanted.contains(&c.id_string())).cloned().collect();
        }
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(28), starting_money: Some(24), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 1351357, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, 1, -1, 1, 0, 1, 0, 1, 0, -1, 1, -1, -1, -1, 1, 0, 1, 1, 0, 1, 0, 0, 0, 1, -1, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 46);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (30, 25));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["5189", "88937", "89362", "1111", "mal-1900", "mal-29809", "mal-651", "125619", "129133", "mal-193421", "88892", "mal-108343", "mal-2671", "35253", "mal-144561", "mal-13784", "305", "mal-7467", "mal-117913", "89363", "133700", "210", "65239", "126372", "mal-2910", "88573", "mal-94239", "89103"]);
        assert_eq!(stars, vec![3, 3, 3, 4, 2, 1, 2, 3, 4, 2, 4, 2, 2, 3, 1, 2, 6, 1, 1, 3, 3, 3, 3, 2, 2, 4, 7, 3]);
        assert_eq!(destroyed, vec![false; 28]);
        assert_eq!(game.money_bonus, [0, 52]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 14);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed24682468_abilities_blind17_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 207);
        let opts = GameOptions { count: Some(20), starting_money: Some(17), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 24682468, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, 1, 0, -1, 1, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (30, 41));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-10138", "136070", "88572", "mal-164476", "128106", "17", "71121", "124381", "133676", "727", "40881", "176754", "137080", "126824", "424", "126071", "126373", "126374", "71", "34470"]);
        assert_eq!(stars, vec![2, 4, 2, 1, 3, 12, 10, 4, 3, 5, 6, 5, 5, 6, 4, 5, 2, 2, 5, 5]);
        let mut exp_destroyed = vec![false; 20];
        exp_destroyed[1] = true;
        assert_eq!(destroyed, exp_destroyed);
        assert_eq!(game.money_bonus, [0, -3]);
        assert_eq!(game.mana, [0, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["mal-137541".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["88572".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed112359_custom_spoken20_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters[100..190].to_vec();
        assert_eq!(catalog.len(), 90);
        let opts = GameOptions { count: Some(20), starting_money: Some(20), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 112359, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, -1, 1, 1, -1, -1, 1, 1, 1, 1, 0, -1, 0, 1, -1, 0, -1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 3);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (23, 25));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["58", "4004", "424", "1662", "70069", "2219", "2423", "88937", "36765", "77605", "2072", "81929", "63351", "69411", "141061", "121889", "71933", "207", "2", "136837"]);
        assert_eq!(stars, vec![2, 4, 4, 3, 3, 3, 3, 3, 3, 3, 2, 5, 3, 3, 4, 3, 4, 3, 3, 3]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [2, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

}

#[cfg(test)]
mod batch22_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    fn assert_blocked(data: &GameData, game: &mut Game, state: &mut AbilityState, seed_state: u64, mana: [i64; 2]) {
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(data, game, state, 0, 0, &mut rng);
        assert!(out.is_err(), "expected guard Err, got {:?}", out.is_ok());
        assert_eq!(game.mana, mana);
        assert_eq!(state.pending[0].len(), 1);
    }

    #[test]
    fn batch_divide_no_rival() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "62"), Some(0), Some(2), false)], 7);
        pendp(&mut state, "62", "divide-stars", 1, vec![], "oncePerRound");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
        let (stars, destroyed, winners, _) = snap(&data, &game);
        assert_eq!(stars, vec![2]);
        assert_eq!(destroyed, vec![false]);
        assert_eq!(winners, vec![0]);
    }

    #[test]
    fn batch_geass_no_rival() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "417"), Some(0), Some(2), false)], 7);
        pendp(&mut state, "417", "geass-transfer", 1, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_copy_no_enemy_ability() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "85"), Some(0), Some(2), false), (card(&data, "84677"), Some(1), Some(2), false)], 7);
        pendp(&mut state, "85", "copy-ability", 1, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
        let (stars, _, winners, _) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2]);
        assert_eq!(winners, vec![0, 1]);
    }

    #[test]
    fn batch_steal_up_no_robable() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "31"), Some(0), Some(2), false), (card(&data, "727"), Some(1), Some(5), false)], 7);
        pendp(&mut state, "31", "steal-up-to-3-stars", 1, vec![("maxStars", 2)], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_alluka_no_destroyed() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-52425"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false)], 7);
        pendp(&mut state, "mal-52425", "alluka-trade-revive", 1, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_bankai_no_source() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "5", "bankai", 1, vec![("extraMana", 0)], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_marco_no_healable() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-9323"), Some(0), None, false), (card(&data, "40"), Some(0), None, false)], 7);
        pendp(&mut state, "mal-9323", "marco-heal", 2, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
        let (_, _, winners, _) = snap(&data, &game);
        assert_eq!(winners, vec![0, 0]);
    }

    #[test]
    fn batch_garou_no_target() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89277"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        pendp(&mut state, "89277", "garou-hunt", 2, vec![("starsLimit", 3)], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
        let (stars, destroyed, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![2, 5]);
        assert_eq!(destroyed, vec![false, false]);
    }

    #[test]
    fn batch_pay5_no_saldo() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "138102"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].price = Some(19);
        pendp(&mut state, "138102", "pay5-delete-any", 1, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
        assert_eq!(game.money_bonus, [0, 0]);
    }

    #[test]
    fn batch_revive_no_destroyed() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "126071"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "126071", "revive-own-destroyed", 1, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_send_last_won_no_gift() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "724"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "724", "send-last-won", 0, vec![], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [3, 3]);
    }

    #[test]
    fn batch_crush_no_target() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "53901"), Some(0), Some(4), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        game.mana = [5, 5];
        game.max_mana = [5, 5];
        pendp(&mut state, "53901", "crush-below", 5, vec![("starsLimit", 3)], "unlimited");
        assert_blocked(&data, &mut game, &mut state, seed_state, [5, 5]);
        let (stars, destroyed, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![4, 5]);
        assert_eq!(destroyed, vec![false, false]);
    }
}

#[cfg(test)]
mod batch23_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Jugador 1", "Jugador 2"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, astate, seed_state)
    }

    fn snap(data: &GameData, game: &Game) -> (Vec<i64>, Vec<bool>, Vec<i64>, Vec<i64>) {
        let mut stars = Vec::new();
        let mut destroyed = Vec::new();
        let mut winners = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if i >= game.openings.len() { break; }
            let pid = r.winner.or(r.destroyed_owner).unwrap_or(0);
            let mut rc = r.clone();
            stars.push(card_stars(data, game, &game.openings[i], pid, &mut rc));
            destroyed.push(r.destroyed);
            winners.push(r.winner.map(|w| w as i64).unwrap_or(-1));
        }
        (stars, destroyed, winners, game.money_bonus.to_vec())
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut map = std::collections::HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility { id: id.into(), effect: effect.into(), label: String::new(), desc: String::new(), mana: Some(mana), params: map, limit: limit.into(), trigger: "manual".into() });
    }

    fn lcg(seed_state: u64) -> impl FnMut() -> f64 {
        let mut s = seed_state;
        move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 }
    }

    fn fab(data: &mut GameData, id: &str, effect: &str) {
        if let Some(a) = data.abilities.get_mut(id) {
            a.effect = effect.to_string();
            a.params = None;
        }
    }

    #[test]
    fn batch_pending_destroyed() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-245"), None, Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].destroyed = true;
        game.results[0].destroyed_owner = Some(0);
        game.results[0].destroyed_price = Some(1);
        pendp(&mut state, "mal-245", "silence-rival", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana, [3, 3]);
        assert!(!state.silenced[1]);
    }

    #[test]
    fn batch_pending_cookie() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].flags.insert("cookie".to_string(), 1);
        pendp(&mut state, "40", "silence-rival", 1, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana, [3, 3]);
        assert!(!state.silenced[1]);
    }

    #[test]
    fn batch_rival_minus2_best() {
        let mut data = GameData::load();
        fab(&mut data, "40", "rival-minus2-best");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "62"), Some(1), Some(5), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, destroyed, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3, 3]);
        assert_eq!(destroyed, vec![false, false, false]);
    }

    #[test]
    fn batch_money_per_rival() {
        let mut data = GameData::load();
        fab(&mut data, "40", "money-per-rival");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "62"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.money_bonus, [6, 0]);
    }

    #[test]
    fn batch_steal_1_euro() {
        let mut data = GameData::load();
        fab(&mut data, "40", "steal-1-euro");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].price = Some(3);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.money_bonus, [1, -1]);
    }

    #[test]
    fn batch_minus1_rival_men() {
        let mut data = GameData::load();
        fab(&mut data, "40", "minus1-rival-men");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "62"), Some(1), Some(3), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "727"), Some(1), Some(2), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        let (stars, _, _, _) = snap(&data, &game);
        assert_eq!(stars, vec![2, 2, 3, 1]);
    }

    #[test]
    fn batch_half_fire_next() {
        let mut data = GameData::load();
        fab(&mut data, "40", "half-fire-next");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.discount_next, [1, 0]);
        assert_eq!(state.bonus_next, [1, 0]);
        assert_eq!(state.bonus_next_label[0], "Ambidextro");
    }

    #[test]
    fn batch_bonus2_next() {
        let mut data = GameData::load();
        fab(&mut data, "40", "bonus2-next");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(state.bonus_next, [2, 0]);
        assert_eq!(state.bonus_next_label[0], "Geass");
    }

    #[test]
    fn batch_mana_regen_on_buy() {
        let mut data = GameData::load();
        fab(&mut data, "40", "mana-regen-on-buy");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.mana[0] = 1;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.mana, [2, 3]);
    }
}

#[cfg(test)]
mod batch27_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>, seed_val: u64) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn fab(data: &mut GameData, id: &str, effect: &str) {
        let a = data.abilities.get_mut(id).unwrap();
        a.effect = effect.to_string();
        a.params = None;
        a.label = None;
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        state.history.iter().map(|e| history_text(e, &players)).collect()
    }

    #[test]
    fn batch_buy_simple() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "84677"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «Corte divino» con Yato",
            "Ronda 1 · Ana compró Yato (Noragami) por 1 €",
        ]);
    }

    #[test]
    fn batch_unsold() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "22037"), None, Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].unsold = true;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec!["Ronda 1 · Sin vender: Hitagi Senjougahara"]);
    }

    #[test]
    fn batch_buy_luffy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «Gomu Gomu» con Luffy Monkey",
            "Ronda 1 · Ana compró Luffy Monkey (ONE PIECE) por 1 €",
        ]);
    }

    #[test]
    fn batch_buy_kamusari() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "727"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana guarda «Kamusari» de Shanks para usarla cuando quiera",
            "Ronda 1 · Ana compró Shanks (ONE PIECE) por 1 €",
        ]);
    }

    #[test]
    fn batch_negate_auto() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        state.negate_armed[1] = true;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Oscuridad de Beto anula «Gomu Gomu» de Luffy Monkey",
            "Ronda 1 · Ana compró Luffy Monkey (ONE PIECE) por 1 €",
        ]);
    }

    #[test]
    fn batch_dice_stars_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-10138"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «Instinto de batalla» con Thorfinn",
            "Ronda 1 · Ana tiró un 1d6 con «Instinto de batalla» (Thorfinn): ¡+6★ y escudo!",
            "Ronda 1 · Ana compró Thorfinn (Vinland Saga) por 1 €",
        ]);
    }

    #[test]
    fn batch_income_end() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "94"), Some(1), Some(3), false), (card(&data, "89362"), Some(0), Some(2), false)], 7);
        game.index = 1;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 2 · Ana activa «Capricho de diosa» con Aqua",
            "Ronda 2 · Ana compró Aqua (KONOSUBA -God's blessing on this wonderful world!) por 1 €",
            "Ronda 2 · Ana gana 2 € con «Capricho de diosa» (Aqua) al acabar la puja",
        ]);
        assert_eq!(game.money_bonus, [2, 0]);
    }

    #[test]
    fn batch_senku_end() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "124142"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.index = 1;
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 2 · Beto activa «La más importante» con Asuka Langley Souryuu",
            "Ronda 2 · Beto compró Asuka Langley Souryuu (Neon Genesis Evangelion) por 1 €",
            "Ronda 2 · Ana genera 1 maná (actual y máximo) con «Mente científica» (Senkuu Ishigami) pero gasta 2 € al acabar la puja",
        ]);
        assert_eq!(game.money_bonus, [-2, 0]);
        assert_eq!(game.mana, [4, 3]);
    }

    #[test]
    fn batch_invoke_same() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-138312"), Some(0), Some(2), false), (card(&data, "136844"), None, Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «Sintonía» con Ritsuka Uenoyama",
            "Ronda 3 · Ana aumenta su maná máximo en 1 con «Voz» (Mafuyu Satou)",
            "Ronda 3 · Ana activa «Voz» con Mafuyu Satou",
            "Ronda 1 · Ana invoca a Mafuyu Satou (given)",
        ]);
    }

    #[test]
    fn batch_delete_auto() {
        let mut data = GameData::load();
        fab(&mut data, "40", "delete-random-rival");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «undefined» con Luffy Monkey",
            "Ronda 2 · Ana borró Asuka Langley Souryuu de Beto",
        ]);
        assert!(game.results[1].destroyed);
    }

    #[test]
    fn batch_protect_most() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40881"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].price = Some(5);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «Defensa total» con Mikasa Ackerman",
            "Ronda 2 · Ana protegió Luffy Monkey",
        ]);
    }

    #[test]
    fn batch_transform_auto() {
        let mut data = GameData::load();
        fab(&mut data, "40", "transform-own");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "62"), Some(0), Some(2), false), (card(&data, "727"), Some(0), Some(2), false), (card(&data, "94"), None, Some(3), false)], 7);
        game.index = 4;
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana activa «undefined» con Luffy Monkey",
            "Ronda 3 · Ana transforma: Shanks → Asuka Langley Souryuu",
        ]);
    }

    #[test]
    fn batch_team_plus() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "126824"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana usa «Elixir» (Maomao): todo su equipo gana 1★",
            "Ronda 1 · Ana activa «Elixir» con Maomao",
            "Ronda 1 · Ana compró Maomao (The Apothecary Diaries) por 1 €",
        ]);
    }

    #[test]
    fn batch_satan_gold() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "9377"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(texts(&state), vec![
            "Ronda 1 · Ana gana 10 € con «Campeón del pueblo» (Mr. Satan) al comprarlo",
            "Ronda 1 · Ana activa «Campeón del pueblo» con Mr. Satan",
            "Ronda 1 · Ana compró Mr. Satan (Dragon Ball Z) por 1 €",
        ]);
    }

    fn he(t: &str) -> HistoryEntry {
        HistoryEntry { typ: t.to_string(), pid: Some(0), target_pid: Some(1), round: 3, label: Some("Etiqueta".to_string()), ..Default::default() }
    }

    #[test]
    fn batch_formatter_samples() {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        let f = |e: &HistoryEntry| history_text(e, &players);
        let mut e = he("law-swap");
        e.name = Some("A".into()); e.second_name = Some("B".into());
        assert_eq!(f(&e), "Ronda 3 · Ana intercambia a A por B de Beto");
        let mut e = he("steal-star");
        e.name = Some("X".into()); e.amount = Some(-2);
        assert_eq!(f(&e), "Ronda 3 · Ana quita 2 punto(s) a la mejor carta del rival con «Etiqueta» (X)");
        let e2 = he("steal-star");
        assert_eq!(f(&e2), "Ronda 3 · Ana roba 1★ con «Etiqueta» (undefined)");
        let mut e = he("zerotwo-coin");
        e.name = Some("Y".into()); e.bonus = Some(1);
        assert_eq!(f(&e), "Ronda 3 · Ana con «Etiqueta» elimina una carta al azar, elimina a Y de Beto y Hiro le da +1★");
        let mut e = he("izuku-coin");
        e.name = Some("Z".into());
        assert_eq!(f(&e), "Ronda 3 · Ana tira la moneda con «Etiqueta» (Z): cruz, sin suerte");
        let mut e = he("reroll");
        e.label = None; e.name = Some("Z".into());
        assert_eq!(f(&e), "Ronda 3 · Ana usa «Velocidad del rayo» y cambia la carta: Z");
        let mut e = he("divide");
        e.name = Some("Z".into()); e.from = Some(5); e.to = Some(2);
        assert_eq!(f(&e), "Ronda 3 · Ana divide las estrellas de Z de Beto con «Etiqueta»: 5★ → 2★");
        let mut e = he("purge");
        e.count = Some(2); e.names = Some("A, B".into());
        assert_eq!(f(&e), "Ronda 3 · Ana destruye con «Etiqueta» las cartas invocadas/robadas del rival (2): A, B");
        let mut e = he("split-money");
        e.amount0 = Some(7); e.amount1 = Some(6);
        assert_eq!(f(&e), "Ronda 3 · Ana divide el dinero con «Etiqueta»: 7 € / 6 €");
        let e = he("change");
        assert_eq!(f(&e), "Ronda 3 · Resultado cambiado (vuelve a estar en juego)");
        let e = he("kazuma");
        assert_eq!(f(&e), "Ronda 3 · Ana gana 1 € de Kazuma al empezar la puja");
        let mut e = he("wiz-invoke");
        e.name = Some("W".into());
        assert_eq!(f(&e), "Ronda 3 · Ana invoca a W con «Etiqueta» pagando 5 €");
        let mut e = he("buy");
        e.name = Some("N".into()); e.price = Some(0); e.free = true;
        assert_eq!(f(&e), "Ronda 3 · Ana compró N por 0 € ∞ (dinero infinito)");
        let mut e = he("yumeko-roll");
        e.amount = Some(13); e.won = true; e.needed = Some(13); e.stars = Some(10); e.sides = Some(13);
        assert_eq!(f(&e), "Ronda 3 · Ana usa «Etiqueta»: tira 1d13 y sale 13 ¡13! Gana 10 estrellas y un escudo.");
        let mut e = he("alluka");
        e.name = Some("A".into()); e.sacrifice_name = Some("S".into());
        assert_eq!(f(&e), "Ronda 3 · Ana usa «Etiqueta»: revive a A y muere S");
        let mut e = he("coin");
        e.name = Some("Coin".into()); e.coin = Some("cruz".into());
        assert_eq!(f(&e), "Ronda 3 · Ana lanzó la moneda con Coin: ¡cruz!");
        let mut e = he("coin-delete");
        e.name = Some("D".into()); e.coin = Some("cara".into());
        assert_eq!(f(&e), "Ronda 3 · Ana eliminó a D de Beto (moneda: cara)");
        let mut e = he("ability");
        e.name = Some("A".into());
        assert_eq!(f(&e), "Ronda 3 · Ana gana la habilidad «Etiqueta» con A");
        let mut e = he("extend");
        e.amount = Some(2);
        assert_eq!(f(&e), "Ronda 3 · Ana amplía la subasta con «Etiqueta» (+2 hueco(s) para cada jugador)");
        let mut e = he("osaka");
        e.name = Some("O".into());
        assert_eq!(f(&e), "");
    }
}

#[cfg(test)]
mod batch28_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>, seed_val: u64) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        state.history.iter().map(|e| history_text(e, &players)).collect()
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        state.pending[0].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: String::new(), desc: String::new(),
            mana: Some(mana), params: params.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting { pid, effect: effect.to_string(), label: String::new(), desc: String::new(), source_id: Some(source_id.to_string()), phase: None, params: std::collections::HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() }
    }

    #[test]
    fn batch_guts_shield() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40882"), Some(0), Some(2), false), (card(&data, "422"), Some(1), Some(3), true)], 7);
        pendp(&mut state, "40882", "retumbar", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        drain_pending_history(&mut state, &mut game);
        assert_eq!(texts(&state)[0], "Ronda 1 · el escudo de Guts se rompe: gana 2★");
        assert!(!game.results[1].shield);
    }

    #[test]
    fn batch_shanks_shield() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40882"), Some(0), Some(2), false), (card(&data, "727"), Some(1), Some(3), true)], 7);
        pendp(&mut state, "40882", "retumbar", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        drain_pending_history(&mut state, &mut game);
        assert_eq!(texts(&state)[0], "Ronda 1 · el escudo de Shanks se rompe y absorbe el daño");
        assert!(!game.results[1].shield);
    }

    #[test]
    fn batch_cookie_restore() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "1012"), Some(0), Some(2), false), (card(&data, "40"), Some(1), Some(1), false)], 7);
        game.results[1].flags.insert("cookie".to_string(), 1);
        game.results[1].flags.insert("cookieBy".to_string(), 0);
        game.results[1].flags.insert("cookieStarsLost".to_string(), 3);
        let mut rng = || 0.5;
        clear_won_result(&data, &mut game, 0, &mut rng);
        drain_pending_history(&mut state, &mut game);
        assert_eq!(texts(&state), vec!["Ronda 2 · al morir Majin Buu, Luffy Monkey de Beto deja de ser galleta y recupera sus estrellas"]);
        assert_eq!(game.results[1].stars, Some(4));
    }

    #[test]
    fn batch_quint_win() {
        let data = GameData::load();
        let ids = ["mal-161470", "126372", "126373", "126374", "126375"];
        let mut cards: Vec<(CardData, Option<usize>, Option<i64>, bool)> = ids.iter().map(|id| (card(&data, id), Some(0), Some(2), false)).collect();
        cards.push((card(&data, "94"), Some(1), Some(3), false));
        let (mut game, mut state, _seed) = setup(&data, cards, 7);
        assert_eq!(refresh_quint_win(&mut game, &mut state), Some(0));
        assert_eq!(game.instant_winner, Some(0));
        assert_eq!(texts(&state), vec!["Ronda 6 · Ana reúne a las cinco quintillizas y gana la partida"]);
    }

    #[test]
    fn batch_zerotwo_coin() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "124381"), Some(0), Some(3), false), (card(&data, "mal-155678"), Some(0), Some(2), false), (card(&data, "40"), Some(1), Some(2), false)], 1000);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        drain_pending_history(&mut state, &mut game);
        let t = texts(&state);
        assert!(t.iter().any(|x| x == "Ronda 3 · Ana con «¿A quién mato hoy?» elimina una carta al azar, elimina a Luffy Monkey de Beto y Hiro le da +1★"), "textos: {:?}", t);
        assert!(game.results[2].destroyed);
    }

    #[test]
    fn batch_law_swap() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "13767"), Some(0), Some(4), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "law-swap", "13767");
        t.phase = Some("first".to_string());
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        let tx = texts(&state);
        assert_eq!(tx.last().map(|s| s.as_str()), Some("Ronda 2 · Ana intercambia a Asuka Langley Souryuu por Luffy Monkey de Beto"));
        assert_eq!(game.results[1].winner, Some(1));
        assert_eq!(game.results[2].winner, Some(0));
    }

    #[test]
    fn batch_garou() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89277"), Some(0), Some(2), false), (card(&data, "40"), Some(1), Some(2), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "garou-hunt", "89277");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 2 · Ana usa «» sobre Luffy Monkey de Beto: eliminada (2★, límite 3★)"]);
    }

    #[test]
    fn batch_deathnote() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "80"), Some(0), Some(2), false), (card(&data, "40"), Some(1), Some(3), false), (card(&data, "94"), Some(1), Some(2), false)], 7);
        state.protected_ids[1].push("40".to_string());
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "death-note", "80");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 1 · la protección de Luffy Monkey absorbe el golpe: gana 2★", "Ronda 3 · Ana elimina a Asuka Langley Souryuu de Beto con «»"]);
    }

    #[test]
    fn batch_marco_heal() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-9323"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(1), false)], 7);
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "marco-heal", "mal-9323");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 2 · Ana usa «» y cura a Luffy Monkey (+4★)"]);
    }

    #[test]
    fn batch_explosion_auto() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89361"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        drain_pending_history(&mut state, &mut game);
        let t = texts(&state);
        assert!(t.iter().any(|x| x.contains("💥Explosión! Ana borró a")), "textos: {:?}", t);
        assert_eq!([game.results[1].destroyed, game.results[2].destroyed].iter().filter(|d| **d).count(), 1);
    }

    #[test]
    fn batch_geass() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "417"), Some(0), Some(3), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(4), false)], 7);
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "geass-transfer", "417");
        t.phase = Some("ally".to_string());
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 3 · Ana usa «»: Luffy Monkey gana 1★ y Asuka Langley Souryuu de Beto pierde 1★"]);
    }

    #[test]
    fn batch_nobara_invoked() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "133700"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[1].push(crate::state::InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(4), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut rng = lcg(seed_state);
        let t = tgt(0, "nobara-sting", "133700");
        assert!(matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana inflige 2 de daño con «» a Zoro Roronoa de Beto"]);
        assert_eq!(game.invoked[1][0].stars, Some(2));
    }
}

#[cfg(test)]
mod batch30_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>, seed_val: u64) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        state.history.iter().map(|e| history_text(e, &players)).collect()
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, label: &str, params: Vec<(&str, i64)>, limit: &str) {
        state.pending[0].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: label.to_string(), desc: String::new(),
            mana: Some(mana), params: params.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting { pid, effect: effect.to_string(), label: String::new(), desc: String::new(), source_id: Some(source_id.to_string()), phase: None, params: std::collections::HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() }
    }

    #[test]
    fn batch_bankai_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "5"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "5", "bankai", 1, "Bankai", vec![("extraMana", 0)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Bankai» (Ichigo Kurosaki, uso 1): +1★"]);
        assert_eq!(game.results[0].stars, Some(3));
    }

    #[test]
    fn batch_titan_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "46494"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "46494", "titan-form", 3, "Titán Colosal", vec![("mult", 3)], "oncePerGame");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Titán Colosal» con Armin Arlert: 2★ ×3"]);
        assert_eq!(game.results[0].stars, Some(6));
    }

    #[test]
    fn batch_retumbar_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40882"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(1), false), (card(&data, "62"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "40882", "retumbar", 2, "Retumbar", vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Retumbar»: 2 carta(s) del rival pierden 1 estrella(s)"]);
        assert!(game.results[1].destroyed);
        assert_eq!(game.results[2].stars, Some(2));
    }

    #[test]
    fn batch_yumeko_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121889"), Some(0), Some(3), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "121889", "yumeko-roll", 1, "Ruleta", vec![("sides", 13), ("needed", 13), ("stars", 10)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Ruleta»: tira 1d13 y sale 12"]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_karasuma_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-73881"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[0].push(crate::state::InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        pendp(&mut state, "mal-73881", "karasuma-drill", 3, "Entrenamiento intensivo", vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Entrenamiento intensivo»: +1 estrella(s) a todo su equipo (3 cartas)"]);
        assert_eq!(game.invoked[0][0].star_delta, 1);
    }

    #[test]
    fn batch_crush_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "53901"), Some(0), Some(4), false), (card(&data, "40"), Some(1), Some(2), false), (card(&data, "94"), Some(1), Some(5), false)], 7);
        game.mana = [5, 5];
        game.max_mana = [5, 5];
        pendp(&mut state, "53901", "crush-below", 5, "Lluvia de meteoros", vec![("starsLimit", 3)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Lluvia de meteoros» y destruye 1 carta(s) del rival (límite 3★)"]);
        assert!(game.results[1].destroyed);
    }

    #[test]
    fn batch_galaxy_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "6356"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(4), false), (card(&data, "40"), Some(1), Some(2), false), (card(&data, "727"), Some(1), Some(3), false)], 7);
        state.protected_ids[1].push("727".to_string());
        pendp(&mut state, "6356", "galaxy-impact", 2, "Onda Hamon", vec![("damage", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · la protección de Shanks absorbe el golpe", "Ronda 1 · Ana usa «Onda Hamon»: todas las cartas vivas de Beto pierden 1 estrella(s)"]);
        assert_eq!(game.results[1].stars, Some(3));
        assert_eq!(game.results[2].stars, Some(1));
        assert_eq!(game.results[3].stars, Some(3), "la protección absorbe (Shanks no gana bono con Kamusari)");
    }

    #[test]
    fn batch_bakugou_aoe_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "88892"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(4), false), (card(&data, "40"), Some(1), Some(3), false)], 7);
        game.mana = [5, 5];
        game.max_mana = [5, 5];
        state.protected_ids[1].push("40".to_string());
        pendp(&mut state, "88892", "bakugou-dice", 4, "Sudor explosivo", vec![("sides", 2), ("aoe", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        let ts = texts(&state);
        assert_eq!(ts.len(), 2);
        assert_eq!(ts[0], "Ronda 1 · la protección de Luffy Monkey absorbe el golpe: gana 2★");
        assert!(ts[1].starts_with("Ronda 1 · Ana usa «Sudor explosivo» sobre undefined de Beto: 1d2 = "), "texto: {}", ts[1]);
        assert_eq!(game.results[2].stars, Some(5), "la protegida absorbe y da +2★");
    }

    #[test]
    fn batch_final_flash_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "913"), Some(0), Some(3), false), (card(&data, "94"), Some(1), Some(4), false), (card(&data, "40"), Some(1), Some(3), false), (card(&data, "727"), Some(1), Some(3), false)], 7);
        state.protected_ids[1].push("727".to_string());
        let mut rng = lcg(seed_state);
        let mut t = tgt(0, "final-flash", "913");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(texts(&state), vec!["Ronda 1 · la protección de Shanks absorbe el golpe", "Ronda 2 · Ana usa «» sobre Asuka Langley Souryuu de Beto: pierde 2 estrella(s) y 1 carta(s) más del rival pierden 1"]);
        assert_eq!(game.results[1].stars, Some(2));
        assert_eq!(game.results[2].stars, Some(2));
        assert_eq!(game.results[3].stars, Some(3), "la protección absorbe (Shanks no gana bono con Kamusari)");
    }
}

#[cfg(test)]
mod batch31_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>, seed_val: u64) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        state.history.iter().map(|e| history_text(e, &players)).collect()
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, label: &str, params: Vec<(&str, i64)>, limit: &str) {
        state.pending[0].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: label.to_string(), desc: String::new(),
            mana: Some(mana), params: params.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn stock_label(data: &GameData, id: &str) -> String {
        ability_for(data, &card(data, id), None).and_then(|a| a.label.clone()).unwrap_or_default()
    }

    fn any_contains(state: &AbilityState, needle: &str) -> bool {
        texts(state).iter().any(|t| t.contains(needle))
    }

    #[test]
    fn batch31_extend_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "176754"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "176754");
        pendp(&mut state, "176754", "extend-slots", 0, &lab, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "amplía la subasta con «"), "textos: {:?}", texts(&state));
        assert!(any_contains(&state, "(+1 hueco(s) para cada jugador)"));
    }

    #[test]
    fn batch31_silence_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-245"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "mal-245");
        pendp(&mut state, "mal-245", "silence-rival", 2, &lab, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "silencia a Beto con «"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_purge_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        pendp(&mut state, "40", "purge-invoked", 1, "Purga", vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "destruye con «Purga» las cartas invocadas/robadas del rival (1): Zoro Roronoa"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_saitama_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "73935"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "40"), Some(1), Some(5), false)], 7);
        let lab = stock_label(&data, "73935");
        pendp(&mut state, "73935", "saitama-punch", 3, &lab, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "elimina con «"), "textos: {:?}", texts(&state));
        assert!(any_contains(&state, "Luffy Monkey de Beto, su carta más fuerte"));
    }

    #[test]
    fn batch31_split_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-725"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[1].price = Some(3);
        game.results[2].price = Some(6);
        let lab = stock_label(&data, "mal-725");
        pendp(&mut state, "mal-725", "split-money", 3, &lab, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "divide el dinero con «"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_darkness_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "89363"), Some(0), Some(2), false), (card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "89363");
        pendp(&mut state, "89363", "protect-all-destroy-self", 1, &lab, vec![("shield", 1)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        drain_pending_history(&mut state, &mut game);
        assert!(any_contains(&state, "protege a todo su equipo con «"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_reze_coin_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "148740"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "148740");
        pendp(&mut state, "148740", "coin-steal-money", 1, &lab, vec![("amount", 5), ("loseAmount", 2)], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "lanzó la moneda con «"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_mai_expand_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "127222"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "127222");
        pendp(&mut state, "127222", "expand-team-slot", 2, &lab, vec![], "oncePerGame");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(any_contains(&state, "con Mai Sakurajima: +1 hueco(s) de equipo"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_steal_mana_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "133676"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let lab = stock_label(&data, "133676");
        pendp(&mut state, "133676", "steal-mana", 1, &lab, vec![("amount", 2)], "oncePerGame");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        drain_pending_history(&mut state, &mut game);
        assert!(any_contains(&state, "roba 2 de maná a Beto con «"), "textos: {:?}", texts(&state));
    }

    #[test]
    fn batch31_peek_use_log() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        pendp(&mut state, "40", "peek-next", 1, "Mirada", vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana usa «Mirada»"]);
    }
}

#[cfg(test)]
mod batch45_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>,
        seed_val: u64,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let state = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, state, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        state.history.iter().map(|e| history_text(e, &["Ana".to_string(), "Beto".to_string()])).collect()
    }

    #[test]
    fn batch45_rollback_current_round() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.snapshots.len(), 1);
        game.index = 1;
        game.mana = [1, 1];
        game.results[0].stars = Some(9);
        assert!(rollback_current(&mut game, &mut state));
        assert_eq!(game.index, 0);
        assert_eq!(game.mana, [3, 3]);
        assert!(game.results[0].winner.is_none());
        assert!(game.results[0].stars.is_none());
        assert_eq!(game.bids[0], [1, 1]);
        assert!(state.snapshots.is_empty());
        let last = state.history.last().unwrap();
        assert_eq!(last.typ, "change");
        assert_eq!(last.round, 1);
        assert!(!texts(&state).iter().any(|t| t.contains("compró")));
    }

    #[test]
    fn batch45_rollback_previous_keeps_earlier() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false), (card(&data, "62"), None, Some(3), false)], 7);
        let mut rng = lcg(seed_state);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        game.index = 1;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert_eq!(state.snapshots.len(), 2);
        game.mana = [0, 0];
        assert!(rollback_to(&mut game, &mut state, 1));
        assert_eq!(game.results[0].winner, Some(0));
        assert!(game.results[1].winner.is_none());
        assert_eq!(game.index, 1);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(state.snapshots.len(), 1);
    }

    #[test]
    fn batch45_rollback_no_snapshot_noop() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false)], 7);
        assert!(!rollback_current(&mut game, &mut state));
        assert_eq!(game.mana, [3, 3]);
    }
}

#[cfg(test)]
mod batch32_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>, bool)>, seed_val: u64) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut seed_state: u64 = seed_val;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let mut astate = AbilityState::new();
        for (i, (c, winner, stars, shield)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: *stars, shield: *shield, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = &mut astate;
        (game, astate, seed_state)
    }

    fn texts(state: &AbilityState) -> Vec<String> {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        state.history.iter().map(|e| history_text(e, &players)).collect()
    }

    #[test]
    fn batch32_discard_nanami() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "133704"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.results[0].price = Some(3);
        let mut rng = || 0.5;
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 0, &mut rng), Some(3));
        assert!(game.results[0].destroyed);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana descartó a Kento Nanami y recuperó lo pagado"]);
    }

    #[test]
    fn discard_nanami_blocked_by_anya_does_not_refund_or_repeat() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![
            (card(&data, "133704"), Some(0), Some(2), false),
            (card(&data, "138100"), Some(1), Some(3), false),
        ], 7);
        game.results[0].price = Some(3);
        let mut rng = || 0.5;
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 0, &mut rng), None);
        assert_eq!(game.results[0].winner, Some(0));
        assert!(!game.results[0].destroyed);
        assert_eq!(game.results[0].price, Some(3));
        assert_eq!(game.money_bonus, [0, 0]);
        assert!(state.history.is_empty());
    }

    #[test]
    fn discard_nanami_refunds_the_actual_payer() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![
            (card(&data, "133704"), Some(0), Some(2), false),
            (card(&data, "94"), Some(1), Some(3), false),
        ], 7);
        game.results[0].price = Some(3);
        game.results[0].paid_by = Some(1);
        let mut rng = || 0.5;
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 0, &mut rng), Some(3));
        assert!(game.results[0].destroyed);
        assert_eq!(game.money_bonus, [0, 0]);
    }

    #[test]
    fn discard_nanami_allowed_while_bidding_even_if_silenced() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![
            (card(&data, "133704"), Some(0), Some(2), false),
            (card(&data, "94"), Some(1), Some(3), false),
        ], 7);
        game.index = 1;
        game.results[1].winner = None;
        game.results[1].price = None;
        state.turn_active = 1;
        state.silenced[0] = true;
        let mut rng = || 0.5;
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 0, &mut rng), Some(1));
        assert!(game.results[0].destroyed);
    }

    #[test]
    fn batch32_discard_absent() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.5;
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 0, &mut rng), None);
        assert_eq!(game.money_bonus, [0, 0]);
        assert!(state.history.is_empty());
    }

    #[test]
    fn batch32_izuku_heads_slot() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "89028"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.0f64;
        assert!(pass_turn_izuku_coin(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(game.results[0].stars, Some(3));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana tira la moneda con «Plus Ultra» (Izuku Midoriya): ¡cara, +1★!"]);
    }

    #[test]
    fn batch32_izuku_tails() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "89028"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.9f64;
        assert!(pass_turn_izuku_coin(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(game.results[0].stars, Some(2));
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana tira la moneda con «Plus Ultra» (Izuku Midoriya): cruz, sin suerte"]);
    }

    #[test]
    fn batch32_izuku_invoked() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "89028"), stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut rng = || 0.0f64;
        assert!(pass_turn_izuku_coin(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(game.invoked[0][0].star_delta, 1);
    }

    #[test]
    fn batch32_izuku_absent() {
        let data = GameData::load();
        let (mut game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let mut rng = || 0.0f64;
        assert!(!pass_turn_izuku_coin(&data, &mut game, &mut state, 0, &mut rng));
        assert!(state.history.is_empty());
    }

    #[test]
    fn batch32_change_log() {
        let data = GameData::load();
        let (game, mut state, _) = setup(&data, vec![(card(&data, "40"), Some(0), Some(2), false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        log_change(&mut state, &game);
        assert_eq!(texts(&state), vec!["Ronda 1 · Resultado cambiado (vuelve a estar en juego)"]);
    }
}

// Devuelve a la lista las habilidades manuales repetibles de las cartas vivas
// (ganadas e invocadas) que ya se usaron; espejo de renderAbilities del JS.
pub fn refresh_manual_pendings(data: &GameData, game: &Game, state: &mut AbilityState) {
    for pid in 0..2 {
        let mut cards: Vec<CardData> = Vec::new();
        for (i, r) in game.results.iter().enumerate() {
            if r.winner == Some(pid) && !r.destroyed {
                if let Some(o) = game.openings.get(i) {
                    cards.push(o.clone());
                }
            }
        }
        for inv in &game.invoked[pid] {
            if !inv.destroyed {
                cards.push(inv.card.clone());
            }
        }
        for card in cards {
            let id = card.id_string();
            let Some(ab) = ability_for(data, &card, None) else { continue };
            if ab.trigger != "manual" {
                continue;
            }
            if state.pending[pid].iter().any(|p| p.id == id && p.effect == ab.effect) {
                continue;
            }
            if ab.limit == "oncePerGame" && game.results.iter().any(|r| has_used_once(r, &ab.effect)) {
                continue;
            }
            state.pending[pid].push(PendingAbility {
                id,
                effect: ab.effect.clone(),
                label: ab.label.clone().unwrap_or_else(|| card.name.clone()),
                desc: ab.desc.clone(),
                mana: ab.mana,
                params: ab.params.clone(),
                limit: ab.limit.clone(),
                trigger: ab.trigger.clone(),
            });
        }
    }
}

// Resuelve la puja ciega de la ronda actual: empate -> sin vender; si no, gana
// la puja mayor (con Infinito de Gojou el ganador no paga) y se aplican los
// efectos de fin de ronda. Compartido por cliente local, anfitrión y servidor.
pub fn resolve_blind_round(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
    let idx = game.index;
    let b0 = game.bids[idx][0];
    let b1 = game.bids[idx][1];
    if b0 == b1 {
        crate::state::mark_unsold(game, idx);
    } else {
        let w = if b0 > b1 { 0 } else { 1 };
        let free = state.active_infinite[w];
        if !crate::state::record_winner(game, w, idx, free) {
            crate::state::mark_unsold(game, idx);
        }
    }
    on_round_resolved(data, game, state, idx, rng);
    end_of_round_with_rng(data, game, state, rng);
    refresh_manual_pendings(data, game, state);
}

// turnActivePidForRound (app.js:2897-2901): abre el turno el perdedor de la
// ronda; sin ganador (sin vender o empate) se usa el contrario de turnFor.
fn turn_active_pid_for_round(game: &Game, index: usize) -> usize {
    if let Some(result) = game.results.get(index) {
        if let Some(winner) = result.winner {
            if winner == 0 || winner == 1 {
                return 1 - winner;
            }
        }
    }
    1 - crate::state::turn_for(game, index).unwrap_or(0)
}

// initResultsTurnPhase (app.js:2923-2930): fase de turno final sobre el ǧltimo
// resultado; los pendientes se conservan.
fn init_results_turn_phase(game: &Game, state: &mut AbilityState) {
    let Some(last) = game.results.len().checked_sub(1) else { return };
    state.turn_round = last as i64;
    state.turn_active = turn_active_pid_for_round(game, last);
    state.turn_passed = [false, false];
}

// Cierra la fase de turno: cuando ambos han pasado, abre la siguiente puja o
// marca el final si la baraja se agota o nadie puede pujar por la siguiente.
pub fn advance_round_if_both_passed(game: &mut Game, state: &mut AbilityState) -> bool {
    let idx = game.index;
    if game.results.get(idx).map(|r| !crate::state::is_resolved(r)).unwrap_or(true) {
        return false;
    }
    // goNext (app.js:6009): la victoria por las cinco quintillizas cierra la
    // partida antes de abrir la ronda siguiente.
    if refresh_quint_win(game, state).is_some() {
        if !game.finished {
            game.finished = true;
            init_results_turn_phase(game, state);
        }
        return true;
    }
    let next = idx + 1;
    let deck_end = next >= game.openings.len();
    let both_blocked = !deck_end && ![0usize, 1].iter().any(|&p| crate::state::can_player_win(game, p, next));
    if deck_end || both_blocked || crate::state::auction_over(game) {
        if !game.finished {
            game.finished = true;
            init_results_turn_phase(game, state);
        }
    } else {
        game.index = next;
        state.turn_passed = [false, false];
        state.turn_active = 0;
    }
    true
}

// ¿Tiene el jugador alguna habilidad manual utilizable (o descarte de Nanami)?
// Espejo de hasUsableManualForPid del JS para el auto-pasar.
pub fn has_usable_manual(data: &GameData, game: &Game, state: &AbilityState, pid: usize) -> bool {
    let has_nanami = game.results.iter().enumerate().any(|(i, r)| {
        r.winner == Some(pid) && !r.destroyed && game.openings.get(i).map(|o| o.id_string() == "133704").unwrap_or(false)
    });
    if has_nanami { return true; }
    if state.silenced[pid] { return false; }
    for pending in &state.pending[pid] {
        if !MANUAL_EFFECTS.contains(&pending.effect.as_str()) { continue; }
        if pending_source_destroyed(game, pid, &pending.id) { continue; }
        let cost = pending_mana_cost(data, game, state, pid, pending);
        if !state.is_unlimited[pid] && game.mana[pid] < cost { continue; }
        if let Some(si) = find_source_item(game, pid, &pending.id, false) {
            if pending.limit == "oncePerGame" && has_used_once(&game.results[si], &pending.effect) { continue; }
            if pending.limit == "oncePerRound" && has_used_round(&game.results[si], &pending.effect, state.turn_round) { continue; }
        }
        return true;
    }
    false
}

// Auto-pasar: mientras esté activa la fase de turno (ronda resuelta) o la fase
// final (partida acabada) y el jugador activo no tenga manuales utilizables ni
// Nanami, pasa su turno. Encadena ambos turnos y avanza ronda / pasa a puntos.
pub fn auto_pass_phase(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) -> bool {
    let mut changed = false;
    for _ in 0..6 {
        let resolved = game.results.get(game.index).map(crate::state::is_resolved).unwrap_or(false);
        if !(resolved || game.finished) { break; }
        if state.turn_passed.iter().all(|x| *x) { break; }
        if state.turn_active > 1 { break; }
        let pid = state.turn_active;
        if state.turn_passed[pid] { break; }
        if has_usable_manual(data, game, state, pid) { break; }
        if !pass_turn_phase(data, game, state, pid, rng) { break; }
        changed = true;
    }
    changed
}

// Pasa turno validando la fase: solo el jugador activo y una vez por ronda.
// Con la partida terminada (pantalla de resultados) solo alterna el turno,
// como passTurn en el JS: no avanza mǭs rondas.
pub fn pass_turn_phase(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let idx = game.index;
    let resolved = game.results.get(idx).map(|r| crate::state::is_resolved(r)).unwrap_or(false);
    if pid > 1 || !resolved || state.turn_active != pid || state.turn_passed[pid] {
        return false;
    }
    pass_turn_izuku_coin(data, game, state, pid, rng);
    state.silenced[pid] = false;
    if state.turn_passed[1 - pid] {
        if !game.finished {
            advance_round_if_both_passed(game, state);
        }
    } else {
        state.turn_active = 1 - pid;
    }
    true
}

#[cfg(test)]
mod turn_phase_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: false, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, AbilityState::new())
    }

    #[test]
    fn loser_is_turn_active_and_passed_reset() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        state.turn_passed = [true, true];
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [false, false]);
    }

    #[test]
    fn pass_turn_marks_without_izuku() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2)]);
        let mut rng = || 0.5f64;
        assert!(!pass_turn_izuku_coin(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_passed, [true, false]);
    }

    #[test]
    fn unsold_turn_active_other() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 2)]);
        game.results[0].unsold = true;
        state.turn_passed = [true, true];
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.turn_passed, [false, false]);
        assert_eq!(state.turn_active, 1);
    }

    #[test]
    fn pass_turn_phase_alternates_and_advances() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.results[1] = RoundResult::default();
        state.turn_active = 1;
        let mut rng = || 0.5f64;
        assert!(pass_turn_phase(&data, &mut game, &mut state, 1, &mut rng));
        assert_eq!(state.turn_active, 0);
        assert!(!pass_turn_phase(&data, &mut game, &mut state, 1, &mut rng));
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(game.index, 1);
        assert_eq!(state.turn_passed, [false, false]);
    }

    #[test]
    fn pass_turn_phase_requires_resolved_round() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 2)]);
        game.results[0] = RoundResult::default();
        state.turn_active = 0;
        let mut rng = || 0.5f64;
        assert!(!pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_passed, [false, false]);
    }

    #[test]
    fn finishing_initializes_final_turn_phase_with_loser() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.index = 1;
        state.turn_passed = [true, true];
        state.pending[0].push(PendingAbility {
            id: "40".to_string(), effect: "peek-next".to_string(), label: String::new(), desc: String::new(),
            mana: Some(1), params: HashMap::new(), limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert!(game.finished);
        assert_eq!(state.turn_round, 1);
        // Ganó el 1 en la ǧltima ronda: abre el turno el 0.
        assert_eq!(state.turn_active, 0);
        assert_eq!(state.turn_passed, [false, false]);
        // Los pendientes se conservan.
        assert_eq!(state.pending[0].len(), 1);
    }

    #[test]
    fn finishing_without_winner_uses_turn_for_fallback() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 2)]);
        game.results[0].unsold = true;
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert!(game.finished);
        // turnFor devuelve 0 (o null) con un solo opening: el turno es para el 1.
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [false, false]);
    }

    #[test]
    fn final_phase_pass_flips_turn_without_advancing() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.index = 1;
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert_eq!(state.turn_active, 0);
        let mut rng = || 0.5f64;
        assert!(!pass_turn_phase(&data, &mut game, &mut state, 1, &mut rng));
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [true, false]);
        assert!(pass_turn_phase(&data, &mut game, &mut state, 1, &mut rng));
        // El ǧltimo que pasa conserva el turno, como en la pantalla de resultados.
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [true, true]);
        assert_eq!(game.index, 1);
        assert!(game.finished);
    }

    #[test]
    fn final_phase_ability_only_for_turn_active() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (card(&data, "40882"), Some(1), 2),
            (card(&data, "94"), Some(0), 3),
            (card(&data, "40"), Some(1), 2),
        ]);
        game.index = 2;
        state.pending[1].push(PendingAbility {
            id: "40882".to_string(), effect: "retumbar".to_string(), label: String::new(), desc: String::new(),
            mana: Some(2), params: HashMap::new(), limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert_eq!(state.turn_active, 0);
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_err());
        assert_eq!(state.pending[1].len(), 1);
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_ok());
    }

    #[test]
    fn midgame_resolved_ability_only_for_turn_active() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (card(&data, "40882"), Some(1), 2),
            (card(&data, "94"), Some(0), 3),
        ]);
        assert!(!game.finished);
        state.pending[1].push(PendingAbility {
            id: "40882".to_string(), effect: "retumbar".to_string(), label: String::new(), desc: String::new(),
            mana: Some(2), params: HashMap::new(), limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        state.turn_active = 0;
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_err());
        assert_eq!(state.pending[1].len(), 1);
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_ok());
    }

    #[test]
    fn can_use_ability_now_checks_phase_and_silence() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (card(&data, "40"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
        ]);
        state.turn_active = 0;
        assert!(can_use_ability_now(&game, &state, 0, "retumbar"));
        assert!(!can_use_ability_now(&game, &state, 1, "retumbar"));
        assert!(!can_use_ability_now(&game, &state, 1, "discard-nanami"));
        state.silenced[0] = true;
        assert!(!can_use_ability_now(&game, &state, 0, "retumbar"));
        assert!(can_use_ability_now(&game, &state, 0, "discard-nanami"));

        game.index = 1;
        game.results[1] = RoundResult::default();
        state.silenced[0] = false;
        state.turn_active = 0;
        assert!(can_use_ability_now(&game, &state, 0, "peek-next"));
        assert!(can_use_ability_now(&game, &state, 1, "discard-nanami"));
        assert!(!can_use_ability_now(&game, &state, 0, "retumbar"));
        assert!(!can_use_ability_now(&game, &state, 1, "retumbar"));

        game.finished = true;
        state.turn_active = 1;
        assert!(can_use_ability_now(&game, &state, 1, "retumbar"));
        assert!(!can_use_ability_now(&game, &state, 0, "retumbar"));
        assert!(!can_use_ability_now(&game, &state, 0, "peek-next"));
        assert!(!can_use_ability_now(&game, &state, 2, "retumbar"));
    }

    #[test]
    fn final_phase_nanami_discard_only_for_turn_active() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "133704"), Some(1), 2), (card(&data, "40"), Some(1), 3)]);
        game.index = 1;
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert!(game.finished);
        assert_eq!(state.turn_active, 0);
        let mut rng = || 0.5f64;
        // No es su turno: no se descarta nada.
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 1, &mut rng), None);
        assert_eq!(game.results[0].winner, Some(1));
        assert_eq!(game.money_bonus, [0, 0]);
        // Tras pasar turno el 0, el 1 puede descartarla.
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 1, &mut rng), Some(1));
        assert!(game.results[0].destroyed);
        assert_eq!(game.money_bonus, [0, 0]);
    }

    #[test]
    fn quint_win_finishes_game_and_starts_final_phase() {
        let data = GameData::load();
        let ids = ["mal-161470", "126372", "126373", "126374", "126375"];
        let mut cards: Vec<(CardData, Option<usize>, i64)> = ids.iter().map(|id| (card(&data, id), Some(0), 2)).collect();
        cards.push((card(&data, "94"), Some(1), 3));
        let (mut game, mut state) = setup(&data, cards);
        // En la ronda 2 y con rondas por delante: la victoria por quintillizas
        // cierra la partida igual que goNext en el JS.
        game.index = 1;
        assert!(advance_round_if_both_passed(&mut game, &mut state));
        assert!(game.finished);
        assert_eq!(game.index, 1);
        assert_eq!(game.instant_winner, Some(0));
        assert_eq!(state.turn_round, 5);
        assert_eq!(state.turn_active, 0);
        assert_eq!(state.turn_passed, [false, false]);
    }

    #[test]
    fn resolve_blind_round_keeps_index_until_turns() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 2), (card(&data, "94"), None, 3)]);
        game.results[0] = RoundResult::default();
        game.bids[0] = [2, 1];
        let mut rng = || 0.5f64;
        resolve_blind_round(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.results[0].winner, Some(0));
        assert_eq!(game.results[0].price, Some(2));
        assert_eq!(game.index, 0);
    }

    #[test]
    fn refresh_manual_pendings_covers_won_and_invoked() {
        let data = GameData::load();
        let manual = data.characters.iter().find(|c| {
            data.abilities.contains_key(&c.id_string()) && ability_for(&data, c, None).map(|a| a.trigger == "manual").unwrap_or(false)
        }).unwrap().clone();
        let passive = data.characters.iter().find(|c| {
            ability_for(&data, c, None).map(|a| a.trigger != "manual").unwrap_or(true)
        }).unwrap().clone();
        // Carta ganada con habilidad manual: se re-añade una sola vez.
        let (game, mut state) = setup(&data, vec![(manual.clone(), Some(0), 2)]);
        refresh_manual_pendings(&data, &game, &mut state);
        assert_eq!(state.pending[0].iter().filter(|p| p.id == manual.id_string()).count(), 1);
        refresh_manual_pendings(&data, &game, &mut state);
        assert_eq!(state.pending[0].iter().filter(|p| p.id == manual.id_string()).count(), 1);
        // Invocada viva: su habilidad también está disponible.
        let (mut game2, mut state2) = setup(&data, vec![(passive, Some(0), 2)]);
        game2.invoked[0].push(crate::state::InvokedCard { flags: Default::default(), card: manual.clone(), stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        refresh_manual_pendings(&data, &game2, &mut state2);
        assert!(state2.pending[0].iter().any(|p| p.id == manual.id_string()));
        // Destruida: no vuelve y la fuente se detecta como destruida.
        game2.invoked[0][0].destroyed = true;
        state2.pending[0].clear();
        refresh_manual_pendings(&data, &game2, &mut state2);
        assert!(!state2.pending[0].iter().any(|p| p.id == manual.id_string()));
        assert!(pending_source_destroyed(&game2, 0, &manual.id_string()));
    }

    #[test]
    fn living_owned_only_counts_own_cards() {
        let data = GameData::load();
        let (mut game, _state) = setup(&data, vec![(card(&data, "58"), Some(0), 4)]);
        assert!(living_owned(&game, 0, "58"));
        assert!(!living_owned(&game, 1, "58"));
        assert!(!living_owned(&game, 0, "14"));
        game.results[0].destroyed = true;
        assert!(!living_owned(&game, 0, "58"));
    }
}

#[cfg(test)]
mod lote68_dynamic_passives_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> Game {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), shield: false, ..Default::default() };
        }
        game
    }

    fn stars(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.unwrap_or(0);
        let mut result = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut result)
    }

    #[test]
    fn izumi_kyouko_dynamic_bonus() {
        let data = GameData::load();
        let game = setup(&data, vec![(card(&data, "66173"), Some(0), 2), (card(&data, "66171"), Some(0), 2)]);
        assert_eq!(stars(&data, &game, 0), 7);
        assert_eq!(stars(&data, &game, 1), 7);

        let mut dead = setup(&data, vec![(card(&data, "66173"), Some(0), 2), (card(&data, "66171"), Some(0), 2)]);
        dead.results[1].destroyed = true;
        assert_eq!(stars(&data, &dead, 0), 2);

        let rival = setup(&data, vec![(card(&data, "66173"), Some(0), 2), (card(&data, "66171"), Some(1), 2)]);
        assert_eq!(stars(&data, &rival, 0), 2);
    }

    #[test]
    fn hange_titan_curiosity() {
        let data = GameData::load();
        let mut game = setup(&data, vec![(card(&data, "71121"), Some(0), 2), (card(&data, "40"), Some(1), 10)]);
        assert_eq!(stars(&data, &game, 0), 2);
        game.results[1].stars = Some(11);
        assert_eq!(stars(&data, &game, 0), 7);
        game.results[1].destroyed = true;
        assert_eq!(stars(&data, &game, 0), 2);
        game.results[0].stars = Some(11); // se cuenta a sí misma una sola vez, sin bucle infinito
        assert_eq!(stars(&data, &game, 0), 16);
    }

    #[test]
    fn asuka_rich_dynamic_bonus() {
        let data = GameData::load();
        // Asuka (94) paga 10, el rival 3: el bono se ve en sus estrellas (2 + 12).
        let mut game = setup(&data, vec![(card(&data, "94"), Some(0), 2), (card(&data, "40"), Some(1), 5)]);
        game.results[0].price = Some(10);
        game.results[1].price = Some(3);
        assert_eq!(stars(&data, &game, 0), 14);
        assert_eq!(raw_points(&data, &game, 0), 14);
        let mut g2 = game.clone();
        assert_eq!(points_for_player(&data, &mut g2, 0), 14);
        assert_eq!(g2.results[0].stars, Some(2), "el bono no se escribe en las estrellas guardadas");
        // Un rival más caro la deja sin bono.
        game.results[1].price = Some(11);
        assert_eq!(stars(&data, &game, 0), 2);
        // Destruida muestra solo sus estrellas guardadas.
        game.results[0].destroyed = true;
        assert_eq!(stars(&data, &game, 0), 2);
    }

    #[test]
    fn midorima_counts_kuroko() {
        let data = GameData::load();
        let other = data.characters.iter().find(|c| c.anime == "Kuroko's Basketball" && c.id_string() != "mal-22253").unwrap().clone();
        let mut game = setup(&data, vec![(card(&data, "mal-22253"), Some(0), 2), (other, Some(1), 2)]);
        assert_eq!(stars(&data, &game, 0), 8);
        game.results[1].destroyed = true;
        assert_eq!(stars(&data, &game, 0), 5);
        assert_eq!(game.results[0].stars, Some(2), "el bonus no se escribe en las estrellas guardadas");
    }
}

mod lote68_on_buy_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), ..Default::default() };
        }
        game.mana = [3, 3];
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    #[test]
    fn hitagi_enters_invoked() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "22037"), Some(0), 3), (card(&data, "94"), Some(1), 1)]);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(slot_items_before(&game, 0, 1), 0, "no ocupa hueco");
        assert_eq!(raw_points(&data, &game, 0), 3, "cuenta sus estrellas y puntos");
        assert_eq!(game.results[0].winner, Some(0), "sigue siendo del dueño");
    }

    #[test]
    fn hinata_mana_surge() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "64769"), Some(0), 3), (card(&data, "94"), Some(1), 1)]);
        game.mana = [1, 3];
        game.max_mana = [3, 3];
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.max_mana, [5, 3]);
        assert_eq!(game.mana, [3, 3]);
    }

    #[test]
    fn murasakibara_shield_ally() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-36976"), Some(0), 2), (card(&data, "94"), Some(0), 1), (card(&data, "40"), Some(1), 1)]);
        let mut calls = 0;
        let mut seed = seed_state;
        let mut rng = || {
            calls += 1;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(calls, 1, "consume exactamente 1 tirada de RNG");
        assert!(game.results[1].shield, "escuda al otro aliado vivo");
        assert!(!game.results[0].shield, "se excluye a sí misma si hay otro aliado");

        let (mut solo, mut solo_state, solo_seed) = setup(&data, vec![(card(&data, "mal-36976"), Some(0), 2), (card(&data, "40"), Some(1), 1)]);
        let mut solo_rng = lcg(solo_seed);
        assert!(apply_auto_ability(&data, &mut solo, &mut solo_state, 0, 0, &mut solo_rng));
        assert!(solo.results[0].shield, "sin otro aliado se escuda a sí misma");
    }

    #[test]
    fn kagami_invokes_kuroko() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-18770"), Some(0), 1), (card(&data, "94"), Some(1), 1)]);
        let mut rng = lcg(seed_state);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "mal-18769");
        assert!(game.invoked[1].is_empty());
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1, "Kuroko no se duplica");
    }
}

mod lote68_manual_states_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), ..Default::default() };
        }
        game.mana = [3, 3];
        (game, astate, seed_state)
    }

    fn pend(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, limit: &str) {
        state.pending[pid].push(PendingAbility {
            id: id.into(),
            effect: effect.into(),
            label: effect.into(),
            desc: String::new(),
            mana: Some(mana),
            params: std::collections::HashMap::new(),
            limit: limit.into(),
            trigger: "manual".into(),
        });
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.unwrap_or(0);
        let mut result = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut result)
    }

    #[test]
    fn yuu_slot_loss() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121102"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        game.team_bonus_slots = [0, 2];
        pend(&mut state, 0, "121102", "social-pressure", 3, "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.team_bonus_slots, [0, 1], "el rival pierde 1 hueco");
        assert_eq!(game.mana, [0, 3]);
        assert!(has_used_once(&game.results[0], "social-pressure"));

        pend(&mut state, 0, "121102", "social-pressure", 3, "oncePerGame");
        game.mana = [9, 3];
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "1/partida: la segunda se rechaza");
        assert_eq!(game.team_bonus_slots, [0, 1]);
        assert_eq!(game.mana, [9, 3], "no paga maná si ya se usó");

        let (mut game2, mut state2, seed2) = setup(&data, vec![(card(&data, "121102"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        game2.team_bonus_slots = [0, 0];
        pend(&mut state2, 0, "121102", "social-pressure", 3, "oncePerGame");
        let mut rng2 = lcg(seed2);
        activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        assert_eq!(game2.team_bonus_slots, [0, 0], "nunca baja de 0");
    }

    #[test]
    fn joutarou_silence_and_penalty() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(
            &data,
            vec![(card(&data, "4003"), Some(0), 2), (card(&data, "94"), Some(1), 4), (card(&data, "40"), Some(1), 4), (card(&data, "94"), Some(1), 1)],
        );
        pend(&mut state, 0, "4003", "star-platinum", 1, "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(state.silenced, [false, true]);
        assert_eq!(state.next_purchase_star_penalty, [0, 1]);

        game.index = 1;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert_eq!(stars_of(&data, &game, 1), 3, "la próxima compra pierde 1★");
        assert_eq!(state.next_purchase_star_penalty, [0, 0]);

        game.index = 2;
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        assert_eq!(stars_of(&data, &game, 2), 4, "la siguiente ya no se penaliza");

        state.next_purchase_star_penalty = [0, 1];
        game.index = 3;
        on_round_resolved(&data, &mut game, &mut state, 3, &mut rng);
        assert_eq!(stars_of(&data, &game, 3), 1, "mínimo 1★");
    }

    #[test]
    fn asta_manual_cost_plus() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "123285"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        pend(&mut state, 0, "123285", "anti-magic", 1, "oncePerGame");
        let mut rng = lcg(seed_state);
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert_eq!(state.manual_cost_plus, [0, 1]);

        game.mana = [9, 5];
        state.turn_active = 1;
        pend(&mut state, 1, "94", "steal-mana", 1, "unlimited");
        activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).unwrap();
        assert_eq!(game.mana, [8, 3], "el rival paga 1 + 1 de maná");

        game.mana = [9, 9];
        state.turn_active = 0;
        pend(&mut state, 0, "123285", "steal-mana", 1, "unlimited");
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert_eq!(game.mana, [8, 8], "Asta no encarece sus propias manuales");
    }

    #[test]
    fn shinobu_donut_dice() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "23602"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        game.money_bonus = [0, 0];
        game.max_mana = [3, 3];
        pend(&mut state, 0, "23602", "magic-donut", 0, "oncePerGame");
        let mut rng = || 0.1; // 1d2 = 1
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert_eq!(game.money_bonus, [-5, 0], "paga 5 €");
        assert_eq!(game.max_mana, [4, 3], "+1 maná máximo");
        assert_eq!(game.mana, [4, 3], "+1 maná recargado");

        let (mut game2, mut state2, _seed2) = setup(&data, vec![(card(&data, "23602"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        game2.money_bonus = [0, 0];
        pend(&mut state2, 0, "23602", "magic-donut", 0, "oncePerGame");
        let mut rng2 = || 0.9; // 1d2 = 2
        activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        assert_eq!(game2.money_bonus, [-5, 0]);
        assert_eq!(stars_of(&data, &game2, 0), 3, "+1★ a sí misma");
    }

    #[test]
    fn erwin_cavalry_charge() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(
            &data,
            vec![(card(&data, "46496"), Some(0), 3), (card(&data, "94"), Some(0), 2), (card(&data, "40"), Some(1), 2)],
        );
        game.results[2].shield = true; // el escudo no salva del sacrificio
        pend(&mut state, 0, "46496", "cavalry-charge", 1, "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut targeting = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert_eq!(targeting.phase.as_deref(), Some("ally"));
        let step1 = resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
        assert!(matches!(step1, ResolveOutcome::KeepTargeting));
        assert_eq!(targeting.phase.as_deref(), Some("enemy"));
        let step2 = resolve_target(&data, &mut game, &mut state, &mut targeting, 2, &mut rng).unwrap();
        assert!(matches!(step2, ResolveOutcome::Done));
        assert!(game.results[1].destroyed);
        assert!(game.results[2].destroyed, "el escudo no salva del sacrificio");
        assert!(!game.results[0].destroyed);

        // Enemigo protegido: rechazado y sigue esperando.
        let (mut game2, mut state2, seed2) = setup(&data, vec![(card(&data, "46496"), Some(0), 3), (card(&data, "40"), Some(1), 2)]);
        pend(&mut state2, 0, "46496", "cavalry-charge", 1, "oncePerGame");
        let mut rng2 = lcg(seed2);
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        let mut t2 = match out2 {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        resolve_target(&data, &mut game2, &mut state2, &mut t2, 0, &mut rng2).unwrap(); // Erwin como aliado
        state2.protected_ids[1].push("40".to_string());
        assert!(resolve_target(&data, &mut game2, &mut state2, &mut t2, 1, &mut rng2).is_err());
        assert_eq!(t2.phase.as_deref(), Some("enemy"));
    }
}

#[cfg(test)]
mod lote68_complex_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        let astate = AbilityState::new();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), ..Default::default() };
        }
        game.mana = [3, 3];
        (game, astate, seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut result = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut result)
    }

    fn pend(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, limit: &str) {
        state.pending[pid].push(PendingAbility {
            id: id.into(),
            effect: effect.into(),
            label: effect.into(),
            desc: String::new(),
            mana: Some(mana),
            params: std::collections::HashMap::new(),
            limit: limit.into(),
            trigger: "manual".into(),
        });
    }

    #[test]
    fn anya_blocks_all_deaths() {
        let data = GameData::load();
        // Anya en el equipo 1: protege a ambos equipos.
        let (mut game, state, seed) = setup(&data, vec![(card(&data, "40"), Some(0), 3), (card(&data, "138100"), Some(1), 3), (card(&data, "94"), Some(1), 1)]);
        let mut rng = lcg(seed);
        // Daño: el 94 llegaría a 0★.
        let died = damage_card_stars(&data, &mut game, &state.protected_ids, 2, 5, false, None, &mut rng);
        assert!(!died, "el daño no la mata");
        assert!(!game.results[2].destroyed);
        assert_eq!(stars_of(&data, &game, 2), 1);
        // Anya misma.
        game.results[1].stars = Some(1);
        let died = damage_card_stars(&data, &mut game, &state.protected_ids, 1, 5, false, None, &mut rng);
        assert!(!died);
        assert!(!game.results[1].destroyed);
        assert_eq!(stars_of(&data, &game, 1), 1);
        // Eliminación directa.
        assert!(!clear_won_result(&data, &mut game, 2, &mut rng));
        assert!(!game.results[2].destroyed);
        assert_eq!(stars_of(&data, &game, 2), 1);

        // Sacrificio (dazai-sacrifice): fuente y objetivo se quedan a 1★.
        let (mut game2, mut state2, seed2) = setup(&data, vec![(card(&data, "89198"), Some(0), 2), (card(&data, "138100"), Some(1), 3), (card(&data, "40"), Some(1), 4)]);
        let mut rng2 = lcg(seed2);
        pend(&mut state2, 0, "89198", "dazai-sacrifice", 2, "oncePerGame");
        let out = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        let mut t = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        resolve_target(&data, &mut game2, &mut state2, &mut t, 2, &mut rng2).unwrap();
        assert!(!game2.results[0].destroyed, "el sacrificado no muere");
        assert!(!game2.results[2].destroyed, "el objetivo del sacrificio no muere");
        assert_eq!(stars_of(&data, &game2, 0), 1);
        assert_eq!(stars_of(&data, &game2, 2), 1);
    }

    #[test]
    fn akashi_spreads_five() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "mal-42038"), Some(0), 2), (card(&data, "40"), Some(0), 1), (card(&data, "94"), Some(0), 1), (card(&data, "62"), Some(1), 1)]);
        let mut rng = lcg(seed);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        // 3 aliados vivos en orden de hueco, 5★ en round-robin: +2, +2, +1.
        assert_eq!(stars_of(&data, &game, 0), 4);
        assert_eq!(stars_of(&data, &game, 1), 3);
        assert_eq!(stars_of(&data, &game, 2), 2);
        assert_eq!(stars_of(&data, &game, 3), 1, "el enemigo no recibe");
    }

    #[test]
    fn aomine_halves_next_rival_card() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "36820"), Some(0), 2), (card(&data, "40"), Some(1), 4), (card(&data, "94"), Some(1), 4)]);
        let mut rng = lcg(seed);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(state.zona_pending[1], "la próxima carta del rival entra a la mitad");
        game.index = 1;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert_eq!(stars_of(&data, &game, 1), 2);
        assert!(!state.zona_pending[1]);
        let names = ["Ana".to_string(), "Beto".to_string()];
        let zona_line = state.history.iter().find(|e| e.typ == "zona-half").map(|e| history_text(e, &names)).unwrap();
        assert_eq!(zona_line, format!("Ronda 2 · 🌀 Zona: «{}» entra con 2★.", game.openings[1].name));
        game.index = 2;
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        assert_eq!(stars_of(&data, &game, 2), 4, "la siguiente entra entera");
        // La misma marca se aplica a una invocada que entre después.
        state.zona_pending[1] = true;
        push_invoked(&data, &mut game, &mut state, 1, card(&data, "40"));
        assert!(!state.zona_pending[1]);
        assert!(state.history.iter().any(|e| e.typ == "zona-half" && e.round == game.index as i64 + 1));
    }

    #[test]
    fn kise_copies_next_manual() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(
            &data,
            vec![(card(&data, "mal-21332"), Some(0), 2), (card(&data, "40882"), Some(1), 2), (card(&data, "94"), Some(0), 3), (card(&data, "40"), Some(1), 4)],
        );
        let mut rng = lcg(seed);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(state.perfect_copy_armed[0]);
        state.turn_active = 1;
        pend(&mut state, 1, "40882", "retumbar", 2, "unlimited");
        let out = activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert!(!state.perfect_copy_armed[0]);
        // El rival usó Retumbar (equipo 0 pierde 1★)...
        assert_eq!(stars_of(&data, &game, 2), 2);
        // ...y la copia de Kise se lanzó sola: equipo 1 pierde 1★.
        assert_eq!(stars_of(&data, &game, 3), 3);
        assert_eq!(game.mana, [1, 1], "ambos pagan 2 de maná");
        assert!(state.pending[0].is_empty(), "la copia no se queda pendiente");
    }

    #[test]
    fn kise_copy_needs_targeting_waits_for_rival_target() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(
            &data,
            vec![
                (card(&data, "mal-21332"), Some(0), 2), // Kise
                (card(&data, "89198"), Some(1), 2),     // Dazai (manual con objetivo)
                (card(&data, "94"), Some(0), 5),        // víctima del rival
                (card(&data, "40"), Some(0), 4),
                (card(&data, "62"), Some(1), 3),        // víctima de la copia
            ],
        );
        let mut rng = lcg(seed);
        game.mana = [5, 5];
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        state.turn_active = 1;
        pend(&mut state, 1, "89198", "dazai-sacrifice", 2, "unlimited");
        let out = activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).unwrap();
        let mut t = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        let out = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.results[2].destroyed, true);
        // La copia de Kise heredó el objetivo: queda abierta para su dueño.
        let copy_t = state.auto_targeting.take().expect("la copia pide objetivo");
        assert_eq!(copy_t.pid, 0);
        // El driver la consume igual que el harness JS.
        let remain = resolve_open_targeting(&data, &mut game, &mut state, &mut rng, 1, copy_t);
        assert!(remain.is_none());
        assert_eq!(game.results[4].destroyed, true, "la copia elimina a su objetivo");
        assert_eq!(game.results[0].destroyed, true, "la copia sacrifica a Kise");
    }

    #[test]
    fn nezuko_on_death() {
        let data = GameData::load();
        let (mut game, state, _seed) = setup(&data, vec![(card(&data, "127518"), Some(0), 2), (card(&data, "40"), Some(1), 1), (card(&data, "94"), Some(0), 2)]);
        let mut calls = 0;
        let mut rng = || { calls += 1; 0.99 };
        let died = damage_card_stars(&data, &mut game, &state.protected_ids, 1, 5, false, None, &mut rng);
        assert!(died, "la carta muere normalmente");
        assert!(game.results[1].destroyed);
        assert_eq!(stars_of(&data, &game, 0), 8, "Nezuko gana +6★");
        assert_eq!(calls, 1, "una sola tirada de RNG");
        assert!(game.results[2].shield, "0.99 elige al último aliado vivo");
        assert!(!game.results[0].shield);
    }
}

#[cfg(test)]
mod gameplay_lote68_tests {
    use super::*;
    use crate::state::*;
    use crate::AbilityDef;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn make(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, w, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *w, price: Some(1), stars: *stars, unsold: false, ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, AbilityState::new())
    }

    fn pending(id: &str, effect: &str, mana: i64, limit: &str, params: Vec<(&str, i64)>) -> PendingAbility {
        let mut map = HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: effect.to_string(),
            desc: String::new(), mana: Some(mana), params: map,
            limit: limit.to_string(), trigger: "manual".to_string(),
        }
    }

    #[test]
    fn gojou_wins_current_auction_free_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "127691"), Some(0), Some(2)),
            (card(&data, "94"), None, None),
            (card(&data, "40"), None, None),
        ]);
        game.results[0].price = Some(1);
        game.results[1] = RoundResult::default();
        game.results[2] = RoundResult::default();
        game.max_items = 4;
        game.index = 1;
        game.bids[1] = [2, 1];
        state.pending[0].push(pending("127691", "win-current-auction", 1, "oncePerGame", vec![]));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(0));
        assert_eq!(game.results[1].price, Some(0));
        assert!(!game.results[1].unsold);
        assert_eq!(game.results[1].bid, Some(2));
        assert_eq!(game.mana, [2, 3]);
        assert!(has_used_once(&game.results[0], "win-current-auction"));
        assert!(game.results[1].stars.is_some(), "la ronda se resolvió como una compra normal");
        assert!(state.history.iter().any(|h| h.typ == "buy" && h.pid == Some(0) && h.price == Some(0)));

        // 1/partida: con otra puja abierta se rechaza sin cobrar maná.
        game.index = 2;
        game.results[2] = RoundResult::default();
        game.mana = [9, 9];
        state.pending[0].push(pending("127691", "win-current-auction", 1, "oncePerGame", vec![]));
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.results[2].winner, None);
        assert_eq!(game.mana, [9, 9]);

        // Ronda ya resuelta: se rechaza sin cobrar ni marcar.
        let (mut game2, mut state2) = make(&data, vec![
            (card(&data, "127691"), Some(0), Some(2)),
            (card(&data, "40"), Some(1), Some(2)),
        ]);
        game2.index = 1;
        game2.mana = [3, 3];
        state2.pending[0].push(pending("127691", "win-current-auction", 1, "oncePerGame", vec![]));
        assert!(activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng).is_err());
        assert_eq!(game2.mana, [3, 3]);
        assert!(!has_used_once(&game2.results[0], "win-current-auction"));

        let mut data_custom = GameData::load();
        data_custom.abilities.get_mut("127691").unwrap().effect = "win-current-auction".to_string();
        let def: AbilityDef = data_custom.abilities.get("127691").unwrap().clone();
        assert_eq!(def.mana, Some(1));
        assert_eq!(def.limit.as_deref(), Some("oncePerGame"));
    }

    #[test]
    fn makima_steals_by_base_stars_not_current() {
        let data = GameData::load();
        let low = card(&data, "mal-161470"); // 2★ base horneadas
        let high = card(&data, "mal-2455"); // 3★ base horneadas
        assert_eq!(base_stars(&data, &low), 2);
        assert_eq!(base_stars(&data, &high), 3);
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "137080"), Some(0), Some(2)),
            (low.clone(), Some(1), Some(5)),  // actual 5★, base 2★ -> se roba
            (high.clone(), Some(1), Some(1)), // actual 1★, base 3★ -> no se roba
        ]);
        state.pending[0].push(pending("137080", "steal-one-star-men", 1, "oncePerGame", vec![("maxStars", 2)]));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(game.results[1].stolen_makima);
        assert_eq!(game.results[2].winner, Some(1));
        assert!(!game.results[2].stolen_makima);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn alluka_sacrifices_a_living_card_from_either_team() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "94"), None, Some(3)),
            (card(&data, "mal-52425"), Some(0), Some(2)),
            (card(&data, "40"), Some(1), Some(3)),
        ]);
        game.results[0] = RoundResult {
            destroyed: true, destroyed_owner: Some(0), destroyed_price: Some(3), unsold: true, ..Default::default()
        };
        game.index = 0;
        state.pending[0].push(pending("mal-52425", "alluka-trade-revive", 1, "unlimited", vec![]));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut t = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("Alluka debe pedir objetivo de revivir"),
        };
        let out = resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng).unwrap();
        assert!(matches!(out, ResolveOutcome::Done));
        assert_eq!(game.results[0].winner, Some(0));
        assert!(!game.results[0].destroyed);
        assert!(game.results[2].destroyed, "muere la carta viva del rival");
        assert_eq!(game.results[2].destroyed_owner, Some(1));
        assert_eq!(game.results[1].winner, Some(0));
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn kafka_cleans_destroyed_cards_from_both_teams() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "mal-187463"), Some(0), Some(2)),
            (card(&data, "94"), None, Some(3)),
            (card(&data, "40"), None, Some(2)),
        ]);
        game.results[1] = RoundResult {
            destroyed: true, destroyed_owner: Some(0), destroyed_price: Some(3), unsold: true, ..Default::default()
        };
        game.results[2] = RoundResult {
            destroyed: true, destroyed_owner: Some(1), destroyed_price: Some(2), unsold: true, ..Default::default()
        };
        game.invoked[0].push(crate::state::InvokedCard {
            flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0,
            shield: false, destroyed: true, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.invoked[1].push(crate::state::InvokedCard {
            flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0,
            shield: false, destroyed: true, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        assert_eq!(slot_items_before(&game, 0, 3), 2);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(!game.results[1].destroyed);
        assert!(game.results[1].unsold);
        assert_eq!(game.results[1].winner, None);
        assert!(!game.results[2].destroyed);
        assert!(game.results[2].unsold);
        assert!(game.invoked[0].is_empty());
        assert!(game.invoked[1].is_empty());
        assert_eq!(slot_items_before(&game, 0, 3), 1, "solo queda Kafka en el hueco propio");
    }

    #[test]
    fn orochimaru_transforms_into_at_least_three_base_stars() {
        let data = GameData::load();
        let orochi = card(&data, "mal-2455");
        let ability = ability_for(&data, &orochi, None).unwrap();
        assert_eq!(ability.effect, "transform-own");
        assert_eq!(param_of(&data, &ability, "minStars"), Some(3));
        assert!(ability.desc.contains("3★ base o más"), "desc: {}", ability.desc);
        let low = data.characters.iter().enumerate()
            .find(|(pos, c)| crate::state::base_stars_for_index(&data, *pos) < 3 && ability_for(&data, c, None).is_some())
            .map(|(_, c)| c.clone()).unwrap();
        let high = data.characters.iter().enumerate()
            .find(|(pos, c)| crate::state::base_stars_for_index(&data, *pos) >= 3
                && ability_for(&data, c, None).is_some()
                && c.id_string() != "mal-2455"
                && c.id_string() != low.id_string())
            .map(|(_, c)| c.clone()).unwrap();
        let (mut game, mut state) = make(&data, vec![
            (orochi.clone(), Some(0), Some(2)),
            (card(&data, "40"), Some(0), Some(2)),
            (low.clone(), None, None),
            (high.clone(), None, None),
            (card(&data, "62"), Some(0), Some(2)),
        ]);
        game.index = 4;
        state.pending[0].push(PendingAbility {
            id: "mal-2455".to_string(), effect: "transform-own".to_string(), label: ability.label.clone().unwrap_or_default(),
            desc: ability.desc.clone(), mana: Some(2), params: ability.params.clone(),
            limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        let mut rng = || 0.0f64; // elige el primer candidato elegible y el primer aliado
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.openings[1].id_string(), high.id_string(), "descarta el candidato de 1-2★ base");
        assert_eq!(game.mana, [1, 3]);
    }
}

#[cfg(test)]
mod lote68_part2_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn make(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), max_items: Some(4), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, w, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *w, price: Some(1), stars: *stars, unsold: false, ..Default::default() };
        }
        game.mana = [9, 9];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, AbilityState::new())
    }

    fn pend(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, limit: &str, params: Vec<(&str, i64)>) {
        let mut map = HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), v); }
        state.pending[pid].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: effect.to_string(),
            desc: String::new(), mana: Some(mana), params: map, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut r)
    }

    #[test]
    fn darkness_self_taunt_marks_flag() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "89363"), Some(0), Some(4)), (card(&data, "40"), Some(1), Some(3))]);
        assert_eq!(ability_for(&data, &card(&data, "89363"), None).unwrap().effect, "self-taunt");
        pend(&mut state, 0, "89363", "self-taunt", 1, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[0].taunt);
        assert_eq!(game.mana, [8, 9]);
        assert!(state.history.iter().any(|h| h.typ == "taunt"));
    }

    #[test]
    fn taunt_forces_single_target_but_not_aoe() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "5187"), Some(0), Some(2)),
            (card(&data, "89363"), Some(1), Some(4)),
            (card(&data, "40"), Some(1), Some(4)),
        ]);
        game.results[1].taunt = true;
        pend(&mut state, 0, "5187", "fire-strike", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("fire-strike debe pedir objetivo"),
        };
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).is_err());
        assert_eq!(stars_of(&data, &game, 2), 4);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 3);
        assert_eq!(game.results[1].burn_turns, 3);

        let (mut area, mut astate) = make(&data, vec![
            (card(&data, "40882"), Some(0), Some(2)),
            (card(&data, "89363"), Some(1), Some(4)),
            (card(&data, "40"), Some(1), Some(4)),
        ]);
        area.results[1].taunt = true;
        pend(&mut astate, 0, "40882", "retumbar", 2, "unlimited", vec![]);
        assert!(matches!(activate_manual_ability(&data, &mut area, &mut astate, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &area, 2), 3, "el daño en área no se redirige");
        assert_eq!(stars_of(&data, &area, 1), 3);
    }

    #[test]
    fn taunt_untargetable_blocks_launch_and_multiple_allow_choice() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "5187"), Some(0), Some(2)),
            (card(&data, "90169"), Some(1), Some(3)),
            (card(&data, "40"), Some(1), Some(3)),
        ]);
        game.results[1].taunt = true;
        pend(&mut state, 0, "5187", "fire-strike", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana, [9, 9], "no cobra si no hay provocador legal");
        assert!(state.pending[0].is_empty() || state.pending[0].len() == 1);

        let (mut multi, mut mstate) = make(&data, vec![
            (card(&data, "5187"), Some(0), Some(2)),
            (card(&data, "89363"), Some(1), Some(4)),
            (card(&data, "2072"), Some(1), Some(4)),
            (card(&data, "40"), Some(1), Some(4)),
        ]);
        multi.results[1].taunt = true;
        multi.results[2].taunt = true;
        pend(&mut mstate, 0, "5187", "fire-strike", 2, "unlimited", vec![]);
        let mut t = match activate_manual_ability(&data, &mut multi, &mut mstate, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(resolve_target(&data, &mut multi, &mut mstate, &mut t, 3, &mut rng).is_err());
        assert!(matches!(resolve_target(&data, &mut multi, &mut mstate, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(multi.results[2].burn_turns, 3);
    }

    #[test]
    fn taunt_on_invoked_card_redirects_invoked_capable_ability() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "136070"), Some(0), Some(2)),
            (card(&data, "40"), Some(1), Some(3)),
        ]);
        let mut inv = InvokedCard { flags: Default::default(), card: card(&data, "136070"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: true, poisoned: false, burn_turns: 0 };
        inv.taunt = true;
        game.invoked[1].push(inv);
        pend(&mut state, 0, "136070", "poison-one", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("poison-one debe pedir objetivo"),
        };
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).is_err());
        assert!(matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.invoked[1][0].poisoned);
        assert!(!game.results[1].poisoned);
    }

    #[test]
    fn poison_ticks_floor_one_and_end_at_one() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "40"), Some(0), Some(3)), (card(&data, "94"), Some(1), Some(1))]);
        game.results[0].poisoned = true;
        game.results[1].poisoned = true;
        let mut rng = || 0.5f64;
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 0), 2);
        assert!(game.results[0].poisoned);
        assert!(!game.results[1].poisoned);
        assert!(!game.results[1].destroyed);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 0), 1);
        assert!(!game.results[0].poisoned);
        assert!(!game.results[0].destroyed);
        assert!(state.history.iter().any(|h| h.typ == "poison-tick"));
        assert!(state.history.iter().any(|h| h.typ == "poison-end"));
    }

    #[test]
    fn chopper_two_base_stars_enters_invoked_and_cures_allies() {
        let data = GameData::load();
        assert_eq!(base_stars(&data, &card(&data, "309")), 2);
        assert_eq!(ability_for(&data, &card(&data, "309"), None).unwrap().effect, "chopper-aura");
        let (mut game, mut state) = make(&data, vec![(card(&data, "309"), Some(0), Some(2)), (card(&data, "40"), Some(0), Some(3))]);
        game.results[0].poisoned = true;
        game.results[1].poisoned = true;
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: true, burn_turns: 0 });
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "40"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: true, burn_turns: 0 });
        let mut rng = || 0.5f64;
        apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert!(!game.results[0].poisoned);
        assert!(!game.results[1].poisoned);
        assert_eq!(stars_of(&data, &game, 1), 3);
        assert!(!game.invoked[0][0].poisoned);
        assert!(game.invoked[1][0].poisoned);
        assert!(state.history.iter().any(|h| h.typ == "poison-cured"));
    }

    #[test]
    fn roxy_raises_max_mana_each_round_only_alive() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "88350"), Some(0), Some(2))]);
        game.mana = [1, 3];
        let mut rng = || 0.5f64;
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.mana, [2, 3], "también recupera 1 de maná actual");
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.max_mana, [5, 3]);
        assert_eq!(game.mana, [3, 3]);
        game.mana = [5, 3];
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.max_mana, [6, 3]);
        assert_eq!(game.mana, [6, 3], "lleno al nuevo máximo");
        game.results[0].destroyed = true;
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.max_mana, [6, 3]);
        assert_eq!(game.mana, [6, 3]);
    }

    #[test]
    fn burn_ticks_three_rounds_destroy_normally_and_mikey_reacts() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "40"), Some(0), Some(2)), (card(&data, "145341"), Some(0), Some(2))]);
        game.results[0].burn_turns = 3;
        let mut rng = || 0.5f64;
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 0), 1);
        assert_eq!(game.results[0].burn_turns, 2);
        assert!(!game.results[0].destroyed);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert!(game.results[0].destroyed);
        assert_eq!(game.results[0].destroyed_owner, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(game.results[0].winner, None);
        assert_eq!(stars_of(&data, &game, 1), 4, "Mikey +2★ por la baja");
        assert!(state.history.iter().any(|h| h.typ == "burn-tick" && h.destroyed));
    }

    #[test]
    fn burn_on_invoked_ticks_and_destroys_normally() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "40"), Some(0), Some(2))]);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "40"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 2 });
        let mut rng = || 0.5f64;
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.invoked[1][0].stars, Some(1));
        assert_eq!(game.invoked[1][0].burn_turns, 1);
        assert!(!game.invoked[1][0].destroyed);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert!(game.invoked[1][0].destroyed);
    }

    #[test]
    fn burn_reapply_resets_to_three_with_enji() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "mal-141624"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(5))]);
        let mut rng = || 0.5f64;
        pend(&mut state, 0, "mal-141624", "burn-one", 1, "unlimited", vec![]);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("burn-one pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].burn_turns, 3);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.results[1].burn_turns, 2);
        pend(&mut state, 0, "mal-141624", "burn-one", 1, "unlimited", vec![]);
        let mut t2 = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("burn-one pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t2, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].burn_turns, 3);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.results[1].burn_turns, 2);
    }

    #[test]
    fn akame_two_mana_damages_one_and_poisons() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "63351"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(3))]);
        let ab = ability_for(&data, &card(&data, "63351"), None).unwrap();
        assert_eq!(ab.effect, "poison-strike");
        assert_eq!(ab.mana, Some(2));
        pend(&mut state, 0, "63351", "poison-strike", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("poison-strike pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.mana, [7, 9]);
        assert_eq!(stars_of(&data, &game, 1), 2);
        assert!(game.results[1].poisoned);
        end_of_round_states(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert!(!game.results[1].poisoned);
    }

    #[test]
    fn ace_taunts_and_burns_random_enemy_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "2072"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(4)), (card(&data, "94"), Some(1), Some(4))]);
        let ab = ability_for(&data, &card(&data, "2072"), None).unwrap();
        assert_eq!(ab.effect, "taunt-burn-random");
        assert_eq!(ab.mana, Some(2));
        assert_eq!(ab.limit, "oncePerGame");
        pend(&mut state, 0, "2072", "taunt-burn-random", 2, "oncePerGame", vec![]);
        let mut rng = || 0.0f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[0].taunt);
        assert_eq!(game.results[1].burn_turns, 3);
        assert_eq!(game.results[2].burn_turns, 0);
        assert_eq!(game.mana, [7, 9]);
        pend(&mut state, 0, "2072", "taunt-burn-random", 2, "oncePerGame", vec![]);
        game.mana = [9, 9];
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana, [9, 9]);
    }

    #[test]
    fn rengoku_burns_all_enemies_slots_and_invoked() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "129133"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(4)), (card(&data, "94"), Some(1), Some(4))]);
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let ab = ability_for(&data, &card(&data, "129133"), None).unwrap();
        assert_eq!(ab.effect, "burn-all-enemies");
        assert_eq!(ab.mana, Some(4));
        pend(&mut state, 0, "129133", "burn-all-enemies", 4, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[1].burn_turns, 3);
        assert_eq!(game.results[2].burn_turns, 3);
        assert_eq!(game.invoked[1][0].burn_turns, 3);
        assert_eq!(game.results[0].burn_turns, 0);
        assert_eq!(game.mana, [5, 9]);
    }

    #[test]
    fn natsu_damages_one_and_burns_or_destroys() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "5187"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(3))]);
        assert_eq!(ability_for(&data, &card(&data, "5187"), None).unwrap().effect, "fire-strike");
        pend(&mut state, 0, "5187", "fire-strike", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("fire-strike pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 2);
        assert_eq!(game.results[1].burn_turns, 3);

        let (mut lethal, mut lstate) = make(&data, vec![(card(&data, "5187"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(1))]);
        pend(&mut lstate, 0, "5187", "fire-strike", 2, "unlimited", vec![]);
        let mut lt = match activate_manual_ability(&data, &mut lethal, &mut lstate, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("fire-strike pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut lethal, &mut lstate, &mut lt, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(lethal.results[1].destroyed);
        assert_eq!(lethal.results[1].destroyed_owner, Some(1));
    }

    #[test]
    fn shinobu_poisons_one_enemy() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "136070"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(3))]);
        let ab = ability_for(&data, &card(&data, "136070"), None).unwrap();
        assert_eq!(ab.effect, "poison-one");
        assert_eq!(ab.mana, Some(2));
        pend(&mut state, 0, "136070", "poison-one", 2, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("poison-one pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].poisoned);
        assert_eq!(stars_of(&data, &game, 1), 3);
    }

    #[test]
    fn shinnosuke_invokes_three_random_females_from_full_catalog() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "mal-2951"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(3))]);
        let ab = ability_for(&data, &card(&data, "mal-2951"), None).unwrap();
        assert_eq!(ab.effect, "invoke-random-females");
        assert_eq!(ab.mana, Some(5));
        let expected: Vec<String> = data.characters.iter()
            .filter(|c| c.gender == "Female" && !already_summoned_or_owned(&game, &c.id_string()))
            .take(3).map(|c| c.id_string()).collect();
        pend(&mut state, 0, "mal-2951", "invoke-random-females", 5, "unlimited", vec![]);
        let mut rng = || 0.0f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        let got: Vec<String> = game.invoked[0].iter().take(3).map(|i| i.card.id_string()).collect();
        assert_eq!(got, expected);
        assert_eq!(game.invoked[0].len(), 3);
        assert!(game.invoked[0][0].card.gender == "Female");
        assert_eq!(game.mana, [4, 9]);
    }

    #[test]
    fn shizuku_cleans_one_destroyed_ally_slot_or_invoked() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "mal-5833"), Some(0), Some(2)), (card(&data, "40"), None, None)]);
        game.results[1] = RoundResult { destroyed: true, destroyed_owner: Some(0), destroyed_price: Some(3), unsold: true, ..Default::default() };
        let ab = ability_for(&data, &card(&data, "mal-5833"), None).unwrap();
        assert_eq!(ab.effect, "clean-one-destroyed");
        assert_eq!(ab.mana, Some(1));
        assert!(!ab.desc.to_lowercase().contains("kafka"));
        pend(&mut state, 0, "mal-5833", "clean-one-destroyed", 1, "unlimited", vec![]);
        let mut rng = || 0.5f64;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("clean-one-destroyed pide objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(!game.results[1].destroyed);
        assert_eq!(game.results[1].destroyed_owner, None);
        assert!(game.results[1].unsold);
        assert_eq!(game.mana, [8, 9]);
    }

    #[test]
    fn kafka_is_manual_zero_cost_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "mal-187463"), Some(0), Some(2)), (card(&data, "40"), None, None), (card(&data, "94"), None, None)]);
        game.results[1] = RoundResult { destroyed: true, destroyed_owner: Some(0), destroyed_price: Some(3), unsold: true, ..Default::default() };
        game.results[2] = RoundResult { destroyed: true, destroyed_owner: Some(1), destroyed_price: Some(2), unsold: true, ..Default::default() };
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: true, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let ab = ability_for(&data, &card(&data, "mal-187463"), None).unwrap();
        assert_eq!(ab.effect, "clean-destroyed");
        assert_eq!(ab.mana, Some(0));
        assert_eq!(ab.limit, "oncePerGame");
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[1].destroyed, "ya no limpia sola al comprarla");
        assert!(state.pending[0].iter().any(|p| p.effect == "clean-destroyed"));
        let idx = state.pending[0].iter().position(|p| p.effect == "clean-destroyed").unwrap();
        state.turn_active = 0;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(!game.results[1].destroyed);
        assert!(game.results[1].unsold);
        assert_eq!(game.results[1].winner, None);
        assert!(!game.results[2].destroyed);
        assert!(game.invoked[0].is_empty());
        assert_eq!(game.mana, [9, 9]);
        pend(&mut state, 0, "mal-187463", "clean-destroyed", 0, "oncePerGame", vec![]);
        let last_idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, last_idx, &mut rng).is_err());
    }

    #[test]
    fn sukuna_purges_only_enemy_invocations() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "mal-175198"), Some(0), Some(2)), (card(&data, "40"), Some(1), Some(3))]);
        game.invoked[0].push(InvokedCard { flags: Default::default(), card: card(&data, "62"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        game.invoked[1].push(InvokedCard { flags: Default::default(), card: card(&data, "727"), stars: Some(3), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "62");
        assert!(game.invoked[1].is_empty());
        let yuuji = ability_for(&data, &card(&data, "127212"), None).unwrap();
        let sukuna = ability_for(&data, &card(&data, "mal-175198"), None).unwrap();
        assert!(yuuji.desc.contains("rival") && !yuuji.desc.contains("demás"));
        assert!(sukuna.desc.contains("rival") && !sukuna.desc.contains("ambos equipos"));
    }

    #[test]
    fn auto_pass_phase_passes_without_usable_manual_and_stops_with_one() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "40"), Some(0), Some(2)), (card(&data, "94"), None, None)]);
        state.turn_active = 1;
        state.turn_passed = [false, false];
        state.turn_round = 0;
        let mut rng = || 0.5f64;
        assert!(auto_pass_phase(&data, &mut game, &mut state, &mut rng));
        assert_eq!(game.index, 1, "ambos pasan y avanza la ronda");
        assert_eq!(state.turn_passed, [false, false]);

        let (mut g2, mut s2) = make(&data, vec![(card(&data, "68"), Some(0), Some(2)), (card(&data, "94"), None, None)]);
        s2.turn_active = 1;
        s2.turn_passed = [false, false];
        s2.turn_round = 0;
        pend(&mut s2, 0, "68", "flame-alchemy", 2, "unlimited", vec![]);
        assert!(auto_pass_phase(&data, &mut g2, &mut s2, &mut rng));
        assert_eq!(s2.turn_active, 0);
        assert_eq!(s2.turn_passed, [false, true], "el jugador con manual usable conserva el turno");
        assert!(has_usable_manual(&data, &g2, &s2, 0));
        assert!(auto_pass_phase(&data, &mut g2, &mut s2, &mut rng) == false);

        let (mut g3, mut s3) = make(&data, vec![(card(&data, "133704"), Some(0), Some(2)), (card(&data, "94"), None, None)]);
        s3.turn_active = 1;
        s3.turn_passed = [false, false];
        s3.turn_round = 0;
        assert!(auto_pass_phase(&data, &mut g3, &mut s3, &mut rng));
        assert_eq!(s3.turn_active, 0, "Nanami descartable también cuenta como usable");
        assert_eq!(s3.turn_passed, [false, true]);
    }

    #[test]
    fn auto_pass_phase_final_results_shows_points() {
        let data = GameData::load();
        let (mut game, mut state) = make(&data, vec![(card(&data, "40"), Some(0), Some(2)), (card(&data, "94"), None, None)]);
        game.index = 1;
        game.finished = true;
        game.results[1] = RoundResult { winner: Some(1), price: Some(1), stars: Some(3), unsold: false, ..Default::default() };
        state.turn_round = 1;
        state.turn_active = 0;
        state.turn_passed = [false, false];
        let mut rng = || 0.5f64;
        assert!(auto_pass_phase(&data, &mut game, &mut state, &mut rng));
        assert_eq!(state.turn_passed, [true, true]);
        assert!(game.finished);
    }
}

#[cfg(test)]
mod gameplay3_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn make(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, w, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *w, price: Some(1), stars: *stars, unsold: false, ..Default::default() };
        }
        game.max_items = 8;
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, AbilityState::new())
    }

    fn pendp(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, label: &str, params: Vec<(&str, i64)>, limit: &str) {
        let mut p = std::collections::HashMap::new();
        for (k, v) in params { p.insert(k.to_string(), v); }
        state.pending[pid].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: label.to_string(), desc: String::new(),
            mana: Some(mana), params: p, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let entry = game.openings[index].clone();
        let owner = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &entry, owner, &mut r)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn inv(c: &CardData, stars: i64, shield: bool) -> InvokedCard {
        InvokedCard { flags: Default::default(), card: c.clone(), stars: Some(stars), star_delta: 0, bonus_points: 0, shield, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 }
    }

    #[test]
    fn base_stars_batch_gameplay3() {
        let data = GameData::load();
        assert_eq!(data.base_stars("154224"), Some(3));
        assert_eq!(data.base_stars("2751"), Some(4));
        assert_eq!(data.base_stars("mal-907"), Some(4));
        assert_eq!(data.base_stars("121102"), Some(3));
        assert_eq!(data.base_stars("46490"), Some(3));
        let yuu = card(&data, "121102");
        assert_eq!(ability_for(&data, &yuu, None).unwrap().effect, "social-pressure");
    }

    #[test]
    fn mami_coin_on_buy_and_invoke() {
        let data = GameData::load();
        let mami = card(&data, "154224");
        let other = card(&data, "40");
        let (mut game, mut state) = make(&data, vec![(mami.clone(), Some(0), None), (other.clone(), Some(1), Some(2))]);
        let mut rng = || 0.0f64; // cara
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.money_bonus, [5, -5]);
        assert_eq!(game.results[0].stars, Some(3), "cara no da estrellas");

        let (mut game2, mut state2) = make(&data, vec![(mami.clone(), Some(0), None), (other.clone(), Some(1), Some(2))]);
        let mut rng2 = || 0.9f64; // cruz
        on_round_resolved(&data, &mut game2, &mut state2, 0, &mut rng2);
        assert_eq!(game2.money_bonus, [0, 0]);
        assert_eq!(stars_of(&data, &game2, 0), 5, "3 base + 2");

        let (mut game3, mut state3) = make(&data, vec![(mami.clone(), Some(0), Some(3))]);
        push_invoked(&data, &mut game3, &mut state3, 0, mami.clone());
        let mut rng3 = || 0.9f64;
        fire_join_effects(&data, &mut game3, &mut state3, 0, &mami, &mut rng3);
        assert_eq!(game3.invoked[0][0].star_delta, 2, "al invocarla, cruz da +2");
    }

    #[test]
    fn newgate_two_random_distinct_enemies() {
        let data = GameData::load();
        let newgate = card(&data, "2751");
        let (mut game, mut state) = make(&data, vec![
            (newgate, Some(0), Some(4)),
            (card(&data, "94"), Some(1), Some(5)),
            (card(&data, "40"), Some(1), Some(5)),
            (card(&data, "246"), Some(1), Some(5)),
        ]);
        game.mana = [5, 3];
        pendp(&mut state, 0, "2751", "newgate-quake", 2, "Gura Gura", vec![], "unlimited");
        let mut rng = || 0.0f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.mana[0], 3);
        assert_eq!(stars_of(&data, &game, 1), 2);
        assert_eq!(stars_of(&data, &game, 2), 2);
        assert_eq!(stars_of(&data, &game, 3), 5, "no repite objetivo");
    }

    #[test]
    fn byakuya_shield_buy_and_burst() {
        let data = GameData::load();
        let byakuya = card(&data, "mal-907");
        let (mut game, mut state) = make(&data, vec![
            (byakuya.clone(), Some(0), Some(4)),
            (card(&data, "94"), Some(1), Some(6)),
            (card(&data, "40"), Some(1), Some(1)),
            (card(&data, "mal-906"), Some(1), Some(5)),
        ]);
        let mut rng = || 0.0f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(game.results[0].shield, "entra con escudo");
        // Golpe dirigido: el escudo absorbe (+2) y dispara 4 de daño al primero del rival.
        let died = damage_card_stars(&data, &mut game, &state.protected_ids, 0, 1, false, None, &mut rng);
        assert!(!died);
        assert!(!game.results[0].shield);
        assert_eq!(stars_of(&data, &game, 0), 6, "4 base + 2 de absorcion");
        assert_eq!(stars_of(&data, &game, 1), 2, "6 - 4");
        assert_eq!(stars_of(&data, &game, 2), 1);
        // Al recuperar escudo puede volver a dispararse.
        game.results[0].shield = true;
        damage_card_stars(&data, &mut game, &state.protected_ids, 0, 1, false, None, &mut rng);
        assert!(game.results[1].destroyed, "el segundo disparo destruye al enemigo de 2");
    }

    #[test]
    fn byakuya_shield_stripped_and_invoked() {
        let data = GameData::load();
        let byakuya = card(&data, "mal-907");
        let (mut game, mut state) = make(&data, vec![
            (byakuya.clone(), Some(0), Some(4)),
            (card(&data, "94"), Some(1), Some(6)),
        ]);
        game.results[0].shield = true;
        let mut t = Targeting {
            pid: 1, effect: "unprotect".to_string(), label: "Al descubierto".to_string(), desc: String::new(),
            source_id: Some("89334".to_string()), phase: None, params: HashMap::new(), mana_cost: 0,
            first_index: None, remaining: 0, picks: Vec::new(),
        };
        let mut rng = || 0.0f64;
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(!game.results[0].shield);
        assert_eq!(stars_of(&data, &game, 1), 2, "unprotect dispara el daño");

        let (mut g2, mut s2) = make(&data, vec![(card(&data, "17"), Some(1), Some(8)), (byakuya.clone(), None, None)]);
        push_invoked(&data, &mut g2, &mut s2, 0, byakuya.clone());
        let mut r2 = || 0.9f64;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &byakuya, &mut r2);
        assert!(g2.invoked[0][0].shield, "la invocada entra con escudo");
        let mut r3 = || 0.0f64;
        assert!(absorb_invoked_hit(&data, &mut g2, &s2.protected_ids, 0, 0, &mut r3));
        assert!(!g2.invoked[0][0].shield);
        assert_eq!(stars_of(&data, &g2, 0), 4, "8 - 4 al enemigo de su dueno");
    }

    #[test]
    fn getou_changes_enemy_team_slot_and_invoked() {
        let data = GameData::load();
        let getou = card(&data, "133699");
        let (mut game, mut state) = make(&data, vec![
            (getou.clone(), Some(0), Some(3)),
            (card(&data, "40"), Some(1), Some(2)),
            (card(&data, "94"), Some(1), Some(5)),
        ]);
        game.mana = [9, 9];
        pendp(&mut state, 0, "133699", "switch-team-enemy", 2, "Manipulacion", vec![("maxStars", 2)], "unlimited");
        let mut rng = lcg(7);
        let t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert_eq!(game.mana[0], 7);
        let mut t = t;
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].winner, Some(0));
        assert_eq!(game.results[1].moved_from, Some(1));
        assert!(game.results[1].slot_freed);
        assert_eq!(game.results[1].paid_by, Some(1));
        assert_eq!(game.slot_loss, [0, 1]);
        assert_eq!(crate::state::max_items_for(&game, 1), game.max_items - 1);
        assert_eq!(crate::state::slot_items_before(&game, 0, game.results.len()), 1);
        assert_eq!(crate::state::slot_items_before(&game, 1, game.results.len()), 1);

        // Sin objetivo de 2 o menos se rechaza sin cobrar.
        let (mut g2, mut s2) = make(&data, vec![(getou.clone(), Some(0), Some(3)), (card(&data, "94"), Some(1), Some(3))]);
        g2.mana = [9, 9];
        pendp(&mut s2, 0, "133699", "switch-team-enemy", 2, "Manipulacion", vec![("maxStars", 2)], "unlimited");
        assert!(activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng).is_err());
        assert_eq!(g2.mana[0], 9);

        // Objetivo invocado.
        let (mut g3, mut s3) = make(&data, vec![(getou.clone(), Some(0), Some(3)), (card(&data, "40"), None, None)]);
        g3.invoked[1].push(inv(&card(&data, "40"), 2, false));
        g3.mana = [9, 9];
        pendp(&mut s3, 0, "133699", "switch-team-enemy", 2, "Manipulacion", vec![("maxStars", 2)], "unlimited");
        let t3 = match activate_manual_ability(&data, &mut g3, &mut s3, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_invoked_target(&data, &mut g3, &mut s3, &t3, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(g3.invoked[1].is_empty());
        assert_eq!(g3.invoked[0].len(), 1);
        assert_eq!(g3.invoked[0][0].card.id_string(), "40");
    }

    #[test]
    fn annie_doubles_current_stars_once_and_stores_multiplier() {
        let data = GameData::load();
        let annie = card(&data, "46490");
        let ab = ability_for(&data, &annie, None).unwrap();
        assert_eq!(ab.effect, "double-stars");
        assert_eq!(ab.mana, Some(2));
        assert_eq!(ab.limit, "oncePerGame");
        assert_eq!(ab.params.get("mult").copied(), Some(2));
        let (mut game, mut state) = make(&data, vec![(annie, Some(0), Some(3))]);
        game.mana = [5, 3];
        pendp(&mut state, 0, "46490", "double-stars", 2, "Titan Femenino", vec![("mult", 2)], "oncePerGame");
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap(), ActivationOutcome::Direct));
        assert_eq!(stars_of(&data, &game, 0), 6);
        assert_eq!(game.results[0].star_mult, 2, "multiplicador guardado");
        assert_eq!(game.mana[0], 3);
        game.mana[0] = 9;
        pendp(&mut state, 0, "46490", "double-stars", 2, "Titan Femenino", vec![("mult", 2)], "oncePerGame");
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(stars_of(&data, &game, 0), 6);
        assert_eq!(game.mana[0], 9, "el rechazo no cobra mana");
    }

    #[test]
    fn chisa_mana_and_same_anime_invoke_on_buy_and_invoke() {
        let data = GameData::load();
        let chisa = card(&data, "mal-145329");
        let anime_mate = card(&data, "mal-144581");
        assert_eq!(chisa.anime, "Grand Blue Dreaming");
        let (mut game, mut state) = make(&data, vec![(chisa.clone(), Some(0), None), (anime_mate.clone(), None, None)]);
        game.mana = [2, 3];
        game.max_mana = [3, 3];
        let mut rng = || 0.0f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "mal-144581");

        let (mut g2, mut s2) = make(&data, vec![(chisa.clone(), None, None), (anime_mate.clone(), None, None)]);
        g2.mana = [2, 3];
        g2.max_mana = [3, 3];
        push_invoked(&data, &mut g2, &mut s2, 0, chisa.clone());
        let mut rng2 = || 0.0f64;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &chisa, &mut rng2);
        assert_eq!(g2.max_mana, [4, 3]);
        assert_eq!(g2.mana, [3, 3]);
        assert_eq!(g2.invoked[0].len(), 2);
        assert_eq!(g2.invoked[0][1].card.id_string(), "mal-144581");
    }

    #[test]
    fn yuujirou_depilate_fixed_67_stars_and_shield() {
        let data = GameData::load();
        let hanma = card(&data, "mal-10499");
        let ab = ability_for(&data, &hanma, None).unwrap();
        assert_eq!(ab.effect, "roll-stars-shield");
        assert_eq!(ab.mana, Some(10));
        assert_eq!(ab.label.as_deref(), Some("Depilate"));
        assert_eq!(ab.params.get("stars").copied(), Some(67));
        let (mut game, mut state) = make(&data, vec![(hanma, Some(0), Some(2))]);
        game.mana = [12, 9];
        pendp(&mut state, 0, "mal-10499", "roll-stars-shield", 10, "Depilate", vec![("stars", 67), ("shield", 1)], "unlimited");
        let mut calls = 0u32;
        let mut rng = || { calls += 1; 0.5f64 };
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap(), ActivationOutcome::Direct));
        assert_eq!(calls, 0, "estrellas fijas: no consume RNG");
        assert_eq!(game.mana[0], 2);
        assert_eq!(stars_of(&data, &game, 0), 69, "2 + 67");
        assert!(game.results[0].shield);
    }

    #[test]
    fn baki_dice_stars_1d10_without_shield_and_default_dice_keeps_shield() {
        let data = GameData::load();
        let baki = card(&data, "mal-10498");
        let ab = ability_for(&data, &baki, None).unwrap();
        assert_eq!(ab.effect, "dice-stars");
        assert_eq!(ab.params.get("sides").copied(), Some(10));
        assert_eq!(ab.params.get("shield").copied(), Some(0));
        let (mut game, mut state) = make(&data, vec![(baki.clone(), Some(0), Some(2))]);
        let mut rng = || 0.999f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 0), 12, "2 + 10");
        assert!(!game.results[0].shield, "sin escudo");

        let (mut g2, mut s2) = make(&data, vec![(baki.clone(), Some(0), Some(2))]);
        push_invoked(&data, &mut g2, &mut s2, 0, baki.clone());
        let mut rng2 = || 0.999f64;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &baki, &mut rng2);
        assert_eq!(g2.invoked[0][0].star_delta, 10);
        assert!(!g2.invoked[0][0].shield);

        let (mut g3, mut s3) = make(&data, vec![(card(&data, "mal-10138"), Some(0), Some(2))]);
        let mut rng3 = || 0.99f64;
        assert!(apply_auto_ability(&data, &mut g3, &mut s3, 0, 0, &mut rng3));
        assert_eq!(stars_of(&data, &g3, 0), 8, "2 + 6");
        assert!(g3.results[0].shield, "el escudo en el maximo sigue por defecto");
    }
}


#[cfg(test)]
mod lote68_invoked_on_buy_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len().max(1)), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        for (i, (c, winner, stars)) in cards.iter().enumerate() {
            game.openings[i] = c.clone();
            game.results[i] = RoundResult { winner: *winner, price: Some(1), unsold: false, stars: Some(*stars), ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        (game, AbilityState::new(), seed_state)
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, label: &str, params: Vec<(&str, i64)>, limit: &str) {
        let mut p = HashMap::new();
        for (k, v) in params { p.insert(k.to_string(), v); }
        state.pending[0].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: label.to_string(), desc: String::new(),
            mana: Some(mana), params: p, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn inv(data: &GameData, id: &str, stars: i64) -> InvokedCard {
        InvokedCard {
            flags: Default::default(), card: card(data, id), stars: Some(stars), star_delta: 0, bonus_points: 0,
            shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0,
        }
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut r)
    }

    fn fire_invoked(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, c: &CardData, rng: &mut dyn FnMut() -> f64) -> usize {
        let idx = push_invoked(data, game, state, pid, c.clone());
        fire_join_effects(data, game, state, pid, c, rng);
        idx
    }

    #[test]
    fn sukuna_invoked_by_yuuji_and_random_summon_purges_rival_invocations() {
        let data = GameData::load();
        // Ruta 1: Yuuji (manual invoke-sukuna).
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "127212"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&data, "62", 3));
        game.invoked[1].push(inv(&data, "727", 3));
        game.invoked[1].push(inv(&data, "40", 3));
        pendp(&mut state, "127212", "invoke-sukuna", 2, "Sukuna, ven", vec![], "oncePerGame");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.invoked[0].len(), 2);
        assert_eq!(game.invoked[0][1].card.id_string(), "mal-175198");
        assert!(game.invoked[1].is_empty(), "Yuuji purga las invocaciones rivales");
        assert_eq!(game.invoked[0][0].card.id_string(), "62", "las propias quedan");

        // Ruta 2: una carta invocada con invite-random (Fiesta) invoca a Sukuna.
        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "mal-175198"), None, 0), (card(&data, "94"), Some(1), 3)]);
        g2.results[0] = RoundResult { winner: None, price: None, unsold: false, ..Default::default() };
        g2.index = 1;
        let fiesta = card(&data, "mal-144582");
        g2.invoked[0].push(inv(&data, "mal-144582", 2));
        g2.invoked[1].push(inv(&data, "727", 3));
        let mut rng2 = lcg(seed2);
        fire_join_effects(&data, &mut g2, &mut s2, 0, &fiesta, &mut rng2);
        assert_eq!(g2.invoked[0].len(), 2);
        assert_eq!(g2.invoked[0][1].card.id_string(), "mal-175198");
        assert!(g2.invoked[1].is_empty(), "la invocación aleatoria de Sukuna también purga");
    }

    #[test]
    fn dice_stars_invoked_matches_bought_and_logs_ability_auto_round() {
        let data = GameData::load();
        let (mut game, mut state, _seed) = setup(&data, vec![(card(&data, "mal-10138"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        let mut rng = || 0.99f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 0), 8);
        assert!(game.results[0].shield);

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let thor = card(&data, "mal-10138");
        let idx = push_invoked(&data, &mut g2, &mut s2, 0, thor.clone());
        g2.invoked[0][idx].stars = Some(2);
        let mut rng2 = || 0.99f64;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &thor, &mut rng2);
        assert_eq!(g2.invoked[0][idx].star_delta, 6);
        assert!(g2.invoked[0][idx].shield);
        assert_eq!(invoked_stars_now(&data, &g2, &g2.invoked[0][idx], 0), 8);
        assert!(s2.history.iter().any(|h| h.typ == "ability-auto" && h.round == g2.results.len() as i64));
    }

    #[test]
    fn max_mana_up_invoked_matches_bought_including_euros() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "257562"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.mana = [2, 3];
        let mut rng = lcg(seed);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.money_bonus, [1, 0]);

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        g2.mana = [2, 3];
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "257562"), &mut rng2);
        assert_eq!(g2.mana, [3, 3]);
        assert_eq!(g2.max_mana, [4, 3]);
        assert_eq!(g2.money_bonus, [1, 0]);
    }

    #[test]
    fn invoke_random_invoked_summons_another_card() {
        let data = GameData::load();
        let filler = card(&data, "127222");
        let (mut game, mut state, seed) = setup(&data, vec![(filler.clone(), None, 0), (card(&data, "94"), Some(1), 3)]);
        game.index = 1;
        game.results[0] = RoundResult { winner: None, price: None, unsold: false, ..Default::default() };
        let fiesta = card(&data, "mal-144582");
        game.invoked[0].push(inv(&data, "mal-144582", 2));
        let mut rng = lcg(seed);
        fire_join_effects(&data, &mut game, &mut state, 0, &fiesta, &mut rng);
        assert_eq!(game.invoked[0].len(), 2);
        assert_eq!(game.invoked[0][1].card.id_string(), filler.id_string());
        assert!(state.history.iter().any(|h| h.typ == "invoke" && h.name.as_deref() == Some(filler.name.as_str())));
    }

    #[test]
    fn double_points_next_invoked_matches_bought() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        let mut rng = lcg(seed);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(state.active_double[0]);

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "40"), &mut rng2);
        assert!(s2.active_double[0]);
    }

    #[test]
    fn protect_random_ally_invoked_matches_bought() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "mal-7"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        let mut rng = lcg(seed);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert!(state.protected_ids[0].contains(&"mal-7".to_string()));

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "mal-7"), &mut rng2);
        assert_eq!(s2.protected_ids[0], vec!["mal-7".to_string()]);
    }

    #[test]
    fn refund_half_self_invoked_matches_bought_mana_bonus() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "1"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.results[0].price = Some(7);
        game.mana = [2, 3];
        let mut rng = lcg(seed);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].price, Some(3));
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [4, 3]);

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        g2.mana = [2, 3];
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "1"), &mut rng2);
        assert_eq!(g2.mana, [3, 3]);
        assert_eq!(g2.max_mana, [4, 3]);
    }

    #[test]
    fn special_on_buy_passives_fire_for_invoked_receivers() {
        let data = GameData::load();
        let (mut g1, mut s1, seed1) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng1 = lcg(seed1);
        let idx = fire_invoked(&data, &mut g1, &mut s1, 0, &card(&data, "422"), &mut rng1);
        assert!(g1.invoked[0][idx].shield, "guts-shield entra con escudo");

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "9377"), &mut rng2);
        assert_eq!(g2.money_bonus, [10, 0], "satan-gold da 10 €");

        let (mut g3, mut s3, seed3) = setup(&data, vec![(card(&data, "94"), Some(0), 2), (card(&data, "40"), Some(1), 3)]);
        let mut rng3 = lcg(seed3);
        let idx3 = fire_invoked(&data, &mut g3, &mut s3, 0, &card(&data, "126824"), &mut rng3);
        assert_eq!(stars_of(&data, &g3, 0), 3, "team-plus-one sube al equipo");
        let expected = base_stars(&data, &card(&data, "126824")) + 1;
        assert_eq!(invoked_stars_now(&data, &g3, &g3.invoked[0][idx3], 0), expected, "y a la propia invocada");
    }

    #[test]
    fn invoked_negate_and_ability_auto_log_use_current_round() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        state.negate_armed[1] = true;
        let mut rng = lcg(seed);
        fire_invoked(&data, &mut game, &mut state, 0, &card(&data, "40"), &mut rng);
        assert!(!state.negate_armed[1]);
        assert!(!state.active_double[0]);
        assert!(state.history.iter().any(|h| h.typ == "negate" && h.target_pid == Some(1)));
        assert!(!state.history.iter().any(|h| h.typ == "ability-auto"));

        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "40"), &mut rng2);
        assert!(s2.active_double[0]);
        assert!(s2.history.iter().any(|h| h.typ == "ability-auto" && h.round == g2.results.len() as i64));
    }

    #[test]
    fn moving_to_invoked_does_not_refire_on_buy() {
        let data = GameData::load();
        // Getou cambia una invocada enemiga de equipo sin volver a disparar su on-buy.
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "133699"), Some(0), 3), (card(&data, "94"), Some(1), 3)]);
        game.invoked[1].push(inv(&data, "mal-7", 2));
        game.mana = [9, 9];
        pendp(&mut state, "133699", "switch-team-enemy", 2, "Manipulación", vec![("maxStars", 2)], "unlimited");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let t = match out {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.invoked[0].len(), 1);
        assert!(game.invoked[1].is_empty());
        assert!(state.protected_ids[0].is_empty(), "Getou no re-dispara protect-random-ally");

        // Invocarla directamente sí dispara su on-buy.
        let (mut g2, mut s2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        let mut rng2 = lcg(seed2);
        fire_invoked(&data, &mut g2, &mut s2, 0, &card(&data, "mal-7"), &mut rng2);
        assert_eq!(s2.protected_ids[0], vec!["mal-7".to_string()]);

        // quint/panda/enter-as-invoked no mueven ni liberan hueco al ser invocadas.
        for id in ["126372", "mal-164476", "22037"] {
            let (mut g3, mut s3, seed3) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
            let mut rng3 = lcg(seed3);
            let idx = fire_invoked(&data, &mut g3, &mut s3, 0, &card(&data, id), &mut rng3);
            assert_eq!(g3.invoked[0].len(), 1);
            assert_eq!(g3.invoked[0][idx].card.id_string(), id);
            assert!(!g3.invoked[0][idx].destroyed);
            assert_eq!(g3.results[0].moved_from, None);
            assert!(!g3.results[0].slot_freed);
        }
    }

    #[test]
    fn invocation_chain_fires_new_invoked_card_on_buy() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![(card(&data, "40"), Some(1), 2)]);
        let trigger = card(&data, "mal-155678");
        game.invoked[0].push(inv(&data, "mal-155678", 2));
        let mut rng = lcg(seed);
        fire_join_effects(&data, &mut game, &mut state, 0, &trigger, &mut rng);
        assert_eq!(game.invoked[0].len(), 2);
        assert_eq!(game.invoked[0][1].card.id_string(), "124381");
        assert!(game.invoked[0][1].zt_rolled, "Zero Two ejecuta zerotwo-coin-kill al ser invocada");
        assert!(game.results[0].destroyed);
    }
}

#[cfg(test)]
mod lote68_slot_invoke_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).unwrap().clone()
    }

    fn lcg(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            s as f64 / 4294967296.0
        }
    }

    fn setup(
        data: &GameData,
        cards: Vec<(CardData, Option<usize>, i64)>,
    ) -> (Game, AbilityState, u64) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _)| c.clone()).collect();
        let mut seed_state: u64 = 7;
        let mut rng = || {
            seed_state = seed_state.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed_state as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), max_items: Some(4), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        game.openings = cards.iter().map(|(c, _, _)| c.clone()).collect();
        game.results = cards
            .iter()
            .map(|(_, winner, stars)| RoundResult {
                winner: *winner,
                price: if winner.is_some() { Some(1) } else { None },
                unsold: false,
                stars: if winner.is_some() { Some(*stars) } else { None },
                ..Default::default()
            })
            .collect();
        game.bids = vec![[1, 1]; cards.len()];
        game.mana = [9, 9];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        game.slot_loss = [0, 0];
        (game, AbilityState::new(), seed_state)
    }

    fn pendp(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: Vec<(&str, i64)>, limit: &str) {
        let mut p = HashMap::new();
        for (k, v) in params {
            p.insert(k.to_string(), v);
        }
        state.pending[0].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: String::new(), desc: String::new(),
            mana: Some(mana), params: p, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid,
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            source_id: Some(source_id.to_string()),
            phase: None,
            params: HashMap::new(),
            mana_cost: 0,
            first_index: None,
            remaining: 0,
            picks: Vec::new(),
        }
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut r)
    }

    fn inv(data: &GameData, id: &str, stars: i64) -> InvokedCard {
        InvokedCard {
            flags: Default::default(), card: card(data, id), stars: Some(stars), star_delta: 0, bonus_points: 0,
            shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0,
        }
    }

    #[test]
    fn makima_steal_manual_and_auto_slot_loss_and_yellow() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "137080"), Some(0), 2),
            (card(&data, "126372"), Some(1), 2),
            (card(&data, "94"), Some(1), 5),
        ]);
        pendp(&mut state, "137080", "steal-one-star-men", 1, vec![("maxStars", 2)], "oncePerGame");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(game.results[1].stolen_makima);
        assert!(game.results[1].slot_freed);
        assert_eq!(game.results[2].winner, Some(1));
        assert_eq!(game.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&game, 1), 3);
        assert_eq!(slot_items_before(&game, 0, 3), 1, "solo Makima ocupa hueco propio");
        assert_eq!(slot_items_before(&game, 1, 3), 1, "la 3★ rival ocupa hueco; la robada no");
        let t: Vec<String> = state.history.iter().map(|h| history_text(h, &["Ana".into(), "Beto".into()])).collect();
        assert!(t.contains(&"Ronda 1 · Beto pierde 1 hueco(s) de equipo: Ana se lleva a Nino Nakano con «»".to_string()), "textos: {:?}", t);
        assert!(t.iter().any(|s| s.starts_with("Ronda 1 · Ana roba con «»")));

        // Ruta auto equivalente.
        let (mut g2, mut s2, seed2) = setup(&data, vec![
            (card(&data, "137080"), Some(0), 2),
            (card(&data, "126372"), Some(1), 2),
        ]);
        let mut rng2 = lcg(seed2);
        assert!(apply_auto_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2));
        assert_eq!(g2.results[1].winner, Some(0));
        assert!(g2.results[1].stolen_makima);
        assert!(g2.results[1].slot_freed);
        assert_eq!(g2.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&g2, 1), 3);
        assert!(s2.history.iter().any(|h| h.typ == "slot-loss" && h.pid == Some(1) && h.target_pid == Some(0)));
    }

    #[test]
    fn hisoka_steal_and_destroyed_moved_card_never_occupies_slot() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "31"), Some(0), 2),
            (card(&data, "126372"), Some(1), 2),
        ]);
        pendp(&mut state, "31", "steal-up-to-3-stars", 2, vec![("maxStars", 2)], "unlimited");
        let mut rng = lcg(seed);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(game.results[1].stolen_makima);
        assert!(game.results[1].slot_freed);
        assert_eq!(game.results[1].paid_by, Some(1));
        assert_eq!(game.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&game, 1), 3);
        assert_eq!(slot_items_before(&game, 0, 2), 1);
        assert_eq!(slot_items_before(&game, 1, 2), 0);
        assert!(state.history.iter().any(|h| h.typ == "slot-loss" && h.pid == Some(1) && h.target_pid == Some(0)));

        // Destruir la robada no la convierte en ocupante de hueco.
        let dt = tgt(1, "death-note", "80");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut dt.clone(), 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].destroyed);
        assert!(game.results[1].slot_freed);
        assert_eq!(slot_items_before(&game, 0, 2), 1, "la robada destruida no ocupa hueco");
    }

    #[test]
    fn shigeo_moves_both_directions_slot_loss_yellow() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "89616"), Some(0), 2),
            (card(&data, "126372"), Some(1), 2),
        ]);
        pendp(&mut state, "89616", "move-up-to-3-stars", 2, vec![("maxStars", 3)], "unlimited");
        let mut rng = lcg(seed);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].winner, Some(0));
        assert_eq!(game.results[1].moved_from, Some(1));
        assert!(game.results[1].slot_freed);
        assert_eq!(game.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&game, 1), 3);
        assert_eq!(slot_items_before(&game, 0, 2), 1);

        let (mut g2, mut s2, seed2) = setup(&data, vec![
            (card(&data, "89616"), Some(0), 2),
            (card(&data, "126372"), Some(0), 2),
        ]);
        pendp(&mut s2, "89616", "move-up-to-3-stars", 2, vec![("maxStars", 3)], "unlimited");
        let mut rng2 = lcg(seed2);
        let mut t2 = match activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut g2, &mut s2, &mut t2, 1, &mut rng2), Ok(ResolveOutcome::Done)));
        assert_eq!(g2.results[1].winner, Some(1));
        assert_eq!(g2.results[1].moved_from, Some(0));
        assert!(g2.results[1].slot_freed);
        assert_eq!(g2.slot_loss, [1, 0]);
        assert_eq!(max_items_for(&g2, 0), 3);
        assert_eq!(slot_items_before(&g2, 1, 2), 0);
    }

    #[test]
    fn sasuke_switch_frees_own_slot_no_slot_loss_yellow_for_rival() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "13"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
        ]);
        game.max_items = 1; // rival lleno: ya no bloquea el cambio
        pendp(&mut state, "13", "switch-team-self", 1, vec![], "unlimited");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[0].winner, Some(1));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(max_items_for(&game, 0), 1);
        assert_eq!(max_items_for(&game, 1), 1);
        assert_eq!(slot_items_before(&game, 0, 2), 0);
        assert_eq!(slot_items_before(&game, 1, 2), 1);
        assert!(state.history.iter().any(|h| h.typ == "sasuke-switch"));
        assert!(!state.history.iter().any(|h| h.typ == "slot-loss"));
    }

    #[test]
    fn usopp_gift_frees_his_slot_no_slot_loss_yellow_for_rival() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "724"), Some(0), 2),
            (card(&data, "40"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
        ]);
        game.max_items = 1;
        pendp(&mut state, "724", "send-last-won", 0, vec![], "oncePerGame");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(1));
        assert_eq!(game.results[1].moved_from, Some(0));
        assert!(game.results[1].slot_freed);
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(slot_items_before(&game, 0, 3), 1);
        assert_eq!(slot_items_before(&game, 1, 3), 1);
        assert!(!state.history.iter().any(|h| h.typ == "slot-loss"));
    }

    #[test]
    fn law_swap_no_slot_loss_no_flags_normal_slots() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "13767"), Some(0), 2),
            (card(&data, "126372"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
        ]);
        pendp(&mut state, "13767", "law-swap", 0, vec![], "unlimited");
        let mut rng = lcg(seed);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].winner, Some(1));
        assert_eq!(game.results[2].winner, Some(0));
        for idx in [1usize, 2] {
            assert_eq!(game.results[idx].moved_from, None);
            assert_eq!(game.results[idx].stolen_makima, false);
            assert_eq!(game.results[idx].slot_freed, false);
        }
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(slot_items_before(&game, 0, 3), 2);
        assert_eq!(slot_items_before(&game, 1, 3), 1);
        assert!(!state.history.iter().any(|h| h.typ == "slot-loss"));
    }

    #[test]
    fn random_invocations_only_ability_pool() {
        // Shinnosuke (mujeres): una mujer sin habilidad al frente no se elige.
        let mut data = GameData::load();
        let rize = card(&data, "mal-103409");
        assert_eq!(rize.gender, "Female");
        assert!(ability_for(&data, &rize, None).is_none());
        data.characters.retain(|c| c.id_string() != "mal-103409");
        data.characters.insert(0, rize);
        let (mut game, mut state, _seed) = setup(&data, vec![
            (card(&data, "mal-2951"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
        ]);
        pendp(&mut state, "mal-2951", "invoke-random-females", 5, vec![], "unlimited");
        let mut fixed_rng = || 0.0f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut fixed_rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.invoked[0].len(), 3);
        for invc in &game.invoked[0] {
            assert!(ability_for(&data, &invc.card, None).is_some(), "{} debe tener habilidad", invc.card.name);
            assert_ne!(invc.card.id_string(), "mal-103409");
        }

        // Megumi 1★: nunca la primera 1★ sin habilidad (mal-86683).
        let plain = GameData::load();
        let (mut g2, mut s2, _seed2) = setup(&plain, vec![
            (card(&plain, "126635"), Some(0), 2),
            (card(&plain, "94"), Some(1), 3),
        ]);
        let mut rng2 = || 0.0f64;
        assert!(apply_auto_ability(&plain, &mut g2, &mut s2, 0, 0, &mut rng2));
        assert_eq!(g2.invoked[0].len(), 1);
        assert!(ability_for(&plain, &g2.invoked[0][0].card, None).is_some());
        assert_ne!(g2.invoked[0][0].card.id_string(), "mal-86683");

        // Sintonía (mismo anime): descarta a Rize sin habilidad y elige a Kaneki.
        let mut custom = GameData::load();
        custom.abilities.insert("test-caller".to_string(), AbilityDef {
            effect: "invoke-same-anime".to_string(), mana: None, params: None, limit: None,
            trigger: None, label: Some("Sintonía".to_string()), desc: None, alt_image: None,
        });
        let caller = CardData { id: serde_json::Value::String("test-caller".to_string()), name: "Caller".to_string(), anime: "Tokyo Ghoul".to_string(), image: String::new(), gender: String::new(), favorites: 0, year: None };
        let rize_c = card(&custom, "mal-103409");
        let (mut g3, mut s3, _seed3) = setup(&custom, vec![
            (caller, Some(0), 2),
            (rize_c, None, 0),
            (card(&custom, "87275"), None, 0),
        ]);
        g3.index = 0;
        let mut rng3 = || 0.0f64;
        assert!(apply_auto_ability(&custom, &mut g3, &mut s3, 0, 0, &mut rng3));
        assert_eq!(g3.invoked[0].len(), 1);
        assert_eq!(g3.invoked[0][0].card.id_string(), "87275");

        // invoke-random (pool previa) y random_pool_char también filtran sin habilidad.
        let mut data2 = GameData::load();
        let (g4, _s4, _seed4) = setup(&data2, vec![
            (card(&data2, "mal-103409"), None, 0),
            (card(&data2, "87275"), None, 0),
            (card(&data2, "40"), Some(0), 2),
        ]);
        let mut rng4 = || 0.0f64;
        let picked = pool_invoke_candidate(&data2, &g4, 2, &mut rng4).unwrap();
        assert_eq!(picked.id_string(), "87275");
        let picked2 = random_pool_char(&data2, &g4, &mut rng4, &|c: &CardData| c.anime == "Tokyo Ghoul", None).unwrap();
        assert_eq!(picked2.id_string(), "87275");
        let _ = &mut data2;

        // Wiz (pay5-invoke-ally): descarta la 2★ sin habilidad y elige la que tiene.
        let (mut g6, mut s6, _seed6) = setup(&plain, vec![
            (card(&plain, "43814"), None, 0),
            (card(&plain, "136844"), None, 0),
            (card(&plain, "mal-123868"), Some(0), 2),
        ]);
        g6.index = 2;
        pendp(&mut s6, "mal-123868", "pay5-invoke-ally", 2, vec![], "unlimited");
        let mut rng6 = || 0.0f64;
        let out6 = activate_manual_ability(&plain, &mut g6, &mut s6, 0, 0, &mut rng6).unwrap();
        assert!(matches!(out6, ActivationOutcome::Direct));
        assert_eq!(g6.invoked[0].len(), 1);
        assert_eq!(g6.invoked[0][0].card.id_string(), "136844");
    }

    fn sukuna_fixture(data: &GameData) -> (Game, AbilityState, u64) {
        let (mut game, mut state, seed) = setup(data, vec![
            (card(data, "mal-175198"), Some(0), 2),
            (card(data, "126372"), Some(1), 2),
            (card(data, "126373"), Some(1), 2),
            (card(data, "126374"), Some(1), 2),
            (card(data, "126375"), Some(1), 2),
            (card(data, "mal-161470"), Some(1), 2),
            (card(data, "mal-164476"), Some(1), 2),
            (card(data, "22037"), Some(1), 2),
            (card(data, "309"), Some(1), 2),
            (card(data, "40"), Some(1), 3),
            (card(data, "31"), Some(1), 2),
            (card(data, "246"), Some(1), 4),
            (card(data, "62"), Some(0), 3),
        ]);
        for idx in 1..=8usize {
            game.results[idx].moved_from = Some(1);
            game.results[idx].slot_freed = true;
        }
        game.results[9].stolen_makima = true;
        game.results[9].slot_freed = true;
        game.results[10].moved_from = Some(0);
        game.results[10].slot_freed = true;
        game.invoked[0].push(inv(data, "62", 3));
        game.invoked[1].push(inv(data, "727", 3));
        game.invoked[1].push(inv(data, "40", 3));
        game.index = 0;
        game.instant_winner = Some(1);
        (game, state, seed)
    }

    #[test]
    fn sukuna_buy_and_invoke_purge_results_and_revoke_quint_win() {
        let data = GameData::load();
        // Comprada (on_round_resolved).
        let (mut game, mut state, seed) = sukuna_fixture(&data);
        let mut rng = lcg(seed);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        for idx in 1..=8usize {
            assert!(game.results[idx].destroyed, "result {} destruido", idx);
        }
        assert!(!game.results[9].destroyed, "robada por Makima sobrevive");
        assert!(!game.results[10].destroyed, "movida desde el otro equipo sobrevive");
        assert!(!game.results[11].destroyed, "carta normal rival sobrevive");
        assert!(!game.results[12].destroyed, "carta propia sobrevive");
        assert_eq!(stars_of(&data, &game, 11), 14, "Goku rival gana +10★ por baja aliada");
        assert!(game.invoked[1].is_empty(), "invocadas reales rivales purgadas");
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.instant_winner, None, "revoca la victoria por las cinco quintillizas");
        assert!(state.history.iter().any(|h| h.typ == "sukuna-purge" && h.count == Some(10)), "historial: {:?}", state.history.iter().map(|h| h.typ.clone()).collect::<Vec<_>>());

        // Invocada por Yuuji (invoke-sukuna manual).
        let (mut g2, mut s2, seed2) = sukuna_fixture(&data);
        g2.openings[0] = card(&data, "127212");
        g2.results[0] = RoundResult { winner: Some(0), price: Some(1), unsold: false, stars: Some(2), ..Default::default() };
        s2.pending[0].push(PendingAbility {
            id: "127212".to_string(), effect: "invoke-sukuna".to_string(), label: "Sukuna, ven".to_string(), desc: String::new(),
            mana: Some(2), params: HashMap::new(), limit: "oncePerGame".to_string(), trigger: "manual".to_string(),
        });
        let mut rng2 = lcg(seed2);
        let out = activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        for idx in 1..=8usize {
            assert!(g2.results[idx].destroyed, "result {} destruido vía invocación", idx);
        }
        assert!(!g2.results[9].destroyed);
        assert!(!g2.results[10].destroyed);
        assert!(g2.invoked[1].is_empty());
        assert_eq!(g2.invoked[0].len(), 2);
        assert_eq!(g2.invoked[0][1].card.id_string(), "mal-175198");
        assert_eq!(g2.instant_winner, None);
        assert!(s2.history.iter().any(|h| h.typ == "sukuna-purge" && h.count == Some(10)));

        // Invocación directa (fire_join_effects).
        let (mut g3, mut s3, seed3) = sukuna_fixture(&data);
        g3.invoked[1].truncate(1);
        g3.invoked[0].push(inv(&data, "mal-175198", 2));
        let sukuna = card(&data, "mal-175198");
        let mut rng3 = lcg(seed3);
        fire_join_effects(&data, &mut g3, &mut s3, 0, &sukuna, &mut rng3);
        assert!(g3.results[1].destroyed);
        assert!(g3.invoked[1].is_empty());
        assert_eq!(g3.instant_winner, None);
        assert!(s3.history.iter().any(|h| h.typ == "sukuna-purge" && h.count == Some(9)));

        // Anya bloquea toda la purga.
        let (mut g4, mut s4, seed4) = sukuna_fixture(&data);
        g4.openings[0] = card(&data, "138100");
        g4.results[0] = RoundResult { winner: Some(0), price: Some(1), unsold: false, stars: Some(3), ..Default::default() };
        g4.invoked[0].push(inv(&data, "mal-175198", 2));
        let mut rng4 = lcg(seed4);
        fire_join_effects(&data, &mut g4, &mut s4, 0, &sukuna, &mut rng4);
        assert!(!g4.results[1].destroyed, "Anya impide destruir");
        assert_eq!(g4.invoked[1].len(), 2, "las invocadas rivales se quedan");
        assert!(!s4.history.iter().any(|h| h.typ == "sukuna-purge"));
    }

    #[test]
    fn hancock_entry_damage_on_buy_and_invoke_manual_still_once() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "16342"), Some(0), 4),
            (card(&data, "40"), Some(1), 3),
            (card(&data, "94"), Some(1), 3),
            (card(&data, "62"), Some(0), 3),
        ]);
        let mut rng = lcg(seed);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(stars_of(&data, &game, 1), 2, "hombre rival -1★ al comprarla");
        assert_eq!(stars_of(&data, &game, 2), 3, "mujer rival intacta");
        assert_eq!(stars_of(&data, &game, 3), 3, "hombre propio intacto");
        let pending = state.pending[0].iter().find(|p| p.effect == "hancock-stone").cloned().expect("manual disponible");
        state.pending[0].retain(|p| p.effect != "hancock-stone");
        state.pending[0].push(pending.clone());
        let idx = state.pending[0].len() - 1;
        game.mana = [9, 9];
        state.turn_round = 0;
        state.turn_active = 0;
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert_eq!(game.results[1].flags.get("hancockBlocked").copied(), Some(1));
        // Segunda activación rechazada por 1/partida sin cobrar maná.
        state.pending[0].push(pending);
        let idx2 = state.pending[0].len() - 1;
        game.mana = [9, 9];
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx2, &mut rng).is_err());
        assert_eq!(game.mana, [9, 9]);

        // Invocada: también daña a los hombres rivales al entrar.
        let (mut g2, mut s2, seed2) = setup(&data, vec![
            (card(&data, "94"), Some(1), 3),
            (card(&data, "40"), Some(1), 3),
            (card(&data, "94"), Some(1), 3),
        ]);
        let hancock = card(&data, "16342");
        push_invoked(&data, &mut g2, &mut s2, 0, hancock.clone());
        let mut rng2 = lcg(seed2);
        fire_join_effects(&data, &mut g2, &mut s2, 0, &hancock, &mut rng2);
        assert_eq!(stars_of(&data, &g2, 1), 2, "hombre rival -1★ al invocarla");
        assert_eq!(stars_of(&data, &g2, 0), 3, "mujer rival intacta");
        assert_eq!(stars_of(&data, &g2, 2), 3, "otra mujer intacta");
    }

    #[test]
    fn ulquiorra_entry_peek_bought_and_invoked() {
        let data = GameData::load();
        let (mut game, mut state, seed) = setup(&data, vec![
            (card(&data, "1081"), Some(0), 3),
            (card(&data, "40"), None, 0),
            (card(&data, "62"), None, 0),
        ]);
        let mut rng = lcg(seed);
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.ulquiorra_peek, [Some(1), None]);
        assert!(state.pending[0].iter().any(|p| p.effect == "ulquiorra-peek"));
        assert_eq!(game.mana[0], 9, "la manual no se cobra al comprar");

        let (mut g2, mut s2, seed2) = setup(&data, vec![
            (card(&data, "40"), Some(1), 2),
            (card(&data, "62"), None, 0),
        ]);
        let ulq = card(&data, "1081");
        push_invoked(&data, &mut g2, &mut s2, 0, ulq.clone());
        let mut rng2 = lcg(seed2);
        fire_join_effects(&data, &mut g2, &mut s2, 0, &ulq, &mut rng2);
        assert_eq!(s2.ulquiorra_peek, [Some(1), None]);

        // Última puja: no marca nada ni rompe.
        let (mut g3, mut s3, seed3) = setup(&data, vec![(card(&data, "40"), Some(1), 2)]);
        push_invoked(&data, &mut g3, &mut s3, 0, ulq.clone());
        let mut rng3 = lcg(seed3);
        fire_join_effects(&data, &mut g3, &mut s3, 0, &ulq, &mut rng3);
        assert_eq!(s3.ulquiorra_peek, [None, None]);
    }

    #[test]
    fn history_text_slot_loss_and_stars_shield() {
        let players = vec!["Ana".to_string(), "Beto".to_string()];
        let loss_text = history_text(&HistoryEntry {
            typ: "slot-loss".to_string(), pid: Some(1), target_pid: Some(0), round: 2,
            name: Some("Nino Nakano".to_string()), anime: Some("The Quintessential Quintuplets".to_string()),
            label: Some("Control".to_string()), amount: Some(1), ..Default::default()
        }, &players);
        assert_eq!(loss_text, "Ronda 2 · Beto pierde 1 hueco(s) de equipo: Ana se lleva a Nino Nakano con «Control»");
        let shield_text = history_text(&HistoryEntry {
            typ: "stars-shield".to_string(), pid: Some(0), round: 1,
            name: Some("Yuujiro Hanma".to_string()), label: Some("Depilate".to_string()),
            amount: Some(67), shield: true, ..Default::default()
        }, &players);
        assert_eq!(shield_text, "Ronda 1 · Ana gana +67★ y un escudo con «Depilate» (Yuujiro Hanma)");
        let no_shield = history_text(&HistoryEntry {
            typ: "stars-shield".to_string(), pid: Some(0), round: 1,
            name: Some("Yuujiro Hanma".to_string()), label: Some("Depilate".to_string()),
            amount: Some(67), shield: false, ..Default::default()
        }, &players);
        assert_eq!(no_shield, "Ronda 1 · Ana gana +67★ con «Depilate» (Yuujiro Hanma)");
    }

    mod batch_dbz_tests {
        use super::*;
        use crate::state::{create_game, GameOptions};

        fn c(data: &GameData, id: &str) -> CardData {
            data.characters.iter().find(|x| x.id_string() == id).cloned().expect("carta")
        }

        fn own(data: &GameData, cards: Vec<CardData>) -> (Game, AbilityState) {
            let _ = data;
            let mut rng = || 0.42f64;
            let openings = cards.clone();
            let mut game = create_game(&["A", "B"], 0, &openings, &mut rng, &GameOptions { count: Some(openings.len()), ..Default::default() }).unwrap();
            game.openings = openings;
            for r in game.results.iter_mut() {
                *r = RoundResult { winner: Some(0), price: Some(1), stars: Some(3), ..Default::default() };
            }
            (game, AbilityState::new())
        }

        fn pending(id: &str, effect: &str, label: &str, params: &[(&str, i64)], mana: i64, limit: &str) -> PendingAbility {
            let mut map = std::collections::HashMap::new();
            for (k, v) in params {
                map.insert(k.to_string(), *v);
            }
            PendingAbility {
                id: id.to_string(), effect: effect.to_string(), label: label.to_string(), desc: String::new(),
                mana: Some(mana), params: map, limit: limit.to_string(), trigger: "manual".to_string(),
            }
        }

        fn pending_targeting(data: &GameData, game: &mut Game, state: &mut AbilityState, p: PendingAbility, rng: &mut dyn FnMut() -> f64) -> Targeting {
            state.pending[0].push(p);
            let idx = state.pending[0].len() - 1;
            match activate_manual_ability(data, game, state, 0, idx, rng).unwrap() {
                ActivationOutcome::NeedsTargeting(t) => t,
                _ => panic!("esperaba targeting"),
            }
        }

        #[test]
        fn batch_data_names_stars_and_abilities() {
            let data = GameData::load();
            assert_eq!(c(&data, "mal-2159").name, "Krillin");
            assert_eq!(c(&data, "mal-4318").name, "A-18");
            assert_eq!(c(&data, "mal-3694").name, "Freeza");
            assert_eq!(data.base_stars("64771"), Some(3));
            assert_eq!(data.base_stars("mal-2159"), Some(3));
            assert_eq!(data.base_stars("mal-4318"), Some(2));
            assert_eq!(data.base_stars("mal-3694"), Some(4));
            let gendou = ability_for(&data, &c(&data, "mal-1257"), None).unwrap();
            assert_eq!(gendou.effect, "geass-transfer");
            assert_eq!(gendou.label.as_deref(), Some("Manipulación"));
            let freeza = ability_for(&data, &c(&data, "mal-3694"), None).unwrap();
            assert_eq!(freeza.effect, "destroy-planet");
            assert_eq!(freeza.mana, Some(3));
            assert_eq!(freeza.limit, "oncePerGame");
            let naruto = ability_for(&data, &c(&data, "17"), None).unwrap();
            assert_eq!(naruto.params.get("dice").copied(), Some(2));
            assert_eq!(naruto.params.get("selfBurn").copied(), Some(3));
            let krillin = ability_for(&data, &c(&data, "mal-2159"), None).unwrap();
            assert_eq!(krillin.limit, "unlimited");
            assert_eq!(ability_for(&data, &c(&data, "mal-4318"), None).unwrap().mana, Some(0));
        }

        #[test]
        fn batch_entry_effects() {
            let data = GameData::load();
            let mut rng = || 0.5f64;

            let (mut game, mut state) = own(&data, vec![c(&data, "17"), c(&data, "94")]);
            game.results[0].stars = Some(5);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            assert_eq!(stars_now(&data, &game, 0, 0), 13);
            assert_eq!(game.results[0].burn_turns, 3);

            let (mut game, mut state) = own(&data, vec![c(&data, "22036"), c(&data, "94")]);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            assert_eq!(stars_now(&data, &game, 0, 0), 7);

            let (mut game, mut state) = own(&data, vec![c(&data, "84677"), c(&data, "94"), c(&data, "94")]);
            game.results[1].winner = Some(1);
            game.results[1].stars = Some(1);
            game.results[2].winner = Some(1);
            game.results[2].stars = Some(2);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            assert!(game.results[1].destroyed);
            assert!(!game.results[2].destroyed);

            let (mut game, mut state) = own(&data, vec![c(&data, "64771"), c(&data, "94")]);
            game.results[0].stars = Some(3);
            game.results[1].stars = Some(4);
            let mut zero = || 0.0f64;
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut zero);
            assert_eq!(stars_now(&data, &game, 0, 0), 9);
            assert_eq!(stars_now(&data, &game, 1, 0), 4);

            let (mut game, mut state) = own(&data, vec![c(&data, "86"), c(&data, "1261")]);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            apply_auto_ability(&data, &mut game, &mut state, 0, 1, &mut rng);
            assert!(state.protected_ids[0].contains(&"86".to_string()));
            assert!(game.results[1].taunt);

            let (mut game, mut state) = own(&data, vec![c(&data, "mal-1892"), c(&data, "94")]);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            assert_eq!(game.results[0].moved_from, Some(0));
            assert!(game.results[0].slot_freed);
        }

        #[test]
        fn batch_shinji_targeting() {
            let data = GameData::load();
            let mut rng = || 0.5f64;
            let (mut game, mut state) = own(&data, vec![c(&data, "89"), c(&data, "94")]);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            let mut targeting = state.auto_targeting.take().expect("shield-ally-choice targeting");
            assert_eq!(targeting.effect, "shield-ally-choice");
            resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng).unwrap();
            assert!(game.results[1].shield);
            assert!(!game.results[0].shield);

            let (mut game2, mut state2) = own(&data, vec![c(&data, "89"), c(&data, "94")]);
            game2.results[1].winner = Some(1);
            apply_auto_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng);
            assert!(state2.auto_targeting.is_none());
        }

        #[test]
        fn batch_manual_effects_and_planet() {
            let data = GameData::load();
            let mut rng = || 0.5f64;

            // Freeza: 3 maná, 1/partida, marca el planeta y gotea huecos al final de ronda.
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-3694"), c(&data, "94")]);
            game.mana[0] = 9;
            state.pending[0].push(pending("mal-3694", "destroy-planet", "Supernova", &[], 3, "oncePerGame"));
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
            assert!(game.planet_destroyed);
            assert_eq!(game.mana[0], 6);
            assert!(has_used_once(&game.results[0], "destroy-planet"));
            state.pending[0].push(pending("mal-3694", "destroy-planet", "Supernova", &[], 3, "oncePerGame"));
            let idx = state.pending[0].len() - 1;
            assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());
            game.slot_loss = [100, 0];
            let mut high = || 0.9f64;
            end_of_round_states(&data, &mut game, &mut state, &mut high);
            assert_eq!(game.slot_loss, [100, 1]);
            game.slot_loss = [100, 100];
            end_of_round_states(&data, &mut game, &mut state, &mut high);
            assert_eq!(game.slot_loss, [100, 100]);

            // Gendou: geass-transfer con etiqueta Manipulación.
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-1257"), c(&data, "94")]);
            game.mana[0] = 9;
            game.results[1].winner = Some(1);
            game.results[1].stars = Some(4);
            let mut t = pending_targeting(&data, &mut game, &mut state, pending("mal-1257", "geass-transfer", "Manipulación", &[("gain", 1), ("damage", 1)], 1, "unlimited"), &mut rng);
            assert_eq!(t.phase.as_deref(), Some("ally"));
            resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng).unwrap();
            resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
            assert_eq!(game.mana[0], 8);
            assert_eq!(stars_now(&data, &game, 0, 0), 4);
            assert_eq!(stars_now(&data, &game, 1, 1), 3);

            // Krillin: 2 maná, sin límite, divide a la baja y destruye a 0★.
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-2159"), c(&data, "94")]);
            game.mana[0] = 9;
            game.results[1].winner = Some(1);
            game.results[1].stars = Some(5);
            for (expected_stars, expected_mana) in [(Some(2), 7i64), (Some(1), 5), (None, 3)] {
                let mut t = pending_targeting(&data, &mut game, &mut state, pending("mal-2159", "divide-stars", "Kienzan", &[("divisor", 2)], 2, "unlimited"), &mut rng);
                resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
                assert_eq!(game.mana[0], expected_mana);
                match expected_stars {
                    Some(s) => assert_eq!(stars_now(&data, &game, 1, 1), s),
                    None => assert!(game.results[1].destroyed),
                }
            }

            // A-18: 0 maná, 1/partida, 2 de daño normal.
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-4318"), c(&data, "94")]);
            game.mana[0] = 9;
            game.results[1].winner = Some(1);
            game.results[1].stars = Some(4);
            let mut t = pending_targeting(&data, &mut game, &mut state, pending("mal-4318", "rival-damage", "Barrera de energía", &[("damage", 2)], 0, "oncePerGame"), &mut rng);
            resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).unwrap();
            assert_eq!(stars_now(&data, &game, 1, 1), 2);
            assert_eq!(game.mana[0], 9);
            assert!(has_used_once(&game.results[0], "rival-damage"));
            state.pending[0].push(pending("mal-4318", "rival-damage", "Barrera de energía", &[("damage", 2)], 0, "oncePerGame"));
            let idx = state.pending[0].len() - 1;
            assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());

            // Misato: 1 maná, +2★ a la carta aliada viva con menos estrellas.
            let (mut game, mut state) = own(&data, vec![c(&data, "1259"), c(&data, "94")]);
            game.mana[0] = 9;
            game.results[1].stars = Some(2);
            state.pending[0].push(pending("1259", "bless-lowest-ally", "Estratega", &[("stars", 2)], 1, "unlimited"));
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
            assert_eq!(game.mana[0], 8);
            assert_eq!(stars_now(&data, &game, 1, 0), 4);
        }

        #[test]
        fn batch_old_save_defaults_planet_destroyed() {
            let data = GameData::load();
            let (game, _state) = own(&data, vec![c(&data, "94")]);
            let mut value = serde_json::to_value(&game).unwrap();
            value.as_object_mut().unwrap().remove("planetDestroyed");
            let old: Game = serde_json::from_value(value).unwrap();
            assert!(!old.planet_destroyed);
        }

        #[test]
        fn batch_shinji_targetable_only_other_living_allies() {
            let data = GameData::load();
            let mut rng = || 0.5f64;
            let (mut game, mut state) = own(&data, vec![c(&data, "89"), c(&data, "94"), c(&data, "94")]);
            apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
            let t = state.auto_targeting.clone().expect("shield-ally-choice targeting");
            assert!(card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(1), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(0), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, None, Some(0)));
            game.results[1].destroyed = true;
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(1), None));
            game.results[1].destroyed = false;
            game.results[1].moved_from = Some(0);
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(1), None));
        }
    }
}
