use super::*;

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
    fn kenpachi_coin_flips_and_logs_at_round_start() {
        let data = GameData::load();
        let kenpachi = card_by_id(&data, id::KENPACHI);
        let filler = card_by_id(&data, "40");
        let mut game = small_game(&data, vec![kenpachi.clone(), filler.clone()]);
        let mut state = AbilityState::new();
        let mut rng = || 0.1f64;
        ensure_kenpachi_coin_logged(&mut game, &mut state, 0, &mut rng);
        assert_eq!(game.results[0].kenpachi_coin_for.as_deref(), Some(id::KENPACHI));
        assert!(game.results[0].kenpachi_coin_heads);
        assert_eq!(win_stars_value(&data, Some(&game), &kenpachi, 0, None), 5);
        assert!(state.history.iter().any(|h| h.typ == "kenpachi-coin" && h.round == 1 && h.heads));
        let mut game2 = small_game(&data, vec![filler.clone(), kenpachi.clone()]);
        game2.results[0].winner = Some(0);
        game2.results[0].stars = Some(2);
        let mut state2 = AbilityState::new();
        let mut rng2 = || 0.9f64;
        assert!(advance_round_if_both_passed(&mut game2, &mut state2, &mut rng2));
        assert_eq!(game2.index, 1);
        assert_eq!(game2.results[1].kenpachi_coin_for.as_deref(), Some(id::KENPACHI));
        assert!(!game2.results[1].kenpachi_coin_heads);
        assert!(state2.history.iter().any(|h| h.typ == "kenpachi-coin" && h.round == 2 && !h.heads));
        let mut rng3 = || 0.9f64;
        let mut solo = create_game(&["A", "B"], 0, std::slice::from_ref(&kenpachi), &mut rng3, &GameOptions { count: Some(1), ..Default::default() }).unwrap();
        assert_eq!(solo.results[0].kenpachi_coin_for.as_deref(), Some("909"), "la moneda se lanza al crear la partida");
        let _ = &mut solo;
    }

    #[test]
    fn destroyed_entries_lists_eliminated_cards_for_owner() {
        let data = GameData::load();
        let mut game = small_game(&data, vec![card_by_id(&data, "40"), card_by_id(&data, "94")]);
        game.results[1].destroyed = true;
        game.results[1].destroyed_owner = Some(0);
        let dead = destroyed_entries(&game, 0);
        assert_eq!(dead.len(), 1);
        assert_eq!(dead[0].index, Some(1));
        assert_eq!(dead[0].opening.id_string(), "94");
        assert!(destroyed_entries(&game, 1).is_empty());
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
        assert_eq!(game.results[0].stars, Some(3));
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
        assert_eq!(stars_now(&data, &game, 1, 1), 3, "3★ + 2★ de la absorción");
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
        assert_eq!(card_stars(&data, &game2, &target, 1, &mut r), 3, "3★ + 2★ del escudo, sin daño");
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
        assert_eq!(stars_now(&data, &game, 1, 1), 3, "3★ + 2★ del bono del escudo");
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
        assert_eq!(game.openings[0].id_string(), "133699");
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
        let mut data = GameData::load();
        data.abilities.clear();
        data.baked_abilities.clear();
        let sasuke = card_by_id(&data, "13");
        let other = card_by_id(&data, "94");
        let mut game = hooks_game(&data, vec![sasuke.clone(), other.clone()]);
        game.results[0].winner = Some(0);
        game.results[1].winner = Some(1);
        let mut state = AbilityState::new();
        state.pending[0].push(pending("13", "pay5-invoke-ally", Some(0), &[("cost", 5), ("maxStars", 2)], "unlimited"));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(out, Ok(ActivationOutcome::Direct)), "sin candidatos no cobra ni invoca");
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
        assert_eq!(pts, (31, 15));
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
        assert_eq!(stars_now(&data, &game, 1, 1), 2, "2★ + 2★ de la protección");
        assert!(state.protected_ids[1].contains(&"40".to_string()), "la protección no se gasta");
        // Una carta con más estrellas que Kusuo tampoco es elegible.
        let mut t2 = tgt(0, "psychic-destroy-weaker", "90107");
        assert!(resolve_target(&data, &mut game, &mut state, &mut t2, 2, &mut rng).is_err());
        assert!(!game.results[2].destroyed);
    }

    #[test]
    fn untargetable_cannot_be_chosen() {
        let data = GameData::load();
        let unt = data.characters.iter().find(|c| is_untargetable(&data, c, &RoundResult::default())).cloned().expect("carta intocable");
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
        assert_eq!(game.invoked[1][1].stars, Some(2), "la protección absorbe y gana +2★");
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
        assert_eq!(stars, vec![2, 3, 3], "la protección absorbe y da +2★");
        assert_eq!(destroyed, vec![false, false, false]);
        assert_eq!(winners, vec![0, 1, 1]);
        assert_eq!(money, vec![0, 0]);
        let mut t2 = tgt(0, "beerus-hakai", "mal-76348");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t2, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(!game.results[2].destroyed);
        assert!(!game.results[2].shield);
        assert_eq!(stars_now(&data, &game, 2, 1), 3, "3★ + 2★ del escudo");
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
        assert_eq!(stars0, vec![2, 3, 2], "la protección absorbe y da +2★");
        assert_eq!(destroyed0, vec![false, false, false]);
        assert_eq!(winners0, vec![0, 1, 1]);
        assert_eq!(money0, vec![0, 0]);
        assert!(state.protected_ids[1].contains(&"40".to_string()), "la protección no se gasta");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        let (stars, destroyed, winners, money) = snap(&data, &game);
        assert_eq!(stars, vec![2, 3, 2]);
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
        assert!(game.results[1].petrified_by.is_some());
        assert_eq!(game.results[1].petrified_lost, 3);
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
        assert_eq!(ids, vec!["mal-4875", "62", "94"]);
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
        assert_eq!(stars, vec![2, 3], "la protección absorbe y da +2★");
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
        assert_eq!(stars, vec![2, 3]);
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
        assert_eq!(mid, vec![3, 2, 4]);
        let out2 = resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).unwrap();
        assert!(matches!(out2, ResolveOutcome::Done));
        let (stars, _d2, winners, _m2) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 3]);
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
        assert_eq!(stars, vec![2, 2, 3]);
        assert_eq!(destroyed, vec![true, true, false]);
        assert_eq!(winners, vec![-1, -1, 1]);
        assert_eq!(money, vec![-12, 0]);
        assert!(game.results[0].slot_freed);
        assert!(game.results[1].slot_freed);
        assert!(!game.results[2].slot_freed);
        assert_eq!(game.results[0].moved_from, None);
        assert_eq!(game.results[1].moved_from, None);
        assert!(game.results[0].invoked && game.results[1].invoked, "van al banquillo/invocaciones");
        assert!(!crate::state::occupies_slot(&game.results[0], 0));
        assert!(!crate::state::occupies_slot(&game.results[1], 0));
        assert_eq!(crate::state::slot_items_before(&game, 0, 3), 0, "Odokawa y su aliada liberan sus huecos");
        assert!(crate::state::can_player_win(&game, 0, 2), "puede seguir comprando huecos");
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
        assert_eq!(stars, vec![2, 2, 3]);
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
        // El reemplazo sale del catálogo (sin repetir cartas ya en la partida).
        game.index = 3;
        game.results[3].winner = Some(1);
        game.results[3].price = Some(1);
        pend(&mut state, "mal-2455", "transform-own", 2);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let ids: Vec<String> = game.openings.iter().map(|c| c.id_string()).collect();
        assert_eq!(ids, vec!["mal-2455", "mal-725", "62", "727", "94"]);
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![2, 1, 3, 3, 3]);
        assert_eq!(winners, vec![0, 0, -1, 1, 1]);
        assert_eq!(game.mana, [1, 3]);
    }

    #[test]
    fn batch_steal_one_star_men() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "172759"), Some(0), 2, false), (card(&data, "137080"), Some(0), 2, false), (card(&data, "73883"), Some(1), 2, false), (card(&data, "94"), Some(1), 3, false)], 7);
        game.max_items = 4;
        pend(&mut state, "137080", "steal-one-star-men", 1);
        let mut s = seed_state;
        let mut rng = || { s = s.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF; s as f64 / 4294967296.0 };
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        let (stars, _d, winners, _m) = snap(&data, &game);
        assert_eq!(stars, vec![3, 2, 2, 3]);
        assert_eq!(winners, vec![0, 0, 0, 1]);
        assert!(!game.results[2].stolen_makima, "la carta robada de un hueco ocupa hueco");
        assert!(!game.results[2].slot_freed);
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(game.mana, [2, 3]);
    }

    #[test]
    fn batch_steal_one_star_men_declares_mana() {
        let data = GameData::load();
        let entry = card(&data, "137080");
        let ability = ability_for(&data, &entry, None).unwrap();
        assert_eq!(ability.mana, Some(3), "Control declara su maná explícito");
        assert!(ability.desc.contains("Cuesta 3 ◆"), "la ficha muestra el coste real: {}", ability.desc);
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
        assert_eq!(destroyed, vec![false, false, true]);
        assert_eq!(winners, vec![0, 1, -1]);
        assert_eq!(money, vec![0, -1]);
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
        assert_eq!(stars, vec![2, 2, 3, 2, 1], "la protegida absorbe y da +2★");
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
        assert_eq!(ids(&game), vec!["mal-76348", "27", "62", "94"]);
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
        assert_eq!(ids(&game), vec!["mal-76348", "1081", "62", "94"]);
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
    fn delete_random_rival_keeps_slot_occupied() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "45627"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, false)], 7);
        assert!(crate::state::occupies_slot(&game.results[1], 1));
        pendp(&mut state, "45627", "delete-random-rival", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[1].destroyed);
        assert!(!game.results[1].slot_freed, "borrar no libera huecos salvo Kuma");
        assert!(crate::state::occupies_slot(&game.results[1], 1));
    }

    #[test]
    fn kuma_vanish_frees_slot() {
        let data = GameData::load();
        let kuma = card(&data, "mal-7453");
        let ab = ability_for(&data, &kuma, None).expect("Kuma debe tener habilidad");
        assert_eq!(ab.effect, "kuma-vanish");
        assert_eq!(ab.mana, Some(2));
        let (mut game, mut state, seed_state) = setup(&data, vec![(kuma, Some(0), 2, false), (card(&data, "40"), Some(1), 2, false)], 7);
        assert!(crate::state::occupies_slot(&game.results[1], 1));
        pendp(&mut state, "mal-7453", "kuma-vanish", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut t = match out { ActivationOutcome::NeedsTargeting(t) => t, _ => panic!("debe pedir objetivo") };
        assert_eq!(t.effect, "kuma-vanish");
        assert_eq!(game.mana, [1, 3]);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].destroyed);
        assert!(game.results[1].slot_freed, "Kuma libera el hueco");
        assert!(!crate::state::occupies_slot(&game.results[1], 1));
        assert!(state.history.iter().any(|h| h.typ == "delete"));
    }

    #[test]
    fn kuma_vanish_absorbed_by_shield() {
        let data = GameData::load();
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "mal-7453"), Some(0), 2, false), (card(&data, "40"), Some(1), 2, true)], 7);
        pendp(&mut state, "mal-7453", "kuma-vanish", 2, vec![], "unlimited");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        let mut t = match out { ActivationOutcome::NeedsTargeting(t) => t, _ => panic!("debe pedir objetivo") };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(!game.results[1].destroyed);
        assert!(!game.results[1].shield);
        assert!(!game.results[1].slot_freed);
        assert!(crate::state::occupies_slot(&game.results[1], 1));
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
        assert!(ability_for(&data, &game.invoked[0][0].card, None).is_some());
        assert!(!game.openings.iter().any(|o| o.id_string() == game.invoked[0][0].card.id_string()));
        assert_eq!(game.invoked[0][0].stars, None);
        assert!(!game.invoked[0][0].destroyed);
        assert_eq!(game.mana, [1, 3]);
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
        assert_eq!(game.mana, [4, 2]);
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
        assert!(ability_for(&data, &game.invoked[0][0].card, None).is_some());
        assert!(!game.openings.iter().any(|o| o.id_string() == game.invoked[0][0].card.id_string()));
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
        assert_eq!(stars, vec![2, 2, 3], "la protegida absorbe y da +2★");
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
        assert_eq!(stars, vec![3, 1, 3], "la protegida absorbe y da +2★");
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
        assert_eq!(stars, vec![2, 2, 3]);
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
        assert_ne!(game.invoked[0][0].card.id_string(), "136844");
        assert_eq!(game.invoked[0][0].card.anime, card(&data, "mal-138312").anime);
        assert!(ability_for(&data, &game.invoked[0][0].card, None).is_some());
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
        assert!(ability_for(&data, &game.invoked[0][0].card, None).is_some());
        assert!(!game.openings.iter().any(|o| o.id_string() == game.invoked[0][0].card.id_string()));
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
        assert_eq!(ids(&game), vec!["40", "62", "129133", "94"]);
    }

    #[test]
    fn batch_zoro_mihawk() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "62"), Some(0), None, false), (card(&data, "mal-2064"), Some(1), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![5, 4, 3], "Mihawk ya no dobla las estrellas de Zoro");
    }

    #[test]
    fn batch_meruem_komugi() {
        let data = GameData::load();
        let (game, _state, _seed) = setup(&data, vec![(card(&data, "23277"), Some(0), None, false), (card(&data, "mal-14313"), Some(0), None, false), (card(&data, "94"), Some(1), Some(3), false)], 7);
        let (stars, _d, _w, _m) = snap(&data, &game);
        assert_eq!(stars, vec![4, 1, 3]);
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
        assert_eq!(pts, (31, 15));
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
        assert_eq!(stars, vec![3, 6, 6, 4, 5, 5, 4, 5, 5, 5, 5, 5]);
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
        check_invariants(data, &game, &state).unwrap_or_else(|e| panic!("invariantes seed {seed_val} al crear: {e}"));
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
                        check_invariants(data, &game, &state).unwrap_or_else(|e| panic!("invariantes seed {seed_val} habilidad ronda {idx}: {e}"));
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
            check_invariants(data, &game, &state).unwrap_or_else(|e| panic!("invariantes seed {seed_val} ronda {idx}: {e}"));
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
        assert_eq!(catalog.len(), 634);
        let (mut game, state, stuck) = run_full_game(&data, &catalog, 42, 30);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, 0, -1, 0, 1, 1, 0, -1, -1, 1, -1, 0, 0, 1, 0, 1, 1, 1, -1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (22, 20));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-164485".to_string(), "89198".to_string(), "45627".to_string(), "mal-115699".to_string(), "136071".to_string(), "127278".to_string(), "88951".to_string(), "mal-62481".to_string(), "mal-81645".to_string(), "77605".to_string(), "40".to_string(), "136070".to_string(), "84677".to_string(), "218648".to_string(), "mal-213429".to_string(), "mal-71479".to_string(), "5187".to_string(), "89226".to_string(), "123213".to_string(), "mal-171969".to_string(), "65865".to_string(), "mal-3694".to_string(), "61".to_string(), "mal-199940".to_string(), "mal-161470".to_string(), "mal-93343".to_string(), "mal-152098".to_string(), "mal-174185".to_string(), "mal-117517".to_string(), "mal-16412".to_string()]);
        assert_eq!(stars, vec![1, 1, 5, 1, 3, 2, 3, 2, 1, 3, 5, 4, 4, 3, 2, 2, 3, 3, 2, 2, 3, 4, 4, 1, 2, 2, 2, 2, 2, 1]);
        assert_eq!(destroyed, vec![false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-2, 0]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 15);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["mal-213429".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed99_abilities_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 236);
        let (mut game, state, stuck) = run_full_game(&data, &catalog, 99, 20);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 0, 0, 0, 0, -1, 1, -1, 1, -1, 1, 0, 1, 0, 0, 0, 0, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 7);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 6);
        // Golden actualizado: Kakashi (85) invocado resuelve copy-ability y su habilidad copiada.
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (35, 23));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["2754".to_string(), "mal-115175".to_string(), "75".to_string(), "9377".to_string(), "2423".to_string(), "13".to_string(), "1012".to_string(), "148740".to_string(), "130102".to_string(), "121889".to_string(), "124142".to_string(), "62".to_string(), "129133".to_string(), "133704".to_string(), "mal-148495".to_string(), "mal-5833".to_string(), "31".to_string(), "909".to_string(), "65643".to_string(), "417".to_string()]);
        assert_eq!(stars, vec![3, 4, 2, 3, 3, 4, 4, 4, 5, 3, 4, 5, 4, 4, 1, 1, 4, 3, 5, 5]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [10, 5]);
        assert_eq!(game.mana, [0, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![vec!["85".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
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
        assert_eq!(destroyed, vec![false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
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
        assert_eq!(winners, vec![-1, -1, 1, 1, -1, 0, 0, 1, -1, 1, 0, -1, 0, 0, -1, -1, 0, 1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 15));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-166944".to_string(), "mal-48391".to_string(), "46496".to_string(), "141061".to_string(), "36820".to_string(), "mal-1088".to_string(), "mal-42038".to_string(), "89277".to_string(), "mal-464".to_string(), "mal-4601".to_string(), "2072".to_string(), "mal-4839".to_string(), "71933".to_string(), "mal-182080".to_string(), "mal-149296".to_string(), "mal-149624".to_string(), "134167".to_string(), "305".to_string(), "mal-213429".to_string(), "mal-91975".to_string(), "144594".to_string(), "157115".to_string(), "67321".to_string(), "mal-94239".to_string()]);
        assert_eq!(stars, vec![1, 1, 3, 4, 2, 5, 4, 1, 2, 2, 3, 1, 4, 1, 1, 1, 4, 5, 1, 1, 2, 4, 3, 1]);
        assert_eq!(destroyed, vec![false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, -3]);
        assert_eq!(game.mana, [0, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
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
        assert_eq!(winners, vec![0, 1, 1, -1, -1, -1, 0, 1, -1, -1, 1, -1, -1, 1, 1, 1, -1, 0, 1, -1, 0, -1, 1, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 16);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 3);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (17, 34));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["7373", "10529", "22055", "908", "141061", "145341", "67067", "36765", "222594", "65865", "65645", "75216", "136837", "121104", "123285", "46484", "309", "125659", "168774", "126372", "261674", "12", "458", "63351", "246"]);
        assert_eq!(stars, vec![1, 3, 3, 3, 4, 4, 4, 3, 3, 3, 6, 3, 3, 3, 4, 3, 2, 4, 3, 2, 3, 3, 3, 3, 5]);
        assert_eq!(destroyed, vec![false; 25]);
        assert_eq!(game.money_bonus, [0, -5]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 4]);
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
        assert_eq!(ids, vec!["129131".to_string(), "137079".to_string(), "5".to_string(), "89198".to_string(), "84677".to_string(), "40".to_string(), "17".to_string(), "120649".to_string(), "mal-19565".to_string(), "88892".to_string(), "22037".to_string(), "mal-22369".to_string(), "417".to_string(), "mal-117921".to_string(), "6356".to_string(), "89028".to_string(), "130050".to_string(), "127691".to_string(), "124142".to_string(), "123962".to_string(), "126824".to_string(), "124381".to_string(), "mal-497".to_string(), "422".to_string(), "126635".to_string(), "66171".to_string(), "134167".to_string(), "71121".to_string(), "71".to_string(), "4003".to_string()]);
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
        assert_eq!(winners, vec![-1, -1, 1, 0, 0, 0, -1, 0, 0, 0, -1, 0, -1, 1, -1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (25, 29));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["23602".to_string(), "83797".to_string(), "71121".to_string(), "835".to_string(), "mal-18938".to_string(), "mal-2063".to_string(), "mal-3495".to_string(), "89243".to_string(), "40".to_string(), "138101".to_string(), "22037".to_string(), "137975".to_string(), "mal-18473".to_string(), "3180".to_string(), "22055".to_string(), "136072".to_string(), "mal-196900".to_string(), "24482".to_string(), "89220".to_string(), "mal-7".to_string(), "mal-194185".to_string(), "mal-187499".to_string(), "mal-1378".to_string(), "88573".to_string(), "mal-174185".to_string(), "87275".to_string(), "36828".to_string(), "mal-2749".to_string(), "mal-117921".to_string(), "mal-13021".to_string(), "mal-3066".to_string(), "mal-72923".to_string(), "63351".to_string(), "64769".to_string(), "1261".to_string(), "71267".to_string(), "218648".to_string(), "2219".to_string(), "306".to_string(), "134167".to_string()]);
        assert_eq!(stars, vec![4, 3, 4, 3, 2, 1, 1, 3, 5, 8, 3, 3, 1, 9, 3, 3, 1, 3, 6, 2, 1, 1, 2, 4, 2, 3, 4, 1, 5, 2, 2, 1, 3, 3, 3, 4, 3, 3, 3, 4]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 20);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["138101".to_string()], vec!["24482".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed888_abilities_blind30_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(25), starting_money: Some(30), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 888, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, 1, 1, 1, 0, -1, 1, 0, 1, 1, 0, 1, 0, 1, -1, -1, 0, -1, 0, -1, 0, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 4);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        // Golden actualizado: Renji (mal-906) invocado resuelve renji-roar.
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (41, 30));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["68".to_string(), "61".to_string(), "mal-245".to_string(), "6356".to_string(), "246".to_string(), "137080".to_string(), "123962".to_string(), "mal-10498".to_string(), "mal-2951".to_string(), "2535".to_string(), "134167".to_string(), "23602".to_string(), "88575".to_string(), "13020".to_string(), "mal-145329".to_string(), "126375".to_string(), "31".to_string(), "86".to_string(), "71121".to_string(), "34470".to_string(), "3180".to_string(), "63351".to_string(), "309".to_string(), "mal-95985".to_string(), "mal-137915".to_string()]);
        assert_eq!(stars, vec![4, 1, 2, 4, 5, 5, 5, 2, 1, 4, 4, 4, 4, 4, 2, 2, 4, 4, 4, 5, 9, 3, 2, 4, 2]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [1, 0]);
        assert_eq!(game.mana, [0, 0]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-144581".to_string(), "mal-906".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed5555_pinky_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap();
        let pinky_ids: Vec<String> = pinky_part.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, s)| s.to_string()).filter(|s| !s.is_empty()).collect();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| pinky_ids.contains(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(20), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 5555, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 0, -1, 1, 0, -1, 0, -1, -1, 0, -1, -1, -1, -1, -1, 1, -1, -1, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 11);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 7);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (9, 5));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["46494", "mal-2767", "172759", "mal-2159", "mal-91975", "mal-193421", "723", "mal-3149", "144596", "mal-7453", "35253", "mal-3179", "mal-148495", "67329", "1", "mal-67325", "mal-123868", "14", "mal-143981", "64769"]);
        assert_eq!(stars, vec![4, 1, 4, 3, 1, 2, 3, 2, 2, 3, 3, 1, 1, 3, 4, 2, 2, 5, 1, 3]);
        assert_eq!(destroyed, vec![false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [5, -8]);
        assert_eq!(game.mana, [1, 1]);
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(30), starting_money: Some(25), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 31415, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, -1, -1, 1, 1, -1, -1, 1, -1, -1, -1, -1, -1, -1, 0, 0, 1, 0, -1, 0, -1, 1, 0, -1, 1, 1, 1, -1, 0, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 7);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 3);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (25, 40));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-161470".to_string(), "22036".to_string(), "mal-145329".to_string(), "129133".to_string(), "126635".to_string(), "87275".to_string(), "4003".to_string(), "184313".to_string(), "89221".to_string(), "mal-226939".to_string(), "mal-1375".to_string(), "129130".to_string(), "90107".to_string(), "mal-14313".to_string(), "23277".to_string(), "mal-145327".to_string(), "422".to_string(), "305".to_string(), "90169".to_string(), "mal-151156".to_string(), "14".to_string(), "53901".to_string(), "mal-138197".to_string(), "46484".to_string(), "mal-76348".to_string(), "1662".to_string(), "30".to_string(), "89198".to_string(), "73935".to_string(), "162722".to_string()]);
        assert_eq!(stars, vec![2, 4, 2, 4, 4, 3, 4, 3, 3, 1, 2, 4, 4, 1, 4, 1, 5, 4, 5, 5, 5, 5, 2, 3, 5, 3, 4, 4, 5, 4]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-2, 5]);
        assert_eq!(game.mana, [2, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 15);
        assert_eq!(invoked_ids(&game), vec![vec!["3195".to_string()], vec!["mal-5833".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed7777_pinky_blind_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 29));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["908", "30", "144596", "mal-87201", "85", "mal-81853", "73935", "17", "mal-463", "mal-213159", "mal-4945", "mal-64847", "mal-164485", "5", "65643", "mal-226939", "mal-725", "75216", "12064", "88350", "5187", "mal-13784", "6356", "mal-4201", "81929"]);
        assert_eq!(stars, vec![3, 4, 2, 1, 5, 2, 5, 8, 2, 2, 5, 2, 1, 5, 5, 1, 1, 3, 3, 4, 3, 2, 4, 1, 4]);
        assert_eq!(destroyed, vec![false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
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
        assert_eq!(winners, vec![1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 28);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (54, 22));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["2219", "88348", "65865", "83797", "81929", "22055", "6", "121101", "2007", "89362", "75216", "5189", "12064", "67329", "121724", "261674", "913", "55131", "10529", "2", "284157", "58", "70069", "36765", "46484", "309", "183965", "125659", "36828", "71933", "63351", "148740", "65643", "12", "23277"]);
        assert_eq!(stars, vec![3, 7, 4, 3, 4, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 3, 4, 3, 3, 3, 3, 4, 3, 3, 3, 2, 3, 4, 4, 4, 3, 4, 5, 3, 4]);
        assert_eq!(destroyed, vec![false; 35]);
        assert_eq!(game.money_bonus, [52, 0]);
        assert_eq!(game.mana, [1, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 17);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["88346".to_string()]]);
        assert_eq!(state.protected_ids, vec![vec!["65865".to_string()], Vec::<String>::new()]);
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
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (21, 19));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["75216", "162722", "121724", "67329", "309", "83797", "65865", "65645", "434", "71611", "210", "138101", "88349", "67067", "723", "141060", "7373", "124440", "71267", "1086", "88348", "89364"]);
        assert_eq!(stars, vec![3, 4, 4, 3, 2, 3, 3, 3, 3, 3, 3, 4, 5, 4, 3, 3, 3, 4, 4, 5, 3, 4]);
        assert_eq!(destroyed, vec![false; 22]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [2, 3]);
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
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (34, 47));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["121102", "257562", "64771", "188783", "85", "68", "134167", "73935", "126071", "89198", "31", "mal-10138", "89334", "17", "126635", "126824", "46494", "64769", "137080", "89361", "13020", "89616", "129131", "62", "22036", "66171", "133676", "84677"]);
        assert_eq!(stars, vec![6, 5, 5, 5, 6, 4, 4, 5, 6, 4, 4, 5, 4, 11, 4, 6, 4, 3, 5, 4, 4, 5, 4, 5, 4, 4, 3, 4]);
        assert_eq!(destroyed, vec![false; 28]);
        assert_eq!(game.money_bonus, [1, 0]);
        assert_eq!(game.mana, [1, 2]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 14);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-148495".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed60606_all_spoken50_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 634);
        let opts = GameOptions { count: Some(12), starting_money: Some(50), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 60606, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, -1, -1, 0, -1, 1, -1, 1, -1, 0, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 45);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 38);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (4, 15));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-151722".to_string(), "mal-174744".to_string(), "121514".to_string(), "123212".to_string(), "89363".to_string(), "mal-1900".to_string(), "64769".to_string(), "126635".to_string(), "88348".to_string(), "mal-19566".to_string(), "mal-110743".to_string(), "172759".to_string()]);
        assert_eq!(stars, vec![1, 2, 2, 4, 3, 2, 3, 4, 7, 1, 1, 3]);
        assert_eq!(destroyed, vec![false; 12]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [3, 5]);
        assert_eq!(game.max_items, 6);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["88346".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed424242_pinky_blind18_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
        let pinky_part = pinky_src.split("window.FULL_POOL_IDS").next().unwrap();
        let pinky_ids: Vec<String> = pinky_part.split('"').enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, s)| s.to_string()).filter(|s| !s.is_empty()).collect();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| pinky_ids.contains(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 481);
        let opts = GameOptions { count: Some(30), mode: Some("blind".to_string()), starting_money: Some(18), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 424242, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, 1, -1, 0, 0, 1, 0, 0, 1, 1, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (22, 15));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-2752", "674", "mal-81935", "mal-722", "4004", "mal-171969", "136070", "40882", "90181", "162722", "89334", "89249", "mal-148622", "mal-18938", "127445", "mal-1251", "mal-678", "mal-3936", "mal-69", "127278", "mal-52425", "mal-168650", "36828", "mal-95985", "mal-226939", "89198", "mal-906", "127222", "mal-10498", "mal-2473"]);
        assert_eq!(stars, vec![1, 3, 2, 2, 4, 2, 4, 5, 2, 4, 3, 2, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 4, 2, 1, 4, 2, 5, 2, 2]);
        assert_eq!(destroyed, vec![true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, -2]);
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(28), starting_money: Some(35), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 8675309, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, -1, 1, 1, 0, -1, -1, -1, -1, 1, -1, 1, -1, 1, -1, 1, 1, 0, 0, 0, 0, -1, -1, -1, 1, 1, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 14);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 10);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (34, 29));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-73881".to_string(), "46484".to_string(), "mal-10498".to_string(), "170266".to_string(), "mal-10499".to_string(), "mal-123868".to_string(), "3180".to_string(), "mal-52425".to_string(), "mal-4945".to_string(), "309".to_string(), "121889".to_string(), "13767".to_string(), "1662".to_string(), "mal-2473".to_string(), "mal-2951".to_string(), "mal-7".to_string(), "35252".to_string(), "mal-18769".to_string(), "mal-164476".to_string(), "mal-141729".to_string(), "136837".to_string(), "127691".to_string(), "mal-148495".to_string(), "89198".to_string(), "mal-18770".to_string(), "127222".to_string(), "88572".to_string(), "134167".to_string()]);
        assert_eq!(stars, vec![2, 2, 2, 3, 2, 2, 3, 1, 5, 2, 3, 4, 3, 2, 1, 2, 5, 2, 1, 3, 3, 5, 1, 4, 2, 5, 5, 4]);
        assert_eq!(destroyed, vec![false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-5, -2]);
        assert_eq!(game.mana, [2, 0]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 14);
        assert_eq!(invoked_ids(&game), vec![vec!["126374".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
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
        assert_eq!(winners, vec![-1, 1, -1, -1, 1, 0, -1, 0, -1, 0, 0, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (12, 8));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["157115", "1086", "4004", "88937", "83797", "46484", "2", "127221", "55131", "309", "7373", "218648", "434", "12064", "121889", "123285", "210", "908"]);
        assert_eq!(stars, vec![4, 5, 4, 3, 3, 3, 3, 4, 3, 2, 3, 3, 3, 3, 3, 4, 3, 3]);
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
        assert_eq!(catalog.len(), 634);
        let opts = GameOptions { count: Some(25), starting_money: Some(7), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 222222, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, -1, -1, 1, -1, 0, 1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (9, 7));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["87275".to_string(), "36765".to_string(), "172759".to_string(), "mal-1907".to_string(), "203384".to_string(), "mal-3066".to_string(), "207".to_string(), "89220".to_string(), "75216".to_string(), "121103".to_string(), "284163".to_string(), "mal-193421".to_string(), "mal-42038".to_string(), "mal-117791".to_string(), "88572".to_string(), "424".to_string(), "mal-190157".to_string(), "mal-86683".to_string(), "1111".to_string(), "mal-117921".to_string(), "195120".to_string(), "82523".to_string(), "mal-155678".to_string(), "mal-497".to_string(), "83797".to_string()]);
        assert_eq!(stars, vec![3, 3, 3, 1, 3, 2, 3, 4, 3, 4, 3, 2, 2, 1, 5, 4, 1, 1, 4, 5, 3, 2, 1, 2, 3]);
        assert_eq!(destroyed, vec![false; 25]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 3]);
        assert_eq!(game.max_mana, [3, 4]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed333333_pinky_spoken40_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(18), starting_money: Some(15), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 13579, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, 0, 1, -1, 0, 1, -1, 0, -1, 1, 1, -1, 1, 1, 0, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (15, 26));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-117921".to_string(), "mal-73881".to_string(), "127518".to_string(), "mal-145327".to_string(), "6356".to_string(), "66173".to_string(), "40881".to_string(), "124142".to_string(), "124382".to_string(), "222593".to_string(), "89028".to_string(), "154224".to_string(), "mal-1353".to_string(), "46494".to_string(), "71".to_string(), "89221".to_string(), "127212".to_string(), "mal-138312".to_string()]);
        assert_eq!(stars, vec![5, 3, 4, 1, 4, 4, 5, 4, 4, 3, 4, 3, 4, 4, 5, 3, 5, 2]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-5, 5]);
        assert_eq!(game.mana, [3, 0]);
        assert_eq!(game.max_mana, [3, 2]);
        assert_eq!(game.max_items, 9);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["mal-187463".to_string()]]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), vec!["40881".to_string()]]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed24680_all_spoken9_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 634);
        let opts = GameOptions { count: Some(22), starting_money: Some(9), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 24680, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, 1, 0, 0, -1, -1, -1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (5, 6));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["306".to_string(), "mal-151156".to_string(), "mal-12300".to_string(), "mal-3936".to_string(), "mal-17440".to_string(), "mal-226939".to_string(), "mal-136805".to_string(), "261674".to_string(), "mal-2821".to_string(), "309".to_string(), "mal-108343".to_string(), "mal-187499".to_string(), "138101".to_string(), "138789".to_string(), "mal-463".to_string(), "1555".to_string(), "mal-8064".to_string(), "123283".to_string(), "mal-17142".to_string(), "mal-1907".to_string(), "22037".to_string(), "10529".to_string()]);
        assert_eq!(stars, vec![3, 5, 3, 1, 2, 1, 1, 3, 2, 2, 2, 1, 4, 2, 2, 3, 4, 2, 1, 1, 3, 3]);
        assert_eq!(destroyed, vec![true, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-3, -3]);
        assert_eq!(game.mana, [1, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed97531_pinky_blind28_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!(winners, vec![0, -1, -1, -1, 0, 1, -1, -1, 1, -1, 0, 0, 0, 0, 1, 1, 1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (28, 17));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["88572", "40881", "90169", "30", "126635", "87275", "17", "127222", "mal-251", "66171", "89028", "126071", "45627", "417", "22037", "133704", "88573", "34470", "137080", "22036", "27", "121103"]);
        assert_eq!(stars, vec![3, 5, 5, 4, 4, 5, 10, 5, 1, 4, 4, 5, 5, 5, 3, 4, 4, 5, 5, 4, 5, 4]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, -2]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-137541".to_string(), "mal-52425".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed314159_abilities_blind40_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(16), starting_money: Some(40), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 314159, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![1, 1, 1, 0, 0, 1, 1, 1, 0, -1, -1, 1, 0, 1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 21);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 19);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (27, 30));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["127691".to_string(), "422".to_string(), "mal-12300".to_string(), "22036".to_string(), "1259".to_string(), "257562".to_string(), "mal-678".to_string(), "35252".to_string(), "86".to_string(), "126373".to_string(), "mal-2473".to_string(), "71933".to_string(), "1".to_string(), "mal-1353".to_string(), "mal-3694".to_string(), "424".to_string()]);
        assert_eq!(stars, vec![5, 5, 3, 5, 6, 3, 1, 5, 4, 2, 2, 4, 4, 4, 4, 4]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, 2]);
        assert_eq!(game.mana, [0, 3]);
        assert_eq!(game.max_mana, [4, 4]);
        assert_eq!(game.max_items, 8);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["86".to_string()], Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed271828_all_spoken11_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.clone();
        assert_eq!(catalog.len(), 634);
        let opts = GameOptions { count: Some(35), starting_money: Some(11), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 271828, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, -1, -1, 0, -1, 0, -1, 1, 1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (13, 7));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["83017".to_string(), "89225".to_string(), "mal-18938".to_string(), "90107".to_string(), "mal-1354".to_string(), "mal-73227".to_string(), "126635".to_string(), "170266".to_string(), "121724".to_string(), "23277".to_string(), "82523".to_string(), "89103".to_string(), "mal-8064".to_string(), "mal-148622".to_string(), "mal-559".to_string(), "mal-81853".to_string(), "mal-155273".to_string(), "87655".to_string(), "mal-103415".to_string(), "mal-117791".to_string(), "mal-729".to_string(), "mal-1260".to_string(), "306".to_string(), "23602".to_string(), "mal-11804".to_string(), "2423".to_string(), "835".to_string(), "mal-73881".to_string(), "245466".to_string(), "mal-187499".to_string(), "89221".to_string(), "260329".to_string(), "4004".to_string(), "123212".to_string(), "mal-118741".to_string()]);
        assert_eq!(stars, vec![1, 3, 2, 4, 1, 1, 4, 3, 4, 7, 2, 3, 4, 2, 2, 2, 2, 3, 2, 1, 2, 1, 3, 4, 2, 3, 3, 2, 3, 1, 3, 3, 4, 4, 5]);
        assert_eq!(destroyed, vec![false, true, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [0, -5]);
        assert_eq!(game.mana, [0, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 17);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed112233_pinky_blind14_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (18, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-3908", "58", "mal-3331", "mal-151156", "mal-3179", "674", "mal-161287", "mal-142314", "723", "45887", "89363", "13020", "35253", "mal-95985", "mal-178609", "51347", "2535", "123285", "136070", "183965", "mal-67333", "mal-1900", "mal-1095", "89616"]);
        assert_eq!(stars, vec![1, 4, 3, 5, 1, 3, 1, 4, 3, 3, 3, 4, 3, 2, 2, 3, 4, 4, 4, 3, 1, 2, 1, 5]);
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(22), starting_money: Some(26), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 998877, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, -1, -1, 0, 0, -1, -1, -1, 1, 1, -1, 1, -1, -1, 1, -1, 0, 0, -1, -1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 8);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 15);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (29, 14));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["46490".to_string(), "mal-3331".to_string(), "145341".to_string(), "64771".to_string(), "126635".to_string(), "2423".to_string(), "672".to_string(), "422".to_string(), "1081".to_string(), "mal-115175".to_string(), "5".to_string(), "121101".to_string(), "88892".to_string(), "mal-95985".to_string(), "45627".to_string(), "133700".to_string(), "133699".to_string(), "71".to_string(), "130102".to_string(), "40881".to_string(), "mal-138312".to_string(), "mal-4318".to_string()]);
        assert_eq!(stars, vec![3, 3, 4, 8, 4, 3, 4, 5, 1, 5, 4, 3, 4, 2, 5, 3, 5, 5, 5, 5, 2, 2]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-1, 0]);
        assert_eq!(game.mana, [2, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 11);
        assert_eq!(invoked_ids(&game), vec![vec!["mal-226939".to_string(), "mal-138197".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![vec!["64771".to_string()], Vec::<String>::new()]);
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
        assert_eq!(stars, vec![4, 3, 3, 4, 3, 2, 4, 4, 4, 5, 3, 4, 4, 2, 4, 5, 4, 4]);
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
        assert_eq!(destroyed, vec![false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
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
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false]);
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
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(24), starting_money: Some(18), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 777000, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, 0, 1, -1, 0, 1, -1, 0, -1, -1, -1, -1, 1, -1, 0, 0, 0, 1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 1);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 14));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-22253".to_string(), "121889".to_string(), "120649".to_string(), "mal-137541".to_string(), "mal-3891".to_string(), "mal-2951".to_string(), "222593".to_string(), "88349".to_string(), "128106".to_string(), "1012".to_string(), "mal-29".to_string(), "138100".to_string(), "mal-4875".to_string(), "84677".to_string(), "123285".to_string(), "89616".to_string(), "23602".to_string(), "mal-725".to_string(), "mal-115175".to_string(), "mal-21332".to_string(), "89198".to_string(), "129133".to_string(), "3195".to_string(), "121104".to_string()]);
        assert_eq!(stars, vec![5, 1, 5, 1, 2, 1, 6, 5, 3, 3, 2, 3, 2, 4, 4, 5, 4, 1, 5, 2, 4, 4, 4, 3]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-1, -4]);
        assert_eq!(game.mana, [4, 1]);
        assert_eq!(game.max_mana, [4, 4]);
        assert_eq!(game.max_items, 12);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed888000_pinky_blind12_matches_js() {
        let data = GameData::load();
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        // Golden actualizado: Getou (133699) invocado resuelve switch-team-enemy.
        assert_eq!(winners, vec![1, 0, 1, 1, 0, 1, 0, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (11, 15));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-2820", "121103", "mal-128917", "mal-144582", "mal-113609", "mal-497", "mal-7467", "28", "2423", "mal-155273", "81931", "mal-124753", "727", "46496", "13020", "136837", "mal-174145", "31", "126378", "184311", "mal-2672", "157115", "264529", "908", "mal-1375", "mal-3908"]);
        assert_eq!(stars, vec![2, 8, 1, 2, 2, 2, 1, 5, 3, 2, 2, 1, 5, 3, 4, 3, 1, 4, 3, 2, 1, 4, 3, 3, 2, 1]);
        assert_eq!(destroyed, vec![false; 26]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [3, 1]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 13);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), vec!["133699".to_string()]]);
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
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (25, 22));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["22036".to_string(), "85".to_string(), "89028".to_string(), "13".to_string(), "4003".to_string(), "22037".to_string(), "305".to_string(), "mal-19565".to_string(), "67065".to_string(), "84677".to_string(), "123212".to_string(), "126071".to_string(), "127518".to_string(), "284157".to_string(), "64769".to_string(), "137079".to_string(), "46494".to_string(), "mal-251".to_string()]);
        assert_eq!(stars, vec![9, 5, 4, 4, 4, 2, 7, 1, 4, 4, 4, 5, 4, 3, 3, 5, 4, 1]);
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
        assert_eq!(catalog.len(), 634);
        let opts = GameOptions { count: Some(20), starting_money: Some(14), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 4242424, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 1, 1, 0, 0, -1, 1, 0, -1, 0, 0, 1, -1, 1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (14, 10));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["mal-175269".to_string(), "126372".to_string(), "89243".to_string(), "64771".to_string(), "mal-117921".to_string(), "mal-137239".to_string(), "mal-1260".to_string(), "61371".to_string(), "40".to_string(), "mal-57491".to_string(), "mal-161287".to_string(), "mal-81853".to_string(), "mal-174744".to_string(), "144596".to_string(), "137260".to_string(), "mal-17438".to_string(), "mal-75450".to_string(), "mal-93343".to_string(), "mal-729".to_string(), "422".to_string()]);
        assert_eq!(stars, vec![5, 2, 3, 4, 1, 1, 1, 2, 5, 1, 1, 2, 2, 2, 3, 2, 1, 2, 2, 5]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [2, 3]);
        assert_eq!(game.max_mana, [3, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(stuck, 0);
    }

    #[test]
    fn full_game_seed11223344_abilities_blind21_matches_js() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(20), starting_money: Some(21), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 11223344, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![0, 0, -1, -1, 0, 0, -1, -1, -1, -1, 0, 1, -1, 0, 0, 1, -1, 1, 0, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 14);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (39, 7));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["72921".to_string(), "9377".to_string(), "86".to_string(), "88350".to_string(), "127691".to_string(), "129571".to_string(), "128106".to_string(), "88348".to_string(), "mal-187463".to_string(), "126373".to_string(), "88572".to_string(), "mal-4318".to_string(), "31".to_string(), "133704".to_string(), "2751".to_string(), "mal-226939".to_string(), "222594".to_string(), "136844".to_string(), "mal-907".to_string(), "126375".to_string()]);
        assert_eq!(stars, vec![5, 1, 4, 4, 5, 5, 3, 3, 1, 2, 5, 2, 4, 4, 4, 1, 3, 2, 4, 2]);
        assert_eq!(destroyed, vec![false, false, false, false, false, false, true, false, true, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [1, 3]);
        assert_eq!(game.mana, [3, 4]);
        assert_eq!(game.max_mana, [3, 4]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![vec!["129572".to_string(), "mal-137541".to_string()], Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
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
        assert_eq!(stars, vec![1, 3, 3, 3, 3, 3, 4, 3, 4, 3, 4, 3, 4, 4, 3, 3, 4, 4, 3, 3, 3, 3, 4, 4]);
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
        let pinky_src = include_str!("../../../../web/pinky.js");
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
        assert_eq!(catalog.len(), 236);
        let opts = GameOptions { count: Some(20), starting_money: Some(17), mode: Some("blind".to_string()), ..Default::default() };
        let (mut game, state, stuck) = run_full_game_opts(&data, &catalog, 24682468, opts);
        let winners: Vec<i64> = game.results.iter().map(|r| r.winner.map(|w| w as i64).unwrap_or(-1)).collect();
        assert_eq!(winners, vec![-1, 1, -1, 1, 0, 1, 0, 1, 0, 0, 1, 1, 1, 1, 1, -1, -1, -1, -1, 1]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 1);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (17, 42));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["172759".to_string(), "9377".to_string(), "mal-2093".to_string(), "mal-94239".to_string(), "126824".to_string(), "128106".to_string(), "mal-115175".to_string(), "80".to_string(), "2007".to_string(), "89334".to_string(), "mal-14489".to_string(), "90107".to_string(), "mal-174185".to_string(), "133699".to_string(), "94".to_string(), "28".to_string(), "121889".to_string(), "22036".to_string(), "mal-187463".to_string(), "mal-117921".to_string()]);
        assert_eq!(stars, vec![3, 1, 9, 4, 6, 3, 5, 5, 3, 3, 4, 4, 10, 3, 3, 5, 3, 4, 1, 5]);
        assert_eq!(destroyed, vec![false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        assert_eq!(game.money_bonus, [-6, 15]);
        assert_eq!(game.mana, [1, 0]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.max_items, 10);
        assert_eq!(invoked_ids(&game), vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(state.protected_ids, vec![Vec::<String>::new(), Vec::<String>::new()]);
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
        assert_eq!(winners, vec![0, 1, -1, 1, 1, -1, -1, 1, 1, 1, 1, 1, -1, 0, -1, 0, 0, -1, 0, 0]);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 2);
        assert_eq!(saldo_before(&game, 1, game.results.len()), 0);
        assert_eq!((points_for_player(&data, &mut game, 0), points_for_player(&data, &mut game, 1)), (20, 26));
        let (ids, stars, destroyed) = snap_all(&data, &game);
        assert_eq!(ids, vec!["58", "4004", "424", "1662", "70069", "2219", "2423", "88937", "36765", "77605", "2072", "81929", "63351", "69411", "141061", "121889", "71933", "207", "2", "136837"]);
        assert_eq!(stars, vec![2, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 4, 3, 3, 4, 3, 4, 3, 3, 3]);
        assert_eq!(destroyed, vec![false; 20]);
        assert_eq!(game.money_bonus, [0, 0]);
        assert_eq!(game.mana, [1, 1]);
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
        assert_eq!(game.invoked[0].len(), 1);
        assert_ne!(game.invoked[0][0].card.id_string(), "136844", "no repite una carta que sigue en la puja");
        assert_eq!(game.invoked[0][0].card.anime, card(&data, "mal-138312").anime);
        assert!(state.history.iter().any(|h| h.typ == "invoke" && h.name.as_deref() == Some(game.invoked[0][0].card.name.as_str())));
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
            "Ronda 3 · Ana activa «Elixir» con Maomao",
            "Ronda 3 · Ana transforma: Shanks → Maomao",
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
        assert_eq!(texts(&state), vec!["Ronda 1 · Ana reúne a las cinco quintillizas y gana la partida"]);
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
        assert_eq!(texts(&state), vec!["Ronda 1 · la protección de Luffy Monkey absorbe el golpe", "Ronda 3 · Ana elimina a Asuka Langley Souryuu de Beto con «»"]);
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
        assert_eq!(ts[0], "Ronda 1 · la protección de Luffy Monkey absorbe el golpe");
        assert!(ts[1].starts_with("Ronda 1 · Ana usa «Sudor explosivo» sobre undefined de Beto: 1d2 = "), "texto: {}", ts[1]);
        assert_eq!(game.results[2].stars, Some(3), "la protegida absorbe y da +2★");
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
    fn finishing_does_not_reopen_turns() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.index = 1;
        state.turn_active = 1;
        state.turn_passed = [true, true];
        state.pending[0].push(PendingAbility {
            id: "40".to_string(), effect: "peek-next".to_string(), label: String::new(), desc: String::new(),
            mana: Some(1), params: HashMap::new(), limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        assert!(advance_round_if_both_passed(&mut game, &mut state, &mut || 0.5f64));
        assert!(game.finished);
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [true, true], "no se reinicia otra fase de turnos");
        assert_eq!(state.pending[0].len(), 1);
        assert!(!can_use_ability_now(&game, &state, 1, "retumbar"));
    }

    #[test]
    fn finishing_without_winner_keeps_passes() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 2)]);
        game.results[0].unsold = true;
        state.turn_active = 0;
        state.turn_passed = [true, true];
        assert!(advance_round_if_both_passed(&mut game, &mut state, &mut || 0.5f64));
        assert!(game.finished);
        assert_eq!(state.turn_active, 0);
        assert_eq!(state.turn_passed, [true, true]);
    }

    #[test]
    fn last_round_loser_starts_and_winner_answers() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (card(&data, "40882"), Some(1), 2),
            (card(&data, "94"), Some(0), 3),
            (card(&data, "40"), Some(1), 2),
        ]);
        game.index = 2;
        state.turn_passed = [true, true];
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 2, &mut rng);
        state.pending[1].push(PendingAbility {
            id: "40882".to_string(), effect: "retumbar".to_string(), label: String::new(), desc: String::new(),
            mana: Some(2), params: HashMap::new(), limit: "unlimited".to_string(), trigger: "manual".to_string(),
        });
        assert_eq!(state.turn_active, 0, "abre el perdedor de la ultima puja");
        assert!(!game.finished);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_err());
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_ok());
        assert!(pass_turn_phase(&data, &mut game, &mut state, 1, &mut rng));
        assert!(game.finished);
        assert_eq!(state.turn_passed, [true, true]);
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
    fn last_round_nanami_discard_only_for_turn_active() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "133704"), Some(1), 2), (card(&data, "40"), Some(1), 3)]);
        game.index = 1;
        state.turn_passed = [true, true];
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert!(!game.finished);
        assert_eq!(state.turn_active, 0);
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 1, &mut rng), None);
        assert_eq!(game.results[0].winner, Some(1));
        assert_eq!(game.money_bonus, [0, 0]);
        assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
        assert_eq!(state.turn_active, 1);
        assert_eq!(discard_nanami(&data, &mut game, &mut state, 1, &mut rng), Some(1));
        assert!(game.results[0].destroyed);
        assert_eq!(game.money_bonus, [0, 0]);
    }
    #[test]
    fn final_phase_nanami_discard_only_for_turn_active() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "133704"), Some(1), 2), (card(&data, "40"), Some(1), 3)]);
        game.index = 1;
        assert!(advance_round_if_both_passed(&mut game, &mut state, &mut || 0.5f64));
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
    fn quint_win_finishes_game_without_extra_turn_phase() {
        let data = GameData::load();
        let ids = ["mal-161470", "126372", "126373", "126374", "126375"];
        let mut cards: Vec<(CardData, Option<usize>, i64)> = ids.iter().map(|id| (card(&data, id), Some(0), 2)).collect();
        cards.push((card(&data, "94"), Some(1), 3));
        let (mut game, mut state) = setup(&data, cards);
        game.index = 1;
        state.turn_active = 1;
        state.turn_passed = [true, true];
        state.turn_round = 1;
        assert!(advance_round_if_both_passed(&mut game, &mut state, &mut || 0.5f64));
        assert!(game.finished);
        assert_eq!(game.index, 1);
        assert_eq!(game.instant_winner, Some(0));
        assert_eq!(state.turn_round, 1);
        assert_eq!(state.turn_active, 1);
        assert_eq!(state.turn_passed, [true, true], "no se abre otra fase de resultados");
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
        assert_eq!(stars(&data, &game, 0), 2);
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
    fn asuka_zona_halves_base_stars_and_bonus_is_final() {
        let data = GameData::load();
        let mut game = setup(&data, vec![(card(&data, "94"), Some(0), 2), (card(&data, "40"), Some(1), 5)]);
        game.results[0].price = Some(10);
        game.results[1].price = Some(3);
        let mut state = AbilityState::new();
        state.zona_pending[0] = true;
        apply_zona_on_won(&data, &mut game, &mut state, 0, 0);
        assert_eq!(stars(&data, &game, 0), 1, "Zona parte las estrellas base, no el +12 final");
        assert_eq!(points_for_player(&data, &mut game, 0), 13, "el +12 se suma solo en puntuacion final");
    }

    #[test]
    fn midorima_counts_kuroko() {
        let data = GameData::load();
        let ally = card(&data, "126372");
        let rival = card(&data, "126372");
        let mut game = setup(&data, vec![(card(&data, "mal-22253"), Some(0), 2), (ally, Some(0), 3), (rival, Some(1), 3)]);
        assert_eq!(stars(&data, &game, 0), 5, "2★ + 3★ por el único aliado en hueco con 3★");
        game.results[1].moved_from = Some(0);
        game.results[1].slot_freed = true;
        assert_eq!(stars(&data, &game, 0), 2, "un aliado en banquillo no cuenta");
        game.results[1].moved_from = None;
        game.results[1].slot_freed = false;
        game.results[1].destroyed = true;
        assert_eq!(stars(&data, &game, 0), 2);
        game.results[1].destroyed = false;
        game.results[1].stars = Some(2);
        assert_eq!(stars(&data, &game, 0), 2, "un aliado de 2★ no cuenta");
        assert_eq!(game.results[0].stars, Some(2), "el bonus no se escribe en las estrellas guardadas");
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
        game.max_items = 4;
        state.pending[0].push(pending("137080", "steal-one-star-men", 1, "oncePerGame", vec![("maxStars", 2)]));
        let mut rng = || 0.5f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(!game.results[1].stolen_makima, "la robada de hueco ocupa hueco");
        assert_eq!(game.results[2].winner, Some(1));
        assert!(!game.results[2].stolen_makima);
        assert_eq!(game.slot_loss, [0, 0], "el rival no pierde hueco permanente");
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
        let chosen = &game.openings[1];
        assert_ne!(chosen.id_string(), low.id_string(), "descarta el candidato de 1-2★ base");
        assert!(data.characters.iter().position(|c| c.id_string() == chosen.id_string()).map(|pos| crate::state::base_stars_for_index(&data, pos) >= 3).unwrap_or(false), "el nuevo personaje tiene 3★ base o más");
        assert!(ability_for(&data, chosen, None).is_some(), "el nuevo personaje tiene habilidad");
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
        assert!(!game.results[0].slot_freed);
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

    #[test]
    fn auto_pass_after_abilities_opens_next_auction_immediately() {
        let data = GameData::load();
        let filler = card(&data, "87277");
        let (mut game, mut state) = make(&data, vec![(filler.clone(), Some(0), Some(2)), (card(&data, "mal-103409"), None, None)]);
        game.results[1] = RoundResult::default();
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(game.index, 0, "aun en fase de habilidades");
        assert!(auto_pass_phase(&data, &mut game, &mut state, &mut rng));
        assert_eq!(game.index, 1, "al acabar las habilidades se abre la siguiente puja al instante");
        assert_eq!(state.turn_passed, [false, false]);
        assert!(state.trace.iter().any(|l| l.contains("[RESUELTA PUJA 1]")));
        assert!(state.trace.iter().any(|l| l.contains("[INICIO RONDA 2]")));
    }

    #[test]
    fn eris_once_per_round_resets_on_real_round_change() {
        let data = GameData::load();
        let eris = card(&data, "88349");
        let (mut game, mut state) = make(&data, vec![
            (eris.clone(), Some(0), Some(2)),
            (card(&data, "87277"), Some(1), Some(3)),
            (card(&data, "mal-103409"), Some(1), Some(3)),
        ]);
        game.mana = [9, 9];
        game.max_mana = [9, 9];
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
        assert_eq!(state.turn_round, 0);
        state.turn_active = 0;
        let idx = state.pending[0].iter().position(|p| p.id == "88349" && p.effect == "eris-bark").expect("Eris disponible ronda 1");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 4);
        let idx_again = state.pending[0].iter().position(|p| p.id == "88349" && p.effect == "eris-bark");
        if let Some(i) = idx_again {
            assert!(activate_manual_ability(&data, &mut game, &mut state, 0, i, &mut rng).is_err(), "1 vez por ronda");
        }
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        assert_eq!(state.turn_round, 1, "la ronda real avanza");
        state.turn_active = 0;
        refresh_manual_pendings(&data, &game, &mut state);
        let idx2 = state.pending[0].iter().position(|p| p.id == "88349" && p.effect == "eris-bark").expect("Eris vuelve a estar disponible en ronda 2");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx2, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 6);
    }

    #[test]
    fn invoked_replaces_queued_duplicate_and_keeps_openings_unique() {
        let data = GameData::load();
        let queued = card(&data, "136844");
        let (mut game, mut state) = make(&data, vec![
            (card(&data, "87277"), Some(1), Some(2)),
            (queued.clone(), None, Some(2)),
        ]);
        push_invoked(&data, &mut game, &mut state, 0, queued.clone());
        assert_eq!(game.invoked[0][0].card.id_string(), queued.id_string());
        assert!(!game.openings.iter().any(|o| o.id_string() == queued.id_string()), "la invocada ya no sigue en la puja");
        let mut ids = HashSet::new();
        for o in &game.openings {
            assert!(ids.insert(o.id_string()), "sin ids repetidos en la puja: {:?}", game.openings.iter().map(|c| c.id_string()).collect::<Vec<_>>());
            assert!(!game.invoked.iter().flatten().any(|inv| inv.card.id_string() == o.id_string()), "la puja no repite cartas invocadas");
        }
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
        assert_eq!(stars_of(&data, &game, 0), 4, "4 base + 2 de absorcion");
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
        assert!(game.invoked[0].len() >= 1);
        let first = game.invoked[0][0].card.clone();
        assert_eq!(first.anime, "Grand Blue Dreaming");
        assert_eq!(first.anime, "Grand Blue Dreaming");
        assert!(ability_for(&data, &first, None).is_some());
        for inv in &game.invoked[0] {
            assert!(!game.openings.iter().any(|o| o.id_string() == inv.card.id_string()));
        }

        let (mut g2, mut s2) = make(&data, vec![(chisa.clone(), None, None), (anime_mate.clone(), None, None)]);
        g2.mana = [2, 3];
        g2.max_mana = [3, 3];
        push_invoked(&data, &mut g2, &mut s2, 0, chisa.clone());
        let mut rng2 = || 0.0f64;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &chisa, &mut rng2);
        assert_eq!(g2.max_mana, [4, 3]);
        assert_eq!(g2.mana, [3, 3]);
        assert!(g2.invoked[0].len() >= 2);
        assert_eq!(g2.invoked[0][0].card.id_string(), chisa.id_string());
        let second = g2.invoked[0][1].card.clone();
        assert_eq!(second.anime, "Grand Blue Dreaming");
        assert!(!g2.openings.iter().any(|o| o.id_string() == second.id_string()), "si estaba en una puja futura, sale de ella");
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

        let (mut g2, mut s2, _seed2) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        g2.results[0] = RoundResult { winner: None, price: None, unsold: false, ..Default::default() };
        g2.index = 1;
        let fiesta = card(&data, "mal-144582");
        g2.invoked[0].push(inv(&data, "mal-144582", 2));
        g2.invoked[1].push(inv(&data, "727", 3));
        let mut seen = HashSet::new();
        let cands: Vec<CardData> = data.characters.iter()
            .filter(|c| seen.insert(c.id_string()) && summonable_catalog(&data, &g2, c))
            .cloned().collect();
        let pos = cands.iter().position(|c| c.id_string() == "mal-175198").unwrap();
        let frac = (pos as f64 + 0.5) / cands.len() as f64;
        let mut rng2 = || frac;
        fire_join_effects(&data, &mut g2, &mut s2, 0, &fiesta, &mut rng2);
        assert_eq!(g2.invoked[0].len(), 2);
        assert_eq!(g2.invoked[0][1].card.id_string(), "mal-175198");
        assert!(g2.invoked[1].is_empty(), "la invocacion aleatoria de Sukuna tambien purga");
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
        let summoned = game.invoked[0][1].card.clone();
        assert!(!game.openings.iter().any(|o| o.id_string() == summoned.id_string()));
        assert!(ability_for(&data, &summoned, None).is_some());
        assert!(state.history.iter().any(|h| h.typ == "invoke" && h.name.as_deref() == Some(summoned.name.as_str())));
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
        game.max_items = 4;
        pendp(&mut state, "137080", "steal-one-star-men", 1, vec![("maxStars", 2)], "oncePerGame");
        let mut rng = lcg(seed);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(!game.results[1].stolen_makima, "la robada de hueco ocupa hueco");
        assert!(!game.results[1].slot_freed);
        assert_eq!(game.results[2].winner, Some(1));
        assert_eq!(game.slot_loss, [0, 0], "el rival no pierde hueco permanente");
        assert_eq!(max_items_for(&game, 1), 4);
        assert_eq!(slot_items_before(&game, 0, 3), 2, "Makima y la robada ocupan hueco");
        assert_eq!(slot_items_before(&game, 1, 3), 1, "solo la 5★ rival ocupa hueco");
        let t: Vec<String> = state.history.iter().map(|h| history_text(h, &["Ana".into(), "Beto".into()])).collect();
        assert!(!state.history.iter().any(|h| h.typ == "slot-loss"), "sin slot-loss");
        assert!(t.iter().any(|s| s.starts_with("Ronda 1") && s.contains("roba con")));

        // Ruta auto equivalente.
        let (mut g2, mut s2, seed2) = setup(&data, vec![
            (card(&data, "137080"), Some(0), 2),
            (card(&data, "126372"), Some(1), 2),
        ]);
        let mut rng2 = lcg(seed2);
        assert!(apply_auto_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2));
        assert_eq!(g2.results[1].winner, Some(0));
        assert!(!g2.results[1].stolen_makima);
        assert!(!g2.results[1].slot_freed);
        assert_eq!(g2.slot_loss, [0, 0]);
        assert!(s2.history.iter().any(|h| h.typ == "makima"));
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
            (card(&data, "89616"), Some(0), 4),
            (card(&data, "126372"), Some(1), 2),
        ]);
        pendp(&mut state, "89616", "move-up-to-3-stars", 2, vec![("maxStars", 3)], "oncePerGame");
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

        // Ahora solo puede elegir enemigos con menos estrellas que él; un aliado nunca es objetivo válido.
        let (mut g2, mut s2, _seed2) = setup(&data, vec![
            (card(&data, "89616"), Some(0), 4),
            (card(&data, "126372"), Some(0), 2),
        ]);
        pendp(&mut s2, "89616", "move-up-to-3-stars", 2, vec![("maxStars", 3)], "oncePerGame");
        let mut rng2 = lcg(seed);
        assert!(activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2).is_err(), "sin enemigos más débiles no se activa");
        assert_eq!(g2.mana[0], 9, "el rechazo no cobra maná");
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
        ]);
        g3.index = 0;
        let mut rng3 = || 0.0f64;
        assert!(apply_auto_ability(&custom, &mut g3, &mut s3, 0, 0, &mut rng3));
        assert_eq!(g3.invoked[0].len(), 1);
        assert_eq!(g3.invoked[0][0].card.id_string(), "87275");

        // invoke-random (pool previa) y random_pool_char también filtran sin habilidad.
        let mut data2 = GameData::load();
        let (mut g4, mut s4, _seed4) = setup(&data2, vec![
            (card(&data2, "mal-103409"), None, 0),
            (card(&data2, "87275"), None, 0),
            (card(&data2, "40"), Some(0), 2),
        ]);
        let mut rng4 = || 0.0f64;
        let picked = pool_invoke_candidate(&data2, &g4, 2, &mut rng4).unwrap();
        assert_eq!(picked.id_string(), "87275");
        let picked_future = random_pool_char(&data2, &g4, &mut rng4, &|c: &CardData| c.anime == "Tokyo Ghoul", None).unwrap();
        assert_eq!(picked_future.id_string(), "87275", "puede invocar a Kaneki si esta en una puja futura");
        push_invoked(&data2, &mut g4, &mut s4, 0, picked_future);
        assert!(!g4.openings.iter().any(|o| o.id_string() == "87275"), "y al invocarlo lo saca de la puja");
        let (g5, _s5, _seed5) = setup(&data2, vec![
            (card(&data2, "mal-103409"), None, 0),
            (card(&data2, "40"), Some(0), 2),
        ]);
        let picked_ok = random_pool_char(&data2, &g5, &mut rng4, &|c: &CardData| c.anime == "Tokyo Ghoul", None).unwrap();
        assert_eq!(picked_ok.id_string(), "87275");
        assert!(ability_for(&data2, &picked_ok, None).is_some());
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
        assert!(ability_for(&plain, &g6.invoked[0][0].card, None).is_some());
        assert!(!g6.openings.iter().any(|o| o.id_string() == g6.invoked[0][0].card.id_string()));
        assert_eq!(g6.money_bonus, [-5, 0]);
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
        assert!(activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut rng2).is_err(), "tras quint-win no se puede activar una manual");
        assert!(!g2.results[1].destroyed, "el rechazo no muta la partida");
        assert!(!s2.pending[0].is_empty(), "el rechazo conserva el pendiente");
        g2.instant_winner = None;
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
        assert!(game.results[1].petrified_by.is_some());
        assert_eq!(game.results[1].petrified_lost, 1);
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
            assert_eq!(data.base_stars("64771"), Some(2));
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

        #[test]
        fn batch_chrollo_always_four_without_kurapika() {
            let data = GameData::load();
            let (game, _) = own(&data, vec![c(&data, "58"), c(&data, "94")]);
            let chrollo = c(&data, "58");
            let r = RoundResult::default();
            assert_eq!(win_stars_value(&data, Some(&game), &chrollo, 0, Some(&r)), 4);
            let mut copied = r.clone();
            copied.copied_passive = Some("conditional-plus1-no-kurapika".to_string());
            assert_eq!(win_stars_value(&data, Some(&game), &chrollo, 0, Some(&copied)), 5);
        }

        #[test]
        fn batch_sanji_uses_real_base_stars() {
            let data = GameData::load();
            let sanji = c(&data, "305");
            assert_eq!(base_stars(&data, &sanji), 5);
            let (mut game, _) = own(&data, vec![sanji.clone()]);
            game.results[0].stars = None;
            let mut r = game.results[0].clone();
            assert_eq!(card_stars(&data, &game, &sanji, 0, &mut r), 5);
        }

        #[test]
        fn batch_koro_targetable_only_weaker_living_allies() {
            let data = GameData::load();
            let mut rng = || 0.5f64;
            let (mut game, mut state) = own(&data, vec![c(&data, "65643"), c(&data, "94"), c(&data, "40")]);
            game.results[0].stars = Some(5);
            game.results[1].stars = Some(2);
            game.results[2].stars = Some(5);
            game.mana[0] = 9;
            state.pending[0].push(pending("65643", "koro-teach", "Clase 3-E", &[], 2, "unlimited"));
            let ActivationOutcome::NeedsTargeting(t) = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() else {
                panic!("Koro debe abrir targeting");
            };
            assert!(card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(1), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(0), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(2), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, None, Some(0)));
            let mut picked = t.clone();
            picked.picks.push(1);
            assert!(!card_targetable_by_taunt(&data, &game, &state, &picked, 0, Some(1), None));
        }

        #[test]
        fn batch_wiz_invokes_alluka_usable_same_turn() {
            let data = GameData::load();
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-123868"), c(&data, "94"), c(&data, "40")]);
            game.results[1] = RoundResult::default();
            game.results[2].winner = Some(1);
            game.index = 0;
            game.mana[0] = 9;
            state.pending[0].push(pending("mal-123868", "pay5-invoke-ally", "Tienda de magia", &[("cost", 5), ("maxStars", 2)], 2, "unlimited"));
            let mut seen = HashSet::new();
            let cands: Vec<CardData> = data.characters.iter().enumerate()
                .filter(|(pos, c)| seen.insert(c.id_string())
                    && crate::state::base_stars_for_index(&data, *pos) <= 2
                    && summonable_catalog(&data, &game, c))
                .map(|(_, c)| c.clone()).collect();
            let pos = cands.iter().position(|c| c.id_string() == "mal-52425").expect("Alluka en catalogo");
            let frac = (pos as f64 + 0.5) / cands.len() as f64;
            let mut rng = || frac;
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
            assert_eq!(game.invoked[0].len(), 1);
            assert_eq!(game.invoked[0][0].card.id_string(), "mal-52425");
            assert!(state.pending[0].iter().any(|p| p.id == "mal-52425" && p.effect == "alluka-trade-revive"), "Alluka debe quedar disponible en el mismo turno");
        }
        #[test]
        fn batch_giyuu_water_damages_and_cures_burn() {
            let data = GameData::load();
            let mut rng = || 0.5f64;
            let (mut game, mut state) = own(&data, vec![c(&data, "130050"), c(&data, "40"), c(&data, "94")]);
            game.mana[0] = 9;
            game.results[0].stars = Some(3);
            game.results[1].winner = Some(1);
            game.results[1].stars = Some(4);
            game.results[2].winner = Some(1);
            game.results[2].stars = Some(2);
            game.results[0].burn_turns = 2;
            game.results[1].burn_turns = 3;
            game.results[2].burn_turns = 1;
            game.invoked[0].push(crate::state::InvokedCard { flags: Default::default(), card: c(&data, "17"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 3 });
            game.invoked[1].push(crate::state::InvokedCard { flags: Default::default(), card: c(&data, "40"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 3 });
            state.pending[0].push(pending("130050", "giyuu-water", "Respiración de agua", &[], 2, "unlimited"));
            let ActivationOutcome::NeedsTargeting(t) = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() else {
                panic!("Giyuu debe abrir targeting");
            };
            assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None));
            assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(0), None));
            assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(2), None));
            assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, None, Some(0)));
            let mut t = t;
            assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
            assert_eq!(stars_now(&data, &game, 1, 1), 1);
            assert_eq!(game.mana[0], 7);
            assert!(game.results.iter().all(|r| r.burn_turns == 0));
            assert!(game.invoked[0].iter().all(|inv| inv.burn_turns == 0));
            assert!(game.invoked[1].iter().all(|inv| inv.burn_turns == 0));
            assert!(matches!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng), Ok(ResolveOutcome::Done)));
            assert!(game.invoked[1][0].destroyed);
        }

        #[test]
        fn batch_teach_negation_does_not_rearm_manual_ability() {
            let data = GameData::load();
            let (mut game, mut state) = own(&data, vec![c(&data, "65643"), c(&data, "94")]);
            game.results[0].winner = Some(1);
            game.results[0].price = Some(1);
            game.results[0].stars = Some(5);
            state.negate_armed[0] = true;
            let mut rng = || 0.5f64;
            on_round_resolved(&data, &mut game, &mut state, 0, &mut rng);
            assert!(!state.negate_armed[0]);
            assert!(!state.pending[1].iter().any(|p| p.id == "65643"), "Koro comprado por el rival queda anulado");
            assert!(state.negated_manual_ids[1].contains(&"65643".to_string()));
            refresh_manual_pendings(&data, &game, &mut state);
            assert!(!state.pending[1].iter().any(|p| p.id == "65643"), "la habilidad anulada no reaparece al refrescar");
        }

        #[test]
        fn batch_azusa_invokes_random_male() {
            let data = GameData::load();
            let mut rng = || 0.5f64;
            let (mut game, mut state) = own(&data, vec![c(&data, "mal-145327"), c(&data, "17"), c(&data, "94")]);
            game.results[1] = RoundResult::default();
            game.results[2] = RoundResult::default();
            game.index = 0;
            assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
            assert_eq!(game.invoked[0].len(), 1);
            assert_eq!(game.invoked[0][0].card.gender, "Male");
            assert!(ability_for(&data, &game.invoked[0][0].card, None).is_some());
            assert!(!game.openings.iter().any(|o| o.id_string() == game.invoked[0][0].card.id_string()));
        }

        #[test]
        fn azusa_invokes_random_male_in_full_ability_deck() {
            let data = GameData::load();
            let catalog: Vec<CardData> = data.characters.iter()
                .filter(|c| ability_for(&data, c, None).is_some())
                .cloned().collect();
            let mut seed: u64 = 7;
            let mut rng = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
                seed as f64 / 4294967296.0
            };
            let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &GameOptions {
                count: Some(catalog.len()), max_items: Some(5), starting_money: Some(30), starting_mana: Some(5),
                mode: Some("blind".into()), clip_mode: Some("drop".into()), start_order: Some("loser".into()),
                ..Default::default()
            }).unwrap();
            let pos = game.openings.iter().position(|c| c.id_string() == "mal-145327").expect("Azusa en el mazo");
            game.index = pos;
            game.results[pos].winner = Some(0);
            game.results[pos].price = Some(1);
            let mut state = AbilityState::new();
            let mut rng2 = || 0.5f64;
            assert!(apply_auto_ability(&data, &mut game, &mut state, 0, pos, &mut rng2), "Azusa debe invocar con la baraja completa de habilidades");
            assert_eq!(game.invoked[0].len(), 1);
            let summoned = game.invoked[0][0].card.clone();
            assert_eq!(summoned.gender, "Male");
            assert!(ability_for(&data, &summoned, None).is_some());
            assert!(!game.openings.iter().any(|o| o.id_string() == summoned.id_string()), "la carta invocada no puede seguir en la puja");
        }
    }
}

#[cfg(test)]
mod lote23_tests {
    use super::*;
    use crate::state::*;

    fn c(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|x| x.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>)>, max_items: i64) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(x, _, _)| x.clone()).collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), max_items: Some(max_items), starting_money: Some(20), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        game.openings = cards.iter().map(|(x, _, _)| x.clone()).collect();
        game.results = cards.iter().map(|(_, w, s)| RoundResult {
            winner: *w,
            price: if w.is_some() { Some(1) } else { None },
            stars: *s,
            ..Default::default()
        }).collect();
        game.bids = vec![[1, 1]; cards.len()];
        game.mana = [9, 9];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        game.slot_loss = [0, 0];
        (game, AbilityState::new())
    }

    fn pend(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, limit: &str, params: &[(&str, i64)]) {
        let mut map = HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), *v); }
        state.pending[pid].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: effect.to_string(), desc: String::new(),
            mana: Some(mana), params: map, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut r)
    }

    #[test]
    fn sasuke_cuesta_cero_y_una_vez_por_partida() {
        let data = GameData::load();
        let ab = ability_for(&data, &c(&data, "13"), None).unwrap();
        assert_eq!(ab.mana, Some(0));
        assert_eq!(ab.limit, "oncePerGame");
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "13"), Some(0), Some(2)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 4);
        game.mana = [3, 3];
        pend(&mut state, 0, "13", "switch-team-self", 0, "oncePerGame", &[]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut || 0.5f64), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.mana[0], 3, "cuesta 0 de maná");
        assert!(has_used_once(&game.results[0], "switch-team-self"));
        pend(&mut state, 0, "13", "switch-team-self", 0, "oncePerGame", &[]);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut || 0.5f64).is_err());
    }

    #[test]
    fn freeza_hits_the_other_team_when_one_is_full() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "94"), Some(0), Some(3)),
            (c(&data, "94"), Some(0), Some(3)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 2);
        game.planet_destroyed = true;
        let mut rng = || 0.0f64; // siempre elige el primer candidato
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(game.slot_loss, [0, 1], "p0 lleno no puede perder hueco; cae p1");
        // Ambos llenos: nadie pierde.
        let (mut game2, mut state2) = setup(&data, vec![
            (c(&data, "94"), Some(0), Some(3)),
            (c(&data, "94"), Some(0), Some(3)),
            (c(&data, "94"), Some(1), Some(3)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 2);
        game2.planet_destroyed = true;
        end_of_round_with_rng(&data, &mut game2, &mut state2, &mut rng);
        assert_eq!(game2.slot_loss, [0, 0]);
    }

    #[test]
    fn makima_stolen_slots_and_empty_slot_limit() {
        let data = GameData::load();
        // Makima con el equipo lleno: roba solo del banquillo rival, no toca huecos rivales.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "137080"), Some(0), Some(2)),
            (c(&data, "mal-161470"), Some(1), Some(2)), // en hueco rival, base 2
            (c(&data, "126372"), Some(1), Some(2)),     // en banquillo rival, base 2
        ], 1);
        game.results[2].moved_from = Some(1);
        game.results[2].slot_freed = true;
        pend(&mut state, 0, "137080", "steal-one-star-men", 1, "oncePerGame", &[("maxStars", 2)]);
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[1].winner, Some(1), "sin hueco libre no roba la carta en hueco");
        assert_eq!(game.results[2].winner, Some(0), "pero sí la del banquillo");
        assert!(game.results[2].moved_from.is_some() && game.results[2].slot_freed);
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(slot_items_before(&game, 0, 3), 1, "solo Makima ocupa hueco");

        // Con hueco libre, la robada de hueco pasa a ocupar hueco propio.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "137080"), Some(0), Some(2)),
            (c(&data, "mal-161470"), Some(1), Some(2)),
            (c(&data, "126372"), Some(1), Some(2)),
        ], 4);
        game.results[2].moved_from = Some(1);
        game.results[2].slot_freed = true;
        pend(&mut state, 0, "137080", "steal-one-star-men", 1, "oncePerGame", &[("maxStars", 3)]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[1].winner, Some(0));
        assert!(!game.results[1].stolen_makima && !game.results[1].slot_freed);
        assert_eq!(game.results[2].winner, Some(0));
        assert_eq!(game.slot_loss, [0, 0]);
        assert_eq!(slot_items_before(&game, 0, 3), 2, "Makima + la robada de hueco");
        assert_eq!(slot_items_before(&game, 1, 3), 0);
    }

    #[test]
    fn kuroko_invoked_can_use_ghost_pass_once() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-18770"), Some(0), Some(2)), // Kagami
            (c(&data, "mal-3694"), Some(0), Some(4)),  // Freeza, manual de 3
            (c(&data, "94"), Some(1), None),
        ], 4);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0][0].card.id_string(), "mal-18769");
        let idx = state.pending[0].iter().position(|p| p.id == "mal-18769" && p.effect == "kuroko-discount").expect("Pase fantasma pendiente");
        let t = match activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        let mut t = t;
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].kuroko_discount, 1);
        assert_eq!(game.invoked[0][0].flags.get("once_kuroko-discount").copied(), Some(1));
        refresh_manual_pendings(&data, &game, &mut state);
        assert!(!state.pending[0].iter().any(|p| p.id == "mal-18769" && p.effect == "kuroko-discount"), "no reaparece tras usarse");
    }

    #[test]
    fn lote23_datos_y_habilidades_nuevas() {
        let data = GameData::load();
        assert_eq!(data.base_stars("81929"), Some(4));
        assert_eq!(ability_for(&data, &c(&data, "81929"), None).unwrap().mana, Some(2));
        assert_eq!(data.base_stars("64771"), Some(2));
        assert_eq!(data.base_stars("121104"), Some(3));
        assert_eq!(data.base_stars("3195"), Some(4));
        assert_eq!(data.base_stars("mal-117921"), Some(5));
        assert_eq!(data.base_stars("mal-2093"), Some(4));
        assert_eq!(data.base_stars("mal-142314"), Some(4));
        assert_eq!(data.base_stars("mal-2064"), Some(4));
        assert_eq!(data.base_stars("mal-4945"), Some(5));
        let meruem = ability_for(&data, &c(&data, "23277"), None).unwrap();
        assert_eq!(meruem.effect, "meruem-execute");
        assert_eq!(meruem.mana, Some(1));

        // Ai Hayasaka: repetible, paga 5€ y sube máximo y actual (sin llenar al máximo).
        let (mut game, mut state) = setup(&data, vec![(c(&data, "121104"), Some(0), Some(3)), (c(&data, "94"), Some(1), Some(3))], 4);
        game.starting_money = 11;
        game.max_mana = [3, 3];
        game.mana = [0, 0];
        let mut rng = || 0.5f64;
        for _ in 0..2 {
            pend(&mut state, 0, "121104", "pay5-mana-up", 0, "unlimited", &[("euros", 5)]);
            let i = state.pending[0].len() - 1;
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, i, &mut rng), Ok(ActivationOutcome::Direct)));
        }
        assert_eq!(game.max_mana[0], 5);
        assert_eq!(game.mana[0], 2);
        assert_eq!(saldo_before(&game, 0, game.results.len()), 0);
        pend(&mut state, 0, "121104", "pay5-mana-up", 0, "unlimited", &[("euros", 5)]);
        let i = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, i, &mut rng).is_err(), "sin saldo no se activa");

        // All Might: cara +5★ (1 vez), cruz deja 1★.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-117921"), Some(0), Some(5)), (c(&data, "94"), Some(1), Some(3))], 4);
        pend(&mut state, 0, "mal-117921", "allmight-coin", 1, "oncePerGame", &[("bonus", 5)]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut || 0.9f64), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 10);
        assert!(has_used_once(&game.results[0], "allmight-coin"));
        let pending_pos = state.pending[0].len();
        assert_eq!(pending_pos, 0, "se consume el pendiente");
        pend(&mut state, 0, "mal-117921", "allmight-coin", 1, "oncePerGame", &[("bonus", 5)]);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut || 0.9f64).is_err());
        let (mut g2, mut s2) = setup(&data, vec![(c(&data, "mal-117921"), Some(0), Some(9)), (c(&data, "94"), Some(1), Some(3))], 4);
        pend(&mut s2, 0, "mal-117921", "allmight-coin", 1, "oncePerGame", &[("bonus", 5)]);
        assert!(matches!(activate_manual_ability(&data, &mut g2, &mut s2, 0, 0, &mut || 0.1f64), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &g2, 0), 1);

        // Gohan: al entrar +1 maná máx/actual; manual 3 maná tira 1d6.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-2093"), Some(0), Some(4)), (c(&data, "94"), Some(1), Some(3))], 4);
        game.max_mana = [3, 3];
        game.mana = [3, 3];
        let ab = ability_for(&data, &c(&data, "mal-2093"), None).unwrap();
        apply_on_buy_instant(&data, &mut game, &mut state, 0, &c(&data, "mal-2093"), &ab, AutoReceiver::Slot(0), Some(0), 1, &mut rng);
        assert_eq!(game.max_mana[0], 4);
        assert_eq!(game.mana[0], 4);
        pend(&mut state, 0, "mal-2093", "gohan-roll", 3, "unlimited", &[("sides", 6)]);
        let i = state.pending[0].len() - 1;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, i, &mut || 0.5f64), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 8, "4 + 4 del 1d6");
        assert_eq!(game.mana[0], 1);

        // Escanor: 1d12 fija el total; 7+ da escudo.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-95985"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        apply_on_buy_instant(&data, &mut game, &mut state, 0, &c(&data, "mal-95985"), &ability_for(&data, &c(&data, "mal-95985"), None).unwrap(), AutoReceiver::Slot(0), Some(0), 1, &mut rng);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut || 0.75f64));
        assert_eq!(stars_of(&data, &game, 0), 10);
        assert!(game.results[0].shield);
        let (mut g2, mut s2) = setup(&data, vec![(c(&data, "mal-95985"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        assert!(apply_auto_ability(&data, &mut g2, &mut s2, 0, 0, &mut || 0.0f64));
        assert_eq!(stars_of(&data, &g2, 0), 1);
        assert!(!g2.results[0].shield);

        // Zeke: duplica sus estrellas e inflige 1 a todos los enemigos.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-142314"), Some(0), Some(4)), (c(&data, "94"), Some(1), Some(2)), (c(&data, "94"), Some(1), Some(1))], 4);
        pend(&mut state, 0, "mal-142314", "zeke-quake", 4, "unlimited", &[("mult", 2), ("damage", 1)]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 8);
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert!(game.results[2].destroyed);
        assert_eq!(game.mana[0], 5);

        // Mihawk: daño igual a sus estrellas actuales.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-2064"), Some(0), Some(7)), (c(&data, "94"), Some(1), Some(10))], 4);
        pend(&mut state, 0, "mal-2064", "mihawk-slash", 2, "unlimited", &[]);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 3);

        // Meruem: solo 1★; si la elimina, gana 1d6 estrellas.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "23277"), Some(0), Some(4)),
            (c(&data, "94"), Some(1), Some(1)),
            (c(&data, "94"), Some(1), Some(2)),
        ], 4);
        pend(&mut state, 0, "23277", "meruem-execute", 1, "unlimited", &[("targetStars", 1), ("sides", 6)]);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng).is_err(), "no vale 2★");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut || 0.5f64), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].destroyed);
        assert_eq!(stars_of(&data, &game, 0), 8, "4 + 4 del 1d6");

        // Feitan: 10 de daño repartido; 4★ no puede usarlo.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "3195"), Some(0), Some(4)), (c(&data, "94"), Some(1), Some(5))], 4);
        pend(&mut state, 0, "3195", "feitan-rain", 2, "unlimited", &[("damage", 10), ("maxStars", 3)]);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        game.results[0].stars = Some(3);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[1].destroyed, "5★ recibe 10 de daño");

        // Momo: escudo al entrar y +1 de coste permanente a una carta enemiga manual.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "222594"), Some(0), Some(2)),
            (c(&data, "mal-3694"), Some(1), Some(4)),
        ], 4);
        let momo = ability_for(&data, &c(&data, "222594"), None).unwrap();
        apply_on_buy_instant(&data, &mut game, &mut state, 0, &c(&data, "222594"), &momo, AutoReceiver::Slot(0), Some(0), 1, &mut rng);
        assert!(game.results[0].shield);
        pend(&mut state, 0, "222594", "cost-tax-enemy", 2, "unlimited", &[("tax", 1)]);
        let mut t = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[1].mana_tax, 1);
        assert_eq!(ability_mana_cost(&data, &c(&data, "mal-3694"), Some(&game.results[1])), 4);
        let mut p = PendingAbility { id: "mal-3694".into(), effect: "destroy-planet".into(), label: String::new(), desc: String::new(), mana: Some(3), params: HashMap::new(), limit: "unlimited".into(), trigger: "manual".into() };
        assert_eq!(pending_mana_cost(&data, &game, &state, 1, &p), 4);
        p.mana = Some(3);

        // Ochako bloquea que el rival mueva cartas de su equipo.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "137080"), Some(0), Some(2)),
            (c(&data, "89221"), Some(1), Some(2)),
            (c(&data, "mal-161470"), Some(1), Some(2)),
        ], 5);
        pend(&mut state, 0, "137080", "steal-one-star-men", 1, "oncePerGame", &[("maxStars", 2)]);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.results[2].winner, Some(1));

        // Jiraiya invoca a alguien de Naruto/Shippuden, no de Boruto.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "2423"), Some(0), Some(4)),
            (c(&data, "94"), Some(1), Some(3)),
            (c(&data, "17"), None, None),
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert!(matches!(game.invoked[0][0].card.anime.as_str(), "Naruto" | "Naruto: Shippuden"));

        // Violet y Komugi pasan a invocaciones/banquillo sin ocupan hueco.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "90169"), Some(0), Some(1)), (c(&data, "94"), Some(1), Some(3))], 4);
        assert!(is_untargetable(&data, &game.openings[0], &game.results[0]));
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(slot_items_before(&game, 0, 2), 0);

        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-14313"), Some(0), Some(1)),
            (c(&data, "94"), Some(1), Some(3)),
            (c(&data, "23277"), None, None),
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.openings[1].id_string(), "23277", "la siguiente carta es Meruem");
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);

        // Broly elimina solo enemigos con habilidad de más de 4 de maná.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-4945"), Some(0), Some(5)),
            (c(&data, "mal-10499"), Some(1), Some(6)), // Yuujirou: 10 maná
            (c(&data, "mal-3694"), Some(1), Some(4)),  // Freeza: 3 maná
            (c(&data, "90169"), Some(1), Some(2)),     // Violet: intocable
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert!(game.results[1].destroyed);
        assert!(!game.results[2].destroyed);
        assert!(!game.results[3].destroyed);

        // Todas las descripciones nuevas/cambiadas renderizan sin placeholders colgantes.
        for id in [
            "81929", "64771", "mal-3694", "124381", "89277", "89616", "90169", "23277", "mal-14313",
            "137080", "121104", "2423", "222594", "89221", "3195", "mal-117921", "mal-2093",
            "mal-95985", "mal-142314", "mal-2064", "mal-4945", "mal-22253", "mal-18769",
        ] {
            let ab = ability_for(&data, &c(&data, id), None).unwrap();
            assert!(!ab.desc.contains('{') && !ab.desc.contains('<'), "{id}: {}", ab.desc);
        }
        let sanji = ability_for(&data, &c(&data, "305"), None).unwrap().desc;
        assert!(sanji.starts_with("Pasiva: +1★ por mujer aliada y −1★ por mujer rival (mínimo 1)."), "desc Sanji: {sanji}");
        let yuu = ability_for(&data, &c(&data, "mal-10499"), None).unwrap().desc;
        assert!(yuu.starts_with("Y úntate el splash de chocolate\nEntra al yate y relájate\nY desnúdate"), "desc Yuujirou: {yuu}");
    }
}

#[cfg(test)]
mod lote24_tests {
    use super::*;
    use crate::state::*;

    fn c(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|x| x.id_string() == id).unwrap().clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, Option<i64>)>, max_items: i64) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(x, _, _)| x.clone()).collect();
        let mut seed: u64 = 7;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let opts = GameOptions { count: Some(cards.len()), max_items: Some(max_items), ..Default::default() };
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &opts).unwrap();
        game.openings = cards.iter().map(|(x, _, _)| x.clone()).collect();
        game.results = cards.iter().map(|(_, w, s)| RoundResult {
            winner: *w,
            price: if w.is_some() { Some(1) } else { None },
            stars: *s,
            ..Default::default()
        }).collect();
        game.bids = vec![[1, 1]; cards.len()];
        game.mana = [9, 9];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        game.slot_loss = [0, 0];
        (game, AbilityState::new())
    }

    fn pend(state: &mut AbilityState, pid: usize, id: &str, effect: &str, mana: i64, limit: &str, params: &[(&str, i64)]) {
        let mut map = HashMap::new();
        for (k, v) in params { map.insert(k.to_string(), *v); }
        state.pending[pid].push(PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: effect.to_string(), desc: String::new(),
            mana: Some(mana), params: map, limit: limit.to_string(), trigger: "manual".to_string(),
        });
    }

    fn stars_of(data: &GameData, game: &Game, index: usize) -> i64 {
        let pid = game.results[index].winner.or(game.results[index].destroyed_owner).unwrap_or(0);
        let mut r = game.results[index].clone();
        card_stars(data, game, &game.openings[index], pid, &mut r)
    }

    fn resolve_needs(data: &GameData, game: &mut Game, state: &mut AbilityState, pid: usize, idx: usize, rng: &mut dyn FnMut() -> f64) -> Targeting {
        match activate_manual_ability(data, game, state, pid, idx, rng).unwrap() {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("debe pedir objetivo"),
        }
    }

    #[test]
    fn lote24_datos_y_descripciones() {
        let data = GameData::load();
        for (id, st) in [("129571", 5), ("129572", 5), ("162722", 4), ("75", 5), ("1086", 5), ("2535", 4), ("222593", 3), ("mal-26", 4), ("mal-141624", 2)] {
            assert_eq!(data.base_stars(id), Some(st), "estrellas base de {id}");
        }
        assert_eq!(data.characters.len(), 634);
        assert_eq!(c(&data, "129572").name, "Rika (forma bestia)");
        let touji = ability_for(&data, &c(&data, "162722"), None).unwrap();
        assert_eq!(touji.effect, "rival-damage");
        assert_eq!(touji.mana, Some(0));
        assert_eq!(touji.params.get("damage").copied(), Some(3));
        assert_eq!(touji.limit, "oncePerGame");
        let aizen = ability_for(&data, &c(&data, "1086"), None).unwrap();
        assert_eq!((aizen.effect.as_str(), aizen.mana, aizen.limit.as_str()), ("aizen-hypnosis", Some(2), "oncePerGame"));
        assert_eq!(aizen.params.get("shield").copied(), Some(1));
        let minato = ability_for(&data, &c(&data, "2535"), None).unwrap();
        assert_eq!(minato.effect, "minato-rasengan");
        assert_eq!(minato.params.get("damage").copied(), Some(2));
        assert_eq!(ability_for(&data, &c(&data, "222593"), None).unwrap().label.as_deref(), Some("Turboabuela"));
        assert_eq!(ability_for(&data, &c(&data, "222593"), None).unwrap().effect, "double-stars");
        assert_eq!(ability_for(&data, &c(&data, "88349"), None).unwrap().limit, "oncePerRound");
        assert_eq!(ability_for(&data, &c(&data, "75"), None).unwrap().limit, "oncePerRound");
        assert_eq!(ability_for(&data, &c(&data, "mal-26"), None).unwrap().limit, "oncePerGame");
        for id in ["129571", "46484", "162722", "1662", "88349", "88348", "138101", "75", "1086", "2535", "mal-7467", "mal-26", "mal-148495", "222593", "129572"] {
            if let Some(ab) = ability_for(&data, &c(&data, id), None) {
                assert!(!ab.desc.contains('{') && !ab.desc.contains('<'), "{id}: {}", ab.desc);
            }
        }
    }

    #[test]
    fn lote24_yuuta_reiner_aina() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "129571"), Some(0), Some(5)), (c(&data, "94"), Some(1), Some(3))], 4);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), "129572");
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.invoked[0].len(), 1, "Rika no se duplica");

        let (mut game, mut state) = setup(&data, vec![(c(&data, "46484"), Some(0), Some(3)), (c(&data, "94"), Some(1), Some(3))], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].winner, Some(1), "Reiner pasa al rival");
        assert!(game.results[0].moved_from.is_none() && !game.results[0].slot_freed && !game.results[0].stolen_makima);
        assert_eq!(slot_items_before(&game, 0, 2), 0);
        assert_eq!(slot_items_before(&game, 1, 2), 2, "Reiner ocupa hueco en el rival");

        // Aina da +2★ al aliado vivo con menos★ sin contarse a sí misma.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-148495"), Some(0), Some(1)),
            (c(&data, "94"), Some(0), Some(2)),
            (c(&data, "94"), Some(0), Some(5)),
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 0), 1, "Aina no se buffea a sí misma");
        assert_eq!(stars_of(&data, &game, 1), 4, "el aliado de 2★ sube a 4★");
        assert_eq!(stars_of(&data, &game, 2), 5);
    }

    #[test]
    fn lote24_touji_gaara_eris_rudeus() {
        let data = GameData::load();
        let mut rng = || 0.5f64;
        // Touji: 0 maná, 3 daño, 1/partida.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "162722"), Some(0), Some(4)), (c(&data, "94"), Some(1), Some(4))], 4);
        pend(&mut state, 0, "162722", "rival-damage", 0, "oncePerGame", &[("damage", 3)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert_eq!(game.mana[0], 9);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert!(has_used_once(&game.results[0], "rival-damage"));
        pend(&mut state, 0, "162722", "rival-damage", 0, "oncePerGame", &[("damage", 3)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());

        // Gaara: 2 daño a un enemigo y se pone escudo.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "1662"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(4))], 4);
        pend(&mut state, 0, "1662", "gaara-sand", 2, "unlimited", &[("damage", 2), ("shield", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 2);
        assert!(game.results[0].shield, "Gaara gana escudo");
        assert_eq!(game.mana[0], 7);

        // Eris: +2★ una vez por ronda.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "88349"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        state.turn_round = 0;
        pend(&mut state, 0, "88349", "eris-bark", 1, "oncePerRound", &[("bonus", 2)]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 4);
        pend(&mut state, 0, "88349", "eris-bark", 1, "oncePerRound", &[("bonus", 2)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());
        state.turn_round = 1;
        pend(&mut state, 0, "88349", "eris-bark", 1, "oncePerRound", &[("bonus", 2)]);
        let idx = state.pending[0].len() - 1;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 6);

        // Rudeus: +2★ e invoca mujer de Mushoku; sin mujeres invocables falla.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "88348"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 6);
        for _ in 0..3 {
            pend(&mut state, 0, "88348", "rudeus-summon", 2, "unlimited", &[("bonus", 2)]);
            let idx = state.pending[0].len() - 1;
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng), Ok(ActivationOutcome::Direct)));
        }
        assert_eq!(stars_of(&data, &game, 0), 8);
        assert_eq!(game.invoked[0].len(), 3);
        assert!(game.invoked[0].iter().all(|i| i.card.anime == "Mushoku Tensei: Jobless Reincarnation" && i.card.gender == "Female"));
        let mana_before = game.mana[0];
        pend(&mut state, 0, "88348", "rudeus-summon", 2, "unlimited", &[("bonus", 2)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err(), "sin mujeres invocables no se usa");
        assert_eq!(game.mana[0], mana_before);
    }

    #[test]
    fn lote24_loid_ryuk_aizen() {
        let data = GameData::load();
        let mut rng = || 0.5f64;
        // Loid: baja a 1★ y roba la diferencia.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "138101"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(5))], 4);
        pend(&mut state, 0, "138101", "loid-steal", 4, "unlimited", &[("targetStars", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert_eq!(stars_of(&data, &game, 0), 6);
        assert_eq!(game.mana[0], 5);
        // Escudo absorbe: no roba.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "138101"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(5))], 4);
        game.results[1].shield = true;
        pend(&mut state, 0, "138101", "loid-steal", 4, "unlimited", &[("targetStars", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 0), 2, "no roba si el escudo absorbe");
        assert!(!game.results[1].shield);

        // Ryuk: 1d50; 13 elimina ignorándolo todo (inmortal, escudo, protección).
        let immortal = data.characters.iter().find(|x| has_effect(&data, x, "immortal")).unwrap().clone();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "75"), Some(0), Some(5)), (immortal.clone(), Some(1), Some(5))], 4);
        game.results[1].shield = true;
        game.results[1].protected = true;
        state.protected_ids[1].push(immortal.id_string());
        pend(&mut state, 0, "75", "ryuk-dice", 0, "oncePerRound", &[("sides", 50), ("targetRoll", 13)]);
        let mut thirteen = || 0.24f64; // 1 + floor(0.24*50) = 13
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut thirteen), Ok(ActivationOutcome::Direct)));
        assert!(game.results[1].destroyed, "Ryuk elimina aunque sea inmortal, con escudo y protección");
        assert!(game.results[1].flags.get("cookie").copied() != Some(1));
        // Una vez por ronda (aunque no salga 13).
        state.turn_round = 1;
        pend(&mut state, 0, "75", "ryuk-dice", 0, "oncePerRound", &[("sides", 50), ("targetRoll", 13)]);
        let mut low = || 0.0f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut low), Ok(ActivationOutcome::Direct)), "ronda 0 disponible");
        pend(&mut state, 0, "75", "ryuk-dice", 0, "oncePerRound", &[("sides", 50), ("targetRoll", 13)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut low).is_err(), "ronda 0 ya usada");

        // Aizen: escudo al entrar + inutiliza habilidad manual enemiga 1/partida.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "1086"), Some(0), Some(5)), (c(&data, "mal-3694"), Some(1), Some(4))], 4);
        let aizen_ab = ability_for(&data, &c(&data, "1086"), None).unwrap();
        apply_on_buy_instant(&data, &mut game, &mut state, 0, &c(&data, "1086"), &aizen_ab, AutoReceiver::Slot(0), Some(0), 1, &mut rng);
        assert!(game.results[0].shield);
        pend(&mut state, 0, "1086", "aizen-hypnosis", 2, "oncePerGame", &[("shield", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].flags.contains_key("abilityDisabled"));
        assert!(has_used_once(&game.results[0], "aizen-hypnosis"));
        pend(&mut state, 1, "mal-3694", "destroy-planet", 3, "oncePerGame", &[]);
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, 0, &mut rng).is_err(), "Freeza queda inutilizado");
    }

    #[test]
    fn lote24_minato_ken_perona_ging() {
        let data = GameData::load();
        let mut rng = || 0.5f64;
        // Minato: intocable, Rasengan 2 daño y +1★ si elimina.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "2535"), Some(0), Some(4)), (c(&data, "94"), Some(1), Some(2))], 4);
        assert!(is_untargetable(&data, &game.openings[0], &RoundResult::default()));
        pend(&mut state, 0, "2535", "minato-rasengan", 1, "unlimited", &[("damage", 2), ("bonus", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert!(game.results[1].destroyed);
        assert_eq!(stars_of(&data, &game, 0), 5);
        assert_eq!(game.mana[0], 8);

        // Ken Takakura: Turboabuela duplica ×2 1/partida.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "222593"), Some(0), Some(3)), (c(&data, "94"), Some(1), Some(3))], 4);
        pend(&mut state, 0, "222593", "double-stars", 1, "oncePerGame", &[("mult", 2)]);
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_of(&data, &game, 0), 6);
        pend(&mut state, 0, "222593", "double-stars", 1, "oncePerGame", &[("mult", 2)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());

        // Perona: 5 maná deja a 2 enemigos en hueco a 1★.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-7467"), Some(0), Some(2)),
            (c(&data, "94"), Some(1), Some(4)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 4);
        pend(&mut state, 0, "mal-7467", "perona-hollow", 5, "unlimited", &[("targetStars", 1), ("count", 2)]);
        let t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        let mut t = t;
        assert_eq!(t.remaining, 2);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 2, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 2), 1);
        assert_eq!(game.mana[0], 4);

        // Ging: intocable y +1★ a otra carta aliada, no a sí mismo, 1/partida.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "mal-26"), Some(0), Some(4)),
            (c(&data, "94"), Some(0), Some(2)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 4);
        assert!(is_untargetable(&data, &game.openings[0], &RoundResult::default()));
        pend(&mut state, 0, "mal-26", "ging-bless", 1, "oncePerGame", &[("bonus", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng).is_err(), "no puede darse a sí mismo");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 3);
        assert_eq!(stars_of(&data, &game, 0), 4);
        pend(&mut state, 0, "mal-26", "ging-bless", 1, "oncePerGame", &[("bonus", 1)]);
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());
    }
    #[test]
    fn lote24_multitarget_invoked_perona_and_minus_two() {
        let data = GameData::load();
        let mut rng = || 0.5f64;
        let inv_card = |stars: i64| InvokedCard { card: c(&data, "40"), stars: Some(stars), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0, flags: Default::default() };

        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-7467"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(4))], 4);
        game.invoked[1].push(inv_card(3));
        pend(&mut state, 0, "mal-7467", "perona-hollow", 5, "unlimited", &[("targetStars", 1), ("count", 2)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_invoked_target_mut(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert_eq!(game.invoked[1][0].stars, Some(1));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert_eq!(t.picks.len(), 2);

        let (mut game, mut state) = setup(&data, vec![(c(&data, "2754"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(4))], 4);
        game.invoked[1].push(inv_card(3));
        pend(&mut state, 0, "2754", "minus-two-enemies", 2, "unlimited", &[("damage", 1), ("count", 2), ("gain", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(matches!(resolve_invoked_target_mut(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert_eq!(game.invoked[1][0].stars, Some(2));
        assert_eq!(stars_of(&data, &game, 0), 3, "Doflamingo gana +1 una sola vez");
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 3);
        assert_eq!(stars_of(&data, &game, 0), 3, "no vuelve a ganar  en el segundo objetivo");
    }

    #[test]
    fn petrificado_libera_y_devuelve_estrellas_al_eliminar_emisor() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "16342"), Some(0), Some(4)),
            (c(&data, "40"), Some(1), Some(5)),
        ], 4);
        // Manual de Hancock: hombre rival a 1 y petrificado (pierde 4).
        pend(&mut state, 0, "16342", "hancock-stone", 2, "oncePerGame", &[("targetStars", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut || 0.5f64);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut || 0.5f64), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        assert_eq!(game.results[1].petrified_by.as_deref(), Some("16342"));
        assert_eq!(game.results[1].petrified_lost, 4);

        // Mientras Hancock viva: no puede usar habilidad ni ganar estrellas.
        pend(&mut state, 1, "40", "invoke-random-females", 0, "unlimited", &[]);
        // Usamos una habilidad manual real de Naruto (dice-stars auto no es manual); probamos guard con una pendiente cualquiera de Naruto.
        // En su lugar comprobamos el bloqueo de ganancia de estrellas con un buff y una pendiente manual existente.
        let (mut g2, mut s2) = setup(&data, vec![
            (c(&data, "16342"), Some(0), Some(4)),
            (c(&data, "mal-3694"), Some(1), Some(5)), // carta con habilidad manual
        ], 4);
        pend(&mut s2, 0, "16342", "hancock-stone", 2, "oncePerGame", &[("targetStars", 1)]);
        let mut t2 = resolve_needs(&data, &mut g2, &mut s2, 0, 0, &mut || 0.5f64);
        assert!(matches!(resolve_target(&data, &mut g2, &mut s2, &mut t2, 1, &mut || 0.5f64), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &g2, 1), 1);
        // Intento de ganar estrellas por un buff normal: sigue a 1.
        let mut r = g2.results[1].clone();
        add_card_stars(&data, &g2, &g2.openings[1], 1, &mut r, 5);
        g2.results[1] = r;
        assert_eq!(stars_of(&data, &g2, 1), 1, "petrificado no gana estrellas");
        // Sylphiette/Aina style recv_add_stars tambien se ignora.
        let target_card = g2.openings[1].clone();
        recv_add_stars(&data, &mut g2, &target_card, 1, AutoReceiver::Slot(1), 3);
        let mut inv = InvokedCard { card: c(&data, "mal-3694"), stars: Some(2), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0, flags: Default::default() };
        g2.invoked[1].push(inv);
        g2.petrified_invoked.push(("mal-3694".to_string(), "16342".to_string(), 1));
        recv_add_stars(&data, &mut g2, &c(&data, "mal-3694"), 1, AutoReceiver::Invoked(1, 0), 2);
        assert_eq!(invoked_stars_now(&data, &g2, &g2.invoked[1][0], 1), 1, "invocada petrificada tampoco gana estrellas");

        // Si Hancock es eliminada (aqui por muerte normal), el objetivo recupera sus 4 perdidas.
        game.results[1].petrified_by = Some("16342".to_string());
        game.results[1].petrified_lost = 4;
        game.results[1].stars = Some(1);
        let mut rng = || 0.5f64;
        game.results[0].stars = Some(4);
        assert!(clear_won_result(&data, &mut game, 0, &mut rng));
        assert!(game.results[1].petrified_by.is_none());
        assert_eq!(game.results[1].petrified_lost, 0);
        assert_eq!(stars_of(&data, &game, 1), 5, "1 + 4 perdidas");
        // La invocada petrificada liberada tambien se restaura (2 -> 1 +1).
        let _ = s2;
    }

    #[test]
    fn invocada_petrificada_se_libera_al_morir_emisor() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "16342"), Some(0), Some(4)),
            (c(&data, "94"), Some(1), Some(3)),
        ], 4);
        let mut inv = InvokedCard { card: c(&data, "mal-3694"), stars: Some(4), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0, flags: Default::default() };
        inv.stars = Some(1);
        game.invoked[1].push(inv);
        game.petrified_invoked.push(("mal-3694".to_string(), "16342".to_string(), 3));
        assert!(petrified_active_invoked(&game, &game.invoked[1][0]));
        let mut rng = || 0.5f64;
        assert!(clear_won_result(&data, &mut game, 0, &mut rng));
        assert!(!petrified_active_invoked(&game, &game.invoked[1][0]));
        assert_eq!(invoked_stars_now(&data, &game, &game.invoked[1][0], 1), 4);
        let _ = &mut state;
    }

    #[test]
    fn sylphiette_prefiere_mismo_anime_y_no_se_elige_a_si_misma() {
        let data = GameData::load();
        let mut rng = || 0.0f64;
        // Sin aliado de Mushoku: +1 a otro aliado; nunca a si misma.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "88346"), Some(0), Some(2)),
            (c(&data, "94"), Some(0), Some(2)),
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 1), 3, "aliado de otro anime +1");
        assert_eq!(stars_of(&data, &game, 0), 2, "Sylphiette no se buffea a si misma");
        // Con aliado de Mushoku: prefiere al del mismo anime y le da +2.
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "88346"), Some(0), Some(2)),
            (c(&data, "94"), Some(0), Some(2)),
            (c(&data, "88349"), Some(0), Some(2)),
        ], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 2), 4, "aliado de Mushoku +2");
        assert_eq!(stars_of(&data, &game, 1), 2, "aliado de otro anime intacto");
        assert_eq!(stars_of(&data, &game, 0), 2);
        // Sin aliados: no hace nada.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "88346"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(stars_of(&data, &game, 0), 2);
    }

    #[test]
    fn petrificado_bloquea_habilidad_y_la_libera_al_morir_hancock() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "16342"), Some(0), Some(4)),
            (c(&data, "mal-3694"), Some(1), Some(5)),
        ], 4);
        game.mana = [9, 9];
        pend(&mut state, 0, "16342", "hancock-stone", 2, "oncePerGame", &[("targetStars", 1)]);
        let mut t = resolve_needs(&data, &mut game, &mut state, 0, 0, &mut || 0.5f64);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut || 0.5f64), Ok(ResolveOutcome::Done)));
        assert_eq!(stars_of(&data, &game, 1), 1);
        pend(&mut state, 1, "mal-3694", "destroy-planet", 3, "oncePerGame", &[]);
        let idxp = state.pending[1].len() - 1;
        state.turn_active = 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 1, idxp, &mut || 0.5f64).is_err(), "petrificado no puede usar su habilidad");
        let mut rng = || 0.5f64;
        assert!(clear_won_result(&data, &mut game, 0, &mut rng), "Hancock eliminada");
        assert_eq!(stars_of(&data, &game, 1), 5, "recupera las 4 estrellas perdidas");
        let out = activate_manual_ability(&data, &mut game, &mut state, 1, idxp, &mut || 0.5f64);
        assert!(matches!(out, Ok(ActivationOutcome::Direct)), "al morir Hancock recupera la habilidad");
    }

    #[test]
    fn swap_edward_self_and_megumin_catalog() {
        let data = GameData::load();
        let mut rng = || 0.0f64;
        // Edward puede intercambiarse a si mismo por Roy Mustang (mismo anime, habilidad, fuera de la partida).
        let (mut game, mut state) = setup(&data, vec![(c(&data, "11"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        let t = Targeting { pid: 0, effect: "swap-one-anime".to_string(), label: String::new(), desc: String::new(), source_id: Some("11".to_string()), phase: None, params: HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() };
        let mut t = t;
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.openings[0].id_string(), "68", "Edward se convierte en Roy Mustang");
        assert_eq!(stars_of(&data, &game, 0), 2);
        // Megumin puede salir a Kazuma/Aqua/Darkness/Wiz aunque no estuvieran en las aperturas.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "89361"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        let mut t = Targeting { pid: 0, effect: "swap-one-anime".to_string(), label: String::new(), desc: String::new(), source_id: Some("11".to_string()), phase: None, params: HashMap::new(), mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new() };
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut t, 0, &mut rng), Ok(ResolveOutcome::Done)));
        let new_id = game.openings[0].id_string();
        assert!(matches!(new_id.as_str(), "89364" | "89362" | "89363" | "mal-123868"), "Megumin se intercambia por un Konosuba con habilidad: {new_id}");
        assert_eq!(game.openings[0].anime, "KONOSUBA -God's blessing on this wonderful world!");
    }

    #[test]
    fn yami_bonus_includes_himself_and_invoked() {
        let data = GameData::load();
        let mut rng = || 0.5f64;
        // Yami + un aliado de su mismo anime: la pareja incluye a Yami.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-1375"), Some(0), Some(2)), (c(&data, "mal-1378"), Some(0), Some(1))], 4);
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 0), 12, "Yami + Kaiba comparten Yu-Gi-Oh!");
        assert_eq!(game.results[0].flags.get("exodiaDone").copied(), Some(1));
        // Pareja entre invocadas del equipo.
        let (mut game, mut state) = setup(&data, vec![(c(&data, "mal-1375"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        for id in ["40", "727"] {
            game.invoked[0].push(InvokedCard { card: c(&data, id), stars: Some(1), star_delta: 0, bonus_points: 0, shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0, flags: Default::default() });
        }
        end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
        assert_eq!(stars_of(&data, &game, 0), 12, "dos invocadas del mismo anime activan Exodia");
    }

    #[test]
    fn ochako_enters_invoked_without_slot() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "89221"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))], 4);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.results[0].moved_from, Some(0));
        assert!(game.results[0].slot_freed);
        assert_eq!(slot_items_before(&game, 0, 2), 0, "Ochako ya no ocupa hueco");
        assert!(ochako_alive(&data, &game, 0));
    }

    #[test]
    fn misato_invocada_usa_estratega_y_las_acciones_quedan_en_el_trace() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![
            (c(&data, "94"), Some(0), Some(2)),
            (c(&data, "246"), Some(1), Some(3)),
        ], 4);
        game.mana = [9, 9];
        push_invoked(&data, &mut game, &mut state, 0, c(&data, "1259"));
        assert_eq!(game.invoked[0].len(), 1);
        let idx = state.pending[0].iter().position(|p| p.id == "1259" && p.effect == "bless-lowest-ally").expect("Estratega pendiente");
        let trace_before = state.trace.len();
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut || 0.5f64), Ok(ActivationOutcome::Direct)));
        assert_eq!(stars_now(&data, &game, 0, 0), 4, "el aliado de menos estrellas gana +2");
        assert_eq!(game.mana[0], 8);
        assert!(state.trace.len() > trace_before, "la accion queda registrada en el trace");
        assert!(state.trace.iter().any(|l| l.contains("PULSA habilidad") && l.contains("1259")));
        assert!(state.trace.iter().any(|l| l.contains("mana") && l.contains("9/3")), "diff de mana: {:?}", state.trace);
        // Un fallo tambien queda registrado con su motivo.
        let before = state.trace.len();
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 99, &mut || 0.5f64).is_err());
        assert!(state.trace.len() > before);
        assert!(state.trace.iter().any(|l| l.contains("ERROR:")));
    }

}

#[cfg(test)]
mod audit_consistency_tests {
    use super::*;

    #[test]
    fn manual_ability_descriptions_are_registered_in_manual_effects() {
        let data = GameData::load();
        for (id, a) in data.abilities.iter().chain(data.baked_abilities.iter()) {
            let desc = a.desc.as_deref().unwrap_or("").to_lowercase();
            if desc.contains("cuando quieras") {
                assert!(
                    MANUAL_EFFECTS.contains(&a.effect.as_str()),
                    "la habilidad {id} ({}) se describe como manual pero falta en MANUAL_EFFECTS",
                    a.effect
                );
            }
        }
    }

    #[test]
    fn every_manual_effect_has_effect_info() {
        let data = GameData::load();
        for effect in MANUAL_EFFECTS {
            assert!(data.effect_info.contains_key(*effect), "falta effect_info para {effect}");
        }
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
        let ishigami = card(&data, "121102");
        let (mut game, mut state, seed_state) = setup(&data, vec![(card(&data, "121102"), Some(0), 2), (card(&data, "94"), Some(1), 2)]);
        game.team_bonus_slots = [0, 2];
        let before = max_items_for(&game, 1);
        pend(&mut state, 0, "121102", "social-pressure", 3, "oncePerGame");
        let mut rng = lcg(seed_state);
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).unwrap();
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.slot_loss, [0, 1], "el rival pierde 1 hueco real");
        assert_eq!(max_items_for(&game, 1), before - 1);
        assert_eq!(game.mana, [0, 3]);
        assert!(has_used_once(&game.results[0], "social-pressure"));

        pend(&mut state, 0, "121102", "social-pressure", 3, "oncePerGame");
        game.mana = [9, 3];
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err(), "1/partida: la segunda se rechaza");
        assert_eq!(game.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&game, 1), before - 1);
        assert_eq!(game.mana, [9, 3], "no paga mana si ya se uso");

        let (mut game2, mut state2, seed2) = setup(&data, vec![(card(&data, "94"), Some(1), 2)]);
        game2.team_bonus_slots = [0, 2];
        let before2 = max_items_for(&game2, 1);
        push_invoked(&data, &mut game2, &mut state2, 0, ishigami.clone());
        pend(&mut state2, 0, "121102", "social-pressure", 3, "oncePerGame");
        let mut rng2 = lcg(seed2);
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).unwrap();
        assert!(matches!(out2, ActivationOutcome::Direct), "Ishigami invocado tambien presiona");
        assert_eq!(game2.slot_loss, [0, 1]);
        assert_eq!(max_items_for(&game2, 1), before2 - 1);
        pend(&mut state2, 0, "121102", "social-pressure", 3, "oncePerGame");
        game2.mana = [9, 9];
        assert!(activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).is_err(), "1/partida invocada");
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
mod invariants_fuzz_tests {
    use super::*;
    use crate::state::*;

    fn next_rand(state: &mut u64) -> f64 {
        *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn fuzz_trial(data: &GameData, catalog: &[CardData], seed: u64) -> Result<(), String> {
        let mut rng_state = seed.max(1);
        let mut rng = || next_rand(&mut rng_state);
        let mode = if seed % 2 == 0 { "blind" } else { "spoken" };
        let opts = GameOptions {
            count: Some(12),
            starting_money: Some(20),
            starting_mana: Some(5),
            mode: Some(mode.to_string()),
            clip_mode: Some("drop".to_string()),
            start_order: Some("loser".to_string()),
            max_items: Some(5),
            pool_label: Some("Solo habilidades".to_string()),
        };
        let mut game = create_game(&["Ana", "Beto"], (seed % 2) as usize, catalog, &mut rng, &opts)
            .map_err(|e| format!("seed {seed}: create_game: {e}"))?;
        let mut state = AbilityState::new();
        let mut target: Option<Targeting> = None;
        let mut target_attempts = 0usize;
        let fail = |seed: u64, step: usize, e: &str, game: &Game, state: &AbilityState| {
            format!("seed {seed} paso {step}: {e}\n{}", serde_json::to_string(&(game, state)).unwrap_or_default())
        };
        for step in 0..300usize {
            if let Err(e) = check_invariants(data, &game, &state) {
                return Err(fail(seed, step, &e, &game, &state));
            }
            if game.finished || auction_over(&game) { break; }
            let idx = game.index;
            if idx >= game.results.len() { break; }
            if let Some(mut t) = target.take() {
                target_attempts += 1;
                if target_attempts > 24 {
                    // Cancelar como el boton de la UI: devuelve el man� pagado.
                    if t.mana_cost > 0 && !state.is_unlimited[t.pid] && t.pid <= 1 {
                        game.mana[t.pid] = (game.mana[t.pid] + t.mana_cost).min(game.max_mana[t.pid].max(1));
                    }
                    target_attempts = 0;
                    continue;
                }
                let invoked_owner = 1 - t.pid;
                let invoked_len = game.invoked[invoked_owner].len();
                let use_invoked = invoked_len > 0 && rng() < 0.35;
                let res = if use_invoked {
                    let j = ((rng() * invoked_len as f64).floor() as usize).min(invoked_len - 1);
                    resolve_invoked_target_mut(data, &mut game, &mut state, &mut t, j, &mut rng)
                } else {
                    let i = ((rng() * game.openings.len() as f64).floor() as usize).min(game.openings.len() - 1);
                    resolve_target(data, &mut game, &mut state, &mut t, i, &mut rng)
                };
                match res {
                    Ok(ResolveOutcome::Done) => {
                        let mut next = state.auto_targeting.take();
                        if next.is_none() && rng() < 0.4 {
                            let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                            next = state.auto_targeting.take();
                        }
                        target = next;
                        target_attempts = 0;
                    }
                    Ok(ResolveOutcome::KeepTargeting) => target = Some(t),
                    Err(_) => target = Some(t),
                }
                continue;
            }
            if !is_resolved(&game.results[idx]) {
                if game.mode == "blind" {
                    let mut bids = [0i64; 2];
                    for pid in 0..2 {
                        if can_player_win(&game, pid, idx) {
                            let saldo = saldo_before(&game, pid, idx).max(1);
                            bids[pid] = 1 + (rng() * saldo as f64).floor() as i64;
                        }
                    }
                    game.bids[idx] = bids;
                    resolve_blind_round(data, &mut game, &mut state, &mut rng);
                    target = state.auto_targeting.take();
                    if target.is_none() && rng() < 0.5 {
                        let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                        target = state.auto_targeting.take();
                    }
                } else {
                    let can0 = can_player_win(&game, 0, idx);
                    let can1 = can_player_win(&game, 1, idx);
                    let winner = if rng() < 0.15 { None }
                        else if can0 && can1 { Some(if rng() < 0.5 { 0 } else { 1 }) }
                        else if can0 { Some(0) } else if can1 { Some(1) } else { None };
                    let ok = match winner {
                        Some(pid) => {
                            let saldo = saldo_before(&game, pid, idx).max(1);
                            let amount = clamp_bid(&game, pid, idx, 1.0 + (rng() * saldo as f64).floor(), 1, false);
                            game.bids[idx][pid] = amount;
                            record_winner(&mut game, pid, idx, false)
                        }
                        None => mark_unsold(&mut game, idx),
                    };
                    if ok {
                        on_round_resolved(data, &mut game, &mut state, idx, &mut rng);
                        end_of_round_with_rng(data, &mut game, &mut state, &mut rng);
                        refresh_manual_pendings(data, &game, &mut state);
                        target = state.auto_targeting.take();
                        if target.is_none() && rng() < 0.4 {
                            let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                            target = state.auto_targeting.take();
                        }
                    }
                }
                continue;
            }
            let active = state.turn_active;
            if active < 2 && !state.pending[active].is_empty() && rng() < 0.6 {
                let pi = ((rng() * state.pending[active].len() as f64).floor() as usize).min(state.pending[active].len() - 1);
                let cost = pending_mana_cost(data, &game, &state, active, &state.pending[active][pi]);
                let mana_ok = state.is_unlimited[active] || game.mana[active] >= cost;
                let can_now = can_use_ability_now(&game, &state, active, &state.pending[active][pi].effect);
                let source_ok = !pending_source_destroyed(&game, active, &state.pending[active][pi].id);
                if mana_ok && can_now && source_ok && rng() < 0.75 {
                    match activate_manual_ability(data, &mut game, &mut state, active, pi, &mut rng) {
                        Ok(ActivationOutcome::NeedsTargeting(t)) => {
                            target = Some(t);
                            target_attempts = 0;
                        }
                        Ok(ActivationOutcome::Direct) => {
                            target = state.auto_targeting.take();
                            if target.is_none() && rng() < 0.3 {
                                let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                                target = state.auto_targeting.take();
                            }
                        }
                        Err(_) => {}
                    }
                    continue;
                }
            }
            if active < 2 && !state.turn_passed[active] {
                if rng() < 0.15 {
                    if discard_nanami(data, &mut game, &mut state, active, &mut rng).is_some() && rng() < 0.3 {
                        let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                    }
                } else if pass_turn_phase(data, &mut game, &mut state, active, &mut rng) {
                    if rng() < 0.25 {
                        let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                    }
                }
                target = state.auto_targeting.take();
            } else {
                let _ = auto_pass_phase(data, &mut game, &mut state, &mut rng);
                target = state.auto_targeting.take();
            }
        }
        check_invariants(data, &game, &state).map_err(|e| format!("seed {seed} final: {e}"))
    }

    #[test]
    fn random_legal_actions_keep_invariants_200_seeds() {
        let data = GameData::load();
        let catalog: Vec<CardData> = data.characters.iter().filter(|c| data.abilities.contains_key(&c.id_string())).cloned().collect();
        for trial in 1..=200u64 {
            let seed = 0x9E3779B97F4A7C15u64.wrapping_mul(trial) ^ trial.wrapping_mul(0xBF58476D1CE4E5B9);
            if let Err(e) = fuzz_trial(&data, &catalog, seed) {
                panic!("fuzz invariantes: {e}");
            }
        }
    }
}


#[cfg(test)]
mod highlight_targets_tests {
    use super::*;
    use crate::state::{create_game, GameOptions, RoundResult};

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).expect("card").clone()
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64, bool)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = cards.iter().map(|(c, _, _, _)| c.clone()).collect();
        let mut rng = || 0.42f64;
        let mut game = create_game(&["A", "B"], 0, &catalog, &mut rng, &GameOptions { count: Some(cards.len()), ..Default::default() }).unwrap();
        for (i, (c, winner, stars, taunt)) in cards.into_iter().enumerate() {
            game.openings[i] = c;
            game.results[i] = RoundResult { winner, price: Some(1), stars: Some(stars), taunt, ..Default::default() };
        }
        (game, AbilityState::new())
    }

    fn tgt(pid: usize, effect: &str, source_id: &str) -> Targeting {
        Targeting {
            pid, effect: effect.to_string(), label: String::new(), desc: String::new(),
            source_id: Some(source_id.to_string()), phase: None, params: std::collections::HashMap::new(),
            mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new(),
        }
    }

    #[test]
    fn highlights_respect_star_limits_and_side() {
        let data = GameData::load();
        let (game, state) = setup(&data, vec![
            (card(&data, "89277"), Some(0), 3, false),
            (card(&data, "40"), Some(1), 3, false),
            (card(&data, "94"), Some(1), 4, false),
        ]);
        let t = tgt(0, "garou-hunt", "89277");
        assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None), "3 estrellas entra en el limite");
        assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(2), None), "4 estrellas supera el limite");
        assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 0, Some(0), None), "el propio aliado no es objetivo rival");
    }

    #[test]
    fn highlights_respect_relative_stars_and_taunt() {
        let data = GameData::load();
        let (mut game, state) = setup(&data, vec![
            (card(&data, "71933"), Some(0), 4, false),
            (card(&data, "40"), Some(1), 3, false),
            (card(&data, "94"), Some(1), 2, false),
        ]);
        let mut t = tgt(0, "karma-sting", "71933");
        assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None));
        assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(2), None));
        game.results[1].taunt = true;
        t.params.insert("count".to_string(), 1);
        assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None), "el provocador sigue siendo objetivo valido");
        assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(2), None), "con provocador activo el resto no se ilumina");
    }

    #[test]
    fn highlights_exact_star_requirement() {
        let data = GameData::load();
        let (game, state) = setup(&data, vec![
            (card(&data, "23277"), Some(0), 4, false),
            (card(&data, "40"), Some(1), 1, false),
            (card(&data, "94"), Some(1), 2, false),
        ]);
        let t = tgt(0, "meruem-execute", "23277");
        assert!(card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(1), None));
        assert!(!card_targetable_by_taunt(&data, &game, &state, &t, 1, Some(2), None));
    }
}


#[cfg(test)]
mod auction_place_tests {
    use super::*;
    use crate::state::{create_game, init_auction, record_winner, GameOptions};

    fn game(data: &GameData) -> Game {
        let mut rng = || 0.42f64;
        create_game(&["A", "B"], 0, &data.characters[..8].to_vec(), &mut rng, &GameOptions { count: Some(4), ..Default::default() }).unwrap()
    }

    #[test]
    fn turn_bids_must_raise_and_only_on_your_turn() {
        let data = GameData::load();
        let mut g = game(&data);
        let st = AbilityState::new();
        assert!(init_auction(&mut g));
        assert!(auction_place_bid(&data, &mut g, &st, 1, 1).is_err(), "no es el turno del jugador 2");
        assert!(crate::state::auction_pass(&g, 0).is_err(), "no puede plantarse sin pujar");
        assert_eq!(auction_place_bid(&data, &mut g, &st, 0, 0).unwrap(), 1);
        let a = g.auction.clone().unwrap();
        assert_eq!((a.turn, a.leader, a.amount), (1, Some(0), 1));
        assert!(auction_place_bid(&data, &mut g, &st, 1, 1).is_err(), "hay que superar la puja");
        assert_eq!(auction_place_bid(&data, &mut g, &st, 1, 3).unwrap(), 3);
        let a = g.auction.clone().unwrap();
        assert_eq!((a.turn, a.leader, a.amount), (0, Some(1), 3));
        assert!(auction_place_bid(&data, &mut g, &st, 0, 3).is_err());
        assert_eq!(crate::state::auction_pass(&g, 0).unwrap(), (1, 3));
        g.bids[0][1] = 3;
        assert!(record_winner(&mut g, 1, 0, false));
        assert!(g.auction.is_none());
    }

    #[test]
    fn infinite_accepts_normal_bid_or_9999() {
        let data = GameData::load();
        let mut g = game(&data);
        let mut st = AbilityState::new();
        st.active_infinite[0] = true;
        assert!(init_auction(&mut g));
        assert_eq!(auction_place_bid(&data, &mut g, &st, 0, 4).unwrap(), 4, "Infinito desactivado puja normal");
        assert_eq!(auction_place_bid(&data, &mut g, &st, 1, 5).unwrap(), 5);
        assert_eq!(auction_place_bid(&data, &mut g, &st, 0, 9999).unwrap(), 9999, "Infinito activado manda 9999");
    }

    #[test]
    fn bid_phase_abilities_need_auction_turn() {
        let data = GameData::load();
        let mut g = game(&data);
        let st = AbilityState::new();
        assert!(init_auction(&mut g));
        assert!(can_use_ability_now(&g, &st, 0, "peek-next"));
        assert!(!can_use_ability_now(&g, &st, 1, "peek-next"), "fuera de turno no");
        assert!(!can_use_ability_now(&g, &st, 0, "saitama-punch"), "fuera de fase tampoco");
        g.auction.as_mut().unwrap().turn = 1;
        assert!(!can_use_ability_now(&g, &st, 0, "peek-next"));
        assert!(can_use_ability_now(&g, &st, 1, "win-current-auction"));
        g.auction = None;
        assert!(can_use_ability_now(&g, &st, 0, "peek-next"), "sin puja por turnos (local) se mantiene");
        assert!(can_use_ability_now(&g, &st, 1, "peek-next"));
    }
}


#[cfg(test)]
mod roll_faces_tests {
    use super::*;
    use crate::state::{create_game, GameOptions};

    #[test]
    fn naruto_rolls_keep_both_dice_faces() {
        let data = GameData::load();
        let naruto = data.characters.iter().find(|c| c.id_string() == "17").expect("Naruto").clone();
        let filler = data.characters.iter().find(|c| c.id_string() == "94").expect("filler").clone();
        let mut seed = 7u64;
        let mut rng = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223) & 0xFFFF_FFFF;
            seed as f64 / 4294967296.0
        };
        let cards = vec![naruto.clone(), filler.clone()];
        let mut game = create_game(&["Ana", "Beto"], 0, &cards, &mut rng, &GameOptions { count: Some(2), ..Default::default() }).unwrap();
        game.openings = cards;
        game.results[0].winner = Some(0);
        game.results[0].stars = Some(2);
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        let mut state = AbilityState::new();
        let mut seq = [0.1f64, 0.6f64];
        let mut pos = 0usize;
        let mut roll_rng = || { let v = seq[pos.min(1)]; pos += 1; v };
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut roll_rng));
        let h = state.history.iter().rev().find(|e| e.typ == "dice").expect("historial de dado");
        assert_eq!(h.rolls, vec![1, 4], "guarda las dos caras individuales");
        assert_eq!(h.roll, Some(5));
        assert_eq!(h.sides, Some(6));
        assert_eq!(points_for_player(&data, &mut game, 0), 7, "2 + 1 + 4");
    }

    #[test]
    fn old_history_without_rolls_still_deserializes() {
        let json = r#"{"type":"dice","round":1,"roll":5,"sides":6,"dice":1}"#;
        let h: HistoryEntry = serde_json::from_str(json).expect("compatibilidad");
        assert!(h.rolls.is_empty());
    }
}

#[cfg(test)]
mod regresion_8_fixes_tests {
    use super::*;
    use crate::state::*;

    fn c(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|x| x.id_string() == id).expect("carta").clone()
    }

    fn setup(data: &GameData, entries: Vec<(CardData, Option<usize>, Option<i64>)>) -> (Game, AbilityState) {
        let catalog: Vec<CardData> = entries.iter().map(|(card, _, _)| card.clone()).collect();
        let mut rng = || 0.42f64;
        let mut game = create_game(&["Ana", "Beto"], 0, &catalog, &mut rng, &GameOptions { count: Some(entries.len()), ..Default::default() }).unwrap();
        for (i, (card, winner, stars)) in entries.into_iter().enumerate() {
            game.openings[i] = card;
            game.results[i] = RoundResult { winner, price: Some(2), stars, ..Default::default() };
        }
        (game, AbilityState::new())
    }

    fn pending(id: &str, effect: &str, mana: i64, limit: &str) -> PendingAbility {
        PendingAbility {
            id: id.to_string(), effect: effect.to_string(), label: String::new(), desc: String::new(),
            mana: Some(mana), params: std::collections::HashMap::new(),
            limit: limit.to_string(), trigger: "manual".to_string(),
        }
    }

    fn invoked(card: CardData, stars: i64) -> InvokedCard {
        InvokedCard {
            card, stars: Some(stars), star_delta: 0, bonus_points: 0, shield: false, destroyed: false,
            zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0, flags: Default::default(),
        }
    }

    fn targeting(pid: usize, effect: &str, source: &str) -> Targeting {
        Targeting {
            pid, effect: effect.to_string(), label: String::new(), desc: String::new(),
            source_id: Some(source.to_string()), phase: None, params: Default::default(),
            mana_cost: 0, first_index: Some(0), remaining: 1, picks: Vec::new(),
        }
    }

    #[test]
    fn hisoka_steals_low_star_invoked_but_not_high_star() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "31"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(2))]);
        let low = c(&data, "mal-725");
        game.invoked[1].push(invoked(low.clone(), 1));
        let t = targeting(0, "steal-up-to-3-stars", "31");
        let mut rng = || 0.3f64;
        resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng).expect("roba invocada de 1 estrella");
        assert_eq!(game.invoked[1].len(), 0);
        assert_eq!(game.invoked[0].len(), 1);
        assert_eq!(game.invoked[0][0].card.id_string(), low.id_string());

        let high = c(&data, "62");
        game.invoked[1].push(invoked(high, 5));
        assert!(resolve_invoked_target(&data, &mut game, &mut state, &t, 0, &mut rng).is_err());
        assert_eq!(game.invoked[1].len(), 1);
    }

    #[test]
    fn orochimaru_uses_catalog_pool_and_resets_new_character() {
        let data = GameData::load();
        let orochi = c(&data, "mal-2455");
        let (mut game, mut state) = setup(&data, vec![
            (orochi.clone(), Some(0), Some(4)),
            (c(&data, "40"), Some(0), Some(99)),
        ]);
        game.results[1].price = Some(2);
        game.results[1].shield = true;
        game.results[1].flags.insert("old".to_string(), 1);
        game.mana = [10, 3];
        state.pending[0].push(pending("mal-2455", "transform-own", 2, "oncePerGame"));

        let candidates: Vec<CardData> = data.characters.iter().filter(|cand| {
            let id = cand.id_string();
            let base = data.characters.iter().position(|x| x.id_string() == id).map(|pos| crate::state::base_stars_for_index(&data, pos)).unwrap_or(0);
            let ab = ability_for(&data, cand, None);
            base >= 3 && ab.is_some() && !already_summoned_or_owned(&game, &id) && !game.openings.iter().any(|o| o.id_string() == id)
        }).cloned().collect();
        let wanted_pos = candidates.iter().position(|cand| {
            ability_for(&data, cand, None).map(|ab| MANUAL_EFFECTS.contains(&ab.effect.as_str())).unwrap_or(false)
        }).expect("hay candidato manual en catalogo");
        let wanted = candidates[wanted_pos].clone();
        let frac = (wanted_pos as f64 + 0.5) / candidates.len() as f64;
        let mut rng = || frac;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("transforma");
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.openings[1].id_string(), wanted.id_string());
        assert_eq!(game.results[1].winner, Some(0));
        assert_eq!(game.results[1].price, Some(2));
        assert!(game.results[1].stars.is_none(), "se recalculan las estrellas base del nuevo personaje");
        assert!(!game.results[1].shield);
        assert!(game.results[1].flags.is_empty());
        assert!(!state.pending[0].iter().any(|p| p.id == "mal-2455"), "Orochimaru consumido");
        assert!(state.pending[0].iter().any(|p| p.id == wanted.id_string()), "habilidad manual del nuevo personaje");
    }

    #[test]
    fn ichigo_reduces_mana_and_max_mana() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "124382"), Some(0), Some(2)), (c(&data, "94"), Some(1), Some(3))]);
        let mut rng = || 0.5f64;
        assert!(apply_auto_ability(&data, &mut game, &mut state, 0, 0, &mut rng));
        assert_eq!(game.max_mana, [3, 2]);
        assert_eq!(game.mana, [3, 2]);
    }

    #[test]
    fn zenitsu_free_still_counts_rival_one_euro() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "129131"), Some(0), Some(2)), (c(&data, "40"), Some(1), Some(3))]);
        game.results[0].price = Some(0);
        game.results[1].price = Some(1);
        let mut rng = || 0.5f64;
        on_round_resolved(&data, &mut game, &mut state, 1, &mut rng);
        let mut r = game.results[0].clone();
        assert_eq!(card_stars(&data, &game, &game.openings[0], 0, &mut r), 7);
        assert_eq!(game.results[0].flags.get("zenitsuGranted"), Some(&1));

        let (mut game2, mut state2) = setup(&data, vec![(c(&data, "129131"), Some(0), Some(2)), (c(&data, "40"), Some(1), Some(3))]);
        game2.results[0].price = Some(0);
        game2.results[1].price = Some(0);
        on_round_resolved(&data, &mut game2, &mut state2, 1, &mut rng);
        let mut r2 = game2.results[0].clone();
        assert_eq!(card_stars(&data, &mut game2.clone(), &game2.openings[0], 0, &mut r2), 2);
        assert!(!game2.results[0].flags.contains_key("zenitsuGranted"));
    }

    #[test]
    fn levi_deletes_invoked_and_shield_absorbs_once() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "45627"), Some(0), Some(3))]);
        game.invoked[1].push(invoked(c(&data, "94"), 3));
        game.invoked[1][0].shield = true;
        game.mana = [9, 3];
        state.pending[0].push(pending("45627", "delete-random-rival", 0, "unlimited"));
        let mut rng = || 0.0f64;
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("levi escudo");
        assert!(!game.invoked[1][0].shield);
        assert!(!game.invoked[1][0].destroyed);

        state.pending[0].push(pending("45627", "delete-random-rival", 0, "unlimited"));
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("levi borra");
        assert!(game.invoked[1][0].destroyed);

        let (mut game2, mut state2) = setup(&data, vec![(c(&data, "45627"), Some(0), Some(3))]);
        game2.invoked[1].push(invoked(c(&data, "94"), 3));
        state2.protected_ids[1].push("94".to_string());
        game2.mana = [9, 3];
        state2.pending[0].push(pending("45627", "delete-random-rival", 0, "unlimited"));
        activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng).expect("levi protegida");
        assert!(!game2.invoked[1][0].destroyed);
    }

    #[test]
    fn roy_and_aki_invoked_can_use_abilities() {
        let data = GameData::load();
        let mut rng = || 0.5f64;

        let (mut game, mut state) = setup(&data, vec![(c(&data, "94"), Some(0), Some(2)), (c(&data, "40"), Some(1), Some(3))]);
        game.invoked[0].push(invoked(c(&data, "68"), 4));
        game.mana = [9, 3];
        state.pending[0].push(pending("68", "flame-alchemy", 0, "unlimited"));
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("Roy invocado puede activar");
        let mut t = match out { ActivationOutcome::NeedsTargeting(t) => t, _ => panic!("esperaba objetivo") };
        resolve_target(&data, &mut game, &mut state, &mut t, 1, &mut rng).expect("Roy quema objetivo");
        assert_eq!(game.results[1].stars, Some(1), "3-2 estrellas");

        let (mut game2, mut state2) = setup(&data, vec![(c(&data, "94"), Some(0), Some(2))]);
        game2.invoked[0].push(invoked(c(&data, "137081"), 2));
        game2.invoked[1].push(invoked(c(&data, "40"), 4));
        game2.mana = [9, 3];
        state2.pending[0].push(pending("137081", "demon-hunt", 0, "unlimited"));
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng).expect("Aki invocado puede activar");
        let t2 = match out2 { ActivationOutcome::NeedsTargeting(t) => t, _ => panic!("esperaba objetivo") };
        resolve_invoked_target(&data, &mut game2, &mut state2, &t2, 0, &mut rng).expect("Aki golpea invocada");
        assert_eq!(game2.invoked[0][0].stars, Some(1), "Aki se quema 1 estrella");
        assert_eq!(game2.invoked[1][0].stars, Some(2), "objetivo pierde 2 estrellas");
    }

    #[test]
    fn mai_invoked_switches_image_once_per_game() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(c(&data, "94"), Some(0), Some(2))]);
        game.invoked[0].push(invoked(c(&data, "127222"), 2));
        game.mana = [9, 3];
        state.pending[0].push(pending("127222", "expand-team-slot", 0, "unlimited"));
        let mut rng = || 0.5f64;
        activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("Mai invocada");
        assert_eq!(game.team_bonus_slots[0], 1);
        assert_eq!(game.invoked[0][0].flags.get("bunnyForm"), Some(&1));
        let entries = collection_entries(&game, 0);
        let inv_entry = entries.iter().find(|e| e.index.is_none()).expect("entrada invocada");
        assert!(inv_entry.result.bunny_form);

        state.pending[0].push(pending("127222", "expand-team-slot", 0, "unlimited"));
        let second = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(second.is_err());
        assert_eq!(game.team_bonus_slots[0], 1);
    }
}


#[cfg(test)]
mod linked_pool_tests {
    use super::*;

    #[test]
    fn rudeus_linked_pool_lists_mushoku_women_with_abilities() {
        let data = GameData::load();
        let rudeus = data.characters.iter().find(|c| c.id_string() == "88348").expect("Rudeus");
        let ids: std::collections::HashSet<String> = linked_pool_candidates(&data, rudeus).iter().map(|c| c.id_string()).collect();
        for expected in ["88350", "88349", "88346"] {
            assert!(ids.contains(expected), "falta {expected} en {ids:?}");
        }
        assert_eq!(ids.len(), 3, "Rudeus solo enlaza mujeres de Mushoku con habilidad: {ids:?}");
        assert!(!ids.contains("88348"));
    }

    #[test]
    fn linked_pool_for_quints_and_naruto() {
        let data = GameData::load();
        let quints_pool: Vec<String> = data.characters.iter().find(|c| ability_for(&data, c, None).map(|a| a.effect == "invoke-quints").unwrap_or(false)).map(|c| linked_pool_candidates(&data, c).iter().map(|x| x.id_string()).collect()).unwrap_or_default();
        for id in ["mal-161470", "126372", "126373", "126374", "126375"] {
            assert!(quints_pool.contains(&id.to_string()), "falta {id} en {quints_pool:?}");
        }
        let naruto_card = data.characters.iter().find(|c| ability_for(&data, c, None).map(|a| a.effect == "invoke-naruto").unwrap_or(false)).expect("carta invoke-naruto");
        let pool = linked_pool_candidates(&data, naruto_card);
        assert!(!pool.is_empty());
        assert!(pool.iter().all(|c| (c.anime == "Naruto" || c.anime == "Naruto: Shippuden") && ability_for(&data, c, None).is_some()));
    }
}

#[cfg(test)]
mod invoked_manual_tests {
    use super::*;
    use crate::state::*;

    fn card(data: &GameData, id: &str) -> CardData {
        data.characters.iter().find(|c| c.id_string() == id).expect("carta").clone()
    }

    fn inv(c: &CardData, stars: Option<i64>) -> InvokedCard {
        InvokedCard {
            flags: Default::default(), card: c.clone(), stars, star_delta: 0, bonus_points: 0,
            shield: false, destroyed: false, zt_rolled: false, taunt: false, poisoned: false, burn_turns: 0,
        }
    }

    fn setup(data: &GameData, cards: Vec<(CardData, Option<usize>, i64)>) -> (Game, AbilityState) {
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
            game.results[i] = RoundResult { winner: *w, price: Some(1), unsold: false, stars: Some(*stars), ..Default::default() };
        }
        game.mana = [3, 3];
        game.max_mana = [3, 3];
        game.money_bonus = [0, 0];
        let _ = data;
        (game, AbilityState::new())
    }

    fn pend(state: &mut AbilityState, id: &str, effect: &str, mana: i64, params: &[(&str, i64)], limit: &str) {
        state.pending[0].push(PendingAbility {
            id: id.to_string(),
            effect: effect.to_string(),
            label: String::new(),
            desc: String::new(),
            mana: Some(mana),
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            limit: limit.to_string(),
            trigger: "manual".to_string(),
        });
    }

    #[test]
    fn magic_donut_and_yumeko_work_from_invoked_sources() {
        let data = GameData::load();
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "23602"), Some(2)));
        pend(&mut state, "23602", "magic-donut", 0, &[], "oncePerGame");
        let mut rng = || 0.1f64;
        let out = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("Shinobu invocada puede usar Donut mágico");
        assert!(matches!(out, ActivationOutcome::Direct));
        assert_eq!(game.money_bonus, [-5, 0]);
        assert_eq!(game.max_mana, [4, 3]);
        assert_eq!(game.mana, [4, 3]);
        assert_eq!(game.invoked[0][0].flags.get("once_magic-donut"), Some(&1));
        assert!(!pending_source_destroyed(&game, 0, "23602"));
        // Límite oncePerGame en la fuente invocada: no cobra ni muta al fallar.
        pend(&mut state, "23602", "magic-donut", 0, &[], "oncePerGame");
        game.mana = [9, 3];
        let before_money = game.money_bonus;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.mana, [9, 3]);
        assert_eq!(game.money_bonus, before_money);

        let (mut game2, mut state2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game2.invoked[0].push(inv(&card(&data, "121889"), Some(2)));
        pend(&mut state2, "121889", "yumeko-roll", 1, &[("sides", 13), ("needed", 13), ("stars", 10)], "unlimited");
        let mut rng2 = || 0.99f64;
        let out2 = activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng2).expect("Yumeko invocada puede tirar");
        assert!(matches!(out2, ActivationOutcome::Direct));
        assert_eq!(game2.invoked[0][0].stars, Some(12));
        assert!(game2.invoked[0][0].shield);
        assert_eq!(game2.mana, [2, 3]);
    }

    #[test]
    fn invoked_self_and_support_manuals_work() {
        let data = GameData::load();
        // self-taunt invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "89363"), Some(4)));
        pend(&mut state, "89363", "self-taunt", 1, &[], "unlimited");
        let mut rng = || 0.5f64;
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.invoked[0][0].taunt);
        assert_eq!(game.mana, [2, 3]);

        // taunt-burn-random invocada, con límite oncePerGame.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 4)]);
        game.invoked[0].push(inv(&card(&data, "2072"), Some(2)));
        game.mana = [5, 3];
        pend(&mut state, "2072", "taunt-burn-random", 2, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.invoked[0][0].taunt);
        assert_eq!(game.results[0].burn_turns, 3);
        assert_eq!(game.invoked[0][0].flags.get("once_taunt-burn-random"), Some(&1));
        assert_eq!(game.mana, [3, 3]);
        pend(&mut state, "2072", "taunt-burn-random", 2, &[], "oncePerGame");
        game.mana = [9, 3];
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.mana, [9, 3]);

        // destroy-planet invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "mal-3694"), Some(4)));
        game.mana = [9, 3];
        pend(&mut state, "mal-3694", "destroy-planet", 3, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.planet_destroyed);
        assert_eq!(game.invoked[0][0].flags.get("once_destroy-planet"), Some(&1));
        assert_eq!(game.mana, [6, 3]);
        pend(&mut state, "mal-3694", "destroy-planet", 3, &[], "oncePerGame");
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.mana, [6, 3]);

        // anti-magic y star-platinum invocadas.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "123285"), Some(2)));
        pend(&mut state, "123285", "anti-magic", 1, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(state.manual_cost_plus, [0, 1]);
        assert_eq!(game.invoked[0][0].flags.get("once_anti-magic"), Some(&1));
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "4003"), Some(2)));
        pend(&mut state, "4003", "star-platinum", 1, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(state.silenced, [false, true]);
        assert_eq!(state.next_purchase_star_penalty, [0, 1]);
        assert_eq!(game.invoked[0][0].flags.get("once_star-platinum"), Some(&1));

        // extend-slots y clean-destroyed invocadas.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.results[1].destroyed = true;
        game.results[1].destroyed_owner = Some(1);
        game.results[1].winner = None;
        game.invoked[0].push(inv(&card(&data, "mal-187463"), Some(2)));
        let before_max = game.max_items;
        pend(&mut state, "mal-187463", "clean-destroyed", 0, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.invoked[0][0].flags.get("once_clean-destroyed"), Some(&1));
        assert!(!game.results[1].destroyed);
        assert!(game.results[1].unsold);
        let (mut game2, mut state2) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game2.invoked[0].push(inv(&card(&data, "176754"), Some(2)));
        pend(&mut state2, "176754", "extend-slots", 0, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game2, &mut state2, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game2.max_items, before_max + 1);
        assert_eq!(game2.invoked[0][0].flags.get("once_extend-slots"), Some(&1));

        // protect-all-destroy-self invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 2), (card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "89363"), Some(4)));
        game.max_items = 2;
        pend(&mut state, "89363", "protect-all-destroy-self", 1, &[("shield", 1)], "unlimited");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(state.protected_ids[0].contains(&"40".to_string()));
        assert!(state.protected_ids[0].contains(&"89363".to_string()));
        assert!(game.invoked[0][0].destroyed);
        assert!(!game.results[0].destroyed);
    }

    #[test]
    fn invoked_stat_manuals_work() {
        let data = GameData::load();
        let mut rng = || 0.5f64;

        // double-stars invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "46490"), Some(3)));
        game.mana = [5, 3];
        pend(&mut state, "46490", "double-stars", 2, &[("mult", 2)], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.invoked[0][0].stars, Some(6));
        assert_eq!(game.invoked[0][0].flags.get("starMult"), Some(&2));
        assert_eq!(game.invoked[0][0].flags.get("once_double-stars"), Some(&1));
        assert_eq!(game.mana, [3, 3]);
        pend(&mut state, "46490", "double-stars", 2, &[("mult", 2)], "oncePerGame");
        game.mana = [9, 3];
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.invoked[0][0].stars, Some(6));
        assert_eq!(game.mana, [9, 3]);

        // titan-form invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "46494"), Some(2)));
        game.mana = [5, 3];
        pend(&mut state, "46494", "titan-form", 3, &[("mult", 3)], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.invoked[0][0].stars, Some(6));
        assert_eq!(game.invoked[0][0].flags.get("once_titan-form"), Some(&1));
        assert_eq!(game.mana, [2, 3]);

        // roll-stars-shield invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "mal-10499"), Some(2)));
        game.mana = [12, 3];
        pend(&mut state, "mal-10499", "roll-stars-shield", 10, &[("stars", 67), ("shield", 1)], "unlimited");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.invoked[0][0].stars, Some(69));
        assert!(game.invoked[0][0].shield);
        assert_eq!(game.mana, [2, 3]);

        // bankai invocada: acumula usos y respeta oncePerRound.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "5"), Some(2)));
        game.mana = [9, 3];
        state.turn_round = 0;
        for _ in 0..2 {
            pend(&mut state, "5", "bankai", 1, &[("extraMana", 0)], "unlimited");
            let i = state.pending[0].len() - 1;
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, i, &mut rng), Ok(ActivationOutcome::Direct)));
        }
        assert_eq!(game.invoked[0][0].stars, Some(5));
        assert_eq!(game.invoked[0][0].flags.get("bankaiUses"), Some(&2));
        assert_eq!(state.turn_round, 0);
        assert!(game.invoked[0][0].flags.get(&format!("round_bankai")).is_some());
        let mana_before = game.mana;
        pend(&mut state, "5", "bankai", 1, &[("extraMana", 0)], "oncePerRound");
        let idx = state.pending[0].len() - 1;
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, idx, &mut rng).is_err());
        assert_eq!(game.mana, mana_before);
        assert_eq!(game.invoked[0][0].stars, Some(5));
    }

    #[test]
    fn invoked_aoe_and_targeting_manuals_work() {
        let data = GameData::load();
        let mut rng = || 0.0f64;

        // explosion-both invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 4)]);
        game.invoked[0].push(inv(&card(&data, "89361"), Some(2)));
        pend(&mut state, "89361", "explosion-both", 1, &[("canHitUntargetable", 1)], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[0].destroyed);
        assert_eq!(game.invoked[0][0].flags.get("once_explosion-both"), Some(&1));
        assert_eq!(game.mana, [2, 3]);
        pend(&mut state, "89361", "explosion-both", 1, &[("canHitUntargetable", 1)], "oncePerGame");
        game.mana = [9, 3];
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.mana, [9, 3]);

        // galaxy-impact invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 5)]);
        game.invoked[0].push(inv(&card(&data, "mal-8064"), Some(4)));
        game.mana = [9, 3];
        pend(&mut state, "mal-8064", "galaxy-impact", 5, &[("damage", 3)], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[0].stars, Some(2));
        assert_eq!(game.invoked[0][0].flags.get("once_galaxy-impact"), Some(&1));
        assert_eq!(game.mana, [4, 3]);

        // crush-below invocada.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 2)]);
        game.invoked[0].push(inv(&card(&data, "53901"), Some(5)));
        game.mana = [9, 3];
        pend(&mut state, "53901", "crush-below", 5, &[("starsLimit", 3)], "unlimited");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.results[0].destroyed);
        assert_eq!(game.mana, [4, 3]);

        // retumbar y newgate-quake invocadas.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 4)]);
        game.invoked[0].push(inv(&card(&data, "40882"), Some(2)));
        pend(&mut state, "40882", "retumbar", 2, &[], "unlimited");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[0].stars, Some(3));
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(1), 5), (card(&data, "94"), Some(1), 5)]);
        game.invoked[0].push(inv(&card(&data, "2751"), Some(4)));
        pend(&mut state, "2751", "newgate-quake", 2, &[("count", 2), ("damage", 3)], "unlimited");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[0].stars, Some(2));
        assert_eq!(game.results[1].stars, Some(2));

        // law-swap invocada: activa, marca y resuelve el intercambio.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), Some(0), 4), (card(&data, "94"), Some(1), 2)]);
        game.invoked[0].push(inv(&card(&data, "13767"), Some(3)));
        game.mana = [9, 3];
        pend(&mut state, "13767", "law-swap", 3, &[], "oncePerGame");
        let mut targeting = match activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).expect("Law invocado") {
            ActivationOutcome::NeedsTargeting(t) => t,
            _ => panic!("Law debe pedir objetivo"),
        };
        assert_eq!(game.invoked[0][0].flags.get("once_law-swap"), Some(&1));
        assert_eq!(game.mana, [6, 3]);
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut targeting, 1, &mut rng), Ok(ResolveOutcome::KeepTargeting)));
        assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut targeting, 0, &mut rng), Ok(ResolveOutcome::Done)));
        assert_eq!(game.results[0].winner, Some(1));
        assert_eq!(game.results[1].winner, Some(0));
    }

    #[test]
    fn invoked_summon_team_and_misc_manuals_work() {
        let data = GameData::load();
        let mut rng = || 0.0f64;

        // invoke-pikachu, invoke-puck, invoke-sukuna invocadas.
        for (src_id, effect, cost, summoned_id) in [
            ("mal-2473", "invoke-pikachu", 0, "mal-3891"),
            ("88572", "invoke-puck", 1, "mal-137541"),
            ("127212", "invoke-sukuna", 2, "mal-175198"),
        ] {
            let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
            game.invoked[0].push(inv(&card(&data, src_id), Some(2)));
            game.mana = [5, 3];
            pend(&mut state, src_id, effect, cost, &[], "oncePerGame");
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)), "{effect} desde invocada");
            assert_eq!(game.invoked[0].len(), 2, "{effect} invoca sin perder la fuente");
            assert_eq!(game.invoked[0][0].card.id_string(), src_id);
            assert_eq!(game.invoked[0][1].card.id_string(), summoned_id);
            assert_eq!(game.invoked[0][0].flags.get(&format!("once_{effect}")), Some(&1));
            let _ = cost;
        }

        // send-last-won con Usopp invocado.
        let (mut game, mut state) = setup(&data, vec![
            (card(&data, "40"), Some(0), 2),
            (card(&data, "94"), Some(1), 3),
            (card(&data, "62"), Some(0), 3),
        ]);
        game.invoked[0].push(inv(&card(&data, "724"), Some(2)));
        pend(&mut state, "724", "send-last-won", 0, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[2].winner, Some(1));
        assert_eq!(game.results[2].moved_from, Some(0));
        assert!(game.results[2].slot_freed);
        assert_eq!(game.invoked[0][0].card.id_string(), "724");

        // switch-team-self con Sasuke invocado.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "13"), Some(2)));
        pend(&mut state, "13", "switch-team-self", 0, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert!(game.invoked[0].is_empty());
        assert_eq!(game.invoked[1].len(), 1);
        assert_eq!(game.invoked[1][0].card.id_string(), "13");
        assert_eq!(game.invoked[1][0].flags.get("once_switch-team-self"), Some(&1));
        pend(&mut state, "13", "switch-team-self", 0, &[], "oncePerGame");
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 1, &mut rng).is_err());
        assert_eq!(game.invoked[1].len(), 1);

        // transform-five con Gintoki invocado.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        game.invoked[0].push(inv(&card(&data, "672"), Some(2)));
        game.mana = [5, 3];
        pend(&mut state, "672", "transform-five", 2, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_ne!(game.invoked[0][0].card.id_string(), "672");
        assert_eq!(game.invoked[0][0].stars, Some(5));
        assert_eq!(game.invoked[0][0].flags.get("once_transform-five"), Some(&1));
        assert_eq!(game.mana, [3, 3]);

        // win-current-auction con Gojou invocado.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "40"), None, 1)]);
        game.invoked[0].push(inv(&card(&data, "127691"), Some(2)));
        pend(&mut state, "127691", "win-current-auction", 1, &[], "oncePerGame");
        assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng), Ok(ActivationOutcome::Direct)));
        assert_eq!(game.results[0].winner, Some(0));
        assert_eq!(game.invoked[0][0].flags.get("once_win-current-auction"), Some(&1));
    }

    #[test]
    fn failed_manual_activation_rolls_back_mana_and_state() {
        let data = GameData::load();
        let untargetable = data.characters.iter().find(|c| has_effect(&data, c, "untargetable-enter-invoked")).expect("carta no objetivo").clone();
        // delete-cheapest-rival pasa el precheck (hay carta eliminable) pero falla al resolver (no objetivo): no debe cobrar.
        let (mut game, mut state) = setup(&data, vec![(untargetable, Some(1), 3)]);
        pend(&mut state, "73935", "delete-cheapest-rival", 2, &[], "unlimited");
        let results_before = game.results.clone();
        let events_before = state.events.len();
        let history_before = state.history.len();
        let mut rng = || 0.5f64;
        let err = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(err.is_err());
        assert_eq!(game.mana, [3, 3], "un error no consume maná");
        assert_eq!(state.pending[0].len(), 1, "el pendiente sigue disponible");
        assert_eq!(state.events.len(), events_before);
        assert_eq!(state.history.len(), history_before);
        assert_eq!(game.results.len(), results_before.len());
        assert_eq!(game.results[0].winner, results_before[0].winner);
        assert!(!game.results[0].destroyed);

        // magic-donut invocada con límite ya usado: falla sin cobrar ni marcar nada nuevo.
        let (mut game, mut state) = setup(&data, vec![(card(&data, "94"), Some(1), 3)]);
        pend(&mut state, "23602", "magic-donut", 1, &[], "oncePerGame");
        let game_before = game.clone();
        let r = activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng);
        assert!(r.is_err());
        assert_eq!(game.mana, game_before.mana);
        assert_eq!(game.max_mana, game_before.max_mana);
        assert_eq!(game.money_bonus, game_before.money_bonus);
        assert_eq!(state.pending[0].len(), 1);
    }

    #[test]
    fn quint_win_uses_current_round_and_blocks_actions_and_targets() {
        let data = GameData::load();
        let ids = ["mal-161470", "126372", "126373", "126374", "126375"];
        let mut cards: Vec<(CardData, Option<usize>, i64)> = ids.iter().map(|id| (card(&data, id), Some(0), 2)).collect();
        cards.push((card(&data, "94"), Some(1), 3));
        let (mut game, mut state) = setup(&data, cards);
        game.index = 4;
        assert_eq!(refresh_quint_win(&mut game, &mut state), Some(0));
        let entry = state.history.iter().rev().find(|h| h.typ == "quint-win").expect("historial quint-win");
        assert_eq!(entry.round, game.index as i64 + 1);
        assert_eq!(entry.round, 5);
        assert_eq!(game.instant_winner, Some(0));

        assert!(!can_use_ability_now(&game, &state, 0, "magic-donut"));
        assert!(!can_use_ability_now(&game, &state, 0, "peek-next"));
        pend(&mut state, "23602", "magic-donut", 0, &[], "oncePerGame");
        let mut rng = || 0.5f64;
        let mana_before = game.mana;
        let events_before = state.events.len();
        assert!(activate_manual_ability(&data, &mut game, &mut state, 0, 0, &mut rng).is_err());
        assert_eq!(game.mana, mana_before);
        assert_eq!(state.events.len(), events_before);
        assert_eq!(state.pending[0].len(), 1);
        assert!(!has_usable_manual(&data, &game, &state, 0));

        let stars_before = game.results[5].stars;
        let mut target = Targeting {
            pid: 0, effect: "rival-damage".to_string(), label: String::new(), desc: String::new(),
            source_id: Some("mal-4318".to_string()), phase: None, params: std::collections::HashMap::new(),
            mana_cost: 0, first_index: None, remaining: 0, picks: Vec::new(),
        };
        assert!(resolve_target(&data, &mut game, &mut state, &mut target, 5, &mut rng).is_err());
        assert_eq!(game.results[5].stars, stars_before);
        assert!(!game.results[5].destroyed);

        game.invoked[1].push(inv(&card(&data, "94"), Some(3)));
        let inv_stars = game.invoked[1][0].stars;
        assert!(resolve_invoked_target_mut(&data, &mut game, &mut state, &mut target, 0, &mut rng).is_err());
        assert_eq!(game.invoked[1][0].stars, inv_stars);
        assert!(!game.invoked[1][0].destroyed);
    }
}

#[cfg(test)]
mod kaguya_link_tests {
    use super::*;

    #[test]
    fn kaguya_and_miyuki_link_each_other() {
        let data = GameData::load();
        let kaguya = data.characters.iter().find(|c| c.id_string() == "120649").expect("Kaguya");
        let miyuki = data.characters.iter().find(|c| c.id_string() == "121101").expect("Miyuki");
        let k: Vec<String> = linked_pool_candidates(&data, kaguya).iter().map(|c| c.id_string()).collect();
        let m: Vec<String> = linked_pool_candidates(&data, miyuki).iter().map(|c| c.id_string()).collect();
        assert_eq!(k, vec!["121101".to_string()]);
        assert_eq!(m, vec!["120649".to_string()]);
    }
}
