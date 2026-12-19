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
      moneyBonus: [0, 0],
      mana: [3, 3],
      teamBonusSlots: [0, 0],
      slotLoss: [0, 0],
      mode,
      clipMode,
      startOrder,
      maxItems: Number.isInteger(options.maxItems) && options.maxItems >= 1
        ? options.maxItems
        : Math.max(1, Math.floor(count / 2)),
      index: 0,
    };
  }

  function validIndex(game, index) {
    return Number.isInteger(index) && index >= 0 && index < game.results.length;
  }

  function spendFor(game, playerId, results) {
    return results.reduce((total, result) => {
      // Cards changed team keep charging their original buyer (paidBy),
      // unless an effect says otherwise.
      const payer = result ? (result.paidBy ?? result.winner) : null;
      if (result && payer === playerId) return total + Number(result.price || 0);
      return total;
    }, 0);
  }

  function spentBefore(game, playerId, index) {
    return spendFor(game, playerId, game.results.slice(0, index));
  }

  function saldoBefore(game, playerId, index) {
    const bonus = Array.isArray(game.moneyBonus) ? Number(game.moneyBonus[playerId] || 0) : 0;
    return (game.startingMoney ?? STARTING_MONEY) + bonus - spentBefore(game, playerId, index);
  }

  // Makima-stolen / moved cards live in the unlimited yellow slots:
  // they do not expand (or consume) the normal team cap.
  // Stolen/moved cards also permanently shrink the old owner's cap (slotLoss).
  function maxItemsFor(game, playerId) {
    const base = game.maxItems ?? MAX_ITEMS;
    const teamBonus = Array.isArray(game.teamBonusSlots) ? Number(game.teamBonusSlots[playerId] || 0) : 0;
    const loss = Array.isArray(game.slotLoss) ? Number(game.slotLoss[playerId] || 0) : 0;
    return Math.max(0, base + teamBonus - loss);
  }

  function itemsBefore(game, playerId, index) {
    return game.results
      .slice(0, index)
      .filter((result) => result && result.winner === playerId).length;
  }

  // Destroyed cards are crossed out and worth 0 points, but they still
  // occupy a team slot for their owner — except slotFreed ones (Odokawa:
  // eliminated in the invoked strip, freeing the slot). Stolen/moved cards
  // live in the yellow strip and never occupy a slot for their new owner,
  // even if later destroyed (clearWonResult turns their moved marker into
  // slotFreed). Normal team cards occupy one slot each.
  function occupiesSlot(result, playerId) {
    if (!result || result.slotFreed || result.stolenMakima) return false;
    if (result.winner === playerId) return Boolean(result.destroyed) || result.movedFrom === undefined;
    return Boolean(result.destroyed && result.destroyedOwner === playerId);
  }

  function slotItemsBefore(game, playerId, index) {
    return game.results
      .slice(0, index)
      .filter((result) => occupiesSlot(result, playerId)).length;
  }

  function canPlayerWin(game, playerId, index) {
    if (!validIndex(game, index) || (playerId !== 0 && playerId !== 1)) return false;
    return slotItemsBefore(game, playerId, index) < maxItemsFor(game, playerId)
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

  function clampBid(game, playerId, index, value, min = 1, unlimited = false) {
    const saldo = saldoBefore(game, playerId, index);
    const floor = Math.max(0, Number.isInteger(min) ? min : 1);
    const max = unlimited ? Number.POSITIVE_INFINITY : Math.max(floor, saldo);
    const parsed = Number(value);
    if (!Number.isFinite(parsed)) return floor;
    return Math.max(floor, Math.min(Math.floor(parsed), max));
  }

  function setBid(game, playerId, index, value, min = 1, unlimited = false) {
    if (!validIndex(game, index) || (playerId !== 0 && playerId !== 1)) return null;
    const bid = clampBid(game, playerId, index, value, min, unlimited);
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

  function recordWinner(game, playerId, index, options = {}) {
    if (!canPlayerWin(game, playerId, index)) return false;
    const bid = Number(game.bids[index][playerId]);
    if (!Number.isFinite(bid) || bid < 1) return false;
    // Free win (infinite-money ability): any bid stands, nothing is paid.
    const free = Boolean(options && options.free);
    if (!free && bid > saldoBefore(game, playerId, index)) return false;

    const previous = game.results[index];
    const next = free
      ? { winner: playerId, price: 0, unsold: false, bid }
      : { winner: playerId, price: bid, unsold: false };
    if (previous && previous.kenpachiCoinFor === "909") {
      next.kenpachiCoinFor = "909";
      next.kenpachiCoinHeads = Boolean(previous.kenpachiCoinHeads);
    }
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
    const previous = game.results[index];
    const coin = previous && previous.kenpachiCoinFor === "909"
      ? { kenpachiCoinFor: "909", kenpachiCoinHeads: Boolean(previous.kenpachiCoinHeads) }
      : null;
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
      return { winner: playerId, price, unsold: false, tie: false, bids: normalized, ...(coin || {}) };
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
      ...(coin || {}),
    };
  }

  function isResolved(result) {
    return Boolean(result && (result.winner !== null || result.unsold));
  }

  function isComplete(game) {
    return game.results.every(isResolved);
  }

  // Deck exhausted: already past the last card, or sitting on the last
  // card with that round resolved (there is no next card to reveal).
  function deckExhausted(game) {
    if (!game || !Array.isArray(game.openings) || !game.openings.length) return false;
    return game.index >= game.openings.length
      || (game.index === game.openings.length - 1 && isResolved(game.results[game.index]));
  }

  // Endless auction: over when finished (nobody can buy next) or deck exhausted.
  function auctionOver(game) {
    if (!game) return false;
    return Boolean(game.finished) || isComplete(game) || deckExhausted(game);
  }

  function finalSaldo(game, playerId) {
    const bonus = Array.isArray(game.moneyBonus) ? Number(game.moneyBonus[playerId] || 0) : 0;
    return (game.startingMoney ?? STARTING_MONEY) + bonus - spendFor(game, playerId, game.results);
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

  function sameIdSet(left, right) {
    if (!Array.isArray(left) || !Array.isArray(right)) return false;
    const rightSet = new Set(right.map(String));
    return left.length === rightSet.size
      && left.every((id) => rightSet.has(String(id)));
  }

  // A fixed pool is active when the included ids are exactly that pool.
  // Derived from the persisted exclusions, so it survives reloads.
  function fixedPoolActive(catalogIds, excludedIds, pinkyIds, fullPoolIds) {
    if (!Array.isArray(catalogIds)) return false;
    const excluded = new Set((Array.isArray(excludedIds) ? excludedIds : []).map(String));
    const included = catalogIds.filter((id) => !excluded.has(String(id)));
    return (Array.isArray(pinkyIds) && pinkyIds.length > 0 && sameIdSet(included, pinkyIds))
      || (Array.isArray(fullPoolIds) && fullPoolIds.length > 0 && sameIdSet(included, fullPoolIds));
  }

  // 1-5 stars from catalog position (catalog is favourites-sorted, best first).
  function starsForIndex(index) {
    const i = Number.isInteger(index) && index >= 0 ? index : 0;
    if (i < 32) return 5;
    if (i < 128) return 4;
    if (i < 256) return 3;
    if (i < 448) return 2;
    return 1;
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
    occupiesSlot,
    slotItemsBefore,
    maxItemsFor,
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
    deckExhausted,
    auctionOver,
    finalSaldo,
    itemsFor,
    finalTotals,
    fixedPoolActive,
    starsForIndex,
  };

  root.AuctionState = api;
  if (typeof module !== "undefined" && module.exports) module.exports = api;
})(typeof window !== "undefined" ? window : globalThis);
