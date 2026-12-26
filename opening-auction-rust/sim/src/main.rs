//! Simulador nativo IA vs IA: genera estadisticas por carta en JSON/CSV.

use oa_core::ai::{aggregate, simulate_game_levels, AiDifficulty, SimGame};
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

fn main() {
    let mut games: u64 = 100;
    let mut seed: u64 = 1;
    let mut mode = "spoken".to_string();
    let mut threads: usize = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let mut levels = [AiDifficulty::Normal, AiDifficulty::Normal];
    let mut json_path: Option<String> = None;
    let mut csv_path: Option<String> = None;
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let next = || args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--games" | "-n" => { games = next().parse().unwrap_or(games); i += 2; }
            "--seed" => { seed = next().parse().unwrap_or(seed); i += 2; }
            "--mode" | "-m" => { mode = next().to_lowercase(); i += 2; }
            "--level" | "-l" => { let l = AiDifficulty::parse(&next()); levels = [l, l]; i += 2; }
            "--p0" => { levels[0] = AiDifficulty::parse(&next()); i += 2; }
            "--p1" => { levels[1] = AiDifficulty::parse(&next()); i += 2; }
            "--threads" | "-t" => { threads = next().parse().unwrap_or(threads).max(1); i += 2; }
            "--json" => { json_path = Some(next()); i += 2; }
            "--csv" => { csv_path = Some(next()); i += 2; }
            "--help" | "-h" => {
                println!("Uso: oa-sim [--games N] [--seed S] [--mode spoken|blind|both] [--level easy|normal|hard] [--p0 nivel] [--p1 nivel] [--threads T] [--json ruta] [--csv ruta]");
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
    let levels_ref = levels;
    let data_ref = &data;
    let chunk = (seeds.len() + threads - 1) / threads;
    let mut all: Vec<SimGame> = Vec::with_capacity(seeds.len() as usize);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in seeds.chunks(chunk.max(1)) {
            let d = Arc::clone(data_ref);
            let m = mode_ref.clone();
            let lv = levels_ref;
            handles.push(scope.spawn(move || {
                part.iter().map(|&s| {
                    let gm = if m == "both" { if s % 2 == 0 { "spoken" } else { "blind" } } else { m.as_str() };
                    simulate_game_levels(&d, s, gm, lv)
                }).collect::<Vec<_>>()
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
    println!("Partidas: {} (semilla {}..{}, modo {}, P0 {}, P1 {})", stats.games, seed, seed + games - 1, mode, levels[0].as_str(), levels[1].as_str());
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
