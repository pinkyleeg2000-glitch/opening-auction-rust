#!/usr/bin/env node
// Verifica los tests full_game_seed*_matches_js de engine.rs contra el
// generador JS tests/gen-full-game.js: extrae de cada test sus parámetros
// (seed, count, dinero, modo, pool) y sus literales, juega la partida en JS con
// la lista completa de cartas y compara campo a campo.
// Con --apply, y SOLO si todos coinciden, reescribe los literales del port con
// los valores regenerados desde JS.
//
// Uso: node tools/verify-full-game-tests.mjs [--apply] [--filter texto]
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const rustRoot = path.resolve(here, "..");
const gameRoot = path.resolve(rustRoot, "..");
const enginePath = path.join(rustRoot, "core", "src", "engine.rs");
const genPath = path.join(gameRoot, "web", "tests", "gen-full-game.js");

const args = process.argv.slice(2);
const apply = args.includes("--apply");
const force = args.includes("--force");
const filterAt = args.indexOf("--filter");
const filter = filterAt >= 0 ? args[filterAt + 1] : null;

// --- extracción del módulo y de cada test -------------------------------

const source = fs.readFileSync(enginePath, "utf8");

function moduleRange(src) {
  const start = src.indexOf("mod full_game_seeds_tests {");
  if (start < 0) throw new Error("no encuentro mod full_game_seeds_tests");
  const open = src.indexOf("{", start);
  let depth = 0;
  for (let i = open; i < src.length; i++) {
    if (src[i] === "{") depth++;
    else if (src[i] === "}" && --depth === 0) return { start, end: i + 1 };
  }
  throw new Error("módulo sin cierre");
}

const mod = moduleRange(source);
const modBody = source.slice(mod.start, mod.end);

const tests = [];
const testRe = /#\[test\]\s*\n\s*fn ([a-z0-9_]+)\(\) \{/g;
let m;
const marks = [];
while ((m = testRe.exec(modBody))) marks.push({ name: m[1], at: m.index });
for (let k = 0; k < marks.length; k++) {
  const end = k + 1 < marks.length ? marks[k + 1].at : modBody.length;
  tests.push({ name: marks[k].name, block: modBody.slice(marks[k].at, end) });
}

// --- parsers de literales Rust ------------------------------------------

const numList = (s) => s.split(",").map((x) => x.trim()).filter(Boolean).map(Number);
const strList = (s) => [...s.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((x) => x[1]);
const nestedStr = (s) => {
  const out = [];
  for (const x of s.matchAll(/Vec::<String>::new\(\)|vec!\[([^\]]*)\]/g)) out.push(x[1] === undefined ? [] : strList(x[1]));
  return out;
};
const first = (re, b, fallback) => {
  const x = re.exec(b);
  return x ? x : fallback;
};

function parseTest(t) {
  const b = t.block;
  const seedM = /run_full_game(?:_opts)?\(&data, &catalog, (\d+),/.exec(b);
  if (!seedM) throw new Error(`${t.name}: sin seed`);
  const seed = Number(seedM[1]);
  let count;
  let money = 20;
  let mode = "normal";
  const simple = /run_full_game\(&data, &catalog, \d+, (\d+)\)/.exec(b);
  if (simple) {
    count = Number(simple[1]);
  } else {
    count = Number(/count:\s*Some\((\d+)\)/.exec(b)[1]);
    const moneyM = /starting_money:\s*Some\((\d+)\)/.exec(b);
    if (moneyM) money = Number(moneyM[1]);
    if (/mode:\s*Some\("blind"/.test(b)) mode = "blind";
  }
  let pool = "all";
  if (b.includes("pinky_src")) pool = "pinky";
  else if (/catalog\.truncate\(20\)/.test(b)) pool = "top20";
  else if (/catalog\.truncate\(100\)/.test(b)) pool = "top100";
  else if (b.includes("data.characters[100..190]") || /skip\(100\)\.take\(90\)/.test(b)) pool = "custom";
  else if (b.includes("data.abilities.contains_key")) pool = "abilities";

  const got = {};
  got.winners = numList(first(/assert_eq!\(winners, vec!\[([^\]]*)\]\);/, b, /(.*)/).slice(1).join(""));
  got.saldos = [null, null];
  for (const s of b.matchAll(/saldo_before\(&game, (\d), game\.results\.len\(\)\), (-?\d+)\)/g)) got.saldos[Number(s[1])] = Number(s[2]);
  got.points = first(/points_for_player\(&data, &mut game, 1\)\), \((\d+), (\d+)\)\);/, b, /(.*)/).slice(1).map(Number);
  got.ids = strList(first(/assert_eq!\(ids, vec!\[([^\]]*)\]\);/, b, /vec!\[\]/).slice(1).join(""));
  got.stars = numList(first(/assert_eq!\(stars, vec!\[([^\]]*)\]\);/, b, /(.*)/).slice(1).join(""));

  const shortDestroyed = /assert_eq!\(destroyed, vec!\[false; (\d+)\]\);/.exec(b);
  const exp = /let mut (\w+) = vec!\[false; (\d+)\];/.exec(b);
  const literalDestroyed = /assert_eq!\(destroyed, vec!\[((?:false|true)(?:,\s*(?:false|true))*)\]\);/.exec(b);
  if (shortDestroyed) {
    got.destroyed = Array(Number(shortDestroyed[1])).fill(false);
  } else if (exp) {
    got.destroyed = Array(Number(exp[2])).fill(false);
    for (const d of b.matchAll(new RegExp(`${exp[1]}\\[(\\d+)\\] = true;`, "g"))) got.destroyed[Number(d[1])] = true;
  } else if (literalDestroyed) {
    got.destroyed = literalDestroyed[1].split(",").map((x) => x.trim() === "true");
  } else {
    got.destroyed = null;
  }

  got.money_bonus = first(/assert_eq!\(game\.money_bonus, \[(-?\d+), (-?\d+)\]\);/, b, /(.*)/).slice(1).map(Number);
  got.mana = first(/assert_eq!\(game\.mana, \[(-?\d+), (-?\d+)\]\);/, b, /(.*)/).slice(1).map(Number);
  got.max_mana = first(/assert_eq!\(game\.max_mana, \[(-?\d+), (-?\d+)\]\);/, b, /(.*)/).slice(1).map(Number);
  got.max_items = Number(first(/assert_eq!\(game\.max_items, (\d+)\);/, b, /(.*)/)[1]);
  got.invoked = nestedStr(first(/assert_eq!\(invoked_ids\(&game\), vec!\[(.*)\]\);/, b, /vec![(.*)]/).slice(1).join(""));
  got.protected_ids = nestedStr(first(/assert_eq!\(state\.protected_ids, vec!\[(.*)\]\);/, b, /vec![(.*)]/).slice(1).join(""));
  got.stuck = Number(first(/assert_eq!\(stuck, (\d+)\);/, b, /(.*)/)[1]);
  const lenM = /assert_eq!\(catalog\.len\(\), (\d+)\);/.exec(b);
  got.catalog_len = lenM ? Number(lenM[1]) : null;

  return { ...t, seed, count, money, mode, pool, got };
}

// --- ejecuta el generador JS --------------------------------------------

function runJs(t) {
  const out = execFileSync(
    process.execPath,
    [genPath, String(t.seed), String(t.count), "characters", t.mode, String(t.money), t.pool],
    { cwd: gameRoot, encoding: "utf8", timeout: 180000, maxBuffer: 64 * 1024 * 1024 }
  );
  const lines = out.trimEnd().split(/\r?\n/);
  const head = /# catálogo (\d+) cartas/.exec(lines[0]);
  const snap = JSON.parse(lines.slice(1).join("\n"));
  return {
    catalogLen: head ? Number(head[1]) : null,
    snap,
  };
}

function expectedFrom(snap) {
  return {
    winners: snap.winners.map((w) => (w === null ? -1 : w)),
    saldos: snap.saldos,
    points: snap.points,
    ids: snap.ids,
    stars: snap.stars,
    destroyed: snap.destroyed,
    money_bonus: snap.moneyBonus,
    mana: snap.mana,
    max_mana: snap.maxMana,
    max_items: snap.maxItems,
    invoked: snap.invoked,
    protected_ids: snap.protectedIds,
    stuck: snap.stuck,
  };
}

// --- regeneración de literales -----------------------------------------

function rewriteBlock(block, exp) {
  const list = (a) => a.join(", ");
  let out = block;
  out = out.replace(/(assert_eq!\(winners, vec!\[)[^\]]*(\]\);)/, `$1${list(exp.winners)}$2`);
  out = out.replace(/(saldo_before\(&game, 0, game\.results\.len\(\)\), )-?\d+(\);)/, `$1${exp.saldos[0]}$2`);
  out = out.replace(/(saldo_before\(&game, 1, game\.results\.len\(\)\), )-?\d+(\);)/, `$1${exp.saldos[1]}$2`);
  out = out.replace(/(points_for_player\(&data, &mut game, 1\)\), \()-?\d+, -?\d+(\)\);)/, `$1${list(exp.points)}$2`);
  out = out.replace(/(assert_eq!\(stuck, )\d+(\);)/, `$1${exp.stuck}$2`);
  out = out.replace(/(assert_eq!\(ids, vec!\[)[^\]]*(\]\);)/, `$1${exp.ids.map((s) => JSON.stringify(s)).join(", ")}$2`);
  out = out.replace(/(assert_eq!\(stars, vec!\[)[^\]]*(\]\);)/, `$1${list(exp.stars)}$2`);
  const destroyedLine = exp.destroyed.every((d) => !d)
    ? `assert_eq!(destroyed, vec![false; ${exp.destroyed.length}]);`
    : `let mut exp_destroyed = vec![false; ${exp.destroyed.length}];\n${exp.destroyed
        .map((d, i) => (d ? `        exp_destroyed[${i}] = true;\n` : ""))
        .join("")}        assert_eq!(destroyed, exp_destroyed);`;
  if (/assert_eq!\(destroyed, vec!\[false; \d+\]\);/.test(out)) {
    out = out.replace(/assert_eq!\(destroyed, vec!\[false; \d+\]\);/, destroyedLine);
  } else if (/let mut \w+ = vec!\[false; \d+\];[\s\S]*?assert_eq!\(destroyed, \w+\);/.test(out)) {
    out = out.replace(/let mut \w+ = vec!\[false; \d+\];[\s\S]*?assert_eq!\(destroyed, \w+\);/, destroyedLine);
  } else {
    out = out.replace(/assert_eq!\(destroyed, vec!\[(?:false|true)(?:, (?:false|true))*\]\);/, destroyedLine);
  }
  out = out.replace(/(assert_eq!\(game\.money_bonus, \[)-?\d+, -?\d+(\]\);)/, `$1${list(exp.money_bonus)}$2`);
  out = out.replace(/(assert_eq!\(game\.mana, \[)-?\d+, -?\d+(\]\);)/, `$1${list(exp.mana)}$2`);
  out = out.replace(/(assert_eq!\(game\.max_mana, \[)-?\d+, -?\d+(\]\);)/, `$1${list(exp.max_mana)}$2`);
  out = out.replace(/(assert_eq!\(game\.max_items, )\d+(\);)/, `$1${exp.max_items}$2`);
  out = out.replace(/(assert_eq!\(invoked_ids\(&game\), vec!\[).*(\]\);)/, `$1${renderNested(exp.invoked)}$2`);
  out = out.replace(/(assert_eq!\(state\.protected_ids, vec!\[).*(\]\);)/, `$1${renderNested(exp.protected_ids)}$2`);
  return out;
}

const renderNested = (arrs) =>
  arrs.map((a) => (a.length ? `vec![${a.map((s) => `${JSON.stringify(s)}.to_string()`).join(", ")}]` : "Vec::<String>::new()")).join(", ");

// --- main --------------------------------------------------------------

const selected = tests.filter((t) => !filter || t.name.includes(filter));
if (!selected.length) {
  console.error("ningún test coincide");
  process.exit(1);
}

const results = [];
let failed = 0;
for (const raw of selected) {
  let parsed;
  try {
    parsed = parseTest(raw);
    const { catalogLen, snap } = runJs(parsed);
    const exp = expectedFrom(snap);
    const diffs = [];
    for (const key of Object.keys(exp)) {
      if (JSON.stringify(parsed.got[key]) !== JSON.stringify(exp[key])) {
        diffs.push({ key, port: parsed.got[key], js: exp[key] });
      }
    }
    if (parsed.got.catalog_len !== null && catalogLen !== null && parsed.got.catalog_len !== catalogLen) {
      diffs.push({ key: "catalog_len", port: parsed.got.catalog_len, js: catalogLen });
    }
    results.push({ ...parsed, exp, diffs });
    if (diffs.length) {
      failed++;
      console.log(`FAIL ${parsed.name}  (seed ${parsed.seed}, count ${parsed.count}, ${parsed.mode}, $${parsed.money}, ${parsed.pool})`);
      for (const d of diffs) console.log(`     ${d.key}: port=${JSON.stringify(d.port)} js=${JSON.stringify(d.js)}`);
    } else {
      console.log(`ok   ${parsed.name}`);
    }
  } catch (e) {
    failed++;
    console.log(`FAIL ${raw.name}: ${e.message}`);
  }
}

console.log(`\n${selected.length - failed}/${selected.length} tests coinciden con web/tests/gen-full-game.js`);
if (failed && !(apply && force)) {
  if (apply) console.log("--apply ignorado: hay divergencias");
  process.exit(1);
}

if (apply) {
  let out = source;
  let cursor = 0;
  for (const r of results) {
    const at = out.indexOf(r.block, cursor);
    if (at < 0) throw new Error(`no puedo localizar el bloque de ${r.name}`);
    out = out.slice(0, at) + rewriteBlock(r.block, r.exp) + out.slice(at + r.block.length);
    cursor = at + 1;
  }
  if (out === source) {
    console.log("--apply: nada que cambiar, engine.rs ya está al día");
  } else {
    fs.writeFileSync(enginePath, out);
    console.log("--apply: engine.rs regenerado desde JS");
  }
}
