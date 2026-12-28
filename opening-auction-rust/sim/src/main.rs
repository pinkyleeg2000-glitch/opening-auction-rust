//! Simulador nativo IA vs IA: genera estadisticas por carta en JSON/CSV.

use oa_core::ai::{aggregate, simulate_game_policies, AiConfig, AiDifficulty, AiPolicy, SimGame};
use oa_core::GameData;
use std::env;
use std::fs;
use std::sync::Arc;

fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn parse_policy(arg: &str) -> AiPolicy {
    let cleaned = arg.trim();
    match cleaned.to_lowercase().as_str() {
        "easy" | "facil" => AiPolicy::new(AiDifficulty::Easy),
        "normal" => AiPolicy::new(AiDifficulty::Normal),
        "hard" | "hard-v2" | "dificil" => AiPolicy::hard_v2(),
        "hard-v1" => AiPolicy::hard_v1(),
        _ => {
            let text = fs::read_to_string(cleaned).unwrap_or_else(|e| panic!("no se pudo leer policy {cleaned}: {e}"));
            let cfg: AiConfig = serde_json::from_str(&text).unwrap_or_else(|e| panic!("JSON de policy inválido {cleaned}: {e}"));
            AiPolicy::with_config(AiDifficulty::Hard, cfg, cleaned.to_string())
        }
    }
}

fn main() {
    let mut games: u64 = 100;
    let mut paired = false;
    let mut seed: u64 = 1;
    let mut mode = "spoken".to_string();
    let mut threads: usize = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let mut policies = [AiPolicy::new(AiDifficulty::Normal), AiPolicy::new(AiDifficulty::Normal)];
    let mut json_path: Option<String> = None;
    let mut csv_path: Option<String> = None;
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let next = || args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--paired" => { paired = true; i += 1; }
            "--games" | "-n" => { games = next().parse().unwrap_or(games); i += 2; }
            "--seed" => { seed = next().parse().unwrap_or(seed); i += 2; }
            "--mode" | "-m" => { mode = next().to_lowercase(); i += 2; }
            "--level" | "-l" => { let l = AiDifficulty::parse(&next()); policies = [AiPolicy::new(l), AiPolicy::new(l)]; i += 2; }
            "--p0" => { policies[0] = AiPolicy::new(AiDifficulty::parse(&next())); i += 2; }
            "--p1" => { policies[1] = AiPolicy::new(AiDifficulty::parse(&next())); i += 2; }
            "--p0-policy" => { policies[0] = parse_policy(&next()); i += 2; }
            "--p1-policy" => { policies[1] = parse_policy(&next()); i += 2; }
            "--threads" | "-t" => { threads = next().parse().unwrap_or(threads).max(1); i += 2; }
            "--json" => { json_path = Some(next()); i += 2; }
            "--csv" => { csv_path = Some(next()); i += 2; }
            "--help" | "-h" => {
                println!("Uso: oa-sim [--games N] [--paired] [--seed S] [--mode spoken|blind|both] [--level easy|normal|hard] [--p0 nivel] [--p1 nivel] [--p0-policy preset|json] [--p1-policy preset|json] [--threads T] [--json ruta] [--csv ruta]");
                return;
            }
            other => { eprintln!("Opcion desconocida: {other}"); std::process::exit(2); }
        }
    }
    if games == 0 { eprintln!("--games debe ser > 0"); std::process::exit(2); }
    if !matches!(mode.as_str(), "spoken" | "blind" | "both") {
        eprintln!("--mode debe ser spoken, blind o both"); std::process::exit(2);
    }
    let data = Arc::new(GameData::load());
    let seeds: Vec<u64> = (0..games).map(|k| seed.wrapping_add(k)).collect();
    let mode_ref = &mode;
    let policies_ref = &policies;
    let data_ref = &data;
    let chunk = (seeds.len() + threads - 1) / threads;
    let mut all: Vec<SimGame> = Vec::with_capacity(seeds.len() as usize);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in seeds.chunks(chunk.max(1)) {
            let d = Arc::clone(data_ref);
            let m = mode_ref.clone();
            let lv = policies_ref.clone();
            handles.push(scope.spawn(move || {
                let mut games = Vec::new();
                for &s in part {
                    let gm = if m == "both" { if s % 2 == 0 { "spoken" } else { "blind" } } else { m.as_str() };
                    games.push(simulate_game_policies(&d, s, gm, lv.clone()));
                    if paired {
                        let mut g = simulate_game_policies(&d, s, gm, [lv[1].clone(), lv[0].clone()]);
                        // Relabel by policy, not physical seat, for fair aggregation.
                        g.winner = g.winner.map(|p| 1 - p);
                        g.points.swap(0, 1);
                        for card in &mut g.samples {
                            card.buyer = card.buyer.map(|p| 1 - p);
                            card.final_owner = card.final_owner.map(|p| 1 - p);
                        }
                        games.push(g);
                    }
                }
                games
            }));
        }
        for h in handles {
            all.extend(h.join().expect("hilo del simulador"));
        }
    });
    all.sort_by_key(|g| g.seed);
    let stats = aggregate(&all);
    if let Some(path) = &json_path {
        fs::write(path, serde_json::to_string_pretty(&stats).unwrap()).expect("escribir json");
    }
    if let Some(path) = &csv_path {
        let mut out = String::from("id,name,anime,appearances,bought,owned,avg_price,buyer_winrate,owner_winrate,team_avg_winrate\n");
        for c in &stats.cards {
            out.push_str(&format!("{},{},{},{},{},{},{:.3},{:.4},{:.4},{:.4}\n",
                csv_field(&c.id), csv_field(&c.name), csv_field(&c.anime), c.appearances, c.bought, c.owned,
                c.avg_price, c.buyer_winrate, c.owner_winrate, c.team_avg_winrate));
        }
        fs::write(path, out).expect("escribir csv");
    }
    println!("Partidas: {} (semilla {}..{}, modo {}, P0 {}, P1 {})", stats.games, seed, seed + games - 1, mode, policies[0].label, policies[1].label);
    println!("Gana P0: {} | Gana P1: {} | Empates: {}", stats.p0_wins, stats.p1_wins, stats.draws);
    println!("Rondas totales: {} | Puntos totales: {} - {}", stats.total_rounds, stats.total_points[0], stats.total_points[1]);
    println!("{:>6}  {:<28} {:<30} {:>6} {:>6} {:>6} {:>7} {:>7}",
        "ID", "PERSONAJE", "ANIME", "APAR", "COMPR", "PRECIO", "DUE%", "EQ%");
    for c in stats.cards.iter().take(50) {
        println!("{:>6}  {:<28} {:<30} {:>6} {:>6} {:>6.1} {:>6.1}% {:>6.1}%",
            c.id, c.name.chars().take(28).collect::<String>(), c.anime.chars().take(30).collect::<String>(),
            c.appearances, c.bought, c.avg_price, c.owner_winrate * 100.0, c.team_avg_winrate * 100.0);
    }
    if let Some(p) = &json_path { println!("JSON: {p}"); }
    if let Some(p) = &csv_path { println!("CSV: {p}"); }
}
