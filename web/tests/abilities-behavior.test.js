const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.join(__dirname, "..");
const read = (name) => fs.readFileSync(path.join(root, name), "utf8");

// app.js es un IIFE sin exports que toca el DOM en init(). Este harness carga el
// código real en un vm con un DOM falso mínimo y expone unas pocas funciones
// internas para poder probar comportamiento (números), no solo strings.
function makeEl() {
  return new Proxy({}, {
    get(t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop in t) return t[prop];
      if (prop === "classList") return { add() {}, remove() {}, toggle() {}, contains: () => false };
      if (prop === "style") return { setProperty() {}, removeProperty() {} };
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
    setTimeout, clearTimeout, setInterval, clearInterval,
    alert() {}, confirm: () => true, prompt: () => null, scrollTo() {},
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  try { sandbox.BAKED_EDITOR_DATA = JSON.parse(read("editor-data.json")); } catch {}
  const ctx = vm.createContext(sandbox);
  for (const file of ["openings.js", "characters.js", "pinky.js", "abilities.js", "state.js"]) {
    vm.runInContext(read(file), ctx, { filename: file });
  }
  const tail = /init\(\);\s*\}\)\(\);\s*$/;
  const app = read("app.js");
  assert.ok(tail.test(app), "la inyección espera la cola `init(); })();` de app.js");
  const patched = app.replace(
    tail,
    "window.__OA_API = { ui, applyAutoAbility, activateManualAbility, resolveTarget, resolveInvokedTarget, characterCatalog, baseStarsForIndex, onRoundResolved, cardStars, customAbilities, pointsForPlayer, snapshotAbilities, restoreAbilitySnapshot, pushInvoked, abilityFor, abilityManaCost, maybeAutoPass, hasUsableManualForPid, ensureTurnPhase, passTurn, endOfRoundStates, finalPointsShown, fireJoinEffects, discardNanami, setRandom: (fn) => { Math.random = fn; }, resetRandom: () => { Math.random = __oaOrigRandom; } };\n  const __oaOrigRandom = Math.random;\n  init();\n})();"
  );
  vm.runInContext(patched, ctx, { filename: "app.js" });
  return sandbox.__OA_API;
}

const api = loadApp();
// state.js también es require-able en Node (mismo módulo que carga app.js en el vm).
let AuctionState = require("../state.js");

function makeGame() {
  let seed = 7;
  const rng = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };
  const catalog = Array.from({ length: 30 }, (_, i) => ({ id: `cat-${i}`, title: `Opening ${i}`, video: `v${i}` }));
  const game = AuctionState.createGame(["Ana", "Beto"], 0, catalog, rng);
  game.openings = Array.from({ length: 8 }, (_, i) => ({ id: `cat-${i}`, name: `Opening ${i}` }));
  api.ui.game = game;
  api.ui.gameMode = "abilities";
  api.ui.theme = "characters";
  api.ui.historyLog = [];
  return game;
}

function put(game, index, id, result) {
  game.openings[index] = { id, name: id };
  game.results[index] = result;
}

function freshGame() {
  return makeGame();
}

// Activa una habilidad manual sobre la carta `id` colocada en `index` y devuelve
// el targeting que quede (null si la activación se rechazó).
function startManual(index, id, effect, invoked = [[], []]) {
  const game = api.ui.game;
  api.ui.invoked = invoked;
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  game.index = 0;
  game.mana = [9, 9];
  if (!game.results[index] || game.results[index].winner !== 0) put(game, index, id, { winner: 0, price: 1 });
  api.ui.pendingAbilities[0] = [{ id, effect, label: id, desc: "", params: {}, mana: 0, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  return api.ui.targeting;
}

// Eren (40882) y Mr. Satan (9377) cambiaron de efecto stock (retumbar/satan-gold):
// money-per-rival y steal-1-euro quedan como efectos de editor, se prueban vía custom.
test("money-per-rival: gana 3 € por cada carta del rival", () => {
  api.customAbilities["test-mpr"] = { effect: "money-per-rival", label: "Test" };
  const game = freshGame();
  put(game, 0, "test-mpr", { winner: 0, price: 10 });
  put(game, 1, "cat-1", { winner: 1, price: 5 });
  put(game, 2, "cat-2", { winner: 1, price: 3 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.deepEqual([...game.moneyBonus], [6, 0]);
});

test("steal-1-euro: roba 1 € al rival si le queda saldo", () => {
  api.customAbilities["test-steal"] = { effect: "steal-1-euro", label: "Test" };
  const game = freshGame();
  put(game, 0, "test-steal", { winner: 0, price: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 8 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.deepEqual([...game.moneyBonus], [1, -1]);
});

test("steal-1-euro: no roba nada si el rival ya gastó todo", () => {
  api.customAbilities["test-steal"] = { effect: "steal-1-euro", label: "Test" };
  const game = freshGame();
  put(game, 0, "test-steal", { winner: 0, price: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 20 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.deepEqual([...game.moneyBonus], [0, 0]);
});

test("refund-half-self: Rintarou devuelve todo el precio (keepPercent 0)", () => {
  const game = freshGame();
  put(game, 0, "35252", { winner: 0, price: 7 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[0].price, 0);
});

test("refund-half-self: Spike devuelve la mitad y gana +1 maná máximo y actual", () => {
  const game = freshGame();
  put(game, 0, "1", { winner: 0, price: 7 });
  game.mana = [2, 3];
  game.maxMana = [3, 3];
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[0].price, 3); // 7 * 50% = 3.5, redondeo abajo
  assert.deepEqual([...game.mana], [3, 3]);
  assert.deepEqual([...game.maxMana], [4, 3]);
});

test("invoke-random-1star: Megumi invoca una carta de 1★ base que no está en juego", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "126635", { winner: 0, price: 5 });
  const inPlay = (character) => game.results.some((r, idx) => r && (r.winner === 0 || r.winner === 1) && String(game.openings[idx].id) === String(character.id))
    || api.ui.invoked[0].some((c) => String(c.id) === String(character.id))
    || api.ui.invoked[1].some((c) => String(c.id) === String(character.id));
  const candidates = api.characterCatalog.filter((character, i) => api.baseStarsForIndex(i) === 1 && api.abilityFor(character) && !inPlay(character));
  let calls = 0;
  api.setRandom(() => { calls += 1; return 0; });
  try {
    api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  } finally {
    api.resetRandom();
  }
  assert.equal(calls, 1, "consume exactamente 1 tirada de RNG");
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), String(candidates[0].id));
});

test("star-drain-all-enemies: Inosuke baja 1★ a todos los rivales vivos", () => {
  const game = freshGame();
  api.ui.invoked = [[], [{ id: "cat-9", name: "Invocada", stars: 2 }]];
  api.ui.protectedIds = [[], ["cat-2"]];
  api.ui.negateArmed = [false, false];
  put(game, 0, "129130", { winner: 0, price: 5 });
  put(game, 1, "cat-1", { winner: 1, stars: 3 });
  put(game, 2, "cat-2", { winner: 1, stars: 3 }); // protegida
  put(game, 3, "cat-3", { winner: 1, stars: 1 }); // muere
  put(game, 4, "cat-4", { winner: 1, stars: 2, shield: true }); // el escudo absorbe y da +2 estrellas
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 5, "la protección absorbe y da +2★");
  assert.equal(game.results[3].destroyed, true);
  assert.equal(game.results[4].stars, 4);
  assert.equal(game.results[4].shield, false);
  assert.equal(api.ui.invoked[1][0].stars, 1);
});

test("renji-roar contra una carta con escudo: el escudo absorbe y el maná queda gastado", () => {
  const game = freshGame();
  put(game, 0, "mal-906", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "422", { winner: 1, price: 1, stars: 4, shield: true });
  armManual(0, "mal-906", "renji-roar", { params: { damage: 1, gain: 1 }, cardMana: 2 });
  assert.equal(game.mana[0], 7, "el maná se paga al activar");
  api.resolveTarget(1);
  assert.equal(game.results[1].shield, false, "el escudo se consume");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 6, "Guts gana +2 estrellas y no pierde");
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 4, "Renji gana 1 estrella");
  assert.equal(game.mana[0], 7, "el maná gastado no se devuelve");
});

test("un efecto dirigido sin daño es absorbido por el escudo (se gasta y da +2★)", () => {
  const game = freshGame();
  put(game, 0, "13767", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2, shield: true });
  armManual(0, "13767", "law-swap", { cardMana: 0 });
  api.resolveTarget(1);
  assert.equal(game.results[1].shield, false, "el escudo se consume");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 4, "el portador gana su bono de +2★");
  assert.equal(game.results[1].destroyed, undefined, "la carta sobrevive");
  assert.equal(api.ui.targeting, null, "la habilidad queda absorbida y se cierra");
});

test("una invocada con escudo o protección absorbe con su bono", () => {
  const game = freshGame();
  api.ui.invoked = [[], [{ id: "cat-9", name: "Invocada", stars: 2, shield: true }, { id: "cat-10", name: "Protegida", stars: 2 }]];
  api.ui.protectedIds = [[], ["cat-10"]];
  api.ui.negateArmed = [false, false];
  put(game, 0, "129130", { winner: 0, price: 5 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.ui.invoked[1][0].shield, false, "el escudo se gasta");
  assert.equal(api.ui.invoked[1][0].stars, 4, "absorbe y gana +2★");
  assert.equal(api.ui.invoked[1][1].stars, 4, "la protección también absorbe y da +2★");
  assert.ok(api.ui.protectedIds[1].includes("cat-10"), "la protección permanece");
});

test("law-swap sobre una carta propia con escudo no lo consume (dueño real)", () => {
  const game = freshGame();
  put(game, 0, "13767", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2, shield: true });
  armManual(0, "13767", "law-swap", { cardMana: 0 });
  api.resolveTarget(1);
  assert.equal(game.results[1].shield, true, "no se absorbe un efecto propio");
  assert.equal(api.ui.targeting && api.ui.targeting.phase, "second", "la habilidad continúa");
});

test("pay5-delete-any: la protección absorbe pero el coste se paga", () => {
  const game = freshGame();
  game.moneyBonus = [0, 0];
  put(game, 0, "138102", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 3 });
  armManual(0, "138102", "pay5-delete-any", { cardMana: 0 });
  api.ui.protectedIds = [[], ["cat-1"]];
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, undefined, "la protección lo salva");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 5, "y gana +2★");
  assert.equal(game.moneyBonus[0], -5, "el coste se paga igualmente");
});

test("purge-invoked respeta la inmortalidad de las invocadas", () => {
  const game = freshGame();
  const immortalChar = api.characterCatalog.find((c) => (api.abilityFor(c) || {}).effect === "immortal");
  assert.ok(immortalChar, "hay una carta inmortal en el catálogo");
  put(game, 0, "40", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  startManual(0, "40", "purge-invoked", [[], [{ id: "cat-9", name: "Normal", stars: 2 }, { id: String(immortalChar.id), name: "Inmortal", stars: 2 }]]);
  assert.equal(api.ui.invoked[1].length, 1, "solo sobrevive la inmortal");
  assert.equal(String(api.ui.invoked[1][0].id), String(immortalChar.id));
});

test("protección: absorbe el golpe siempre y nunca se gasta", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], ["cat-1"]];
  api.ui.negateArmed = [false, false];
  put(game, 0, "129130", { winner: 0, price: 5 });
  put(game, 1, "cat-1", { winner: 1, stars: 3 });
  put(game, 2, "cat-2", { winner: 1, stars: 3 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 5, "protección absorbe y da +2★");
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 2, "el resto del barrido sí recibe el daño");
  assert.ok(api.ui.protectedIds[1].includes("cat-1"), "la protección permanece");
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 7, "vuelve a absorber");
});

test("inmortal: no muere y sus estrellas nunca bajan de 1", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.negateArmed = [false, false];
  const immortalChar = api.characterCatalog.find((c) => (api.abilityFor(c) || {}).effect === "immortal");
  assert.ok(immortalChar, "hay una carta inmortal en el catálogo");
  put(game, 0, "129130", { winner: 0, price: 5 });
  put(game, 1, String(immortalChar.id), { winner: 1, stars: 1 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[1].destroyed, undefined, "no muere");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 1, "se queda en el suelo de 1★");
  game.results[1].stars = 3;
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2, "por encima del suelo sí pierde estrellas");
});

test("invulnerable: no se puede elegir como objetivo", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.negateArmed = [false, false];
  const untargetableChar = api.characterCatalog.find((c) => (api.abilityFor(c) || {}).effect === "untargetable");
  assert.ok(untargetableChar, "hay una carta invulnerable en el catálogo");
  put(game, 0, "90107", { winner: 0, price: 1, stars: 4 });
  put(game, 1, String(untargetableChar.id), { winner: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, stars: 2 });
  armManual(0, "90107", "psychic-destroy-weaker", { cardMana: 0 });
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, undefined, "la invulnerable no es elegible");
  assert.ok(api.ui.targeting, "sigue esperando un objetivo válido");
  api.resolveTarget(2);
  assert.equal(game.results[2].destroyed, true, "el resto sí es elegible");
});

test("explosion-both: con canHitUntargetable puede borrar una carta intocable del rival", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  game.index = 0;
  game.mana = [3, 3];
  put(game, 0, "89361", { winner: 0, price: 2, stars: 2 });
  put(game, 1, "90169", { winner: 1, price: 1, stars: 2 }); // intocable
  put(game, 2, "cat-2", { winner: 0, price: 1, stars: 2 }); // propia
  api.ui.pendingAbilities[0] = [{ id: "89361", effect: "explosion-both", label: "¡Explosión!", desc: "", params: { canHitUntargetable: 1 }, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.setRandom(() => 0); // elige el primero del pool: el rival intocable
  try {
    api.activateManualAbility(0, 0);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[1].destroyed, true);
  assert.equal(game.results[2].destroyed, undefined);
});

test("explosion-both: solo 1 vez por partida", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  game.index = 0;
  game.mana = [9, 9];
  put(game, 0, "89361", { winner: 0, price: 2, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  const pending = { id: "89361", effect: "explosion-both", label: "¡Explosión!", desc: "", params: { canHitUntargetable: 1 }, mana: 1, limit: "oncePerGame", trigger: "manual" };
  api.ui.pendingAbilities[0] = [pending];
  api.setRandom(() => 0);
  try {
    api.activateManualAbility(0, 0);
    const manaAfterFirst = [...game.mana];
    api.ui.pendingAbilities[0] = [pending];
    api.activateManualAbility(0, 0);
    assert.deepEqual([...game.mana], manaAfterFirst, "la segunda se rechaza antes de pagar maná");
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results.filter((r) => r && r.destroyed).length, 1, "solo explota una vez");
});

test("Kusuo destruye una enemiga con menos estrellas", () => {
  const game = freshGame();
  put(game, 0, "90107", { winner: 0, price: 1, stars: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  assert.ok(startManual(0, "90107", "psychic-destroy-weaker", [[], []]));
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, true);
});

test("Kusuo no puede elegir una enemiga con más estrellas", () => {
  const game = freshGame();
  put(game, 0, "90107", { winner: 0, price: 1, stars: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 5 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  assert.ok(startManual(0, "90107", "psychic-destroy-weaker"));
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, undefined);
  assert.ok(api.ui.targeting, "la habilidad sigue esperando un objetivo válido");
  api.resolveTarget(2);
  assert.equal(game.results[2].destroyed, true);
});

test("Kusuo destruye una invocada enemiga", () => {
  const game = freshGame();
  put(game, 0, "90107", { winner: 0, price: 1, stars: 4 });
  const targeting = startManual(0, "90107", "psychic-destroy-weaker", [[], [{ id: "cat-9", name: "Invocada", stars: 3 }]]);
  assert.ok(targeting);
  api.resolveInvokedTarget(0);
  assert.equal(api.ui.invoked[1][0].destroyed, true);
});

test("Aki pierde 1★ y el objetivo 2★", () => {
  const game = freshGame();
  put(game, 0, "137081", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 5 });
  assert.ok(startManual(0, "137081", "demon-hunt"));
  api.resolveTarget(1);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 3);
});

test("Roy quita 2★ y quema al objetivo", () => {
  const game = freshGame();
  put(game, 0, "68", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 5 });
  assert.ok(startManual(0, "68", "flame-alchemy"));
  api.resolveTarget(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 3);
  assert.equal(game.results[1].burnTurns, 3);
  assert.equal(game.results[0].shield, undefined);
});

// Mafuyu (136844) es max-mana-up desde el lote Pikachu: sube máximo y actual (+1/+1).
test("max-mana-up: Mafuyu sube el máximo y el actual al comprarla", () => {
  const game = freshGame();
  put(game, 0, "136844", { winner: 0, price: 4 });
  game.mana = [2, 3];
  api.onRoundResolved(0);
  assert.deepEqual([...game.mana], [3, 3]);
  assert.deepEqual([...game.maxMana], [4, 3]);

  const game2 = freshGame();
  put(game2, 0, "136844", { winner: 0, price: 4 });
  game2.mana = [3, 3];
  api.onRoundResolved(0);
  assert.deepEqual([...game2.mana], [4, 3]);
  assert.deepEqual([...game2.maxMana], [4, 3]);
});

// leftover-to-points: el saldo solo suma al calcular puntos finales (no en vivo).
test("leftover-to-points: el saldo sobrante suma estrellas al final", () => {
  const game = freshGame();
  put(game, 0, "136837", { winner: 0, price: 9, stars: 2 });
  // saldo = 20 - 9 = 11 → en vivo sigue en 2★; puntos finales = 2★ + 11 = 13★
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2);
  assert.equal(api.pointsForPlayer(0), 13);
});

test("zerotwo-coin-kill: al invocarla elimina una carta al azar (sin dado) y marca ztRolled en la copia invocada", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-155678", { winner: 0, price: 5 });
  put(game, 1, "cat-1", { winner: 1, price: 3 });
  api.setRandom(() => 0.9); // elige la última del pool (la rival)
  try {
    api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[0].winner, 0);
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "124381");
  assert.equal(api.ui.invoked[0][0].ztRolled, true);
  assert.equal(game.results[1].destroyed, true, "elimina a la rival elegida");
});

test("zerotwo-coin-kill: elimina y luego suma el bonus de Hiro", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-155678", { winner: 0, price: 5, stars: 2 });
  put(game, 1, "124381", { winner: 0, price: 5, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 3, stars: 2 });
  api.setRandom(() => 0.9); // elige la rival
  try {
    api.applyAutoAbility(0, game.openings[1], 1, game.results[1]);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[2].destroyed, true);
  assert.equal(game.results[1].stars, 3); // Hiro sigue vivo tras la matanza: +1★
});

test("zerotwo-coin-kill: solo elimina 1 vez por partida", () => {
  const game = freshGame();
  api.ui.invoked = [[{ id: "124381", name: "Zero Two", ztRolled: true }], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "124381", { winner: 0, price: 5 });
  put(game, 1, "cat-1", { winner: 1, price: 3 });
  api.setRandom(() => 0.9);
  try {
    api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[1].destroyed, undefined, "la segunda copia no vuelve a matar");
});

test("snapshot: rebobina maxItems, openings transformados e invocadas mutadas", () => {
  const game = freshGame();
  game.maxItems = 4;
  game.openings[0] = { id: "orig", name: "Orig" };
  api.ui.invoked = [[{ id: "cat-9", name: "Inv", starDelta: 0 }], []];
  const snap = api.snapshotAbilities();
  game.maxItems = 5; // Frieren tras el snapshot
  game.openings[0] = { id: "changed", name: "Changed" }; // Edward tras el snapshot
  api.ui.invoked[0][0].starDelta = 3; // mutación in situ de una invocada
  game.instantWinner = 0;
  game.finished = true;
  api.ui.abilitySnapshots = [snap];
  api.restoreAbilitySnapshot(0);
  assert.equal(game.maxItems, 4);
  assert.equal(game.openings[0].id, "orig");
  assert.equal(api.ui.invoked[0][0].starDelta, 0);
  assert.equal(game.instantWinner, undefined);
  assert.equal(game.finished, false);
});

test("ally-stars-bonus: Izumi gana 5★ con Kyouko vivo y pierde el bonus al morir ella", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  put(game, 0, "66173", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "66171", { winner: 0, price: 1, stars: 2 });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 7);
  assert.equal(api.cardStars(game.openings[1], 0, game.results[1]), 7);
  game.results[1].destroyed = true;
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2);

  const game2 = freshGame();
  api.ui.invoked = [[], []];
  put(game2, 0, "66173", { winner: 0, price: 1, stars: 2 });
  put(game2, 1, "66171", { winner: 1, price: 1, stars: 2 }); // partner en el equipo rival
  assert.equal(api.cardStars(game2.openings[0], 0, game2.results[0]), 2);
});

test("titan-curiosity: Hange gana 5★ si hay una carta viva de más de 10★", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  put(game, 0, "71121", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 10 });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2);
  game.results[1].stars = 11;
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 7);
  game.results[1].destroyed = true;
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2);
  game.results[0].stars = 11; // se cuenta a sí misma una sola vez, sin bucle infinito
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 16);
});

test("precision-shot: Midorima suma 3★ por carta de Kuroko viva", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  const other = api.characterCatalog.find((c) => c.anime === "Kuroko's Basketball" && String(c.id) !== "mal-22253");
  assert.ok(other, "hay otro personaje de Kuroko en el catálogo");
  put(game, 0, "mal-22253", { winner: 0, price: 1, stars: 2 });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 5); // se cuenta a sí misma
  put(game, 1, String(other.id), { winner: 1, price: 1, stars: 2 });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 8);
  game.results[1].destroyed = true;
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 5);
  assert.equal(game.results[0].stars, 2, "el bonus no se escribe en las estrellas guardadas");
});

// Lote 68 - Task 5: pasivas al comprar.
test("Hitagi entra como invocada sin ocupar hueco", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "22037", { winner: 0, price: 5 });
  api.onRoundResolved(0);
  assert.equal(game.results[0].movedFrom, 0);
  assert.equal(game.results[0].slotFreed, true);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 1), 0, "no ocupa hueco");
  const hitagiIndex = api.characterCatalog.findIndex((c) => String(c.id) === "22037");
  const expected = api.baseStarsForIndex(hitagiIndex);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), expected, "cuenta sus estrellas");
  assert.equal(api.pointsForPlayer(0), expected, "cuenta para los puntos");

  // Puede recibir escudos: el escudo de su resultado absorbe el primer golpe.
  game.results[0].shield = true;
  put(game, 1, "129130", { winner: 1, price: 1 });
  api.applyAutoAbility(1, game.openings[1], 1, game.results[1]);
  assert.equal(game.results[0].shield, false);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), expected + 2, "el escudo da +2 estrellas");
});

test("Hinata sube maná máximo y actual", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "64769", { winner: 0, price: 4 });
  game.mana = [1, 3];
  game.maxMana = [3, 3];
  api.onRoundResolved(0);
  assert.deepEqual([...game.mana], [3, 3]);
  assert.deepEqual([...game.maxMana], [5, 3]);
});

test("Murasakibara escuda a un aliado", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-36976", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  let calls = 0;
  api.setRandom(() => { calls += 1; return 0; });
  try {
    api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  } finally {
    api.resetRandom();
  }
  assert.equal(calls, 1, "consume exactamente 1 tirada de RNG");
  assert.equal(game.results[1].shield, true);
  assert.equal(game.results[0].shield, undefined, "se excluye a sí misma si hay otro aliado");

  // Sin otros aliados vivos se escuda a sí misma.
  const solo = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(solo, 0, "mal-36976", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, solo.openings[0], 0, solo.results[0]);
  assert.equal(solo.results[0].shield, true);
});

test("Kagami invoca a Kuroko una sola vez", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-18770", { winner: 0, price: 5 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "mal-18769");
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.ui.invoked[0].length, 1, "Kuroko no se duplica");
});

// Lote 68 - Task 6: estados manuales.
function armManual(index, id, effect, options = {}) {
  const game = api.ui.game;
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  api.ui.manualCostPlus = [0, 0];
  api.ui.nextPurchaseStarPenalty = [0, 0];
  game.index = 0;
  game.mana = Array.isArray(options.mana) ? [...options.mana] : [9, 9];
  if (!game.results[index] || game.results[index].winner !== 0) put(game, index, id, { winner: 0, price: 1, stars: 2 });
  api.ui.pendingAbilities[0] = [{ id, effect, label: id, desc: "", params: options.params || {}, mana: options.cardMana ?? 0, limit: options.limit || "oncePerGame", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  return api.ui.targeting;
}

test("Yuu quita un hueco al rival", () => {
  const game = freshGame();
  put(game, 0, "121102", { winner: 0, price: 1, stars: 2 });
  game.teamBonusSlots = [0, 2];
  armManual(0, "121102", "social-pressure", { cardMana: 3 });
  assert.deepEqual([...game.teamBonusSlots], [0, 1]);
  assert.equal(AuctionState.maxItemsFor(game, 1), game.maxItems + 1, "el rival pierde un hueco de fichar");
  assert.equal(game.mana[0], 6);

  // 1/partida: la segunda activación se rechaza antes de pagar maná.
  api.ui.pendingAbilities[0] = [{ id: "121102", effect: "social-pressure", label: "x", desc: "", params: {}, mana: 3, limit: "oncePerGame", trigger: "manual" }];
  game.mana = [9, 9];
  api.activateManualAbility(0, 0);
  assert.deepEqual([...game.teamBonusSlots], [0, 1]);
  assert.equal(game.mana[0], 9);

  // Nunca baja de 0.
  const game2 = freshGame();
  put(game2, 0, "121102", { winner: 0, price: 1, stars: 2 });
  game2.teamBonusSlots = [0, 0];
  armManual(0, "121102", "social-pressure", { cardMana: 3 });
  assert.deepEqual([...game2.teamBonusSlots], [0, 0]);
});

test("Joutarou silencia y penaliza la próxima compra", () => {
  const game = freshGame();
  put(game, 0, "4003", { winner: 0, price: 1, stars: 2 });
  armManual(0, "4003", "star-platinum", { cardMana: 1 });
  assert.deepEqual([...api.ui.silenced], [false, true]);
  assert.deepEqual([...api.ui.nextPurchaseStarPenalty], [0, 1]);
  assert.equal(game.mana[0], 8);

  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 4 });
  api.onRoundResolved(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 3, "la próxima compra pierde 1★");
  assert.deepEqual([...api.ui.nextPurchaseStarPenalty], [0, 0], "solo la próxima compra");

  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 4 });
  api.onRoundResolved(2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 4, "la siguiente ya no se penaliza");

  // Mínimo 1★.
  api.ui.nextPurchaseStarPenalty = [0, 1];
  put(game, 3, "cat-3", { winner: 1, price: 1, stars: 1 });
  api.onRoundResolved(3);
  assert.equal(api.cardStars(game.openings[3], 1, game.results[3]), 1);
});

test("Asta encarece las manuales del rival", () => {
  const game = freshGame();
  put(game, 0, "123285", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  armManual(0, "123285", "anti-magic", { cardMana: 1 });
  assert.deepEqual([...api.ui.manualCostPlus], [0, 1]);
  assert.equal(game.mana[0], 8);

  // Manual del rival con coste base 1 → paga 2.
  game.mana = [9, 5];
  api.ui.turnActive = 1;
  api.ui.silenced = [false, false];
  api.ui.pendingAbilities[1] = [{ id: "cat-1", effect: "steal-mana", label: "x", desc: "", params: {}, mana: 1, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(1, 0);
  assert.equal(game.mana[1], 3, "el rival paga +1 maná");

  // La manual propia sigue costando lo mismo.
  game.mana = [9, 9];
  api.ui.turnActive = 0;
  api.ui.pendingAbilities[0] = [{ id: "123285", effect: "steal-mana", label: "x", desc: "", params: {}, mana: 1, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(game.mana[0], 8, "Asta no encarece sus propias manuales");
});

test("Shinobu paga 5 y aplica 1d2", () => {
  const game = freshGame();
  game.moneyBonus = [0, 0];
  game.maxMana = [3, 3];
  put(game, 0, "23602", { winner: 0, price: 1, stars: 2 });
  api.setRandom(() => 0.1); // 1d2 = 1
  try {
    armManual(0, "23602", "magic-donut", { cardMana: 0 });
  } finally {
    api.resetRandom();
  }
  assert.equal(game.moneyBonus[0], -5, "paga 5 €");
  assert.deepEqual([...game.maxMana], [4, 3], "+1 maná máximo");
  assert.deepEqual([...game.mana], [10, 9], "+1 maná recargado");

  const game2 = freshGame();
  game2.moneyBonus = [0, 0];
  put(game2, 0, "23602", { winner: 0, price: 1, stars: 2 });
  api.setRandom(() => 0.9); // 1d2 = 2
  try {
    armManual(0, "23602", "magic-donut", { cardMana: 0 });
  } finally {
    api.resetRandom();
  }
  assert.equal(game2.moneyBonus[0], -5);
  assert.equal(api.cardStars(game2.openings[0], 0, game2.results[0]), 3, "+1★ a sí misma");

  // Sin 5 € no se puede usar (no se cobra ni se marca).
  const game3 = freshGame();
  game3.moneyBonus = [-16, 0]; // saldo 4
  put(game3, 0, "23602", { winner: 0, price: 1, stars: 2 });
  armManual(0, "23602", "magic-donut", { cardMana: 0 });
  assert.equal(game3.moneyBonus[0], -16);
  assert.equal(game3.results[0]["once_magic-donut"], undefined);
});

test("Erwin sacrifica aliado y enemigo", () => {
  const game = freshGame();
  put(game, 0, "46496", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2, shield: true });
  const targeting = armManual(0, "46496", "cavalry-charge", { cardMana: 1 });
  assert.equal(targeting.phase, "ally");
  api.resolveTarget(0); // puede elegirse a sí mismo
  assert.equal(api.ui.targeting.phase, "enemy");
  api.resolveTarget(2); // el escudo no salva del sacrificio
  assert.equal(game.results[0].destroyed, true);
  assert.equal(game.results[2].destroyed, true);
  assert.equal(game.results[1].destroyed, undefined);
  assert.equal(api.ui.targeting, null);

  // Un enemigo protegido no es objetivo válido.
  const game2 = freshGame();
  put(game2, 0, "46496", { winner: 0, price: 1, stars: 3 });
  put(game2, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  armManual(0, "46496", "cavalry-charge", { cardMana: 1 });
  api.resolveTarget(0);
  api.ui.protectedIds[1].push("cat-1");
  api.resolveTarget(1);
  assert.equal(game2.results[1].destroyed, undefined);
  assert.equal(api.ui.targeting.phase, "enemy", "sigue esperando un enemigo válido");
});

// Lote 68 - Task 7: efectos complejos.
function resetComplexState() {
  api.ui.negateArmed = [false, false];
  api.ui.zonaPending = [false, false];
  api.ui.perfectCopyArmed = [false, false];
  api.ui.perfectCopyQueue = [null, null];
  api.ui.manualCostPlus = [0, 0];
  api.ui.nextPurchaseStarPenalty = [0, 0];
  api.ui.silenced = [false, false];
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
}

test("Anya impide morir por daño, por eliminación directa y por sacrificio (ambos equipos)", () => {
  api.customAbilities["test-anya"] = { effect: "no-death-aura", label: "Leer la mente" };
  api.customAbilities["test-drain"] = { effect: "star-drain-all-enemies", label: "Drenar" };
  resetComplexState();

  // Daño: Anya (equipo 1) deja a 1★ a una aliada que llegaría a 0★.
  const game = freshGame();
  put(game, 0, "test-drain", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "test-anya", { winner: 1, price: 1, stars: 3 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 1 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[2].destroyed, undefined, "no muere por daño");
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2, "Anya también sobrevive (3→2)");

  // Anya misma a 1★: se queda a 1★.
  game.results[1].stars = 1;
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[1].destroyed, undefined, "Anya no muere");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 1);

  // Eliminación directa: la carta más fuerte del rival sobrevive.
  const game2 = freshGame();
  put(game2, 0, "test-killer", { winner: 0, price: 1, stars: 2 });
  put(game2, 1, "test-anya", { winner: 1, price: 1, stars: 3 });
  put(game2, 2, "cat-2", { winner: 1, price: 1, stars: 5 });
  armManual(0, "test-killer", "saitama-punch", { cardMana: 0 });
  assert.equal(game2.results[2].destroyed, undefined, "no muere por eliminación directa");
  assert.equal(api.cardStars(game2.openings[2], 1, game2.results[2]), 1);

  // Sacrificio: la fuente (equipo 0) y el objetivo (equipo 1) se quedan a 1★.
  const game3 = freshGame();
  put(game3, 0, "test-dazai", { winner: 0, price: 1, stars: 2 });
  put(game3, 1, "test-anya", { winner: 1, price: 1, stars: 3 });
  put(game3, 2, "cat-2", { winner: 1, price: 1, stars: 4 });
  armManual(0, "test-dazai", "dazai-sacrifice", { cardMana: 0 });
  api.resolveTarget(2);
  assert.equal(game3.results[0].destroyed, undefined, "el sacrificado no muere");
  assert.equal(game3.results[2].destroyed, undefined, "el objetivo del sacrificio no muere");
  assert.equal(api.cardStars(game3.openings[0], 0, game3.results[0]), 1);
  assert.equal(api.cardStars(game3.openings[2], 1, game3.results[2]), 1);
});

test("Akashi reparte 5★", () => {
  api.customAbilities["test-akashi"] = { effect: "emperor-eye", params: { spread: 5 }, label: "Emperor Eye" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-akashi", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 1 });
  put(game, 2, "cat-2", { winner: 0, price: 1, stars: 1 });
  put(game, 3, "cat-3", { winner: 1, price: 1, stars: 1 }); // enemigo: no recibe
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  // 3 aliados vivos en orden de hueco, 5★ en round-robin: +2, +2, +1.
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 4);
  assert.equal(api.cardStars(game.openings[1], 0, game.results[1]), 3);
  assert.equal(api.cardStars(game.openings[2], 0, game.results[2]), 2);
  assert.equal(api.cardStars(game.openings[3], 1, game.results[3]), 1);
});

test("Aomine deja al rival con la mitad al entrar", () => {
  api.customAbilities["test-aomine"] = { effect: "zona", limit: "oncePerGame", label: "Zona" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-aomine", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.ui.zonaPending[1], true, "la próxima carta del rival entra a la mitad");

  // Próxima compra del rival: entra con la mitad (4 → 2).
  game.index = 1;
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 4 });
  api.onRoundResolved(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(api.ui.zonaPending[1], false);

  // La siguiente entra entera.
  game.index = 2;
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 4 });
  api.onRoundResolved(2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 4);

  // Invocación del rival: también a la mitad (5 → 2).
  api.ui.zonaPending[1] = true;
  const inv = api.pushInvoked(1, { id: "cat-9", name: "Invocada", anime: "Test", stars: 5 });
  assert.equal(inv.stars, 2);
  assert.equal(api.ui.zonaPending[1], false);
});

test("Kise copia y lanza la manual del rival", () => {
  api.customAbilities["test-kise"] = { effect: "perfect-copy", limit: "oncePerGame", label: "Perfect Copy" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-kise", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "test-rival", { winner: 1, price: 1, stars: 3 });
  put(game, 2, "cat-2", { winner: 0, price: 1, stars: 5 }); // víctima del retumbar rival
  put(game, 3, "cat-3", { winner: 1, price: 1, stars: 5 }); // víctima de la copia de Kise
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); // arma Perfect Copy
  assert.equal(api.ui.perfectCopyArmed[0], true);
  game.mana = [9, 9];
  api.ui.turnActive = 1;
  api.ui.turnRound = 0;
  api.ui.pendingAbilities[1] = [{ id: "test-rival", effect: "retumbar", label: "Retumbar", desc: "", params: {}, mana: 1, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(1, 0);
  // El rival usa Retumbar (equipo 0 pierde 1★)...
  assert.equal(api.cardStars(game.openings[2], 0, game.results[2]), 4);
  // ...y la copia de Kise se lanza sola: equipo 1 pierde 1★.
  assert.equal(api.cardStars(game.openings[3], 1, game.results[3]), 4);
  // Kise paga el maná efectivo del rival: ambos 9 → 8.
  assert.deepEqual([...game.mana], [8, 8]);
  assert.equal(api.ui.perfectCopyArmed[0], false);
  assert.ok(!api.ui.pendingAbilities[0].some((p) => p.effect === "retumbar"), "la copia no se queda pendiente");
});

test("Nezuko sube al morir una carta", () => {
  api.customAbilities["test-nezuko"] = { effect: "demon-blood", params: { stars: 6 }, label: "Sangre de demonio" };
  api.customAbilities["test-drain"] = { effect: "star-drain-all-enemies", label: "Drenar" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-nezuko", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 1 });
  put(game, 2, "test-drain", { winner: 0, price: 1, stars: 2 });
  let rolls = 0;
  api.setRandom(() => { rolls += 1; return 0.99; });
  try {
    api.applyAutoAbility(0, game.openings[2], 2, game.results[2]);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[1].destroyed, true, "la carta muere normalmente");
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 8, "Nezuko gana +6★");
  assert.equal(rolls, 1, "una sola tirada de RNG");
  assert.equal(game.results[2].shield, true, "0.99 elige al último aliado vivo");
  assert.equal(Boolean(game.results[0].shield), false);
});

test("Kise copia coin-toss sin adelantarse al objetivo del rival", () => {
  api.customAbilities["test-kise"] = { effect: "perfect-copy", limit: "oncePerGame", label: "Perfect Copy" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-kise", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "test-saitama", { winner: 1, price: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 0, price: 1, stars: 3 }); // objetivo del rival
  put(game, 3, "cat-3", { winner: 1, price: 1, stars: 3 }); // objetivo de la copia
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); // arma Perfect Copy
  game.mana = [9, 9];
  api.ui.turnActive = 1;
  api.ui.turnRound = 0;
  api.ui.pendingAbilities[1] = [{ id: "test-saitama", effect: "coin-toss", label: "Moneda", desc: "", params: {}, mana: 1, limit: "unlimited", trigger: "manual" }];
  let rolls = 0;
  api.setRandom(() => { rolls += 1; return 0.1; }); // siempre cara
  try {
    api.activateManualAbility(1, 0);
    // El objetivo del rival está abierto YA (sin setTimeout) y la copia aún no se lanzó.
    assert.equal(api.ui.targeting && api.ui.targeting.pid, 1);
    api.resolveTarget(2); // el rival elimina cat-2
    // Ahora la copia se lanza: vuelve a tirar moneda (cara) y abre SU objetivo.
    assert.equal(api.ui.targeting && api.ui.targeting.pid, 0);
    api.resolveTarget(3); // la copia elimina cat-3
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[2].destroyed, true);
  assert.equal(game.results[3].destroyed, true);
  assert.equal(rolls, 2, "una tirada por cada moneda");
});

// Paridad lote 68: coste declarado y parámetros como fuente de verdad.
test("Makima Control declara 1 de maná: la ficha y el cobro coinciden", () => {
  resetComplexState();
  const game = freshGame();
  put(game, 0, "137080", { winner: 0, price: 1, stars: 2 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.mana, 1, "Control debe declarar su maná explícito");
  assert.ok(ability.desc.includes("Cuesta 1"), `la ficha muestra el coste real: ${ability.desc}`);
  assert.equal(api.abilityManaCost(0, "137080", "steal-one-star-men", ability.params, ability.mana), 1);
});

test("bakugou-dice: el área depende del parámetro aoe, no del id de la carta", () => {
  const game = freshGame();
  put(game, 0, "test-baku", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 3 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 3 });
  api.setRandom(() => 0); // 1d2 = 1
  try {
    armManual(0, "test-baku", "bakugou-dice", { params: { sides: 2, aoe: 1 }, cardMana: 0 });
  } finally {
    api.resetRandom();
  }
  assert.equal(api.ui.targeting, null, "con aoe resuelve en área sin pedir objetivo");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 2);
});

test("coin-toss automático: cruz no abre objetivo ni drena el dinero", () => {
  api.customAbilities["test-coin"] = { effect: "coin-toss", label: "Moneda" };
  resetComplexState();
  const game = freshGame();
  put(game, 0, "test-coin", { winner: 0, price: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 3 });
  game.moneyBonus = [0, 0];
  api.ui.targeting = null;
  api.setRandom(() => 0.9); // cruz
  try {
    api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  } finally {
    api.resetRandom();
  }
  assert.equal(api.ui.targeting, null, "cruz no abre targeting");
  assert.deepEqual([...game.moneyBonus], [0, 0], "cruz no toca el dinero");
});

test("Asuka: el bono de la más cara se ve en las estrellas de la carta", () => {
  const game = freshGame();
  put(game, 0, "94", { winner: 0, price: 10, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 3, stars: 5 });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 14, "2★ + 12 del bono");
  assert.equal(api.pointsForPlayer(0), 14);
  assert.equal(game.results[0].stars, 2, "el bono no se escribe en las estrellas guardadas");
  game.results[1].price = 11;
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2, "sin ser la más cara no hay bono");
});



test("Kurapika (Emperor Time): una baja de su equipo tira 1d6 y le da estrellas", () => {
  const game = freshGame();
  put(game, 0, "28", { winner: 0, price: 3, stars: 2 });
  put(game, 1, "89198", { winner: 0, price: 1, stars: 2 });
  put(game, 2, "94", { winner: 1, price: 2, stars: 3 });
  api.setRandom(() => 0.5); // 1d6 = 4
  try {
    // Dazai se sacrifica al activar: es una baja del equipo de Kurapika.
    armManual(1, "89198", "dazai-sacrifice", { cardMana: 0 });
    api.resolveTarget(2);
  } finally {
    api.resetRandom();
  }
  assert.equal(game.results[1].destroyed, true, "Dazai se destruye");
  assert.equal(game.results[0].stars, 6, "Kurapika 2 + 4 del dado");
});

test("copy-ability: no copia pasivas, solo habilidades activables", () => {
  const game = freshGame();
  put(game, 0, "85", { winner: 0, price: 1 });
  put(game, 1, "23277", { winner: 1, price: 1 }); // pasiva
  put(game, 2, "27", { winner: 1, price: 1 }); // manual
  armManual(0, "85", "copy-ability", { cardMana: 0 });
  api.resolveTarget(1);
  assert.ok(api.ui.targeting && api.ui.targeting.effect === "copy-ability", "la pasiva se rechaza y sigue eligiendo");
  assert.equal(api.ui.pendingAbilities[0].filter((p) => p.effect === "conditional-triple-komugi").length, 0, "no se copia la pasiva");
});

test("Gojou gana la puja actual gratis, 1 vez por partida y solo con la puja sin resolver", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.pendingAbilities = [[], []];
  api.ui.abilitySnapshots = [];
  put(game, 0, "127691", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: null, price: null, unsold: false });
  put(game, 2, "cat-2", { winner: null, price: null, unsold: false });
  game.index = 1;
  game.mana = [3, 3];
  game.moneyBonus = [0, 0];
  game.bids[1] = [2, 1];
  api.ui.turnActive = 0;
  api.ui.turnRound = 1;
  const pending = { id: "127691", effect: "win-current-auction", label: "Infinito", desc: "", params: {}, mana: 1, limit: "oncePerGame", trigger: "manual" };
  api.ui.pendingAbilities[0] = [{ ...pending }];
  api.activateManualAbility(0, 0);
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].price, 0);
  assert.equal(game.results[1].unsold, false);
  assert.equal(game.results[1].bid, 2, "conserva la puja registrada");
  assert.equal(game.mana[0], 2);
  assert.equal(game.results[0]["once_win-current-auction"], true);
  assert.equal(api.ui.historyLog.some((e) => e.type === "buy" && e.round === 2 && e.pid === 0 && e.price === 0), true);

  // 1/partida: otra puja abierta no deja volver a usarlo ni cobra maná.
  game.index = 2;
  game.mana = [9, 9];
  api.ui.turnRound = 2;
  api.ui.pendingAbilities[0] = [{ ...pending }];
  api.activateManualAbility(0, 0);
  assert.equal(game.results[2].winner, null);
  assert.equal(game.mana[0], 9);

  // Ronda ya resuelta o fase de resultados: no se usa ni se cobra.
  const game2 = freshGame();
  resetComplexState();
  api.ui.pendingAbilities = [[], []];
  put(game2, 0, "127691", { winner: 0, price: 1, stars: 2 });
  put(game2, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  game2.index = 1;
  game2.mana = [3, 3];
  api.ui.turnActive = 0;
  api.ui.turnRound = 1;
  api.ui.pendingAbilities[0] = [{ ...pending }];
  api.activateManualAbility(0, 0);
  assert.equal(game2.mana[0], 3);
  assert.equal(game2.results[1].winner, 1);
  assert.equal(game2.results[0]["once_win-current-auction"], undefined);

  api.ui.screen = "results";
  api.ui.turnActive = 1;
  game2.finished = true;
  game2.index = 2;
  game2.mana = [3, 3];
  api.ui.pendingAbilities[0] = [{ ...pending }];
  api.activateManualAbility(0, 0);
  assert.equal(game2.mana[0], 3);
  api.ui.screen = "start";
  game2.finished = false;
});

test("Makima roba por estrellas base: 2★ base mejorada entra y 3★ base dañada no", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.pendingAbilities = [[], []];
  put(game, 0, "137080", { winner: 0, price: 1, stars: 2 });
  const lowIdx = api.characterCatalog.findIndex((c, i) => api.baseStarsForIndex(i) <= 2);
  const highIdx = api.characterCatalog.findIndex((c, i) => api.baseStarsForIndex(i) === 3);
  assert.ok(lowIdx >= 0 && highIdx >= 0);
  const low = api.characterCatalog[lowIdx];
  const high = api.characterCatalog[highIdx];
  put(game, 1, String(low.id), { winner: 1, price: 1, stars: 5 }); // base 2★, actual 5★
  put(game, 2, String(high.id), { winner: 1, price: 1, stars: 1 }); // base 3★, actual 1★
  game.index = 0;
  game.mana = [3, 3];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.pendingAbilities[0] = [{ id: "137080", effect: "steal-one-star-men", label: "Control", desc: "", params: { maxStars: 2 }, mana: 1, limit: "oncePerGame", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].stolenMakima, true);
  assert.equal(game.results[2].winner, 1);
  assert.equal(game.results[2].stolenMakima, undefined);
});

test("Alluka revive y puede matar a una carta viva del rival (ambos equipos en el sorteo)", () => {
  const game = freshGame();
  resetComplexState();
  put(game, 0, "mal-52425", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0, destroyedPrice: 3 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  const targeting = startManual(0, "mal-52425", "alluka-trade-revive");
  assert.ok(targeting && targeting.effect === "alluka-trade-revive");
  api.resolveTarget(1);
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].destroyed, undefined);
  assert.equal(game.results[2].destroyed, true, "muere la rival");
  assert.equal(game.results[2].destroyedOwner, 1);
  assert.equal(game.results[0].destroyed, undefined);
});

test("Kafka limpia las cartas eliminadas de ambos equipos como manual 0◆ 1 vez por partida", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.pendingAbilities = [[], []];
  api.ui.screen = "start";
  put(game, 0, "mal-187463", { winner: 0, price: 4, stars: 2 });
  put(game, 1, "cat-1", { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0, destroyedPrice: 3 });
  put(game, 2, "cat-2", { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 1, destroyedPrice: 2 });
  api.ui.invoked = [[{ id: "cat-8", name: "Invocada muerta", destroyed: true }], [{ id: "cat-9", name: "Otra", destroyed: true }]];
  api.ui.negateArmed = [false, false];
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "clean-destroyed");
  assert.equal(ability.mana, 0);
  assert.equal(ability.limit, "oncePerGame");
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  api.onRoundResolved(0);
  assert.equal(game.results[1].destroyed, true, "al comprarla ya no se limpia sola");
  assert.ok(api.ui.pendingAbilities[0].some((pending) => pending.effect === "clean-destroyed"));
  api.activateManualAbility(0, 0);
  assert.equal(Boolean(game.results[1].destroyed), false);
  assert.equal(game.results[1].unsold, true);
  assert.equal(game.results[1].winner, null);
  assert.equal(Boolean(game.results[2].destroyed), false);
  assert.equal(game.results[2].unsold, true);
  assert.equal(api.ui.invoked[0].length, 0);
  assert.equal(api.ui.invoked[1].length, 0);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 3), 1, "solo cuenta Kafka: las eliminadas liberan su hueco");
  game.mana = [5, 5];
  api.activateManualAbility(0, 0);
  assert.deepEqual([...game.mana], [5, 5], "1 vez por partida: el segundo intento no hace nada");
});

test("Orochimaru transforma en un personaje de 3★ base o más", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.pendingAbilities = [[], []];
  put(game, 0, "mal-2455", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  const lowIdx = api.characterCatalog.findIndex((c, i) => api.baseStarsForIndex(i) < 3 && api.abilityFor(c));
  const highIdx = api.characterCatalog.findIndex((c, i) => api.baseStarsForIndex(i) >= 3 && api.abilityFor(c) && String(c.id) !== "mal-2455");
  assert.ok(lowIdx >= 0 && highIdx >= 0);
  const low = api.characterCatalog[lowIdx];
  const high = api.characterCatalog[highIdx];
  put(game, 2, String(low.id), { winner: null, price: null, unsold: true });
  put(game, 3, String(high.id), { winner: null, price: null, unsold: true });
  put(game, 4, "cat-4", { winner: 0, price: 1, stars: 2 });
  game.index = 4;
  game.mana = [3, 3];
  api.ui.turnActive = 0;
  api.ui.turnRound = 4;
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "transform-own");
  assert.equal(ability.params.minStars, 3);
  assert.ok(ability.desc.includes("3★ base o más"), `la ficha indica el mínimo real: ${ability.desc}`);
  api.ui.pendingAbilities[0] = [{ id: "mal-2455", effect: "transform-own", label: ability.label, desc: ability.desc, params: { ...ability.params }, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.setRandom(() => 0);
  try {
    api.activateManualAbility(0, 0);
  } finally {
    api.resetRandom();
  }
  assert.equal(String(game.openings[1].id), String(high.id), "el candidato de 1-2★ base se descarta");
  assert.deepEqual([...game.mana], [1, 3]);
});

// Lote 68-2: estados (provocación, veneno, quemadura), personajes y auto-pasar.
test("Darkness: Provocación (self-taunt) marca taunt en su carta", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "89363", { winner: 0, price: 1, stars: 4 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "self-taunt");
  assert.equal(ability.mana, 1);
  armManual(0, "89363", "self-taunt", { cardMana: 1 });
  assert.equal(game.results[0].taunt, true);
  assert.equal(game.mana[0], 8);
  assert.ok(api.ui.historyLog.some((entry) => entry.type === "taunt"));
});

test("Provocación: las habilidades de un solo objetivo deben elegir al provocador; las de área no cambian", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "5187", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "89363", { winner: 1, price: 1, stars: 4, taunt: true });
  put(game, 2, "40", { winner: 1, price: 1, stars: 4 });
  game.mana = [9, 9];
  game.index = 0;
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.pendingAbilities = [[], []];
  api.ui.pendingAbilities[0] = [{ id: "5187", effect: "fire-strike", label: "Dragón de fuego", desc: "", params: {}, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "fire-strike");
  assert.equal(game.mana[0], 7);
  api.resolveTarget(2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 4, "el no provocador no es objetivo válido");
  assert.ok(api.ui.targeting, "sigue esperando un objetivo válido");
  api.resolveTarget(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 3);
  assert.equal(game.results[1].burnTurns, 3);
  assert.equal(api.ui.targeting, null);

  const area = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(area, 0, "40882", { winner: 0, price: 1, stars: 2 });
  put(area, 1, "89363", { winner: 1, price: 1, stars: 4, taunt: true });
  put(area, 2, "40", { winner: 1, price: 1, stars: 4 });
  armManual(0, "40882", "retumbar", { cardMana: 2 });
  assert.equal(area.results[2].stars, 3, "Retumbar (área) sigue golpeando a todos");
  assert.equal(area.results[1].stars, 3);
});

test("Provocación: si la provocadora es intocable la habilidad no se puede lanzar; con varias se elige entre ellas", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "5187", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "90169", { winner: 1, price: 1, stars: 3, taunt: true });
  put(game, 2, "40", { winner: 1, price: 1, stars: 3 });
  game.mana = [9, 9];
  game.index = 0;
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.pendingAbilities = [[], []];
  api.ui.pendingAbilities[0] = [{ id: "5187", effect: "fire-strike", label: "Dragón", desc: "", params: {}, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.targeting, null, "no hay provocadora legal");
  assert.deepEqual([...game.mana], [9, 9], "no cobra maná si no se puede lanzar");

  const multi = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(multi, 0, "5187", { winner: 0, price: 1, stars: 2 });
  put(multi, 1, "89363", { winner: 1, price: 1, stars: 4, taunt: true });
  put(multi, 2, "2072", { winner: 1, price: 1, stars: 4, taunt: true });
  put(multi, 3, "40", { winner: 1, price: 1, stars: 4 });
  armManual(0, "5187", "fire-strike", { cardMana: 2 });
  assert.ok(api.ui.targeting);
  api.resolveTarget(3);
  assert.ok(api.ui.targeting, "con varias provocadoras el atacante elige entre ellas");
  api.resolveTarget(2);
  assert.equal(multi.results[2].burnTurns, 3);
});

test("Provocación también aplica a provocadoras invocadas", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "136070", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 3 });
  startManual(0, "136070", "poison-one", [[], [{ id: "136070", name: "Shinobu", stars: 3, taunt: true }]]);
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "poison-one");
  api.resolveTarget(1);
  assert.ok(api.ui.targeting, "la carta en hueco no es la provocadora");
  api.resolveInvokedTarget(0);
  assert.equal(api.ui.invoked[1][0].poisoned, true);
});

test("Veneno: -1★ por ronda, mínimo 1★, nunca destruye y termina al llegar a 1★", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.historyLog = [];
  put(game, 0, "40", { winner: 0, price: 1, stars: 3, poisoned: true });
  put(game, 1, "40", { winner: 1, price: 1, stars: 1, poisoned: true });
  api.endOfRoundStates(game, 0);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 2);
  assert.equal(game.results[0].poisoned, true);
  assert.equal(game.results[1].poisoned, false, "el veneno termina al llegar a 1★");
  assert.equal(game.results[1].destroyed, undefined, "el veneno nunca destruye");
  api.endOfRoundStates(game, 0);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 1);
  assert.equal(game.results[0].poisoned, false);
  assert.equal(game.results[0].destroyed, undefined);
  assert.ok(api.ui.historyLog.some((entry) => entry.type === "poison-tick"));
  assert.ok(api.ui.historyLog.some((entry) => entry.type === "poison-end"));
});

test("Chopper: 2★ base, entra como invocada y cura el veneno aliado al final de la ronda", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.historyLog = [];
  const chopperIdx = api.characterCatalog.findIndex((c) => String(c.id) === "309");
  assert.ok(chopperIdx >= 0);
  assert.equal(api.baseStarsForIndex(chopperIdx), 2);
  put(game, 0, "309", { winner: 0, price: 1, stars: 2, poisoned: true });
  put(game, 1, "40", { winner: 0, price: 1, stars: 3, poisoned: true });
  api.ui.invoked = [[{ id: "62", name: "Zoro", stars: 3, poisoned: true }], [{ id: "40", name: "Rival", stars: 3, poisoned: true }]];
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[0].movedFrom, 0);
  assert.equal(game.results[0].slotFreed, true);
  api.endOfRoundStates(game, 0);
  assert.equal(game.results[0].poisoned, false);
  assert.equal(game.results[1].poisoned, false);
  assert.equal(api.cardStars(game.openings[1], 0, game.results[1]), 3, "curado sin perder estrella");
  assert.equal(api.ui.invoked[0][0].poisoned, false);
  assert.equal(api.ui.invoked[0][0].stars, 3);
  assert.equal(api.ui.invoked[1][0].poisoned, true, "solo cura a los aliados");
  assert.ok(api.ui.historyLog.some((entry) => entry.type === "poison-cured"));
});

test("Roxy: +1 maná máximo y +1 maná actual al final de cada ronda mientras está viva", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.historyLog = [];
  game.mana = [1, 3];
  game.maxMana = [3, 3];
  put(game, 0, "88350", { winner: 0, price: 1, stars: 2 });
  api.endOfRoundStates(game, 0);
  assert.deepEqual([...game.maxMana], [4, 3]);
  assert.deepEqual([...game.mana], [2, 3], "también recupera 1 de maná actual");
  api.endOfRoundStates(game, 0);
  assert.deepEqual([...game.maxMana], [5, 3]);
  assert.deepEqual([...game.mana], [3, 3]);
  game.mana = [5, 3];
  api.endOfRoundStates(game, 0);
  assert.deepEqual([...game.maxMana], [6, 3]);
  assert.deepEqual([...game.mana], [6, 3], "lleno al nuevo máximo");
  game.results[0].destroyed = true;
  api.endOfRoundStates(game, 0);
  assert.deepEqual([...game.maxMana], [6, 3], "muerta ya no genera");
  assert.deepEqual([...game.mana], [6, 3]);
});

test("Quemadura: 3 rondas (-1★ cada una), sin suelo, destruye por el camino normal y Mikey reacciona", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.historyLog = [];
  put(game, 0, "40", { winner: 0, price: 1, stars: 2, burnTurns: 3 });
  put(game, 1, "145341", { winner: 0, price: 1, stars: 2 });
  api.endOfRoundStates(game, 0);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 1);
  assert.equal(game.results[0].burnTurns, 2);
  assert.equal(game.results[0].destroyed, undefined);
  api.endOfRoundStates(game, 0);
  assert.equal(game.results[0].destroyed, true);
  assert.equal(game.results[0].destroyedOwner, 0);
  assert.equal(game.results[0].winner, null);
  assert.equal(api.cardStars(game.openings[1], 0, game.results[1]), 4, "Mikey gana +2★ por la baja");
  assert.ok(api.ui.historyLog.some((entry) => entry.type === "burn-tick" && entry.destroyed));
});

test("Quemadura en invocada: tick y destrucción normal", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.invoked = [[], [{ id: "40", name: "Luffy", stars: 2, burnTurns: 2 }]];
  put(game, 0, "40", { winner: 0, price: 1, stars: 2 });
  api.endOfRoundStates(game, 0);
  assert.equal(api.ui.invoked[1][0].stars, 1);
  assert.equal(api.ui.invoked[1][0].burnTurns, 1);
  assert.equal(api.ui.invoked[1][0].destroyed, undefined);
  api.endOfRoundStates(game, 0);
  assert.equal(api.ui.invoked[1][0].destroyed, true);
});

test("Re-aplicar quemadura reinicia a 3 (no acumula)", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "mal-141624", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 5 });
  armManual(0, "mal-141624", "burn-one", { cardMana: 1 });
  api.resolveTarget(1);
  assert.equal(game.results[1].burnTurns, 3);
  api.endOfRoundStates(game, 0);
  assert.equal(game.results[1].burnTurns, 2);
  put(game, 0, "mal-141624", { winner: 0, price: 1, stars: 2 });
  armManual(0, "mal-141624", "burn-one", { cardMana: 1 });
  api.resolveTarget(1);
  assert.equal(game.results[1].burnTurns, 3);
  api.endOfRoundStates(game, 0);
  assert.equal(game.results[1].burnTurns, 2);
});

test("Akame: 2◆, quita 1★ y envenena; el veneno baja al final de ronda", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "63351", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 3 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "poison-strike");
  assert.equal(ability.mana, 2);
  armManual(0, "63351", "poison-strike", { cardMana: 2 });
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "poison-strike");
  api.resolveTarget(1);
  assert.deepEqual([...game.mana], [7, 9]);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(game.results[1].poisoned, true);
  api.endOfRoundStates(game, 0);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 1);
  assert.equal(game.results[1].poisoned, false);
});

test("Ace: 2◆, provoca y quema a un enemigo al azar, 1 vez por partida", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "2072", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 4 });
  put(game, 2, "94", { winner: 1, price: 1, stars: 4 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "taunt-burn-random");
  assert.equal(ability.mana, 2);
  assert.equal(ability.limit, "oncePerGame");
  api.setRandom(() => 0);
  try {
    armManual(0, "2072", "taunt-burn-random", { cardMana: 2, limit: "oncePerGame" });
  } finally { api.resetRandom(); }
  assert.equal(game.results[0].taunt, true);
  assert.equal(game.results[1].burnTurns, 3);
  assert.equal(game.results[2].burnTurns, undefined);
  assert.deepEqual([...game.mana], [7, 9]);
  game.mana = [9, 9];
  armManual(0, "2072", "taunt-burn-random", { cardMana: 2, limit: "oncePerGame" });
  assert.deepEqual([...game.mana], [9, 9], "1 vez por partida no cobra el segundo intento");
});

test("Rengoku: 4◆ quema a todos los enemigos vivos (hueco e invocadas)", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "129133", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 4 });
  put(game, 2, "94", { winner: 1, price: 1, stars: 4 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "burn-all-enemies");
  assert.equal(ability.mana, 4);
  startManual(0, "129133", "burn-all-enemies", [[], [{ id: "62", name: "Zoro", stars: 3 }]]);
  assert.equal(game.results[1].burnTurns, 3);
  assert.equal(game.results[2].burnTurns, 3);
  assert.equal(api.ui.invoked[1][0].burnTurns, 3);
  assert.equal(game.results[0].burnTurns, undefined);
});

test("Natsu: 2◆, 1★ de daño + quemadura (y destruye si llega a 0)", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "5187", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 3 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "fire-strike");
  assert.equal(ability.mana, 2);
  armManual(0, "5187", "fire-strike", { cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(game.results[1].burnTurns, 3);

  const lethal = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(lethal, 0, "5187", { winner: 0, price: 1, stars: 2 });
  put(lethal, 1, "40", { winner: 1, price: 1, stars: 1 });
  armManual(0, "5187", "fire-strike", { cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(lethal.results[1].destroyed, true);
  assert.equal(lethal.results[1].destroyedOwner, 1);
});

test("Shinobu: 2◆ envenena a 1 enemigo (hueco o invocada)", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "136070", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 3 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "poison-one");
  assert.equal(ability.mana, 2);
  armManual(0, "136070", "poison-one", { cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(game.results[1].poisoned, true);
  assert.equal(game.results[1].stars, 3);
});

test("Shinnosuke: 5◆ invoca 3 personajes femeninos aleatorios del catálogo completo sin repetir", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.invoked = [[], []];
  put(game, 0, "mal-2951", { winner: 0, price: 1, stars: 2 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "invoke-random-females");
  assert.equal(ability.mana, 5);
  const expected = [];
  const pool = api.characterCatalog.filter((c) => c.gender === "Female").slice();
  for (let i = 0; i < 3; i += 1) expected.push(String(pool.shift().id));
  api.setRandom(() => 0);
  try {
    armManual(0, "mal-2951", "invoke-random-females", { cardMana: 5 });
  } finally { api.resetRandom(); }
  assert.equal(api.ui.invoked[0].length, 3);
  assert.deepEqual(api.ui.invoked[0].map((c) => String(c.id)), expected);
  assert.equal(new Set(expected).size, 3);
  assert.deepEqual([...game.mana], [4, 9]);
});

test("Shizuku: 1◆ limpia 1 carta aliada eliminada (sin mencionar a Kafka)", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  put(game, 0, "mal-5833", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0, destroyedPrice: 3 });
  const ability = api.abilityFor(game.openings[0]);
  assert.equal(ability.effect, "clean-one-destroyed");
  assert.equal(ability.mana, 1);
  assert.ok(!ability.desc.toLowerCase().includes("kafka"));
  armManual(0, "mal-5833", "clean-one-destroyed", { cardMana: 1 });
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "clean-one-destroyed");
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, undefined);
  assert.equal(game.results[1].winner, null);
  assert.equal(game.results[1].unsold, true);
  assert.equal(game.results[1].destroyedOwner, undefined);
  assert.deepEqual([...game.mana], [8, 9]);
});

test("Sukuna: su aura y Yuuji solo purgan invocaciones enemigas, no las propias", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  api.ui.invoked = [[{ id: "62", name: "Zoro propio", stars: 3 }], [{ id: "727", name: "Shanks rival", stars: 3 }, { id: "40", name: "Luffy rival", stars: 3 }]];
  put(game, 0, "mal-175198", { winner: 0, price: 1, stars: 2 });
  game.mana = [3, 3];
  game.maxMana = [3, 3];
  api.onRoundResolved(0);
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(api.ui.invoked[1].length, 0);
  const sukuna = api.characterCatalog.find((c) => String(c.id) === "mal-175198");
  const yuuji = api.characterCatalog.find((c) => String(c.id) === "127212");
  assert.ok(api.abilityFor(sukuna).desc.includes("rival"));
  assert.ok(api.abilityFor(yuuji).desc.includes("rival"));
  assert.ok(!api.abilityFor(yuuji).desc.includes("demás"));
});

test("Auto-pasar: activado pasa solo a quien no tiene manuales ni Nanami; desactivado no hace nada", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.screen = "game";
  api.ui.autoPass = true;
  api.ui.pendingAbilities = [[], []];
  api.ui.finalPoints = false;
  api.ui.historyLog = [];
  put(game, 0, "cat-0", { winner: 0, price: 1, stars: 2 });
  for (let i = 1; i < 8; i += 1) put(game, i, `cat-${i}`, { winner: null, price: null, unsold: false });
  game.index = 0;
  game.mana = [3, 3];
  api.ui.turnRound = -1;
  api.ui.turnActive = null;
  api.ui.turnPassed = [false, false];
  api.ui.autoPass = false;
  assert.equal(api.maybeAutoPass(), false);
  assert.equal(api.ui.turnActive, null);
  api.ui.autoPass = true;
  try {
    assert.equal(api.maybeAutoPass(), true);
    assert.equal(game.index, 1, "ambos pasaron y la ronda avanza");
    assert.deepEqual([...api.ui.turnPassed], [false, false]);
  } finally {
    api.ui.screen = "start";
    api.ui.autoPass = true;
  }
});

test("Auto-pasar: con una habilidad manual usable o Nanami no pasa al jugador", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.screen = "game";
  api.ui.autoPass = true;
  api.ui.pendingAbilities = [[], []];
  api.ui.finalPoints = false;
  put(game, 0, "68", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  for (let i = 2; i < 8; i += 1) put(game, i, `cat-${i}`, { winner: null, price: null, unsold: false });
  game.index = 0;
  game.mana = [3, 3];
  api.ui.turnRound = -1;
  api.ui.turnActive = null;
  api.ui.turnPassed = [false, false];
  api.ui.pendingAbilities[0] = [{ id: "68", effect: "flame-alchemy", label: "Alquimia", desc: "", params: {}, mana: 2, limit: "unlimited", trigger: "manual" }];
  try {
    api.maybeAutoPass();
    assert.equal(api.ui.turnPassed[1], true, "el rival sin manuales pasa solo");
    assert.equal(api.ui.turnActive, 0, "el jugador con habilidad conserva el turno");
    assert.equal(api.ui.turnPassed[0], false);
    assert.equal(api.hasUsableManualForPid(0), true);
  } finally {
    api.ui.screen = "start";
    api.ui.pendingAbilities = [[], []];
  }

  const nanamiGame = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.screen = "game";
  api.ui.autoPass = true;
  api.ui.pendingAbilities = [[], []];
  put(nanamiGame, 0, "133704", { winner: 0, price: 2, stars: 2 });
  put(nanamiGame, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  nanamiGame.index = 0;
  nanamiGame.mana = [3, 3];
  api.ui.turnRound = -1;
  api.ui.turnActive = null;
  api.ui.turnPassed = [false, false];
  try {
    api.maybeAutoPass();
    assert.equal(api.ui.turnActive, 0);
    assert.equal(api.ui.turnPassed[0], false);
    assert.equal(api.hasUsableManualForPid(0), true);
  } finally {
    api.ui.screen = "start";
  }
});

test("Auto-pasar en fase final: si ambos no tienen nada se muestran los puntos finales", () => {
  const game = freshGame();
  resetComplexState();
  api.ui.targeting = null;
  api.ui.screen = "results";
  api.ui.autoPass = true;
  api.ui.pendingAbilities = [[], []];
  api.ui.finalPoints = false;
  for (let i = 0; i < 8; i += 1) put(game, i, `cat-${i}`, { winner: i === 7 ? 0 : null, price: i === 7 ? 1 : null, stars: i === 7 ? 2 : undefined, unsold: i === 7 ? false : true });
  game.index = 7;
  game.finished = true;
  api.ui.turnRound = 7;
  api.ui.turnActive = 1;
  api.ui.turnPassed = [false, false];
  try {
    api.maybeAutoPass();
    assert.deepEqual([...api.ui.turnPassed], [true, true]);
    assert.equal(api.finalPointsShown(), true);
  } finally {
    api.ui.screen = "start";
    api.ui.finalPoints = false;
  }
});

// Lote 68 - batch gameplay 3.
const starsForId = (id) => {
  const idx = api.characterCatalog.findIndex((c) => String(c.id) === String(id));
  assert.ok(idx >= 0, `carta ${id} en catálogo`);
  return api.baseStarsForIndex(idx);
};

test("Batch gameplay 3: estrellas base de Mami, Newgate, Byakuya, Yuu y Annie", () => {
  assert.equal(starsForId("154224"), 3);
  assert.equal(starsForId("2751"), 4);
  assert.equal(starsForId("mal-907"), 4);
  assert.equal(starsForId("121102"), 3);
  assert.equal(starsForId("46490"), 3);
  assert.equal(api.abilityFor({ id: "121102" }).effect, "social-pressure");
});

test("Mami Nanami: moneda al comprar/invocar; cara roba 5 € y cruz da +2★", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "154224", { winner: 0, price: 1 });
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); } finally { api.resetRandom(); }
  assert.deepEqual([...game.moneyBonus], [5, -5]);
  assert.equal(game.results[0].stars, undefined, "cara no da estrellas");

  const game2 = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game2, 0, "154224", { winner: 0, price: 1 });
  api.setRandom(() => 0.9);
  try { api.applyAutoAbility(0, game2.openings[0], 0, game2.results[0]); } finally { api.resetRandom(); }
  assert.deepEqual([...game2.moneyBonus], [0, 0]);
  assert.equal(api.cardStars(game2.openings[0], 0, game2.results[0]), 5, "3★ base + 2★");

  const game3 = freshGame();
  api.ui.invoked = [[{ id: "154224", name: "Mami", anime: "Rent-a-Girlfriend", starDelta: 0 }], []];
  api.ui.negateArmed = [false, false];
  api.setRandom(() => 0.9);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.equal(api.ui.invoked[0][0].starDelta, 2, "al invocarla, cruz da +2★");
});

test("Newgate Edward: 2 enemigos al azar distintos pierden 3★ por 2 maná", () => {
  const game = freshGame();
  put(game, 0, "2751", { winner: 0, price: 1, stars: 4 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 5 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 5 });
  put(game, 3, "cat-3", { winner: 1, price: 1, stars: 5 });
  api.setRandom(() => 0);
  try {
    armManual(0, "2751", "newgate-quake", { params: { count: 2, damage: 3 }, cardMana: 2 });
  } finally { api.resetRandom(); }
  assert.equal(game.mana[0], 7);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 2);
  assert.equal(api.cardStars(game.openings[3], 1, game.results[3]), 5, "no repite objetivo");
});

test("Byakuya: entra con escudo y al perderlo hace 4★ a un enemigo al azar (y al recuperarlo puede repetir)", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-907", { winner: 0, price: 1 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 6 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 1 });
  put(game, 3, "mal-906", { winner: 1, price: 1, stars: 5 });
  api.onRoundResolved(0);
  assert.equal(game.results[0].shield, true, "entra con escudo");
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 4);

  const strike = () => {
    api.ui.targeting = { pid: 1, effect: "renji-roar", label: "Ruge", desc: "", sourceId: "mal-906", params: { damage: 1, gain: 1 } };
    api.setRandom(() => 0);
    try { api.resolveTarget(0); } finally { api.resetRandom(); }
  };
  strike();
  assert.equal(game.results[0].shield, false, "el escudo se consume");
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 6, "absorbe y gana +2★");
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2, "4★ al enemigo elegido al azar");
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 1, "el otro enemigo no recibe daño");

  game.results[0].shield = true;
  strike();
  assert.equal(game.results[0].shield, false);
  assert.equal(game.results[1].destroyed, true, "al recuperar escudo vuelve a dispararse y destruye al enemigo de 2★");
});

test("Byakuya: quitar el escudo con unprotect también dispara el daño", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  put(game, 0, "mal-907", { winner: 0, price: 1, stars: 4, shield: true });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 6 });
  api.ui.targeting = { pid: 1, effect: "unprotect", label: "Al descubierto", desc: "", sourceId: "89334", params: {} };
  api.setRandom(() => 0);
  try { api.resolveTarget(0); } finally { api.resetRandom(); }
  assert.equal(game.results[0].shield, false);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2);
});

test("Byakuya invocada: entra con escudo y absorbInvokedHit dispara el daño", () => {
  const game = freshGame();
  api.ui.invoked = [[{ id: "mal-907", name: "Byakuya", anime: "Bleach", stars: 4, shield: false, starDelta: 0 }], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "cat-1", { winner: 1, price: 1, stars: 8 });
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.invoked[0][0].shield, true);
  api.ui.protectedIds = [[], []];
  put(game, 1, "129130", { winner: 1, price: 1, stars: 5 });
  put(game, 2, "cat-2", { winner: 0, price: 1, stars: 5 });
  // Inosuke (auto rival) golpea a todos los enemigos: consume el escudo de la Byakuya invocada.
  api.ui.invoked = [api.ui.invoked[0], []];
  game.invoked = api.ui.invoked;
  // Se usa la ruta directa de auto para no depender de ui.invoked sincronizado dos veces.
  api.setRandom(() => 0);
  try { api.applyAutoAbility(1, game.openings[1], 1, game.results[1]); } finally { api.resetRandom(); }
  // El daño de la Byakuya invocada al perder el escudo golpea a un enemigo de su dueño (equipo 1).
  assert.equal(api.ui.invoked[0][0].shield, false);
  assert.equal(api.cardStars(game.openings[0], 1, game.results[0]), 4, "la primera carta del rival (8★) recibe los 4★ de Byakuya");
});

test("Getou: cambia de equipo una carta enemiga de 2★ o menos (hueco e invocada)", () => {
  const game = freshGame();
  put(game, 0, "133699", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "cat-1", { winner: 1, price: 3, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 3, stars: 5 });
  armManual(0, "133699", "switch-team-enemy", { params: { maxStars: 2 }, cardMana: 2 });
  assert.ok(api.ui.targeting);
  assert.equal(game.mana[0], 7);
  api.resolveTarget(1);
  assert.equal(game.results[1].winner, 0, "cambia de dueño");
  assert.equal(game.results[1].movedFrom, 1);
  assert.equal(game.results[1].slotFreed, true, "va a la franja amarilla sin ocupar hueco");
  assert.equal(game.results[1].paidBy, 1, "el comprador original sigue pagando");
  assert.equal(game.slotLoss[1], 1, "el dueño anterior pierde 1 hueco permanente");
  assert.equal(AuctionState.maxItemsFor(game, 1), game.maxItems - 1);
  assert.equal(AuctionState.slotItemsBefore(game, 0, game.results.length), 1, "solo cuenta Getou; la movida no ocupa hueco");
  assert.equal(AuctionState.slotItemsBefore(game, 1, game.results.length), 1);
  assert.ok(api.ui.historyLog.some((h) => h.type === "slot-loss" && h.pid === 1 && h.targetPid === 0));
  assert.equal(api.ui.targeting, null);

  // El equipo receptor puede estar lleno: la carta movida va a la franja amarilla.
  const gameFull = freshGame();
  gameFull.maxItems = 1;
  put(gameFull, 0, "133699", { winner: 0, price: 1, stars: 3 });
  put(gameFull, 1, "cat-1", { winner: 1, price: 3, stars: 2 });
  armManual(0, "133699", "switch-team-enemy", { params: { maxStars: 2 }, cardMana: 2 });
  assert.ok(api.ui.targeting, "puede cambiar aunque el equipo esté lleno");
  api.resolveTarget(1);
  assert.equal(gameFull.results[1].winner, 0);
  assert.equal(gameFull.results[1].slotFreed, true);
  assert.equal(AuctionState.slotItemsBefore(gameFull, 0, gameFull.results.length), 1);

  const game2 = freshGame();
  put(game2, 0, "133699", { winner: 0, price: 1, stars: 3 });
  put(game2, 1, "cat-1", { winner: 1, price: 3, stars: 3 });
  armManual(0, "133699", "switch-team-enemy", { params: { maxStars: 2 }, cardMana: 2 });
  assert.equal(api.ui.targeting, null, "rechaza si no hay cartas de 2★ o menos");
  assert.equal(game2.mana[0], 9, "no cobra maná al rechazar");

  const game3 = freshGame();
  api.ui.invoked = [[], [{ id: "cat-9", name: "Invocada", stars: 2, starDelta: 0 }]];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  game3.index = 0;
  game3.mana = [9, 9];
  put(game3, 0, "133699", { winner: 0, price: 1, stars: 3 });
  api.ui.pendingAbilities[0] = [{ id: "133699", effect: "switch-team-enemy", label: "Manipulación", desc: "", params: { maxStars: 2 }, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.ok(api.ui.targeting);
  api.resolveInvokedTarget(0);
  assert.equal(api.ui.invoked[1].length, 0);
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "cat-9");
});

test("Annie: 2 maná, 1 vez por partida, multiplica sus estrellas actuales ×2 y guarda el multiplicador", () => {
  const game = freshGame();
  put(game, 0, "46490", { winner: 0, price: 1, stars: 3 });
  armManual(0, "46490", "double-stars", { params: { mult: 2 }, cardMana: 2, limit: "oncePerGame" });
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 6);
  assert.equal(game.results[0].starMult, 2, "multiplicador guardado");
  assert.equal(game.mana[0], 7);
  api.ui.pendingAbilities[0] = [{ id: "46490", effect: "double-stars", label: "Titán Femenino", desc: "", params: { mult: 2 }, mana: 2, limit: "oncePerGame", trigger: "manual" }];
  game.mana = [9, 9];
  api.activateManualAbility(0, 0);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 6, "no se puede usar dos veces");
  assert.equal(game.mana[0], 9, "el rechazo no cobra maná");
});

test("Chisa: al comprar o invocar da +1 maná máximo/actual e invoca a alguien de su anime sin repetir", () => {
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-145329", { winner: 0, price: 1 });
  game.openings[0].anime = "Grand Blue Dreaming";
  game.openings[1] = { id: "mal-144581", name: "Trago de bienvenida", anime: "Grand Blue Dreaming" };
  game.results[1] = { winner: null, price: null, unsold: false };
  game.openings[2] = { id: "40", name: "Luffy Monkey", anime: "ONE PIECE" };
  game.results[2] = { winner: null, price: null, unsold: false };
  game.mana = [2, 3];
  game.maxMana = [3, 3];
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); } finally { api.resetRandom(); }
  assert.deepEqual([...game.maxMana], [4, 3]);
  assert.deepEqual([...game.mana], [3, 3]);
  assert.equal(api.ui.invoked[0].length, 2, "encadena la habilidad al invocar a Trago de bienvenida");
  assert.equal(String(api.ui.invoked[0][0].id), "mal-144581");
  assert.equal(String(api.ui.invoked[0][1].id), "40");

  const game2 = freshGame();
  api.ui.invoked = [[{ id: "mal-145329", name: "Chisa", anime: "Grand Blue Dreaming", starDelta: 0 }], []];
  api.ui.negateArmed = [false, false];
  game2.openings[0] = { id: "mal-145329", name: "Chisa", anime: "Grand Blue Dreaming" };
  game2.openings[1] = { id: "mal-144581", name: "Trago de bienvenida", anime: "Grand Blue Dreaming" };
  game2.openings[2] = { id: "40", name: "Luffy Monkey", anime: "ONE PIECE" };
  game2.results[0] = { winner: null, price: null, unsold: false };
  game2.results[1] = { winner: null, price: null, unsold: false };
  game2.results[2] = { winner: null, price: null, unsold: false };
  game2.mana = [2, 3];
  game2.maxMana = [3, 3];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.deepEqual([...game2.maxMana], [4, 3]);
  assert.deepEqual([...game2.mana], [3, 3]);
  assert.equal(api.ui.invoked[0].length, 3, "Chisa y la cadena de invocaciones de su anime");
  assert.equal(String(api.ui.invoked[0][1].id), "mal-144581");
  assert.equal(String(api.ui.invoked[0][2].id), "40");
});

test("Yuujirou Hanma: «Depilate» 10 maná, 67★ fijos y escudo sin tirada", () => {
  assert.equal(api.abilityFor({ id: "mal-10499" }).label, "Depilate");
  assert.equal(api.abilityFor({ id: "mal-10499" }).mana, 10);
  assert.equal(api.abilityFor({ id: "mal-10499" }).params.stars, 67);
  const game = freshGame();
  put(game, 0, "mal-10499", { winner: 0, price: 1, stars: 2 });
  let calls = 0;
  api.setRandom(() => { calls += 1; return 0.5; });
  try {
    armManual(0, "mal-10499", "roll-stars-shield", { params: { stars: 67, shield: 1 }, cardMana: 10, limit: "unlimited", mana: [12, 9] });
  } finally { api.resetRandom(); }
  assert.equal(calls, 0, "no consume RNG: estrellas fijas");
  assert.equal(game.mana[0], 2);
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 69, "2★ + 67 fijos");
  assert.equal(game.results[0].shield, true);
  assert.ok(api.ui.historyLog.some((h) => h.type === "stars-shield" && h.amount === 67 && h.shield === true));
});

test("Baki Hanma: al comprar/invocar tira 1d10 y gana esas estrellas sin escudo", () => {
  const baki = api.abilityFor({ id: "mal-10498" });
  assert.equal(baki.effect, "dice-stars");
  assert.equal(baki.params.sides, 10);
  assert.equal(baki.params.shield, 0);
  const game = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game, 0, "mal-10498", { winner: 0, price: 1, stars: 2 });
  api.setRandom(() => 0.999);
  try { api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); } finally { api.resetRandom(); }
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 12, "2★ + 10");
  assert.equal(game.results[0].shield, undefined, "sin escudo");

  const game2 = freshGame();
  api.ui.invoked = [[], []];
  api.ui.negateArmed = [false, false];
  put(game2, 0, "mal-10138", { winner: 0, price: 1, stars: 2 });
  api.setRandom(() => 0.99);
  try { api.applyAutoAbility(0, game2.openings[0], 0, game2.results[0]); } finally { api.resetRandom(); }
  assert.equal(api.cardStars(game2.openings[0], 0, game2.results[0]), 8, "2★ + 6");
  assert.equal(game2.results[0].shield, true, "el escudo en el máximo sigue activo por defecto");
});

test("split-money: el actor recibe la mitad de arriba también siendo el jugador 1", () => {
  const game = freshGame();
  put(game, 0, "mal-725", { winner: 1, price: 2, stars: 3 });
  put(game, 1, "cat-1", { winner: 0, price: 5, stars: 2 });
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 1;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  api.ui.screen = "results";
  game.index = 0;
  game.mana = [3, 3];
  game.moneyBonus = [0, 0];
  api.ui.pendingAbilities[1] = [{ id: "mal-725", effect: "split-money", label: "Tesoro dividido", desc: "", params: {}, mana: 3, limit: "unlimited", trigger: "manual" }];
  try {
    api.activateManualAbility(1, 0);
  } finally {
    api.ui.screen = "start";
  }
  assert.equal(AuctionState.saldoBefore(game, 0, game.results.length), 16);
  assert.equal(AuctionState.saldoBefore(game, 1, game.results.length), 17);
});

// Lote 68 - on-buy genérico al invocar (invocadas).
const onBuyCard = (id) => api.characterCatalog.find((c) => String(c.id) === String(id));
function resetInvokedUi() {
  api.ui.invoked = [[], []];
  api.ui.protectedIds = [[], []];
  api.ui.pendingAbilities = [[], []];
  api.ui.negateArmed = [false, false];
  api.ui.activeDouble = [false, false];
  api.ui.historyLog = [];
}

test("Invocadas: Sukuna por Yuuji y por invocación aleatoria purga las invocaciones rivales", () => {
  const game = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ id: "62", name: "Zoro propio", stars: 3 }], [{ id: "727", name: "Shanks rival", stars: 3 }, { id: "40", name: "Luffy rival", stars: 3 }]];
  api.ui.turnActive = 0; api.ui.turnRound = 0; api.ui.turnPassed = [false, false]; api.ui.silenced = [false, false];
  game.index = 0; game.mana = [3, 3];
  put(game, 0, "127212", { winner: 0, price: 1, stars: 2 });
  api.ui.pendingAbilities[0] = [{ id: "127212", effect: "invoke-sukuna", label: "Sukuna, ven", desc: "", params: {}, mana: 2, limit: "oncePerGame", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.invoked[0].length, 2);
  assert.equal(String(api.ui.invoked[0][1].id), "mal-175198");
  assert.equal(api.ui.invoked[1].length, 0, "Yuuji purga las invocaciones rivales");
  assert.equal(String(api.ui.invoked[0][0].id), "62", "las propias quedan");

  const g2 = freshGame();
  resetInvokedUi();
  g2.index = 1;
  g2.openings[0] = { ...onBuyCard("mal-175198") };
  g2.results[0] = { winner: null, price: null, unsold: false };
  api.ui.invoked = [[{ ...onBuyCard("mal-144582"), stars: 2, starDelta: 0 }], [{ id: "727", name: "Shanks rival", stars: 3 }]];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.deepEqual(api.ui.invoked[0].map((c) => String(c.id)), ["mal-144582", "mal-175198"]);
  assert.equal(api.ui.invoked[1].length, 0, "la invocación aleatoria de Sukuna también purga");
});

test("Invocadas: dice-stars da las mismas estrellas y escudo que al comprarla", () => {
  const game = freshGame();
  resetInvokedUi();
  put(game, 0, "mal-10138", { winner: 0, price: 1, stars: 2 });
  api.setRandom(() => 0.99);
  try { api.applyAutoAbility(0, game.openings[0], 0, game.results[0]); } finally { api.resetRandom(); }
  assert.equal(api.cardStars(game.openings[0], 0, game.results[0]), 8);
  assert.equal(game.results[0].shield, true);

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("mal-10138"), stars: 2, starDelta: 0 }], []];
  api.setRandom(() => 0.99);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.equal(api.ui.invoked[0][0].starDelta, 6);
  assert.equal(api.ui.invoked[0][0].shield, true);
  assert.equal(api.cardStars(api.ui.invoked[0][0], 0, api.ui.invoked[0][0]), 8);
  assert.ok(api.ui.historyLog.some((h) => h.type === "ability-auto" && h.round === (g2.results.length || 1)));
});

test("Invocadas: max-mana-up sube máximo, actual y euros igual que al comprarla", () => {
  const game = freshGame();
  resetInvokedUi();
  put(game, 0, "257562", { winner: 0, price: 1, stars: 2 });
  game.mana = [2, 3]; game.maxMana = [3, 3]; game.moneyBonus = [0, 0];
  api.onRoundResolved(0);
  assert.deepEqual([...game.mana], [3, 3]);
  assert.deepEqual([...game.maxMana], [4, 3]);
  assert.deepEqual([...game.moneyBonus], [1, 0]);

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("257562"), stars: 2, starDelta: 0 }], []];
  g2.mana = [2, 3]; g2.maxMana = [3, 3]; g2.moneyBonus = [0, 0];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.deepEqual([...g2.mana], [3, 3]);
  assert.deepEqual([...g2.maxMana], [4, 3]);
  assert.deepEqual([...g2.moneyBonus], [1, 0]);
});

test("Invocadas: invoke-random invoca a otra carta al azar", () => {
  const game = freshGame();
  resetInvokedUi();
  game.index = 1;
  game.openings[0] = { id: "40", name: "Luffy Monkey" };
  game.results[0] = { winner: null, price: null, unsold: false };
  api.ui.invoked = [[{ ...onBuyCard("mal-144582"), stars: 2, starDelta: 0 }], []];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.deepEqual(api.ui.invoked[0].map((c) => String(c.id)), ["mal-144582", "40"]);
  assert.ok(api.ui.historyLog.some((h) => h.type === "invoke" && h.name === "Luffy Monkey"));
});

test("Invocadas: double-points-next arma el multiplicador de la próxima carta", () => {
  const game = freshGame();
  resetInvokedUi();
  put(game, 0, "40", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(api.ui.activeDouble[0], true);

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("40"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.activeDouble[0], true);
});

test("Invocadas: protect-random-ally protege a un aliado (o a sí misma) como al comprarla", () => {
  const game = freshGame();
  resetInvokedUi();
  put(game, 0, "mal-7", { winner: 0, price: 1, stars: 2 });
  api.onRoundResolved(0);
  assert.ok(api.ui.protectedIds[0].includes("mal-7"));

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("mal-7"), stars: 2, starDelta: 0 }], []];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.deepEqual([...api.ui.protectedIds[0]], ["mal-7"]);
});

test("Invocadas: refund-half-self da el bono de maná igual que al comprarla", () => {
  const game = freshGame();
  resetInvokedUi();
  put(game, 0, "1", { winner: 0, price: 7, stars: 2 });
  game.mana = [2, 3]; game.maxMana = [3, 3];
  api.applyAutoAbility(0, game.openings[0], 0, game.results[0]);
  assert.equal(game.results[0].price, 3);
  assert.deepEqual([...game.mana], [3, 3]);
  assert.deepEqual([...game.maxMana], [4, 3]);

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("1"), stars: 2, starDelta: 0, price: 7 }], []];
  g2.mana = [2, 3]; g2.maxMana = [3, 3];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.invoked[0][0].price, 3);
  assert.deepEqual([...g2.mana], [3, 3]);
  assert.deepEqual([...g2.maxMana], [4, 3]);
});

test("Invocadas: pasivas on-buy especiales (guts-shield, satan-gold, team-plus-one) se disparan", () => {
  const g1 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("422"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.invoked[0][0].shield, true, "guts-shield entra con escudo");

  const g2 = freshGame();
  resetInvokedUi();
  g2.moneyBonus = [0, 0];
  api.ui.invoked = [[{ ...onBuyCard("9377"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.deepEqual([...g2.moneyBonus], [10, 0], "satan-gold da 10 €");

  const g3 = freshGame();
  resetInvokedUi();
  put(g3, 0, "cat-1", { winner: 0, price: 1, stars: 2 });
  api.ui.invoked = [[{ ...onBuyCard("126824"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.cardStars(g3.openings[0], 0, g3.results[0]), 3, "team-plus-one sube al equipo");
  assert.equal(api.cardStars(api.ui.invoked[0][0], 0, api.ui.invoked[0][0]), 3, "y también a la invocada");
});

test("Invocadas: Oscuridad anula el on-buy una vez y el historial usa la ronda actual", () => {
  const game = freshGame();
  resetInvokedUi();
  api.ui.negateArmed = [false, true];
  api.ui.invoked = [[{ ...onBuyCard("40"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.negateArmed[1], false);
  assert.equal(api.ui.activeDouble[0], false, "la habilidad queda anulada");
  assert.ok(api.ui.historyLog.some((h) => h.type === "negate" && h.targetPid === 1));
  assert.ok(!api.ui.historyLog.some((h) => h.type === "ability-auto"));

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("40"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.ok(api.ui.historyLog.some((h) => h.type === "ability-auto" && h.round === (g2.results.length || 1)));
});

test("Invocadas: mover a invocaciones (Getou/quint/panda/enter) no vuelve a disparar el on-buy", () => {
  const game = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[], [{ ...onBuyCard("mal-7"), stars: 2 }]];
  api.ui.turnActive = 0; api.ui.turnRound = 0; api.ui.turnPassed = [false, false]; api.ui.silenced = [false, false];
  game.index = 0; game.mana = [9, 9];
  put(game, 0, "133699", { winner: 0, price: 1, stars: 3 });
  api.ui.pendingAbilities[0] = [{ id: "133699", effect: "switch-team-enemy", label: "Manipulación", desc: "", params: { maxStars: 2 }, mana: 2, limit: "unlimited", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.ok(api.ui.targeting);
  api.resolveInvokedTarget(0);
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(api.ui.invoked[1].length, 0);
  assert.deepEqual([...api.ui.protectedIds[0]], [], "Getou no re-dispara protect-random-ally");

  const g2 = freshGame();
  resetInvokedUi();
  api.ui.invoked = [[{ ...onBuyCard("mal-7"), stars: 2, starDelta: 0 }], []];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.ok(api.ui.protectedIds[0].includes("mal-7"), "invocarla directamente sí dispara su on-buy");

  for (const id of ["126372", "mal-164476", "22037"]) {
    const g3 = freshGame();
    resetInvokedUi();
    api.ui.invoked = [[{ ...onBuyCard(id), stars: 2, starDelta: 0 }], []];
    api.fireJoinEffects(0, api.ui.invoked[0][0]);
    assert.equal(api.ui.invoked[0][0].movedFrom, undefined, `${id} no se mueve otra vez`);
    assert.equal(api.ui.invoked[0][0].slotFreed, undefined, `${id} no libera hueco`);
  }
});

test("Invocadas: la cadena de invocaciones dispara el on-buy de la nueva invocada", () => {
  const game = freshGame();
  resetInvokedUi();
  game.index = 0;
  put(game, 0, "cat-1", { winner: 1, price: 1, stars: 2 });
  api.ui.invoked = [[{ ...onBuyCard("mal-155678"), stars: 2, starDelta: 0 }], []];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.deepEqual(api.ui.invoked[0].map((c) => String(c.id)), ["mal-155678", "124381"]);
  assert.equal(api.ui.invoked[0][1].ztRolled, true, "Zero Two ejecuta zerotwo-coin-kill al ser invocada");
  assert.equal(game.results[0].destroyed, true);
});

// Lote 68: pérdida de hueco por robo/movida, pool de habilidades, Sukuna,
// Hancock/Ulquiorra y Yuujiro.
test("Makima: robar cartas resta 1 hueco por carta al rival y van a la franja amarilla", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  put(game, 0, "137080", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "126372", { winner: 1, price: 3, stars: 2 });
  put(game, 2, "94", { winner: 1, price: 3, stars: 5 });
  game.maxItems = 4;
  armManual(0, "137080", "steal-one-star-men", { params: { maxStars: 2 }, cardMana: 1 });
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].stolenMakima, true);
  assert.equal(game.results[1].slotFreed, true);
  assert.equal(game.results[2].winner, 1);
  assert.equal(game.slotLoss[1], 1);
  assert.equal(AuctionState.maxItemsFor(game, 1), 3);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 3), 1, "solo Makima ocupa hueco propio");
  assert.equal(AuctionState.slotItemsBefore(game, 1, 3), 1, "la 3★ rival ocupa hueco; la robada no");
  assert.ok(api.ui.historyLog.some((h) => h.type === "slot-loss" && h.pid === 1 && h.targetPid === 0 && h.amount === 1));
  assert.ok(api.ui.historyLog.some((h) => h.type === "makima"));

  // Ruta auto equivalente (al comprarla/invocarla con el efecto directo).
  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.historyLog = [];
  put(g2, 0, "137080", { winner: 0, price: 1, stars: 2 });
  put(g2, 1, "126372", { winner: 1, price: 3, stars: 2 });
  g2.maxItems = 4;
  api.applyAutoAbility(0, g2.openings[0], 0, g2.results[0]);
  assert.equal(g2.results[1].winner, 0);
  assert.equal(g2.results[1].stolenMakima, true);
  assert.equal(g2.results[1].slotFreed, true);
  assert.equal(g2.slotLoss[1], 1);
  assert.equal(AuctionState.maxItemsFor(g2, 1), 3);
  assert.ok(api.ui.historyLog.some((h) => h.type === "slot-loss" && h.pid === 1 && h.targetPid === 0));
});

test("Hisoka: roba a la franja amarilla, el rival pierde hueco y la robada destruida no ocupa hueco", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  put(game, 0, "31", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "126372", { winner: 1, price: 3, stars: 2 });
  armManual(0, "31", "steal-up-to-3-stars", { params: { maxStars: 2 }, cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].stolenMakima, true);
  assert.equal(game.results[1].slotFreed, true);
  assert.equal(game.results[1].paidBy, 1);
  assert.equal(game.slotLoss[1], 1);
  assert.equal(AuctionState.maxItemsFor(game, 1), 3);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 2), 1);
  assert.equal(AuctionState.slotItemsBefore(game, 1, 2), 0);
  assert.ok(api.ui.historyLog.some((h) => h.type === "slot-loss" && h.pid === 1 && h.targetPid === 0));

  // Destruir la carta robada no la convierte en ocupante de hueco.
  put(game, 2, "80", { winner: 1, price: 1, stars: 2 });
  api.ui.targeting = { pid: 1, effect: "death-note", label: "Nota", desc: "", sourceId: "80", params: {} };
  api.resolveTarget(1);
  assert.equal(game.results[1].destroyed, true);
  assert.equal(game.results[1].slotFreed, true);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 3), 1, "la robada destruida no ocupa hueco");
});

test("Shigeo mueve cartas en ambos sentidos: el dueño anterior pierde 1 hueco y la movida es amarilla", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(game, 0, "89616", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "126372", { winner: 1, price: 3, stars: 2 });
  game.mana = [9, 9];
  armManual(0, "89616", "move-up-to-3-stars", { params: { maxStars: 3 }, cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(game.results[1].winner, 0);
  assert.equal(game.results[1].movedFrom, 1);
  assert.equal(game.results[1].slotFreed, true);
  assert.equal(game.slotLoss[1], 1);
  assert.equal(AuctionState.maxItemsFor(game, 1), 3);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 2), 1);

  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(g2, 0, "89616", { winner: 0, price: 1, stars: 2 });
  put(g2, 1, "126372", { winner: 0, price: 3, stars: 2 });
  g2.mana = [9, 9];
  armManual(0, "89616", "move-up-to-3-stars", { params: { maxStars: 3 }, cardMana: 2 });
  api.resolveTarget(1);
  assert.equal(g2.results[1].winner, 1);
  assert.equal(g2.results[1].movedFrom, 0);
  assert.equal(g2.results[1].slotFreed, true);
  assert.equal(g2.slotLoss[0], 1);
  assert.equal(AuctionState.maxItemsFor(g2, 0), 3);
  assert.equal(AuctionState.slotItemsBefore(g2, 1, 2), 0);
});

test("Sasuke: cambia al rival liberando su hueco, sin slot-loss y en franja amarilla rival", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  game.maxItems = 1;
  put(game, 0, "13", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 2 });
  armManual(0, "13", "switch-team-self", { cardMana: 1 });
  assert.equal(game.results[0].winner, 1);
  assert.equal(game.results[0].movedFrom, 0);
  assert.equal(game.results[0].slotFreed, true);
  assert.deepEqual([...game.slotLoss], [0, 0]);
  assert.equal(AuctionState.maxItemsFor(game, 0), 1);
  assert.equal(AuctionState.maxItemsFor(game, 1), 1);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 2), 0, "Sasuke libera su hueco");
  assert.equal(AuctionState.slotItemsBefore(game, 1, 2), 1, "solo cat-1 ocupa hueco rival");
  assert.ok(api.ui.historyLog.some((h) => h.type === "sasuke-switch"));
  assert.equal(api.ui.historyLog.some((h) => h.type === "slot-loss"), false);
});

test("Usopp: regala liberando su hueco sin slot-loss y la carta va a la franja amarilla rival", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  game.maxItems = 1;
  put(game, 0, "724", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  armManual(0, "724", "send-last-won", { cardMana: 0 });
  assert.equal(game.results[1].winner, 1);
  assert.equal(game.results[1].movedFrom, 0);
  assert.equal(game.results[1].slotFreed, true);
  assert.deepEqual([...game.slotLoss], [0, 0]);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 3), 1, "solo Usopp ocupa hueco propio");
  assert.equal(AuctionState.slotItemsBefore(game, 1, 3), 1, "solo cat-2 ocupa hueco rival");
  assert.equal(api.ui.historyLog.some((h) => h.type === "slot-loss"), false);
});

test("Law: intercambio de posiciones sin slot-loss ni marcas amarillas (ambas ocupan hueco)", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  put(game, 0, "13767", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  game.mana = [9, 9];
  armManual(0, "13767", "law-swap", { cardMana: 3 });
  api.resolveTarget(1);
  assert.equal(api.ui.targeting.phase, "second");
  api.resolveTarget(2);
  assert.equal(game.results[1].winner, 1);
  assert.equal(game.results[2].winner, 0);
  for (const idx of [1, 2]) {
    assert.equal(game.results[idx].movedFrom, undefined);
    assert.equal(game.results[idx].stolenMakima, undefined);
    assert.equal(game.results[idx].slotFreed, undefined);
  }
  assert.deepEqual([...game.slotLoss], [0, 0]);
  assert.equal(AuctionState.slotItemsBefore(game, 0, 3), 2);
  assert.equal(AuctionState.slotItemsBefore(game, 1, 3), 1);
  assert.equal(api.ui.historyLog.some((h) => h.type === "slot-loss"), false);
});

test("slotLoss se conserva y restaura en las fotos de habilidad", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  game.slotLoss = [1, 2];
  const snap = api.snapshotAbilities();
  assert.deepEqual([...snap.slotLoss], [1, 2]);
  game.slotLoss = [0, 0];
  api.ui.abilitySnapshots[0] = snap;
  api.restoreAbilitySnapshot(0);
  assert.deepEqual([...game.slotLoss], [1, 2]);
});

test("Invocaciones aleatorias: solo personajes con habilidad (fem, 1★, mismo anime, invoke-random)", () => {
  // Shinnosuke: 3 mujeres de la pool de habilidades; una mujer sin habilidad al frente no se elige.
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(game, 0, "mal-2951", { winner: 0, price: 1, stars: 2 });
  const fakeNoAbility = { id: "test-female-none", name: "Sin habilidad", gender: "Female", anime: "Test" };
  api.characterCatalog.unshift(fakeNoAbility);
  try {
    api.setRandom(() => 0);
    try {
      armManual(0, "mal-2951", "invoke-random-females", { cardMana: 5 });
    } finally { api.resetRandom(); }
    assert.equal(api.ui.invoked[0].length, 3);
    for (const c of api.ui.invoked[0]) assert.ok(api.abilityFor(c), `${c.id} debe tener habilidad`);
    assert.ok(!api.ui.invoked[0].some((c) => String(c.id) === "test-female-none"));
  } finally {
    api.characterCatalog.shift();
  }

  // Megumi: 1★ base con habilidad.
  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  put(g2, 0, "126635", { winner: 0, price: 1, stars: 2 });
  g2.index = 0;
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, g2.openings[0], 0, g2.results[0]); } finally { api.resetRandom(); }
  assert.equal(api.ui.invoked[0].length, 1);
  assert.ok(api.abilityFor(api.ui.invoked[0][0]), "la 1★ invocada debe tener habilidad");

  // Sintonía (mismo anime): descarta al primer candidato sin habilidad.
  const g3 = freshGame();
  resetComplexState();
  resetInvokedUi();
  g3.openings = [
    { id: "test-caller", name: "Caller", anime: "Tokyo Ghoul" },
    { id: "mal-103409", name: "Rize Kamishiro", anime: "Tokyo Ghoul" },
    { id: "87275", name: "Ken Kaneki", anime: "Tokyo Ghoul" },
  ];
  g3.results = [
    { winner: 0, price: 1, stars: 2 },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
  ];
  api.customAbilities["test-caller"] = { effect: "invoke-same-anime", label: "Sintonía" };
  g3.index = 0;
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, g3.openings[0], 0, g3.results[0]); } finally {
    delete api.customAbilities["test-caller"];
    api.resetRandom();
  }
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "87275");

  // invoke-random: la pool previa sin habilidad no entra en el sorteo.
  const g4 = freshGame();
  resetComplexState();
  resetInvokedUi();
  g4.openings = [
    { id: "mal-103409", name: "Rize Kamishiro", anime: "Tokyo Ghoul" },
    { id: "87275", name: "Ken Kaneki", anime: "Tokyo Ghoul" },
    { id: "test-invoke", name: "Invocador", anime: "Test" },
  ];
  g4.results = [
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: 0, price: 1, stars: 2 },
  ];
  api.customAbilities["test-invoke"] = { effect: "invoke-random", label: "Fiesta" };
  g4.index = 2;
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, g4.openings[2], 2, g4.results[2]); } finally {
    delete api.customAbilities["test-invoke"];
    api.resetRandom();
  }
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "87275");

  // Wiz (pay5-invoke-ally): descarta la 2★ sin habilidad y elige la que tiene.
  const g5 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(g5, 0, "mal-123868", { winner: 0, price: 1, stars: 2 });
  put(g5, 1, "43814", { winner: null, price: null, unsold: false });
  put(g5, 2, "136844", { winner: null, price: null, unsold: false });
  armManual(0, "mal-123868", "pay5-invoke-ally", { params: { cost: 5, maxStars: 2 }, cardMana: 2 });
  assert.equal(api.ui.invoked[0].length, 1);
  assert.equal(String(api.ui.invoked[0][0].id), "136844");
});

test("Sukuna: comprada e invocada destruye quintillizas/panda/enter/chopper rivales en results, no robadas/movidas ajenas, y revoca victoria quint", () => {
  const buildFixture = (game) => {
    resetComplexState();
    resetInvokedUi();
    api.ui.pendingAbilities = [[], []];
    api.ui.historyLog = [];
    const entries = [
      ["mal-175198", { winner: 0, price: 5, stars: 2 }],
      ["126372", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["126373", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["126374", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["126375", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["mal-161470", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["mal-164476", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["22037", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["309", { winner: 1, price: 1, stars: 2, movedFrom: 1, slotFreed: true }],
      ["40", { winner: 1, price: 1, stars: 3, stolenMakima: true, slotFreed: true }],
      ["31", { winner: 1, price: 1, stars: 2, movedFrom: 0, slotFreed: true }],
      ["246", { winner: 1, price: 1, stars: 4 }],
      ["62", { winner: 0, price: 1, stars: 3 }],
    ];
    entries.forEach(([id, res], idx) => put(game, idx, id, res));
    api.ui.invoked = [[{ id: "62", name: "Zoro propio", stars: 3 }], [{ id: "727", name: "Shanks rival", stars: 3 }, { id: "40", name: "Luffy rival", stars: 3 }]];
    game.index = 0;
    game.mana = [9, 9];
    game.instantWinner = undefined;
  };
  // Comprada: onRoundResolved(0) dispara el aura de Sukuna.
  const game = freshGame();
  buildFixture(game);
  game.instantWinner = 1;
  api.setRandom(() => 0.5);
  try { api.onRoundResolved(0); } finally { api.resetRandom(); }
  for (let idx = 1; idx <= 8; idx += 1) assert.equal(game.results[idx].destroyed, true, `result ${idx} destruido`);
  assert.equal(game.results[9].destroyed, undefined, "robada por Makima sobrevive");
  assert.equal(game.results[10].destroyed, undefined, "movida desde el otro equipo sobrevive");
  assert.equal(game.results[11].destroyed, undefined, "carta normal rival sobrevive");
  assert.equal(game.results[12].destroyed, undefined, "carta propia sobrevive");
  assert.equal(api.cardStars(game.openings[11], 1, game.results[11]), 14, "Goku rival gana +10★ por baja aliada");
  assert.equal(api.ui.invoked[1].length, 0, "invocaciones reales rivales purgadas");
  assert.equal(api.ui.invoked[0].length, 1, "invocaciones propias intactas");
  assert.equal(game.instantWinner, undefined, "se revoca la victoria por las cinco quintillizas");
  const purgeLog = api.ui.historyLog.find((h) => h.type === "sukuna-purge");
  assert.ok(purgeLog);
  assert.equal(purgeLog.count, 8 + 2);

  // Invocada por Yuuji (invoke-sukuna manual).
  const g2 = freshGame();
  buildFixture(g2);
  put(g2, 0, "127212", { winner: 0, price: 1, stars: 2 });
  api.ui.pendingAbilities[0] = [{ id: "127212", effect: "invoke-sukuna", label: "Sukuna, ven", desc: "", params: {}, mana: 2, limit: "oncePerGame", trigger: "manual" }];
  api.ui.turnActive = 0; api.ui.turnRound = 0; api.ui.turnPassed = [false, false];
  g2.instantWinner = 1;
  api.setRandom(() => 0.5);
  try { api.activateManualAbility(0, 0); } finally { api.resetRandom(); }
  for (let idx = 1; idx <= 8; idx += 1) assert.equal(g2.results[idx].destroyed, true, `result ${idx} destruido vía invocación`);
  assert.equal(g2.results[9].destroyed, undefined);
  assert.equal(g2.results[10].destroyed, undefined);
  assert.equal(api.ui.invoked[1].length, 0);
  assert.equal(api.ui.invoked[0].length, 2);
  assert.equal(String(api.ui.invoked[0][1].id), "mal-175198");
  assert.equal(g2.instantWinner, undefined);
  assert.equal(api.ui.historyLog.find((h) => h.type === "sukuna-purge").count, 10);

  // Invocada directamente (ruta fireJoinEffects de cualquier invocación).
  const g3 = freshGame();
  buildFixture(g3);
  api.ui.pendingAbilities = [[], []];
  api.ui.invoked = [[{ ...onBuyCard("mal-175198"), stars: 2, starDelta: 0 }], [{ id: "727", name: "Shanks rival", stars: 3 }]];
  g3.instantWinner = 1;
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(g3.results[1].destroyed, true);
  assert.equal(api.ui.invoked[1].length, 0);
  assert.equal(g3.instantWinner, undefined);
  assert.equal(api.ui.historyLog.find((h) => h.type === "sukuna-purge").count, 9);

  // Anya bloquea toda la purga (no muere nadie).
  const g4 = freshGame();
  buildFixture(g4);
  put(g4, 0, "138100", { winner: 0, price: 1, stars: 3 }); // Anya viva en equipo 0
  g4.results[0].winner = 1; // Sukuna del rival (comprado por otro camino no importa: usamos fireJoinEffects)
  api.ui.invoked = [[{ ...onBuyCard("mal-175198"), stars: 2, starDelta: 0 }], [{ id: "727", name: "Shanks rival", stars: 3 }]];
  api.ui.pendingAbilities = [[], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(g4.results[1].destroyed, undefined, "Anya impide destruir");
  assert.equal(api.ui.invoked[1].length, 1, "las invocadas rivales se quedan");
  assert.ok(!api.ui.historyLog.some((h) => h.type === "sukuna-purge"));
});

test("Boa Hancock: al comprarla o invocarla los hombres rivales pierden 1★; el manual petrifica 1 vez", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  put(game, 0, "16342", { winner: 0, price: 1, stars: 4 });
  put(game, 1, "40", { winner: 1, price: 1, stars: 3 });
  put(game, 2, "94", { winner: 1, price: 1, stars: 3 });
  put(game, 3, "62", { winner: 0, price: 1, stars: 3 });
  game.openings[1].gender = "Male";
  game.openings[2].gender = "Female";
  game.openings[3].gender = "Male";
  game.index = 0;
  game.mana = [9, 9];
  api.setRandom(() => 0);
  try { api.onRoundResolved(0); } finally { api.resetRandom(); }
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 2, "hombre rival -1★ al comprarla");
  assert.equal(api.cardStars(game.openings[2], 1, game.results[2]), 3, "mujer rival intacta");
  assert.equal(api.cardStars(game.openings[3], 0, game.results[3]), 3, "hombre propio intacto");
  const pendingIndex = api.ui.pendingAbilities[0].findIndex((p) => p.effect === "hancock-stone");
  assert.ok(pendingIndex >= 0, "el manual queda disponible");
  api.ui.turnActive = 0; api.ui.turnRound = 0; api.ui.turnPassed = [false, false];
  api.activateManualAbility(0, pendingIndex);
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "hancock-stone");
  api.resolveTarget(1);
  assert.equal(api.cardStars(game.openings[1], 1, game.results[1]), 1);
  assert.equal(game.results[1].hancockBlocked, true);
  // Segunda activación: 1 vez por partida, no cobra maná.
  api.ui.pendingAbilities[0] = [{ id: "16342", effect: "hancock-stone", label: "Reina pirata", desc: "", params: { points: 1, targetStars: 1 }, mana: 2, limit: "oncePerGame", trigger: "manual" }];
  game.mana = [9, 9];
  api.activateManualAbility(0, 0);
  assert.equal(game.mana[0], 9, "el rechazo por límite no cobra maná");

  // Invocada: también daña a los hombres rivales al entrar.
  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(g2, 0, "94", { winner: 1, price: 1, stars: 3 });
  put(g2, 1, "40", { winner: 1, price: 1, stars: 3 });
  put(g2, 2, "94", { winner: 1, price: 1, stars: 3 });
  g2.openings[0].gender = "Female";
  g2.openings[1].gender = "Male";
  g2.openings[2].gender = "Female";
  api.ui.invoked = [[{ ...onBuyCard("16342"), stars: 4, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.cardStars(g2.openings[1], 1, g2.results[1]), 2, "hombre rival -1★ al invocarla");
  assert.equal(api.cardStars(g2.openings[0], 1, g2.results[0]), 3, "mujer rival intacta");
  assert.equal(api.cardStars(g2.openings[2], 1, g2.results[2]), 3, "otra mujer intacta");
});

test("Ulquiorra: al comprarla o invocarla marca la siguiente puja; el manual la cambia gratis una vez", () => {
  const game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.historyLog = [];
  put(game, 0, "1081", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "40", { winner: null, price: null, unsold: false });
  put(game, 2, "62", { winner: null, price: null, unsold: false });
  game.index = 0;
  game.mana = [9, 9];
  api.setRandom(() => 0.5);
  try { api.onRoundResolved(0); } finally { api.resetRandom(); }
  assert.equal(api.ui.ulquiorraPeek[0], 1);
  const pendingIndex = api.ui.pendingAbilities[0].findIndex((p) => p.effect === "ulquiorra-peek");
  assert.ok(pendingIndex >= 0);
  game.index = 1;
  game.results[1] = { winner: null, price: null, unsold: false };
  api.ui.turnActive = 0; api.ui.turnRound = 1; api.ui.turnPassed = [false, false];
  api.setRandom(() => 0);
  try { api.activateManualAbility(0, pendingIndex); } finally { api.resetRandom(); }
  assert.equal(String(game.openings[1].id), "62", "cambia la puja por otra carta con habilidad");
  assert.equal(api.ui.ulquiorraPeek[0], null);

  // Invocada: también marca la siguiente puja.
  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  put(g2, 0, "40", { winner: 1, price: 1, stars: 2 });
  g2.index = 0;
  api.ui.invoked = [[{ ...onBuyCard("1081"), stars: 3, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.ulquiorraPeek[0], 1);

  // Última puja: no marca nada ni rompe.
  const g3 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.pendingAbilities = [[], []];
  api.ui.ulquiorraPeek = [null, null];
  g3.openings = g3.openings.slice(0, 1);
  g3.results = g3.results.slice(0, 1);
  g3.bids = g3.bids.slice(0, 1);
  g3.index = 0;
  put(g3, 0, "40", { winner: 1, price: 1, stars: 2 });
  api.ui.invoked = [[{ ...onBuyCard("1081"), stars: 3, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.ulquiorraPeek[0], null);
});

function armLotManual(game, index, id, effect, params, mana, limit, label) {
  resetComplexState();
  resetInvokedUi();
  api.ui.historyLog = [];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnActive = 0;
  api.ui.turnRound = 0;
  api.ui.turnPassed = [false, false];
  api.ui.silenced = [false, false];
  game.index = 0;
  game.mana = [9, 9];
  put(game, index, id, { winner: 0, price: 1, stars: 5 });
  api.ui.pendingAbilities[0] = [{ id, effect, label: label || id, desc: "", params: params || {}, mana, limit: limit || "unlimited", trigger: "manual" }];
}

test("Lote Evangelion/DBZ: nombres, estrellas base y habilidades", () => {
  const byId = (id) => api.characterCatalog.find((c) => String(c.id) === String(id));
  assert.ok(byId("mal-2159") && byId("mal-4318") && byId("mal-3694"));
  assert.equal(byId("mal-2159").name, "Krillin");
  assert.equal(byId("mal-4318").name, "A-18");
  assert.equal(byId("mal-3694").name, "Freeza");
  const base = (id) => api.baseStarsForIndex(api.characterCatalog.indexOf(byId(id)));
  assert.equal(base("64771"), 3, "Tobio 3★");
  assert.equal(base("mal-2159"), 3, "Krillin 3★");
  assert.equal(base("mal-4318"), 2, "A-18 2★");
  assert.equal(base("mal-3694"), 4, "Freeza 4★");
  const ab = (id) => api.abilityFor(byId(id));
  assert.equal(ab("mal-1257").label, "Manipulaci\u00f3n");
  assert.equal(ab("mal-1257").effect, "geass-transfer");
  assert.equal(ab("mal-3694").mana, 3);
  assert.equal(ab("mal-3694").limit, "oncePerGame");
  assert.equal(ab("mal-3694").effect, "destroy-planet");
  assert.equal(ab("mal-4318").mana, 0);
  assert.equal(ab("mal-4318").limit, "oncePerGame");
  assert.equal(ab("17").params.dice, 2);
  assert.equal(ab("17").params.selfBurn, 3);
  assert.equal(ab("mal-2159").limit, "unlimited");
  assert.equal(ab("mal-1892").effect, "enter-as-invoked");
});

test("Lote Evangelion/DBZ: efectos de entrada (Naruto, Koyomi, Yato, Tobio, Rei, Kaworu, Pen Pen)", () => {
  resetComplexState();
  resetInvokedUi();
  let game = freshGame();
  api.ui.game = game;
  put(game, 0, "17", { winner: 0, price: 1, stars: 5 });
  api.setRandom(() => 0.5);
  try { api.applyAutoAbility(0, onBuyCard("17"), 0, game.results[0]); } finally { api.resetRandom(); }
  assert.equal(game.results[0].stars, 13, "2d6 (4+4) suma 8★");
  assert.equal(game.results[0].burnTurns, 3, "empieza quemado 3 rondas");
  assert.ok(api.ui.historyLog.some((e) => e.type === "dice" && e.dice === 2 && e.roll === 8));

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  put(game, 0, "22036", { winner: 0, price: 1, stars: 3 });
  api.setRandom(() => 0.5);
  try { api.applyAutoAbility(0, onBuyCard("22036"), 0, game.results[0]); } finally { api.resetRandom(); }
  assert.equal(game.results[0].stars, 7, "Koyomi: 1d6 (4)");

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  api.ui.invoked = [[{ ...onBuyCard("17"), stars: 6, starDelta: 0 }], []];
  api.setRandom(() => 0);
  try { api.fireJoinEffects(0, api.ui.invoked[0][0]); } finally { api.resetRandom(); }
  assert.equal(api.ui.invoked[0][0].stars, 8, "Naruto invocado: 1+1★");
  assert.equal(api.ui.invoked[0][0].burnTurns, 3);

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  put(game, 0, "64771", { winner: 0, price: 1, stars: 3 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 4 });
  api.setRandom(() => 0);
  try { api.applyAutoAbility(0, onBuyCard("64771"), 0, game.results[0]); } finally { api.resetRandom(); }
  assert.equal(game.results[0].stars, 9, "Tobio: 6 veces +1★ al primer aliado");
  assert.equal(game.results[1].stars, 4);

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  put(game, 0, "84677", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 1 });
  put(game, 2, "cat-2", { winner: 1, price: 1, stars: 2 });
  api.ui.invoked = [[], [{ id: "cat-3", name: "Inv1", stars: 1, starDelta: 0 }, { id: "cat-4", name: "Inv2", stars: 3, starDelta: 0 }]];
  api.applyAutoAbility(0, onBuyCard("84677"), 0, game.results[0]);
  assert.equal(Boolean(game.results[1].destroyed), true, "Yato elimina la rival de 1★");
  assert.ok(!game.results[2].destroyed, "la de 2★ sobrevive");
  assert.equal(Boolean(api.ui.invoked[1][0].destroyed), true, "Yato elimina la invocada de 1★");
  assert.ok(!api.ui.invoked[1][1].destroyed, "la invocada de 3★ sobrevive");

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  put(game, 0, "86", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, onBuyCard("86"), 0, game.results[0]);
  assert.ok(api.ui.protectedIds[0].includes("86"), "Rei se protege a sí misma");
  put(game, 1, "1261", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, onBuyCard("1261"), 1, game.results[1]);
  assert.equal(game.results[1].taunt, true, "Kaworu provoca al entrar");

  game = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = game;
  put(game, 0, "mal-1892", { winner: 0, price: 1, stars: 2 });
  api.applyAutoAbility(0, onBuyCard("mal-1892"), 0, game.results[0]);
  assert.equal(game.results[0].movedFrom, 0, "Pen Pen pasa a invocaciones");
  assert.equal(game.results[0].slotFreed, true);
  assert.equal(game.results[0].winner, 0);
});

test("Lote Evangelion/DBZ: Shinji elige aliado al entrar y le pone escudo", () => {
  resetComplexState();
  resetInvokedUi();
  const game = freshGame();
  api.ui.game = game;
  put(game, 0, "89", { winner: 0, price: 1, stars: 2 });
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 3 });
  api.applyAutoAbility(0, onBuyCard("89"), 0, game.results[0]);
  assert.equal(api.ui.targeting && api.ui.targeting.effect, "shield-ally-choice");
  api.resolveTarget(1);
  assert.equal(game.results[1].shield, true);
  assert.equal(game.results[0].shield, undefined);
  assert.equal(api.ui.targeting, null);

  const g2 = freshGame();
  resetComplexState();
  resetInvokedUi();
  api.ui.game = g2;
  put(g2, 0, "cat-1", { winner: 1, price: 1, stars: 3 });
  api.ui.invoked = [[{ ...onBuyCard("89"), stars: 2, starDelta: 0 }], []];
  api.fireJoinEffects(0, api.ui.invoked[0][0]);
  assert.equal(api.ui.targeting, null, "sin aliados elegibles no abre selección");
});

test("Lote Evangelion/DBZ: manuales de Misato, Gendou, Krillin y A-18", () => {
  let game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "1259", "bless-lowest-ally", { stars: 2 }, 1, "unlimited", "Estratega");
  put(game, 1, "cat-1", { winner: 0, price: 1, stars: 2 });
  api.ui.invoked = [[{ id: "cat-2", name: "Inv", stars: 1, starDelta: 0 }], []];
  api.activateManualAbility(0, 0);
  assert.equal(game.mana[0], 8);
  assert.equal(api.ui.invoked[0][0].stars, 3, "Misato da +2★ a la de menos ★ (invocada 1★)");
  assert.equal(game.results[1].stars, 2);

  game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "mal-1257", "geass-transfer", { gain: 1, damage: 1 }, 1, "unlimited", "Manipulaci\u00f3n");
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 4 });
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.targeting.effect, "geass-transfer");
  assert.equal(api.ui.targeting.phase, "ally");
  api.resolveTarget(0);
  assert.equal(api.ui.targeting.phase, "enemy");
  api.resolveTarget(1);
  assert.equal(game.mana[0], 8);
  assert.equal(game.results[0].stars, 6, "Gendou: aliado +1★");
  assert.equal(game.results[1].stars, 3, "Gendou: rival -1★");

  game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "mal-2159", "divide-stars", { divisor: 2 }, 2, "unlimited", "Kienzan");
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 5 });
  const krillinPending = { id: "mal-2159", effect: "divide-stars", label: "Kienzan", desc: "", params: { divisor: 2 }, mana: 2, limit: "unlimited", trigger: "manual" };
  api.activateManualAbility(0, 0);
  api.resolveTarget(1);
  assert.equal(game.results[1].stars, 2, "5★ /2 hacia abajo = 2★");
  assert.equal(game.mana[0], 7);
  api.ui.pendingAbilities[0] = [krillinPending];
  api.activateManualAbility(0, 0);
  api.resolveTarget(1);
  assert.equal(game.results[1].stars, 1, "2★ /2 = 1★");
  assert.equal(game.mana[0], 5, "Krillin sin límite de uso");
  api.ui.pendingAbilities[0] = [krillinPending];
  api.activateManualAbility(0, 0);
  api.resolveTarget(1);
  assert.equal(Boolean(game.results[1].destroyed), true, "1★ /2 = 0★ se destruye");
  assert.equal(game.mana[0], 3);

  game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "mal-4318", "rival-damage", { damage: 2 }, 0, "oncePerGame", "Barrera de energ\u00eda");
  put(game, 1, "cat-1", { winner: 1, price: 1, stars: 4 });
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.targeting.effect, "rival-damage");
  api.resolveTarget(1);
  assert.equal(game.results[1].stars, 2, "A-18 inflige 2★ de daño");
  assert.equal(game.mana[0], 9, "cuesta 0 de maná");
  assert.equal(game.results[0]["once_rival-damage"], true);
  api.ui.pendingAbilities[0] = [{ id: "mal-4318", effect: "rival-damage", label: "Barrera de energ\u00eda", desc: "", params: { damage: 2 }, mana: 0, limit: "oncePerGame", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(api.ui.targeting, null, "A-18 solo 1 vez por partida");

  game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "mal-4318", "rival-damage", { damage: 2 }, 0, "oncePerGame", "Barrera de energ\u00eda");
  api.ui.invoked = [[], [{ id: "cat-2", name: "Inv rival", stars: 3, starDelta: 0 }]];
  api.activateManualAbility(0, 0);
  api.resolveInvokedTarget(0);
  assert.equal(api.ui.invoked[1][0].stars, 1, "A-18 también daña invocadas");
});

test("Lote Evangelion/DBZ: Freeza destruye el planeta y gotea huecos aleatorios", () => {
  const game = freshGame();
  api.ui.game = game;
  armLotManual(game, 0, "mal-3694", "destroy-planet", {}, 3, "oncePerGame", "Supernova");
  api.activateManualAbility(0, 0);
  assert.equal(game.planetDestroyed, true);
  assert.equal(game.mana[0], 6);
  assert.equal(game.results[0]["once_destroy-planet"], true);
  api.ui.pendingAbilities[0] = [{ id: "mal-3694", effect: "destroy-planet", label: "Supernova", desc: "", params: {}, mana: 3, limit: "oncePerGame", trigger: "manual" }];
  api.activateManualAbility(0, 0);
  assert.equal(game.mana[0], 6, "Freeza solo 1 vez por partida");

  game.maxItems = 3;
  game.slotLoss = [100, 0];
  api.setRandom(() => 0.9);
  try { api.endOfRoundStates(game, 0); } finally { api.resetRandom(); }
  assert.equal(game.slotLoss[0], 100);
  assert.equal(game.slotLoss[1], 1, "solo el jugador con huecos disponibles pierde 1 hueco");
  assert.ok(api.ui.historyLog.some((e) => e.type === "planet-slot" && e.pid === 1 && e.amount === 1));

  game.slotLoss = [100, 100];
  api.ui.historyLog = [];
  api.endOfRoundStates(game, 0);
  assert.equal(api.ui.historyLog.some((e) => e.type === "planet-slot"), false, "sin huecos disponibles no pasa nada");

  game.slotLoss = [0, 0];
  game.planetDestroyed = false;
  const snap = api.snapshotAbilities();
  game.planetDestroyed = true;
  game.slotLoss = [2, 1];
  api.ui.abilitySnapshots = [snap];
  api.restoreAbilitySnapshot(0);
  assert.equal(game.planetDestroyed, false, "el snapshot restaura planetDestroyed");
  assert.equal(game.slotLoss[0], 0);
  assert.equal(game.slotLoss[1], 0);
});

test("discardNanami: Anya impide la muerte y no se puede cobrar el reembolso", () => {
  const game = freshGame();
  api.ui.screen = "game";
  api.ui.autoPass = false;
  api.ui.silenced = [false, false];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnRound = 0;
  api.ui.turnActive = 0;
  api.ui.turnPassed = [false, false];
  api.ui.invoked = [[], []];
  api.ui.historyLog = [];
  game.index = 0;
  game.moneyBonus = [0, 0];
  put(game, 0, "133704", { winner: 0, price: 5 });
  put(game, 1, "138100", { winner: 1, price: 2, stars: 3 });
  api.discardNanami(0);
  assert.equal(game.results[0].winner, 0, "Nanami sigue en el equipo");
  assert.notEqual(game.results[0].destroyed, true);
  assert.deepEqual([...game.moneyBonus], [0, 0], "no se devuelve dinero");
  assert.equal(api.ui.historyLog.length, 0, "no se registra el descarte");
});

test("discardNanami: el reembolso va al pagador real, no al ganador", () => {
  const game = freshGame();
  api.ui.screen = "game";
  api.ui.autoPass = false;
  api.ui.silenced = [false, false];
  api.ui.pendingAbilities = [[], []];
  api.ui.turnRound = 0;
  api.ui.turnActive = 0;
  api.ui.turnPassed = [false, false];
  api.ui.invoked = [[], []];
  api.ui.historyLog = [];
  game.index = 0;
  game.moneyBonus = [0, 0];
  put(game, 0, "133704", { winner: 0, price: 3, paidBy: 1 });
  put(game, 1, "cat-1", { winner: 1, price: 1 });
  api.discardNanami(0);
  assert.equal(game.results[0].destroyed, true);
  assert.deepEqual([...game.moneyBonus], [0, 0], "el pago y el reembolso son del jugador 1");
});
