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
