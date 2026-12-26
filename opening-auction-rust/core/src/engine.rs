//! Núcleo del motor de habilidades — port de las partes genéricas de
//! `app.js` (resolución de habilidades, estrellas, daño y coste).
//! Los casos concretos por efecto (targeting, invocaciones, aura de
//! Shikamaru, copia de Chrollo…) se portan por tandas en pasos siguientes;
//! aquí solo vive la lógica compartida que usan todos.

use crate::state::{stars_for_index, Game, InvokedCard, RoundResult};
use crate::{AbilityDef, CardData, GameData};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};


pub const TRACE_LIMIT: usize = 1000;

pub fn trace_log(state: &mut AbilityState, line: impl Into<String>) {
    let line = line.into();
    if line.is_empty() { return; }
    state.trace.push(format!("[{:03}] {}", state.trace.len() + 1, line));
    if state.trace.len() > TRACE_LIMIT {
        let excess = state.trace.len() - TRACE_LIMIT;
        state.trace.drain(0..excess);
    }
}

fn trace_snapshot(data: &GameData, game: &Game, state: &AbilityState) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for pid in 0..2 {
        m.insert(format!("J{} dinero", pid + 1), format!("{} (bonus {})", crate::state::saldo_before(game, pid, game.results.len()), game.money_bonus[pid]));
        m.insert(format!("J{} mana", pid + 1), format!("{}/{}", game.mana[pid], game.max_mana[pid]));
        m.insert(format!("J{} huecos", pid + 1), format!("usados {} / max {} (slot_loss {})", crate::state::slot_items_before(game, pid, game.results.len()), crate::state::max_items_for(game, pid), game.slot_loss[pid]));
        m.insert(format!("J{} pendientes", pid + 1), state.pending[pid].iter().map(|p| format!("{}:{} ({} mana)", p.label, p.id, p.mana.unwrap_or(0))).collect::<Vec<_>>().join(", "));
        let invs: Vec<String> = game.invoked[pid].iter().enumerate().map(|(j, inv)| {
            let st = invoked_stars_now(data, game, inv, pid);
            format!("#{} {} {}* esc:{} pet:{} flags:{:?}", j + 1, inv.card.name, st, inv.shield as i32, petrified_active_invoked(game, inv) as i32, inv.flags)
        }).collect();
        m.insert(format!("J{} invocadas", pid + 1), invs.join(" | "));
    }
    m.insert("turno".to_string(), format!("activo J{} ronda {} silenciado J1:{} J2:{}", state.turn_active + 1, state.turn_round, state.silenced[0] as i32, state.silenced[1] as i32));
    m.insert("targeting".to_string(), match &state.auto_targeting {
        Some(t) => format!("J{} {} rest={} picks={:?} params={:?}", t.pid + 1, t.effect, t.remaining, t.picks, t.params),
        None => String::new(),
    });
    for i in 0..game.results.len() {
        let r = &game.results[i];
        if r.winner.is_none() && !r.destroyed && !r.unsold { continue; }
        let Some(o) = game.openings.get(i) else { continue; };
        let owner = r.winner.or(r.destroyed_owner).unwrap_or(0);
        let mut rc = r.clone();
        let st = card_stars(data, game, o, owner, &mut rc);
        m.insert(format!("hueco#{}", i + 1), format!(
            "{} ({}) dueño:J{} {}* escudo:{} destruida:{} movida:{} protegida:{} petrificada:{} flags:{:?}",
            o.name, o.anime, r.winner.map(|w| w as i64 + 1).unwrap_or(0), st, r.shield as i32, r.destroyed as i32,
            (r.moved_from.is_some() || r.stolen_makima || r.slot_freed) as i32, r.protected as i32,
            (petrified_active_slot(game, r) || r.petrified_by.is_some()) as i32, r.flags
        ));
    }
    m
}

fn trace_diff_lines(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (k, v) in after {
        match before.get(k) {
            Some(o) if o == v => {}
            Some(o) => out.push(format!("{k}: {o} -> {v}")),
            None => out.push(format!("{k}: (nuevo) {v}")),
        }
    }
    for (k, o) in before {
        if !after.contains_key(k) { out.push(format!("{k}: {o} -> (desaparece)")); }
    }
    out
}

fn trace_emit(state: &mut AbilityState, action: &str, result: &str, before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) {
    trace_log(state, format!("{action} => {result}"));
    for d in trace_diff_lines(before, after) {
        trace_log(state, format!("    {d}"));
    }
}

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
    "demon-hunt", "flame-alchemy", "beerus-hakai", "kuma-vanish",
    "buu-cookie", "death-note", "pochita-bite", "transform-five", "saitama-punch",
    "steal-one-star-men", "koro-teach", "giyuu-water", "galaxy-impact", "kamusari", "marco-heal", "final-flash",
    "protect-buff", "garou-hunt", "titan-form", "odokawa-discard", "askeladd-double",
    "karma-sting", "hancock-stone", "kuroko-discount", "netero-sacrifice", "rem-silence",
    "dazai-sacrifice", "bakugou-dice", "karasuma-drill", "ulquiorra-peek", "nobara-sting",
    "yumeko-roll", "chrollo-copy", "social-pressure", "star-platinum", "anti-magic", "magic-donut",
    "cavalry-charge", "win-current-auction",
    "self-taunt", "poison-strike", "taunt-burn-random", "burn-one", "burn-all-enemies",
    "fire-strike", "poison-one", "invoke-random-females", "clean-one-destroyed",
    "clean-destroyed", "newgate-quake", "switch-team-enemy", "double-stars", "roll-stars-shield",
    "bless-lowest-ally", "rival-damage", "destroy-planet",
    "pay5-mana-up", "cost-tax-enemy", "feitan-rain", "allmight-coin", "gohan-roll", "zeke-quake", "mihawk-slash", "meruem-execute",
    "gaara-sand", "eris-bark", "rudeus-summon", "loid-steal", "ryuk-dice", "aizen-hypnosis", "minato-rasengan", "perona-hollow", "ging-bless",
];

pub const BID_EFFECTS: &[&str] = &[
    "peek-next", "reroll-current", "extend-slots", "discard-nanami", "ulquiorra-peek", "win-current-auction",
];

/// Equivale a `canUseAbilityNow` de app.js: qué efectos puede activar `pid` ahora.
pub fn can_use_ability_now(game: &Game, state: &AbilityState, pid: usize, effect: &str) -> bool {
    if pid > 1 || game.instant_winner.is_some() {
        return false;
    }
    if MANUAL_EFFECTS.contains(&effect) && state.silenced[pid] {
        return false;
    }
    if game.finished {
        return state.turn_active == pid && !state.turn_passed[pid];
    }
    let resolved = game.results.get(game.index).map(crate::state::is_resolved).unwrap_or(false);
    if !resolved {
        if !BID_EFFECTS.contains(&effect) {
            return false;
        }
        return match &game.auction {
            Some(a) => a.round == game.index && a.turn == pid,
            None => true,
        };
    }
    state.turn_active == pid
}

/// Efectos dirigidos que golpean las estrellas del objetivo: el escudo no
/// bloquea la elección, lo consume `damage_card_stars` (absorbe el golpe y da
/// su +★). Los efectos dirigidos que no hacen daño siguen bloqueados.
pub const STAR_DAMAGE_EFFECTS: &[&str] = &[
    "bakugou-dice", "beerus-hakai", "buu-cookie", "demon-hunt", "divide-stars",
    "final-flash", "garou-hunt", "karma-sting", "kamusari",
    "minus-two-enemies", "odokawa-discard", "pochita-bite", "poison-rival-card", "giyuu-water",
    "psychic-destroy-weaker", "renji-roar", "steal-3-stars", "rival-damage", "mihawk-slash", "meruem-execute",
    "gaara-sand", "loid-steal", "minato-rasengan", "perona-hollow",
];

pub const PASSIVE_EFFECTS: &[&str] = &[
    "conditional-double-sakura", "conditional-double-mihawk",
    "conditional-plus1-no-kurapika", "conditional-double-chrollo", "combo-five",
    "dynamic-stars-sanji", "untargetable", "rival-even-bids", "immortal", "income-per-round-end",
    "rent-per-round", "kaguya-five-stars", "point-per-round-end", "leftover-to-points",
    "chika-point", "saiyan-bonus", "zenitsu-bonus", "ai-per-incorporation", "comeback-bonus",
    "mikey-vengeance", "senku-mana-round", "izuku-coin", "exodia-pair", "mana-regen-turn",
    "guts-shield", "team-plus-one", "sukuna-aura", "satan-gold", "inuyasha-reflect",
    "nagisa-observer", "asuka-rich", "shikamaru-aura", "enemy-move-lock",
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
    has_effect(data, entry, "untargetable") || has_effect(data, entry, "untargetable-enter-invoked") || has_effect(data, entry, "minato-rasengan") || has_effect(data, entry, "ging-bless") || result.copied_passive.as_deref() == Some("untargetable")
}

pub fn is_marco(data: &GameData, entry: &CardData) -> bool {
    has_effect(data, entry, "marco-heal")
}

fn emitter_alive(game: &Game, emitter_id: &str) -> bool {
    if emitter_id.is_empty() { return false; }
    game.results.iter().enumerate().any(|(i, r)| {
        !r.destroyed && r.winner.is_some() && r.flags.get("cookie").copied().unwrap_or(0) == 0
            && game.openings.get(i).map(|o| o.id_string() == emitter_id).unwrap_or(false)
    }) || game.invoked.iter().any(|list| list.iter().any(|inv| !inv.destroyed && inv.card.id_string() == emitter_id))
}

fn petrified_active_slot(game: &Game, r: &RoundResult) -> bool {
    !r.destroyed && r.petrified_by.as_deref().map(|id| emitter_alive(game, id)).unwrap_or(false)
}

fn petrified_active_invoked(game: &Game, inv: &InvokedCard) -> bool {
    if inv.destroyed { return false; }
    let id = inv.card.id_string();
    game.petrified_invoked.iter().any(|(target, emitter, _)| target == &id && emitter_alive(game, emitter))
}

pub fn is_petrified(game: &Game, entry: &CardData, result: &RoundResult) -> bool {
    petrified_active_slot(game, result)
        || game.petrified_invoked.iter().any(|(target, emitter, _)| target == &entry.id_string() && emitter_alive(game, emitter))
}

fn slot_ability_blocked(game: &Game, r: &RoundResult) -> bool {
    petrified_active_slot(game, r) || r.flags.contains_key("hancockBlocked")
}

fn invoked_ability_blocked(game: &Game, inv: &InvokedCard) -> bool {
    petrified_active_invoked(game, inv) || inv.flags.contains_key("hancockBlocked")
}

fn release_petrifications_for(data: &GameData, game: &mut Game, emitter_id: &str) {
    if emitter_id.is_empty() { return; }
    let mut slot_adds: Vec<(usize, CardData, i64)> = Vec::new();
    for (i, r) in game.results.iter_mut().enumerate() {
        if r.petrified_by.as_deref() == Some(emitter_id) {
            let lost = r.petrified_lost;
            r.petrified_by = None;
            r.petrified_lost = 0;
            if !r.destroyed && lost > 0 {
                if let Some(e) = game.openings.get(i) { slot_adds.push((i, e.clone(), lost)); }
            }
        }
    }
    for (i, e, lost) in slot_adds {
        let owner = game.results[i].winner.unwrap_or(0);
        let mut r = game.results[i].clone();
        add_card_stars(data, game, &e, owner, &mut r, lost);
        game.results[i] = r;
    }
    let mut inv_adds: Vec<(usize, usize, CardData, i64)> = Vec::new();
    let mut remaining: Vec<(String, String, i64)> = Vec::new();
    let old_inv = std::mem::take(&mut game.petrified_invoked);
    for (target, emitter, lost) in old_inv {
        if emitter == emitter_id {
            if let Some((owner, j, card)) = game.invoked.iter().enumerate().find_map(|(o, list)| {
                list.iter().enumerate().find(|(_, inv)| !inv.destroyed && inv.card.id_string() == target)
                    .map(|(j, inv)| (o, j, inv.card.clone()))
            }) {
                if lost > 0 { inv_adds.push((owner, j, card, lost)); }
            }
        } else {
            remaining.push((target, emitter, lost));
        }
    }
    game.petrified_invoked = remaining;
    for (owner, j, card, lost) in inv_adds {
        recv_add_stars(data, game, &card, owner, AutoReceiver::Invoked(owner, j), lost);
    }
}

pub fn base_stars(data: &GameData, entry: &CardData) -> i64 {
    if let Some(custom) = data.base_stars(&entry.id_string()) {
        if (1..=5).contains(&custom) {
            return custom;
        }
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
                bunny_form: inv.flags.get("bunnyForm").copied().unwrap_or(0) != 0,
                ..Default::default()
            },
        });
    }
    out
}

pub fn destroyed_entries(game: &Game, pid: usize) -> Vec<CollectionEntry> {
    let mut out = Vec::new();
    for (index, result) in game.results.iter().enumerate() {
        if result.destroyed && result.destroyed_owner == Some(pid) {
            if let Some(opening) = game.openings.get(index) {
                out.push(CollectionEntry { index: Some(index), opening: opening.clone(), result: result.clone() });
            }
        }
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

/// Coloca una puja de la puja por turnos online. Devuelve la puja aceptada.
pub fn auction_place_bid(data: &GameData, game: &mut Game, state: &AbilityState, pid: usize, requested: i64) -> Result<i64, String> {
    if pid > 1 {
        return Err("Jugador no valido.".to_string());
    }
    let idx = game.index;
    let Some(a) = game.auction.clone() else {
        return Err("La puja por turnos no esta activa.".to_string());
    };
    if game.finished || a.round != idx || game.results.get(idx).map(crate::state::is_resolved).unwrap_or(true) {
        return Err("La puja ya esta resuelta.".to_string());
    }
    if a.turn != pid {
        return Err("No es tu turno de puja.".to_string());
    }
    if !crate::state::can_player_win(game, pid, idx) {
        return Err("No puedes pujar en esta ronda.".to_string());
    }
    let unlimited = state.active_infinite[pid];
    let use_inf = unlimited && requested >= 9999;
    let even = !use_inf && rival_even_restricted(data, game, pid);
    let saldo = crate::state::saldo_before(game, pid, idx);
    let min_base = if even { 2 } else { 1 };
    let normalized = if use_inf {
        9999
    } else if even {
        even_bid_for(data, game, pid, requested.max(1), saldo)
    } else {
        requested.max(1)
    };
    let amount = crate::state::clamp_bid(game, pid, idx, normalized as f64, min_base, unlimited);
    match a.leader {
        Some(leader) => {
            if leader == pid {
                return Err("Ya tienes la puja mas alta.".to_string());
            }
            if amount <= a.amount {
                return Err(format!("Debes pujar mas de {} para superar la puja actual.", a.amount));
            }
        }
        None => {
            if amount < min_base {
                return Err(format!("La primera puja debe ser de al menos {}.", min_base));
            }
        }
    }
    if let Some(row) = game.bids.get_mut(idx) {
        row[pid] = amount;
    }
    game.auction = Some(crate::state::AuctionState {
        leader: Some(pid),
        amount,
        turn: 1 - pid,
        ..a
    });
    Ok(amount)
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

pub fn sanji_formula(data: &GameData, game: &Game, entry: &CardData, pid: usize, result: &RoundResult) -> i64 {
    let min_stars = copied_param(data, result, "minStars", 1);
    let base = if result.copied_passive.as_deref() == Some("dynamic-stars-sanji") {
        result.copied_params.as_ref().and_then(|p| p.get("baseStars")).copied().unwrap_or_else(|| base_stars(data, entry))
    } else {
        base_stars(data, entry)
    };
    let base = if base == 0 { base_stars(data, entry) } else { base };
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
                stars = sanji_formula(data, g, entry, pid, r) as f64;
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
    if entry.id_string() == id::KURAPIKA && has_rival(id::CHROLLO) {
        mult *= param_for_id(data, id::KURAPIKA, "conditional-double-chrollo", "mult").unwrap_or(2) as f64;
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
    if petrified_active_slot(game, result) {
        return 1;
    }
    let legacy = result.bonus_points;
    if is_sanji_card(data, entry, result) {
        return (sanji_formula(data, game, entry, pid, result) + result.star_delta + legacy).max(0);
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
    if has_effect(data, entry, "precision-shot") || result.copied_passive.as_deref() == Some("precision-shot") {
        let per = if result.copied_passive.as_deref() == Some("precision-shot") { copied_param(data, result, "bonusPer", 3) } else { param_for_entry(data, entry, "bonusPer").unwrap_or(3) };
        let mut count = 0i64;
        for (i, r) in game.results.iter().enumerate() {
            if r.winner != Some(pid) || r.destroyed || !crate::state::occupies_slot(r, pid) { continue; }
            let Some(o) = game.openings.get(i) else { continue; };
            if o.id_string() == entry.id_string() { continue; }
            // Evita recursión infinita si hay dos copias de la pasiva.
            if has_effect(data, o, "precision-shot") { continue; }
            let mut rc = r.clone();
            if card_stars(data, game, o, pid, &mut rc) == 3 { count += 1; }
        }
        bonus += per * count;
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
    if delta > 0 && petrified_active_slot(game, result) {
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
    let dying_id = entry.card.id_string();
    game.invoked[owner][idx].destroyed = true;
    nezuko_on_death(data, game, rng);
    release_petrifications_for(data, game, &dying_id);
    true
}

// Entrada de una invocada: si «Zona» de Aomine está pendiente para ese equipo,
// la carta entra con la mitad de sus estrellas finales (mínimo 1).
fn push_invoked(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, card: CardData) -> usize {
    let card_id = card.id_string();
    if let Some(removed_idx) = replace_future_opening_for_summon(data, game, &card_id) {
        for p in 0..2usize {
            if let Some(peek_idx) = state.ulquiorra_peek[p] {
                if peek_idx > removed_idx {
                    state.ulquiorra_peek[p] = Some(peek_idx - 1);
                } else if peek_idx == removed_idx && peek_idx >= game.openings.len() {
                    state.ulquiorra_peek[p] = None;
                }
            }
        }
    }
    let card_ref = card.clone();
    game.invoked[pid].push(InvokedCard { flags: Default::default(), card, stars: None, star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0 });
    let idx = game.invoked[pid].len() - 1;
    if state.zona_pending[pid] {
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
    }
    // Una invocada con habilidad manual queda disponible en el mismo turno.
    if let Some(ab) = ability_for(data, &card_ref, None) {
        if ab.trigger == "manual" && !state.pending[pid].iter().any(|p| p.id == card_id && p.effect == ab.effect) {
            award_manual_ability(data, state, pid, &card_ref, game.index as i64 + 1);
        }
    }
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

fn clear_won_result_freed(data: &GameData, game: &mut Game, index: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    let ok = clear_won_result(data, game, index, rng);
    if ok && index < game.results.len() {
        game.results[index].slot_freed = true;
    }
    ok
}

pub fn clear_won_result(data: &GameData, game: &mut Game, index: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    if index >= game.results.len() {
        return false;
    }
    let dying_card_id = game.openings.get(index).map(|o| o.id_string()).unwrap_or_default();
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
    release_petrifications_for(data, game, &dying_card_id);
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
    let is_guts = has_effect(data, &entry, "guts-shield") || game.results[index].copied_passive.as_deref() == Some("guts-shield");
    let gain = if is_guts { 2 } else { 0 };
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
    let gain = if has_effect(data, &inv.card, "guts-shield") { 2 } else { 0 };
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
        cost += r.mana_tax.max(0);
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

// Fuente propia de una habilidad pendiente: primero en huecos, luego en invocadas.
fn find_owned_receiver(game: &Game, pid: usize, id: &str, alive_only: bool) -> Option<AutoReceiver> {
    if id.is_empty() {
        return None;
    }
    if let Some(si) = game.results.iter().enumerate()
        .find(|(i, r)| r.winner == Some(pid) && (!alive_only || !r.destroyed) && game.openings.get(*i).map(|o| o.id_string() == id).unwrap_or(false))
        .map(|(i, _)| i)
    {
        return Some(AutoReceiver::Slot(si));
    }
    game.invoked.get(pid).and_then(|list| list.iter().enumerate()
        .find(|(_, inv)| (!alive_only || !inv.destroyed) && inv.card.id_string() == id)
        .map(|(i, _)| AutoReceiver::Invoked(pid, i)))
}

// Same search as find_source_item (own then rival slots), also covering invoked cards.
fn find_source_receiver(game: &Game, pid: usize, id: &str, alive_only: bool) -> Option<AutoReceiver> {
    if id.is_empty() {
        return None;
    }
    for owner in [pid, 1 - pid] {
        if let Some(si) = game.results.iter().enumerate()
            .find(|(i, r)| r.winner == Some(owner) && (!alive_only || !r.destroyed) && game.openings.get(*i).map(|o| o.id_string() == id).unwrap_or(false))
            .map(|(i, _)| i)
        {
            return Some(AutoReceiver::Slot(si));
        }
    }
    for owner in [pid, 1 - pid] {
        if let Some(idx) = game.invoked.get(owner).and_then(|list| list.iter().enumerate()
            .find(|(_, inv)| (!alive_only || !inv.destroyed) && inv.card.id_string() == id)
            .map(|(i, _)| i))
        {
            return Some(AutoReceiver::Invoked(owner, idx));
        }
    }
    None
}

fn entry_of_receiver(game: &Game, receiver: AutoReceiver) -> CardData {
    match receiver {
        AutoReceiver::Slot(i) => game.openings.get(i).cloned().unwrap_or_else(empty_card),
        AutoReceiver::Invoked(o, i) => game.invoked.get(o).and_then(|l| l.get(i)).map(|inv| inv.card.clone()).unwrap_or_else(empty_card),
    }
}

fn empty_card() -> CardData {
    CardData { id: Value::Null, name: String::new(), anime: String::new(), image: String::new(), gender: String::new(), favorites: 0, year: None }
}

fn recv_mana_tax(game: &Game, receiver: AutoReceiver) -> i64 {
    match receiver {
        AutoReceiver::Slot(i) => game.results.get(i).map(|r| r.mana_tax).unwrap_or(0),
        AutoReceiver::Invoked(o, i) => game.invoked.get(o).and_then(|l| l.get(i)).and_then(|inv| inv.flags.get("manaTax").copied()).unwrap_or(0),
    }
}

fn ochako_alive(data: &GameData, game: &Game, owner: usize) -> bool {
    game.results.iter().enumerate().any(|(i, r)| {
        r.winner == Some(owner) && !r.destroyed && game.openings.get(i).map(|o| has_effect(data, o, "enemy-move-lock")).unwrap_or(false)
    }) || game.invoked.get(owner).map(|l| l.iter().any(|inv| !inv.destroyed && has_effect(data, &inv.card, "enemy-move-lock"))).unwrap_or(false)
}

fn ochako_blocks_move(data: &GameData, game: &Game, mover: usize, target_owner: usize) -> bool {
    mover != target_owner && ochako_alive(data, game, target_owner)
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rolls: Vec<i64>,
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
    game.auction = None;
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
        "reiner-send" => format!("Ronda {r}: {who} gana a {name} y lo envía al equipo de {target_who} ocupando hueco"),
        "aina-gift" => format!("Ronda {r}: {who} da +{}★ a {name} con «{label}»", entry.amount.unwrap_or(2)),
        "gaara-sand" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: {}★ de daño{} y Gaara gana escudo", entry.amount.unwrap_or(2), if entry.destroyed { " (eliminada)" } else { "" }),
        "eris-bark" => format!("Ronda {r}: {who} usa «{label}» ({name}) y gana +{}★", entry.amount.unwrap_or(2)),
        "rudeus-summon" => format!("Ronda {r}: {who} usa «{label}» ({name}) y gana +{}★ e invoca a {target_who}", entry.amount.unwrap_or(2)),
        "loid-steal" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: baja de {}★ a {}★ y roba {}★", entry.from.unwrap_or(0), entry.to.unwrap_or(0), entry.amount.unwrap_or(0)),
        "ryuk-dice" => format!("Ronda {r}: {who} tira 1d{} con «{label}» ({name}): {}!{}", entry.sides.unwrap_or(50), entry.roll.unwrap_or(0), if entry.destroyed { format!(" elimina a {}", entry.name.as_deref().unwrap_or("un enemigo")) } else { String::new() }),
        "aizen-hypnosis" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: su habilidad manual queda inutilizada"),
        "minato-rasengan" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: {}★ de daño{}", entry.amount.unwrap_or(2), if entry.destroyed { " (eliminada; Minato gana +1★)" } else { "" }),
        "perona-hollow" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: queda a 1★"),
        "ging-bless" => format!("Ronda {r}: {who} da +{}★ a {name} con «{label}»", entry.amount.unwrap_or(1)),
        "allmight-coin" => format!("Ronda {r}: {who} tira 1d2 con «{label}» ({name}): {}", if entry.heads { format!("cara, +{}★", entry.amount.unwrap_or(5)) } else { "cruz, se queda en 1★".to_string() }),
        "feitan-rain" => format!("Ronda {r}: {who} reparte {} de daño con «{label}» ({name}) entre {} golpe(s)", entry.amount.unwrap_or(10), entry.count.unwrap_or(0)),
        "zeke-quake" => format!("Ronda {r}: {who} usa «{label}» ({name}): duplica sus estrellas e inflige {} de daño a {} enemigo(s)", entry.amount.unwrap_or(1), entry.count.unwrap_or(0)),
        "mihawk-slash" => format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: {} de daño{}", entry.amount.unwrap_or(0), if entry.destroyed { " (eliminada)" } else { "" }),
        "meruem-execute" => {
            if entry.destroyed {
                format!("Ronda {r}: {who} elimina a {name} de {target_who} con «{label}» y gana {}★ con 1d{}", entry.roll.unwrap_or(0), entry.sides.unwrap_or(6))
            } else {
                format!("Ronda {r}: {who} usa «{label}» sobre {name} de {target_who}: no queda eliminada")
            }
        }
        "cost-tax" => format!("Ronda {r}: {who} sube {} de maná el coste de «{label}» de {name} ({target_who}) el resto de la partida", entry.amount.unwrap_or(1)),
        "broly-erase" => format!("Ronda {r}: {who} activa «{label}» ({name}): elimina {} carta(s) enemiga(s) de más de 4 de maná", entry.count.unwrap_or(0)),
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
        "dofla-gain" => format!("Ronda {r} · {who} gana +{}★ con «{label}» al usar la habilidad", entry.amount.unwrap_or(1)),
        "giyuu-water" => format!("Ronda {r} · {who} usa «{label}» sobre {name} de {target_who}: {}★ de daño{} y cura el quemado de todas las cartas", entry.amount.unwrap_or(3), if entry.destroyed { " (eliminada)" } else { "" }),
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
        "hancock-stone" => format!("Ronda {r}: {who} petrifica a {name} de {target_who} con {label}: queda a 1 estrella y no puede usar su habilidad ni ganar estrellas hasta eliminar a Hancock"),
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
        "kenpachi-coin" => format!("Ronda {r} - Moneda de Kenpachi: {}", if entry.heads { "cara, vale 5 en esta puja" } else { "cruz, se queda en sus estrellas base" }),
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
    #[serde(default)]
    pub negated_manual_ids: Vec<Vec<String>>,
    pub active_infinite: [bool; 2],
    pub active_double: [bool; 2],
    pub negate_armed: [bool; 2],
    pub ulquiorra_peek: [Option<usize>; 2],
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(skip)]
    pub trace: Vec<String>,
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
        let mut s = Self { protected_ids: vec![Vec::new(), Vec::new()], negated_manual_ids: vec![Vec::new(), Vec::new()], ..Default::default() };
        s.trace.push("[001] [INICIO RONDA 1] puja abierta".to_string());
        s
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
    let source = find_owned_receiver(game, pid, &pending.id, false);
    let mut cost = pending.mana.map(|v| v.max(0)).unwrap_or(1);
    if pending.effect == "bankai" {
        let uses = match source {
            Some(AutoReceiver::Slot(si)) => game.results.get(si).map(|r| r.bankai_uses).unwrap_or(0),
            Some(AutoReceiver::Invoked(o, i)) => game.invoked.get(o).and_then(|l| l.get(i)).and_then(|inv| inv.flags.get("bankaiUses").copied()).unwrap_or(0),
            None => 0,
        };
        let extra = pending.params.get("extraMana").copied().unwrap_or_else(|| param_default(data, "bankai", "extraMana", 1));
        cost += uses * extra;
    }
    cost += state.manual_cost_plus[pid];
    if let Some(recv) = source {
        let off = match recv {
            AutoReceiver::Slot(si) => game.results[si].kuroko_discount,
            AutoReceiver::Invoked(_, _) => 0,
        };
        if off > 0 {
            cost = (cost - off).max(1);
        }
        cost += recv_mana_tax(game, recv).max(0);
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
    if petrified_active_invoked(game, inv) {
        return 1;
    }
    let mut pseudo = RoundResult { invoked: true, stars: inv.stars, star_delta: inv.star_delta, bonus_points: inv.bonus_points, shield: inv.shield, taunt: inv.taunt, poisoned: inv.poisoned, burn_turns: inv.burn_turns, ..Default::default() };
    card_stars(data, game, &inv.card, owner, &mut pseudo)
}

pub const TAUNT_TARGET_EFFECTS: &[&str] = &[
    "coin-delete", "delete-cheapest-rival", "delete-random-rival", "poison-strike", "pay5-delete-any",
    "minus-two-enemies", "renji-roar", "divide-stars", "geass-transfer", "steal-3-stars",
    "psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "beerus-hakai", "buu-cookie",
    "death-note", "kuma-vanish", "pochita-bite", "saitama-punch", "kamusari", "final-flash", "garou-hunt",
    "karma-sting", "hancock-stone", "netero-sacrifice", "dazai-sacrifice", "bakugou-dice",
    "nobara-sting", "cavalry-charge", "discard-delete-rival", "burn-one", "fire-strike",
    "poison-one", "taunt-burn-random", "poison-rival-card", "rival-minus2-best", "rival-damage",
    "giyuu-water",
];

pub fn effect_targets_invoked(effect: &str) -> bool {
    matches!(effect,
        "poison-rival-card" | "bakugou-dice" | "revive-own-destroyed" | "alluka-trade-revive"
        | "nobara-sting" | "psychic-destroy-weaker" | "demon-hunt" | "flame-alchemy"
        | "poison-strike" | "burn-one" | "fire-strike" | "poison-one" | "clean-one-destroyed"
        | "switch-team-enemy" | "rival-damage" | "giyuu-water" | "meruem-execute" | "mihawk-slash" | "cost-tax-enemy" | "gaara-sand" | "loid-steal" | "minato-rasengan" | "aizen-hypnosis" | "ging-bless" | "minus-two-enemies" | "perona-hollow" | "hancock-stone" | "steal-up-to-3-stars"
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
        let Some(src) = find_source_receiver(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) >= receiver_stars(data, game, src, pid) { return false; }
    }
    if effect == "netero-sacrifice" {
        if is_marco(data, entry) { return false; }
        let Some(src) = find_source_receiver(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) <= receiver_stars(data, game, src, pid) { return false; }
    }
    if matches!(effect, "dazai-sacrifice" | "demon-hunt" | "flame-alchemy" | "fire-strike") && is_marco(data, entry) { return false; }
    if effect == "psychic-destroy-weaker" {
        if is_marco(data, entry) || is_protected(state, owner, entry, r) { return false; }
        let Some(src) = find_source_receiver(game, pid, src_key, true) else { return false; };
        if stars_now(data, game, i, owner) >= receiver_stars(data, game, src, pid) { return false; }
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
        let Some(src) = find_source_receiver(game, pid, src_key, true) else { return false; };
        if invoked_stars_now(data, game, inv, owner) >= receiver_stars(data, game, src, pid) { return false; }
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
    let pid = targeting.pid;
    if pid > 1 || owner > 1 { return false; }
    let effect = targeting.effect.as_str();
    if index.is_some() == invoked_index.is_some() { return false; }
    let is_invoked = invoked_index.is_some();
    if is_invoked && !effect_targets_invoked(effect) { return false; }
    let (entry, result): (CardData, RoundResult) = if let Some(j) = invoked_index {
        let Some(inv) = game.invoked.get(owner).and_then(|v| v.get(j)) else { return false; };
        (inv.card.clone(), RoundResult {
            invoked: true,
            stars: inv.stars,
            star_delta: inv.star_delta,
            bonus_points: inv.bonus_points,
            shield: inv.shield,
            destroyed: inv.destroyed,
            destroyed_owner: if inv.destroyed { Some(owner) } else { None },
            taunt: inv.taunt,
            poisoned: inv.poisoned,
            burn_turns: inv.burn_turns,
            ..Default::default()
        })
    } else {
        let i = index.unwrap();
        let Some(o) = game.openings.get(i) else { return false; };
        let Some(r) = game.results.get(i) else { return false; };
        (o.clone(), r.clone())
    };
    let src_id = targeting.source_id.clone().filter(|s| !s.is_empty());
    let src_id_or = |default: &str| -> String { src_id.clone().unwrap_or_else(|| default.to_string()) };
    let src_recv = |id: &str, alive: bool| -> Option<AutoReceiver> {
        find_source_receiver(game, pid, id, alive)
    };
    let recv_stars = |recv: AutoReceiver| -> i64 {
        match recv {
            AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
            AutoReceiver::Invoked(o, i) => game.invoked.get(o).and_then(|v| v.get(i)).map(|inv| invoked_stars_now(data, game, inv, pid)).unwrap_or(0),
        }
    };
    let target_stars = || -> i64 {
        if let Some(j) = invoked_index {
            game.invoked.get(owner).and_then(|v| v.get(j)).map(|inv| invoked_stars_now(data, game, inv, owner)).unwrap_or(0)
        } else {
            let i = index.unwrap();
            let mut rr = game.results[i].clone();
            card_stars(data, game, &entry, owner, &mut rr)
        }
    };
    let base_stars = || -> i64 {
        data.characters.iter().position(|c| c.id_string() == entry.id_string())
            .map(|pos| crate::state::base_stars_for_index(data, pos)).unwrap_or(0)
    };
    let alive_ally = || result.winner == Some(pid) && !result.destroyed;
    let alive_enemy = || result.winner == Some(1 - pid) && !result.destroyed;

    if effect == "shield-ally-choice" {
        return !is_invoked && owner == pid && alive_ally() && result.moved_from.is_none()
            && !result.stolen_makima && targeting.first_index != index;
    }
    if effect == "koro-teach" {
        if is_invoked || owner != pid || !alive_ally() || result.moved_from.is_some() || result.stolen_makima || targeting.picks.contains(&index.unwrap()) {
            return false;
        }
        let id = src_id_or("65643");
        let Some(src) = src_recv(&id, true) else { return false; };
        if matches!(src, AutoReceiver::Slot(si) if Some(si) == index) { return false; }
        let koro = receiver_stars(data, game, src, pid);
        return target_stars() < koro;
    }
    if effect == "geass-transfer" {
        if targeting.phase.as_deref() == Some("enemy") {
            return !is_invoked && alive_enemy() && !is_untargetable(data, &entry, &result) && (owner != 1 - pid || !taunt_restriction_active(game, pid, effect) || taunt_legal_targets(data, game, state, pid, effect, Some(&targeting.params), targeting.source_id.as_deref()).contains(&TauntTarget::Slot(index.unwrap())));
        }
        return !is_invoked && alive_ally();
    }
    if effect == "cavalry-charge" {
        if targeting.phase.as_deref() == Some("enemy") {
            return !is_invoked && alive_enemy() && !is_protected(state, owner, &entry, &result)
                && !is_untargetable(data, &entry, &result) && !is_marco(data, &entry)
                && (owner != 1 - pid || !taunt_restriction_active(game, pid, effect) || taunt_legal_targets(data, game, state, pid, effect, Some(&targeting.params), targeting.source_id.as_deref()).contains(&TauntTarget::Slot(index.unwrap())));
        }
        return !is_invoked && alive_ally();
    }

    let is_revive = matches!(effect, "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed");
    let ally_effects = [
        "marco-heal", "protect-buff", "protect-choice", "equalize-ally-points", "odokawa-discard",
        "swap-one-anime", "revive-own-destroyed", "alluka-trade-revive", "clean-one-destroyed",
        "ging-bless", "shield-ally-choice", "koro-teach", "askeladd-double", "kuroko-discount",
        "netero-sacrifice", "dazai-sacrifice", "rem-silence",
    ];
    let any_owner_effects = ["copy-ability", "move-up-to-3-stars", "law-swap"];
    // Early-target effects whose expected owner is always the rival.
    let early_enemy = matches!(effect, "hancock-stone" | "rem-silence" | "netero-sacrifice" | "dazai-sacrifice" | "chrollo-copy");
    let expected_owner: Option<usize> = if is_revive {
        if !(result.destroyed && result.destroyed_owner == Some(pid)) { return false; }
        Some(pid)
    } else if ally_effects.contains(&effect) && !early_enemy {
        Some(pid)
    } else if any_owner_effects.contains(&effect) {
        result.winner
    } else {
        Some(1 - pid)
    };
    let Some(expected_owner) = expected_owner else { return false; };
    if owner != expected_owner { return false; }
    if !is_revive && ((!is_invoked && result.winner != Some(expected_owner)) || result.destroyed) { return false; }
    if is_revive && !result.destroyed { return false; }
    let exempt_generic = matches!(effect, "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed" | "copy-ability" | "marco-heal" | "protect-buff");
    if !exempt_generic && is_untargetable(data, &entry, &result) { return false; }
    if owner == 1 - pid && taunt_restriction_active(game, pid, effect) {
        let legal = taunt_legal_targets(data, game, state, pid, effect, Some(&targeting.params), targeting.source_id.as_deref());
        let ok = if let Some(i) = index { legal.contains(&TauntTarget::Slot(i)) } else if let Some(j) = invoked_index { legal.contains(&TauntTarget::Invoked(j)) } else { false };
        if !ok { return false; }
    }

    match effect {
        "chrollo-copy" => {
            if src_recv(&src_id_or("58"), true).is_none() { return false; }
            if result.flags.contains_key("abilityDisabled") || slot_ability_blocked(game, &result) { return false; }
            let Some(ab) = ability_for(data, &entry, None) else { return false; };
            return MANUAL_EFFECTS.contains(&ab.effect.as_str()) && ab.effect != "chrollo-copy";
        }
        "askeladd-double" => {
            if is_invoked || result.moved_from.is_some() || result.stolen_makima || result.invoked { return false; }
            let id = src_id_or("13020");
            let Some(src) = src_recv(&id, true) else { return false; };
            if matches!(src, AutoReceiver::Slot(si) if Some(si) == index) { return false; }
            if crate::state::saldo_before(game, pid, game.results.len()) < tparam(data, targeting, "euros", 5) { return false; }
            return target_stars() < receiver_stars(data, game, src, pid);
        }
        "hancock-stone" => {
            if is_marco(data, &entry) || entry.gender != "Male" { return false; }
            if find_owned_receiver(game, pid, &src_id_or("16342"), true).is_none() { return false; }
            return target_stars() > 1;
        }
        "kuroko-discount" => {
            if is_invoked || result.moved_from.is_some() || result.stolen_makima || result.invoked { return false; }
            let Some(ab) = ability_for(data, &entry, None) else { return false; };
            if !MANUAL_EFFECTS.contains(&ab.effect.as_str()) { return false; }
            if result.kuroko_discount > 0 { return false; }
            if ability_mana_cost(data, &entry, Some(&result)) + state.manual_cost_plus[pid] < 2 { return false; }
            return find_owned_receiver(game, pid, &src_id_or("mal-18769"), true).is_some();
        }
        "netero-sacrifice" => {
            if is_marco(data, &entry) { return false; }
            let Some(src) = src_recv(&src_id_or("mal-14489"), true) else { return false; };
            return target_stars() > receiver_stars(data, game, src, pid);
        }
        "dazai-sacrifice" => {
            if is_marco(data, &entry) { return false; }
            return src_recv(&src_id_or("89198"), true).is_some();
        }
        "rem-silence" => {
            if is_marco(data, &entry) || result.moved_from.is_some() || result.flags.contains_key("abilityDisabled") || slot_ability_blocked(game, &result) {
                return false;
            }
            if !ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false) { return false; }
            return src_recv(&src_id_or("88575"), true).is_some();
        }
        "marco-heal" => {
            let Some(pos) = data.characters.iter().position(|c| c.id_string() == entry.id_string()) else { return false; };
            return target_stars() < crate::state::base_stars_for_index(data, pos);
        }
        "protect-buff" => {
            let self_id = src_id_or("319");
            return entry.id_string() != self_id;
        }
        "odokawa-discard" => {
            if is_invoked || result.moved_from.is_some() || result.stolen_makima || result.invoked { return false; }
            let Some(src) = src_recv(&src_id_or("mal-191215"), true) else { return false; };
            if matches!(src, AutoReceiver::Slot(si) if Some(si) == index) { return false; }
            return crate::state::saldo_before(game, pid, game.results.len()) >= tparam(data, targeting, "euros", 10);
        }
        "ging-bless" => {
            let id = src_id_or("mal-26");
            let Some(src) = find_owned_receiver(game, pid, &id, true) else { return false; };
            return !(matches!(src, AutoReceiver::Slot(si) if Some(si) == index) || entry.id_string() == id);
        }
        "copy-ability" => {
            let Some(ab) = ability_for(data, &entry, None) else { return false; };
            if !MANUAL_EFFECTS.contains(&ab.effect.as_str()) { return false; }
            return find_source_receiver(game, pid, "85", false).is_some();
        }
        "move-up-to-3-stars" => {
            if owner == pid || is_invoked { return false; }
            if ochako_blocks_move(data, game, pid, owner) { return false; }
            let id = src_id_or("pending-shigeo");
            let Some(si) = find_owned_receiver(game, pid, &id, true) else { return false; };
            return target_stars() < recv_stars(si);
        }
        "law-swap" => {
            if is_invoked || result.moved_from.is_some() || result.stolen_makima || result.slot_freed || result.invoked { return false; }
            if is_protected(state, owner, &entry, &result) { return false; }
            if targeting.phase.as_deref() == Some("second") && targeting.first_index == Some(index.unwrap()) { return false; }
            return !ochako_blocks_move(data, game, pid, owner);
        }
        "karma-sting" => {
            if is_marco(data, &entry) { return false; }
            let id = src_id_or("71933");
            let Some(src) = src_recv(&id, false).filter(|r| !matches!(r, AutoReceiver::Slot(si) if Some(*si) == index)) else { return false; };
            return target_stars() < receiver_stars(data, game, src, pid);
        }
        "steal-up-to-3-stars" => {
            if base_stars() > tparam(data, targeting, "maxStars", 3) { return false; }
            if is_protected(state, owner, &entry, &result) || is_immortal(data, &entry, &result) { return false; }
            return !ochako_blocks_move(data, game, pid, owner);
        }
        "equalize-ally-points" => {
            if let Some(id) = src_id.clone() {
                if let Some(src) = src_recv(&id, false) {
                    if matches!(src, AutoReceiver::Slot(si) if Some(si) == index) { return false; }
                } else { return false; }
            }
            return true;
        }
        "unprotect" => return is_protected(state, owner, &entry, &result) || result.shield,
        "discard-delete-rival" => return base_stars() <= tparam(data, targeting, "maxStars", 4),
        "kamusari" => {
            if is_marco(data, &entry) || src_recv(&src_id_or("727"), true).is_none() { return false; }
            return target_stars() > tparam(data, targeting, "targetStars", 1);
        }
        "garou-hunt" => {
            if is_marco(data, &entry) || src_recv(&src_id_or("89277"), true).is_none() { return false; }
            return target_stars() <= tparam(data, targeting, "starsLimit", 3);
        }
        "psychic-destroy-weaker" => {
            if is_marco(data, &entry) { return false; }
            let Some(src) = src_recv(&src_id_or("90107"), true) else { return false; };
            return target_stars() < receiver_stars(data, game, src, pid);
        }
        "demon-hunt" | "flame-alchemy" | "final-flash" | "bakugou-dice" => return !is_marco(data, &entry),
        "switch-team-enemy" => {
            return target_stars() <= tparam(data, targeting, "maxStars", 2) && !ochako_blocks_move(data, game, pid, owner);
        }
        "perona-hollow" => {
            let key = if let Some(i) = index { i } else { usize::MAX - invoked_index.unwrap() };
            if targeting.picks.contains(&key) { return false; }
            return target_stars() > tparam(data, targeting, "targetStars", 1);
        }
        "meruem-execute" => return target_stars() == tparam(data, targeting, "targetStars", 1),
        "loid-steal" => return target_stars() > tparam(data, targeting, "targetStars", 1),
        "nobara-sting" => return is_invoked && !is_protected(state, owner, &entry, &result) && !is_marco(data, &entry),
        "swap-one-anime" | "protect-choice" => { if is_invoked { return false; } }
        "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed" => {}
        _ => {}
    }
    let _ = (alive_ally, alive_enemy);
    true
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
    trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}) por {} [{}]", name, owner + 1, label, round));
    let anime = game.openings.get(target).map(|o| o.anime.clone()).unwrap_or_default();
    log_hist2(state, game, HistoryEntry { typ: "burned".to_string(), pid: Some(actor), target_pid: Some(owner), round, label: Some(label.to_string()), name: Some(name), anime: Some(anime), ..Default::default() });
}

fn invoke_mark_poisoned_slot(data: &GameData, game: &mut Game, state: &mut AbilityState, target: usize, actor: usize, label: &str, round: i64) {
    let _ = data;
    let owner = game.results[target].winner.unwrap_or(1 - actor);
    game.results[target].poisoned = true;
    let name = game.openings.get(target).map(|o| o.name.clone()).unwrap_or_default();
    trace_log(state, format!("[VENENO] aplicado a {} (J{}) por {} [{}]", name, owner + 1, label, round));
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
    if game.instant_winner.is_some() {
        return Err("La partida ya ha terminado.".to_string());
    }
    if state.silenced[pid] {
        return Err("Estás silenciado: no puedes usar habilidades.".to_string());
    }
    let source = find_source_receiver(game, pid, &pending.id, false);
    let source_idx = match source { Some(AutoReceiver::Slot(si)) => Some(si), _ => None };
    if let Some(src) = source {
        match src {
            AutoReceiver::Slot(si) => {
                if slot_ability_blocked(game, &game.results[si]) {
                    return Err("Esta petrificada: no puede usar su habilidad.".to_string());
                }
                if source_flag(game, Some(si), "abilityDisabled") {
                    return Err("Está inutilizada: no puede usar su habilidad.".to_string());
                }
            }
            AutoReceiver::Invoked(owner, j) => {
                if let Some(inv) = game.invoked.get(owner).and_then(|l| l.get(j)) {
                    if invoked_ability_blocked(game, inv) {
                        return Err("Esta petrificada: no puede usar su habilidad.".to_string());
                    }
                    if inv.flags.contains_key("abilityDisabled") {
                        return Err("Está inutilizada: no puede usar su habilidad.".to_string());
                    }
                }
            }
        }
        let entry_clone = entry_of_receiver(game, src);
        let result_clone = receiver_pseudo(game, src);
        if is_shikamaru_blocked(data, game, &entry_clone, pid, &result_clone) {
            return Err("Está detenida por Shikamaru: no puede usar su habilidad.".to_string());
        }
        // Prechecks por efecto, ANTES de pagar.
        match pending.effect.as_str() {
            "steal-mana" => {
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "steal-mana") {
                    return Err("Manos rápidas: solo 1 vez por partida.".to_string());
                }
                if pending.limit == "oncePerRound" && recv_has_used_round(game, src, "steal-mana", state.turn_round) {
                    return Err("Manos rápidas: solo 1 vez por turno.".to_string());
                }
            }
            "chrollo-copy" => {
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "chrollo-copy") {
                    return Err("Cazador de habilidades: solo 1 vez por partida.".to_string());
                }
                let has_target = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(1 - pid)
                        && !r.destroyed
                        && !r.flags.contains_key("abilityDisabled")
                        && !slot_ability_blocked(game, r)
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
        let any_slot = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(owner) && !r.destroyed && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
        });
        let any_inv = game.invoked[owner].iter().any(|inv| {
            !inv.destroyed
                && !is_immortal(data, &inv.card, &RoundResult::default())
                && !is_untargetable(data, &inv.card, &RoundResult::default())
        });
        if !any_slot && !any_inv { return Err("El rival no tiene cartas borrables.".to_string()); }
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
        let Some(src) = find_source_receiver(game, pid, &pending.id, false) else {
            return Err("Askeladd ya no está en tu equipo.".to_string());
        };
        if receiver_destroyed(game, src) {
            return Err("Askeladd ya no está en tu equipo.".to_string());
        }
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "askeladd-double") {
            return Err("Guerrero elegido: solo 1 vez por partida.".to_string());
        }
        let cost_euros = pending.params.get("euros").copied().unwrap_or_else(|| param_default(data, "askeladd-double", "euros", 5));
        if crate::state::saldo_before(game, pid, game.results.len()) < cost_euros {
            return Err(format!("Askeladd: necesitas {cost_euros} € para elegir guerrero."));
        }
        let src_stars = receiver_stars(data, game, src, pid);
        let has_ally = game.results.iter().enumerate().any(|(i, r)| {
            r.winner == Some(pid) && !r.destroyed && r.moved_from.is_none() && !r.invoked && !r.stolen_makima
                && game.openings.get(i).map(|o| o.id_string() != pending.id).unwrap_or(false)
                && stars_now(data, game, i, pid) < src_stars
        });
        if !has_ally { return Err("Askeladd: ningún aliado vivo tiene menos estrellas que él.".to_string()); }
    }
    if pending.effect == "hancock-stone" {
        let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
            return Err("Hancock ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "hancock-stone") {
            return Err("Mero Mero: solo 1 vez por partida.".to_string());
        }
        let owner = 1 - pid;
        let has_slot = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r)
                && game.openings.get(i).map(|o| o.gender == "Male").unwrap_or(false)
                && stars_now(data, game, i, owner) > 1
        });
        let has_inv = game.invoked[owner].iter().any(|inv| {
            !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && !is_marco(data, &inv.card)
                && inv.card.gender == "Male" && invoked_stars_now(data, game, inv, owner) > 1
        });
        if !has_slot && !has_inv { return Err("Hancock: el rival no tiene hombres vivos elegibles con más estrellas.".to_string()); }
    }
    if pending.effect == "kuroko-discount" {
        let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
            return Err("Kuroko ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "kuroko-discount") {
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
        let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
            return Err("Netero ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "netero-sacrifice") {
            return Err("Corazón del cazador: solo 1 vez por partida.".to_string());
        }
        let src_stars = receiver_stars(data, game, src, pid);
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r) && stars_now(data, game, i, owner) > src_stars
        });
        if !has { return Err("Netero: el rival no tiene cartas vivas con más estrellas que él (sin protección).".to_string()); }
    }
    if pending.effect == "dazai-sacrifice" {
        let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
            return Err("Dazai ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "dazai-sacrifice") {
            return Err("Indigno de ser humano: solo 1 vez por partida.".to_string());
        }
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| rival_target_ok(data, game, state, owner, i, r));
        if !has { return Err("Dazai: el rival no tiene cartas vivas elegibles (sin protección).".to_string()); }
    }
    if matches!(pending.effect.as_str(), "social-pressure" | "star-platinum" | "anti-magic" | "magic-donut" | "cavalry-charge") {
        let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
            return Err(format!("«{}»: su carta ya no está en tu equipo.", pending.label));
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, &pending.effect) {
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
        let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
            return Err("Rem ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "rem-silence") {
            return Err("Silencio: solo 1 vez por partida.".to_string());
        }
        let owner = 1 - pid;
        let has = game.results.iter().enumerate().any(|(i, r)| {
            rival_target_ok(data, game, state, owner, i, r)
                && !r.flags.contains_key("abilityDisabled") && !slot_ability_blocked(game, r)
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
        let once_used = |recv: AutoReceiver| -> bool {
            pending.limit == "oncePerGame" && recv_has_used_once(game, recv, eff)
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
                if find_owned_receiver(game, pid, "mal-12300", true).is_none() {
                    return Err("Neferpitou ya no está en tu equipo.".to_string());
                }
            }
            "explosion-both" => {
                if let Some(src) = source {
                    if once_used(src) { return Err("¡Explosión!: solo 1 vez por partida.".to_string()); }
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
                if !own_any(&|i, r| !r.destroyed && game.openings.get(i).is_some()) {
                    return Err("Tienes que tener una carta viva para cambiarla.".to_string());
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
                let has_enemy = has_own(game, rival) || (eff == "minus-two-enemies" && game.invoked[rival].iter().any(|inv| !inv.destroyed));
                if !has_enemy { return Err("El rival no tiene cartas.".to_string()); }
            }
            "karma-sting" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err("Karma ya no está en tu equipo.".to_string());
                };
                let src_stars = receiver_stars(data, game, src, pid);
                let has = game.results.iter().enumerate().any(|(i, r)| {
                    rival_target_ok(data, game, state, rival, i, r) && stars_now(data, game, i, rival) < src_stars
                });
                if !has { return Err("Aguijón kármico: el rival no tiene cartas vivas con menos estrellas que Karma.".to_string()); }
            }
            "steal-up-to-3-stars" => {
                let max_stars = pp("maxStars", 3);
                let has_slot = rival_any(&|i, r| {
                    catalog_base_stars(data, &game.openings[i]).map(|b| b <= max_stars).unwrap_or(false)
                        && !state.protected_ids[rival].contains(&game.openings[i].id_string())
                        && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                });
                let has_inv = game.invoked[rival].iter().any(|inv| {
                    !inv.destroyed
                        && catalog_base_stars(data, &inv.card).map(|b| b <= max_stars).unwrap_or(false)
                        && !state.protected_ids[rival].contains(&inv.card.id_string())
                        && !is_immortal(data, &inv.card, &RoundResult::default())
                        && !is_untargetable(data, &inv.card, &RoundResult::default())
                });
                if !has_slot && !has_inv { return Err("El rival no tiene cartas de 3★ o menos que robar.".to_string()); }
            }
            "send-last-won" => {
                let has_gift = match find_owned_receiver(game, pid, "724", true) {
                    Some(AutoReceiver::Slot(ui)) => game.results.iter().enumerate().any(|(i, r)| i > ui && r.winner == Some(pid)),
                    Some(AutoReceiver::Invoked(..)) => game.results.iter().any(|r| r.winner == Some(pid)),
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
                let Some(src) = source else { return Err("Sasuke ya no está en tu equipo.".to_string()); };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "switch-team-self") {
                    return Err("Cambio de equipo: solo 1 vez por partida.".to_string());
                }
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
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("Shigeo ya no estǭ en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "move-up-to-3-stars") {
                    return Err("Poder psíquico: solo 1 vez por partida.".to_string());
                }
                if ochako_alive(data, game, rival) {
                    return Err("Ochako impide que muevas sus cartas.".to_string());
                }
                let shigeo_stars = receiver_stars(data, game, src, pid);
                let has = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(rival) && !r.destroyed
                        && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
                        && stars_now(data, game, i, rival) < shigeo_stars
                });
                if !has { return Err("Shigeo: el rival no tiene cartas vivas con menos estrellas que él.".to_string()); }
            }
            "transform-own" => {
                if !own_any(&|i, _| {
                    game.openings[i].id_string() != "mal-2455"
                        && !state.protected_ids[pid].contains(&game.openings[i].id_string())
                }) {
                    return Err("No tienes cartas propias para transformar: guarda la habilidad.".to_string());
                }
                let min_stars = pp("minStars", 3);
                let has_pool = data.characters.iter().any(|cand| {
                    let id = cand.id_string();
                    ability_for(data, cand, None).is_some()
                        && catalog_base_stars(data, cand).map(|b| b >= min_stars).unwrap_or(false)
                        && !already_summoned_or_owned(game, &id)
                        && !game.openings.iter().any(|o| o.id_string() == id)
                });
                if !has_pool { return Err("No hay personajes disponibles para transformar.".to_string()); }
            }

            "invoke-pikachu" => {
                let Some(src) = source else { return Err("Ash ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Pikachu: solo 1 vez por partida.".to_string()); }
            }
            "purge-invoked" => {
                if game.invoked[rival].is_empty() { return Err("El rival no tiene invocadas.".to_string()); }
            }
            "bankai" => {
                let Some(src) = source else { return Err("Ichigo ya no está en tu equipo.".to_string()) };
                if pending.limit == "oncePerRound" && recv_has_used_round(game, src, "bankai", state.turn_round) {
                    return Err("Bankai: solo 1 vez por ronda.".to_string());
                }
            }
            "expand-team-slot" => {
                if let Some(src) = find_owned_receiver(game, pid, &pending.id, true) {
                    if recv_has_used_once(game, src, "expand-team-slot") { return Err("Pata de conejo: solo 1 vez por partida.".to_string()); }
                } else {
                    return Err("Mai ya no está en tu equipo.".to_string());
                }
            }
            "invoke-puck" | "invoke-sukuna" => {
                let Some(src) = source else { return Err("El invocador ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Solo 1 vez por partida.".to_string()); }
            }
            "retumbar" => {
                if !has_own(game, rival) && game.invoked[rival].is_empty() {
                    return Err("El rival no tiene cartas.".to_string());
                }
            }
            "steal-3-stars" => {
                if let Some(src) = find_source_receiver(game, pid, &pending.id, false) {
                    if pending.limit == "oncePerRound" && recv_has_used_round(game, src, "steal-3-stars", state.turn_round) {
                        return Err("Kaneki: solo 1 vez por turno.".to_string());
                    }
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "extend-slots" => {
                if let Some(src) = source {
                    if once_used(src) { return Err("Extender huecos: solo 1 vez por partida.".to_string()); }
                }
            }
            "crush-below" => {
                let Some(src) = source else { return Err("El origen ya no está en tu equipo.".to_string()) };
                let limit = pp("starsLimit", 0);
                let holder_stars = receiver_stars(data, game, src, pid);
                let qualifies = |s: i64| if limit > 0 { s <= limit } else { s < holder_stars };
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && qualifies(stars_now(data, game, i, rival)));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv) && qualifies(invoked_stars_now(data, game, inv, rival)));
                if !has_slot && !has_inv { return Err("Crush: el rival no tiene cartas por debajo del límite.".to_string()); }
            }
            "beerus-hakai" => {
                let Some(src) = source else { return Err("Beerus ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Hakai: solo 1 vez por partida.".to_string()); }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "kuma-vanish" => {
                if source.is_none() { return Err("Kuma ya no está en tu equipo.".to_string()); }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "buu-cookie" => {
                let Some(src) = source else { return Err("Buu ya no está en tu equipo.".to_string()) };
                let buu_dead_or_cookie = match src {
                    AutoReceiver::Slot(si) => game.results[si].destroyed || game.results[si].flags.get("cookie").copied() == Some(1),
                    AutoReceiver::Invoked(o, j) => game.invoked[o][j].destroyed || game.invoked[o][j].flags.get("cookie").copied() == Some(1),
                };
                if buu_dead_or_cookie {
                    return Err("Buu: ya no puede hacer otra galleta.".to_string());
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "steal-one-star-men" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("Makima ya no estǭ en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "steal-one-star-men") {
                    return Err("Control: solo 1 vez por partida.".to_string());
                }
                if ochako_alive(data, game, rival) {
                    return Err("Ochako impide que muevas sus cartas.".to_string());
                }
            }
            "pochita-bite" => {
                if let Some(src) = source {
                    if once_used(src) { return Err("Mordida de Pochita: solo 1 vez por partida.".to_string()); }
                }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "transform-five" => {
                if let Some(src) = source {
                    if once_used(src) { return Err("Transformación: solo 1 vez por partida.".to_string()); }
                }
            }
            "galaxy-impact" => {
                let Some(src) = source else { return Err("Garp ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Onda Hamon/Galp: revisa el límite de la carta.".to_string()); }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "kamusari" => {
                let Some(src) = source else { return Err("Shanks ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Kamusari: solo 1 vez por partida.".to_string()); }
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
            }
            "nobara-sting" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err("Nobara ya no está en tu equipo.".to_string());
                };
                if once_used(src) { return Err("Aguijón de resonancia: solo 1 vez por partida.".to_string()); }
                let has = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has { return Err("Nobara: el rival no tiene invocadas elegibles.".to_string()); }
            }
            "bakugou-dice" => {
                if find_source_receiver(game, pid, &pending.id, true).is_none() {
                    return Err("La fuente ya no está en tu equipo.".to_string());
                }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "garou-hunt" => {
                if find_source_receiver(game, pid, &pending.id, true).is_none() {
                    return Err("Garou ya no está en tu equipo.".to_string());
                }
                let limit = pp("starsLimit", 3);
                let has = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && stars_now(data, game, i, rival) <= limit);
                if !has { return Err("Garou: el rival no tiene cartas de ese nivel o menos.".to_string()); }
            }
            "psychic-destroy-weaker" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, false) else {
                    return Err("Kusuo ya no está en tu equipo.".to_string());
                };
                let holder_stars = receiver_stars(data, game, src, pid);
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r) && stars_now(data, game, i, rival) < holder_stars);
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv) && invoked_stars_now(data, game, inv, rival) < holder_stars);
                if !has_slot && !has_inv { return Err("Kusuo: el rival no tiene cartas elegibles con menos estrellas.".to_string()); }
            }
            "demon-hunt" | "flame-alchemy" => {
                if find_owned_receiver(game, pid, &pending.id, false).is_none() {
                    return Err("La carta que usa la habilidad ya no está en tu equipo.".to_string());
                }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                let has_inv = game.invoked[rival].iter().any(|inv| invoked_slot_ok(data, inv));
                if !has_slot && !has_inv { return Err("El rival no tiene cartas elegibles (sin protección).".to_string()); }
            }
            "titan-form" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err("Titán ya no está en tu equipo.".to_string());
                };
                if once_used(src) { return Err("Forma titán: solo 1 vez por partida.".to_string()); }
            }
            "odokawa-discard" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err("Odokawa ya no está en tu equipo.".to_string());
                };
                if once_used(src) { return Err("Último viaje: solo 1 vez por partida.".to_string()); }
                if crate::state::saldo_before(game, pid, game.results.len()) < pp("euros", 10) {
                    return Err("Odokawa: saldo insuficiente.".to_string());
                }
                let has_ally = own_any(&|i, r| {
                    game.openings[i].id_string() != pending.id && !r.destroyed && r.moved_from.is_none()
                });
                if !has_ally { return Err("Odokawa: no tienes otra carta aliada para llevarte.".to_string()); }
            }
            "final-flash" => {
                let Some(src) = source else { return Err("Vegeta ya no está en tu equipo.".to_string()) };
                if once_used(src) { return Err("Destello final: revisa el límite de la carta.".to_string()); }
                let has = game.results.iter().enumerate().any(|(i, r)| slot_rival_ok(i, r));
                if !has { return Err("El rival no tiene cartas elegibles.".to_string()); }
            }
            "marco-heal" => {
                if source.is_none() { return Err("Marco ya no está en tu equipo.".to_string()); }
                let has = own_any(&|i, r| {
                    catalog_base_stars(data, &game.openings[i]).map(|b| stars_now(data, game, i, pid) < b).unwrap_or(false)
                });
                if !has { return Err("Marco: ningún aliado puede curarse.".to_string()); }
            }
            "death-note" => {
                if source.is_none() { return Err("La fuente ya no está en tu equipo.".to_string()); }
            }
            "protect-buff" => {
                let Some(src) = source else { return Err("Rukia ya no está en tu equipo.".to_string()) };
                if receiver_destroyed(game, src) { return Err("Rukia ya no está en tu equipo.".to_string()); }
                let has_other = own_any(&|i, r| game.openings[i].id_string() != pending.id && !r.destroyed);
                if !has_other { return Err("Rukia: no tienes otras cartas aliadas que proteger.".to_string()); }
            }
            "newgate-quake" => {
                if source.is_none() { return Err("Newgate ya no está en tu equipo.".to_string()); }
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
                if source.is_none() { return Err("Getou ya no está en tu equipo.".to_string()); }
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
                let Some(src) = source else { return Err("Annie ya no está en tu equipo.".to_string()); };
                if recv_has_used_once(game, src, "double-stars") {
                    return Err("Titán Femenino: solo 1 vez por partida.".to_string());
                }
            }
            "roll-stars-shield" => {
                if source.is_none() { return Err("Yuujirou ya no está en tu equipo.".to_string()); }
            }
            "divide-stars" => {
                if !has_own(game, rival) { return Err("El rival no tiene cartas.".to_string()); }
                let last_round = state.turn_round == game.results.len() as i64 - 1;
                if !last_round && pending.limit == "oncePerRound" {
                    if let Some(src) = find_owned_receiver(game, pid, &pending.id, false) {
                        if recv_has_used_round(game, src, "divide-stars", state.turn_round) {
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
                if find_owned_receiver(game, pid, &pending.id, true).is_none() {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                }
                let has_ally = own_any(&|_, r| !r.destroyed) || game.invoked[pid].iter().any(|inv| !inv.destroyed);
                if !has_ally { return Err(format!("«{}»: no tienes aliados vivos.", pending.label)); }
            }
            "rival-damage" | "destroy-planet" => {
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                };
                if once_used(src) { return Err(format!("«{}»: solo 1 vez por partida.", pending.label)); }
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
        let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
            return Err("Koro-sensei ya no está en tu equipo.".to_string())
        };
        let koro_stars = receiver_stars(data, game, src, pid);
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
        let law_id = if pending.id.is_empty() { "13767" } else { pending.id.as_str() };
        let Some(law_src) = find_owned_receiver(game, pid, law_id, true) else {
            return Err("Law ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, law_src, "law-swap") {
            return Err("Intercambio de posición: solo 1 vez por partida.".to_string());
        }
    }
    // Nuevos efectos del lote y bloqueo de movimiento de Ochako (antes de pagar).
    {
        let eff = pending.effect.as_str();
        let rival = 1 - pid;
        let pp = |key: &str, def: i64| pending.params.get(key).copied().unwrap_or_else(|| param_default(data, eff, key, def));
        let has_src = |alive: bool| find_owned_receiver(game, pid, &pending.id, alive).is_some();
        match eff {
            "pay5-mana-up" => {
                if crate::state::saldo_before(game, pid, game.results.len()) < pp("euros", 5) {
                    return Err("Atención impecable: necesitas 5 €.".to_string());
                }
            }
            "allmight-coin" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("All Might ya no está en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "allmight-coin") {
                    return Err("Símbolo de la paz: solo 1 vez por partida.".to_string());
                }
            }
            "gohan-roll" | "zeke-quake" => {
                if !has_src(true) { return Err("La carta ya no está en tu equipo.".to_string()); }
                if eff == "gohan-roll" && game.mana[pid] < 3 && !state.is_unlimited[pid] { /* coste se valida después */ }
            }
            "feitan-rain" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("Feitan ya no está en tu equipo.".to_string());
                };
                let stars = match src {
                    AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
                    AutoReceiver::Invoked(o, i) => invoked_stars_now(data, game, &game.invoked[o][i], pid),
                };
                if stars > pp("maxStars", 3) {
                    return Err("Pena de muerte: solo con Feitan a 3★ o menos.".to_string());
                }
                let any = game.results.iter().enumerate().any(|(i, r)| r.winner == Some(rival) && !r.destroyed && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false))
                    || game.invoked[rival].iter().any(|inv| !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && !is_marco(data, &inv.card));
                if !any { return Err("Pena de muerte: el rival no tiene cartas elegibles.".to_string()); }
            }
            "mihawk-slash" => {
                if !has_src(true) { return Err("Mihawk ya no está en tu equipo.".to_string()); }
                let any = game.results.iter().enumerate().any(|(i, r)| r.winner == Some(rival) && !r.destroyed && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false))
                    || game.invoked[rival].iter().any(|inv| !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()));
                if !any { return Err("Corte negro: el rival no tiene cartas elegibles.".to_string()); }
            }
            "meruem-execute" => {
                if !has_src(true) { return Err("Meruem ya no está en tu equipo.".to_string()); }
                let want = pp("targetStars", 1);
                let any = game.results.iter().enumerate().any(|(i, r)| r.winner == Some(rival) && !r.destroyed && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && stars_now(data, game, i, rival) == want).unwrap_or(false))
                    || game.invoked[rival].iter().any(|inv| !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && invoked_stars_now(data, game, inv, rival) == want);
                if !any { return Err("Rey de las hormigas: el rival no tiene cartas de 1★.".to_string()); }
            }
            "cost-tax-enemy" => {
                if !has_src(true) { return Err("Momo ya no está en tu equipo.".to_string()); }
                let any = game.results.iter().enumerate().any(|(i, r)| r.winner == Some(rival) && !r.destroyed && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && ability_for(data, o, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false)).unwrap_or(false))
                    || game.invoked[rival].iter().any(|inv| !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && ability_for(data, &inv.card, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false));
                if !any { return Err("Fuerza psíquica: el rival no tiene cartas con habilidad manual.".to_string()); }
            }
            "switch-team-enemy" => {
                if ochako_alive(data, game, rival) {
                    return Err("Ochako impide que muevas sus cartas.".to_string());
                }
            }
            "law-swap" if ochako_alive(data, game, rival) => {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
            _ => {}
        }
    }
    if pending_source_destroyed(game, pid, &pending.id) {
        return Err("La carta fuente está destruida o convertida en galleta.".to_string());
    }
    if pending.effect == "win-current-auction" {
        let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
            return Err("Gojou ya no está en tu equipo.".to_string());
        };
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "win-current-auction") {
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
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err("Ace ya no está en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "taunt-burn-random") {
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
                let any = data.characters.iter().any(|c| c.gender == "Female" && summonable_catalog(data, game, c));
                if !any {
                    return Err(format!("«{}»: no quedan personajes femeninos con habilidad por invocar.", pending.label));
                }
            }
            "giyuu-water" => {
                let enemy = 1 - pid;
                let has_slot = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(enemy) && !r.destroyed
                        && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
                });
                let has_inv = game.invoked[enemy].iter().any(|inv| {
                    !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default())
                });
                if !has_slot && !has_inv {
                    return Err(format!("«{}»: el rival no tiene cartas elegibles.", pending.label));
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
                let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "clean-destroyed") {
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
    // Prechecks del lote nuevo (antes de cobrar).
    {
        let eff = pending.effect.as_str();
        let rival = 1 - pid;
        let pp = |key: &str, def: i64| pending.params.get(key).copied().unwrap_or_else(|| param_default(data, eff, key, def));
        let slot_enemy = |i: usize, r: &RoundResult| -> bool {
            r.winner == Some(rival) && !r.destroyed
                && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
        };
        let inv_enemy = |inv: &InvokedCard| -> bool {
            !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default())
        };
        match eff {
            "gaara-sand" | "minato-rasengan" => {
                if find_owned_receiver(game, pid, &pending.id, true).is_none() {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                }
                let has = game.results.iter().enumerate().any(|(i, r)| slot_enemy(i, r))
                    || game.invoked[rival].iter().any(inv_enemy);
                if !has { return Err(format!("«{}»: el rival no tiene cartas elegibles.", pending.label)); }
            }
            "aizen-hypnosis" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("Aizen ya no está en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "aizen-hypnosis") {
                    return Err("Hipnosis completa: solo 1 vez por partida.".to_string());
                }
                let has_slot = game.results.iter().enumerate().any(|(i, r)| {
                    slot_enemy(i, r)
                        && !r.flags.contains_key("abilityDisabled") && !slot_ability_blocked(game, r)
                        && game.openings.get(i).map(|o| ability_for(data, o, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false)).unwrap_or(false)
                });
                let has_inv = game.invoked[rival].iter().any(|inv| {
                    inv_enemy(inv)
                        && !inv.flags.contains_key("abilityDisabled") && !invoked_ability_blocked(game, inv)
                        && ability_for(data, &inv.card, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false)
                });
                if !has_slot && !has_inv { return Err("Hipnosis completa: el rival no tiene cartas con habilidad manual.".to_string()); }
            }
            "loid-steal" => {
                if find_owned_receiver(game, pid, &pending.id, true).is_none() {
                    return Err("Loid ya no está en tu equipo.".to_string());
                }
                let min_stars = pp("targetStars", 1);
                let has = game.results.iter().enumerate().any(|(i, r)| slot_enemy(i, r) && stars_now(data, game, i, rival) > min_stars)
                    || game.invoked[rival].iter().any(|inv| inv_enemy(inv) && invoked_stars_now(data, game, inv, rival) > min_stars);
                if !has { return Err("Operación Strix: el rival no tiene cartas con más de 1★.".to_string()); }
            }
            "ging-bless" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err("Ging ya no está en tu equipo.".to_string());
                };
                if pending.limit == "oncePerGame" && recv_has_used_once(game, src, "ging-bless") {
                    return Err("Don de cazador: solo 1 vez por partida.".to_string());
                }
                let has = game.results.iter().enumerate().any(|(i, r)| {
                    r.winner == Some(pid) && !r.destroyed && game.openings.get(i).map(|o| o.id_string() != pending.id).unwrap_or(false)
                }) || game.invoked[pid].iter().any(|inv| !inv.destroyed && inv.card.id_string() != pending.id);
                if !has { return Err("Don de cazador: no tienes otra carta aliada viva.".to_string()); }
            }
            "eris-bark" | "ryuk-dice" => {
                let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                    return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
                };
                if pending.limit == "oncePerRound" && recv_has_used_round(game, src, eff, state.turn_round) {
                    return Err(format!("«{}»: solo 1 vez por ronda.", pending.label));
                }
            }
            "rudeus-summon" => {
                if find_owned_receiver(game, pid, &pending.id, true).is_none() {
                    return Err("Rudeus ya no está en tu equipo.".to_string());
                }
                let any = data.characters.iter().any(|c| {
                    c.anime == "Mushoku Tensei: Jobless Reincarnation" && c.gender == "Female"
                        && summonable_catalog(data, game, c)
                });
                if !any { return Err("Invocación de Mushoku: no quedan mujeres invocables de su anime.".to_string()); }
            }
            "perona-hollow" => {
                if find_owned_receiver(game, pid, &pending.id, true).is_none() {
                    return Err("Perona ya no está en tu equipo.".to_string());
                }
                let min_stars = pp("targetStars", 1);
                let has_slot = game.results.iter().enumerate().any(|(i, r)| slot_enemy(i, r) && stars_now(data, game, i, rival) > min_stars);
                let has_inv = game.invoked[rival].iter().any(|inv| inv_enemy(inv) && invoked_stars_now(data, game, inv, rival) > min_stars);
                if !has_slot && !has_inv { return Err("Negative Hollows: el rival no tiene cartas con más de 1★.".to_string()); }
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
    if let Some(pos) = state.pending[pid].iter().position(|p| p.id == pending.id && p.effect == pending.effect) {
        let used = state.pending[pid].remove(pos);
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
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err("La carta ya no está en tu equipo.".to_string());
            };
            match src {
                AutoReceiver::Slot(si) => game.results[si].taunt = true,
                AutoReceiver::Invoked(o, j) => game.invoked[o][j].taunt = true,
            }
            let entry_c = entry_of_receiver(game, src);
            log_hist2(state, game, HistoryEntry {
                typ: "taunt".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "bless-lowest-ally" => {
            if find_owned_receiver(game, pid, &pending.id, true).is_none() {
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
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
            };
            if pending.limit == "oncePerGame" { recv_mark_used_once(game, src, "destroy-planet"); }
            game.planet_destroyed = true;
            let e = entry_of_receiver(game, src);
            log_hist2(state, game, HistoryEntry { typ: "planet-destroyed".to_string(), pid: Some(pid), name: Some(e.name.clone()), anime: Some(e.anime.clone()), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "taunt-burn-random" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err("Ace ya no está en tu equipo.".to_string());
            };
            if pending.limit == "oncePerGame" {
                recv_mark_used_once(game, src, "taunt-burn-random");
            }
            match src {
                AutoReceiver::Slot(si) => game.results[si].taunt = true,
                AutoReceiver::Invoked(o, j) => game.invoked[o][j].taunt = true,
            }
            let src_entry = entry_of_receiver(game, src);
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
                    trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}) [{}]", t_entry.name, owner + 1, pending.label));
                    log_hist2(state, game, HistoryEntry {
                        typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                        label: Some(pending.label.clone()), name: Some(t_entry.name.clone()), anime: Some(t_entry.anime.clone()),
                        effect: Some(pending.effect.clone()), ..Default::default()
                    });
                }
                TauntTarget::Invoked(inv_idx) => {
                    game.invoked[owner][inv_idx].burn_turns = 3;
                    let t_entry = game.invoked[owner][inv_idx].card.clone();
                    trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}, invocada) [{}]", t_entry.name, owner + 1, pending.label));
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
                trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}) [{}]", t_entry.name, owner + 1, pending.label));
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
                trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}, invocada) [{}]", t_entry.name, owner + 1, pending.label));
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
                .filter(|c| c.gender == "Female" && summonable_catalog(data, game, c))
                .cloned().collect();
            for _ in 0..3 {
                candidates.retain(|c| summonable_catalog(data, game, c));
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
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err(format!("«{}»: la carta ya no está en tu equipo.", pending.label));
            };
            if pending.limit == "oncePerGame" {
                recv_mark_used_once(game, src, "clean-destroyed");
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
            let Some(src) = source else { return Err("Marin ya no está en tu equipo.".to_string()) };
            if pending.limit == "oncePerGame" {
                recv_mark_used_once(game, src, "steal-mana");
            } else {
                recv_mark_used_round(game, src, "steal-mana", state.turn_round);
            }
            let stolen = p("amount", 1).min(game.mana[1 - pid].max(0));
            game.mana[1 - pid] -= stolen;
            log_hist2(state, game, HistoryEntry { typ: "steal-mana".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(stolen), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "bankai" => {
            let Some(src) = source else { return Err("Ichigo ya no está en tu equipo.".to_string()) };
            let entry_clone = entry_of_receiver(game, src);
            let uses;
            let gain;
            match src {
                AutoReceiver::Slot(si) => {
                    let mut r = game.results[si].clone();
                    r.bankai_uses += 1;
                    mark_used_round(&mut r, "bankai", state.turn_round);
                    uses = r.bankai_uses;
                    gain = p("start", 1) + (r.bankai_uses - 1) * p("step", 1);
                    add_card_stars(data, game, &entry_clone, pid, &mut r, gain);
                    game.results[si] = r;
                }
                AutoReceiver::Invoked(o, j) => {
                    let next_uses = game.invoked[o][j].flags.get("bankaiUses").copied().unwrap_or(0) + 1;
                    uses = next_uses;
                    gain = p("start", 1) + (next_uses - 1) * p("step", 1);
                    game.invoked[o][j].flags.insert("bankaiUses".to_string(), next_uses);
                    recv_mark_used_round(game, src, "bankai", state.turn_round);
                    recv_add_stars(data, game, &entry_clone, pid, src, gain);
                }
            }
            log_hist2(state, game, HistoryEntry { typ: "bankai".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(entry_clone.name.clone()), anime: Some(entry_clone.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(gain), uses: Some(uses), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "yumeko-roll" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err("Yumeko ya no está en tu equipo.".to_string());
            };
            let sides = p("sides", 13).max(2);
            let needed = p("needed", 13).max(1);
            let stars = p("stars", 10).max(0);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let src_entry = entry_of_receiver(game, src);
            if roll == needed {
                recv_add_stars(data, game, &src_entry, pid, src, stars);
                recv_set_shield(game, src, true);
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
            if let Some(src) = source {
                recv_mark_used_once(game, src, "extend-slots");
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
            let Some(src) = source else { return Err("Darkness ya no está en tu equipo.".to_string()) };
            let own_ids: Vec<String> = game
                .results
                .iter()
                .enumerate()
                .filter(|(_, r)| r.winner == Some(pid) && !r.destroyed)
                .filter_map(|(i, _)| game.openings.get(i).map(|o| o.id_string()))
                .chain(game.invoked[pid].iter().filter(|inv| !inv.destroyed).map(|inv| inv.card.id_string()))
                .collect();
            for id in own_ids {
                if !state.protected_ids[pid].contains(&id) {
                    state.protected_ids[pid].push(id);
                }
            }
            let dark_entry = entry_of_receiver(game, src);
            match src {
                AutoReceiver::Slot(si) => {
                    clear_won_result(data, game, si, rng);
                    log_hist2(state, game, HistoryEntry { typ: "darkness".to_string(), pid: Some(pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(dark_entry.name.clone()), anime: Some(dark_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
                AutoReceiver::Invoked(o, j) => {
                    let cur_stars = game.invoked.get(o).and_then(|l| l.get(j)).map(|inv| invoked_stars_now(data, game, inv, pid));
                    destroy_invoked(data, game, o, j, cur_stars, rng);
                    log_hist2(state, game, HistoryEntry { typ: "darkness".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(dark_entry.name.clone()), anime: Some(dark_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
            }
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
                ensure_kenpachi_coin_logged(game, state, idx, rng);
                let initial = if game.mode == "blind" { 0 } else { 1 };
                game.bids[idx] = [initial, initial];
                if let Some(a) = game.auction.as_mut() {
                    a.leader = None;
                    a.amount = 0;
                    a.turn = pid;
                }
            }
            if pending.effect == "ulquiorra-peek" {
                state.ulquiorra_peek[pid] = None;
            }
            Ok(ActivationOutcome::Direct)
        }
        "switch-team-self" => {
            let Some(src) = source else { return Err("Sasuke ya no está en tu equipo.".to_string()) };
            let sw_entry = entry_of_receiver(game, src);
            match src {
                AutoReceiver::Slot(si) => {
                    mark_used_once(&mut game.results[si], "switch-team-self");
                    let r = &mut game.results[si];
                    r.moved_from = Some(pid);
                    r.slot_freed = true;
                    move_card_result(r, 1 - pid);
                    log_hist2(state, game, HistoryEntry { typ: "sasuke-switch".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(sw_entry.name.clone()), anime: Some(sw_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
                AutoReceiver::Invoked(o, j) => {
                    recv_mark_used_once(game, src, "switch-team-self");
                    if j < game.invoked[o].len() {
                        let moved = game.invoked[o].remove(j);
                        game.invoked[1 - pid].push(moved);
                    }
                    log_hist2(state, game, HistoryEntry { typ: "sasuke-switch".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(sw_entry.name.clone()), anime: Some(sw_entry.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "silence-rival" => {
            state.silenced[1 - pid] = true;
            log_hist2(state, game, HistoryEntry { typ: "silence".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "social-pressure" => {
            if let Some(src) = find_owned_receiver(game, pid, &pending.id, true) {
                recv_mark_used_once(game, src, "social-pressure");
            }
            game.slot_loss[1 - pid] = (game.slot_loss[1 - pid] + 1).max(0);
            log_hist2(state, game, HistoryEntry { typ: "social-pressure".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), amount: Some(1), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "star-platinum" => {
            if let Some(src) = source { recv_mark_used_once(game, src, "star-platinum"); }
            state.silenced[1 - pid] = true;
            state.next_purchase_star_penalty[1 - pid] += 1;
            log_hist2(state, game, HistoryEntry { typ: "star-platinum".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "anti-magic" => {
            if let Some(src) = source { recv_mark_used_once(game, src, "anti-magic"); }
            state.manual_cost_plus[1 - pid] += 1;
            log_hist2(state, game, HistoryEntry { typ: "anti-magic".to_string(), pid: Some(pid), target_pid: Some(1 - pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "magic-donut" => {
            let Some(src) = source else { return Err("Shinobu ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, src, "magic-donut");
            game.money_bonus[pid] -= 5;
            let roll = 1 + (rng() * 2.0).floor() as i64;
            if roll == 1 {
                game.max_mana[pid] += 1;
                game.mana[pid] += 1;
            } else {
                let entry_clone = entry_of_receiver(game, src);
                recv_add_stars(data, game, &entry_clone, pid, src, 1);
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
            let mut pool: Vec<TauntTarget> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner == Some(owner) && !r.destroyed
                    && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                    && (!restrict || legal.iter().any(|t| *t == TauntTarget::Slot(i)))
                {
                    pool.push(TauntTarget::Slot(i));
                }
            }
            for (j, inv) in game.invoked[owner].iter().enumerate() {
                if !inv.destroyed
                    && !is_immortal(data, &inv.card, &RoundResult::default())
                    && !is_untargetable(data, &inv.card, &RoundResult::default())
                    && (!restrict || legal.iter().any(|t| *t == TauntTarget::Invoked(j)))
                {
                    pool.push(TauntTarget::Invoked(j));
                }
            }
            if pool.is_empty() { return Err("El rival no tiene cartas borrables.".to_string()); }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            match pick {
                TauntTarget::Slot(pick) => {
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
                }
                TauntTarget::Invoked(j) => {
                    let inv = game.invoked[owner][j].clone();
                    let protected = state.protected_ids[owner].contains(&inv.card.id_string());
                    if protected {
                        // Protegida: se salva sin efecto.
                    } else if inv.shield {
                        game.invoked[owner][j].shield = false;
                        trigger_shield_burst(data, game, &state.protected_ids, owner, &inv.card, None, rng);
                    } else {
                        let stars = invoked_stars_now(data, game, &inv, owner);
                        if destroy_invoked(data, game, owner, j, Some(stars), rng) {
                            log_hist2(state, game, HistoryEntry { typ: "delete".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                        }
                    }
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "explosion-both" => {
            let owner = 1 - pid;
            let can_hit = p("canHitUntargetable", 0) > 0;
            let mut pool: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed && !r.shield && !state.protected_ids[owner].contains(&game.openings[*i].id_string()) && game.openings.get(*i).map(|o| !is_immortal(data, o, r) && (can_hit || !is_untargetable(data, o, r))).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            pool.extend(game.results.iter().enumerate().filter(|(i, r)| {
                Some(*i) != source_idx && r.winner == Some(pid) && !r.destroyed && !state.protected_ids[pid].contains(&game.openings[*i].id_string()) && game.openings.get(*i).map(|o| !is_immortal(data, o, r)).unwrap_or(false)
            }).map(|(i, _)| i));
            if pool.is_empty() { return Err("No hay cartas eliminables.".to_string()); }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            if pending.limit == "oncePerGame" {
                if let Some(src) = source {
                    recv_mark_used_once(game, src, "explosion-both");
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
            if targets.is_empty() { return Err("No tienes cartas propias para transformar.".to_string()); }
            let target = targets[((rng() * targets.len() as f64).floor() as usize).min(targets.len() - 1)];
            let min_stars = p("minStars", 3);
            let repl = exchange_pool_char(data, game, rng, &|cand: &CardData| {
                ability_for(data, cand, None).is_some()
                    && catalog_base_stars(data, cand).map(|b| b >= min_stars).unwrap_or(false)
            }, Some(target));
            let Some(card) = repl else {
                return Err("No hay personajes disponibles para transformar.".to_string());
            };
            let t_name = game.openings[target].name.clone();
            let c_name = card.name.clone();
            let c_anime = card.anime.clone();
            transform_own_slot(data, game, state, pid, target, card, rng);
            log_hist2(state, game, HistoryEntry { typ: "transform".to_string(), pid: Some(pid), round: target as i64 + 1, label: Some(pending.label.clone()), name: Some(format!("{t_name} → {c_name}")), anime: Some(c_anime), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "peek-next" => {
            state.peek_next[pid] = true;
            log_hist2(state, game, HistoryEntry { typ: "ability-use".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "law-swap" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Law ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, src, "law-swap");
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
            let Some(usopp) = find_owned_receiver(game, pid, "724", true) else { return Ok(ActivationOutcome::Direct) };
            let gift = match usopp {
                AutoReceiver::Slot(usopp_idx) => game.results.iter().enumerate().filter(|(i, r)| *i > usopp_idx && r.winner == Some(pid)).map(|(i, _)| i).max(),
                AutoReceiver::Invoked(..) => game.results.iter().enumerate().filter(|(_, r)| r.winner == Some(pid)).map(|(i, _)| i).max(),
            };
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
            let Some(ash_src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Ash ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, ash_src, "invoke-pikachu");
            if can_summon_card(game, "mal-3891") {
                if let Some(pika) = data.characters.iter().find(|c| c.id_string() == "mal-3891").cloned() {
                    grant_ai_on_join(data, game, pid, &pika);
                    push_invoked(data, game, state, pid, pika.clone());
                    fire_join_effects(data, game, state, pid, &pika, rng);
                    log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(pika.name.clone()), anime: Some(pika.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "invoke-puck" => {
            let Some(emilia_src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Emilia ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, emilia_src, "invoke-puck");
            if can_summon_card(game, "mal-137541") {
                if let Some(puck) = data.characters.iter().find(|c| c.id_string() == "mal-137541").cloned() {
                    grant_ai_on_join(data, game, pid, &puck);
                    push_invoked(data, game, state, pid, puck.clone());
                    fire_join_effects(data, game, state, pid, &puck, rng);
                    log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(puck.name.clone()), anime: Some(puck.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "invoke-sukuna" => {
            let Some(yuuji_src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Yuuji ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, yuuji_src, "invoke-sukuna");
            if can_summon_card(game, "mal-175198") {
                if let Some(sukuna) = data.characters.iter().find(|c| c.id_string() == "mal-175198").cloned() {
                    grant_ai_on_join(data, game, pid, &sukuna);
                    push_invoked(data, game, state, pid, sukuna.clone());
                    fire_join_effects(data, game, state, pid, &sukuna, rng);
                    log_hist2(state, game, HistoryEntry { typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(sukuna.name.clone()), anime: Some(sukuna.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "newgate-quake" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Newgate ya no está en tu equipo.".to_string()) };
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
            let reflect = reflect_of_receiver(Some(src));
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
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Annie ya no está en tu equipo.".to_string()) };
            let entry_c = entry_of_receiver(game, src);
            let now = receiver_stars(data, game, src, pid);
            let mult = p("mult", 2).max(0);
            recv_add_stars(data, game, &entry_c, pid, src, now * (mult - 1).max(0));
            match src {
                AutoReceiver::Slot(si) => {
                    let prev_mult = if game.results[si].star_mult > 0 { game.results[si].star_mult } else { 1 };
                    game.results[si].star_mult = prev_mult.saturating_mul(mult);
                }
                AutoReceiver::Invoked(o, j) => {
                    let prev_mult = game.invoked[o][j].flags.get("starMult").copied().unwrap_or(1);
                    game.invoked[o][j].flags.insert("starMult".to_string(), prev_mult.saturating_mul(mult));
                }
            }
            recv_mark_used_once(game, src, "double-stars");
            log_hist2(state, game, HistoryEntry {
                typ: "double-stars".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(now), mult: Some(mult), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "roll-stars-shield" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("Yuujirou ya no está en tu equipo.".to_string()) };
            let stars = p("stars", 67).max(0);
            let shield_gain = p("shield", 1) > 0;
            let entry_c = entry_of_receiver(game, src);
            recv_add_stars(data, game, &entry_c, pid, src, stars);
            if shield_gain { recv_set_shield(game, src, true); }
            log_hist2(state, game, HistoryEntry {
                typ: "stars-shield".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()),
                name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                amount: Some(stars), shield: shield_gain, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "titan-form" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else { return Err("El titular ya no está en tu equipo.".to_string()) };
            recv_mark_used_once(game, src, "titan-form");
            let entry_c = entry_of_receiver(game, src);
            let now = receiver_stars(data, game, src, pid);
            let gain = now * (p("mult", 3) - 1).max(0);
            recv_add_stars(data, game, &entry_c, pid, src, gain);
            log_hist2(state, game, HistoryEntry { typ: "titan-form".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(now), mult: Some(p("mult", 3)), ..Default::default() });
            Ok(ActivationOutcome::Direct)
        }
        "retumbar" => {
            let dmg = p("damage", 1);
            let owner = 1 - pid;
            let reflect = reflect_of_receiver(source);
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
            let Some(holder) = find_source_receiver(game, pid, &pending.id, false) else { return Err("Ya no está en tu equipo.".to_string()) };
            let limit = p("starsLimit", 0);
            let owner = 1 - pid;
            let holder_stars = receiver_stars(data, game, holder, pid);
            let reflect = reflect_of_receiver(Some(holder));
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
            if let Some(src) = source {
                recv_mark_used_once(game, src, "galaxy-impact");
            }
            let dmg = p("damage", 3);
            let owner = 1 - pid;
            let reflect = reflect_of_receiver(source);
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
            if let Some(src) = source {
                recv_mark_used_once(game, src, "law-swap");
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
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Mai ya no está en tu equipo.".to_string());
            };
            recv_mark_used_once(game, src, "expand-team-slot");
            let slots = p("slots", 1);
            match src {
                AutoReceiver::Slot(si) => {
                    game.results[si].bunny_form = true;
                    let mai_entry = game.openings[si].clone();
                    log_hist2(state, game, HistoryEntry { typ: "mai-expand".to_string(), pid: Some(pid), round: si as i64 + 1, label: Some(pending.label.clone()), name: Some(mai_entry.name.clone()), anime: Some(mai_entry.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(slots), ..Default::default() });
                }
                AutoReceiver::Invoked(owner, j) => {
                    if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(j)) {
                        inv.flags.insert("bunnyForm".to_string(), 1);
                    }
                    let card = game.invoked[owner][j].card.clone();
                    log_hist2(state, game, HistoryEntry { typ: "mai-expand".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(pending.label.clone()), name: Some(card.name.clone()), anime: Some(card.anime.clone()), effect: Some(pending.effect.clone()), amount: Some(slots), ..Default::default() });
                }
            }
            game.team_bonus_slots[pid] += slots;
            Ok(ActivationOutcome::Direct)
        }
        "bakugou-dice" if p("aoe", 0) > 0 => {
            // Bakugou: daño en área (una tirada para todos los enemigos vivos).
            let Some(src) = source else { return Err("Bakugou ya no está en tu equipo.".to_string()) };
            let sides = p("sides", 2).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let owner = 1 - pid;
            let reflect = reflect_of_receiver(Some(src));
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
            if let Some(src) = find_owned_receiver(game, pid, &pending.id, true) {
                recv_mark_used_once(game, src, "steal-one-star-men");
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
            let mut free = crate::state::max_items_for(game, pid) - crate::state::slot_items_before(game, pid, game.results.len());
            let mut stolen_entries: Vec<CardData> = Vec::new();
            for &idx in &targets {
                let in_rival_slot = crate::state::occupies_slot(&game.results[idx], rival);
                if in_rival_slot {
                    if free <= 0 { continue; }
                    free -= 1;
                }
                let target_entry = game.openings[idx].clone();
                move_card_result(&mut game.results[idx], pid);
                if in_rival_slot {
                    // Ocupa un hueco normal en el equipo de Makima.
                    game.results[idx].moved_from = None;
                    game.results[idx].stolen_makima = false;
                    game.results[idx].slot_freed = false;
                } else {
                    // Venía de invocaciones/banquillo: sigue sin ocupar hueco.
                    game.results[idx].moved_from = Some(rival);
                    game.results[idx].slot_freed = true;
                }
                stolen_entries.push(target_entry);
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
        "pay5-mana-up" => {
            let euros = p("euros", 5);
            game.money_bonus[pid] -= euros;
            let base_max = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid] };
            game.max_mana[pid] = base_max + 1;
            game.mana[pid] += 1;
            log_hist2(state, game, HistoryEntry {
                typ: "mana-max".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some("Ai Hayasaka".to_string()),
                effect: Some(pending.effect.clone()), amount: Some(1), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "allmight-coin" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("All Might ya no está en tu equipo.".to_string());
            };
            let roll = 1 + (rng() * 2.0).floor() as i64;
            let heads = roll == 2;
            let entry_c = entry_of_receiver(game, src);
            if heads {
                recv_add_stars(data, game, &entry_c, pid, src, p("bonus", 5));
            } else {
                recv_set_total_stars(data, game, &entry_c, pid, src, 1);
            }
            recv_mark_used_once(game, src, "allmight-coin");
            log_hist2(state, game, HistoryEntry {
                typ: "allmight-coin".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), heads, roll: Some(roll), sides: Some(2), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "gohan-roll" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Gohan ya no está en tu equipo.".to_string());
            };
            let sides = p("sides", 6).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let entry_c = entry_of_receiver(game, src);
            recv_add_stars(data, game, &entry_c, pid, src, roll);
            log_hist2(state, game, HistoryEntry {
                typ: "dice-stars".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), roll: Some(roll), sides: Some(sides), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "feitan-rain" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Feitan ya no está en tu equipo.".to_string());
            };
            let entry_c = entry_of_receiver(game, src);
            let owner = 1 - pid;
            let total = p("damage", 10).max(0);
            let mut hits = 0i64;
            let mut destroyed = 0i64;
            for _ in 0..total {
                let mut pool: Vec<TauntTarget> = Vec::new();
                for (i, r) in game.results.iter().enumerate() {
                    if r.winner == Some(owner) && !r.destroyed && game.openings.get(i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false) {
                        pool.push(TauntTarget::Slot(i));
                    }
                }
                for (j, inv) in game.invoked[owner].iter().enumerate() {
                    if !inv.destroyed && !is_untargetable(data, &inv.card, &RoundResult::default()) && !is_marco(data, &inv.card) {
                        pool.push(TauntTarget::Invoked(j));
                    }
                }
                if pool.is_empty() { break; }
                let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
                hits += 1;
                match pick {
                    TauntTarget::Slot(i) => { if damage_card_stars(data, game, &state.protected_ids, i, 1, false, None, rng) { destroyed += 1; } }
                    TauntTarget::Invoked(j) => { if damage_invoked_stars(data, game, &state.protected_ids, owner, j, 1, rng) { destroyed += 1; } }
                }
            }
            log_hist2(state, game, HistoryEntry {
                typ: "feitan-rain".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(total), count: Some(hits), destroyed: destroyed > 0, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "zeke-quake" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Zeke ya no está en tu equipo.".to_string());
            };
            let entry_c = entry_of_receiver(game, src);
            let mult = p("mult", 2).max(1);
            let before = match src {
                AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
                AutoReceiver::Invoked(o, i) => invoked_stars_now(data, game, &game.invoked[o][i], pid),
            };
            recv_add_stars(data, game, &entry_c, pid, src, before * (mult - 1));
            let dmg = p("damage", 1).max(0);
            let owner = 1 - pid;
            let mut hits = 0i64;
            let mut destroyed = 0i64;
            let slots: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| r.winner == Some(owner) && !r.destroyed && game.openings.get(*i).map(|o| !is_untargetable(data, o, r) && !is_marco(data, o)).unwrap_or(false)).map(|(i, _)| i).collect();
            for i in slots {
                hits += 1;
                if damage_card_stars(data, game, &state.protected_ids, i, dmg, false, None, rng) { destroyed += 1; }
            }
            for j in 0..game.invoked[owner].len() {
                let inv = game.invoked[owner][j].clone();
                if inv.destroyed || is_untargetable(data, &inv.card, &RoundResult::default()) || is_marco(data, &inv.card) { continue; }
                hits += 1;
                if damage_invoked_stars(data, game, &state.protected_ids, owner, j, dmg, rng) { destroyed += 1; }
            }
            log_hist2(state, game, HistoryEntry {
                typ: "zeke-quake".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(dmg), mult: Some(mult), count: Some(hits), destroyed: destroyed > 0, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "mihawk-slash" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Mihawk ya no está en tu equipo.".to_string());
            };
            let src_stars = match src {
                AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
                AutoReceiver::Invoked(o, i) => invoked_stars_now(data, game, &game.invoked[o][i], pid),
            };
            let mut params = pending.params.clone();
            params.insert("damage".to_string(), src_stars.max(0));
            Ok(ActivationOutcome::NeedsTargeting(Targeting {
                pid, effect: pending.effect.clone(), label: pending.label.clone(), desc: pending.desc.clone(),
                source_id: Some(pending.id.clone()), phase: None, params, mana_cost: cost,
                first_index: None, remaining: 0, picks: Vec::new(),
            }))
        }
        "meruem-execute" | "cost-tax-enemy" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid, effect: pending.effect.clone(), label: pending.label.clone(), desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()), phase: None, params: pending.params.clone(), mana_cost: cost,
            first_index: None, remaining: 0, picks: Vec::new(),
        })),
        "gaara-sand" | "loid-steal" | "minato-rasengan" | "aizen-hypnosis" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid, effect: pending.effect.clone(), label: pending.label.clone(), desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()), phase: None, params: pending.params.clone(), mana_cost: cost,
            first_index: None, remaining: 0, picks: Vec::new(),
        })),
        "ging-bless" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid, effect: pending.effect.clone(), label: pending.label.clone(), desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()), phase: None, params: pending.params.clone(), mana_cost: cost,
            first_index: None, remaining: 0, picks: Vec::new(),
        })),
        "perona-hollow" => Ok(ActivationOutcome::NeedsTargeting(Targeting {
            pid, effect: pending.effect.clone(), label: pending.label.clone(), desc: pending.desc.clone(),
            source_id: Some(pending.id.clone()), phase: None, params: pending.params.clone(), mana_cost: cost,
            first_index: None, remaining: p("count", 2), picks: Vec::new(),
        })),
        "eris-bark" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Eris ya no está en tu equipo.".to_string());
            };
            let bonus = p("bonus", 2);
            let entry_c = entry_of_receiver(game, src);
            recv_add_stars(data, game, &entry_c, pid, src, bonus);
            recv_mark_used_round(game, src, "eris-bark", state.turn_round);
            log_hist2(state, game, HistoryEntry {
                typ: "eris-bark".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(bonus), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "rudeus-summon" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Rudeus ya no está en tu equipo.".to_string());
            };
            let bonus = p("bonus", 2);
            let entry_c = entry_of_receiver(game, src);
            recv_add_stars(data, game, &entry_c, pid, src, bonus);
            let mut candidates: Vec<CardData> = data.characters.iter()
                .filter(|c| c.anime == "Mushoku Tensei: Jobless Reincarnation" && c.gender == "Female"
                    && summonable_catalog(data, game, c))
                .cloned().collect();
            if let Some(card) = if candidates.is_empty() { None } else {
                let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
                Some(candidates.remove(pick))
            } {
                let joined = card.clone();
                grant_ai_on_join(data, game, pid, &joined);
                push_invoked(data, game, state, pid, card);
                fire_join_effects(data, game, state, pid, &joined, rng);
                log_hist2(state, game, HistoryEntry {
                    typ: "invoke".to_string(), pid: Some(pid), round: game.index as i64 + 1,
                    label: Some(pending.label.clone()), name: Some(joined.name.clone()), anime: Some(joined.anime.clone()),
                    effect: Some(pending.effect.clone()), ..Default::default()
                });
            }
            log_hist2(state, game, HistoryEntry {
                typ: "rudeus-summon".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: Some(entry_c.name.clone()), anime: Some(entry_c.anime.clone()),
                effect: Some(pending.effect.clone()), amount: Some(bonus), ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "ryuk-dice" => {
            let Some(src) = find_owned_receiver(game, pid, &pending.id, true) else {
                return Err("Ryuk ya no está en tu equipo.".to_string());
            };
            let sides = p("sides", 50).max(2);
            let target_roll = p("targetRoll", 13);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            let owner = 1 - pid;
            let mut killed_name: Option<String> = None;
            let mut killed_anime: Option<String> = None;
            let mut killed = false;
            if roll == target_roll {
                let mut pool: Vec<TauntTarget> = Vec::new();
                for (i, r) in game.results.iter().enumerate() {
                    if r.winner == Some(owner) && !r.destroyed { pool.push(TauntTarget::Slot(i)); }
                }
                for (j, inv) in game.invoked[owner].iter().enumerate() {
                    if !inv.destroyed { pool.push(TauntTarget::Invoked(j)); }
                }
                if !pool.is_empty() {
                    let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
                    match pick {
                        TauntTarget::Slot(i) => {
                            killed_name = game.openings.get(i).map(|o| o.name.clone());
                            killed_anime = game.openings.get(i).map(|o| o.anime.clone());
                            killed = force_clear_won_result(data, game, i, rng);
                        }
                        TauntTarget::Invoked(j) => {
                            let inv_id = game.invoked[owner].get(j).map(|inv| inv.card.id_string()).unwrap_or_default();
                            if let Some(inv) = game.invoked[owner].get_mut(j) {
                                killed_name = Some(inv.card.name.clone());
                                killed_anime = Some(inv.card.anime.clone());
                                inv.destroyed = true;
                                killed = true;
                            }
                            if !inv_id.is_empty() { release_petrifications_for(data, game, &inv_id); }
                        }
                    }
                }
            }
            recv_mark_used_round(game, src, "ryuk-dice", state.turn_round);
            log_hist2(state, game, HistoryEntry {
                typ: "ryuk-dice".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(pending.label.clone()), name: killed_name, anime: killed_anime,
                effect: Some(pending.effect.clone()), roll: Some(roll), sides: Some(sides), destroyed: killed, ..Default::default()
            });
            Ok(ActivationOutcome::Direct)
        }
        "transform-five" => {
            let Some(src) = source else { return Err("Gintoki ya no está en tu equipo.".to_string()) };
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
            let round = game.index as i64 + 1;
            match src {
                AutoReceiver::Slot(si) => {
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
                    log_hist2(state, game, HistoryEntry { typ: "transform-five".to_string(), pid: Some(pid), round, label: Some(pending.label.clone()), name: Some(format!("{prev_name} → {}", picked.name.clone())), anime: Some(picked.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                    if let Some(new_ability) = ability_for(data, &picked, None) {
                        if MANUAL_EFFECTS.contains(&new_ability.effect.as_str()) {
                            award_manual_ability(data, state, pid, &picked, round);
                        } else {
                            apply_auto_ability_at(data, game, state, pid, si, si, rng);
                        }
                    }
                }
                AutoReceiver::Invoked(o, j) => {
                    let prev_name = game.invoked.get(o).and_then(|l| l.get(j)).map(|inv| inv.card.name.clone()).unwrap_or_default();
                    if let Some(inv) = game.invoked.get_mut(o).and_then(|l| l.get_mut(j)) {
                        inv.card = picked.clone();
                    }
                    let cur = {
                        let inv = game.invoked.get(o).and_then(|l| l.get(j)).cloned();
                        inv.map(|inv| invoked_stars_now(data, game, &inv, pid)).unwrap_or(0)
                    };
                    if cur < 5 {
                        recv_add_stars(data, game, &picked, pid, src, 5 - cur);
                    } else if cur > 5 {
                        let _ = damage_invoked_stars(data, game, &state.protected_ids, o, j, cur - 5, rng);
                    }
                    recv_mark_used_once(game, src, "transform-five");
                    log_hist2(state, game, HistoryEntry { typ: "transform-five".to_string(), pid: Some(pid), round, label: Some(pending.label.clone()), name: Some(format!("{prev_name} → {}", picked.name.clone())), anime: Some(picked.anime.clone()), effect: Some(pending.effect.clone()), ..Default::default() });
                    if let Some(new_ability) = ability_for(data, &picked, None) {
                        if MANUAL_EFFECTS.contains(&new_ability.effect.as_str()) {
                            award_manual_ability(data, state, pid, &picked, round);
                        } else {
                            apply_auto_ability_receiver(data, game, state, pid, None, src, 0, rng);
                        }
                    }
                }
            }
            Ok(ActivationOutcome::Direct)
        }
        "win-current-auction" => {
            let Some(src) = find_source_receiver(game, pid, &pending.id, true) else {
                return Err("Gojou ya no está en tu equipo.".to_string());
            };
            recv_mark_used_once(game, src, "win-current-auction");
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
            let round = game.index as i64 + 1;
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
    state.turn_round = index as i64;
    trace_log(state, format!("[RESUELTA PUJA {}] ganador: {:?} precio:{:?} - se abre fase de habilidades", index + 1, game.results[index].winner.map(|w| w + 1), game.results[index].price));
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

fn activate_manual_ability_raw(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    pending_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ActivationOutcome, String> {
    if game.instant_winner.is_some() {
        return Err("La partida ya ha terminado.".to_string());
    }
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
        if state.negated_manual_ids.len() < 2 { state.negated_manual_ids.resize(2, Vec::new()); }
        let eid = entry.id_string();
        if !state.negated_manual_ids[pid].contains(&eid) { state.negated_manual_ids[pid].push(eid); }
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

fn receiver_pseudo(game: &Game, receiver: AutoReceiver) -> RoundResult {
    match receiver {
        AutoReceiver::Slot(si) => game.results.get(si).cloned().unwrap_or_default(),
        AutoReceiver::Invoked(owner, idx) => {
            let Some(inv) = game.invoked.get(owner).and_then(|l| l.get(idx)) else { return RoundResult::default(); };
            RoundResult {
                invoked: true,
                stars: inv.stars,
                star_delta: inv.star_delta,
                bonus_points: inv.bonus_points,
                shield: inv.shield,
                destroyed: inv.destroyed,
                destroyed_owner: if inv.destroyed { Some(owner) } else { None },
                taunt: inv.taunt,
                poisoned: inv.poisoned,
                burn_turns: inv.burn_turns,
                ..Default::default()
            }
        }
    }
}

fn receiver_stars(data: &GameData, game: &Game, receiver: AutoReceiver, pid: usize) -> i64 {
    match receiver {
        AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
        AutoReceiver::Invoked(owner, idx) => game
            .invoked
            .get(owner)
            .and_then(|l| l.get(idx))
            .map(|inv| invoked_stars_now(data, game, inv, pid))
            .unwrap_or(0),
    }
}

fn receiver_destroyed(game: &Game, receiver: AutoReceiver) -> bool {
    match receiver {
        AutoReceiver::Slot(si) => game.results.get(si).map(|r| r.destroyed).unwrap_or(true),
        AutoReceiver::Invoked(owner, idx) => game
            .invoked
            .get(owner)
            .and_then(|l| l.get(idx))
            .map(|inv| inv.destroyed)
            .unwrap_or(true),
    }
}

fn reflect_of_receiver(receiver: Option<AutoReceiver>) -> Option<ReflectSource> {
    match receiver {
        Some(AutoReceiver::Slot(si)) => Some(ReflectSource { index: si, reflecting: false }),
        _ => None,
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
            if delta > 0 && petrified_active_invoked(game, &inv) {
                return;
            }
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

fn recv_set_total_stars(data: &GameData, game: &mut Game, entry: &CardData, pid: usize, receiver: AutoReceiver, total: i64) -> i64 {
    let total = total.max(1);
    match receiver {
        AutoReceiver::Slot(ridx) => {
            if game.results.get(ridx).map(|r| petrified_active_slot(game, r)).unwrap_or(false) {
                return 1;
            }
            let before = stars_now(data, game, ridx, pid);
            let delta = total - before;
            recv_add_stars(data, game, entry, pid, receiver, delta);
            total
        }
        AutoReceiver::Invoked(owner, idx) => {
            if game.invoked.get(owner).and_then(|l| l.get(idx)).map(|inv| petrified_active_invoked(game, inv)).unwrap_or(false) {
                return 1;
            }
            let before = match game.invoked.get(owner).and_then(|l| l.get(idx)) {
                Some(inv) => invoked_stars_now(data, game, inv, owner),
                None => return before_zero(),
            };
            if is_sanji_card(data, entry, &RoundResult { invoked: true, ..Default::default() }) {
                game.invoked[owner][idx].star_delta += total - before;
            } else {
                game.invoked[owner][idx].stars = Some(total);
                game.invoked[owner][idx].star_delta = 0;
                game.invoked[owner][idx].bonus_points = 0;
            }
            total
        }
    }
}

fn before_zero() -> i64 { 0 }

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

fn recv_has_used_round(game: &Game, receiver: AutoReceiver, effect: &str, round: i64) -> bool {
    match receiver {
        AutoReceiver::Slot(ridx) => game.results.get(ridx).map(|r| has_used_round(r, effect, round)).unwrap_or(false),
        AutoReceiver::Invoked(owner, idx) => game
            .invoked
            .get(owner)
            .and_then(|l| l.get(idx))
            .map(|inv| inv.flags.get(&format!("round_{effect}")).copied() == Some(round))
            .unwrap_or(false),
    }
}

fn recv_mark_used_round(game: &mut Game, receiver: AutoReceiver, effect: &str, round: i64) {
    match receiver {
        AutoReceiver::Slot(ridx) => {
            if let Some(r) = game.results.get_mut(ridx) {
                mark_used_round(r, effect, round);
            }
        }
        AutoReceiver::Invoked(owner, idx) => {
            if let Some(inv) = game.invoked.get_mut(owner).and_then(|l| l.get_mut(idx)) {
                inv.flags.insert(format!("round_{effect}"), round);
            }
        }
    }
}

// Eliminación forzada de Ryuk: ignora inmortalidad, intocabilidad, escudos, protección y Marco.
fn force_clear_won_result(data: &GameData, game: &mut Game, index: usize, rng: &mut dyn FnMut() -> f64) -> bool {
    if index >= game.results.len() || game.results[index].destroyed || game.results[index].winner.is_none() {
        return false;
    }
    let dying_card_id = game.openings.get(index).map(|o| o.id_string()).unwrap_or_default();
    let was_moved_or_freed = game.results[index].slot_freed
        || game.results[index].moved_from.is_some()
        || game.results[index].stolen_makima;
    let dying_owner = game.results[index].winner;
    if let Some(owner) = dying_owner {
        grant_on_card_destroyed(data, game, owner, rng);
    }
    let (destroyed_owner, price, paid_by) = {
        let r = &game.results[index];
        (r.winner, r.price.unwrap_or(0), r.paid_by)
    };
    if let Some(owner) = destroyed_owner {
        if price > 0 {
            let payer = paid_by.unwrap_or(owner);
            if payer < 2 { game.money_bonus[payer] -= price; }
        }
    }
    let r = &mut game.results[index];
    r.destroyed_price = Some(price);
    r.destroyed_owner = destroyed_owner;
    r.destroyed = true;
    if was_moved_or_freed { r.slot_freed = true; }
    r.winner = None;
    r.price = None;
    r.unsold = true;
    r.bid = None;
    r.double_points = false;
    r.bonus_points = 0;
    r.stolen_makima = false;
    r.paid_by = None;
    r.moved_from = None;
    release_petrifications_for(data, game, &dying_card_id);
    true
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
        || (matches!(ability.effect.as_str(), "bakugou-dice" | "protect-all-destroy-self" | "shield-burst" | "cost-tax-enemy" | "aizen-hypnosis") && shield_param > 0)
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
    if matches!(ability.effect.as_str(), "max-mana-up" | "gohan-roll") {
        let up = param_of(data, ability, "amount").unwrap_or(1);
        let cur = param_of(data, ability, "current").unwrap_or(up);
        let base_max = if game.max_mana[pid] == 0 { 3 } else { game.max_mana[pid] };
        game.max_mana[pid] = base_max + up;
        game.mana[pid] += cur;
        log_hist(state, HistoryEntry {
            typ: "mana-max".to_string(), pid: Some(pid), round, label: ability.label.clone(),
            name: Some(name.clone()), anime: Some(anime.clone()), effect: Some(ability.effect.clone()), amount: Some(up), ..Default::default()
        });
        let euros = if ability.effect == "max-mana-up" { param_of(data, ability, "euros").unwrap_or(0) } else { 0 };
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
        "panda-to-invoked" | "quint-to-invoked" | "enter-as-invoked" | "untargetable-enter-invoked" | "chopper-aura" => {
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
            let mut rolls = Vec::new();
            for _ in 0..dice {
                let one = 1 + (rng() * sides as f64).floor() as i64;
                rolls.push(one);
                roll += one;
            }
            recv_add_stars(data, game, &entry, pid, receiver, roll);
            log_hist(state, HistoryEntry { typ: "dice".to_string(), roll: Some(roll), sides: Some(sides), dice: Some(dice), rolls, ..base.clone() });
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
            let mut entries: Vec<CardData> = Vec::new();
            let mut free = crate::state::max_items_for(game, pid) - crate::state::slot_items_before(game, pid, game.results.len());
            for &idx in &targets {
                let in_slot = crate::state::occupies_slot(&game.results[idx], rival);
                if in_slot {
                    if free <= 0 { continue; }
                    free -= 1;
                }
                let item = game.openings[idx].clone();
                move_card_result(&mut game.results[idx], pid);
                if in_slot {
                    game.results[idx].moved_from = None;
                    game.results[idx].stolen_makima = false;
                    game.results[idx].slot_freed = false;
                } else {
                    game.results[idx].moved_from = Some(rival);
                    game.results[idx].slot_freed = true;
                }
                entries.push(item);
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
            let mut pool: Vec<TauntTarget> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner == Some(owner) && !r.destroyed
                    && game.openings.get(i).map(|o| !is_immortal(data, o, r) && !is_untargetable(data, o, r)).unwrap_or(false)
                    && (!restrict || legal.iter().any(|t| *t == TauntTarget::Slot(i)))
                {
                    pool.push(TauntTarget::Slot(i));
                }
            }
            for (j, inv) in game.invoked[owner].iter().enumerate() {
                if !inv.destroyed
                    && !is_immortal(data, &inv.card, &RoundResult::default())
                    && !is_untargetable(data, &inv.card, &RoundResult::default())
                    && (!restrict || legal.iter().any(|t| *t == TauntTarget::Invoked(j)))
                {
                    pool.push(TauntTarget::Invoked(j));
                }
            }
            if pool.is_empty() {
                return false;
            }
            let pick = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
            match pick {
                TauntTarget::Slot(pick) => {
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
                }
                TauntTarget::Invoked(j) => {
                    let inv = game.invoked[owner][j].clone();
                    let protected = state.protected_ids[owner].contains(&inv.card.id_string());
                    if protected {
                        // Se salva con aviso (sin log en el core).
                    } else if inv.shield {
                        game.invoked[owner][j].shield = false;
                        trigger_shield_burst(data, game, &state.protected_ids, owner, &inv.card, None, rng);
                    } else {
                        let stars = invoked_stars_now(data, game, &inv, owner);
                        if destroy_invoked(data, game, owner, j, Some(stars), rng) {
                            log_hist(state, HistoryEntry { typ: "delete".to_string(), target_pid: Some(owner), name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()), round: game.index as i64 + 1, ..base.clone() });
                        }
                    }
                }
            }
            true
        }
        "invoke-zerotwo" | "invoke-puck" => {
            let target_id = if ability.effect == "invoke-zerotwo" { "124381" } else { "mal-137541" };
            if can_summon_card(game, target_id) {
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
            let _ = current_index;
            let cand = random_pool_char(data, game, rng, &|_: &CardData| true, exclude);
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
                .filter(|(pos, c)| crate::state::base_stars_for_index(data, *pos) == 1 && summonable_catalog(data, game, c))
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
        "invoke-random-male" => {
            let exclude = if receiver.is_invoked() { None } else { source_index };
            match random_pool_char(data, game, rng, &|cand: &CardData| cand.gender == "Male", exclude) {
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
            let targets: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                *i != index && r.winner == Some(pid) && !r.destroyed
                    && game.openings.get(*i).map(|o| o.id_string() != "mal-2455" && !state.protected_ids[pid].contains(&o.id_string())).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            if targets.is_empty() { return false; }
            let target = targets[((rng() * targets.len() as f64).floor() as usize).min(targets.len() - 1)];
            let min_stars = param_of(data, &ability, "minStars").unwrap_or(3);
            let repl = exchange_pool_char(data, game, rng, &|cand: &CardData| {
                ability_for(data, cand, None).is_some()
                    && catalog_base_stars(data, cand).map(|b| b >= min_stars).unwrap_or(false)
            }, Some(target));
            match repl {
                Some(card) => {
                    let tname = game.openings[target].name.clone();
                    let cname = card.name.clone();
                    let canime = card.anime.clone();
                    transform_own_slot(data, game, state, pid, target, card, rng);
                    log_hist(state, HistoryEntry { typ: "transform".to_string(), name: Some(format!("{tname} → {cname}")), anime: Some(canime), round: target as i64 + 1, ..base.clone() });
                    true
                }
                None => false,
            }
        }
        "invoke-quints" => {
            let count = p("count", 2).max(0) as usize;
            let mut rest: Vec<String> = ["mal-161470", "126372", "126373", "126374", "126375"].iter().map(|s| s.to_string()).filter(|id| can_summon_card(game, id)).collect();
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
            if let AutoReceiver::Slot(ridx) = receiver {
                let si = source_index.unwrap_or(ridx);
                if let Some(at) = (si + 1..game.openings.len()).find(|&i| game.openings[i].id_string() == "23277") {
                    if at > si + 1 {
                        game.openings.swap(si + 1, at);
                        log_hist(state, HistoryEntry { typ: "komugi-summon".to_string(), pid: Some(pid), round: si as i64 + 1, label: base.label.clone(), effect: base.effect.clone(), ..Default::default() });
                    }
                }
                // Komugi no ocupa hueco: pasa al banquillo/invocaciones de su equipo.
                if let Some(r) = game.results.get_mut(ridx) {
                    r.moved_from = Some(pid);
                    r.slot_freed = true;
                }
                let mut e = base.clone();
                e.typ = "invoked-join".to_string();
                e.target_pid = Some(pid);
                log_hist(state, e);
            } else {
                let after = game.index + 1;
                if after < game.openings.len() {
                    if let Some(at) = (after..game.openings.len()).find(|&i| game.openings[i].id_string() == "23277") {
                        if at > after {
                            game.openings.swap(after, at);
                            log_hist(state, HistoryEntry { typ: "komugi-summon".to_string(), pid: Some(pid), round: after as i64 + 1, label: base.label.clone(), effect: base.effect.clone(), ..Default::default() });
                        }
                    }
                }
            }
            true
        }
        "escanor-sun" => {
            let sides = p("sides", 12).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            recv_set_total_stars(data, game, &entry, pid, receiver, roll);
            let got_shield = roll >= p("shieldAt", 7);
            if got_shield { recv_set_shield(game, receiver, true); }
            log_hist(state, HistoryEntry { typ: "dice-stars".to_string(), roll: Some(roll), sides: Some(sides), shield: got_shield, ..base.clone() });
            true
        }
        "invoke-rika" => {
            if can_summon_card(game, "129572") {
                if let Some(card) = data.characters.iter().find(|c| c.id_string() == "129572").cloned() {
                    grant_ai_on_join(data, game, pid, &card);
                    push_invoked(data, game, state, pid, card.clone());
                    fire_join_effects_at_depth(data, game, state, pid, &card, depth.saturating_add(1), rng);
                    log_hist(state, HistoryEntry { typ: "invoke".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), ..base.clone() });
                }
            }
            true
        }
        "reiner-defect" => {
            if let AutoReceiver::Slot(ridx) = receiver {
                if game.results.get(ridx).map(|r| r.winner == Some(pid) && !r.destroyed).unwrap_or(false) {
                    let e_name = game.openings.get(ridx).map(|o| o.name.clone()).unwrap_or_default();
                    let e_anime = game.openings.get(ridx).map(|o| o.anime.clone()).unwrap_or_default();
                    move_card_result(&mut game.results[ridx], 1 - pid);
                    game.results[ridx].moved_from = None;
                    game.results[ridx].slot_freed = false;
                    game.results[ridx].stolen_makima = false;
                    let mut e = base.clone();
                    e.typ = "reiner-send".to_string();
                    e.target_pid = Some(1 - pid);
                    e.name = Some(e_name);
                    e.anime = Some(e_anime);
                    log_hist(state, e);
                }
            }
            true
        }
        "aina-gift" => {
            let bonus = p("bonus", 2);
            let mut best: Option<(i64, AutoReceiver, CardData)> = None;
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(pid) || r.destroyed || !crate::state::occupies_slot(r, pid) { continue; }
                if matches!(receiver, AutoReceiver::Slot(x) if x == i) { continue; }
                let e = game.openings[i].clone();
                let mut rc = r.clone();
                let st = card_stars(data, game, &e, pid, &mut rc);
                if best.as_ref().map(|(bs, _, _)| st < *bs).unwrap_or(true) {
                    best = Some((st, AutoReceiver::Slot(i), e));
                }
            }
            for (j, inv) in game.invoked[pid].iter().enumerate() {
                if inv.destroyed { continue; }
                if matches!(receiver, AutoReceiver::Invoked(o, x) if o == pid && x == j) { continue; }
                let st = invoked_stars_now(data, game, inv, pid);
                if best.as_ref().map(|(bs, _, _)| st < *bs).unwrap_or(true) {
                    let e = inv.card.clone();
                    best = Some((st, AutoReceiver::Invoked(pid, j), e));
                }
            }
            if let Some((_, trg, e)) = best {
                recv_add_stars(data, game, &e, pid, trg, bonus);
                let mut h = base.clone();
                h.typ = "aina-gift".to_string();
                h.target_pid = Some(pid);
                h.name = Some(e.name.clone());
                h.anime = Some(e.anime.clone());
                h.amount = Some(bonus);
                log_hist(state, h);
            }
            true
        }
        "invoke-naruto" => {
            let exclude = if receiver.is_invoked() { None } else { source_index };
            let ok = |cand: &CardData| cand.anime == "Naruto" || cand.anime == "Naruto: Shippuden";
            match random_pool_char(data, game, rng, &ok, exclude) {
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
        "broly-erase" => {
            let owner = 1 - pid;
            let limit = p("maxMana", 4);
            let mut erased: i64 = 0;
            let slots: Vec<usize> = game.results.iter().enumerate().filter(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed
                    && game.openings.get(*i).map(|o| {
                        !is_untargetable(data, o, r) && !is_marco(data, o)
                            && ability_mana_cost(data, o, Some(r)) + state.manual_cost_plus[owner] > limit
                    }).unwrap_or(false)
            }).map(|(i, _)| i).collect();
            for i in slots {
                if damage_card_stars(data, game, &state.protected_ids, i, 999, false, None, rng) { erased += 1; }
            }
            let inv_n = game.invoked[owner].len();
            for j in 0..inv_n {
                let inv = game.invoked[owner][j].clone();
                if inv.destroyed || is_untargetable(data, &inv.card, &RoundResult::default()) || is_immortal(data, &inv.card, &RoundResult::default()) || is_marco(data, &inv.card) { continue; }
                if ability_mana_cost(data, &inv.card, None) + state.manual_cost_plus[owner] <= limit { continue; }
                if absorb_invoked_hit(data, game, &state.protected_ids, owner, j, rng) { continue; }
                let st = invoked_stars_now(data, game, &inv, owner);
                if destroy_invoked(data, game, owner, j, Some(st), rng) { erased += 1; }
            }
            let mut e = base.clone();
            e.typ = "broly-erase".to_string();
            e.target_pid = Some(owner);
            e.count = Some(erased);
            log_hist(state, e);
            true
        }
        "enemy-move-lock" => {
            if let AutoReceiver::Slot(ridx) = receiver {
                if game.results.get(ridx).map(|r| r.winner == Some(pid) && !r.destroyed).unwrap_or(false) {
                    game.results[ridx].moved_from = Some(pid);
                    game.results[ridx].slot_freed = true;
                    let mut e = base.clone();
                    e.typ = "invoked-join".to_string();
                    e.target_pid = Some(pid);
                    log_hist(state, e);
                }
            }
            true
        },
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
                    game.max_mana[1 - pid] = (game.max_mana[1 - pid] - amount).max(0);
                    game.mana[1 - pid] = (game.mana[1 - pid] - amount).max(0).min(game.max_mana[1 - pid]);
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
                game.mana[pid] = (game.mana[pid] + stolen).min(game.max_mana[pid]);
                log_hist(state, HistoryEntry { typ: "irina-steal".to_string(), target_pid: Some(1 - pid), amount: Some(stolen), ..base.clone() });
            }
            true
        }
        "sylphiette-gift" => {
            let bonus = p("bonus", 1);
            let same_bonus = p("sameBonus", 2);
            let mut all: Vec<(AutoReceiver, CardData)> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner == Some(pid) && !r.destroyed {
                    if let Some(e) = game.openings.get(i) {
                        if e.id_string() != entry.id_string() { all.push((AutoReceiver::Slot(i), e.clone())); }
                    }
                }
            }
            for (j, inv) in game.invoked[pid].iter().enumerate() {
                if !inv.destroyed && inv.card.id_string() != entry.id_string() {
                    all.push((AutoReceiver::Invoked(pid, j), inv.card.clone()));
                }
            }
            let same: Vec<(AutoReceiver, CardData)> = all.iter().filter(|(_, c)| c.anime == entry.anime).cloned().collect();
            let use_same = !same.is_empty();
            let pool = if use_same { same } else { all };
            if !pool.is_empty() {
                let (recv, card) = pool[((rng() * pool.len() as f64).floor() as usize).min(pool.len() - 1)].clone();
                let gain = if use_same { same_bonus } else { bonus };
                recv_add_stars(data, game, &card, pid, recv, gain);
                log_hist(state, HistoryEntry { typ: "ally-buff".to_string(), name: Some(card.name.clone()), anime: Some(card.anime.clone()), amount: Some(gain), ..base.clone() });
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
            if can_summon_card(game, "170266") {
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
            if can_summon_card(game, "mal-18769") {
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
            if can_summon_card(game, "121101") {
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

// La carta que esta en juego en la puja actual no se puede invocar encima.
// Las de pujas futuras si: al invocarlas se sacan de la cola.
fn summon_blocked_active_auction(game: &Game, id: &str) -> bool {
    let resolved = game.results.get(game.index).map(|r| r.winner.is_some() || r.unsold || r.destroyed).unwrap_or(true);
    if resolved { return false; }
    game.openings.get(game.index).map(|o| o.id_string() == id).unwrap_or(false)
}

pub fn can_summon_card(game: &Game, id: &str) -> bool {
    !already_summoned_or_owned(game, id) && !summon_blocked_active_auction(game, id)
}

fn id_in_openings(game: &Game, id: &str) -> bool {
    game.openings.iter().any(|o| o.id_string() == id)
}

pub fn summonable_catalog(data: &GameData, game: &Game, entry: &CardData) -> bool {
    ability_for(data, entry, None).is_some()
        && can_summon_card(game, &entry.id_string())
}

fn add_linked_candidate(out: &mut Vec<CardData>, seen: &mut HashSet<String>, own_id: &str, c: &CardData) {
    let id = c.id_string();
    if id != own_id && seen.insert(id) {
        out.push(c.clone());
    }
}

/// Candidatos de grupo que un efecto de invocación puede sacar del catálogo.
/// Incluye cartas ya presentes en la partida (la UI las muestra oscurecidas).
pub fn linked_pool_candidates(data: &GameData, card: &CardData) -> Vec<CardData> {
    let Some(ability) = ability_for(data, card, None) else { return Vec::new(); };
    let effect = ability.effect.as_str();
    let own_id = card.id_string();
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let has_ability = |c: &CardData| ability_for(data, c, None).is_some();
    let base_stars = |c: &CardData| catalog_base_stars(data, c).unwrap_or(0);
    let mut add = |c: &CardData| add_linked_candidate(&mut out, &mut seen, &own_id, c);
    match effect {
        "rudeus-summon" => {
            for c in &data.characters {
                if c.anime == "Mushoku Tensei: Jobless Reincarnation" && c.gender == "Female" && has_ability(c) {
                    add(c);
                }
            }
        }
        "invoke-random-females" => {
            for c in &data.characters { if c.gender == "Female" && has_ability(c) { add(c); } }
        }
        "invoke-random-male" => {
            for c in &data.characters { if c.gender == "Male" && has_ability(c) { add(c); } }
        }
        "invoke-random" => {
            for c in &data.characters { if has_ability(c) { add(c); } }
        }
        "invoke-random-1star" => {
            for c in &data.characters { if base_stars(c) == 1 && has_ability(c) { add(c); } }
        }
        "invoke-same-anime" | "mana-invoke-same-anime" => {
            let anime_lower = card.anime.to_lowercase();
            for c in &data.characters {
                if c.anime.to_lowercase() == anime_lower && has_ability(c) { add(c); }
            }
        }
        "invoke-naruto" => {
            for c in &data.characters {
                if (c.anime == "Naruto" || c.anime == "Naruto: Shippuden") && has_ability(c) { add(c); }
            }
        }
        "pay5-invoke-ally" => {
            let max_stars = param_of(data, &ability, "maxStars").unwrap_or(2);
            for c in &data.characters { if base_stars(c) <= max_stars && has_ability(c) { add(c); } }
        }
        "invoke-quints" => {
            for id in ["mal-161470", "126372", "126373", "126374", "126375"] {
                if let Some(c) = data.characters.iter().find(|c| c.id_string() == id) {
                    add(c);
                }
            }
        }
        "summon-miyuki" => {
            if let Some(c) = data.characters.iter().find(|c| c.id_string() == "121101") { add(c); }
        }
        "kaguya-five-stars" => {
            if let Some(c) = data.characters.iter().find(|c| c.id_string() == "120649") { add(c); }
        }
        _ => {}
    }
    out
}

fn replace_future_opening_for_summon(data: &GameData, game: &mut Game, id: &str) -> Option<usize> {
    let mut j = game.index.saturating_add(1);
    while j < game.openings.len() {
        let unresolved = game.results.get(j).map(|r| r.winner.is_none() && !r.unsold && !r.destroyed).unwrap_or(false);
        if unresolved && game.openings[j].id_string() == id {
            let rep = data.characters.iter()
                .find(|c| !id_in_openings(game, &c.id_string()) && !already_summoned_or_owned(game, &c.id_string()) && ability_for(data, c, None).is_some())
                .cloned();
            if let Some(c) = rep {
                game.openings[j] = c;
            } else {
                // Baraja completa de habilidades: no queda otra carta fuera de
                // la cola, asi que la carta invocada simplemente sale de la puja.
                game.openings.remove(j);
                if j < game.results.len() { game.results.remove(j); }
                if j < game.bids.len() { game.bids.remove(j); }
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

pub fn random_pool_char(
    data: &GameData,
    game: &Game,
    rng: &mut dyn FnMut() -> f64,
    predicate: &dyn Fn(&CardData) -> bool,
    exclude_index: Option<usize>,
) -> Option<CardData> {
    let _ = exclude_index;
    let mut seen: HashSet<String> = HashSet::new();
    let candidates: Vec<CardData> = data
        .characters
        .iter()
        .filter(|entry| seen.insert(entry.id_string()) && predicate(entry) && summonable_catalog(data, game, entry))
        .cloned()
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let pick = ((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
    Some(candidates[pick].clone())
}

/// Reemplazos de intercambio (Edward, Cuerpo robado): solo cartas que ya
/// pasaron la subasta y tienen habilidad, sin repetir ni re-ofrecer futuras.
fn transform_own_slot(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    target: usize,
    card: CardData,
    rng: &mut dyn FnMut() -> f64,
) {
    let old_id = game.openings[target].id_string();
    let previous = game.results[target].clone();
    game.results[target] = RoundResult {
        winner: previous.winner,
        price: previous.price,
        paid_by: previous.paid_by,
        bid: previous.bid,
        unsold: previous.unsold,
        ..Default::default()
    };
    game.openings[target] = card.clone();
    state.pending[pid].retain(|p| p.id != old_id);
    if let Some(new_ability) = ability_for(data, &card, None) {
        if MANUAL_EFFECTS.contains(&new_ability.effect.as_str()) {
            award_manual_ability(data, state, pid, &card, game.index as i64 + 1);
        } else {
            apply_auto_ability_at(data, game, state, pid, target, target, rng);
        }
    }
}

pub fn exchange_pool_char(
    data: &GameData,
    game: &Game,
    rng: &mut dyn FnMut() -> f64,
    predicate: &dyn Fn(&CardData) -> bool,
    _exclude_index: Option<usize>,
) -> Option<CardData> {
    let mut seen = std::collections::HashSet::new();
    let candidates: Vec<CardData> = data
        .characters
        .iter()
        .filter(|entry| {
            let id = entry.id_string();
            predicate(entry)
                && ability_for(data, entry, None).is_some()
                && !already_summoned_or_owned(game, &id)
                && !game.openings.iter().any(|o| o.id_string() == id)
                && seen.insert(id)
        })
        .cloned()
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
    // ===== Casos tempranos (antes de la guarda genérica) =====
    match effect.as_str() {
        "chrollo-copy" => {
            let src = find_source_receiver(game, pid, if src_id_str.is_empty() { "58" } else { &src_id_str }, true);
            let enemy_ability = ability_for(data, &entry, None);
            let valid = src.is_some()
                && enemy_ability.as_ref().map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str()) && a.effect != "chrollo-copy").unwrap_or(false)
                && result.winner == Some(1 - pid)
                && !result.destroyed
                && !result.flags.contains_key("abilityDisabled")
                && !slot_ability_blocked(game, &result);
            if !valid {
                return Ok(ResolveOutcome::Done);
            }
            let src = src.unwrap();
            let first_steal = !recv_has_used_once(game, src, "chrollo-copy");
            recv_mark_used_once(game, src, "chrollo-copy");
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
            let src = find_source_receiver(game, pid, if src_id_str.is_empty() { "13020" } else { &src_id_str }, true)
                .ok_or_else(|| "Askeladd ya no está en tu equipo.".to_string())?;
            if result.winner != Some(pid) || result.destroyed || result.moved_from.is_some() || result.invoked || result.stolen_makima {
                return Err("Elige una carta aliada viva que ocupe hueco.".to_string());
            }
            let src_stars = receiver_stars(data, game, src, pid);
            let tgt_stars = stars_of(game, &entry, pid, &result);
            if tgt_stars >= src_stars {
                return Err("Elige una carta aliada con menos estrellas que Askeladd.".to_string());
            }
            let euros = tparam(data, targeting, "euros", 5);
            if crate::state::saldo_before(game, pid, game.results.len()) < euros {
                return Err("Askeladd: necesitas más euros para el ritual.".to_string());
            }
            let mult = tparam(data, targeting, "mult", 2);
            recv_mark_used_once(game, src, "askeladd-double");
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
            let hancock_key = if src_id_str.is_empty() { "16342".to_string() } else { src_id_str.clone() };
            let Some(src) = find_owned_receiver(game, pid, &hancock_key, true) else {
                return Err("Hancock ya no está en tu equipo.".to_string());
            };
            let now = stars_of(game, &entry, owner, &result);
            if now <= 1 {
                return Err("Ya tiene menos o igual estrellas que el objetivo.".to_string());
            }
            let absorbed = absorbs_directed(&state.protected_ids, owner, &entry, &result);
            recv_mark_used_once(game, src, "hancock-stone");
            if absorbed {
                absorb_directed_hit(data, game, &state.protected_ids, index, rng);
            } else {
                let lost = now - 1;
                damage_card_stars(data, game, &state.protected_ids, index, lost, false, reflect_of_receiver(Some(src)), rng);
                let r = &mut game.results[index];
                r.petrified_by = Some(hancock_key.clone());
                r.petrified_lost = lost;
                trace_log(state, format!("[PETRIFICADO] aplicado a {} (J{}): queda a 1*, no gana estrellas ni usa habilidad hasta eliminar al emisor", entry.name, owner + 1));
            }
            return Ok(ResolveOutcome::Done);
        }
        "kuroko-discount" => {
            let kuroko_id = if src_id_str.is_empty() { "mal-18769".to_string() } else { src_id_str.clone() };
            let src = find_owned_receiver(game, pid, &kuroko_id, true).ok_or_else(|| "Kuroko ya no está en tu equipo.".to_string())?;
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
            recv_mark_used_once(game, src, "kuroko-discount");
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
            let src = find_source_receiver(game, pid, if src_id_str.is_empty() { default_id } else { &src_id_str }, true)
                .ok_or_else(|| "La fuente ya no está en tu equipo.".to_string())?;
            if effect == "netero-sacrifice" {
                let src_stars = receiver_stars(data, game, src, pid);
                let tgt_stars = stars_of(game, &entry, owner, &result);
                if tgt_stars <= src_stars {
                    return Err("Solo contra quien tenga más estrellas que Netero.".to_string());
                }
            }
            let absorbed = absorbs_directed(&state.protected_ids, owner, &entry, &result);
            recv_mark_used_once(game, src, &effect);
            if state.js_target_policy && game.results[index].winner.is_none() && !game.results[index].destroyed {
                // JS: damageCardStars sin dueño acaba en clearWonResult (marca destruida).
                clear_won_result(data, game, index, rng);
            } else if absorbed {
                absorb_directed_hit(data, game, &state.protected_ids, index, rng);
            } else {
                damage_card_stars(data, game, &state.protected_ids, index, 999, true, reflect_of_receiver(Some(src)), rng);
            }
            match src {
                AutoReceiver::Slot(si) => { damage_card_stars(data, game, &state.protected_ids, si, 999, true, None, rng); }
                AutoReceiver::Invoked(o, j) => { damage_invoked_stars(data, game, &state.protected_ids, o, j, 999, rng); }
            }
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
            let src = find_source_receiver(game, pid, if src_id_str.is_empty() { "88575" } else { &src_id_str }, true)
                .ok_or_else(|| "Rem ya no está en tu equipo.".to_string())?;
            let manual_ok = ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if result.destroyed || result.moved_from.is_some() || !manual_ok || result.flags.contains_key("abilityDisabled") || slot_ability_blocked(game, &result) {
                return Err("Esa carta no tiene una habilidad manual disponible.".to_string());
            }
            recv_mark_used_once(game, src, "rem-silence");
            if absorb_directed_hit(data, game, &state.protected_ids, index, rng) {
                return Ok(ResolveOutcome::Done);
            }
            game.results[index].flags.insert("abilityDisabled".to_string(), 1);
            return Ok(ResolveOutcome::Done);
        }
        "koro-teach" => {
            let src = find_source_receiver(game, pid, if src_id_str.is_empty() { "65643" } else { &src_id_str }, true)
                .ok_or_else(|| "Koro-sensei ya no está en tu equipo.".to_string())?;
            if result.winner != Some(pid) || result.destroyed {
                return Err("Elige una carta aliada viva.".to_string());
            }
            let src_stars = receiver_stars(data, game, src, pid);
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
            let src = find_source_receiver(game, pid, &src_id_str, false);
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(src), rng);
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
            if let Some(src) = find_source_receiver(game, pid, if src_id_str.is_empty() { "46496" } else { &src_id_str }, false) {
                recv_mark_used_once(game, src, "cavalry-charge");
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
        "ging-bless",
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
            if let Some(src) = find_source_receiver(game, pid, &src_id_str, false) {
                recv_mark_used_once(game, src, &effect);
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
        "kuma-vanish" => {
            if protected {
                return Err("Está protegida.".to_string());
            }
            clear_won_result_freed(data, game, index, rng);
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
            if ochako_blocks_move(data, game, pid, owner_of(game, index)) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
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
            let pitou_src = find_source_receiver(game, pid, &src_id_str, false)
                .filter(|r| !matches!(r, AutoReceiver::Slot(si) if *si == index));
            clear_won_result(data, game, index, rng);
            if let Some(src) = pitou_src {
                match src {
                    AutoReceiver::Slot(si) => { clear_won_result(data, game, si, rng); }
                    AutoReceiver::Invoked(o, j) => {
                        let stars = game.invoked.get(o).and_then(|l| l.get(j)).map(|inv| invoked_stars_now(data, game, inv, pid));
                        destroy_invoked(data, game, o, j, stars, rng);
                    }
                }
            }
            Ok(ResolveOutcome::Done)
        }
        "swap-one-anime" => {
            let target_anime = entry.anime.clone();
            let mut seen: HashSet<String> = HashSet::new();
            let mut candidates: Vec<(CardData, Option<usize>)> = Vec::new();
            for cand in &data.characters {
                if cand.anime != target_anime || ability_for(data, cand, None).is_none() { continue; }
                let id = cand.id_string();
                if !seen.insert(id.clone()) { continue; }
                if already_summoned_or_owned(game, &id) { continue; }
                let future_opening = game.openings.iter().enumerate().find_map(|(j, o)| {
                    if j == index || o.id_string() != id { return None; }
                    let unresolved = game.results.get(j).map(|r| r.winner.is_none() && !r.unsold && !r.destroyed).unwrap_or(false);
                    if unresolved { Some(j) } else { None }
                });
                let active_elsewhere = future_opening.is_none() && game.openings.iter().enumerate().any(|(j, o)| {
                    j != index && o.id_string() == id && game.results.get(j).map(|r| r.winner.is_some() || r.destroyed).unwrap_or(false)
                });
                if active_elsewhere { continue; }
                candidates.push((cand.clone(), future_opening));
            }
            if candidates.is_empty() {
                return Err("No hay reemplazos de ese anime disponibles.".to_string());
            }
            let pick = candidates[((rng() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1)].clone();
            let (replacement, future_idx) = pick;
            let old_card = game.openings[index].clone();
            game.openings[index] = replacement;
            if let Some(j) = future_idx {
                game.openings[j] = old_card;
            }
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
            let died = damage_card_stars(data, game, &state.protected_ids, index, 1, false, reflect_of_receiver(find_source_receiver(game, pid, &src_id_str, false)), rng);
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
            let died = damage_card_stars(data, game, &state.protected_ids, index, 1, false, reflect_of_receiver(find_source_receiver(game, pid, &src_id_str, false)), rng);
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
                let src = find_source_receiver(game, pid, &src_id_str, false);
                damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(src), rng);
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
            let src = find_source_receiver(game, pid, &src_id_str, false)
                .filter(|r| !matches!(r, AutoReceiver::Slot(si) if *si == index))
                .or_else(|| find_source_receiver(game, pid, "71933", false))
                .ok_or_else(|| "Karma ya no está en tu equipo.".to_string())?;
            let src_stars = receiver_stars(data, game, src, pid);
            let tgt_stars = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if tgt_stars >= src_stars {
                return Err("Solo contra quien tenga menos estrellas que Karma.".to_string());
            }
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(Some(src)), rng);
            Ok(ResolveOutcome::Done)
        }
        "steal-up-to-3-stars" => {
            if ochako_blocks_move(data, game, pid, owner) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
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
            let src = find_source_receiver(game, pid, &src_id_str, false)
                .filter(|r| !matches!(r, AutoReceiver::Slot(si) if *si == index))
                .ok_or_else(|| "Bentham ya no está en tu equipo.".to_string())?;
            let src_entry = entry_of_receiver(game, src);
            let src_stars = receiver_stars(data, game, src, pid);
            let tgt_stars = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let delta = tgt_stars - src_stars;
            if delta >= 0 {
                recv_add_stars(data, game, &src_entry, pid, src, delta);
            } else {
                match src {
                    AutoReceiver::Slot(si) => { damage_card_stars(data, game, &state.protected_ids, si, -delta, false, None, rng); }
                    AutoReceiver::Invoked(o, j) => { damage_invoked_stars(data, game, &state.protected_ids, o, j, -delta, rng); }
                }
            }
            Ok(ResolveOutcome::Done)
        }
        "minus-two-enemies" => {
            let src = find_source_receiver(game, pid, &src_id_str, false);
            if !targeting.params.contains_key("__doflaGain") {
                targeting.params.insert("__doflaGain".to_string(), 1);
                if let Some(s) = src {
                    let gain = tparam(data, targeting, "gain", 1);
                    if gain != 0 {
                        let src_entry = entry_of_receiver(game, s);
                        recv_add_stars(data, game, &src_entry, pid, s, gain);
                        log_hist2(state, game, HistoryEntry { typ: "dofla-gain".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(targeting.label.clone()), name: Some(src_entry.name.clone()), anime: Some(src_entry.anime.clone()), effect: Some(effect.clone()), amount: Some(gain), ..Default::default() });
                    }
                }
            }
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(src), rng);
            let remaining = if targeting.remaining > 0 { targeting.remaining } else { tparam(data, targeting, "count", 2) };
            if remaining > 1 {
                targeting.remaining = remaining - 1;
                let rival_alive = game.results.iter().any(|r| r.winner == Some(owner) && !r.destroyed)
                    || game.invoked[owner].iter().any(|inv| !inv.destroyed);
                return Ok(if rival_alive { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done });
            }
            Ok(ResolveOutcome::Done)
        }
        "giyuu-water" => {
            let src = find_source_receiver(game, pid, &src_id_str, false);
            let dmg = tparam(data, targeting, "damage", 3).max(0);
            damage_card_stars(data, game, &state.protected_ids, index, dmg, false, reflect_of_receiver(src), rng);
            for r in game.results.iter_mut() { r.burn_turns = 0; }
            for list in game.invoked.iter_mut() {
                for inv in list.iter_mut() { inv.burn_turns = 0; }
            }
            Ok(ResolveOutcome::Done)
        }
        "rival-damage" => {
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "mal-4318", false));
            let dmg = tparam(data, targeting, "damage", 2).max(0);
            damage_card_stars(data, game, &state.protected_ids, index, dmg, false, None, rng);
            if let Some(s) = src {
                recv_mark_used_once(game, s, "rival-damage");
            }
            Ok(ResolveOutcome::Done)
        }
        "divide-stars" => {
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "62", false));
            let cur = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let divisor = tparam(data, targeting, "divisor", 2).max(1);
            let to_stars = cur / divisor;
            let dmg = if to_stars <= 0 { cur.max(1) } else { cur - to_stars };
            damage_card_stars(data, game, &state.protected_ids, index, dmg, false, reflect_of_receiver(src), rng);
            if let Some(s) = src {
                recv_mark_used_round(game, s, "divide-stars", state.turn_round);
            }
            Ok(ResolveOutcome::Done)
        }
        "renji-roar" => {
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "mal-906", false))
                .ok_or_else(|| "Renji ya no está en tu equipo.".to_string())?;
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(Some(src)), rng);
            let src_entry = entry_of_receiver(game, src);
            recv_add_stars(data, game, &src_entry, pid, src, tparam(data, targeting, "gain", 1));
            Ok(ResolveOutcome::Done)
        }
        "steal-3-stars" => {
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "87275", false))
                .ok_or_else(|| "Kaneki ya no está en tu equipo.".to_string())?;
            recv_mark_used_round(game, src, "steal-3-stars", state.turn_round);
            let before = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            let amount = tparam(data, targeting, "amount", 3);
            let died = damage_card_stars(data, game, &state.protected_ids, index, amount, false, reflect_of_receiver(Some(src)), rng);
            let after = if died { 0 } else { stars_of(game, &entry, owner, &game.results[index].clone()) };
            let lost = if died { before.min(amount) } else { (before - after).max(0) };
            let src_entry = entry_of_receiver(game, src);
            recv_add_stars(data, game, &src_entry, pid, src, lost);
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
            let src = find_source_receiver(game, pid, &src_id_str, false);
            if let Some(s) = src {
                recv_mark_used_once(game, s, "beerus-hakai");
            }
            damage_card_stars(data, game, &state.protected_ids, index, 999, true, reflect_of_receiver(src), rng);
            Ok(ResolveOutcome::Done)
        }
        "buu-cookie" => {
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "1012", false))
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
                damage_card_stars(data, game, &state.protected_ids, index, before - target_stars, false, reflect_of_receiver(Some(src)), rng);
            } else if before < target_stars {
                let mut r = game.results[index].clone();
                add_card_stars(data, game, &entry, owner, &mut r, target_stars - before);
                game.results[index] = r;
            }
            match src {
                AutoReceiver::Slot(si) => { damage_card_stars(data, game, &state.protected_ids, si, tparam(data, targeting, "selfDamage", 1), false, None, rng); }
                AutoReceiver::Invoked(o, j) => { damage_invoked_stars(data, game, &state.protected_ids, o, j, tparam(data, targeting, "selfDamage", 1), rng); }
            }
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
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "727", false))
                .ok_or_else(|| "Shanks ya no está en tu equipo.".to_string())?;
            recv_mark_used_once(game, src, "kamusari");
            damage_card_stars(data, game, &state.protected_ids, index, now - target_stars, false, reflect_of_receiver(Some(src)), rng);
            Ok(ResolveOutcome::Done)
        }
        "bakugou-dice" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let src = find_source_receiver(game, pid, &src_id_str, true).or_else(|| find_source_receiver(game, pid, "88892", true))
                .ok_or_else(|| "Bakugou ya no está en tu equipo.".to_string())?;
            let sides = tparam(data, targeting, "sides", 2).max(2);
            let roll = 1 + (rng() * sides as f64).floor() as i64;
            damage_card_stars(data, game, &state.protected_ids, index, roll, false, reflect_of_receiver(Some(src)), rng);
            log_hist2(state, game, HistoryEntry {
                typ: "bakugou-dice".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
                effect: Some(effect.clone()), amount: Some(roll), sides: Some(sides), ..Default::default()
            });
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
            let src = find_source_receiver(game, pid, &src_id_str, true).or_else(|| find_source_receiver(game, pid, "89277", true))
                .ok_or_else(|| "Garou ya no está en tu equipo.".to_string())?;
            damage_card_stars(data, game, &state.protected_ids, index, 999, false, reflect_of_receiver(Some(src)), rng);
            Ok(ResolveOutcome::Done)
        }
        "psychic-destroy-weaker" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let src = find_source_receiver(game, pid, &src_id_str, false)
                .or_else(|| find_source_receiver(game, pid, "90107", false))
                .ok_or_else(|| "Kusuo ya no está en tu equipo.".to_string())?;
            let holder_stars = receiver_stars(data, game, src, pid);
            let now = {
                let mut r = result.clone();
                card_stars(data, game, &entry, owner, &mut r)
            };
            if now >= holder_stars {
                return Err("Kusuo solo destruye a quien tenga menos estrellas que él.".to_string());
            }
            damage_card_stars(data, game, &state.protected_ids, index, 999, false, reflect_of_receiver(Some(src)), rng);
            Ok(ResolveOutcome::Done)
        }
        "demon-hunt" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let src = find_owned_receiver(game, pid, &src_id_str, false)
                .or_else(|| find_owned_receiver(game, pid, "137081", false))
                .ok_or_else(|| "Aki ya no está en tu equipo.".to_string())?;
            match src {
                AutoReceiver::Slot(si) => { damage_card_stars(data, game, &state.protected_ids, si, 1, false, None, rng); }
                AutoReceiver::Invoked(o, j) => { damage_invoked_stars(data, game, &state.protected_ids, o, j, 1, rng); }
            }
            let reflect_src = if let AutoReceiver::Slot(si) = src { Some(ReflectSource { index: si, reflecting: false }) } else { None };
            damage_card_stars(data, game, &state.protected_ids, index, 2, false, reflect_src, rng);
            Ok(ResolveOutcome::Done)
        }
        "flame-alchemy" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let src = find_owned_receiver(game, pid, &src_id_str, false)
                .or_else(|| find_owned_receiver(game, pid, "68", false))
                .ok_or_else(|| "Roy ya no está en tu equipo.".to_string())?;
            let reflect_src = if let AutoReceiver::Slot(si) = src { Some(ReflectSource { index: si, reflecting: false }) } else { None };
            let died = damage_card_stars(data, game, &state.protected_ids, index, 2, false, reflect_src, rng);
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
            let src = find_source_receiver(game, pid, &src_id_str, true).or_else(|| find_source_receiver(game, pid, "mal-191215", true))
                .ok_or_else(|| "Odokawa ya no está en tu equipo.".to_string())?;
            if matches!(src, AutoReceiver::Slot(si) if si == index) {
                return Err("Elige otra carta aliada, no a Odokawa.".to_string());
            }
            if result.winner != Some(pid) || result.destroyed || result.moved_from.is_some() || result.invoked || result.stolen_makima {
                return Err("Elige una carta aliada viva que ocupe hueco.".to_string());
            }
            let euros = tparam(data, targeting, "euros", 10);
            if crate::state::saldo_before(game, pid, game.results.len()) < euros {
                return Err("Odokawa: necesitas más euros para hacer el viaje.".to_string());
            }
            recv_mark_used_once(game, src, "odokawa-discard");
            game.results[index].moved_from = Some(pid);
            game.results[index].slot_freed = true;
            move_card_result(&mut game.results[index], pid);
            damage_card_stars(data, game, &state.protected_ids, index, 999, true, None, rng);
            game.results[index].invoked = true;
            match src {
                AutoReceiver::Slot(si) => {
                    game.results[si].moved_from = Some(pid);
                    game.results[si].slot_freed = true;
                    move_card_result(&mut game.results[si], pid);
                    damage_card_stars(data, game, &state.protected_ids, si, 999, true, None, rng);
                    game.results[si].invoked = true;
                }
                AutoReceiver::Invoked(o, j) => {
                    destroy_invoked(data, game, o, j, None, rng);
                }
            }
            game.money_bonus[pid] -= euros;
            Ok(ResolveOutcome::Done)
        }
        "final-flash" => {
            if is_marco(data, &entry) {
                return Err("Es Marco: nunca pierde estrellas.".to_string());
            }
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "913", false))
                .ok_or_else(|| "Vegeta ya no está en tu equipo.".to_string())?;
            recv_mark_used_once(game, src, "final-flash");
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "targetDamage", 2), false, reflect_of_receiver(Some(src)), rng);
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
                damage_card_stars(data, game, &state.protected_ids, idx, splash_dmg, false, reflect_of_receiver(Some(src)), rng);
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
            let src = find_source_receiver(game, pid, &src_id_str, false).or_else(|| find_source_receiver(game, pid, "170266", false));
            if let Some(s) = src {
                recv_mark_used_once(game, s, "pochita-bite");
            }
            damage_card_stars(data, game, &state.protected_ids, index, tparam(data, targeting, "damage", 1), false, reflect_of_receiver(src), rng);
            Ok(ResolveOutcome::Done)
        }
        "copy-ability" => {
            let source_ability = ability_for(data, &entry, None).ok_or_else(|| "Sin habilidad que copiar.".to_string())?;
            if find_source_receiver(game, pid, "85", false).is_none() {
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
            if from_pid == pid {
                return Err("Shigeo solo puede mover cartas enemigas.".to_string());
            }
            if ochako_blocks_move(data, game, pid, from_pid) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
            let shigeo_id = if src_id_str.is_empty() { "pending-shigeo" } else { src_id_str.as_str() };
            let Some(src) = find_owned_receiver(game, pid, shigeo_id, true) else {
                return Err("Shigeo ya no está en tu equipo.".to_string());
            };
            let src_stars = match src {
                AutoReceiver::Slot(si) => stars_now(data, game, si, pid),
                AutoReceiver::Invoked(o, i) => invoked_stars_now(data, game, &game.invoked[o][i], pid),
            };
            let mut rc = result.clone();
            let now = card_stars(data, game, &entry, from_pid, &mut rc);
            if now >= src_stars {
                return Err("Shigeo solo puede elegir enemigos con menos estrellas que él.".to_string());
            }
            recv_mark_used_once(game, src, "move-up-to-3-stars");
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
            if ochako_blocks_move(data, game, pid, from_pid) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
            game.results[index].moved_from = Some(from_pid);
            game.results[index].slot_freed = true;
            record_slot_loss(state, game, from_pid, pid, &entry, index as i64 + 1, &targeting.label);
            move_card_result(&mut game.results[index], pid);
            Ok(ResolveOutcome::Done)
        }
        "gaara-sand" => {
            let Some(src) = find_owned_receiver(game, pid, &src_id_str, true) else {
                return Err("Gaara ya no está en tu equipo.".to_string());
            };
            let dmg = tparam(data, targeting, "damage", 2).max(0);
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            let died = damage_card_stars(data, game, &state.protected_ids, index, dmg, false, None, rng);
            recv_set_shield(game, src, true);
            log_hist2(state, game, HistoryEntry {
                typ: "gaara-sand".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "loid-steal" => {
            let Some(src) = find_owned_receiver(game, pid, &src_id_str, true) else {
                return Err("Loid ya no está en tu equipo.".to_string());
            };
            let min_stars = tparam(data, targeting, "targetStars", 1);
            let before = stars_now(data, game, index, owner);
            if before <= min_stars {
                return Err("Operación Strix: esa carta ya tiene 1★ o menos.".to_string());
            }
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            damage_card_stars(data, game, &state.protected_ids, index, before - min_stars, false, None, rng);
            let after = if game.results[index].destroyed { 0 } else { stars_now(data, game, index, owner) };
            let gained = (before - after).max(0);
            if gained > 0 {
                let se = entry_of_receiver(game, src);
                recv_add_stars(data, game, &se, pid, src, gained);
            }
            log_hist2(state, game, HistoryEntry {
                typ: "loid-steal".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), from: Some(before), to: Some(after), amount: Some(gained), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "minato-rasengan" => {
            let Some(src) = find_owned_receiver(game, pid, &src_id_str, true) else {
                return Err("Minato ya no está en tu equipo.".to_string());
            };
            let dmg = tparam(data, targeting, "damage", 2).max(0);
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            let died = damage_card_stars(data, game, &state.protected_ids, index, dmg, false, None, rng);
            if died {
                let bonus = tparam(data, targeting, "bonus", 1);
                let se = entry_of_receiver(game, src);
                recv_add_stars(data, game, &se, pid, src, bonus);
            }
            log_hist2(state, game, HistoryEntry {
                typ: "minato-rasengan".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "aizen-hypnosis" => {
            let Some(src) = find_owned_receiver(game, pid, &src_id_str, true) else {
                return Err("Aizen ya no está en tu equipo.".to_string());
            };
            let manual = ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if !manual { return Err("Esa carta no tiene habilidad manual.".to_string()); }
            if game.results[index].flags.contains_key("abilityDisabled") || slot_ability_blocked(game, &game.results[index]) {
                return Err("Esa carta ya no tiene su habilidad disponible.".to_string());
            }
            game.results[index].flags.insert("abilityDisabled".to_string(), 1);
            recv_mark_used_once(game, src, "aizen-hypnosis");
            log_hist2(state, game, HistoryEntry {
                typ: "aizen-hypnosis".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
                effect: Some(effect.clone()), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "ging-bless" => {
            let Some(src) = find_owned_receiver(game, pid, &src_id_str, true) else {
                return Err("Ging ya no está en tu equipo.".to_string());
            };
            if result.destroyed {
                return Err("Esa carta aliada no está viva.".to_string());
            }
            if matches!(src, AutoReceiver::Slot(si) if si == index) || entry.id_string() == src_id_str {
                return Err("Ging no puede darse la estrella a sí mismo.".to_string());
            }
            let bonus = tparam(data, targeting, "bonus", 1);
            let mut r = game.results[index].clone();
            add_card_stars(data, game, &entry, pid, &mut r, bonus);
            game.results[index] = r;
            recv_mark_used_once(game, src, "ging-bless");
            log_hist2(state, game, HistoryEntry {
                typ: "ging-bless".to_string(), pid: Some(pid), target_pid: Some(pid), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
                effect: Some(effect.clone()), amount: Some(bonus), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "perona-hollow" => {
            let min_stars = tparam(data, targeting, "targetStars", 1);
            let count = tparam(data, targeting, "count", 2).max(1);
            if targeting.picks.contains(&index) {
                return Err("Elige otra carta enemiga distinta.".to_string());
            }
            let before = stars_now(data, game, index, owner);
            if before <= min_stars {
                return Err("Negative Hollows: esa carta ya está a 1★.".to_string());
            }
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            damage_card_stars(data, game, &state.protected_ids, index, before - min_stars, false, None, rng);
            targeting.picks.push(index);
            log_hist2(state, game, HistoryEntry {
                typ: "perona-hollow".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), amount: Some(before - min_stars), ..Default::default()
            });
            if targeting.picks.len() as i64 >= count {
                return Ok(ResolveOutcome::Done);
            }
            let more_slot = game.results.iter().enumerate().any(|(i, r)| {
                r.winner == Some(owner) && !r.destroyed && !targeting.picks.contains(&i)
                    && game.openings.get(i).map(|o| !is_untargetable(data, o, r)).unwrap_or(false)
                    && stars_now(data, game, i, owner) > min_stars
            });
            let more_inv = game.invoked[owner].iter().enumerate().any(|(j, inv)| {
                let key = usize::MAX - j;
                !inv.destroyed && !targeting.picks.contains(&key)
                    && !is_untargetable(data, &inv.card, &RoundResult::default())
                    && invoked_stars_now(data, game, inv, owner) > min_stars
            });
            Ok(if more_slot || more_inv { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done })
        }
        "meruem-execute" => {
            let want = tparam(data, targeting, "targetStars", 1);
            let now = {
                let mut rc = result.clone();
                card_stars(data, game, &entry, owner, &mut rc)
            };
            if now != want {
                return Err(format!("Rey de las hormigas: solo contra cartas de exactamente {want}★."));
            }
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            let died = damage_card_stars(data, game, &state.protected_ids, index, 999, false, None, rng);
            let mut roll = 0i64;
            let mut sides = 0i64;
            if died {
                sides = tparam(data, targeting, "sides", 6).max(2);
                roll = 1 + (rng() * sides as f64).floor() as i64;
                let mer_id = if src_id_str.is_empty() { "23277".to_string() } else { src_id_str.clone() };
                if let Some(src) = find_owned_receiver(game, pid, &mer_id, true) {
                    let mer = entry_of_receiver(game, src);
                    recv_add_stars(data, game, &mer, pid, src, roll);
                }
            }
            log_hist2(state, game, HistoryEntry {
                typ: "meruem-execute".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), destroyed: died, roll: if died { Some(roll) } else { None }, sides: if died { Some(sides) } else { None }, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "mihawk-slash" => {
            let dmg = tparam(data, targeting, "damage", 0).max(0);
            let target_name = entry.name.clone();
            let target_anime = entry.anime.clone();
            let died = damage_card_stars(data, game, &state.protected_ids, index, dmg, false, None, rng);
            log_hist2(state, game, HistoryEntry {
                typ: "mihawk-slash".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.clone()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "cost-tax-enemy" => {
            let manual = ability_for(data, &entry, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if !manual {
                return Err("Esa carta no tiene habilidad manual.".to_string());
            }
            let tax = tparam(data, targeting, "tax", 1).max(1);
            game.results[index].mana_tax += tax;
            log_hist2(state, game, HistoryEntry {
                typ: "cost-tax".to_string(), pid: Some(pid), target_pid: Some(owner), round: index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
                effect: Some(effect.clone()), amount: Some(tax), ..Default::default()
            });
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

fn asuka_final_bonus(data: &GameData, game: &Game, pid: usize) -> i64 {
    let mut bonus = 0i64;
    for (i, r) in game.results.iter().enumerate() {
        if r.winner != Some(pid) || r.destroyed { continue; }
        let Some(entry) = game.openings.get(i) else { continue; };
        let is_asuka = has_effect(data, entry, "asuka-rich") || r.copied_passive.as_deref() == Some("asuka-rich");
        if !is_asuka { continue; }
        let price = r.price.unwrap_or(0);
        let strictly = game.results.iter().enumerate().all(|(j, other)| {
            j == i || other.winner.is_none() || other.destroyed || other.price.unwrap_or(0) < price
        });
        if strictly {
            bonus += asuka_effect_points(data, entry, r);
        }
    }
    bonus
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
    total + asuka_final_bonus(data, game, pid)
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
    trace_log(state, format!("[FIN DE RONDA {}] estados (veneno/quemadura)", round));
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
                trace_log(state, format!("[VENENO] curado de {} por Medico de a bordo", name));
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
                trace_log(state, format!("[VENENO] curado de {} (invocada) por Medico de a bordo", card.name));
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
            trace_log(state, format!("[VENENO] R{} {} J{}: {}* antes del tick", round, entry.name, owner + 1, stars_before_poison));
            if stars_before_poison <= 1 {
                trace_log(state, format!("[VENENO] {} termina: ya esta a 1*", entry.name));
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
            trace_log(state, format!("[VENENO] {} -{}* ({} -> {}){}", entry.name, loss, stars_before_poison, stars_after, if loss == 0 { " [Marco: no pierde]" } else { "" }));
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
            trace_log(state, format!("[VENENO] {} -{}* ({} -> {}) (invocada)", inv.card.name, loss, stars_now_inv, stars_after));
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
                } else {
                    let mut r = game.results[i].clone();
                    add_card_stars(data, game, &entry, owner, &mut r, -1);
                    game.results[i] = r;
                    loss = 1;
                }
            }
            let remaining = game.results[i].burn_turns;
            trace_log(state, format!("[QUEMADURA] {} J{} {}* -{}* destruida:{} rondas restantes:{}{}", entry.name, owner + 1, stars_now_v, loss, destroyed, remaining, if is_marco(data, &entry) { " [Marco: no pierde]" } else { "" }));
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
            trace_log(state, format!("[QUEMADURA] {} (invocada) {}* -{}* destruida:{} rondas restantes:{}{}", inv.card.name, stars_now_inv, loss, destroyed, remaining, if is_marco(data, &inv.card) { " [Marco: no pierde]" } else { "" }));
            log_hist2(state, game, HistoryEntry {
                typ: "burn-tick".to_string(), pid: Some(owner), target_pid: Some(owner), round,
                name: Some(inv.card.name.clone()), anime: Some(inv.card.anime.clone()),
                amount: Some(loss), count: Some(remaining as i64), destroyed, ..Default::default()
            });
        }
    }
    if game.planet_destroyed {
        let occupied = |p: usize| crate::state::slot_items_before(game, p, game.results.len());
        let candidates: Vec<usize> = (0..2usize)
            .filter(|&p| crate::state::max_items_for(game, p) > 0 && crate::state::max_items_for(game, p) > occupied(p))
            .collect();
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
            let mut counts: Vec<(String, i64)> = Vec::new();
            for (i, r) in game.results.iter().enumerate() {
                if r.winner != Some(pid) || r.destroyed { continue; }
                if let Some(o) = game.openings.get(i) {
                    if o.anime.is_empty() { continue; }
                    match counts.iter_mut().find(|(a, _)| *a == o.anime) {
                        Some((_, c)) => *c += 1,
                        None => counts.push((o.anime.clone(), 1)),
                    }
                }
            }
            for inv in &game.invoked[pid] {
                if inv.destroyed || inv.card.anime.is_empty() { continue; }
                match counts.iter_mut().find(|(a, _)| *a == inv.card.anime) {
                    Some((_, c)) => *c += 1,
                    None => counts.push((inv.card.anime.clone(), 1)),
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
    targeting: &mut Targeting,
    invoked_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ResolveOutcome, String> {
    let pid = targeting.pid;
    let effect = targeting.effect.as_str();
    if !effect_targets_invoked(effect) {
        return Err("Esta habilidad no se lanza sobre invocadas.".to_string());
    }
    let is_revive = matches!(effect, "revive-own-destroyed" | "alluka-trade-revive" | "clean-one-destroyed");
    let owner = if is_revive || effect == "ging-bless" { pid } else { 1 - pid };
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
    let stars_now = if petrified_active_invoked(game, &entry) { 1 } else { card_stars(data, game, &entry.card, owner, &mut pseudo) };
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
            let Some(src) = find_source_receiver(game, pid, &src_key, false) else {
                return Err("Nobara ya no está en tu equipo.".to_string());
            };
            if receiver_destroyed(game, src) {
                return Err("Nobara ya no está en tu equipo.".to_string());
            }
            recv_mark_used_once(game, src, "nobara-sting");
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
            log_hist2(state, game, HistoryEntry {
                typ: "bakugou-dice".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(roll), sides: Some(sides), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "burn-one" | "poison-one" | "poison-strike" | "fire-strike" => {
            if state.protected_ids.get(owner).map(|v| v.contains(&entry.card.id_string())).unwrap_or(false) || entry.shield {
                absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng);
                return Ok(ResolveOutcome::Done);
            }
            if effect == "burn-one" {
                game.invoked[owner][invoked_index].burn_turns = 3;
                trace_log(state, format!("[QUEMADURA] aplicada a {} (J{}, invocada) [{}]", entry.card.name, owner + 1, targeting.label));
                log_hist2(state, game, HistoryEntry {
                    typ: "burned".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                    label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()), ..Default::default()
                });
            } else if effect == "poison-one" {
                game.invoked[owner][invoked_index].poisoned = true;
                trace_log(state, format!("[VENENO] aplicado a {} (J{}, invocada) [{}]", entry.card.name, owner + 1, targeting.label));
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
                    trace_log(state, format!("[{}] aplicado a {} (J{}, invocada) [{}]", if effect == "poison-strike" { "VENENO" } else { "QUEMADURA" }, entry.card.name, owner + 1, targeting.label));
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
            let src = find_source_receiver(game, pid, &src_key, false)
                .or_else(|| find_source_receiver(game, pid, "90107", false))
                .ok_or_else(|| "Kusuo ya no está en tu equipo.".to_string())?;
            let holder_stars = receiver_stars(data, game, src, pid);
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
            let src = find_owned_receiver(game, pid, &src_key, false)
                .or_else(|| find_owned_receiver(game, pid, default_id, false))
                .ok_or_else(|| "La carta que usa la habilidad ya no está en tu equipo.".to_string())?;
            if effect == "demon-hunt" {
                match src {
                    AutoReceiver::Slot(si) => { damage_card_stars(data, game, &state.protected_ids, si, 1, false, None, rng); }
                    AutoReceiver::Invoked(o, j) => { damage_invoked_stars(data, game, &state.protected_ids, o, j, 1, rng); }
                }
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
            let src = find_source_receiver(game, pid, &src_key, false).or_else(|| find_source_receiver(game, pid, "mal-4318", false));
            let dmg = tp("damage", 2).max(0);
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            if let Some(s) = src {
                recv_mark_used_once(game, s, "rival-damage");
            }
            Ok(ResolveOutcome::Done)
        }
        "giyuu-water" => {
            let dmg = tp("damage", 3).max(0);
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            for r in game.results.iter_mut() { r.burn_turns = 0; }
            for list in game.invoked.iter_mut() {
                for inv in list.iter_mut() { inv.burn_turns = 0; }
            }
            Ok(ResolveOutcome::Done)
        }
        "switch-team-enemy" => {
            if ochako_blocks_move(data, game, pid, owner) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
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
        "steal-up-to-3-stars" => {
            if ochako_blocks_move(data, game, pid, owner) {
                return Err("Ochako impide que muevas sus cartas.".to_string());
            }
            let max_stars = tp("maxStars", 3);
            if catalog_base_stars(data, &entry.card).map(|b| b > max_stars).unwrap_or(true) {
                return Err(format!("{} tiene {}★: solo puedes robar cartas de {}★ o menos.", entry.card.name, stars_now, max_stars));
            }
            if state.protected_ids[owner].contains(&entry.card.id_string()) || pseudo.protected || is_immortal(data, &entry.card, &pseudo) {
                return Err(format!("{} está protegida y no se puede robar.", entry.card.name));
            }
            let moved = game.invoked[owner].remove(invoked_index);
            game.invoked[pid].push(moved);
            Ok(ResolveOutcome::Done)
        }
        "mihawk-slash" => {
            let dmg = tp("damage", 0).max(0);
            let died = damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            log_hist2(state, game, HistoryEntry {
                typ: "mihawk-slash".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "meruem-execute" => {
            let want = tp("targetStars", 1);
            if stars_now != want {
                return Err(format!("Rey de las hormigas: solo contra cartas de exactamente {want}★."));
            }
            if absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng) {
                return Ok(ResolveOutcome::Done);
            }
            let died = destroy_invoked(data, game, owner, invoked_index, Some(stars_now), rng);
            let mut roll = 0i64;
            let mut sides = 0i64;
            if died {
                sides = tp("sides", 6).max(2);
                roll = 1 + (rng() * sides as f64).floor() as i64;
                let mer_id = targeting.source_id.clone().unwrap_or_else(|| "23277".to_string());
                if let Some(src) = find_owned_receiver(game, pid, &mer_id, true) {
                    let mer = entry_of_receiver(game, src);
                    recv_add_stars(data, game, &mer, pid, src, roll);
                }
            }
            log_hist2(state, game, HistoryEntry {
                typ: "meruem-execute".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), destroyed: died, roll: if died { Some(roll) } else { None }, sides: if died { Some(sides) } else { None }, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "gaara-sand" => {
            let src_key = targeting.source_id.clone().unwrap_or_default();
            let Some(src) = find_owned_receiver(game, pid, &src_key, true) else {
                return Err("Gaara ya no está en tu equipo.".to_string());
            };
            let dmg = tp("damage", 2).max(0);
            let target_name = entry.card.name.clone();
            let target_anime = entry.card.anime.clone();
            let died = damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            recv_set_shield(game, src, true);
            log_hist2(state, game, HistoryEntry {
                typ: "gaara-sand".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.to_string()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "loid-steal" => {
            let src_key = targeting.source_id.clone().unwrap_or_default();
            let Some(src) = find_owned_receiver(game, pid, &src_key, true) else {
                return Err("Loid ya no está en tu equipo.".to_string());
            };
            let min_stars = tp("targetStars", 1);
            let before = stars_now;
            if before <= min_stars {
                return Err("Operación Strix: esa carta ya tiene 1★ o menos.".to_string());
            }
            let target_name = entry.card.name.clone();
            let target_anime = entry.card.anime.clone();
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, before - min_stars, rng);
            let after = if game.invoked[owner][invoked_index].destroyed { 0 } else { invoked_stars_now(data, game, &game.invoked[owner][invoked_index], owner) };
            let gained = (before - after).max(0);
            if gained > 0 {
                let se = entry_of_receiver(game, src);
                recv_add_stars(data, game, &se, pid, src, gained);
            }
            log_hist2(state, game, HistoryEntry {
                typ: "loid-steal".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.to_string()), from: Some(before), to: Some(after), amount: Some(gained), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "minato-rasengan" => {
            let src_key = targeting.source_id.clone().unwrap_or_default();
            let Some(src) = find_owned_receiver(game, pid, &src_key, true) else {
                return Err("Minato ya no está en tu equipo.".to_string());
            };
            let dmg = tp("damage", 2).max(0);
            let target_name = entry.card.name.clone();
            let target_anime = entry.card.anime.clone();
            let died = damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, dmg, rng);
            if died {
                let bonus = tp("bonus", 1);
                let se = entry_of_receiver(game, src);
                recv_add_stars(data, game, &se, pid, src, bonus);
            }
            log_hist2(state, game, HistoryEntry {
                typ: "minato-rasengan".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.to_string()), amount: Some(dmg), destroyed: died, ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "aizen-hypnosis" => {
            let src_key = targeting.source_id.clone().unwrap_or_default();
            let Some(src) = find_owned_receiver(game, pid, &src_key, true) else {
                return Err("Aizen ya no está en tu equipo.".to_string());
            };
            let manual = ability_for(data, &entry.card, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if !manual { return Err("Esa carta no tiene habilidad manual.".to_string()); }
            if entry.flags.contains_key("abilityDisabled") || invoked_ability_blocked(game, &entry) {
                return Err("Esa carta ya no tiene su habilidad disponible.".to_string());
            }
            if absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng) {
                return Ok(ResolveOutcome::Done);
            }
            game.invoked[owner][invoked_index].flags.insert("abilityDisabled".to_string(), 1);
            recv_mark_used_once(game, src, "aizen-hypnosis");
            log_hist2(state, game, HistoryEntry {
                typ: "aizen-hypnosis".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "ging-bless" => {
            let src_key = targeting.source_id.clone().unwrap_or_default();
            let Some(src) = find_owned_receiver(game, pid, &src_key, true) else {
                return Err("Ging ya no está en tu equipo.".to_string());
            };
            if entry.destroyed {
                return Err("Esa carta aliada no está viva.".to_string());
            }
            if matches!(src, AutoReceiver::Invoked(o, x) if o == pid && x == invoked_index) || entry.card.id_string() == src_key {
                return Err("Ging no puede darse la estrella a sí mismo.".to_string());
            }
            let bonus = tp("bonus", 1);
            let trg = AutoReceiver::Invoked(pid, invoked_index);
            recv_add_stars(data, game, &entry.card, pid, trg, bonus);
            recv_mark_used_once(game, src, "ging-bless");
            log_hist2(state, game, HistoryEntry {
                typ: "ging-bless".to_string(), pid: Some(pid), target_pid: Some(pid), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(bonus), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "minus-two-enemies" => {
            let damage = targeting.params.get("damage").copied().unwrap_or_else(|| param_default(data, effect, "damage", 1));
            let count = targeting.params.get("count").copied().unwrap_or_else(|| param_default(data, effect, "count", 2));
            let gain = targeting.params.get("gain").copied().unwrap_or_else(|| param_default(data, effect, "gain", 1));
            if !targeting.params.contains_key("__doflaGain") {
                targeting.params.insert("__doflaGain".to_string(), 1);
                if gain != 0 {
                    let src_id = targeting.source_id.clone().unwrap_or_default();
                    if let Some(src) = find_owned_receiver(game, pid, &src_id, true) {
                        let se = entry_of_receiver(game, src);
                        recv_add_stars(data, game, &se, pid, src, gain);
                        log_hist2(state, game, HistoryEntry { typ: "dofla-gain".to_string(), pid: Some(pid), round: game.index as i64 + 1, label: Some(targeting.label.clone()), name: Some(se.name.clone()), anime: Some(se.anime.clone()), effect: Some(effect.to_string()), amount: Some(gain), ..Default::default() });
                    }
                }
            }
            let died = damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, damage, rng);
            log_hist2(state, game, HistoryEntry {
                typ: "minus-enemy".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(damage), destroyed: died, ..Default::default()
            });
            let remaining = if targeting.remaining > 0 { targeting.remaining } else { count };
            if remaining > 1 {
                targeting.remaining = remaining - 1;
                let rival_alive = game.results.iter().any(|r| r.winner == Some(owner) && !r.destroyed)
                    || game.invoked[owner].iter().any(|inv| !inv.destroyed);
                return Ok(if rival_alive { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done });
            }
            Ok(ResolveOutcome::Done)
        }
        "perona-hollow" => {
            let key = usize::MAX - invoked_index;
            if targeting.picks.contains(&key) {
                return Err("Elige otra carta enemiga distinta.".to_string());
            }
            let min_stars = targeting.params.get("targetStars").copied().unwrap_or_else(|| param_default(data, effect, "targetStars", 1));
            let count = targeting.params.get("count").copied().unwrap_or_else(|| param_default(data, effect, "count", 2)).max(1);
            if stars_now <= min_stars {
                return Err("Negative Hollows: esa carta ya está a 1★.".to_string());
            }
            let target_name = entry.card.name.clone();
            let target_anime = entry.card.anime.clone();
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, stars_now - min_stars, rng);
            targeting.picks.push(key);
            log_hist2(state, game, HistoryEntry {
                typ: "perona-hollow".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(target_name), anime: Some(target_anime),
                effect: Some(effect.to_string()), amount: Some(stars_now - min_stars), ..Default::default()
            });
            if targeting.picks.len() as i64 >= count {
                return Ok(ResolveOutcome::Done);
            }
            let more_slot = game.results.iter().enumerate().any(|(i, r)| {
                if r.winner != Some(owner) || r.destroyed || targeting.picks.contains(&i) { return false; }
                let Some(o) = game.openings.get(i) else { return false; };
                if is_untargetable(data, o, r) { return false; }
                let mut rc = r.clone();
                card_stars(data, game, o, owner, &mut rc) > min_stars
            });
            let more_inv = game.invoked[owner].iter().enumerate().any(|(j, inv)| {
                let k = usize::MAX - j;
                !inv.destroyed && !targeting.picks.contains(&k)
                    && !is_untargetable(data, &inv.card, &RoundResult::default())
                    && invoked_stars_now(data, game, inv, owner) > min_stars
            });
            Ok(if more_slot || more_inv { ResolveOutcome::KeepTargeting } else { ResolveOutcome::Done })
        }
        "hancock-stone" => {
            if entry.card.gender != "Male" { return Err("Solo funciona con hombres.".to_string()); }
            if is_marco(data, &entry.card) { return Err("Es Marco: nunca pierde estrellas.".to_string()); }
            let key = targeting.source_id.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "16342".to_string());
            let Some(src) = find_owned_receiver(game, pid, &key, true) else {
                return Err("Hancock ya no esta en tu equipo.".to_string());
            };
            if stars_now <= 1 { return Err("Ya tiene menos o igual estrellas que el objetivo.".to_string()); }
            if absorb_invoked_hit(data, game, &state.protected_ids, owner, invoked_index, rng) {
                recv_mark_used_once(game, src, "hancock-stone");
                return Ok(ResolveOutcome::Done);
            }
            let lost = stars_now - 1;
            damage_invoked_stars(data, game, &state.protected_ids, owner, invoked_index, lost, rng);
            if !game.invoked[owner][invoked_index].destroyed {
                game.petrified_invoked.push((entry.card.id_string(), key.clone(), lost));
                trace_log(state, format!("[PETRIFICADO] aplicado a {} (J{}, invocada): queda a 1* hasta eliminar al emisor", entry.card.name, owner + 1));
            }
            recv_mark_used_once(game, src, "hancock-stone");
            log_hist2(state, game, HistoryEntry {
                typ: "hancock-stone".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(stars_now), to: Some(1), ..Default::default()
            });
            Ok(ResolveOutcome::Done)
        }
        "cost-tax-enemy" => {
            let manual = ability_for(data, &entry.card, None).map(|a| MANUAL_EFFECTS.contains(&a.effect.as_str())).unwrap_or(false);
            if !manual {
                return Err("Esa carta no tiene habilidad manual.".to_string());
            }
            let tax = tp("tax", 1).max(1);
            *game.invoked[owner][invoked_index].flags.entry("manaTax".to_string()).or_insert(0) += tax;
            log_hist2(state, game, HistoryEntry {
                typ: "cost-tax".to_string(), pid: Some(pid), target_pid: Some(owner), round: game.index as i64 + 1,
                label: Some(targeting.label.clone()), name: Some(entry.card.name.clone()), anime: Some(entry.card.anime.clone()),
                effect: Some(effect.to_string()), amount: Some(tax), ..Default::default()
            });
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

fn resolve_target_raw(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &mut Targeting, index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    if game.instant_winner.is_some() {
        return Err("La partida ya ha terminado.".to_string());
    }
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
    let source_before = targeting.source_id.as_deref().and_then(|sid| find_source_receiver(game, owner_pid, sid, false));
    let source_stars_before = source_before.map(|src| receiver_stars(data, game, src, owner_pid));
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
                "kuma-vanish" => if destroyed_after { let mut e = base("delete"); e.target_pid = winner_before; Some(e) } else { None }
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
                    let after_src = source_before.map(|src| receiver_stars(data, game, src, owner_pid));
                    e.amount = match (after_src, source_stars_before) {
                        (Some(a), Some(b)) => Some(a - b),
                        _ => None,
                    };
                    Some(e)
                }
                "karma-sting" => { let mut e = base("karma-sting"); e.target_pid = winner_before; e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)); e.destroyed = destroyed_after; Some(e) }
                "renji-roar" => { let mut e = base("renji-roar"); e.target_pid = winner_before; e.gain = Some(tparam(data, targeting, "gain", 1)); e.amount = Some(stars_before.unwrap_or(0) - stars_after.unwrap_or(0)); e.destroyed = destroyed_after; Some(e) }
                "buu-cookie" => {
                    let mut e = base("buu-cookie");
                    e.target_pid = winner_before;
                    e.target_amount = stars_after;
                    let after_src = source_before.map(|src| receiver_stars(data, game, src, owner_pid));
                    e.amount = match (source_stars_before, after_src) {
                        (Some(b), Some(a)) => Some(b - a),
                        _ => None,
                    };
                    Some(e)
                }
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
                "giyuu-water" => { let mut e = base("giyuu-water"); e.target_pid = winner_before; e.amount = Some(tparam(data, targeting, "damage", 3)); e.destroyed = destroyed_after; Some(e) }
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

fn resolve_invoked_target_mut_raw(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &mut Targeting, invoked_index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    if game.instant_winner.is_some() {
        return Err("La partida ya ha terminado.".to_string());
    }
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
                "giyuu-water" => {
                    let mut e = base("giyuu-water");
                    e.amount = Some(tparam(data, targeting, "damage", 3));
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

pub fn resolve_invoked_target(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &Targeting, invoked_index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    let mut owned = targeting.clone();
    resolve_invoked_target_mut(data, game, state, &mut owned, invoked_index, rng)
}


pub fn activate_manual_ability(
    data: &GameData,
    game: &mut Game,
    state: &mut AbilityState,
    pid: usize,
    pending_index: usize,
    rng: &mut dyn FnMut() -> f64,
) -> Result<ActivationOutcome, String> {
    let pend = state.pending.get(pid).and_then(|l| l.get(pending_index)).map(|p| format!("{} [{}/{}] coste:{}", p.label, p.id, p.effect, p.mana.unwrap_or(0)));
    let before = trace_snapshot(data, game, state);
    let action = format!("R{} J{} PULSA habilidad {}", game.index + 1, pid + 1, pend.unwrap_or_else(|| format!("#{} (sin pendiente)", pending_index)));
    let game_before = game.clone();
    let state_before = state.clone();
    let res = activate_manual_ability_raw(data, game, state, pid, pending_index, rng);
    if res.is_err() {
        *game = game_before;
        *state = state_before;
    }
    let after = trace_snapshot(data, game, state);
    let result = match &res {
        Ok(ActivationOutcome::Direct) => "OK (directa)".to_string(),
        Ok(ActivationOutcome::NeedsTargeting(t)) => format!("PIDE OBJETIVO {} rest={} picks={:?}", t.effect, t.remaining, t.picks),
        Err(e) => format!("ERROR: {e}"),
    };
    trace_emit(state, &action, &result, &before, &after);
    res
}

pub fn resolve_target(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &mut Targeting, index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    let label = format!("R{} J{} CLICK hueco#{} ({} -> {} / {})", game.index + 1, targeting.pid + 1, index + 1,
        targeting.effect, targeting.label,
        game.openings.get(index).map(|o| o.name.clone()).unwrap_or_default());
    let before = trace_snapshot(data, game, state);
    let res = resolve_target_raw(data, game, state, targeting, index, rng);
    let after = trace_snapshot(data, game, state);
    let result = match &res {
        Ok(ResolveOutcome::Done) => "OK".to_string(),
        Ok(ResolveOutcome::KeepTargeting) => format!("PIDE OTRO OBJETIVO rest={} picks={:?}", targeting.remaining, targeting.picks),
        Err(e) => format!("ERROR: {e}"),
    };
    trace_emit(state, &label, &result, &before, &after);
    res
}

pub fn resolve_invoked_target_mut(data: &GameData, game: &mut Game, state: &mut AbilityState, targeting: &mut Targeting, invoked_index: usize, rng: &mut dyn FnMut() -> f64) -> Result<ResolveOutcome, String> {
    let label = format!("R{} J{} CLICK invocada#{} ({} -> {})", game.index + 1, targeting.pid + 1, invoked_index + 1,
        targeting.effect, targeting.label);
    let before = trace_snapshot(data, game, state);
    let res = resolve_invoked_target_mut_raw(data, game, state, targeting, invoked_index, rng);
    let after = trace_snapshot(data, game, state);
    let result = match &res {
        Ok(ResolveOutcome::Done) => "OK".to_string(),
        Ok(ResolveOutcome::KeepTargeting) => format!("PIDE OTRO OBJETIVO rest={} picks={:?}", targeting.remaining, targeting.picks),
        Err(e) => format!("ERROR: {e}"),
    };
    trace_emit(state, &label, &result, &before, &after);
    res
}

pub fn resolve_blind_round(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
    let bids = game.bids.get(game.index).cloned().unwrap_or([0, 0]);
    let action = format!("R{} RESOLVER PUJA (J1 puja={} / J2 puja={})", game.index + 1, bids[0], bids[1]);
    let before = trace_snapshot(data, game, state);
    resolve_blind_round_raw(data, game, state, rng);
    let after = trace_snapshot(data, game, state);
    trace_emit(state, &action, "OK", &before, &after);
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
            if state.negated_manual_ids.get(pid).map(|ids| ids.contains(&id)).unwrap_or(false) {
                continue;
            }
            if state.pending[pid].iter().any(|p| p.id == id && p.effect == ab.effect) {
                continue;
            }
            let src = find_owned_receiver(game, pid, &id, true);
            let used_invoked = game.invoked[pid].iter().any(|inv| inv.card.id_string() == id && inv.flags.get(&format!("once_{}", ab.effect)).copied().unwrap_or(0) != 0);
            if ab.limit == "oncePerGame" && (game.results.iter().any(|r| has_used_once(r, &ab.effect)) || used_invoked || src.map(|r| recv_has_used_once(game, r, &ab.effect)).unwrap_or(false)) {
                continue;
            }
            if ab.limit == "oncePerRound" && src.map(|r| recv_has_used_round(game, r, &ab.effect, state.turn_round)).unwrap_or(false) {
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
fn resolve_blind_round_raw(data: &GameData, game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) {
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

fn ensure_kenpachi_coin_logged(game: &mut Game, state: &mut AbilityState, index: usize, rng: &mut dyn FnMut() -> f64) {
    if index >= game.results.len() || index >= game.openings.len() { return; }
    if game.openings[index].id_string() != id::KENPACHI { return; }
    let r = &game.results[index];
    if r.winner.is_some() || r.destroyed || r.unsold { return; }
    if game.results[index].kenpachi_coin_for.as_deref() == Some(id::KENPACHI) { return; }
    let heads = rng() < 0.5;
    game.results[index].kenpachi_coin_for = Some(id::KENPACHI.to_string());
    game.results[index].kenpachi_coin_heads = heads;
    let entry = game.openings[index].clone();
    log_hist2(state, game, HistoryEntry {
        typ: "kenpachi-coin".to_string(), round: index as i64 + 1,
        name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
        label: Some("Monstruo inmortal".to_string()),
        coin: Some(if heads { "cara" } else { "cruz" }.to_string()), heads,
        ..Default::default()
    });
}

pub fn log_initial_kenpachi_coin(game: &Game, state: &mut AbilityState) {
    let Some(r) = game.results.first() else { return; };
    if r.kenpachi_coin_for.as_deref() != Some(id::KENPACHI) { return; }
    if state.history.iter().any(|h| h.typ == "kenpachi-coin" && h.round == 1) { return; }
    if let Some(entry) = game.openings.first() {
        log_hist(state, HistoryEntry {
            typ: "kenpachi-coin".to_string(), round: 1,
            name: Some(entry.name.clone()), anime: Some(entry.anime.clone()),
            label: Some("Monstruo inmortal".to_string()),
            coin: Some(if r.kenpachi_coin_heads { "cara" } else { "cruz" }.to_string()), heads: r.kenpachi_coin_heads,
            ..Default::default()
        });
    }
}

// Cierra la fase de turno: cuando ambos han pasado, abre la siguiente puja o
// marca el final si la baraja se agota o nadie puede pujar por la siguiente.
pub fn advance_round_if_both_passed(game: &mut Game, state: &mut AbilityState, rng: &mut dyn FnMut() -> f64) -> bool {
    let idx = game.index;
    if game.results.get(idx).map(|r| !crate::state::is_resolved(r)).unwrap_or(true) {
        return false;
    }
    // goNext (app.js:6009): la victoria por las cinco quintillizas cierra la
    // partida antes de abrir la ronda siguiente.
    if refresh_quint_win(game, state).is_some() {
        game.finished = true;
        return true;
    }
    let next = idx + 1;
    let deck_end = next >= game.openings.len();
    let both_blocked = !deck_end && ![0usize, 1].iter().any(|&p| crate::state::can_player_win(game, p, next));
    if deck_end || both_blocked || crate::state::auction_over(game) {
        if !game.finished {
            game.finished = true;
            trace_log(state, format!("[FIN PARTIDA] no hay mas pujas ({}) - fase de resultados", if deck_end { "baraja agotada" } else { "ningun jugador puede pujar" }));
        }
    } else {
        game.index = next;
        state.turn_passed = [false, false];
        state.turn_active = 0;
        ensure_kenpachi_coin_logged(game, state, next, rng);
        trace_log(state, format!("[INICIO RONDA {}] siguiente puja abierta automaticamente", next + 1));
    }
    true
}

// ¿Tiene el jugador alguna habilidad manual utilizable (o descarte de Nanami)?
// Espejo de hasUsableManualForPid del JS para el auto-pasar.
pub fn has_usable_manual(data: &GameData, game: &Game, state: &AbilityState, pid: usize) -> bool {
    if game.instant_winner.is_some() {
        return false;
    }
    let has_nanami = game.results.iter().enumerate().any(|(i, r)| {
        r.winner == Some(pid) && !r.destroyed && game.openings.get(i).map(|o| o.id_string() == "133704").unwrap_or(false)
    });
    if has_nanami { return true; }
    if state.silenced[pid] { return false; }
    for pending in &state.pending[pid] {
        if !MANUAL_EFFECTS.contains(&pending.effect.as_str()) { continue; }
        if pending_source_destroyed(game, pid, &pending.id) { continue; }
        let Some(src) = find_owned_receiver(game, pid, &pending.id, false) else { continue; };
        match src {
            AutoReceiver::Slot(si) => if slot_ability_blocked(game, &game.results[si]) { continue; },
            AutoReceiver::Invoked(o, j) => if invoked_ability_blocked(game, &game.invoked[o][j]) { continue; },
        }
        let cost = pending_mana_cost(data, game, state, pid, pending);
        if !state.is_unlimited[pid] && game.mana[pid] < cost { continue; }
        if pending.limit == "oncePerGame" && recv_has_used_once(game, src, &pending.effect) { continue; }
        if pending.limit == "oncePerRound" && recv_has_used_round(game, src, &pending.effect, state.turn_round) { continue; }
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
            advance_round_if_both_passed(game, state, rng);
        }
    } else {
        state.turn_active = 1 - pid;
    }
    true
}





/// Comprueba que una partida sigue en un estado coherente. Devuelve el primer
/// problema encontrado para que un test o el fuzz puedan mostrar semilla y paso.
pub fn check_invariants(data: &GameData, game: &Game, state: &AbilityState) -> Result<(), String> {
    if data.characters.is_empty() { return Err("catalogo vacio".to_string()); }
    if game.players.len() != 2 { return Err(format!("jugadores={}, esperado 2", game.players.len())); }
    if game.openings.is_empty() { return Err("sin aperturas".to_string()); }
    if game.results.len() != game.openings.len() { return Err(format!("results={} openings={}", game.results.len(), game.openings.len())); }
    if game.bids.len() != game.openings.len() { return Err(format!("bids={} openings={}", game.bids.len(), game.openings.len())); }
    if game.index >= game.openings.len() { return Err(format!("index={} fuera de {}", game.index, game.openings.len())); }
    if game.invoked.len() != 2 { return Err(format!("invoked={}, esperado 2", game.invoked.len())); }
    if state.pending.len() != 2 { return Err(format!("pending={}, esperado 2", state.pending.len())); }
    if state.protected_ids.len() != 2 { return Err(format!("protected_ids={}, esperado 2", state.protected_ids.len())); }
    if state.turn_active > 1 { return Err(format!("turn_active={}", state.turn_active)); }
    if let Some(t) = &state.auto_targeting {
        if t.pid > 1 { return Err(format!("auto_targeting.pid={}", t.pid)); }
        if t.effect.is_empty() { return Err("auto_targeting sin efecto".to_string()); }
    }
    for pid in 0..2 {
        if game.mana[pid] < 0 { return Err(format!("mana[{}]={}", pid, game.mana[pid])); }
        if game.max_mana[pid] < 0 { return Err(format!("max_mana[{}]={}", pid, game.max_mana[pid])); }
        for (pi, p) in state.pending[pid].iter().enumerate() {
            if p.id.is_empty() { return Err(format!("pending[{}][{}] sin id", pid, pi)); }
            if !MANUAL_EFFECTS.contains(&p.effect.as_str()) {
                return Err(format!("pending[{}][{}] efecto no manual: {}", pid, pi, p.effect));
            }
        }
        for inv in &game.invoked[pid] {
            if inv.card.id_string().is_empty() { return Err(format!("invocada sin id de jugador {}", pid)); }
        }
    }
    for (i, r) in game.results.iter().enumerate() {
        if let Some(w) = r.winner { if w > 1 { return Err(format!("results[{}].winner={}", i, w)); } }
        if let Some(o) = r.destroyed_owner { if o > 1 { return Err(format!("results[{}].destroyed_owner={}", i, o)); } }
        if r.destroyed && r.winner.is_some() {
            return Err(format!("results[{}] destruida pero con ganador {:?}", i, r.winner));
        }
        if let Some(price) = r.price { if price < 0 { return Err(format!("results[{}].price={}", i, price)); } }
        if !r.destroyed && r.destroyed_owner.is_some() {
            return Err(format!("results[{}] con destroyed_owner sin destroyed", i));
        }
        if game.openings.get(i).map(|o| o.id_string().is_empty()).unwrap_or(true) {
            return Err(format!("opening[{}] sin id", i));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
