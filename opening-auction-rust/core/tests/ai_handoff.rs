//! Regression: a full AI team must still pass the ability phase to a player
//! who acquires the final cards, in both spoken and blind auctions.
use oa_core::{GameData, CardData};
use oa_core::ai::{apply_auction_pass, ai_play_phase_level, AiDifficulty};
use oa_core::engine::*;
use oa_core::state::*;

#[test]
fn full_ai_team_does_not_hide_rengoku_or_shinobu() {
    let data = GameData::load();
    let card = |id: &str| data.characters.iter().find(|c| c.id_string() == id).unwrap().clone();
    let mut pool: Vec<CardData> = data.characters.iter()
        .enumerate().filter(|(i, c)| ability_for(&data, c, None).is_none() && base_stars_for_index(&data, *i) >= 2)
        .take(2).map(|(_, c)| c.clone()).collect();
    assert_eq!(pool.len(), 2);
    pool.push(card("129133"));
    pool.push(card("136070"));

    for mode in ["spoken", "blind"] {
        for level in [AiDifficulty::Easy, AiDifficulty::Normal, AiDifficulty::Hard] {
            let mut rng = || 0.4;
            let opts = GameOptions { count: Some(pool.len()), max_items: Some(2),
                starting_money: Some(30), starting_mana: Some(9),
                mode: Some(mode.to_string()), ..Default::default() };
            let mut game = create_game(&["Humano", "IA"], 0, &pool, &mut rng, &opts).unwrap();
            game.openings = pool.clone(); // exact replay order
            let mut state = AbilityState::new();

            // Fill the AI's two slots first. Neither initial card has an ability.
            for idx in 0..2 {
                assert_eq!(game.index, idx);
                game.bids[idx] = [0, 1];
                assert!(record_winner(&mut game, 1, idx, false));
                on_round_resolved(&data, &mut game, &mut state, idx, &mut rng);
                end_of_round_with_rng(&data, &mut game, &mut state, &mut rng);
                refresh_manual_pendings(&data, &game, &mut state);
                assert!(auto_pass_phase(&data, &mut game, &mut state, &mut rng));
            }

            // The AI cannot bid but must still finish its ability turn.
            for (idx, id) in [(2, "129133"), (3, "136070")] {
                assert_eq!(game.index, idx);
                assert!(!can_player_win(&game, 1, idx));
                assert!(can_player_win(&game, 0, idx));
                if mode == "spoken" {
                    assert!(init_auction(&mut game));
                    assert_eq!(game.auction.as_ref().unwrap().turn, 0);
                    auction_place_bid(&data, &mut game, &state, 0, 1).unwrap();
                    apply_auction_pass(&data, &mut game, &mut state, 1, &mut rng).unwrap();
                } else {
                    game.bids[idx] = [1, 0];
                    resolve_blind_round(&data, &mut game, &mut state, &mut rng);
                }
                assert!(state.pending[0].iter().any(|p| p.id == id), "{mode:?} {level:?}: new ability absent");
                assert!(!game.finished);
                assert_eq!(state.turn_active, 1);
                assert!(ai_play_phase_level(&data, &mut game, &mut state, 1, &mut rng, level));
                auto_pass_phase(&data, &mut game, &mut state, &mut rng);
                assert!(!game.finished, "{mode:?} {level:?}: player turn was skipped");
                assert_eq!(state.turn_active, 0);
                assert!(!state.turn_passed[0]);
                assert!(has_usable_manual(&data, &game, &state, 0));
                assert!(state.pending[0].iter().any(|p| p.id == id));
                if idx == 2 {
                    assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
                }
            }

            // Both are still available at the final handoff.
            let rengoku = state.pending[0].iter().position(|p| p.id == "129133").unwrap();
            assert!(can_use_ability_now(&game, &state, 0, "burn-all-enemies"));
            assert!(matches!(activate_manual_ability(&data, &mut game, &mut state, 0, rengoku, &mut rng).unwrap(), ActivationOutcome::Direct));
            let shinobu = state.pending[0].iter().position(|p| p.id == "136070").unwrap();
            assert!(can_use_ability_now(&game, &state, 0, "poison-one"));
            let ActivationOutcome::NeedsTargeting(mut target) = activate_manual_ability(&data, &mut game, &mut state, 0, shinobu, &mut rng).unwrap() else { panic!("Shinobu must request a target"); };
            assert!(matches!(resolve_target(&data, &mut game, &mut state, &mut target, 0, &mut rng).unwrap(), ResolveOutcome::Done));
            assert!(pass_turn_phase(&data, &mut game, &mut state, 0, &mut rng));
            assert!(game.finished);
        }
    }
}
