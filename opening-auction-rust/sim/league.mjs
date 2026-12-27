// Liga determinista de políticas IA contra hard-v1 y Normal (modo spoken).
// Uso: node sim/league.mjs  (desde opening-auction-rust, con oa-sim release compilado)
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync, copyFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import os from "node:os";

const simDir = dirname(fileURLToPath(import.meta.url));
const root = resolve(simDir, "..");
const exe = join(root, "target", "release", "oa-sim.exe");
const outDir = join(os.tmpdir(), "opencode", "league");
mkdirSync(outDir, { recursive: true });
const policyDir = join(simDir, "policies");
mkdirSync(policyDir, { recursive: true });

const candidates = [
  { name: "c01", patch: { hard_value_bias: 4, hard_noise_span: 1 } },
  { name: "c02", patch: { hard_cap_star4_num: 5, hard_cap_star4_den: 2, hard_cap_other_num: 2, hard_cap_other_den: 1 } },
  { name: "c03", patch: { hard_star_value: 7 } },
  { name: "c04", patch: { hard_star_value: 5, hard_synergy_same_anime: 8, hard_synergy_slots: 6 } },
  { name: "c05", patch: { reserve_percentile: 80 } },
  { name: "c06", patch: { reserve_percentile: 60 } },
  { name: "c07", patch: { reserve_cutoff_offset: 4 } },
  { name: "c08", patch: { reserve_cutoff_offset: -4 } },
  { name: "c09", patch: { search_depth: 4, search_nodes: 200 } },
  { name: "c10", patch: { search_depth: 2, search_nodes: 80 } },
  { name: "c11", patch: { hard_value_bias: 0, hard_noise_span: 5, hard_noise_offset: -2 } },
  { name: "c12", patch: { hard_denial_same_anime: 6, hard_denial_slot: 4, hard_denial_behind: 4, hard_denial_max: 12, hard_synergy_same_anime: 7 } },
];

for (const c of candidates) {
  c.path = join(outDir, `${c.name}.json`);
  writeFileSync(c.path, JSON.stringify(c.patch, null, 1) + "\n", "utf8");
}

function sim(p0, p1, games, seed, mode = "spoken") {
  const res = spawnSync(exe, [
    "--games", String(games), "--seed", String(seed), "--mode", mode,
    "--p0-policy", p0, "--p1-policy", p1, "--threads", "8",
  ], { encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });
  if (res.status !== 0) throw new Error(`oa-sim falló (${p0} vs ${p1}):\n${res.stderr}\n${res.stdout}`);
  const out = res.stdout;
  const num = (re) => Number((out.match(re) || [])[1] || 0);
  const pts = out.match(/Puntos totales:\s*(-?\d+)\s*-\s*(-?\d+)/);
  return {
    p0Wins: num(/Gana P0:\s*(\d+)/), p1Wins: num(/Gana P1:\s*(\d+)/), draws: num(/Empates:\s*(\d+)/),
    pts0: pts ? Number(pts[1]) : 0, pts1: pts ? Number(pts[2]) : 0,
  };
}

// Política A (primera) contra B (segunda), con asientos intercambiados.
function match(policy, rival, gamesPerSeat, seed, mode = "spoken") {
  const a = sim(policy, rival, gamesPerSeat, seed, mode);
  const b = sim(rival, policy, gamesPerSeat, seed, mode);
  const wins = a.p0Wins + b.p1Wins;
  const losses = a.p1Wins + b.p0Wins;
  const draws = a.draws + b.draws;
  const games = wins + losses + draws;
  const ptsFor = a.pts0 + b.pts1;
  const ptsAgainst = a.pts1 + b.pts0;
  return { wins, losses, draws, games, ptsFor, ptsAgainst, winrate: games ? (wins + 0.5 * draws) / games : 0, pointDiff: ptsFor - ptsAgainst };
}

function evaluate(policy, opts) {
  const normal = match(policy, "normal", opts.normalGames, opts.normalSeed);
  const h2h = match(policy, "hard-v1", opts.h2hGames, opts.h2hSeed);
  const score = 0.6 * h2h.winrate + 0.4 * normal.winrate;
  return { policy, normal, h2h, score };
}

const log = [];
function report(tag, e) {
  const line = `${tag.padEnd(8)} score=${e.score.toFixed(3)} h2h=${e.h2h.wins}-${e.h2h.losses}-${e.h2h.draws} (${(e.h2h.winrate * 100).toFixed(1)}%, ${e.h2h.pointDiff >= 0 ? "+" : ""}${e.h2h.pointDiff} pts) normal=${e.normal.wins}-${e.normal.losses}-${e.normal.draws} (${(e.normal.winrate * 100).toFixed(1)}%)`;
  console.log(line);
  log.push({ tag, ...e });
}

const trainOpts = { normalGames: 20, normalSeed: 400000, h2hGames: 25, h2hSeed: 410000 };
console.log("== Fase 1: cribado (12 candidatos, semillas 400000/410000) ==");
const screened = candidates.map((c) => {
  const e = evaluate(c.path, trainOpts);
  e.name = c.name;
  e.path = c.path;
  report(c.name, e);
  return e;
});
screened.sort((a, b) => b.score - a.score || b.h2h.pointDiff - a.h2h.pointDiff);
const finalists = screened.slice(0, 4);
console.log("Finalistas:", finalists.map((c) => c.name).join(", "));

console.log("== Fase 2: validación (4 finalistas, semillas nuevas 500000/510000) ==");
const valOpts = { normalGames: 30, normalSeed: 500000, h2hGames: 40, h2hSeed: 510000 };
const baseVal = evaluate("hard-v1", valOpts);
report("base", baseVal);
const validated = finalists.map((c) => {
  const e = evaluate(c.path, valOpts);
  e.name = c.name;
  e.path = c.path;
  report(c.name, e);
  return e;
});
validated.sort((a, b) => b.score - a.score || b.h2h.pointDiff - a.h2h.pointDiff);
const champ = validated[0];
const acceptable = champ.h2h.winrate > 0.52 && champ.normal.winrate >= baseVal.normal.winrate - 0.02 && champ.score > baseVal.score + 0.01;
console.log(`Campeón validación: ${champ.name} (${acceptable ? "ACEPTABLE" : "NO SUPERA CLARAMENTE A hard-v1"})`);

let finalEval = null;
if (acceptable) {
  console.log("== Fase 3: test reservado (semillas 600000/610000, 500 partidas) ==");
  const testOpts = { normalGames: 100, normalSeed: 600000, h2hGames: 150, h2hSeed: 610000 };
  const baseTest = evaluate("hard-v1", testOpts);
  report("base", baseTest);
  const champTest = evaluate(champ.path, testOpts);
  report(champ.name, champTest);
  finalEval = { base: baseTest, champion: { ...champTest, name: champ.name, path: champ.path } };
  const championPath = join(policyDir, "champion.json");
  copyFileSync(champ.path, championPath);
  console.log(`Config campeón copiada a ${championPath}`);
}
writeFileSync(join(policyDir, "league_results.json"), JSON.stringify({ candidates, screened, finalists: finalists.map((f) => f.name), validated, champion: champ.name, acceptable, finalEval, log }, null, 1) + "\n", "utf8");
