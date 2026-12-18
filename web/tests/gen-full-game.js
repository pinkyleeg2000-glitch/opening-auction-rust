// Generador de literales de equivalencia: juega una partida completa con el JS
// real (app.js en un vm con DOM falso) usando la misma política que
// full_game_seeds_tests::run_full_game_opts de oa-core, y vuelca el snapshot.
// Uso: node tests/gen-full-game.js [seed] [count] [tema] [modo] [dinero] [poolName]
//   tema: characters | openings ; modo: normal | blind
//   poolName: all | abilities | top20 | top100 | pinky | custom
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.join(__dirname, "..");
const read = (name) => fs.readFileSync(path.join(root, name), "utf8");

function makeEl() {
  return new Proxy({}, {
    get(t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop in t) return t[prop];
      if (prop === "classList") return { add() {}, remove() {}, toggle() {}, contains: () => false };
      if (prop === "style") return new Proxy({}, { get: (tt, p) => (p in tt ? tt[p] : () => {}), set: (tt, p, v) => { tt[p] = v; return true; } });
      if (prop === "dataset") return {};
      if (prop === "children" || prop === "childNodes") return [];
      if (prop === "value" || prop === "textContent" || prop === "innerHTML" || prop === "innerText") return "";
      if (prop === "checked" || prop === "disabled" || prop === "hidden" || prop === "open") return false;
      if (prop === "querySelectorAll") return () => [];
      if (prop === "querySelector") return () => makeEl();
      if (prop === "parentElement") return makeEl();
      if (prop === "getBoundingClientRect") return () => ({ width: 0, height: 0, top: 0, left: 0, right: 0, bottom: 0, x: 0, y: 0 });
      if (prop === "closest") return () => makeEl();
      return () => makeEl();
    },
    set(t, prop, value) { t[prop] = value; return true; },
  });
}

function loadApp() {
  const elsById = new Map();
  const store = new Map();
  const sandbox = {
    console,
    document: {
      getElementById(id) { if (!elsById.has(id)) elsById.set(id, makeEl()); return elsById.get(id); },
      querySelectorAll: () => [],
      querySelector: () => makeEl(),
      createElement: () => makeEl(),
      createElementNS: () => makeEl(),
      addEventListener() {},
      body: makeEl(),
      documentElement: makeEl(),
      title: "",
    },
    localStorage: {
      getItem: (k) => (store.has(k) ? store.get(k) : null),
      setItem: (k, v) => store.set(k, String(v)),
      removeItem: (k) => store.delete(k),
    },
    navigator: { userAgent: "node-test" },
    location: { href: "file:///", reload() {} },
    matchMedia: () => ({ matches: false, addEventListener() {}, removeEventListener() {} }),
    requestAnimationFrame: () => 0,
    cancelAnimationFrame() {},
    setTimeout: (fn, _ms, ...args) => { if (typeof fn === "function") fn(...args); return 0; },
    clearTimeout() {},
    setInterval, clearInterval,
    alert() {}, confirm: () => true, prompt: () => null, scrollTo() {},
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  // Overrides de estrellas del editor: el juego real los recibe en window.BAKED_EDITOR_DATA.
  try { sandbox.BAKED_EDITOR_DATA = JSON.parse(read("editor-data.json")); } catch {}
  const ctx = vm.createContext(sandbox);
  for (const file of ["openings.js", "characters.js", "pinky.js", "abilities.js", "state.js"]) {
    vm.runInContext(read(file), ctx, { filename: file });
  }
  const tail = /init\(\);\s*\}\)\(\);\s*$/;
  const app = read("app.js");
  if (!tail.test(app)) throw new Error("no encuentro la cola init(); })(); de app.js");
  const patched = app.replace(tail, `window.__OA_API = {
    ui, onRoundResolved, activateManualAbility, resolveTarget, resolveInvokedTarget,
    cardStars, applyAutoAbility, customAbilities, pointsForPlayer,
    snapshotAbilities, restoreAbilitySnapshot,
  };
  init();
})();`);
  vm.runInContext(patched, ctx, { filename: "app.js" });
  return { api: sandbox.__OA_API, sandbox, ctx };
}

function catalogFor(ctx, poolName) {
  const all = vm.runInContext(`(typeof CHARACTERS !== "undefined" ? CHARACTERS : (window.CHARACTERS || []))`, ctx);
  if (poolName === "abilities") {
    const abilities = vm.runInContext(`(typeof ABILITIES !== "undefined" ? ABILITIES : (window.ABILITIES || {}))`, ctx);
    return all.filter((c) => Object.prototype.hasOwnProperty.call(abilities, String(c.id)));
  }
  const byFavorites = () => all.slice().sort((a, b) => (b.favorites || 0) - (a.favorites || 0));
  const pinkyIds = vm.runInContext(`(typeof PINKY_IDS !== "undefined" ? PINKY_IDS : (window.PINKY_IDS || null))`, ctx);
  if (poolName === "pinky") {
    const set = new Set((pinkyIds || []).map(String));
    return pinkyIds ? all.filter((c) => set.has(String(c.id))) : all;
  }
  if (poolName === "top20") return byFavorites().slice(0, 20);
  if (poolName === "head40") return all.slice(0, 40);
  if (poolName === "top100") return byFavorites().slice(0, 100);
  if (poolName === "custom") return all.slice(100, 190);
  return all;
}

const arg = (i, d) => (process.argv[i] !== undefined ? process.argv[i] : d);
const seedVal = Number(arg(2, 7));
const count = Number(arg(3, 8));
const theme = arg(4, "characters");
const mode = arg(5, "normal");
const money = Number(arg(6, 20));
const poolName = arg(7, "all");

const { api, sandbox, ctx } = loadApp();
const S = require("../state.js");
const ui = api.ui;
const catalog = catalogFor(ctx, poolName);
console.log(`# catálogo ${catalog.length} cartas, seed ${seedVal}, count ${count}, tema ${theme}, modo ${mode}, dinero ${money}`);

let seed = seedVal;
const rng = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };
// Las habilidades del juego usan Math.random(): dentro del vm usamos la misma LCG que el port.
sandbox.__rng = rng;
vm.runInContext("Math.random = __rng;", ctx);

const game = S.createGame(["Ana", "Beto"], 0, catalog, rng, { count, startingMoney: money, mode });
ui.game = game;
ui.gameMode = "abilities";
ui.theme = theme;
ui.historyLog = [];
game.mana = [3, 3];
game.maxMana = [3, 3];

let stuck = 0;
let steps = 0;
while (!S.auctionOver(game) && steps < 500) {
  steps++;
  const idx = game.index;
  if (idx >= game.openings.length) break;
  ui.turnRound = idx;
  const blind = game.mode === "blind";
  let w = null;
  if (blind) {
    const raw0 = Math.floor(rng() * 5);
    const raw1 = Math.floor(rng() * 5);
    const val0 = S.canPlayerWin(game, 0, idx) ? Math.min(raw0, S.saldoBefore(game, 0, idx)) : 0;
    const val1 = S.canPlayerWin(game, 1, idx) ? Math.min(raw1, S.saldoBefore(game, 1, idx)) : 0;
    const outcome = S.blindOutcome(game, idx, [val0, val1]);
    game.bids[idx] = outcome.bids;
    w = outcome.winner === undefined ? null : outcome.winner;
    if (w !== null && outcome.price !== undefined && outcome.price !== null) game.bids[idx][w] = outcome.price;
  } else {
    const b0 = Math.max(1, Math.min(Math.floor(1 + Math.floor(rng() * 3)), Math.max(1, S.saldoBefore(game, 0, idx))));
    const b1 = Math.max(1, Math.min(Math.floor(1 + Math.floor(rng() * 3)), Math.max(1, S.saldoBefore(game, 1, idx))));
    game.bids[idx] = [b0, b1];
    w = b0 === b1 ? null : (b0 > b1 ? 0 : 1);
  }
  const afterRound = () => {
    api.onRoundResolved(idx);
  };
  if (w === null) {
    S.markUnsold(game, idx);
    afterRound();
  } else if (S.recordWinner(game, w, idx, {})) {
    afterRound();
    ui.turnActive = w;
    let guard = 0;
    while ((ui.pendingAbilities[w] || []).length && guard < 40) {
      guard++;
      const before = ui.pendingAbilities[w].length;
      try {
        api.activateManualAbility(w, 0);
      } catch (e) {
        // habilidad rechazada: se descarta abajo
      }
      if (ui.targeting) {
        let resolved = false;
        for (let i = 0; i < game.openings.length && !resolved; i++) {
          try { if (api.resolveTarget(i)) resolved = true; } catch (e) {}
          if (!ui.targeting) resolved = true;
        }
        if (!resolved) {
          for (let j = 0; j < (ui.invoked[1 - w] || []).length && !resolved; j++) {
            try { if (api.resolveInvokedTarget(j)) resolved = true; } catch (e) {}
            if (!ui.targeting) resolved = true;
          }
        }
        if (!resolved) stuck++;
      }
      if ((ui.pendingAbilities[w] || []).length >= before && (ui.pendingAbilities[w] || []).length) ui.pendingAbilities[w].shift();
    }
  } else {
    S.markUnsold(game, idx);
    afterRound();
  }
  if (S.auctionOver(game)) { game.finished = true; break; }
  if (idx + 1 < game.openings.length) game.index = idx + 1; else break;
}

// Snapshot espejo de snap_all + datos extra de los tests Rust.
// pointsForPlayer puede mutar estrellas (comeback-bonus): se evalúa antes del snapshot
// igual que en los tests Rust (points_for_player antes de snap_all).
const data = { characters: catalog };
const points = [api.pointsForPlayer(0), api.pointsForPlayer(1)];
const ids = game.openings.map((c) => String(c.id));
const stars = [];
const destroyed = [];
for (let i = 0; i < game.results.length && i < game.openings.length; i++) {
  const r = game.results[i];
  const pid = (typeof r.winner === "number" && r.winner >= 0) ? r.winner : ((typeof r.destroyedOwner === "number" && r.destroyedOwner >= 0) ? r.destroyedOwner : 0);
  let rc = JSON.parse(JSON.stringify(r));
  stars.push(api.cardStars(game.openings[i], pid, rc, game));
  destroyed.push(Boolean(r.destroyed));
}
const invoked = (ui.invoked || [[], []]).map((arr) => arr.map((c) => String(c.card ? c.card.id : c.id)));
const protectedIds = (ui.protectedIds || []).map((arr) => (arr || []).map((id) => String(id)));
console.log(JSON.stringify({
  ids, stars, destroyed, invoked, protectedIds, stuck,
  winners: game.results.map((r) => (r.winner === undefined ? null : r.winner)),
  moneyBonus: game.moneyBonus,
  mana: game.mana, maxMana: game.maxMana, maxItems: game.maxItems,
  saldos: [S.saldoBefore(game, 0, game.results.length), S.saldoBefore(game, 1, game.results.length)],
  points,
}, null, 1));
