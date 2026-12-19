const test = require("node:test");
const assert = require("node:assert/strict");
const S = require("../state.js");

const catalog = Array.from({ length: 30 }, (_, index) => ({
  title: `Opening ${index}`,
  video: `video-${index}`,
}));

function seeded(seed) {
  let value = seed >>> 0;
  return () => {
    value = (value * 1664525 + 1013904223) >>> 0;
    return value / 4294967296;
  };
}

function gameWith(names = ["Ana", "Beto"], starter = 0) {
  return S.createGame(names, starter, catalog, seeded(7));
}

test("reparte 8 openings distintos y nombres por defecto", () => {
  const game = gameWith(["", "  "]);
  assert.equal(game.openings.length, 8);
  assert.equal(new Set(game.openings.map((opening) => opening.title)).size, 8);
  assert.deepEqual(game.players.map((player) => player.name), ["Jugador 1", "Jugador 2"]);
  assert.equal(game.starter, 0);
  assert.equal(game.startOrder, "alternate");
});

test("alterna quién abre y salta al otro si el primero ya tiene 4", () => {
  const game = gameWith(["Ana", "Beto"], 0);
  assert.equal(S.turnFor(game, 0), 0);
  assert.equal(S.turnFor(game, 1), 1);

  for (let index = 0; index < 4; index += 1) {
    game.bids[index][0] = 1;
    assert.equal(S.recordWinner(game, 0, index), true);
  }
  assert.equal(S.itemsBefore(game, 0, 4), 4);
  assert.equal(S.turnFor(game, 4), 1);
  assert.equal(S.canPlayerWin(game, 0, 4), false);
});

test("descuenta del saldo solo en la pantalla siguiente", () => {
  const game = gameWith();
  game.bids[0][0] = 8;
  assert.equal(S.recordWinner(game, 0, 0), true);
  assert.equal(S.saldoBefore(game, 0, 0), 20);
  assert.equal(S.saldoBefore(game, 0, 1), 12);
  assert.equal(S.finalSaldo(game, 0), 12);
});

test("rechaza pujas por encima del saldo y un quinto opening", () => {
  const game = gameWith();
  game.bids[0][0] = 25;
  assert.equal(S.recordWinner(game, 0, 0), false);
  game.bids[0][0] = 20;
  assert.equal(S.recordWinner(game, 0, 0), true);
  assert.equal(S.finalSaldo(game, 0), 0);
  assert.equal(S.canPlayerWin(game, 0, 1), false);
});

test("cambiar un ganador anterior borra los resultados posteriores", () => {
  const game = gameWith();
  game.bids[0][0] = 2;
  S.recordWinner(game, 0, 0);
  game.bids[1][1] = 3;
  S.recordWinner(game, 1, 1);
  assert.equal(game.results[1].winner, 1);

  game.bids[0][0] = 1;
  S.recordWinner(game, 0, 0);
  assert.equal(game.results[1].winner, null);
  assert.equal(game.results[1].unsold, false);
});

test("volver a registrar el mismo resultado conserva lo posterior", () => {
  const game = gameWith();
  game.bids[0][0] = 2;
  S.recordWinner(game, 0, 0);
  game.bids[1][1] = 3;
  S.recordWinner(game, 1, 1);

  game.bids[0][0] = 2;
  S.recordWinner(game, 0, 0);
  assert.equal(game.results[1].winner, 1);
});

test("marca un opening sin vender y calcula totales finales", () => {
  const game = gameWith();
  game.bids[0][0] = 5;
  S.recordWinner(game, 0, 0);
  S.markUnsold(game, 1);
  assert.equal(S.isResolved(game.results[0]), true);
  assert.equal(S.isResolved(game.results[1]), true);
  assert.equal(S.isComplete(game), false);

  const totals = S.finalTotals(game);
  assert.equal(totals[0].saldo, 15);
  assert.equal(totals[0].items.length, 1);
  assert.equal(totals[1].saldo, 20);
  assert.equal(totals[1].items.length, 0);
});

test("crea partidas de 6 y 10 openings con su propio dinero y modo", () => {
  const six = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), {
    count: 6,
    startingMoney: 35,
    mode: "blind",
    clipMode: "random",
  });
  assert.equal(six.openings.length, 6);
  assert.equal(six.results.length, 6);
  assert.equal(six.bids.length, 6);
  assert.equal(six.startingMoney, 35);
  assert.equal(six.mode, "blind");
  assert.equal(six.clipMode, "random");
  assert.equal(S.finalSaldo(six, 0), 35);

  const ten = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 10 });
  assert.equal(ten.openings.length, 10);
  assert.equal(S.canPlayerWin(ten, 0, 9), true);
  assert.equal(S.setBid(ten, 0, 9, 7), 7);
});

test("descuenta el dinero inicial configurado", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), {
    startingMoney: 50,
  });
  game.bids[0][0] = 30;
  assert.equal(S.recordWinner(game, 0, 0), true);
  assert.equal(S.saldoBefore(game, 0, 1), 20);
  assert.equal(S.finalSaldo(game, 0), 20);
});

test("permite guardar una puja secreta de 0 €", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { mode: "blind" });
  assert.equal(S.setBid(game, 0, 0, 0, 0), 0);
  assert.equal(game.bids[0][0], 0);
});

test("puja a ciegas: gana la más alta y paga lo pujado", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { mode: "blind" });
  assert.deepEqual(S.blindOutcome(game, 0, [8, 5]), {
    winner: 0,
    price: 8,
    unsold: false,
    tie: false,
    bids: [8, 5],
  });
});

test("puja a ciegas: empate o cero quedan sin vender", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { mode: "blind" });
  assert.deepEqual(S.blindOutcome(game, 0, [5, 5]), {
    winner: null,
    price: null,
    unsold: true,
    tie: true,
    bids: [5, 5],
  });
  assert.deepEqual(S.blindOutcome(game, 0, [0, 0]), {
    winner: null,
    price: null,
    unsold: true,
    tie: false,
    bids: [0, 0],
  });
});

test("puja a ciegas: ignora al jugador que ya no puede pujar", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { mode: "blind" });
  for (let index = 0; index < 4; index += 1) {
    game.bids[index][0] = 1;
    S.recordWinner(game, 0, index);
  }
  assert.deepEqual(S.blindOutcome(game, 4, [4, 3]), {
    winner: 1,
    price: 3,
    unsold: false,
    tie: false,
    bids: [0, 3],
  });
  assert.deepEqual(S.blindOutcome(game, 4, [4, 0]), {
    winner: null,
    price: null,
    unsold: true,
    tie: false,
    bids: [0, 0],
  });
});

test("la moneda de Kenpachi se conserva al registrar el ganador (normal y a ciegas)", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7));
  game.bids[0][0] = 5;
  game.results[0].kenpachiCoinFor = "909";
  game.results[0].kenpachiCoinHeads = true;
  assert.equal(S.recordWinner(game, 0, 0), true);
  assert.equal(game.results[0].kenpachiCoinFor, "909");
  assert.equal(game.results[0].kenpachiCoinHeads, true);
  const blind = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { mode: "blind" });
  blind.results[0].kenpachiCoinFor = "909";
  blind.results[0].kenpachiCoinHeads = true;
  assert.equal(S.blindOutcome(blind, 0, [8, 5]).winner, 0);
  assert.equal(S.blindOutcome(blind, 0, [8, 5]).kenpachiCoinHeads, true);
});

test("ninguno puede pujar si ambos están sin saldo", () => {
  const game = gameWith();
  game.results = [
    { winner: 0, price: 20, unsold: false },
    { winner: 1, price: 20, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
    { winner: null, price: null, unsold: false },
  ];
  assert.equal(S.turnFor(game, 2), null);
  assert.deepEqual(S.eligiblePlayers(game, 2), []);
});

test("el máximo por jugador es la mitad de las cartas", () => {
  const six = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 6 });
  assert.equal(six.maxItems, 3);
  for (let index = 0; index < 3; index += 1) {
    assert.equal(S.recordWinner(six, 0, index), true);
  }
  assert.equal(S.canPlayerWin(six, 0, 3), false);
  assert.equal(S.recordWinner(six, 0, 3), false);

  const ten = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 10 });
  assert.equal(ten.maxItems, 5);
  for (let index = 0; index < 5; index += 1) {
    assert.equal(S.recordWinner(ten, 0, index), true);
  }
  assert.equal(S.canPlayerWin(ten, 0, 5), false);
  assert.equal(S.recordWinner(ten, 0, 5), false);
});

test("orden pierde y abre: el perdedor abre la siguiente puja", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { startOrder: "loser" });
  assert.equal(game.startOrder, "loser");
  assert.equal(S.turnFor(game, 0), 0);

  game.bids[0][0] = 3;
  assert.equal(S.recordWinner(game, 0, 0), true);
  assert.equal(S.turnFor(game, 1), 1);

  game.bids[1][1] = 2;
  assert.equal(S.recordWinner(game, 1, 1), true);
  assert.equal(S.turnFor(game, 2), 0);
});

test("orden pierde y abre: sin vender repite el mismo que abrió", () => {
  const game = S.createGame(["Ana", "Beto"], 1, catalog, seeded(7), { startOrder: "loser" });
  assert.equal(S.turnFor(game, 0), 1);
  assert.equal(S.markUnsold(game, 0), true);
  assert.equal(S.turnFor(game, 1), 1);
});

test("orden pierde y abre: si el perdedor no puede pujar, abre el otro", () => {
  const game = S.createGame(["Ana", "Beto"], 1, catalog, seeded(7), {
    startOrder: "loser",
    startingMoney: 3,
  });
  assert.equal(S.turnFor(game, 0), 1);

  game.bids[0][1] = 3;
  assert.equal(S.recordWinner(game, 1, 0), true);
  assert.equal(S.turnFor(game, 1), 0);

  game.bids[1][0] = 2;
  assert.equal(S.recordWinner(game, 0, 1), true);
  assert.equal(S.turnFor(game, 2), 0);
});

test("orden pierde y abre: sin nadie que pueda pujar devuelve null", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), {
    startOrder: "loser",
    startingMoney: 1,
  });

  game.bids[0][0] = 1;
  assert.equal(S.recordWinner(game, 0, 0), true);
  game.bids[1][1] = 1;
  assert.equal(S.recordWinner(game, 1, 1), true);
  assert.equal(S.turnFor(game, 2), null);
});

test("fixedPoolActive deriva la pool fija desde las exclusiones guardadas", () => {
  const catalogIds = [1, 2, 3, 4, 5, 6];
  const pinkyIds = [1, 2, 3];
  const fullPoolIds = [1, 2, 3, 4, 5, 6];

  // Como tras recargar: solo quedan las exclusiones persistidas en localStorage.
  assert.equal(S.fixedPoolActive(catalogIds, [4, 5, 6], pinkyIds, fullPoolIds), true);
  assert.equal(S.fixedPoolActive(catalogIds, [], pinkyIds, fullPoolIds), true);
  // Un tick más o menos rompe la igualdad exacta con la pool fija.
  assert.equal(S.fixedPoolActive(catalogIds, [4, 5], pinkyIds, fullPoolIds), false);
  assert.equal(S.fixedPoolActive(catalogIds, [1, 4, 5, 6], pinkyIds, fullPoolIds), false);
  // Los ids mezclan números y cadenas (MAL vs AniList) sin romperse.
  assert.equal(S.fixedPoolActive(["1", 2], [], [], [1, "2"]), true);
  assert.equal(S.fixedPoolActive(catalogIds, [4, 5, 6], [], []), false);
});

test("starsForIndex aplica las bandas por posición en el catálogo", () => {
  assert.equal(S.starsForIndex(0), 5);
  assert.equal(S.starsForIndex(31), 5);
  assert.equal(S.starsForIndex(32), 4);
  assert.equal(S.starsForIndex(127), 4);
  assert.equal(S.starsForIndex(128), 3);
  assert.equal(S.starsForIndex(255), 3);
  assert.equal(S.starsForIndex(256), 2);
  assert.equal(S.starsForIndex(447), 2);
  assert.equal(S.starsForIndex(448), 1);
  assert.equal(S.starsForIndex(631), 1);
  assert.equal(S.starsForIndex(-1), 5);
});

test("clampBid ilimitado permite pujar por encima del saldo", () => {
  const game = gameWith();
  assert.equal(S.setBid(game, 0, 0, 999, 1, true), 999);
  const normal = gameWith();
  assert.equal(S.setBid(normal, 0, 0, 999), S.STARTING_MONEY);
});

test("recordWinner free no descuenta saldo y guarda la puja real", () => {
  const game = gameWith();
  game.bids[0][0] = 999;
  assert.equal(S.recordWinner(game, 0, 0, { free: true }), true);
  assert.equal(game.results[0].price, 0);
  assert.equal(game.results[0].bid, 999);
  assert.equal(S.saldoBefore(game, 0, 1), S.STARTING_MONEY);
  assert.equal(S.saldoBefore(game, 1, 1), S.STARTING_MONEY);
});

test("recordWinner normal sigue rechazando pujas por encima del saldo", () => {
  const game = gameWith();
  game.bids[0][0] = S.STARTING_MONEY + 1;
  assert.equal(S.recordWinner(game, 0, 0), false);
});

test("moneyBonus suma al saldo (Leorio) y las robadas de Makima no amplían el cap", () => {
  const game = gameWith();
  assert.deepEqual(game.moneyBonus, [0, 0]);
  game.moneyBonus[0] = 5;
  assert.equal(S.saldoBefore(game, 0, 0), S.STARTING_MONEY + 5);
  assert.equal(S.finalTotals(game)[0].saldo, S.STARTING_MONEY + 5);
  assert.equal(S.maxItemsFor(game, 0), game.maxItems);
  game.results[0] = { winner: 0, price: 1, unsold: false, stolenMakima: true };
  assert.equal(S.maxItemsFor(game, 0), game.maxItems);
  assert.equal(S.slotItemsBefore(game, 0, 1), 0);
  assert.equal(S.maxItemsFor(game, 1), game.maxItems);
});

test("una destruida con slotFreed (Odokawa en invocadas) no ocupa hueco", () => {
  const game = gameWith();
  game.results[0] = { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0, movedFrom: 0, slotFreed: true };
  assert.equal(S.slotItemsBefore(game, 0, 1), 0);
  delete game.results[0].slotFreed;
  assert.equal(S.slotItemsBefore(game, 0, 1), 1);
});

test("una carta movida de equipo va en la franja amarilla y no ocupa hueco del nuevo dueño", () => {
  const game = gameWith();
  game.results[0] = { winner: 1, price: 7, unsold: false, paidBy: 0, movedFrom: 0, slotFreed: true };
  assert.equal(S.saldoBefore(game, 0, 1), S.STARTING_MONEY - 7);
  assert.equal(S.saldoBefore(game, 1, 1), S.STARTING_MONEY);
  assert.equal(S.slotItemsBefore(game, 1, 1), 0, "la movida no ocupa hueco normal del nuevo dueño");
  assert.equal(S.occupiesSlot(game.results[0], 1), false);
  assert.equal(S.slotItemsBefore(game, 0, 1), 0);
  assert.equal(S.finalTotals(game)[0].saldo, S.STARTING_MONEY - 7);
  assert.equal(S.finalTotals(game)[1].saldo, S.STARTING_MONEY);
});

test("createGame: maxItems explícito gana y sin él es la mitad de la baraja", () => {
  const custom = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 20, maxItems: 2 });
  assert.equal(custom.openings.length, 20);
  assert.equal(custom.maxItems, 2);
  const fallback = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 20 });
  assert.equal(fallback.maxItems, 10);
  const odd = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 7 });
  assert.equal(odd.maxItems, 3);
});

test("auctionOver: finished o baraja agotada cierran la subasta", () => {
  const game = gameWith();
  assert.equal(S.auctionOver(game), false);
  game.finished = true;
  assert.equal(S.isComplete(game), false);
  assert.equal(S.auctionOver(game), true);
  const done = gameWith();
  done.results.forEach((result) => { result.unsold = true; });
  assert.equal(S.auctionOver(done), true);
  // Baraja agotada: última carta resuelta aunque falten anteriores por cerrar
  // en el array (no debe quedarse esperando una carta que ya no existe).
  const last = gameWith();
  last.index = last.openings.length - 1;
  assert.equal(S.auctionOver(last), false);
  last.results[last.index].unsold = true;
  assert.equal(S.auctionOver(last), true);
  assert.equal(typeof S.deckExhausted, "function");
  assert.equal(S.deckExhausted(last), true);
  const mid = gameWith();
  mid.index = 0;
  mid.results[0].unsold = true;
  assert.equal(S.deckExhausted(mid), false);
});

test("la subasta sigue más allá de 10 cartas mientras queden en la baraja y haya hueco", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 20, maxItems: 6 });
  for (let index = 0; index < 11; index += 1) {
    game.bids[index] = [1, 1];
    assert.equal(S.recordWinner(game, index % 2, index), true, `carta ${index}`);
  }
  assert.equal(S.slotItemsBefore(game, 0, 11), 6);
  assert.equal(S.slotItemsBefore(game, 1, 11), 5);
  assert.equal(S.canPlayerWin(game, 1, 11), true);
  assert.equal(S.auctionOver(game), false, "quedan cartas en la baraja");
});

test("una carta destruida sigue ocupando hueco, sin puntos ni precio", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 4, maxItems: 1 });
  game.bids[0][0] = 3;
  assert.equal(S.recordWinner(game, 0, 0), true);
  // Destroy player 0's card the way clearWonResult does in app.js.
  game.results[0] = { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0 };
  assert.equal(S.itemsBefore(game, 0, 1), 0);
  assert.equal(S.slotItemsBefore(game, 0, 1), 1);
  assert.equal(S.itemsFor(game, 0).length, 0);
  assert.equal(S.canPlayerWin(game, 0, 1), false);
  assert.equal(S.canPlayerWin(game, 1, 1), true);
  assert.equal(S.saldoBefore(game, 0, 1), 20);
});

test("slotLoss: cada robo/movida resta 1 hueco permanente (mínimo 0) y se tolera en partidas viejas", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 8, maxItems: 4 });
  assert.deepEqual([...game.slotLoss], [0, 0]);
  game.slotLoss[1] = 1;
  assert.equal(S.maxItemsFor(game, 0), 4);
  assert.equal(S.maxItemsFor(game, 1), 3);
  game.teamBonusSlots[1] = 1;
  assert.equal(S.maxItemsFor(game, 1), 4);
  game.slotLoss[1] = 99;
  assert.equal(S.maxItemsFor(game, 1), 0, "nunca baja de 0");
  delete game.slotLoss;
  assert.equal(S.maxItemsFor(game, 1), 5, "partida vieja sin slotLoss no rompe");
  const old = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 8 });
  delete old.slotLoss;
  assert.equal(S.maxItemsFor(old, 0), old.maxItems);
});

test("ocupa hueco: normal sí; movida/robada/invocada no, tampoco destruida; destruida normal sí", () => {
  const game = gameWith();
  game.results[0] = { winner: 1, price: 3, unsold: false, movedFrom: 0 };
  assert.equal(S.occupiesSlot(game.results[0], 1), false, "movida viva no ocupa hueco del nuevo dueño");
  assert.equal(S.slotItemsBefore(game, 1, 1), 0);
  game.results[1] = { winner: 1, price: 3, unsold: false, stolenMakima: true };
  assert.equal(S.occupiesSlot(game.results[1], 1), false);
  game.results[2] = { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 1 };
  assert.equal(S.slotItemsBefore(game, 1, 3), 1, "solo la destruida normal ocupa hueco");
  game.results[2].slotFreed = true;
  assert.equal(S.slotItemsBefore(game, 1, 3), 0, "slotFreed libera el hueco de la destruida");
  // Destruida proveniente de una movida (slotFreed conservado por clearWonResult).
  game.results[3] = { winner: null, price: null, unsold: true, destroyed: true, destroyedOwner: 0, slotFreed: true };
  assert.equal(S.occupiesSlot(game.results[3], 0), false);
});

test("ocupar hueco cuenta para canPlayerWin tras perder capacidad", () => {
  const game = S.createGame(["Ana", "Beto"], 0, catalog, seeded(7), { count: 8, maxItems: 4 });
  for (let i = 0; i < 4; i += 1) {
    game.results[i] = { winner: i % 2, price: 1, unsold: false };
  }
  // Jugador 0 tiene 2 cartas; al perder 2 huecos su cap queda en 2 y ya no puede pujar.
  game.slotLoss[0] = 2;
  assert.equal(S.slotItemsBefore(game, 0, 4), 2);
  assert.equal(S.maxItemsFor(game, 0), 2);
  assert.equal(S.canPlayerWin(game, 0, 4), false);
  game.slotLoss[0] = 1;
  assert.equal(S.canPlayerWin(game, 0, 4), true);
});
