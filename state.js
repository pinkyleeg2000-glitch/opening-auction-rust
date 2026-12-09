(function (root) {
  "use strict";

  const STARTING_MONEY = 20;
  const MAX_ITEMS = 4;
  const OPENINGS_PER_GAME = 8;

  function shuffle(items, rng) {
    const copy = items.slice();
    const random = rng || Math.random;
    for (let i = copy.length - 1; i > 0; i -= 1) {
      const j = Math.floor(random() * (i + 1));
      [copy[i], copy[j]] = [copy[j], copy[i]];
    }
    return copy;
  }

  function pickOpenings(catalog, count, rng) {
    if (!Array.isArray(catalog) || catalog.length < count) {
      throw new Error(`Se necesitan al menos ${count} openings en el catálogo.`);
    }
    return shuffle(catalog, rng).slice(0, count);
  }

  function createGame(playerNames, starter, catalog, rng, options = {}) {
    if (!Array.isArray(playerNames) || playerNames.length !== 2) {
      throw new Error("Se necesitan exactamente dos jugadores.");
    }
    const count = Number.isInteger(options.count) ? options.count : OPENINGS_PER_GAME;
    if (count < 1) throw new Error("La partida necesita al menos un opening.");
    const startingMoney = Number.isInteger(options.startingMoney)
      ? options.startingMoney
      : STARTING_MONEY;
    if (startingMoney < 1) throw new Error("El dinero inicial debe ser al menos 1 €.");
    const mode = options.mode === "blind" ? "blind" : "spoken";
    const clipMode = options.clipMode === "random" ? "random" : "drop";
    const startOrder = options.startOrder === "loser" ? "loser" : "alternate";
    const initialBid = mode === "blind" ? 0 : 1;
    const players = playerNames.map((name, id) => ({
      id,
      name: String(name || "").trim() || `Jugador ${id + 1}`,
    }));
    return {
      players,
      starter: starter === 1 ? 1 : 0,
      openings: pickOpenings(catalog, count, rng),
      results: Array.from({ length: count }, () => ({
        winner: null,
        price: null,
        unsold: false,
      })),
      bids: Array.from({ length: count }, () => [initialBid, initialBid]),
      startingMoney,
      mode,
      clipMode,
      startOrder,
      maxItems: Math.max(1, Math.floor(count / 2)),
      index: 0,
    };
  }

  function validIndex(game, index) {
    return Number.isInteger(index) && index >= 0 && index < game.results.length;
  }

  function spendFor(game, playerId, results) {
    return results.reduce((total, result) => {
      if (result && result.winner === playerId) return total + Number(result.price || 0);
      return total;
    }, 0);
  }

  function spentBefore(game, playerId, index) {
    return spendFor(game, playerId, game.results.slice(0, index));
  }

  function saldoBefore(game, playerId, index) {
    return (game.startingMoney ?? STARTING_MONEY) - spentBefore(game, playerId, index);
  }

  function itemsBefore(game, playerId, index) {
    return game.results
      .slice(0, index)
      .filter((result) => result && result.winner === playerId).length;
  }

  function canPlayerWin(game, playerId, index) {
    if (!validIndex(game, index) || (playerId !== 0 && playerId !== 1)) return false;
    return itemsBefore(game, playerId, index) < (game.maxItems ?? MAX_ITEMS)
      && saldoBefore(game, playerId, index) >= 1;
  }

  function eligiblePlayers(game, index) {
    return [0, 1].filter((playerId) => canPlayerWin(game, playerId, index));
  }

  function turnFor(game, index) {
    const startOrder = game.startOrder === "loser" ? "loser" : "alternate";
    let preferred;
    if (startOrder === "loser") {
      if (index === 0) {
        preferred = game.starter;
      } else {
        const previous = game.results[index - 1];
        if (previous && (previous.winner === 0 || previous.winner === 1)) {
          preferred = 1 - previous.winner;
        } else {
          preferred = turnFor(game, index - 1);
        }
      }
    } else {
      preferred = (game.starter + index) % 2;
    }
    if (preferred !== 0 && preferred !== 1) return null;
    const other = 1 - preferred;
    if (canPlayerWin(game, preferred, index)) return preferred;
    if (canPlayerWin(game, other, index)) return other;
    return null;
  }

  function clampBid(game, playerId, index, value, min = 1) {
    const saldo = saldoBefore(game, playerId, index);
    const floor = Math.max(0, Number.isInteger(min) ? min : 1);
    const max = Math.max(floor, saldo);
    const parsed = Number(value);
    if (!Number.isFinite(parsed)) return floor;
    return Math.max(floor, Math.min(Math.floor(parsed), max));
  }

  function setBid(game, playerId, index, value, min = 1) {
    if (!validIndex(game, index) || (playerId !== 0 && playerId !== 1)) return null;
    const bid = clampBid(game, playerId, index, value, min);
    game.bids[index][playerId] = bid;
    return bid;
  }

  function resetLater(game, index) {
    const initialBid = game.mode === "blind" ? 0 : 1;
    for (let i = index + 1; i < game.results.length; i += 1) {
      game.results[i] = { winner: null, price: null, unsold: false };
      game.bids[i] = [initialBid, initialBid];
    }
  }

  function sameResult(a, b) {
    return Boolean(
      a &&
        b &&
        a.winner === b.winner &&
        a.price === b.price &&
        a.unsold === b.unsold,
    );
  }

  function recordWinner(game, playerId, index) {
    if (!canPlayerWin(game, playerId, index)) return false;
    const price = Number(game.bids[index][playerId]);
    if (!Number.isFinite(price) || price < 1) return false;
    if (price > saldoBefore(game, playerId, index)) return false;

    const previous = game.results[index];
    const next = { winner: playerId, price, unsold: false };
    if (!sameResult(previous, next)) resetLater(game, index);
    game.results[index] = next;
    return true;
  }

  function clearResult(game, index) {
    if (!validIndex(game, index)) return false;
    const previous = game.results[index];
    if (previous && (previous.winner !== null || previous.unsold)) resetLater(game, index);
    game.results[index] = { winner: null, price: null, unsold: false };
    return true;
  }

  function markUnsold(game, index) {
    if (!validIndex(game, index)) return false;
    const previous = game.results[index];
    const next = { winner: null, price: null, unsold: true };
    if (!sameResult(previous, next)) resetLater(game, index);
    game.results[index] = next;
    return true;
  }

  function blindOutcome(game, index, bids) {
    if (!validIndex(game, index)) return null;
    const eligible = eligiblePlayers(game, index);
    const normalized = [0, 0];
    for (const playerId of eligible) {
      const value = Number(bids && bids[playerId]);
      if (!Number.isFinite(value) || value < 0 || value > saldoBefore(game, playerId, index)) {
        throw new RangeError("La puja secreta no es válida.");
      }
      normalized[playerId] = Math.floor(value);
    }

    if (eligible.length === 0) {
      return { winner: null, price: null, unsold: true, tie: false, bids: normalized };
    }
    if (eligible.length === 1) {
      const playerId = eligible[0];
      const price = normalized[playerId];
      if (price < 1) {
        return { winner: null, price: null, unsold: true, tie: false, bids: normalized };
      }
      return { winner: playerId, price, unsold: false, tie: false, bids: normalized };
    }
    if (normalized[0] === normalized[1]) {
      return {
        winner: null,
        price: null,
        unsold: true,
        tie: normalized[0] > 0,
        bids: normalized,
      };
    }
    const winner = normalized[0] > normalized[1] ? 0 : 1;
    return {
      winner,
      price: normalized[winner],
      unsold: false,
      tie: false,
      bids: normalized,
    };
  }

  function isResolved(result) {
    return Boolean(result && (result.winner !== null || result.unsold));
  }

  function isComplete(game) {
    return game.results.every(isResolved);
  }

  function finalSaldo(game, playerId) {
    return (game.startingMoney ?? STARTING_MONEY) - spendFor(game, playerId, game.results);
  }

  function itemsFor(game, playerId) {
    return game.results
      .map((result, index) => ({ result, index, opening: game.openings[index] }))
      .filter(({ result }) => result && result.winner === playerId);
  }

  function finalTotals(game) {
    return game.players.map((player) => ({
      ...player,
      saldo: finalSaldo(game, player.id),
      items: itemsFor(game, player.id),
    }));
  }

  const api = {
    STARTING_MONEY,
    MAX_ITEMS,
    OPENINGS_PER_GAME,
    shuffle,
    pickOpenings,
    createGame,
    spentBefore,
    saldoBefore,
    itemsBefore,
    canPlayerWin,
    eligiblePlayers,
    turnFor,
    clampBid,
    setBid,
    blindOutcome,
    recordWinner,
    clearResult,
    markUnsold,
    isResolved,
    isComplete,
    finalSaldo,
    itemsFor,
    finalTotals,
  };

  root.AuctionState = api;
  if (typeof module !== "undefined" && module.exports) module.exports = api;
})(typeof window !== "undefined" ? window : globalThis);
