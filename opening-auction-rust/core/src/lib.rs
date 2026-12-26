//! Núcleo compartido del port en Rust de Opening Auction.
//!
//! Contiene los tipos de datos (catálogo, habilidades, keywords, estrellas
//! horneadas) cargados desde los JSON generados por `tools/convert-data.mjs`
//! a partir del juego JS actual. Las reglas puras (equivalente a `state.js`)
//! y el motor de habilidades (equivalente a `app.js`) se portan aquí por fases;
//! este esqueleto deja los tipos y la carga de datos listos.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod state;
pub mod engine;
pub mod repro;
pub mod ai;

/// Carta del catálogo. `id` es número o string tipo "mal-12345" en origen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardData {
    pub id: serde_json::Value,
    pub name: String,
    #[serde(default)]
    pub anime: String,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub favorites: i64,
    #[serde(default)]
    pub year: Option<i64>,
}

impl CardData {
    pub fn id_string(&self) -> String {
        match &self.id {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            other => other.to_string(),
        }
    }
}

/// Definición de habilidad en stock (equivalente a una entrada de ABILITIES).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityDef {
    pub effect: String,
    #[serde(default)]
    pub mana: Option<i64>,
    #[serde(default)]
    pub params: Option<serde_json::Value>,
    #[serde(default)]
    pub limit: Option<String>,
    #[serde(default)]
    pub trigger: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub desc: Option<String>,
    #[serde(default, rename = "altImage")]
    pub alt_image: Option<String>,
}

/// Plantilla del editor (equivalente a EFFECT_INFO).
#[derive(Debug, Clone, Deserialize)]
pub struct EffectInfo {
    #[serde(default)]
    pub explain: Option<String>,
    #[serde(default)]
    pub desc: Option<String>,
    #[serde(default)]
    pub params: Vec<serde_json::Value>,
    #[serde(default)]
    pub category: Option<String>,
}

/// Palabra clave por efecto (equivalente a KEYWORD_DEFAULTS).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct KeywordDef {
    #[serde(default)]
    pub trigger: Option<String>,
    #[serde(default)]
    pub limit: Option<String>,
    #[serde(default, rename = "ignoresProtection")]
    pub ignores_protection: bool,
}

/// Datos del juego cargados desde los JSON de `data/`.
#[derive(Debug, Clone)]
pub struct GameData {
    pub characters: Vec<CardData>,
    pub abilities: HashMap<String, AbilityDef>,
    pub effect_info: HashMap<String, EffectInfo>,
    pub keyword_defaults: HashMap<String, KeywordDef>,
    pub baked_stars: HashMap<String, i64>,
    pub baked_abilities: HashMap<String, AbilityDef>,
}

impl GameData {
    pub fn load() -> Self {
        let mut characters: Vec<CardData> =
            serde_json::from_str(include_str!("../../data/characters.json"))
                .expect("characters.json válido (regenerar con tools/convert-data.mjs)");
        let baked_names: HashMap<String, String> =
            serde_json::from_str(include_str!("../../data/baked_names.json"))
                .expect("baked_names.json válido");
        for (id, name) in &baked_names {
            let trimmed = name.trim();
            if trimmed.is_empty() { continue; }
            let cleaned: String = trimmed.chars().take(60).collect();
            if let Some(card) = characters.iter_mut().find(|c| c.id_string() == *id) {
                card.name = cleaned;
            }
        }
        let abilities: HashMap<String, AbilityDef> =
            serde_json::from_str(include_str!("../../data/abilities.json"))
                .expect("abilities.json válido");
        let effect_info: HashMap<String, EffectInfo> =
            serde_json::from_str(include_str!("../../data/effect_info.json"))
                .expect("effect_info.json válido");
        let keyword_defaults: HashMap<String, KeywordDef> =
            serde_json::from_str(include_str!("../../data/keyword_defaults.json"))
                .expect("keyword_defaults.json válido");
        let baked_stars: HashMap<String, i64> =
            serde_json::from_str(include_str!("../../data/baked_stars.json"))
                .expect("baked_stars.json válido");
        let baked_abilities: HashMap<String, AbilityDef> =
            serde_json::from_str(include_str!("../../data/baked_abilities.json"))
                .expect("baked_abilities.json válido");
        Self {
            characters,
            abilities,
            effect_info,
            keyword_defaults,
            baked_stars,
            baked_abilities,
        }
    }

    /// Estrellas base de una carta: manda el horneado del editor si existe.
    pub fn base_stars(&self, card_id: &str) -> Option<i64> {
        self.baked_stars.get(card_id).copied()
    }

    /// Aplica overrides del editor (estrellas, nombres y habilidades) sobre este clon de datos.
    pub fn apply_editor(
        &mut self,
        stars: &HashMap<String, i64>,
        names: &HashMap<String, String>,
        abilities: &HashMap<String, AbilityDef>,
    ) {
        for (id, s) in stars {
            self.baked_stars.insert(id.clone(), *s);
        }
        for (id, n) in names {
            if let Some(c) = self.characters.iter_mut().find(|c| c.id_string() == *id) {
                c.name = n.clone();
            }
        }
        for (id, a) in abilities {
            self.abilities.insert(id.clone(), a.clone());
            self.baked_abilities.remove(id);
        }
    }

    /// Plantilla stock de un efecto (primera habilidad con ese efecto), para overrides por efecto.
    pub fn ability_template_for_effect(&self, effect: &str) -> Option<AbilityDef> {
        self.abilities.values().find(|a| a.effect == effect).cloned()
    }
}

/// Mensajes del protocolo cliente-servidor (JSON sobre WebSocket).
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct ClientAction {
    pub kind: String,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
}

/// Código de sala corto legible (6 caracteres), generado en el servidor.
pub fn make_room_code(seed: u64) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut code = String::with_capacity(6);
    for _ in 0..6 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        code.push(ALPHABET[(x % ALPHABET.len() as u64) as usize] as char);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_editor_overrides_name_stars_and_ability() {
        let mut data = GameData::load();
        let mut stars = HashMap::new();
        stars.insert("40".to_string(), 1);
        let mut names = HashMap::new();
        names.insert("40".to_string(), "Capitán".to_string());
        let mut abilities = HashMap::new();
        if let Some(tpl) = data.ability_template_for_effect("bankai") {
            abilities.insert("40".to_string(), tpl);
        }
        data.apply_editor(&stars, &names, &abilities);
        assert_eq!(data.base_stars("40"), Some(1));
        assert_eq!(data.characters.iter().find(|c| c.id_string() == "40").unwrap().name, "Capitán");
        let ab = data.abilities.get("40").unwrap();
        assert_eq!(ab.effect, "bankai");
        assert_eq!(ab.mana, Some(1));
    }

    #[test]
    fn data_integrity() {
        let data = GameData::load();
        let ids: std::collections::HashSet<String> = data.characters.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids.len(), data.characters.len(), "IDs de personaje duplicados");
        assert!(data.characters.iter().all(|c| !c.id_string().is_empty() && !c.name.trim().is_empty()), "carta sin id o nombre");
        assert!(data.abilities.keys().all(|id| ids.contains(id)), "habilidad sin carta: {:?}", data.abilities.keys().find(|id| !ids.contains(*id)));
        assert!(data.baked_stars.keys().all(|id| ids.contains(id)), "estrellas sin carta");
        assert!(data.baked_abilities.keys().all(|id| ids.contains(id)), "habilidad horneada sin carta");
        let baked_names: HashMap<String, String> = serde_json::from_str(include_str!("../../data/baked_names.json")).unwrap();
        assert!(baked_names.keys().all(|id| ids.contains(id)), "nombre horneado sin carta");
        for effect in data.abilities.values().map(|a| &a.effect).chain(data.baked_abilities.values().map(|a| &a.effect)) {
            assert!(data.effect_info.contains_key(effect), "effect_info ausente para {effect}");
        }
        for (effect, info) in &data.effect_info {
            let cat = info.category.as_deref().unwrap_or("");
            assert!(matches!(cat, "attack" | "control" | "defense" | "summon" | "special"), "categoría inválida para {effect}: {cat:?}");
        }
        assert!(data.keyword_defaults.keys().all(|e| data.effect_info.contains_key(e)), "keyword_defaults con efecto desconocido");
    }

    #[test]
    fn data_loads() {
        let data = GameData::load();
        assert_eq!(data.characters.len(), 634);
        assert!(!data.abilities.is_empty());
        assert_eq!(data.base_stars("73935"), Some(5));
        assert_eq!(data.base_stars("mal-2455"), Some(3));
        assert_eq!(data.base_stars("mal-12300"), Some(3));
        assert_eq!(data.base_stars("mal-7453"), Some(3));
        let name = |id: &str| data.characters.iter().find(|c| c.id_string() == id).unwrap().name.clone();
        assert_eq!(name("mal-16412"), "Mark Evans");
        assert_eq!(name("127691"), "Satoru Gojo");
        assert_eq!(name("246"), "Son Goku");
        assert_eq!(name("mal-137541"), "Puck");
        assert_eq!(name("mal-141729"), "Goku Black");
        let wiz = data.characters.iter().find(|c| c.id_string() == "mal-123868").unwrap();
        let wiz_ab = crate::engine::ability_for(&data, wiz, None).unwrap();
        assert_eq!(wiz_ab.mana, Some(1), "el override horneado de Wiz baja el coste a 1");
        assert!(wiz_ab.desc.contains("Cuesta 1 ◆"), "desc: {}", wiz_ab.desc);
    }
}
