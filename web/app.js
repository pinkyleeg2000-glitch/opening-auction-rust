(function () {
  "use strict";

  const S = window.AuctionState;
  const catalog = Array.isArray(window.OPENINGS) ? window.OPENINGS : [];
const characterCatalog = Array.isArray(window.CHARACTERS) ? window.CHARACTERS : [];
  const CLIP_SECONDS = 10;

  if (!S) {
    console.error("Falta state.js: no se puede iniciar la subasta.");
    return;
  }

  const $ = (id) => document.getElementById(id);
  const els = {
    screens: document.querySelectorAll(".screen"),
    screenStart: $("screen-start"),
    screenSetup: $("screen-setup"),
    screenGame: $("screen-game"),
    screenResults: $("screen-results"),
    catalogCount: $("catalog-count"),
    charactersCount: $("characters-count"),
    btnPlay: $("btn-play"),
    btnContinue: $("btn-continue"),
    btnGallery: $("btn-gallery"),
    galleryModal: $("gallery-modal"),
    btnGalleryClose: $("btn-gallery-close"),
    galleryGrid: $("gallery-grid"),
    gallerySearch: $("gallery-search"),
    gallerySort: $("gallery-sort"),
    galleryGender: $("gallery-gender"),
    galleryOnlyAbilities: $("gallery-only-abilities"),
    galleryAnimeFilter: $("gallery-anime-filter"),
    galleryAnimeClear: $("gallery-anime-clear"),
    galleryCount: $("gallery-count"),
    gallerySelectAll: $("gallery-select-all"),
    gallerySelectNone: $("gallery-select-none"),
    galleryIncludeVisible: $("gallery-include-visible"),
    galleryExcludeVisible: $("gallery-exclude-visible"),
    galleryPoolName: $("gallery-pool-name"),
    gallerySavePool: $("gallery-save-pool"),
    galleryDeletePool: $("gallery-delete-pool"),
    galleryRenamePool: $("gallery-rename-pool"),
    gallerySavedPools: $("gallery-saved-pools"),
    btnExportData: $("btn-export-data"),
    btnImportData: $("btn-import-data"),
    importDataFile: $("import-data-file"),
    btnEditor: $("btn-editor"),
    btnEditorBack: $("btn-editor-back"),
    editorImg: $("editor-img"),
    editorName: $("editor-name"),
    editorAnime: $("editor-anime"),
    editorCurrent: $("editor-current"),
    editorProgress: $("editor-progress"),
    editorSkip: $("btn-editor-skip"),
    editorUndo: $("btn-editor-undo"),
    editorReset: $("btn-editor-reset"),
    editorPrev: $("btn-editor-prev"),
    editorNameInput: $("editor-name-input"),
    editorNameSave: $("btn-editor-name-save"),
    editorNameRestore: $("btn-editor-name-restore"),
    editorAbilitySearch: $("editor-ability-search"),
    editorAbilityResults: $("editor-ability-results"),
    editorListCount: $("editor-list-count"),
    editorBakedInfo: $("editor-baked-info"),
    editorAbilityEffect: $("editor-ability-effect"),
    editorAbilityLabel: $("editor-ability-label"),
    editorAbilityDesc: $("editor-ability-desc"),
    editorAbilityMana: $("editor-ability-mana"),
    editorAbilityTrigger: $("editor-ability-trigger"),
    editorAbilityLimit: $("editor-ability-limit"),
    editorAbilityExplain: $("editor-ability-explain"),
    editorAbilityParams: $("editor-ability-params"),
    editorAbilitySave: $("btn-editor-ability-save"),
    editorAbilityRemove: $("btn-editor-ability-remove"),
    editorAbilityCurrent: $("editor-ability-current"),
    galleryPanel: document.querySelector(".gallery-panel"),
    characterDetail: $("character-detail"),
    detailPanel: document.querySelector(".character-detail__panel"),
    detailImage: $("detail-image"),
    detailName: $("detail-name"),
    detailAnime: $("detail-anime"),
    detailFavorites: $("detail-favorites"),
    detailLinks: $("detail-links"),
    detailImages: $("detail-images"),
    detailInPool: $("detail-in-pool"),
    detailSave: $("detail-save"),
    detailClose: $("detail-close"),
    btnSetupBack: $("btn-setup-back"),
    playerInputs: [$("player-0"), $("player-1")],
    starterButtons: [$("starter-0"), $("starter-1"), $("starter-random")],
    starterNames: [$("starter-name-0"), $("starter-name-1")],
    btnStart: $("btn-start"),
    btnCompetitive: $("btn-competitive"),
    setupError: $("setup-error"),
    setupCopy: $("setup-copy"),
    setupFineprint: $("setup-fineprint"),
    starterField: document.querySelector(".starter-field"),
    configTheme: $("config-theme"),
    configEra: $("config-era"),
    configGender: $("config-gender"),
    configPool: $("config-pool"),
    configPoolEdit: $("config-pool-edit"),
    configCountLabel: $("config-count-label"),
    configCount: $("config-count"),
    configCatalog: $("config-catalog"),
    configMode: $("config-mode"),
    configOrder: $("config-order"),
    configClip: $("config-clip"),
    configMoney: $("config-money"),
    configMana: $("config-mana"),
    configAutoPass: $("config-autopass"),
    openingNumber: $("opening-number"),
    progressLabel: $("progress-label"),
    progressTrack: $("progress-track"),
    progressBar: $("progress-bar"),
    progressTotal: $("progress-total"),
    progressCaption: $("progress-caption"),
    btnQuit: $("btn-quit"),
    panels: [$("panel-0"), $("panel-1")],
    names: [$("name-0"), $("name-1")],
    itemCounts: [$("items-0"), $("items-1")],
    saldos: [$("saldo-0"), $("saldo-1")],
    pointsBlocks: [$("points-block-0"), $("points-block-1")],
    manaBlocks: [$("mana-block-0"), $("mana-block-1")],
    manaVals: [$("mana-0"), $("mana-1")],
    manaBlocks: [$("mana-block-0"), $("mana-block-1")],
    manaVals: [$("mana-0"), $("mana-1")],
    pointsVals: [$("points-0"), $("points-1")],
    abilitiesBlocks: [$("abilities-0"), $("abilities-1")],
    ownedStrips: [$("owned-0"), $("owned-1")],
    ownedMovedStrips: [$("owned-moved-0"), $("owned-moved-1")],
    bids: [$("bid-0"), $("bid-1")],
    blindInputs: [$("blind-0"), $("blind-1")],
    blindValues: [$("blind-value-0"), $("blind-value-1")],
    minus: [$("minus-0"), $("minus-1")],
    plus: [$("plus-0"), $("plus-1")],
    win: [$("win-0"), $("win-1")],
    winNotes: [$("win-note-0"), $("win-note-1")],
    dots: [$("dots-0"), $("dots-1")],
    stageBadgeText: $("stage-badge-text"),
    turnBadge: $("turn-badge"),
    video: $("openingVideo"),
    videoShell: document.querySelector(".video-shell"),
    characterImage: $("characterImage"),
    videoClickLayer: $("video-click-layer"),
    overlay: $("stage-overlay"),
    overlaySpinner: $("overlay-spinner"),
    overlayText: $("overlay-text"),
    overlayPlay: $("overlay-play"),
    overlaySkip: $("overlay-skip"),
    titleReveal: $("title-reveal"),
    openingTitle: $("opening-title"),
    openingSubtitle: $("opening-subtitle"),
    openingStars: $("opening-stars"),
    openingAbilityDesc: $("opening-ability-desc"),
    peekNext: $("peek-next"),
    detailAbility: $("detail-ability"),
    btnReplay: $("btn-replay"),
    btnFull: $("btn-full"),
    stageNote: $("stage-note"),
    btnPrev: $("btn-prev"),
    gameHint: $("game-hint"),
    btnReveal: $("btn-reveal"),
    btnClear: $("btn-clear"),
    btnUnsold: $("btn-unsold"),
    btnHistory: $("btn-history"),
    btnNext: $("btn-next"),
    btnNextLabel: $("btn-next-label"),
    resultsNames: [$("results-name-0"), $("results-name-1")],
    resultsSaldos: [$("results-saldo-0"), $("results-saldo-1")],
    resultsPoints: [$("results-points-0"), $("results-points-1")],
    resultsManas: [$("results-mana-0"), $("results-mana-1")],
    resultsAbilities: [$("results-abilities-0"), $("results-abilities-1")],
    abilityAnim: $("ability-anim"),
    abilityAnimFace: $("ability-anim-face"),
    abilityAnimText: $("ability-anim-text"),
    resultsItems: [$("results-items-0"), $("results-items-1")],
    resultsNote: $("results-note"),
    resultsLead: $("results-lead"),
    resultsTop: $("results-top"),
    unsoldNote: $("unsold-note"),
    resultsHistory: $("results-history"),
    resultsHistoryLog: $("results-history-log"),
    btnRematch: $("btn-rematch"),
    btnResultsMenu: $("btn-results-menu"),
    btnResultsStart: $("btn-results-start"),
    btnFinalPoints: $("btn-final-points"),
    btnPassTurn: $("btn-pass-turn"),
    btnPassTurnResults: [$("btn-pass-turn-results-0"), $("btn-pass-turn-results-1")],
    btnPassTurns: [$("btn-pass-turn-0"), $("btn-pass-turn-1")],
    turnBanner: $("turn-banner"),
    historyModal: $("history-modal"),
    historyClose: $("history-close"),
    historyNames: [$("history-name-0"), $("history-name-1")],
    historyItems: [$("history-items-0"), $("history-items-1")],
    historyLog: $("history-log"),
    historyTargetHint: $("history-target-hint"),
    historyTargetText: $("history-target-text"),
    historyTargetCancel: $("history-target-cancel"),
    toast: $("toast"),
  };

  const ui = {
    game: null,
    starter: 0,
    screen: "start",
    revealed: new Set(),
    biddingOpen: false,
    mode: "clip",
    clipStart: 0,
    clipEnd: 0,
    clipEnded: false,
    clipStarts: new Map(),
    clipTimer: null,
    retryTimer: null,
    retryCount: 0,
    loadTimer: null,
    playTimer: null,
    playStarted: false,
    loadToken: 0,
    awaitingLoad: false,
    autoplayOnLoad: false,
    videoError: false,
    current: null,
    toastTimer: null,
    names: ["", ""],
    count: S.OPENINGS_PER_GAME,
    catalogLimit: 400,
    catalogAll: false,
    gameMode: "spoken",
    startOrder: "alternate",
    theme: "openings",
    gender: "all",
    era: "all",
    animeFilter: "",
    gallerySearch: "",
    gallerySort: "top",
    galleryVisibleIds: [],
    clipMode: "drop",
    preloadVideo: null,
    preloadSrc: "",
    startingMoney: S.STARTING_MONEY,
    fixedPoolActive: false,
    historyLog: [],
    pendingAbilities: [[], []],
    turnActive: null,
    turnPassed: [false, false],
    turnRound: -1,
    activeInfinite: [false, false],
    activeDouble: [false, false],
    peekNext: [false, false],
    ulquiorraPeek: [null, null],
    negateArmed: [false, false],
    invoked: [[], []],
    bonusNext: [0, 0],
    bonusNextLabel: ["", ""],
    abilitySnapshots: [],
    discountNext: [false, false],
    refundNext: [0, 0],
    silenced: [false, false],
    manualCostPlus: [0, 0],
    nextPurchaseStarPenalty: [0, 0],
    zonaPending: [false, false],
    perfectCopyArmed: [false, false],
    perfectCopyQueue: [null, null],

    protectedIds: [[], []],
    targeting: null,
    autoPass: true,
  };

  const money = (value) => `${value} €`;
  const playerName = (pid) => ui.game.players[pid].name;
  const clipNote = () => (ui.clipMode === "random" ? "10 s Random." : "10 s Drop.");
  const abilitiesActive = () => ui.gameMode === "abilities" && ui.theme === "characters";
  const characterIndexById = new Map(characterCatalog.map((character, index) => [String(character.id), index]));
  // Editor overrides (localStorage): custom base stars + custom abilities.
  const CUSTOM_STARS_KEY = "openingAuctionCustomStarsV1";
  const CUSTOM_ABILITIES_KEY = "openingAuctionCustomAbilitiesV1";
  const CUSTOM_NAMES_KEY = "openingAuctionCustomNamesV1";
  function loadJsonMap(key) {
    try {
      const parsed = JSON.parse(localStorage.getItem(key) || "{}");
      return parsed && typeof parsed === "object" && !Array.isArray(parsed) ? parsed : {};
    } catch { return {}; }
  }
  function saveJsonMap(key, map) {
    // Datos del editor: autosave en este navegador; el horneado en el archivo es la copia portable.
    try { localStorage.setItem(key, JSON.stringify(map)); return true; } catch { return false; }
  }
  const bakedEditorData = (() => { try { return JSON.parse(JSON.stringify(window.BAKED_EDITOR_DATA || {})); } catch { return {}; } })();
  function seedCustomMap(bakedSection, key) {
    const fromBaked = bakedSection && typeof bakedSection === "object" && !Array.isArray(bakedSection) ? bakedSection : {};
    return { ...fromBaked, ...loadJsonMap(key) }; // la sesión de este navegador manda sobre lo horneado
  }
  const customStars = seedCustomMap(bakedEditorData.stars, CUSTOM_STARS_KEY);
  const customAbilities = seedCustomMap(bakedEditorData.abilities, CUSTOM_ABILITIES_KEY);
  const customNames = seedCustomMap(bakedEditorData.names, CUSTOM_NAMES_KEY);
  const stockNames = new Map(characterCatalog.map((ch) => [String(ch.id), ch.name || ""]));
  const validCustomName = (value) => {
    if (typeof value !== "string") return null;
    const text = value.trim().slice(0, 60);
    return text ? text : null;
  };
  function applyCustomNames() {
    characterCatalog.forEach((ch) => { ch.name = stockNames.get(String(ch.id)) || ch.name || ""; });
    Object.entries(customNames).forEach(([id, value]) => {
      const name = validCustomName(value);
      const idx = characterIndexById.get(id);
      if (name && idx !== undefined) characterCatalog[idx].name = name;
    });
  }
  applyCustomNames();
  const validStars = (value) => (Number.isInteger(value) && value >= 1 && value <= 5 ? value : null);
  function baseStarsForIndex(index) {
    const character = characterCatalog[index];
    const custom = character ? validStars(customStars[String(character.id)]) : null;
    return custom !== null ? custom : S.starsForIndex(index);
  }
  const effectInfo = (effect) => (window.EFFECT_INFO || {})[effect] || null;
  function clampParamValue(def, min, max, value) {
    const n = value === null || value === undefined ? NaN : Number(value);
    const base = Number.isFinite(n) ? Math.floor(n) : def;
    return Math.max(min, Math.min(max, base));
  }
  function resolveAbilityParams(effect, stockParams, customParams) {
    const info = effectInfo(effect);
    const out = {};
    (info && info.params ? info.params : []).forEach(([key, , def, min, max]) => {
      out[key] = clampParamValue(def, min, max, stockParams && stockParams[key]);
      out[key] = clampParamValue(out[key], min, max, customParams && customParams[key]);
    });
    return out;
  }
  function paramDefault(effect, key, fallback) {
    const info = effectInfo(effect);
    const found = info && info.params ? info.params.find((p) => p[0] === key) : null;
    return found ? found[2] : fallback;
  }
  const paramOf = (ability, key) => {
    if (!ability) return undefined;
    if (ability.params && Number.isFinite(Number(ability.params[key]))) return Number(ability.params[key]);
    return paramDefault(ability.effect, key, undefined);
  };
  const paramForEntry = (entry, key) => paramOf(abilityFor(entry), key);
  const paramForId = (id, effect, key) => {
    const ability = abilityFor({ id });
    if (ability && ability.effect === effect) { const v = paramOf(ability, key); if (v !== undefined) return v; }
    return paramDefault(effect, key, undefined);
  };
  function renderDescTemplate(template, params) {
    // Segments like <euros>...</euros> only render when that param is > 0.
    return String(template || "")
      .replace(/<(\w+)=0>([\s\S]*?)<\/\1=0>/g, (m, key, inner) => (params && Number(params[key]) === 0 ? inner : ""))
      .replace(/<(\w+)>([\s\S]*?)<\/\1>/g, (m, key, inner) => (params && Number(params[key]) > 0 ? inner : ""))
      .replace(/\{(\w+)\}/g, (m, key) => (params && params[key] !== undefined ? params[key] : m));
  }
  function targetingParam(key, fallback) {
    if (!ui.targeting) return fallback;
    if (ui.targeting.params && Number.isFinite(Number(ui.targeting.params[key]))) return Number(ui.targeting.params[key]);
    const v = paramDefault(ui.targeting.effect, key, undefined);
    return v === undefined ? fallback : v;
  }
  function doubleMultFor(pid) {
    if (!ui.game) return paramDefault("double-points-next", "mult", 2);
    const found = [0, 1].flatMap((ownerPid) => S.itemsFor(ui.game, ownerPid)).find(({ opening }) => hasEffect(opening, "double-points-next"));
    return found ? (paramForEntry(found.opening, "mult") ?? paramDefault("double-points-next", "mult", 2)) : paramDefault("double-points-next", "mult", 2);
  }
  const TRIGGER_LABELS = { onBuy: "Al comprar", onInvoke: "Al invocarlo", onBuyOrInvoke: "Al comprar o invocarlo", onRoundEnd: "Fin de puja", duringBid: "Durante una puja", endOfGame: "Final de partida", onTurnEnd: "Fin de turno", manual: "Cuando quieras", passive: "Pasiva" };
  const kwText = (ability) => {
    if (!ability) return "";
    const parts = [TRIGGER_LABELS[ability.trigger], ability.limit === "oncePerGame" ? "1×/partida" : ability.limit === "oncePerRound" ? "1×/ronda" : null, ability.ignoresProtection ? "Ignora protección" : null].filter(Boolean);
    return parts.length ? " [" + parts.join(" · ") + "]" : "";
  };
  const hasUsedOnce = (result, effect) => Boolean(result && result["once_" + effect]);
  const markUsedOnce = (result, effect) => { if (result) result["once_" + effect] = true; };
  const hasUsedRound = (result, effect, round) => Boolean(result && result["round_" + effect] === round);
  const markUsedRound = (result, effect, round) => { if (result) result["round_" + effect] = round; };
  const abilityFor = (entry) => {
    if (!entry) return null;
    const custom = customAbilities[String(entry.id)];
    const stock = window.ABILITIES ? window.ABILITIES[String(entry.id)] || null : null;
    const base = custom && typeof custom.effect === "string" && custom.effect ? custom : stock;
    if (!base) return null;
    const ability = { ...base, params: resolveAbilityParams(base.effect, stock && stock.params, custom && custom.params) };
    const info = effectInfo(base.effect);
    // Plantillas con nombre de compañero: {partner} se resuelve desde partnerId.
    const descParams = { ...ability.params };
    if (descParams.partnerId !== undefined) {
      const partner = characterCatalog.find((c) => String(c.id) === String(descParams.partnerId));
      if (partner) descParams.partner = partner.name;
    }
    if (custom && custom.desc) ability.desc = renderDescTemplate(custom.desc, descParams);
    else if (info && info.desc) ability.desc = renderDescTemplate(info.desc, descParams);
    const manaValue = ability.mana === undefined || ability.mana === null ? null : Math.max(0, Math.floor(Number(ability.mana)) || 0);
    ability.desc = (ability.desc || "") + (manaValue === null ? " (Sin coste de maná)" : ` (Cuesta ${manaValue} ◆)`);
    const kwDef = (window.KEYWORD_DEFAULTS || {})[base.effect] || {};
    ability.trigger = base.trigger || kwDef.trigger || (MANUAL_EFFECTS.has(base.effect) ? "manual" : PASSIVE_EFFECTS.has(base.effect) ? "passive" : "onBuy");
    ability.limit = base.limit || kwDef.limit || "unlimited";
    ability.ignoresProtection = Boolean(base.ignoresProtection || kwDef.ignoresProtection);
    return ability;
  };
  const isUnlimited = (pid) => abilitiesActive() && Boolean(ui.activeInfinite[pid]);
  const hasEffect = (entry, effect) => { const ability = abilityFor(entry); return Boolean(ability && ability.effect === effect); };
  const isImmortal = (entry, result) => hasEffect(entry, "immortal") || Boolean(result && result.copiedPassive === "immortal");
  const isUntargetable = (entry, result) => hasEffect(entry, "untargetable") || Boolean(result && result.copiedPassive === "untargetable");
  const isProtectedCard = (owner, entry, result) => Boolean(result && result.protected)
    || ((owner === 0 || owner === 1) && Array.isArray(ui.protectedIds[owner]) && ui.protectedIds[owner].includes(String(entry && entry.id)));
  // Escudo/protección absorben el siguiente efecto dirigido a su portador: la
  // protección no se gasta, el escudo sí, y el portador recibe su bono gain★.
  const absorbsDirected = (owner, entry, result) => Boolean(result) && (Boolean(result.shield) || isProtectedCard(owner, entry, result));
  // Yellow-slot cards: invoked, Makima-stolen or moved between teams.
  // They render below the team slots, unlimited, and occupy no normal slot.
  const isMovedResult = (result) => Boolean(result && (result.invoked || result.stolenMakima || result.movedFrom !== undefined));
  // Change a card's team without moving its money: the original buyer pays.
  function moveCardResult(result, toPid) {
    if (!result) return;
    if (result.paidBy === undefined && (result.winner === 0 || result.winner === 1)) result.paidBy = result.winner;
    result.winner = toPid;
  }
  // Opponent steals or forcibly moves a card away: old owner permanently loses
  // one normal team slot (slotLoss, shown/logged when it happens).
  function recordSlotLoss(victimPid, beneficiaryPid, opening, round, label) {
    if (!ui.game || (victimPid !== 0 && victimPid !== 1)) return;
    if (!Array.isArray(ui.game.slotLoss)) ui.game.slotLoss = [0, 0];
    ui.game.slotLoss[victimPid] = Math.max(0, Number(ui.game.slotLoss[victimPid] || 0) + 1);
    logHistory({
      type: "slot-loss", pid: victimPid, targetPid: beneficiaryPid,
      name: (opening && (opening.name || opening.title)) || "", anime: (opening && opening.anime) || "",
      round, label: label || "", amount: 1,
    });
  }
  function displayImage(opening, result) {
    const ability = abilityFor(opening);
    if (!ability || !ability.altImage || !result) return opening.image || "";
    if (String(opening.id) === ID.mai && result.bunnyForm) return ability.altImage;
    if (String(opening.id) === ID.goku && ui.game) {
      const ssjOwner = result && result.winner !== null && result.winner !== undefined ? result.winner : null;
      if (ui.game.results.some((entry) => entry.destroyed && (ssjOwner === null || entry.destroyedOwner === ssjOwner))) return ability.altImage;
    }
    return opening.image || "";
  }
  const rivalEvenRestricted = (pid) => abilitiesActive() && collectionIds(1 - pid).has(ID.itachi);
  function evenBidFor(pid, value, saldo) {
    const minBid = paramForId(ID.itachi, "rival-even-bids", "minBid") || 2;
    const cap = Math.floor(Math.max(0, saldo) / 2) * 2;
    let result = Math.max(minBid, Number(value) || 0);
    if (result % 2) result += 1;
    return Math.min(result, cap);
  }

  function starsForOpening(entry) {
    if (!entry) return 1;
    const index = characterIndexById.get(String(entry.id));
    return index === undefined ? 1 : baseStarsForIndex(index);
  }

  const ID = {
    sakura: "mal-145", mihawk: "mal-2064", komugi: "mal-14313",
    aki: "137081", megumi: "126635", sanji: "305", naruto: "17", zoro: "62", meruem: "23277", nanami: "133704",
    chrollo: "58", kurapika: "28", goku: "246", kazuma: "89364", chika: "121103",
    zenitsu: "129131", ai: "172759", ayanokouji: "123212", mikey: "145341",
    kakashi: "85", denji: "130102", pochita: "170266", mob: "89616", kaguya: "120649", miyuki: "121101",
    pain: "3180", doflamingo: "2754", jinwoo: "mal-174185", wiz: "mal-123868", buggy: "mal-725", cid: "136837", mai: "127222",
    itachi: "14", maomao: "126824", subaru: "88573", kenpachi: "909", hisoka: "31", usopp: "724",
    alluka: "mal-52425", hiro: "mal-155678", zeroTwo: "124381", ichigo: "124382", quints: ["mal-161470", "126372", "126373", "126374", "126375"], fuutarou: "mal-159332",
  };
  // Sanji is worth 5★ base before women adjustments (see effectiveStars),
  // unless the editor stored a custom base value for him.
  function baseStars(entry) {
    const custom = validStars(customStars[String(entry.id)]);
    if (custom !== null) return custom;
    if (String(entry.id) === ID.sanji) return 5;
    if (String(entry.id) === "309") return 2;
    return starsForOpening(entry);
  }

  function collectionEntries(pid) {
    if (!ui.game) return [];
    const won = S.itemsFor(ui.game, pid);
    const invoked = (ui.invoked[pid] || []).map((opening) => ({ opening, result: { price: 0, unsold: false, invoked: true, destroyed: Boolean(opening.destroyed), destroyedOwner: opening.destroyed ? pid : undefined, bonusPoints: Number(opening.bonusPoints || 0), stars: Number.isInteger(opening.stars) ? opening.stars : (Number.isInteger(opening.hp) ? opening.hp : undefined), starDelta: Number(opening.starDelta || 0), shield: Boolean(opening.shield), taunt: Boolean(opening.taunt), poisoned: Boolean(opening.poisoned), burnTurns: Number(opening.burnTurns || 0) }, index: -1 }));
    return won.concat(invoked);
  }

  function collectionIds(pid) {
    return new Set(collectionEntries(pid).filter(({ result }) => !result.destroyed).map(({ opening }) => String(opening.id)));
  }

  // Destroyed cards stay visible (crossed out) in collection/results, worth 0 pts.
  function destroyedEntries(pid) {
    if (!ui.game) return [];
    return ui.game.openings
      .map((opening, index) => ({ opening, result: ui.game.results[index], index }))
      .filter(({ result }) => result && result.destroyed && result.destroyedOwner === pid);
  }

  function womenCount(entries) {
    return entries.filter(({ opening }) => opening.gender === "Female").length;
  }

  // Stars ARE the score now (no life): result.stars is frozen at win with the
  // intrinsic value; result.starDelta holds instant permanent adjustments.
  // Sanji is the exception: recomputed from the women balance on every team
  // change (minimum from param), plus his starDelta. Point bonuses from the
  // old scoring now grant stars at their trigger moment (see grants below).
  function isSanjiCard(entry, result) {
    return String(entry.id) === ID.sanji || Boolean(result && result.copiedPassive === "dynamic-stars-sanji");
  }
  function sanjiCopiedParam(result, key, fallback) {
    if (result && result.copiedParams && Number.isFinite(Number(result.copiedParams[key]))) return Number(result.copiedParams[key]);
    return paramForId(ID.sanji, "dynamic-stars-sanji", key) ?? fallback;
  }
  function sanjiFormula(pid, result) {
    const minStars = sanjiCopiedParam(result, "minStars", 1);
    const base = sanjiCopiedParam(result, "baseStars", 5) || 5;
    const perAlly = sanjiCopiedParam(result, "perAllyWoman", 1) || 0;
    const perRival = sanjiCopiedParam(result, "perRivalWoman", 1) || 0;
    return Math.max(minStars || 1, base + perAlly * womenCount(collectionEntries(pid)) - perRival * womenCount(collectionEntries(1 - pid)));
  }
  // Intrinsic star value frozen when the card is won (combo/kaguya,
  // conditional multipliers, Chrollo +1, double-next). Point bonuses are
  // no longer added here: they grant stars at their trigger moment.
  function winStarsValue(entry, pid, result) {
    const id = String(entry.id);
    const hasPid = pid === 0 || pid === 1;
    const own = hasPid ? collectionIds(pid) : new Set();
    const rivalOwn = hasPid ? collectionIds(1 - pid) : new Set();
    let stars = baseStars(entry);
    let mult = result && result.doublePoints ? (Number(result.doubleMult) || paramDefault("double-points-next", "mult", 2)) : 1;
    if (isSanjiCard(entry, result) && hasPid) stars = sanjiFormula(pid, result);
    if ((id === ID.aki || id === ID.megumi) && hasEffect(entry, "combo-five") && own.has(ID.aki) && own.has(ID.megumi)) stars += paramForId(id, "combo-five", "bonus") ?? 3;
    const coinResult = result || (ui.game && Array.isArray(ui.game.results) ? ui.game.results[ui.game.index] : null);
    if (id === "909" && coinResult && coinResult.kenpachiCoinHeads) stars = 5;
    if (id === ID.naruto && own.has(ID.sakura)) mult *= paramForId(ID.naruto, "conditional-double-sakura", "mult") || 2;
    if (id === ID.meruem && own.has(ID.komugi)) mult *= paramForId(ID.meruem, "conditional-triple-komugi", "mult") || 3;
    if (id === ID.zoro && rivalOwn.has(ID.mihawk)) mult *= paramForId(ID.zoro, "conditional-double-mihawk", "mult") || 2;
    if (id === ID.kurapika && rivalOwn.has(ID.chrollo)) mult *= paramForId(ID.kurapika, "conditional-double-chrollo", "mult") || 2;
    let plus = 0;
    if (id === ID.chrollo && !rivalOwn.has(ID.kurapika)) plus += paramForId(ID.chrollo, "conditional-plus1-no-kurapika", "points") ?? 1;
    if (result && result.copiedPassive) {
      const copiedParam = (key, fallback) => {
        if (result.copiedParams && Number.isFinite(Number(result.copiedParams[key]))) return Number(result.copiedParams[key]);
        return paramDefault(result.copiedPassive, key, fallback);
      };
      switch (result.copiedPassive) {
        case "conditional-double-sakura": if (own.has(ID.sakura)) mult *= copiedParam("mult", 2); break;
        case "conditional-double-mihawk": if (rivalOwn.has(ID.mihawk)) mult *= copiedParam("mult", 2); break;
        case "conditional-triple-komugi": if (own.has(ID.komugi)) mult *= copiedParam("mult", 3); break;
        case "conditional-plus1-no-kurapika": if (!rivalOwn.has(ID.kurapika)) plus += copiedParam("points", 1); break;
        case "conditional-double-chrollo": if (rivalOwn.has(ID.chrollo)) mult *= copiedParam("mult", 2); break;
        case "combo-five": if (own.has(ID.aki) && own.has(ID.megumi)) stars += copiedParam("bonus", 3); break;
        case "kaguya-five-stars": if (own.has(ID.kaguya) || rivalOwn.has(ID.kaguya)) stars = copiedParam("stars", 5); break;
      }
    }
    return Math.max(0, Math.round(stars * mult + plus));
  }
  function ensureCardStars(entry, pid, result) {
    if (!result || Number.isInteger(result.stars)) return result;
    result.stars = Number.isInteger(result.hp) ? result.hp : winStarsValue(entry, pid, result);
    delete result.hp;
    return result;
  }
  // Live bonuses kept for copied passives (Kakashi): zenitsu/ai/mikey/leftover
  // were already live in the old scoring; saiyan/chika copies never existed.
  function copiedLiveBonus(entry, pid, result) {
    if (!result || !result.copiedPassive || !ui.game) return 0;
    const copiedParam = (key, fallback) => {
      if (result.copiedParams && Number.isFinite(Number(result.copiedParams[key]))) return Number(result.copiedParams[key]);
      return paramDefault(result.copiedPassive, key, fallback);
    };
    switch (result.copiedPassive) {
      case "zenitsu-bonus": {
        const rivalMax = S.itemsFor(ui.game, 1 - pid).reduce((max, item) => Math.max(max, Number(item.result.price || 0)), 0);
        return rivalMax > Number(result.price || 0) ? copiedParam("points", 5) : 0;
      }
      case "ai-per-incorporation": return copiedParam("perCard", 1) * Math.max(0, collectionIds(pid).size - 1);
      case "mikey-vengeance": return Math.min(copiedParam("maxBonus", 3), copiedParam("perDestroyed", 1) * ui.game.results.filter((entry2) => entry2.destroyed).length);
      case "leftover-to-points": return 0; // final de partida: se suma en pointsForPlayer
      default: return 0;
    }
  }
  function cardStars(entry, pid, result) {
    if (!result) return winStarsValue(entry, pid, null);
    ensureCardStars(entry, pid, result);
    if (result.destroyed) return Math.max(0, result.stars);
    const legacy = Number(result.bonusPoints || 0);
    if (isSanjiCard(entry, result) && (pid === 0 || pid === 1)) {
      return Math.max(0, sanjiFormula(pid, result) + (result.starDelta || 0) + legacy);
    }
    let value = result.stars + (result.starDelta || 0) + legacy + copiedLiveBonus(entry, pid, result);
    if (hasEffect(entry, "kaguya-five-stars") && (pid === 0 || pid === 1) && (collectionIds(0).has(ID.kaguya) || collectionIds(1).has(ID.kaguya))) {
      const five = paramForId(ID.miyuki, "kaguya-five-stars", "stars") || 5;
      value = Math.max(value, five + (result.starDelta || 0) + legacy);
    }
    return Math.max(0, value + dynamicPassiveStars(entry, pid, result));
  }
  function asukaEffectPoints(entry, result) {
    if (result && result.copiedPassive === "asuka-rich") {
      return result.copiedParams && result.copiedParams.points !== undefined ? Number(result.copiedParams.points) : 12;
    }
    return paramForEntry(entry, "points") ?? 12;
  }
  function characterAnime(entry) {
    const index = entry ? characterIndexById.get(String(entry.id)) : undefined;
    return String((entry && entry.anime) || (index !== undefined ? (characterCatalog[index] || {}).anime : "") || "");
  }
  // Dynamic passives recompute on every query: they never touch result.stars.
  let titanScanning = false;
  function dynamicPassiveStars(entry, pid, result) {
    let bonus = 0;
    const asukaEffect = hasEffect(entry, "asuka-rich") || Boolean(result && result.copiedPassive === "asuka-rich");
    if (asukaEffect && (pid === 0 || pid === 1) && ui.game) {
      // Vive y su precio es estrictamente el mayor de las cartas vivas (sin empates).
      const price = Number(result && result.price || 0);
      const strictly = [0, 1].every((owner) => S.itemsFor(ui.game, owner)
        .filter(({ result: r }) => !r.destroyed)
        .every(({ opening, result: r }) => String(opening.id) === String(entry.id) || Number(r.price || 0) < price));
      if (strictly) bonus += asukaEffectPoints(entry, result);
    }
    if (hasEffect(entry, "ally-stars-bonus") && (pid === 0 || pid === 1)) {
      const partnerId = paramForEntry(entry, "partnerId");
      if (partnerId !== undefined && collectionIds(pid).has(String(partnerId))) bonus += paramForEntry(entry, "bonus") ?? 5;
    }
    if (hasEffect(entry, "titan-curiosity") && !titanScanning) {
      const threshold = paramForEntry(entry, "thresholdStars") ?? 10;
      const extra = paramForEntry(entry, "bonus") ?? 5;
      titanScanning = true; // corta la recursión Hange -> Hange
      try {
        const any = [0, 1].some((owner) => collectionEntries(owner).some(({ opening, result }) => !result.destroyed && cardStars(opening, owner, { ...result }) > threshold));
        if (any) bonus += extra;
      } finally { titanScanning = false; }
    }
    if (hasEffect(entry, "precision-shot")) {
      const anime = characterAnime(entry);
      if (anime) {
        const per = paramForEntry(entry, "bonusPer") ?? 3;
        const count = [0, 1].reduce((total, owner) => total + collectionEntries(owner).filter(({ opening, result }) => !result.destroyed && characterAnime(opening) === anime).length, 0);
        bonus += per * count;
      }
    }
    return bonus;
  }
  const isMarcoCard = (entry) => {
    const marcoAbility = abilityFor(entry);
    return Boolean(marcoAbility && marcoAbility.effect === "marco-heal");
  };
  function addCardStars(entry, pid, result, delta) {
    if (!result || !delta) return;
    if (delta < 0 && isMarcoCard(entry)) return; // Marco nunca pierde estrellas
    ensureCardStars(entry, pid, result);
    if (isSanjiCard(entry, result)) result.starDelta = (result.starDelta || 0) + delta;
    else result.stars += delta;
  }
  // Absorbe un golpe dirigido con escudo o protección. Devuelve true si absorbió.
  function absorbDirectedHit(owner, entry, result, gainOverride) {
    if (!absorbsDirected(owner, entry, result)) return false;
    const protectedNow = isProtectedCard(owner, entry, result);
    const shieldBroke = Boolean(result.shield && !protectedNow);
    if (shieldBroke) result.shield = false;
    const gain = gainOverride !== undefined ? gainOverride : (paramForEntry(entry, "gain") ?? (abilityFor(entry) && abilityFor(entry).effect === "kamusari" ? 0 : 2));
    addCardStars(entry, owner, result, gain);
    if (ui.game) logHistory({ type: protectedNow ? "protected-shield" : (gain > 0 ? "guts-shield" : "shanks-shield"), pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round: ui.game.index + 1, amount: gain });
    const stateName = protectedNow ? "protección" : "escudo";
    showToast(gain > 0 ? `🛡️ La ${stateName} de «${entry.name || entry.title || ""}» absorbe el golpe: gana ${gain} estrella(s).` : `🛡️ La ${stateName} de «${entry.name || entry.title || ""}» absorbe el golpe.`);
    if (shieldBroke) triggerShieldBurst(owner, entry, { entry, pid: owner, result });
    return true;
  }
  // Misma absorción para una invocada (escudo en la entrada, protección en protectedIds).
  function absorbInvokedHit(owner, idx) {
    const entry = (ui.invoked[owner] || [])[idx];
    if (!entry || entry.destroyed) return false;
    const protectedNow = ui.protectedIds[owner].includes(String(entry.id));
    if (!protectedNow && !entry.shield) return false;
    const shieldBroke = Boolean(entry.shield && !protectedNow);
    if (shieldBroke) ui.invoked[owner][idx] = { ...entry, shield: false };
    const gain = paramForEntry(entry, "gain") ?? (abilityFor(entry) && abilityFor(entry).effect === "kamusari" ? 0 : 2);
    if (gain) {
      const current = ui.invoked[owner][idx];
      const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(current.bonusPoints || 0), stars: Number.isInteger(current.stars) ? current.stars : undefined, starDelta: Number(current.starDelta || 0) };
      if (isSanjiCard(entry, pseudo)) ui.invoked[owner][idx] = { ...current, starDelta: Number(current.starDelta || 0) + gain };
      else ui.invoked[owner][idx] = { ...current, stars: (Number.isInteger(current.stars) ? current.stars : winStarsValue(entry, owner, pseudo)) + gain };
      delete ui.invoked[owner][idx].hp;
    }
    if (ui.game) logHistory({ type: protectedNow ? "protected-shield" : (gain > 0 ? "guts-shield" : "shanks-shield"), pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round: ui.game.index + 1, amount: gain });
    const stateName = protectedNow ? "protección" : "escudo";
    showToast(gain > 0 ? `🛡️ La ${stateName} de «${entry.name || entry.title || ""}» absorbe el golpe: gana ${gain} estrella(s).` : `🛡️ La ${stateName} de «${entry.name || entry.title || ""}» absorbe el golpe.`);
    if (shieldBroke) triggerShieldBurst(owner, entry, null);
    return true;
  }
  // Suma estrellas a una invocada (mismo formato stars/starDelta que el resto de efectos).
  function addInvokedStars(owner, idx, delta) {
    const entry = (ui.invoked[owner] || [])[idx];
    if (!entry || entry.destroyed || !delta) return;
    const pseudo = invokedCardPseudo(entry);
    if (isSanjiCard(entry, pseudo)) ui.invoked[owner][idx] = { ...entry, starDelta: Number(entry.starDelta || 0) + delta };
    else ui.invoked[owner][idx] = { ...entry, stars: (Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo)) + delta };
    delete ui.invoked[owner][idx].hp;
  }
  // Daño de estrellas a una invocada con las mismas reglas que damageCardStars.
  function damageInvokedStars(owner, idx, amount) {
    if (!ui.game || !amount) return false;
    const first = (ui.invoked[owner] || [])[idx];
    if (!first || first.destroyed) return false;
    if (amount > 0 && isMarcoCard(first)) return false;
    if (amount > 0) {
      if (absorbInvokedHit(owner, idx)) return false;
      const currentEntry = ui.invoked[owner][idx];
      if (!currentEntry || currentEntry.destroyed) return false;
      if (isImmortal(currentEntry)) {
        const nowPseudo = invokedCardPseudo(currentEntry);
        const nowStars = cardStars(currentEntry, owner, nowPseudo);
        if (nowStars > 1) {
          const dec = Math.min(amount, nowStars - 1);
          if (isSanjiCard(currentEntry, nowPseudo)) ui.invoked[owner][idx] = { ...currentEntry, starDelta: Number(currentEntry.starDelta || 0) - dec };
          else {
            const base = Number.isInteger(nowPseudo.stars) ? nowPseudo.stars : winStarsValue(currentEntry, owner, nowPseudo);
            ui.invoked[owner][idx] = { ...currentEntry, stars: base - dec };
          }
          delete ui.invoked[owner][idx].hp;
        }
        return false;
      }
    }
    const currentEntry = ui.invoked[owner][idx];
    if (!currentEntry || currentEntry.destroyed) return false;
    const pseudo = invokedCardPseudo(currentEntry);
    const starsNow = cardStars(currentEntry, owner, pseudo);
    if (starsNow - amount <= 0) return destroyInvokedAt(owner, idx, starsNow);
    if (isSanjiCard(currentEntry, pseudo)) ui.invoked[owner][idx] = { ...currentEntry, starDelta: Number(currentEntry.starDelta || 0) - amount };
    else {
      const base = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(currentEntry, owner, pseudo);
      ui.invoked[owner][idx] = { ...currentEntry, stars: base - amount };
    }
    delete ui.invoked[owner][idx].hp;
    return false;
  }
  // Byakuya (shield-burst): al perder el escudo estando viva, daña a un enemigo al azar.
  function triggerShieldBurst(owner, sourceEntry, sourceRef) {
    if (!ui.game || !sourceEntry || !hasEffect(sourceEntry, "shield-burst")) return;
    const targets = livingEnemyTargets(owner, true, true);
    if (!targets.length) return;
    const pick = targets[Math.floor(Math.random() * targets.length)];
    const dmg = paramForEntry(sourceEntry, "damage") ?? 4;
    const srcName = sourceEntry.name || sourceEntry.title || "";
    const targetName = pick.opening.name || pick.opening.title || "";
    let destroyed = false;
    if (pick.kind === "slot") destroyed = damageCardStars(pick.opening, pick.owner, pick.result, dmg, false, sourceRef || null);
    else destroyed = damageInvokedStars(pick.owner, pick.invokedIndex, dmg);
    logHistory({ type: "shield-burst", pid: owner, targetPid: pick.owner, name: srcName, anime: sourceEntry.anime || "", secondName: targetName, round: ui.game.index + 1, label: (abilityFor(sourceEntry) || {}).label || "", amount: dmg, destroyed: Boolean(destroyed) });
    showToast(`🛡️💥 ${(abilityFor(sourceEntry) || {}).label || ""}: «${srcName}» pierde el escudo e inflige ${dmg}★ a «${targetName}».`);
  }
  // Returns the count destroyed/cleared: rival invoked + rival cards moved to
  // their invoked strip (quint/panda/enter/chopper live in results with
  // winner=rival, movedFrom=rival). Stolen/moved-from-rival-other cards stay.
  function sukunaPurgeOthers(pid) {
    if (!ui.invoked) return 0;
    if (anyaAlive()) return 0; // Anya: nadie muere, las invocaciones se quedan
    const rival = pid === 1 ? 0 : 1;
    const countInvoked = (ui.invoked[rival] || []).length;
    ui.invoked[rival] = [];
    let count = countInvoked;
    if (ui.game && Array.isArray(ui.game.results)) {
      for (let i = 0; i < ui.game.results.length; i += 1) {
        const res = ui.game.results[i];
        if (res && !res.destroyed && res.winner === rival && res.movedFrom === rival) {
          if (clearWonResult(res)) count += 1;
        }
      }
    }
    if (count) logHistory({ type: "sukuna-purge", pid, round: ui.game ? ui.game.index + 1 : 0, count });
    if (ui.game) refreshQuintWin();
    return count;
  }
  function grantPuckRegen(pid) {
    if (!abilitiesActive() || !ui.game || !Array.isArray(ui.game.mana)) return;
    const puckItem = S.itemsFor(ui.game, pid).find(({ opening, result }) => !result.destroyed && abilityFor(opening) && abilityFor(opening).effect === "mana-regen-turn");
    const puckInvoked = puckItem ? null : (ui.invoked[pid] || []).find((c) => { const ab = abilityFor(c); return !c.destroyed && ab && ab.effect === "mana-regen-turn"; });
    if (!puckItem && !puckInvoked) return;
    const holder = puckItem ? puckItem.result : puckInvoked;
    const token = ui.turnRound + ":" + pid + ":" + ui.screen;
    if (holder.puckRegenTurn === token) return;
    holder.puckRegenTurn = token;
    const gain = paramForEntry(puckItem ? puckItem.opening : puckInvoked, "amount") ?? 1;
    const before = Number(ui.game.mana[pid] || 0);
    // Recarga siempre al máximo (no solo +1): Miko/Puck llenan el maná entero.
    ui.game.mana[pid] = manaCapFor(pid);
    if (ui.game.mana[pid] > before) logHistory({ type: "puck-regen", pid, name: (puckItem ? puckItem.opening.name : puckInvoked.name) || "", round: ui.game.index + 1, amount: ui.game.mana[pid] - before });
  }
  function damageCardStars(entry, pid, result, amount, force, source) {
    if (!result || result.destroyed || !amount) return false;
    if (amount > 0 && !force && isMarcoCard(entry)) return false; // Marco nunca pierde estrellas (Hakai sí puede borrarlo)
    if (amount > 0) {
      if (absorbDirectedHit(pid, entry, result)) return false;
      // Inmortal: nunca se destruye y sus estrellas no bajan de 1.
      if (isImmortal(entry, result)) {
        const nowStars = cardStars(entry, pid, result);
        if (nowStars > 1) addCardStars(entry, pid, result, -Math.min(amount, nowStars - 1));
        return false;
      }
    }
    if (cardStars(entry, pid, result) - amount <= 0) {
      if (!result.invoked) return clearWonResult(result);
      return true;
    }
    addCardStars(entry, pid, result, -amount);
    if (!source || !source._reflecting) {
      let src = source && source.entry && source.result ? source : null;
      if (!src && ui.targeting && ui.targeting.sourceId && ui.game) {
        const it = S.itemsFor(ui.game, 1 - pid).find(({ opening, result: r }) => String(opening.id) === String(ui.targeting.sourceId) && !r.destroyed);
        if (it) src = { entry: it.opening, pid: 1 - pid, result: it.result };
      }
      if (!src && ui.targeting && ui.targeting.effect && ui.game) {
        const it2 = S.itemsFor(ui.game, 1 - pid).find(({ opening, result: r }) => !r.destroyed && abilityFor(opening)?.effect === ui.targeting.effect);
        if (it2) src = { entry: it2.opening, pid: 1 - pid, result: it2.result };
      }
      const isInuyasha = hasEffect(entry, "inuyasha-reflect") || result.copiedPassive === "inuyasha-reflect";
      if (isInuyasha && src && src.pid === 1 - pid && !src.result.destroyed && src.result !== result) {
        const mult = Number(paramForEntry(entry, "mult") ?? paramDefault("inuyasha-reflect", "mult", 2));
        if (ui.protectedIds[src.pid].includes(String(src.entry.id)) || src.result.protected) {
          showToast(`🛡️ «${src.entry.name || ""}» está protegida: la Onda explosiva no le llega.`);
        } else {
          damageCardStars(src.entry, src.pid, src.result, amount * mult, false, { _reflecting: true });
          showToast(`🌊 Onda explosiva: Inuyasha devuelve ${amount * mult} de daño a «${src.entry.name || ""}».`);
        }
      }
    }
    return false;
  }
  // Instant star grants that used to be end-of-game point bonuses.
  function restoreCookies(ownerPid) {
    if (!ui.game || ownerPid === null || ownerPid === undefined) return;
    let restored = 0;
    ui.game.results.forEach((res, idx) => {
      if (!res.cookie || res.cookieBy !== ownerPid || res.destroyed) return;
      const lost = Number(res.cookieStarsLost || 0);
      if (lost) addCardStars(ui.game.openings[idx], res.winner, res, lost);
      res.cookie = false;
      delete res.cookieStarsLost;
      delete res.cookieBy;
      restored += 1;
      logHistory({ type: "cookie-restore", pid: ownerPid, targetPid: res.winner, name: (ui.game.openings[idx] || {}).name || "", anime: (ui.game.openings[idx] || {}).anime || "", round: idx + 1, amount: lost });
    });
    if (restored) showToast(`🍪 Al morir Majin Buu, la galleta se deshace: ${restored} carta(s) recuperan sus estrellas.`);
  }
  function grantOnCardDestroyed(destroyedOwnerPid) {
    if (!abilitiesActive() || !ui.game) return;
    [0, 1].forEach((pid) => {
      S.itemsFor(ui.game, pid).forEach(({ opening, result }) => {
        if (String(opening.id) === ID.goku && pid === destroyedOwnerPid && !result.saiyanGranted) {
          result.saiyanGranted = true;
          addCardStars(opening, pid, result, paramForId(ID.goku, "saiyan-bonus", "points") ?? 10);
        }
        if (pid === destroyedOwnerPid && abilityFor(opening) && abilityFor(opening).effect === "emperor-time") {
          // Kurapika (Emperor Time): cada baja de su equipo tirada 1d6 de estrellas.
          const sides = Math.max(2, paramForEntry(opening, "sides") ?? 6);
          const roll = 1 + Math.floor(Math.random() * sides);
          addCardStars(opening, pid, result, roll);
          showToast(`⏳ Emperor Time: «${opening.name || ""}» tira 1d${sides} = ${roll}★.`);
          logHistory({ type: "dice-stars", pid, name: opening.name || "", round: ui.game.results.length || 1, roll, sides, shield: false, label: "Emperor Time" });
        }
        if (String(opening.id) === ID.mikey) {
          const granted = Number(result.mikeyGranted || 0);
          const maxBonus = paramForId(ID.mikey, "mikey-vengeance", "maxBonus") ?? 3;
          if (granted < maxBonus) {
            result.mikeyGranted = granted + 1;
            addCardStars(opening, pid, result, paramForId(ID.mikey, "mikey-vengeance", "perDestroyed") ?? 1);
          }
        }
      });
    });
  }
  function grantAiOnJoin(pid, joinedEntry) {
    if (!abilitiesActive() || !ui.game || !joinedEntry) return;
    if (String(joinedEntry.id) === ID.ai) return;
    S.itemsFor(ui.game, pid).forEach(({ opening, result }) => {
      if (String(opening.id) === ID.ai) addCardStars(opening, pid, result, paramForId(ID.ai, "ai-per-incorporation", "perCard") ?? 1);
    });
  }
  function grantZenitsuBonuses() {
    if (!abilitiesActive() || !ui.game) return;
    [0, 1].forEach((pid) => {
      S.itemsFor(ui.game, pid).forEach(({ opening, result }) => {
        if (String(opening.id) !== ID.zenitsu || result.zenitsuGranted) return;
        const rivalMax = S.itemsFor(ui.game, 1 - pid).reduce((max, item) => Math.max(max, Number(item.result.price || 0)), 0);
        if (rivalMax > Number(result.price || 0)) {
          result.zenitsuGranted = true;
          addCardStars(opening, pid, result, paramForId(ID.zenitsu, "zenitsu-bonus", "points") ?? 5);
        }
      });
    });
  }
  function effectiveStars(entry, pid, result) {
    return { stars: cardStars(entry, pid, result), mult: 1, bonus: 0 };
  }

  function rawPoints(pid) {
    if (!ui.game) return 0;
    return collectionEntries(pid).reduce((total, { opening, result }) => total + Math.max(0, cardStars(opening, pid, result)), 0);
  }

  function pointsForPlayer(pid) {
    if (!ui.game) return 0;
    let own = rawPoints(pid);
    if (own < rawPoints(1 - pid)) {
      const item = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.ayanokouji);
      if (item && !item.result.comebackGranted) {
        item.result.comebackGranted = true;
        addCardStars(item.opening, pid, item.result, paramForId(ID.ayanokouji, "comeback-bonus", "points") ?? 3);
        own = rawPoints(pid);
      }
    }
    const leftoverItem = S.itemsFor(ui.game, pid).find(({ opening, result }) => !result.destroyed && (((abilityFor(opening) || {}).effect === "leftover-to-points") || result.copiedPassive === "leftover-to-points"));
    if (leftoverItem) {
      const perEuro = leftoverItem.result.copiedPassive === "leftover-to-points" ? (leftoverItem.result.copiedParams && leftoverItem.result.copiedParams.perEuro !== undefined ? leftoverItem.result.copiedParams.perEuro : 1) : (paramForEntry(leftoverItem.opening, "perEuro") ?? 1);
      own += perEuro * Math.max(0, S.saldoBefore(ui.game, pid, ui.game.results.length));
    }
    return own;
  }

  function matchIds() {
    const ids = new Set();
    if (ui.game) ui.game.openings.forEach((entry) => ids.add(String(entry.id)));
    [0, 1].forEach((pid) => (ui.invoked[pid] || []).forEach((entry) => ids.add(String(entry.id))));
    return ids;
  }

  function randomCatalogChar(predicate, excludeIds) {
    const candidates = characterCatalog.filter((entry) => (
      (!predicate || predicate(entry)) && !excludeIds.has(String(entry.id))
    ));
    if (!candidates.length) return null;
    return candidates[Math.floor(Math.random() * candidates.length)];
  }

  function randomPoolChar(predicate, excludeIndex) {
    const pool = ((ui.game && ui.game.openings) || []).filter((entry, i) => i !== excludeIndex && (!predicate || predicate(entry)) && Boolean(abilityFor(entry)) && !alreadySummonedOrOwned(entry.id));
    return pool.length ? pool[Math.floor(Math.random() * pool.length)] : null;
  }
  // Reemplazos de intercambio (Edward, Cuerpo robado): solo cartas que ya
  // pasaron la subasta, con habilidad y sin repetir (no se re-ofrece una futura).
  function exchangePoolChar(predicate, excludeIndex) {
    const game = ui.game;
    if (!game || !Array.isArray(game.openings)) return null;
    const currentIndex = typeof game.index === "number" ? game.index : 0;
    const pool = game.openings.filter((entry, i) => (
      i !== excludeIndex && i < currentIndex
      && (!predicate || predicate(entry))
      && Boolean(abilityFor(entry))
      && !alreadySummonedOrOwned(entry.id)
    ));
    return pool.length ? pool[Math.floor(Math.random() * pool.length)] : null;
  }
  function alreadySummonedOrOwned(id) {
    const key = String(id);
    // Una invocada ya invocada nunca vuelve a salir, ni aunque esté destruida:
    // sin duplicados en la zona de invocadas.
    if ((ui.invoked[0] || []).some((entry) => String(entry.id) === key)) return true;
    if ((ui.invoked[1] || []).some((entry) => String(entry.id) === key)) return true;
    const game = ui.game;
    if (!game || !Array.isArray(game.results) || !Array.isArray(game.openings)) return false;
    // Ganadas o ya eliminadas: una carta destruida no vuelve a la subasta.
    return game.results.some((result, i) => result && (result.destroyed || result.winner === 0 || result.winner === 1) && game.openings[i] && String(game.openings[i].id) === key);
  }

  function poolInvokeCandidate() {
    const game = ui.game;
    if (!game || !Array.isArray(game.openings)) return null;
    const currentIndex = typeof game.index === "number" ? game.index : 0;
    const candidates = game.openings.filter((entry, i) => (
      i < currentIndex
      && !(game.results && game.results[i] && (game.results[i].winner === 0 || game.results[i].winner === 1))
      && Boolean(abilityFor(entry))
      && !alreadySummonedOrOwned(entry.id)
    ));
    if (!candidates.length) return null;
    return candidates[Math.floor(Math.random() * candidates.length)];
  }
  // Anya (no-death-aura): pasiva global mientras esté viva en cualquier equipo.
  function anyaAlive() {
    if (!abilitiesActive() || !ui.game) return false;
    const inTeam = [0, 1].some((owner) => S.itemsFor(ui.game, owner).some(({ opening, result }) => !result.destroyed && (hasEffect(opening, "no-death-aura") || result.copiedPassive === "no-death-aura")));
    if (inTeam) return true;
    return [0, 1].some((owner) => (ui.invoked[owner] || []).some((entry) => !entry.destroyed && hasEffect(entry, "no-death-aura")));
  }
  // La carta que llegaría a 0★ se queda a 1★; devuelve true si interceptó la muerte.
  function anyaBlocksDeath(entry, owner, result) {
    if (!entry || (owner !== 0 && owner !== 1) || !anyaAlive()) return false;
    const now = cardStars(entry, owner, result);
    if (now !== 1) addCardStars(entry, owner, result, 1 - now);
    showToast(`🔮 Leer la mente: «${entry.name || entry.title || ""}» se queda a 1★.`);
    return true;
  }
  // Nezuko (demon-blood): una carta muere → +6★ y escudo a un aliado vivo (1 tirada de RNG).
  function nezukoOnDeath() {
    if (!abilitiesActive() || !ui.game) return;
    [0, 1].forEach((owner) => {
      const nezuko = S.itemsFor(ui.game, owner).find(({ opening, result }) => !result.destroyed && hasEffect(opening, "demon-blood"));
      if (!nezuko) return;
      const gain = paramForEntry(nezuko.opening, "stars") ?? 6;
      addCardStars(nezuko.opening, owner, nezuko.result, gain);
      const allies = S.itemsFor(ui.game, owner).filter(({ result }) => !result.destroyed);
      if (allies.length) {
        const pick = allies[Math.floor(Math.random() * allies.length)];
        pick.result.shield = true;
      }
      showToast(`🩸 ${nezuko.opening.name || "Nezuko"}: +${gain}★ y un aliado gana escudo.`);
    });
  }
  // Punto único de destrucción de invocadas: Anya deja a 1★ y Nezuko reacciona.
  function destroyInvokedAt(owner, invokedIndex, starsNow) {
    const entry = (ui.invoked[owner] || [])[invokedIndex];
    if (!entry || entry.destroyed) return false;
    if (isImmortal(entry)) return false; // la inmortalidad nunca se destruye
    if (anyaAlive()) {
      ui.invoked[owner][invokedIndex] = { ...entry, stars: 1, starDelta: 0, bonusPoints: 0, destroyed: false };
      showToast(`🔮 Leer la mente: «${entry.name || entry.title || ""}» se queda a 1★.`);
      return false;
    }
    ui.invoked[owner][invokedIndex] = { ...entry, stars: starsNow !== undefined ? starsNow : entry.stars, destroyed: true };
    nezukoOnDeath();
    return true;
  }
  // Entrada de una invocada: si Aomine dejó «Zona» pendiente para ese equipo,
  // la carta entra con la mitad de sus estrellas finales (mínimo 1).
  function pushInvoked(pid, card) {
    if (!ui.invoked[pid]) ui.invoked[pid] = [];
    if (card && typeof card === "object") {
      if (card.taunt === undefined) card.taunt = false;
      if (card.poisoned === undefined) card.poisoned = false;
      if (card.burnTurns === undefined) card.burnTurns = 0;
    }
    ui.invoked[pid].push(card);
    const idx = ui.invoked[pid].length - 1;
    if (!ui.game || !abilitiesActive()) return card;
    if (!Array.isArray(ui.zonaPending)) ui.zonaPending = [false, false];
    if (!ui.zonaPending[pid]) return card;
    const entry = ui.invoked[pid][idx];
    const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entry.bonusPoints || 0), stars: Number.isInteger(entry.stars) ? entry.stars : undefined, starDelta: Number(entry.starDelta || 0) };
    const now = cardStars(entry, pid, pseudo);
    const half = Math.max(1, Math.floor(now / 2));
    ui.zonaPending[pid] = false;
    if (half < now) {
      if (isSanjiCard(entry, pseudo)) entry.starDelta = Number(entry.starDelta || 0) + (half - now);
      else entry.stars = (Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, pid, pseudo)) + (half - now);
    }
    showToast(`🌀 Zona: «${entry.name || entry.title || ""}» entra con ${half}★.`);
    return entry;
  }
  function clearWonResult(result) {
    const dyingOwner = result.winner; const dyingIdx = ui.game ? ui.game.results.indexOf(result) : -1; const dyingId = dyingIdx >= 0 ? String((ui.game.openings[dyingIdx] || {}).id) : "";
    const wasAlive = result.winner === 0 || result.winner === 1;
    if (dyingIdx >= 0 && ui.game.openings[dyingIdx] && isImmortal(ui.game.openings[dyingIdx], result)) return false;
    if (dyingIdx >= 0 && anyaBlocksDeath(ui.game.openings[dyingIdx], dyingOwner, result)) return false;
    if (result.winner === 0 || result.winner === 1) grantOnCardDestroyed(result.winner);
    if (dyingId === "1012") restoreCookies(dyingOwner);
    result.destroyedPrice = typeof result.price === "number" ? result.price : 0;
    result.destroyedOwner = result.winner;
    // A stolen/moved card never occupies a slot for its new owner, even dead.
    if (result.slotFreed || result.stolenMakima || result.movedFrom !== undefined) result.slotFreed = true;
    if (Array.isArray(ui.game.moneyBonus) && typeof result.price === "number" && result.price > 0) {
      ui.game.moneyBonus[result.paidBy ?? result.destroyedOwner] -= result.price;
    }
    result.destroyed = true;
    result.winner = null;
    result.price = null;
    result.unsold = true; // destroyed card: round stays resolved so the match can finish
    delete result.bid;
    delete result.doublePoints;
    delete result.bonusPoints;
    delete result.stolenMakima;
    delete result.paidBy;
    delete result.movedFrom;
    if (wasAlive) nezukoOnDeath();
    return true;
  }

  function logHistory(entry) {
    ui.historyLog.push({ ...entry, seq: ui.historyLog.length });
  }

  function resetMatchExtras() {
    ui.historyLog = [];
    ui.pendingAbilities = [[], []];
    ui.activeInfinite = [false, false];
    ui.activeDouble = [false, false];
    ui.peekNext = [false, false];
    ui.ulquiorraPeek = [null, null];
    ui.negateArmed = [false, false];
    ui.invoked = [[], []];
    ui.bonusNext = [0, 0];
    ui.bonusNextLabel = ["", ""];
    ui.abilitySnapshots = [];
    ui.discountNext = [false, false];
    ui.refundNext = [0, 0];
    ui.silenced = [false, false];
    ui.manualCostPlus = [0, 0];
    ui.nextPurchaseStarPenalty = [0, 0];
    ui.zonaPending = [false, false];
    ui.perfectCopyArmed = [false, false];
    ui.perfectCopyQueue = [null, null];

    ui.protectedIds = [[], []];
    ui.targeting = null;
    ui.finalPoints = false;
    if (els.historyModal) els.historyModal.hidden = true;
  }

  function deletableItems(pid, includeBlocked = false, allowUntargetable = false) {
    const rival = 1 - pid;
    return (ui.game ? S.itemsFor(ui.game, rival) : [])
      .filter(({ opening, result }) => (includeBlocked
        ? !isImmortal(opening, result)
        : !isImmortal(opening, result) && !result.shield && !ui.protectedIds[rival].includes(String(opening.id)))
        && (allowUntargetable || !isUntargetable(opening, result)));
  }

  const PASSIVE_EFFECTS = new Set([
    "conditional-double-sakura", "conditional-double-mihawk", "conditional-triple-komugi",
    "conditional-plus1-no-kurapika", "conditional-double-chrollo",
    "combo-five", "dynamic-stars-sanji", "untargetable", "rival-even-bids", "immortal",
    "income-per-round-end", "rent-per-round", "kaguya-five-stars", "point-per-round-end", "leftover-to-points", "chika-point", "saiyan-bonus", "zenitsu-bonus", "ai-per-incorporation", "comeback-bonus", "mikey-vengeance", "senku-mana-round", "izuku-coin", "exodia-pair", "mana-regen-turn", "guts-shield", "team-plus-one", "sukuna-aura", "satan-gold", "inuyasha-reflect", "nagisa-observer", "asuka-rich", "shikamaru-aura",
    "ally-stars-bonus", "titan-curiosity", "precision-shot", "max-mana-per-round",
    "no-death-aura", "emperor-eye", "emperor-time", "zona", "perfect-copy", "demon-blood",
  ]);
  const MANUAL_EFFECTS = new Set(["coin-toss", "law-swap", "swap-one-anime", "transform-own", "delete-cheapest-rival", "delete-random-rival", "peek-next", "reroll-current", "protect-choice", "discard-delete-rival", "extend-slots", "explosion-both", "poison-rival-card", "protect-all-destroy-self", "coin-steal-money", "pay5-delete-any", "revive-own-destroyed", "steal-up-to-3-stars", "send-last-won", "alluka-trade-revive", "switch-team-self", "equalize-ally-points", "manual-dice-money", "copy-ability", "move-up-to-3-stars", "minus-two-enemies", "renji-roar", "pay5-invoke-ally", "split-money", "expand-team-slot", "divide-stars", "invoke-pikachu", "purge-invoked", "steal-mana", "silence-rival", "bankai", "retumbar", "geass-transfer", "invoke-puck", "steal-3-stars", "unprotect", "invoke-sukuna", "crush-below", "psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "beerus-hakai", "buu-cookie", "death-note", "pochita-bite", "transform-five", "saitama-punch", "steal-one-star-men", "koro-teach", "galaxy-impact", "kamusari", "marco-heal", "final-flash", "protect-buff", "garou-hunt", "titan-form", "odokawa-discard", "askeladd-double", "karma-sting", "hancock-stone", "kuroko-discount", "netero-sacrifice", "rem-silence", "dazai-sacrifice", "bakugou-dice", "karasuma-drill", "ulquiorra-peek", "nobara-sting", "yumeko-roll", "chrollo-copy", "social-pressure", "star-platinum", "anti-magic", "magic-donut", "cavalry-charge", "win-current-auction", "self-taunt", "poison-strike", "taunt-burn-random", "burn-one", "burn-all-enemies", "fire-strike", "poison-one", "invoke-random-females", "clean-one-destroyed", "clean-destroyed", "newgate-quake", "switch-team-enemy", "double-stars", "roll-stars-shield", "bless-lowest-ally", "rival-damage", "destroy-planet"]);
  // Efectos dirigidos que golpean las estrellas del objetivo: el escudo no
  // bloquea la elección, lo consume damageCardStars (absorbe el golpe y da su +★).
  const STAR_DAMAGE_EFFECTS = new Set(["bakugou-dice", "beerus-hakai", "buu-cookie", "demon-hunt", "divide-stars", "final-flash", "garou-hunt", "karma-sting", "kamusari", "minus-two-enemies", "odokawa-discard", "pochita-bite", "poison-rival-card", "psychic-destroy-weaker", "renji-roar", "steal-3-stars", "rival-damage"]);
  // Efectos enemigos de un solo objetivo que quitan estrellas o eliminan/destruyen cartas:
  // la provocación (taunt) les obliga a elegir a una carta provocadora viva.
  const TAUNT_TARGET_EFFECTS = new Set([
    "coin-delete", "delete-cheapest-rival", "delete-random-rival", "poison-strike", "pay5-delete-any",
    "minus-two-enemies", "renji-roar", "divide-stars", "geass-transfer", "steal-3-stars",
    "psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "beerus-hakai", "buu-cookie",
    "death-note", "pochita-bite", "saitama-punch", "kamusari", "final-flash", "garou-hunt",
    "karma-sting", "hancock-stone", "netero-sacrifice", "dazai-sacrifice", "bakugou-dice",
    "nobara-sting", "cavalry-charge", "discard-delete-rival", "burn-one", "fire-strike",
    "poison-one", "taunt-burn-random", "poison-rival-card", "rival-minus2-best", "rival-damage",
  ]);
  const INVOKED_TARGET_EFFECTS = new Set([
    "poison-rival-card", "bakugou-dice", "revive-own-destroyed", "alluka-trade-revive",
    "nobara-sting", "psychic-destroy-weaker", "demon-hunt", "flame-alchemy",
    "poison-strike", "burn-one", "fire-strike", "poison-one", "clean-one-destroyed",
    "switch-team-enemy", "rival-damage",
  ]);
  const TAUNT_SOURCE_FALLBACK = {
    "psychic-destroy-weaker": "90107", "demon-hunt": "137081", "flame-alchemy": "68",
    "karma-sting": "71933", "netero-sacrifice": "mal-14489", "garou-hunt": "89277",
    "kamusari": "727", "final-flash": "913", "hancock-stone": "16342",
    "dazai-sacrifice": "89198", "discard-delete-rival": "mal-12300",
  };
  function invokedCardPseudo(entry) {
    return {
      price: 0, unsold: false, invoked: true,
      bonusPoints: Number(entry.bonusPoints || 0),
      stars: Number.isInteger(entry.stars) ? entry.stars : undefined,
      starDelta: Number(entry.starDelta || 0),
      shield: Boolean(entry.shield),
      taunt: Boolean(entry.taunt),
      poisoned: Boolean(entry.poisoned),
      burnTurns: Number(entry.burnTurns || 0),
    };
  }
  function livingTaunters(pid) {
    const out = [];
    if (!ui.game || (pid !== 0 && pid !== 1)) return out;
    S.itemsFor(ui.game, pid).forEach(({ opening, result, index }) => {
      if (result && !result.destroyed && result.taunt) out.push({ kind: "slot", owner: pid, index, opening, result });
    });
    (ui.invoked[pid] || []).forEach((entry, invokedIndex) => {
      if (entry && !entry.destroyed && entry.taunt) out.push({ kind: "invoked", owner: pid, invokedIndex, opening: entry, result: invokedCardPseudo(entry) });
    });
    return out;
  }
  function tauntParam(effect, params, key, fallback) {
    if (params && Number.isFinite(Number(params[key]))) return Number(params[key]);
    const def = paramDefault(effect, key, undefined);
    return def === undefined ? fallback : def;
  }
  function tauntRestrictionActive(pid, effect) {
    return TAUNT_TARGET_EFFECTS.has(effect) && livingTaunters(1 - pid).length > 0;
  }
  function tauntLegalSlot(pid, effect, params, sourceId, taunter) {
    const { opening, result } = taunter;
    if (!isTaunterResult(result)) return false;
    if (effect === "nobara-sting") return false;
    if (isUntargetable(opening, result)) return false;
    if (["pay5-delete-any", "delete-cheapest-rival", "discard-delete-rival", "saitama-punch"].includes(effect)) {
      if (result.shield || isProtectedCard(pid, opening, result) || isImmortal(opening, result)) return false;
      if (effect === "discard-delete-rival") {
        const idx = characterIndexById.get(String(opening.id));
        if (idx === undefined || baseStarsForIndex(idx) > tauntParam(effect, params, "maxStars", 4)) return false;
      }
    }
    if (effect === "delete-random-rival" && isImmortal(opening, result)) return false;
    if (effect === "hancock-stone") {
      if (opening.gender !== "Male" || isMarcoCard(opening)) return false;
      if (cardStars(opening, pid, result) <= tauntParam(effect, params, "targetStars", 1)) return false;
    }
    if (effect === "garou-hunt") {
      if (isMarcoCard(opening) || cardStars(opening, pid, result) > tauntParam(effect, params, "starsLimit", 3)) return false;
    }
    if (effect === "kamusari") {
      if (isMarcoCard(opening) || cardStars(opening, pid, result) <= tauntParam(effect, params, "targetStars", 1)) return false;
    }
    if (effect === "karma-sting") {
      if (isMarcoCard(opening)) return false;
      const src = findSourceItem(pid, sourceId || TAUNT_SOURCE_FALLBACK[effect] || "", true);
      if (!src || cardStars(opening, pid, result) >= cardStars(src.opening, pid, src.result)) return false;
    }
    if (effect === "netero-sacrifice") {
      if (isMarcoCard(opening)) return false;
      const src = findSourceItem(pid, sourceId || TAUNT_SOURCE_FALLBACK[effect] || "", true);
      if (!src || cardStars(opening, pid, result) <= cardStars(src.opening, pid, src.result)) return false;
    }
    if (["dazai-sacrifice", "demon-hunt", "flame-alchemy", "fire-strike"].includes(effect) && isMarcoCard(opening)) return false;
    if (effect === "psychic-destroy-weaker") {
      if (isMarcoCard(opening) || isProtectedCard(pid, opening, result)) return false;
      const src = findSourceItem(pid, sourceId || TAUNT_SOURCE_FALLBACK[effect] || "", true);
      if (!src || cardStars(opening, pid, result) >= cardStars(src.opening, pid, src.result)) return false;
    }
    if (["demon-hunt", "flame-alchemy"].includes(effect) && isProtectedCard(pid, opening, result)) return false;
    if (effect === "bakugou-dice" && (isMarcoCard(opening) || isProtectedCard(pid, opening, result))) return false;
    if (effect === "cavalry-charge" && (isMarcoCard(opening) || isProtectedCard(pid, opening, result) || isImmortal(opening, result))) return false;
    if (effect === "final-flash" && isMarcoCard(opening)) return false;
    return true;
  }
  function tauntLegalInvoked(pid, effect, params, sourceId, taunter) {
    const entry = taunter.opening;
    if (!entry || entry.destroyed || !entry.taunt) return false;
    if (!INVOKED_TARGET_EFFECTS.has(effect)) return false;
    if (isUntargetable(entry)) return false;
    const pseudo = invokedCardPseudo(entry);
    if (["psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "bakugou-dice", "nobara-sting"].includes(effect)) {
      if (isProtectedCard(pid, entry, pseudo) || isMarcoCard(entry)) return false;
    }
    if (["psychic-destroy-weaker", "demon-hunt", "flame-alchemy", "bakugou-dice"].includes(effect) && entry.shield) return false;
    if (effect === "psychic-destroy-weaker") {
      const src = findSourceItem(pid, sourceId || TAUNT_SOURCE_FALLBACK[effect] || "", true);
      if (!src || cardStars(entry, pid, pseudo) >= cardStars(src.opening, pid, src.result)) return false;
    }
    return true;
  }
  function tauntLegalTaunters(pid, effect, params, sourceId) {
    if (!TAUNT_TARGET_EFFECTS.has(effect) || !ui.game) return [];
    return livingTaunters(1 - pid).filter((taunter) => (
      taunter.kind === "slot"
        ? tauntLegalSlot(pid, effect, params, sourceId, taunter)
        : tauntLegalInvoked(pid, effect, params, sourceId, taunter)
    ));
  }
  function isTaunterResult(result) {
    return Boolean(result && result.taunt && !result.destroyed && (result.winner === 0 || result.winner === 1));
  }
  function markBurned(target, ownerPid, actorPid, label, round) {
    if (!target || target.destroyed) return false;
    if (target.kind === "invoked") {
      const entry = ui.invoked[target.owner] && ui.invoked[target.owner][target.invokedIndex];
      if (!entry || entry.destroyed) return false;
      ui.invoked[target.owner][target.invokedIndex] = { ...entry, burnTurns: 3 };
      logHistory({ type: "burned", pid: actorPid, targetPid: target.owner, name: entry.name || entry.title || "", anime: entry.anime || "", round, label });
      return true;
    }
    const result = ui.game && S.itemsFor(ui.game, target.owner).find(({ index }) => index === target.index);
    if (!result || result.result.destroyed) return false;
    result.result.burnTurns = 3;
    logHistory({ type: "burned", pid: actorPid, targetPid: target.owner, name: result.opening.name || result.opening.title || "", anime: result.opening.anime || "", round, label });
    return true;
  }
  function tauntOwnSource(pid, id, label, round) {
    if (!ui.game) return false;
    const slot = findSourceItem(pid, id, true);
    if (slot) {
      slot.result.taunt = true;
      logHistory({ type: "taunt", pid, targetPid: pid, name: slot.opening.name || slot.opening.title || "", anime: slot.opening.anime || "", round, label });
      return true;
    }
    const idx = (ui.invoked[pid] || []).findIndex((entry) => entry && !entry.destroyed && String(entry.id) === String(id));
    if (idx < 0) return false;
    const entry = ui.invoked[pid][idx];
    ui.invoked[pid][idx] = { ...entry, taunt: true };
    logHistory({ type: "taunt", pid, targetPid: pid, name: entry.name || entry.title || "", anime: entry.anime || "", round, label });
    return true;
  }
  function markPoisoned(target, actorPid, label, round) {
    if (!target || target.destroyed) return false;
    if (target.kind === "invoked") {
      const entry = ui.invoked[target.owner] && ui.invoked[target.owner][target.invokedIndex];
      if (!entry || entry.destroyed) return false;
      ui.invoked[target.owner][target.invokedIndex] = { ...entry, poisoned: true };
      logHistory({ type: "poisoned", pid: actorPid, targetPid: target.owner, name: entry.name || entry.title || "", anime: entry.anime || "", round, label });
      return true;
    }
    const item = ui.game && S.itemsFor(ui.game, target.owner).find(({ index }) => index === target.index);
    if (!item || item.result.destroyed) return false;
    item.result.poisoned = true;
    logHistory({ type: "poisoned", pid: actorPid, targetPid: target.owner, name: item.opening.name || item.opening.title || "", anime: item.opening.anime || "", round, label });
    return true;
  }
  function livingEnemyTargets(pid, allowInvoked = true, requireBurnable = false) {
    if (!ui.game) return [];
    const owner = 1 - pid;
    const out = [];
    S.itemsFor(ui.game, owner).forEach(({ opening, result, index }) => {
      if (!result || result.destroyed) return;
      if (isUntargetable(opening, result)) return;
      if (requireBurnable && isMarcoCard(opening)) return;
      if (result.taunt) out.push({ kind: "slot", owner, index, opening, result });
      else out.push({ kind: "slot", owner, index, opening, result });
    });
    if (allowInvoked) {
      (ui.invoked[owner] || []).forEach((entry, invokedIndex) => {
        if (!entry || entry.destroyed || isUntargetable(entry)) return;
        if (requireBurnable && isMarcoCard(entry)) return;
        out.push({ kind: "invoked", owner, invokedIndex, opening: entry, result: invokedCardPseudo(entry) });
      });
    }
    return out;
  }
  function tauntFilteredEnemyTargets(pid, effect, params, sourceId, allowInvoked = true) {
    const all = livingEnemyTargets(pid, allowInvoked, false);
    if (!tauntRestrictionActive(pid, effect)) return all;
    const legal = tauntLegalTaunters(pid, effect, params, sourceId);
    return all.filter((t) => legal.some((lt) => (
      t.kind === "slot" ? lt.kind === "slot" && lt.index === t.index : lt.kind === "invoked" && lt.invokedIndex === t.invokedIndex
    )));
  }
  function abilitySymbol(ability) {
    return ability && PASSIVE_EFFECTS.has(ability.effect) ? "✦" : "⚡";
  }

  const DICE_FACES = ["⚀", "⚁", "⚂", "⚃", "⚄", "⚅"];

  function showAbilityAnim(face, text, kind) {
    const box = els.abilityAnim;
    if (!box) return;
    els.abilityAnimFace.textContent = face;
    els.abilityAnimText.textContent = text;
    box.className = `ability-anim is-${kind}`;
    box.hidden = false;
    clearTimeout(showAbilityAnim.timer);
    showAbilityAnim.timer = setTimeout(() => { box.hidden = true; }, 1400);
  }

  function showDiceAnim(roll, text) {
    showAbilityAnim(DICE_FACES[roll - 1] || "🎲", text, "dice");
  }

  function showCoinAnim(heads) {
    showAbilityAnim("🪙", heads ? "¡Cara!" : "¡Cruz!", "coin");
  }

  function pendingSourceDestroyed(pid, pending) {
    if (!ui.game || !pending) return false;
    return ui.game.results.some((result, idx) => (result.winner === pid || result.destroyedOwner === pid) && (result.destroyed || result.cookie) && String((ui.game.openings[idx] || {}).id) === String(pending.id));
  }
  function awardManualAbility(pid, entry, index, result) {
    const ability = abilityFor(entry);
    if (!ability || !ui.game) return;
    const rival = 1 - pid;
    const name = entry.name || entry.title || "";
    if (ui.negateArmed[rival]) {
      ui.negateArmed[rival] = false;
      logHistory({ type: "negate", pid, targetPid: rival, name, anime: entry.anime || "", round: index + 1, label: ability.label, effect: ability.effect });
      showToast(ability.effect === "negate-rival-ability" ? "Oscuridad anula a Oscuridad." : `Oscuridad anula «${ability.label}».`);
      return;
    }
    ui.pendingAbilities[pid].push({ id: String(entry.id), effect: ability.effect, label: ability.label, desc: ability.desc || "", params: ability.params || {}, mana: ability.mana, limit: ability.limit, trigger: ability.trigger });
    logHistory({ type: "ability-ready", pid, name, anime: entry.anime || "", round: index + 1, label: ability.label, effect: ability.effect });
    showToast(`⚡ ${ability.label} lista: úsala cuando quieras desde tu panel.`);
  }

  function rollDiceMoneyAuto(pid, entry, round) {
    const ability = abilityFor(entry);
    const sides = (ability ? paramOf(ability, "sides") : undefined) ?? 6;
    const roll = 1 + Math.floor(Math.random() * sides);
    if (ui.game && Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += roll;
    showDiceAnim(roll, `🎲 ${entry.name || entry.title || "Dado"}: +${roll} €`);
    logHistory({ type: "dice", pid, name: entry.name || entry.title || "", round, roll, sides, label: ability ? ability.label : "" });
    return roll;
  }

  function rollDiceStarsAuto(pid, entry, round, result) {
    const ability = abilityFor(entry);
    const sides = (ability ? paramOf(ability, "sides") : undefined) ?? 6;
    const shieldOnMax = Boolean((ability ? paramOf(ability, "shield") : undefined) ?? 1);
    const roll = 1 + Math.floor(Math.random() * sides);
    const shield = shieldOnMax && roll === sides;
    if (result && result !== entry) {
      addCardStars(entry, pid, result, roll);
      if (shield) result.shield = true;
    } else {
      entry.starDelta = (entry.starDelta || 0) + roll;
      if (shield) entry.shield = true;
    }
    showDiceAnim(roll, `🎲 ${entry.name || entry.title || "Dado"}: +${roll}★${shield ? " y escudo" : ""}`);
    logHistory({ type: "dice-stars", pid, name: entry.name || entry.title || "", round, roll, sides, shield, label: ability ? ability.label : "" });
    return roll;
  }

  function rollCoinStealStars(pid, entry, round, result) {
    const ability = abilityFor(entry);
    const heads = Math.random() < 0.5;
    showCoinAnim(heads);
    const label = ability ? ability.label : "";
    const name = entry.name || entry.title || "";
    if (heads) {
      const rival = 1 - pid;
      const amount = (ability ? paramOf(ability, "amount") : undefined) ?? 5;
      const rivalSaldo = S.saldoBefore(ui.game, rival, ui.game.results.length);
      const stolen = Math.min(amount, Math.max(0, rivalSaldo));
      if (Array.isArray(ui.game.moneyBonus) && stolen) {
        ui.game.moneyBonus[pid] += stolen;
        ui.game.moneyBonus[rival] -= stolen;
      }
      logHistory({ type: "coin-steal-stars", pid, targetPid: rival, name, anime: entry.anime || "", round, label, heads: true, amount: stolen });
      showToast(`🪙 ${label}: ¡cara! Robas ${money(stolen)} al rival.`);
    } else {
      const stars = (ability ? paramOf(ability, "stars") : undefined) ?? 2;
      if (result && result !== entry) addCardStars(entry, pid, result, stars);
      else entry.starDelta = (entry.starDelta || 0) + stars;
      logHistory({ type: "coin-steal-stars", pid, targetPid: pid, name, anime: entry.anime || "", round, label, heads: false, amount: stars });
      showToast(`🪙 ${label}: cruz. «${name}» gana +${stars}★.`);
    }
  }

  function invokeSameAnime(pid, entry, excludeIndex, round, ability) {
    const animeLower = String(entry.anime || "").toLowerCase();
    const replacement = animeLower ? randomPoolChar((candidate) => String(candidate.anime || "").toLowerCase() === animeLower, excludeIndex) : null;
    if (!replacement) return false;
    pushInvoked(pid, { ...replacement });
    grantAiOnJoin(pid, replacement);
    logHistory({ type: "invoke", pid, name: replacement.name || "", anime: replacement.anime || "", round, label: ability ? ability.label : "" });
    fireJoinEffects(pid, replacement);
    return true;
  }

  function grantMaxManaUp(pid, ability, entry, round) {
    if (!ui.game) return 0;
    if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
    if (!Array.isArray(ui.game.maxMana)) ui.game.maxMana = [3, 3];
    const up = (ability ? paramOf(ability, "amount") : undefined) ?? 1;
    const curGain = (ability ? paramOf(ability, "current") : undefined) ?? up;
    ui.game.maxMana[pid] = Number(ui.game.maxMana[pid] || 3) + up;
    ui.game.mana[pid] = Number(ui.game.mana[pid] || 0) + curGain;
    logHistory({ type: "mana-max", pid, name: entry.name || entry.title || "", anime: entry.anime || "", round, amount: up, label: ability ? ability.label : "", effect: ability ? ability.effect : undefined });
    return up;
  }

  function allyRandomBuff(pid, ability, round, receiver, invoked) {
    if (!ui.game) return 0;
    const pool = ownJoinItems(pid, receiver, invoked).filter(({ result }) => !result.destroyed);
    if (!pool.length) return 0;
    const pick = pool[Math.floor(Math.random() * pool.length)];
    const stars = (ability ? paramOf(ability, "stars") : undefined) ?? 2;
    addCardStars(pick.opening, pid, pick.result, stars);
    logHistory({ type: "ally-buff", pid, name: pick.opening.name || "", anime: pick.opening.anime || "", round, amount: stars, label: ability ? ability.label : "" });
    showToast(`✨ ${ability ? ability.label : ""}: «${pick.opening.name || ""}» gana ${stars} estrella(s).`);
    return stars;
  }

  // Zero Two: 1 vez por partida, sin dado. Mira también las invocadas para que
  // una segunda entrada (aunque sea otra copia) no repita la eliminación.
  function zerotwoKillUsed() {
    if (ui.game && Array.isArray(ui.game.results) && ui.game.results.some((r) => r && r.ztRolled)) return true;
    return [0, 1].some((owner) => (ui.invoked[owner] || []).some((c) => c && c.ztRolled));
  }

  function zerotwoJoin(pid, entry, result) {
    if (!ui.game || !result || zerotwoKillUsed()) return;
    result.ztRolled = true;
    const ability = abilityFor(entry);
    const label = ability ? ability.label : "";
    const stars = Math.max(0, Math.floor((ability ? paramOf(ability, "stars") : undefined) ?? 1));
    let killed = null;
    let ztBlocked = "";
    const pool = [0, 1].flatMap((owner) => S.itemsFor(ui.game, owner)
      .filter(({ opening, result: res }) => !res.destroyed && String(opening.id) !== ID.zeroTwo && !isImmortal(opening, res) && !isUntargetable(opening, res))
      .map(({ opening, result: res }) => ({ opening, result: res, owner })));
    if (pool.length) {
      const pick = pool[Math.floor(Math.random() * pool.length)];
      if (ui.protectedIds[pick.owner].includes(String(pick.opening.id)) || pick.result.protected) {
        ztBlocked = `«${pick.opening.name || ""}» está protegida`;
      } else if (pick.result.shield) {
        pick.result.shield = false;
        triggerShieldBurst(pick.owner, pick.opening, { entry: pick.opening, pid: pick.owner, result: pick.result });
        ztBlocked = `«${pick.opening.name || ""}» pierde el escudo`;
      } else {
        killed = pick;
        clearWonResult(killed.result);
      }
    }
    const hiroAlive = S.itemsFor(ui.game, pid).some(({ opening, result: res }) => String(opening.id) === ID.hiro && !res.destroyed)
      || ui.invoked[pid].some((inv) => !inv.destroyed && String(inv.id) === ID.hiro);
    let bonus = 0;
    if (hiroAlive && stars > 0) {
      bonus = stars;
      if (result === entry) entry.starDelta = (entry.starDelta || 0) + stars;
      else addCardStars(entry, pid, result, stars);
    }
    logHistory({ type: "zerotwo-coin", pid, targetPid: killed ? killed.owner : pid, name: killed ? (killed.opening.name || killed.opening.title || "") : "", anime: killed ? (killed.opening.anime || "") : "", round: ui.game.results.length || 1, label, bonus });
    showToast(killed
      ? `💀 ${label}: elimina a «${killed.opening.name || ""}».${bonus ? ` Hiro está vivo: +${bonus}★` : ""}`
      : (ztBlocked ? `💀 ${label}: ${ztBlocked}.` : `💀 ${label}: no hay objetivo${bonus ? ` (Hiro +${bonus}★)` : ""}.`));
  }

  function computeQuintWinner() {
    if (!ui.game) return undefined;
    return [0, 1].find((pid) => {
      const alive = new Set();
      S.itemsFor(ui.game, pid).forEach(({ opening, result }) => { if (!result.destroyed && ID.quints.includes(String(opening.id))) alive.add(String(opening.id)); });
      (ui.invoked[pid] || []).forEach((entryInv) => { if (!entryInv.destroyed && ID.quints.includes(String(entryInv.id))) alive.add(String(entryInv.id)); });
      return ID.quints.every((qid) => alive.has(qid));
    });
  }
  function refreshQuintWin() {
    if (!ui.game) return undefined;
    const winner = computeQuintWinner();
    const isNew = winner !== undefined && ui.game.instantWinner !== winner;
    ui.game.instantWinner = winner;
    if (isNew) {
      showToast(`🏆 ¡${playerName(winner)} tiene a las cinco quintillizas y gana la partida!`);
      logHistory({ type: "quint-win", pid: winner, round: Math.max(1, ui.game.results.length || 1), label: "Las cinco quintillizas" });
    }
    return winner;
  }
  let joinEffectsDepth = 0;
  function ownJoinItems(pid, receiver, invoked) {
    const own = S.itemsFor(ui.game, pid);
    return invoked && receiver ? own.concat([{ opening: receiver, result: receiver, index: -1 }]) : own;
  }
  // Special on-buy passives (same block for bought and invoked receivers).
  function applyOnBuySpecial(pid, entry, ability, result, index, round, invoked) {
    if (!ability || !ui.game) return;
    const name = entry.name || entry.title || "";
    if (ability.effect === "guts-shield" || ability.effect === "kamusari" || ((ability.effect === "bakugou-dice" || ability.effect === "protect-all-destroy-self" || ability.effect === "shield-burst") && Number(paramOf(ability, "shield")) > 0)) result.shield = true;
    if (ability.effect === "team-plus-one") {
      const teamGain = paramOf(ability, "gain") ?? 1;
      ownJoinItems(pid, result, invoked).forEach(({ opening: teamOpening, result: teamResult }) => { if (!teamResult.destroyed) addCardStars(teamOpening, pid, teamResult, teamGain); });
      logHistory({ type: "team-plus", pid, name, anime: entry.anime || "", round, amount: teamGain, label: ability.label || "" });
    }
    if (ability.effect === "sukuna-aura") sukunaPurgeOthers(pid);
    if (ability.effect === "hancock-stone") {
      const men = S.itemsFor(ui.game, 1 - pid).filter(({ opening }) => opening.gender === "Male");
      men.forEach(({ opening, result: rivalResult }) => damageCardStars(opening, 1 - pid, rivalResult, paramOf(ability, "points") ?? 1));
    }
    if (ability.effect === "mana-regen-on-buy") {
      if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
      const manaBefore = ui.game.mana[pid] || 0;
      ui.game.mana[pid] = Math.min(paramOf(ability, "cap") ?? 3, manaBefore + (paramOf(ability, "amount") ?? 1));
      if (ui.game.mana[pid] > manaBefore) {
        logHistory({ type: "mana-regen", pid, name, anime: entry.anime || "", round, amount: paramOf(ability, "amount") ?? 1, label: ability.label || "" });
      }
    }
    if (ability.effect === "max-mana-up") {
      if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
      if (!Array.isArray(ui.game.maxMana)) ui.game.maxMana = [3, 3];
      const up = paramOf(ability, "amount") ?? 1;
      const curGain = paramOf(ability, "current") ?? up;
      ui.game.maxMana[pid] = Number(ui.game.maxMana[pid] || 3) + up;
      ui.game.mana[pid] = Number(ui.game.mana[pid] || 0) + curGain;
      logHistory({ type: "mana-max", pid, name, anime: entry.anime || "", round, amount: up, label: ability.label || "" });
      const eurosGain = paramOf(ability, "euros") ?? 0;
      if (eurosGain > 0) {
        if (!Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus = [0, 0];
        ui.game.moneyBonus[pid] = Number(ui.game.moneyBonus[pid] || 0) + eurosGain;
        logHistory({ type: "satan-gold", pid, name, anime: entry.anime || "", round, amount: eurosGain, label: ability.label || "" });
      }
    }
    if (ability.effect === "satan-gold") {
      if (!Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus = [0, 0];
      const goldAmount = paramOf(ability, "amount") ?? 10;
      ui.game.moneyBonus[pid] = Number(ui.game.moneyBonus[pid] || 0) + goldAmount;
      logHistory({ type: "satan-gold", pid, name, anime: entry.anime || "", round, amount: goldAmount, label: ability.label || "" });
    }
    if (ability.effect === "ulquiorra-peek") {
      const nextIndex = index !== null && index !== undefined ? index + 1 : (ui.game.index ?? 0) + 1;
      if (nextIndex < ui.game.openings.length) ui.ulquiorraPeek[pid] = nextIndex;
    }
  }
  function fireJoinEffects(pid, entry) {
    if (!entry || !ui.game || joinEffectsDepth >= 16) return;
    joinEffectsDepth += 1;
    try {
      const joined = (ui.invoked[pid] || []).filter((c) => !c.destroyed && String(c.id) === String(entry.id)).pop() || entry;
      const ability = abilityFor(joined);
      if (!ability) return;
      const round = ui.game.results.length || 1;
      applyOnBuySpecial(pid, joined, ability, joined, null, round, true);
      if (!MANUAL_EFFECTS.has(ability.effect)) applyAutoAbilityCore(pid, joined, null, round, joined, true);
    } finally {
      joinEffectsDepth -= 1;
    }
  }

  function applyAutoAbility(pid, entry, index, result) {
    applyAutoAbilityCore(pid, entry, index, index + 1, result, false);
  }
  function applyAutoAbilityCore(pid, entry, index, round, result, invoked) {
    const ability = abilityFor(entry);
    if (!ability || !ui.game) return;
    const rival = 1 - pid;
    const name = entry.name || entry.title || "";
    const base = {
      pid, name, anime: entry.anime || "", round, label: ability.label, effect: ability.effect,
    };

    // Teach's darkness: a ready negation voids the rival's gain once.
    if (ui.negateArmed[rival] && ability.effect !== "negate-rival-ability") {
      ui.negateArmed[rival] = false;
      logHistory({ ...base, type: "negate", targetPid: rival });
      showToast(`Oscuridad anula «${ability.label}».`);
      return;
    }
    if (ui.negateArmed[rival] && ability.effect === "negate-rival-ability") {
      ui.negateArmed[rival] = false;
      logHistory({ ...base, type: "negate", targetPid: rival });
      showToast("Oscuridad anula a Oscuridad.");
      return;
    }

    showToast(`${abilitySymbol(ability)} ${ability.label}: ${ability.desc || ""}`);
    logHistory({ ...base, type: "ability-auto" });

    switch (ability.effect) {
      case "infinite-next": ui.activeInfinite[pid] = true; break;
      case "double-points-next": ui.activeDouble[pid] = true; break;
      case "peek-next": ui.peekNext[pid] = true; break;
      case "negate-rival-ability": ui.negateArmed[pid] = true; break;
      case "delete-random-rival": {
        let rivals = deletableItems(pid, true);
        if (tauntRestrictionActive(pid, "delete-random-rival")) {
          const legal = tauntLegalTaunters(pid, "delete-random-rival", ability.params, ability.id);
          rivals = rivals.filter((item) => legal.some((lt) => lt.kind === "slot" && lt.index === item.index));
        }
        if (rivals.length) {
          const target = rivals[Math.floor(Math.random() * rivals.length)];
          if (ui.protectedIds[rival].includes(String(target.opening.id)) || target.result.protected) {
            showToast(`🛡️ ${ability.label}: «${target.opening.name || target.opening.title || ""}» está protegida.`);
          } else if (target.result.shield) {
            target.result.shield = false;
            triggerShieldBurst(rival, target.opening, { entry: target.opening, pid: rival, result: target.result });
            showToast(`🛡️ ${ability.label}: «${target.opening.name || target.opening.title || ""}» pierde el escudo.`);
          } else {
            clearWonResult(target.result);
            logHistory({ type: "delete", pid, targetPid: rival, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round: target.index + 1, label: ability.label });
          }
        }
        break;
      }
      case "delete-cheapest-rival": {
        let rivals = deletableItems(pid);
        if (tauntRestrictionActive(pid, "delete-cheapest-rival")) {
          const legal = tauntLegalTaunters(pid, "delete-cheapest-rival", ability.params, ability.id);
          rivals = rivals.filter((item) => legal.some((lt) => lt.kind === "slot" && lt.index === item.index));
        }
        if (rivals.length) {
          const target = rivals.reduce((best, item) => (Number(item.result.price || 0) < Number(best.result.price || 0) ? item : best), rivals[0]);
          clearWonResult(target.result);
          logHistory({ type: "delete", pid, targetPid: rival, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round: target.index + 1, label: ability.label });
        }
        break;
      }
      case "protect-most-expensive": {
        const own = ownJoinItems(pid, result, invoked);
        if (own.length) {
          const target = own.reduce((best, item) => (Number(item.result.price || 0) > Number(best.result.price || 0) ? item : best), own[0]);
          const targetId = String(target.opening.id);
          if (!ui.protectedIds[pid].includes(targetId)) ui.protectedIds[pid].push(targetId);
          logHistory({ type: "protect", pid, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round: target.index >= 0 ? target.index + 1 : round, label: ability.label });
        }
        break;
      }
      case "rival-minus2-best": {
        let rivalItems = S.itemsFor(ui.game, rival);
        if (tauntRestrictionActive(pid, "rival-minus2-best")) {
          const legal = tauntLegalTaunters(pid, "rival-minus2-best", ability.params, ability.id);
          rivalItems = rivalItems.filter((item) => legal.some((lt) => lt.kind === "slot" && lt.index === item.index));
        }
        if (rivalItems.length) {
          const best = rivalItems.reduce((top, item) => (starsForOpening(item.opening) > starsForOpening(top.opening) ? item : top), rivalItems[0]);
          damageCardStars(best.opening, rival, best.result, paramOf(ability, "points") ?? 2);
          logHistory({ type: "steal-star", pid, targetPid: rival, name: best.opening.name || best.opening.title || "", round: best.index + 1, label: ability.label, amount: -(paramOf(ability, "points") ?? 2) });
        }
        break;
      }
      case "summon-next-meruem": {
        if (invoked || index === null) break;
        const meruemAt = ui.game.openings.findIndex((opening, openingIndex) => openingIndex > index && String(opening.id) === ID.meruem);
        if (meruemAt > index + 1) {
          const nextCard = ui.game.openings[index + 1];
          ui.game.openings[index + 1] = ui.game.openings[meruemAt];
          ui.game.openings[meruemAt] = nextCard;
          logHistory({ type: "komugi-summon", pid, round: index + 1, label: ability.label });
        }
        break;
      }
      case "protect-random-ally": {
        const own = ownJoinItems(pid, result, invoked);
        const candidates = own.filter(({ opening }) => String(opening.id) !== String(entry.id) && !ui.protectedIds[pid].includes(String(opening.id)) && !isImmortal(opening));
        const pool = candidates.length ? candidates : own.filter(({ opening }) => !ui.protectedIds[pid].includes(String(opening.id)));
        if (pool.length) {
          const pick = pool[Math.floor(Math.random() * pool.length)];
          const pickId = String(pick.opening.id);
          if (!ui.protectedIds[pid].includes(pickId)) ui.protectedIds[pid].push(pickId);
          logHistory({ type: "protect-random", pid, name: pick.opening.name || pick.opening.title || "", round: pick.index >= 0 ? pick.index + 1 : round, label: ability.label });
        }
        break;
      }
      case "absolute-defense": {
        const own = ownJoinItems(pid, result, invoked).filter(({ result: ownResult }) => !ownResult.destroyed);
        const others = own.filter((item) => item.result !== result);
        const pool = others.length ? others : own;
        if (pool.length) {
          const pick = pool[Math.floor(Math.random() * pool.length)];
          pick.result.shield = true;
          logHistory({ ...base, type: "shield-ally", name: pick.opening.name || "", round: pick.index >= 0 ? pick.index + 1 : round });
        }
        break;
      }
      case "money-per-rival": {
        const rivalCount = S.itemsFor(ui.game, rival).length;
        if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += (paramOf(ability, "perRival") ?? 3) * rivalCount;
        logHistory({ type: "money-per-rival", pid, name, round, amount: (paramOf(ability, "perRival") ?? 3) * rivalCount, label: ability.label });
        break;
      }
      case "refund-half-self": {
        result.price = Math.floor(Number(result.price || 0) * (paramOf(ability, "keepPercent") ?? 50) / 100);
        const manaBonus = Math.max(0, Math.floor(paramOf(ability, "manaBonus") ?? 0));
        if (manaBonus > 0) {
          if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
          if (!Array.isArray(ui.game.maxMana)) ui.game.maxMana = [3, 3];
          ui.game.maxMana[pid] = Number(ui.game.maxMana[pid] || 0) + manaBonus;
          ui.game.mana[pid] = Number(ui.game.mana[pid] || 0) + manaBonus;
        }
        break;
      }
      case "steal-1-euro": {
        const rivalSaldo = S.saldoBefore(ui.game, rival, ui.game.results.length);
        const stolen = Math.min(paramOf(ability, "amount") ?? 1, Math.max(0, rivalSaldo));
        if (Array.isArray(ui.game.moneyBonus) && stolen) {
          ui.game.moneyBonus[pid] += stolen;
          ui.game.moneyBonus[rival] -= stolen;
        }
        break;
      }
      case "swap-one-anime": {
        if (invoked) break;
        const own = S.itemsFor(ui.game, pid).filter((item) => item.index !== index);
        if (own.length) {
          const target = own[Math.floor(Math.random() * own.length)];
          const replacement = exchangePoolChar((candidate) => candidate.anime === target.opening.anime, target.index);
          if (replacement) {
            logHistory({ type: "swap", pid, name: `${target.opening.name || target.opening.title || ""} → ${replacement.name || ""}`, anime: target.opening.anime || "", round: target.index + 1, label: ability.label });
            ui.game.openings[target.index] = { ...replacement };
          }
        }
        break;
      }
      case "transform-own": {
        if (invoked) break;
        const own = S.itemsFor(ui.game, pid).filter((item) => (
          item.index !== index && !ui.protectedIds[pid].includes(String(item.opening.id))
        ));
        if (own.length) {
          const target = own[Math.floor(Math.random() * own.length)];
          const minStarsNow = paramOf(ability, "minStars") ?? 1;
          const replacement = exchangePoolChar((candidate) => {
            const charIndex = characterIndexById.get(String(candidate.id));
            return charIndex !== undefined && baseStarsForIndex(charIndex) >= minStarsNow;
          }, target.index);
          if (replacement) {
            logHistory({ type: "transform", pid, name: `${target.opening.name || target.opening.title || ""} → ${replacement.name || ""}`, anime: replacement.anime || "", round: target.index + 1, label: ability.label });
            ui.game.openings[target.index] = { ...replacement };
          }
        }
        break;
      }
      case "steal-one-star-men": {
        const rivals = S.itemsFor(ui.game, rival).filter(({ opening }) => (
          baseStars(opening) <= (paramOf(ability, "maxStars") ?? 2)
        ));
        rivals.forEach((item) => {
          moveCardResult(item.result, pid);
          item.result.stolenMakima = true;
          item.result.slotFreed = true;
          recordSlotLoss(rival, pid, item.opening, round, ability.label);
        });
        rivals.forEach((item) => grantAiOnJoin(pid, item.opening));
        if (rivals.length) logHistory({ type: "makima", pid, targetPid: rival, name: `${rivals.length} carta(s) de 1-${paramOf(ability, "maxStars") ?? 2}★`, round, label: ability.label });
        break;
      }
      case "invoke-random": {
        const replacement = poolInvokeCandidate() || randomPoolChar(null, index);
        if (replacement) {
          pushInvoked(pid, { ...replacement });
          grantAiOnJoin(pid, replacement);
          logHistory({ type: "invoke", pid, name: replacement.name || "", anime: replacement.anime || "", round, label: ability.label });
          fireJoinEffects(pid, replacement);
        }
        break;
      }
      case "invoke-random-1star": {
        const candidates = characterCatalog.filter((character) => {
          const charIndex = characterIndexById.get(String(character.id));
          return charIndex !== undefined && baseStarsForIndex(charIndex) === 1 && Boolean(abilityFor(character)) && !alreadySummonedOrOwned(character.id);
        });
        if (candidates.length) {
          const replacement = candidates[Math.floor(Math.random() * candidates.length)];
          pushInvoked(pid, { ...replacement });
          grantAiOnJoin(pid, replacement);
          logHistory({ type: "invoke", pid, name: replacement.name || "", anime: replacement.anime || "", round, label: ability.label });
          fireJoinEffects(pid, replacement);
        }
        break;
      }
      case "invoke-same-anime": {
        invokeSameAnime(pid, entry, invoked ? undefined : index, round, ability);
        break;
      }
      case "ally-random-buff": {
        allyRandomBuff(pid, ability, round, result, invoked);
        break;
      }
      case "invoke-pochita": {
        const pochita = characterCatalog.find((character) => String(character.id) === ID.pochita);
        if (pochita && !alreadySummonedOrOwned(ID.pochita)) {
          pushInvoked(pid, { ...pochita });
          grantAiOnJoin(pid, pochita);
          fireJoinEffects(pid, pochita);
          logHistory({ type: "invoke", pid, name: pochita.name || "Pochita", anime: pochita.anime || "", round, label: ability.label });
        }
        break;
      }
      case "impossible-jump": {
        const kuroko = characterCatalog.find((character) => String(character.id) === "mal-18769");
        if (kuroko && !alreadySummonedOrOwned("mal-18769")) {
          pushInvoked(pid, { ...kuroko });
          grantAiOnJoin(pid, kuroko);
          fireJoinEffects(pid, kuroko);
          logHistory({ type: "invoke", pid, name: kuroko.name || "Kuroko", anime: kuroko.anime || "", round, label: ability.label });
        }
        break;
      }
      case "panda-to-invoked": {
        if (invoked) break;
        result.movedFrom = pid;
        result.slotFreed = true;
        moveCardResult(result, pid);
        logHistory({ ...base, type: "panda-invoked" });
        showToast(`🐼 ${name} pasa a tus invocaciones (sin hueco).`);
        break;
      }
      case "quint-to-invoked": {
        if (invoked) break;
        result.movedFrom = pid;
        result.slotFreed = true;
        moveCardResult(result, pid);
        logHistory({ ...base, type: "quint-invoked" });
        showToast(`🌸 ${name} pasa a tus invocaciones (2★ base, sin hueco).`);
        break;
      }
      case "enter-as-invoked": {
        if (invoked) break;
        result.movedFrom = pid;
        result.slotFreed = true;
        moveCardResult(result, pid);
        logHistory({ ...base, type: "invoked-join" });
        showToast(`🦀 ${name} pasa a tus invocaciones (sin hueco).`);
        break;
      }
      case "chopper-aura": {
        if (invoked) break;
        result.movedFrom = pid;
        result.slotFreed = true;
        moveCardResult(result, pid);
        logHistory({ ...base, type: "invoked-join" });
        showToast(`🩺 ${name} pasa a tus invocaciones (sin hueco).`);
        break;
      }
      case "invoke-zerotwo": {
        const zeroTwo = characterCatalog.find((character) => String(character.id) === ID.zeroTwo);
        if (zeroTwo && !alreadySummonedOrOwned(ID.zeroTwo)) {
          pushInvoked(pid, { ...zeroTwo });
          grantAiOnJoin(pid, zeroTwo);
          fireJoinEffects(pid, zeroTwo);
          logHistory({ type: "invoke", pid, name: zeroTwo.name || "Zero Two", anime: zeroTwo.anime || "", round, label: ability.label });
        }
        break;
      }
      case "invoke-quints": {
        const count = Math.max(0, Math.floor(paramOf(ability, "count") ?? 2));
        const restQuint = ID.quints.filter((qid) => !alreadySummonedOrOwned(qid));
        const picks = [];
        while (picks.length < count && restQuint.length) picks.push(restQuint.splice(Math.floor(Math.random() * restQuint.length), 1)[0]);
        picks.forEach((qid) => {
          const quint = characterCatalog.find((character) => String(character.id) === qid);
          if (!quint) return;
          pushInvoked(pid, { ...quint });
          grantAiOnJoin(pid, quint);
          fireJoinEffects(pid, quint);
          logHistory({ type: "invoke", pid, name: quint.name || "", anime: quint.anime || "", round, label: ability.label });
        });
        if (picks.length) showToast(`🎓 Fuutarou invoca a ${picks.length} quintilliza(s) al azar.`);
        break;
      }
      case "summon-miyuki": {
        const miyuki = characterCatalog.find((character) => String(character.id) === ID.miyuki);
        if (miyuki && !alreadySummonedOrOwned(ID.miyuki)) {
          const targetPid = Number(result.price || 0) < (paramOf(ability, "threshold") ?? 15) ? 1 - pid : pid;
          pushInvoked(targetPid, { ...miyuki });
          grantAiOnJoin(targetPid, miyuki);
          fireJoinEffects(targetPid, miyuki);
          logHistory({ type: "miyuki-summon", pid, targetPid, name: miyuki.name || "Miyuki Shirogane", anime: miyuki.anime || "", round, label: ability.label });
        }
        break;
      }
      case "zerotwo-coin-kill": {
        zerotwoJoin(pid, entry, result);
        break;
      }
      case "ichigo-mana-drain": {
        if (!hasUsedOnce(result, "ichigo-mana-drain")) {
          markUsedOnce(result, "ichigo-mana-drain");
          const amount = Math.max(0, Math.floor(paramOf(ability, "amount") ?? 1));
          if (!isUnlimited(rival)) ui.game.mana[rival] = Math.max(0, ui.game.mana[rival] - amount);
          logHistory({ ...base, type: "ichigo-drain", targetPid: rival, amount });
          showToast(`💜 ${ability.label}: el rival pierde ${amount} de maná.`);
        }
        break;
      }
      case "mana-surge": {
        if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
        if (!Array.isArray(ui.game.maxMana)) ui.game.maxMana = [3, 3];
        const maxUp = paramOf(ability, "maxMana") ?? 2;
        const refill = paramOf(ability, "refill") ?? 2;
        ui.game.maxMana[pid] = Number(ui.game.maxMana[pid] || 3) + maxUp;
        ui.game.mana[pid] = Number(ui.game.mana[pid] || 0) + refill;
        logHistory({ ...base, type: "mana-max", amount: maxUp });
        break;
      }
      case "irina-steal-max": {
        const rivalPid = 1 - pid;
        const stealAmount = Math.max(0, Math.floor(paramOf(ability, "amount") ?? 1));
        const rivalMaxNow = Math.max(0, Math.floor(Number(ui.game.maxMana[rivalPid])) || 0);
        const actuallyStolen = Math.min(stealAmount, rivalMaxNow);
        if (actuallyStolen > 0) {
          ui.game.maxMana[rivalPid] = rivalMaxNow - actuallyStolen;
          ui.game.mana[rivalPid] = Math.min(Math.max(0, Math.floor(Number(ui.game.mana[rivalPid])) || 0), rivalMaxNow - actuallyStolen);
          ui.game.maxMana[pid] = (Math.max(0, Math.floor(Number(ui.game.maxMana[pid])) || 0)) + actuallyStolen;
          logHistory({ ...base, type: "irina-steal", targetPid: rivalPid, amount: actuallyStolen });
          showToast(`💋 ${ability.label}: robas ${actuallyStolen} de maná máximo al rival.`);
        }
        break;
      }
      case "double-money": {
        const saldo = S.saldoBefore(ui.game, pid, ui.game.results.length);
        if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += Math.max(0, saldo);
        break;
      }
      case "bonus2-next":
        ui.bonusNext[pid] = paramOf(ability, "points") ?? 2;
        ui.bonusNextLabel[pid] = "Geass";
        break;
      case "coin-steal-stars": {
        rollCoinStealStars(pid, entry, round, result);
        break;
      }
      case "shield-burst": {
        if (Number(paramOf(ability, "shield")) > 0) result.shield = true;
        break;
      }
      case "mana-invoke-same-anime": {
        grantMaxManaUp(pid, ability, entry, round);
        invokeSameAnime(pid, entry, invoked ? undefined : index, round, ability);
        break;
      }
      case "todoroki-coin": {
        const todorokiHeads = Math.random() < 0.5;
        showCoinAnim(todorokiHeads);
        if (todorokiHeads) {
          const todorokiStars = paramOf(ability, "stars") ?? 2;
          addCardStars(entry, pid, result, todorokiStars);
          logHistory({ type: "todoroki-coin", pid, name, anime: entry.anime || "", round, label: ability.label, heads: true, amount: todorokiStars });
          showToast(`❄️🔥 ${ability.label}: ¡cara! Todoroki gana +${todorokiStars}★.`);
        } else {
          const todorokiMax = paramOf(ability, "maxGain") ?? 1;
          ui.game.maxMana[pid] = (ui.game.maxMana[pid] || 0) + todorokiMax;
          logHistory({ type: "todoroki-coin", pid, name, anime: entry.anime || "", round, label: ability.label, heads: false, amount: todorokiMax });
          showToast(`❄️🔥 ${ability.label}: cruz. Ganas +${todorokiMax} de maná máximo.`);
        }
        break;
      }
      case "half-fire-next":
        ui.discountNext[pid] = paramOf(ability, "discount") ?? 1;
        ui.bonusNext[pid] = paramOf(ability, "points") ?? 1;
        ui.bonusNextLabel[pid] = "Ambidextro";
        break;
      case "dice-points": {
        const sides = Math.max(2, Math.floor(paramOf(ability, "sides") ?? 6));
        const diceCount = Math.max(1, Math.floor(paramOf(ability, "dice") ?? 1));
        let roll = 0;
        for (let d = 0; d < diceCount; d += 1) roll += 1 + Math.floor(Math.random() * sides);
        addCardStars(entry, pid, result, roll);
        showDiceAnim(roll, `🎲 ${name || entry.name || "Dado"}: +${roll} ★`);
        logHistory({ type: "dice", pid, name, round, roll, sides, dice: diceCount, label: ability.label });
        const selfBurn = Math.max(0, Math.floor(paramOf(ability, "selfBurn") ?? 0));
        if (selfBurn > 0 && result && !result.destroyed) {
          if (invoked) {
            result.burnTurns = selfBurn;
            logHistory({ ...base, type: "burned", targetPid: pid });
          } else if (index !== null && index !== undefined) {
            markBurned({ kind: "slot", owner: pid, index }, pid, pid, ability.label, round);
          }
        }
        break;
      }
      case "crush-one-stars-on-enter": {
        const purgeTargets = [];
        S.itemsFor(ui.game, rival).forEach(({ opening, result: rivalResult, index: rivalIndex }) => {
          if (!rivalResult || rivalResult.destroyed || isUntargetable(opening, rivalResult)) return;
          if (cardStars(opening, rival, rivalResult) === 1) purgeTargets.push({ kind: "slot", opening, result: rivalResult });
        });
        (ui.invoked[rival] || []).forEach((entryInv, invIdx) => {
          if (!entryInv || entryInv.destroyed || isUntargetable(entryInv)) return;
          if (cardStars(entryInv, rival, invokedCardPseudo(entryInv)) === 1) purgeTargets.push({ kind: "invoked", invokedIndex: invIdx, opening: entryInv });
        });
        purgeTargets.forEach((target) => {
          const destroyed = target.kind === "invoked"
            ? damageInvokedStars(rival, target.invokedIndex, 1)
            : damageCardStars(target.opening, rival, target.result, 1);
          logHistory({ type: "one-star-purge", pid, targetPid: rival, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round, label: ability.label, destroyed: Boolean(destroyed) });
        });
        if (purgeTargets.length) showToast(`⚔️ ${ability.label}: ${purgeTargets.length} carta(s) rival(es) de 1★ reciben el golpe.`);
        break;
      }
      case "ally-random-spread": {
        const spread = Math.max(0, Math.floor(paramOf(ability, "stars") ?? 6));
        const pool = [];
        S.itemsFor(ui.game, pid).forEach(({ opening, result: allyResult, index: allyIndex }) => {
          if (allyResult && !allyResult.destroyed) pool.push({ kind: "slot", index: allyIndex, opening, result: allyResult });
        });
        (ui.invoked[pid] || []).forEach((entryInv, invIdx) => {
          if (entryInv && !entryInv.destroyed) pool.push({ kind: "invoked", invokedIndex: invIdx, opening: entryInv });
        });
        if (!pool.length || spread <= 0) break;
        for (let k = 0; k < spread; k += 1) {
          const pick = pool[Math.floor(Math.random() * pool.length)];
          if (pick.kind === "invoked") addInvokedStars(pid, pick.invokedIndex, 1);
          else addCardStars(pick.opening, pid, pick.result, 1);
        }
        logHistory({ type: "ally-buff", pid, name, anime: entry.anime || "", round, amount: spread, label: ability.label });
        showToast(`✨ ${ability.label}: reparte ${spread}★ entre tus aliados.`);
        break;
      }
      case "protect-self": {
        const selfId = String(entry.id);
        if (!ui.protectedIds[pid].includes(selfId)) ui.protectedIds[pid].push(selfId);
        logHistory({ type: "protect", pid, name, anime: entry.anime || "", round, label: ability.label });
        break;
      }
      case "shield-ally-choice": {
        const sourceIndex = !invoked && index !== null && index !== undefined ? index : null;
        const candidates = S.itemsFor(ui.game, pid).filter(({ result: allyResult, index: allyIndex }) => allyResult && !allyResult.destroyed && allyResult.winner === pid && !isMovedResult(allyResult) && allyIndex !== sourceIndex);
        if (candidates.length) {
          ui.targeting = { pid, effect: "shield-ally-choice", label: ability.label, desc: ability.desc || "", sourceId: ability.id, sourceIndex };
          showToast(`🛡️ ${ability.label}: elige un aliado para darle un escudo.`);
          openHistory();
        }
        break;
      }
      case "enter-taunt": {
        if (result && !result.destroyed) {
          result.taunt = true;
          logHistory({ type: "taunt", pid, targetPid: pid, name, anime: entry.anime || "", round, label: ability.label });
          showToast(`😡 ${ability.label}: «${name}» provoca a los rivales mientras esté viva.`);
        }
        break;
      }
      case "dice-money": {
        rollDiceMoneyAuto(pid, entry, round);
        break;
      }
      case "dice-stars": {
        rollDiceStarsAuto(pid, entry, round, result);
        break;
      }
      case "refund-on-win": {
        ui.refundNext[pid] = paramOf(ability, "percent") ?? 50;
        logHistory({ type: "refund-next", pid, name, round, amount: ui.refundNext[pid], label: ability.label });
        break;
      }
      case "minus1-rival-men": {
        const men = S.itemsFor(ui.game, rival).filter(({ opening }) => opening.gender === "Male");
        men.forEach(({ opening, result: rivalResult }) => damageCardStars(opening, rival, rivalResult, paramOf(ability, "points") ?? 1));
        break;
      }
      case "star-drain-all-enemies": {
        S.itemsFor(ui.game, rival).slice().forEach(({ opening, result: rivalResult }) => {
          if (rivalResult.destroyed || isUntargetable(opening, rivalResult) || isMarcoCard(opening)) return;
          damageCardStars(opening, rival, rivalResult, 1);
        });
        (ui.invoked[rival] || []).slice().forEach((entryInv) => {
          const idxNow = (ui.invoked[rival] || []).indexOf(entryInv);
          if (idxNow < 0 || entryInv.destroyed || isImmortal(entryInv) || isUntargetable(entryInv)) return;
          if (isMarcoCard(entryInv)) return;
          if (absorbInvokedHit(rival, idxNow)) return;
          const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
          const starsNow = cardStars(entryInv, rival, pseudo);
          if (starsNow - 1 <= 0) destroyInvokedAt(rival, idxNow, starsNow);
          else if (isSanjiCard(entryInv, pseudo)) ui.invoked[rival][idxNow] = { ...entryInv, starDelta: Number(entryInv.starDelta || 0) - 1 };
          else ui.invoked[rival][idxNow] = { ...entryInv, stars: (Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entryInv, rival, pseudo)) - 1 };
        });
        break;
      }
      case "steal-5-euros": {
        const rivalSaldo = S.saldoBefore(ui.game, rival, ui.game.results.length);
        const stolen = Math.min(paramOf(ability, "amount") ?? 5, Math.max(0, rivalSaldo));
        if (Array.isArray(ui.game.moneyBonus) && stolen) {
          ui.game.moneyBonus[pid] += stolen;
          ui.game.moneyBonus[rival] -= stolen;
        }
        logHistory({ type: "steal-5", pid, targetPid: rival, name, round, amount: stolen, label: ability.label });
        break;
      }
      case "explosion-both": {
        const canHitUntargetable = Number(paramOf(ability, "canHitUntargetable")) > 0;
        const candidates = [
          ...deletableItems(pid, false, canHitUntargetable).map((item) => ({ item, owner: rival })),
          ...S.itemsFor(ui.game, pid)
            .filter((item) => item.index !== index && !ui.protectedIds[pid].includes(String(item.opening.id)))
            .map((item) => ({ item, owner: pid })),
        ];
        if (candidates.length) {
          const pick = candidates[Math.floor(Math.random() * candidates.length)];
          clearWonResult(pick.item.result);
          logHistory({ type: "explosion", pid, targetPid: pick.owner, name: pick.item.opening.name || pick.item.opening.title || "", anime: pick.item.opening.anime || "", round: pick.item.index + 1, label: ability.label });
        }
        break;
      }
      case "coin-toss": {
        const heads = Math.random() < 0.5;
        logHistory({ ...base, type: "coin", coin: heads ? "cara" : "cruz" });
        if (heads) {
          ui.targeting = { pid, effect: "coin-delete", label: ability.label, desc: ability.desc || "", coin: "cara" };
          showToast("🪙 Cara: elige una carta del rival para eliminarla.");
          openHistory();
        } else {
          showToast("🪙 Cruz: no pasa nada.");
        }
        break;
      }
      case "emperor-eye": {
        const spread = Math.max(0, Math.floor(paramOf(ability, "spread") ?? 5));
        const allies = ownJoinItems(pid, result, invoked).filter(({ result: allyResult }) => !allyResult.destroyed);
        if (allies.length && spread > 0) {
          for (let i = 0; i < spread; i += 1) {
            const ally = allies[i % allies.length];
            addCardStars(ally.opening, pid, ally.result, 1);
          }
        }
        break;
      }
      case "zona": {
        const aomineResult = invoked ? result : (S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === String(entry.id)) || {}).result;
        if (!aomineResult || (ability.limit === "oncePerGame" && hasUsedOnce(aomineResult, "zona"))) break;
        markUsedOnce(aomineResult, "zona");
        if (!Array.isArray(ui.zonaPending)) ui.zonaPending = [false, false];
        ui.zonaPending[1 - pid] = true; // la próxima carta del rival entra a la mitad
        break;
      }
      case "perfect-copy": {
        const kiseResult = invoked ? result : (S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === String(entry.id)) || {}).result;
        if (!kiseResult || (ability.limit === "oncePerGame" && hasUsedOnce(kiseResult, "perfect-copy"))) break;
        markUsedOnce(kiseResult, "perfect-copy");
        if (!Array.isArray(ui.perfectCopyArmed)) ui.perfectCopyArmed = [false, false];
        ui.perfectCopyArmed[pid] = true;
        break;
      }
      case "clean-destroyed": {
        let cleaned = 0;
        (ui.game.results || []).forEach((res, idx) => {
          if (res && res.destroyed) {
            ui.game.results[idx] = { winner: null, price: null, unsold: true };
            cleaned += 1;
          }
        });
        [0, 1].forEach((ownerPid) => {
          const list = ui.invoked[ownerPid] || [];
          const kept = list.filter((entryInv) => !entryInv.destroyed);
          cleaned += list.length - kept.length;
          ui.invoked[ownerPid] = kept;
        });
        if (cleaned) showToast(`🧹 ${ability.label}: ${cleaned} carta(s) eliminada(s) salen del tablero.`);
        break;
      }
      default:
        break; // conditional/combo/discard effects are derived or manual
    }
  }

  function snapshotAbilities() {
    const game = ui.game;
    return {
      mana: game && Array.isArray(game.mana) ? [...game.mana] : [3, 3],
      maxMana: game && Array.isArray(game.maxMana) ? [...game.maxMana] : [3, 3],
      moneyBonus: game && Array.isArray(game.moneyBonus) ? [...game.moneyBonus] : [0, 0],
      teamBonusSlots: game && Array.isArray(game.teamBonusSlots) ? [...game.teamBonusSlots] : [0, 0],
      slotLoss: game && Array.isArray(game.slotLoss) ? [...game.slotLoss] : [0, 0],
      planetDestroyed: game ? Boolean(game.planetDestroyed) : false,
      maxItems: game ? game.maxItems : undefined,
      instantWinner: game ? game.instantWinner : undefined,
      finished: game ? Boolean(game.finished) : false,
      openings: game && Array.isArray(game.openings) ? [...game.openings] : [],
      invoked: (ui.invoked || [[], []]).map((list) => (list || []).map((entryInv) => ({ ...entryInv }))),
      protectedIds: (ui.protectedIds || [[], []]).map((list) => [...(list || [])]),
      pendingAbilities: (ui.pendingAbilities || [[], []]).map((list) => [...(list || [])]),
      turnActive: ui.turnActive ?? null,
      turnPassed: [...(ui.turnPassed || [false, false])],
      turnRound: ui.turnRound ?? -1,
      silenced: [...(ui.silenced || [false, false])],
      manualCostPlus: [...(ui.manualCostPlus || [0, 0])],
      nextPurchaseStarPenalty: [...(ui.nextPurchaseStarPenalty || [0, 0])],
      zonaPending: [...(ui.zonaPending || [false, false])],
      perfectCopyArmed: [...(ui.perfectCopyArmed || [false, false])],
      perfectCopyQueue: (ui.perfectCopyQueue || [null, null]).map((copy) => (copy ? { ...copy } : copy)),
      activeInfinite: [...ui.activeInfinite],
      activeDouble: [...ui.activeDouble],
      peekNext: [...ui.peekNext],
      ulquiorraPeek: [...ui.ulquiorraPeek],
      negateArmed: [...ui.negateArmed],
      bonusNext: [...ui.bonusNext],
      bonusNextLabel: [...(ui.bonusNextLabel || ["", ""])],
      discountNext: [...ui.discountNext],
      refundNext: [...ui.refundNext],
      results: game && Array.isArray(game.results) ? game.results.map((r) => (r ? JSON.parse(JSON.stringify(r)) : r)) : [],
    };
  }

  function restoreAbilitySnapshot(index) {
    const snap = ui.abilitySnapshots && ui.abilitySnapshots[index];
    if (!snap || !ui.game) return;
    ui.game.mana = [...snap.mana];
    ui.game.maxMana = Array.isArray(snap.maxMana) ? [...snap.maxMana] : [3, 3];
    ui.game.moneyBonus = [...snap.moneyBonus];
    ui.game.teamBonusSlots = [...snap.teamBonusSlots];
    ui.game.slotLoss = Array.isArray(snap.slotLoss) ? [Number(snap.slotLoss[0]) || 0, Number(snap.slotLoss[1]) || 0] : [0, 0];
    ui.game.planetDestroyed = Boolean(snap.planetDestroyed);
    if (snap.maxItems !== undefined) ui.game.maxItems = snap.maxItems;
    ui.game.instantWinner = snap.instantWinner;
    ui.game.finished = Boolean(snap.finished);
    if (Array.isArray(snap.openings) && snap.openings.length) ui.game.openings = [...snap.openings];
    ui.invoked = snap.invoked.map((list) => (list || []).map((entryInv) => ({ ...entryInv })));
    ui.protectedIds = snap.protectedIds.map((list) => [...list]);
    ui.pendingAbilities = snap.pendingAbilities.map((list) => [...list]);
    ui.turnActive = snap.turnActive === 0 || snap.turnActive === 1 ? snap.turnActive : null;
    ui.turnPassed = Array.isArray(snap.turnPassed) ? [Boolean(snap.turnPassed[0]), Boolean(snap.turnPassed[1])] : [false, false];
    ui.turnRound = Number.isInteger(snap.turnRound) ? snap.turnRound : -1;
    ui.silenced = Array.isArray(snap.silenced) ? [Boolean(snap.silenced[0]), Boolean(snap.silenced[1])] : [false, false];
    ui.manualCostPlus = Array.isArray(snap.manualCostPlus) ? [Number(snap.manualCostPlus[0]) || 0, Number(snap.manualCostPlus[1]) || 0] : [0, 0];
    ui.nextPurchaseStarPenalty = Array.isArray(snap.nextPurchaseStarPenalty) ? [Number(snap.nextPurchaseStarPenalty[0]) || 0, Number(snap.nextPurchaseStarPenalty[1]) || 0] : [0, 0];
    ui.zonaPending = Array.isArray(snap.zonaPending) ? [Boolean(snap.zonaPending[0]), Boolean(snap.zonaPending[1])] : [false, false];
    ui.perfectCopyArmed = Array.isArray(snap.perfectCopyArmed) ? [Boolean(snap.perfectCopyArmed[0]), Boolean(snap.perfectCopyArmed[1])] : [false, false];
    ui.perfectCopyQueue = Array.isArray(snap.perfectCopyQueue) ? snap.perfectCopyQueue.map((copy) => (copy ? { ...copy } : null)) : [null, null];
    ui.activeInfinite = [...snap.activeInfinite];
    ui.activeDouble = [...snap.activeDouble];
    ui.peekNext = [...snap.peekNext];
    ui.ulquiorraPeek = [...snap.ulquiorraPeek];
    ui.negateArmed = [...snap.negateArmed];
    ui.bonusNext = [...snap.bonusNext];
    ui.bonusNextLabel = [...snap.bonusNextLabel];
    ui.discountNext = [...snap.discountNext];
    ui.refundNext = [...snap.refundNext];
    if (Array.isArray(snap.results)) ui.game.results = snap.results.map((r) => (r ? JSON.parse(JSON.stringify(r)) : r));
  }

  function clearResultsFrom(startIndex) {
    if (!ui.game) return;
    for (let i = startIndex; i < ui.game.results.length; i += 1) {
      S.clearResult(ui.game, i);
      ui.game.bids[i] = ui.game.mode === "blind" ? [0, 0] : [1, 1];
    }
    ui.historyLog = ui.historyLog.filter((entry) => !entry.round || entry.round <= startIndex);
    if (ui.abilitySnapshots) ui.abilitySnapshots.length = startIndex;
    resetBlindInputs();
  }

  function aliveWithEffect(pid, effect) {
    if (!ui.game) return null;
    const slot = S.itemsFor(ui.game, pid).find(({ opening, result }) => !result.destroyed && (hasEffect(opening, effect) || result.copiedPassive === effect));
    if (slot) return slot;
    return (ui.invoked[pid] || []).find((entry) => entry && !entry.destroyed && (hasEffect(entry, effect) || entry.copiedPassive === effect)) || null;
  }
  function endOfRoundStates(game, index) {
    const round = index + 1;
    // 1) Pasivas de maná por ronda (Roxy): +1 de maná máximo por ronda mientras esté viva.
    for (let owner = 0; owner < 2; owner += 1) {
      const roxy = aliveWithEffect(owner, "max-mana-per-round");
      if (!roxy) continue;
      if (!Array.isArray(game.maxMana)) game.maxMana = [3, 3];
      if (!Array.isArray(game.mana)) game.mana = [3, 3];
      game.maxMana[owner] = Number(game.maxMana[owner] || 0) + 1;
      game.mana[owner] = Math.min(game.maxMana[owner], Number(game.mana[owner] || 0) + 1);
      const roxyName = roxy.opening ? (roxy.opening.name || roxy.opening.title || "") : (roxy.name || "");
      const roxyAnime = roxy.opening ? (roxy.opening.anime || "") : (roxy.anime || "");
      logHistory({ type: "mana-max", pid: owner, name: roxyName, anime: roxyAnime, round, amount: 1, label: (abilityFor(roxy.opening || roxy) || {}).label || "Aprendiz de maga" });
    }
    // 2) Aura de Chopper: cura el veneno de todas las cartas vivas aliadas (huecos + invocadas).
    for (let owner = 0; owner < 2; owner += 1) {
      if (!aliveWithEffect(owner, "chopper-aura")) continue;
      for (let i = 0; i < game.results.length; i += 1) {
        const result = game.results[i];
        if (!result || result.winner !== owner || result.destroyed || !result.poisoned) continue;
        result.poisoned = false;
        const opening = game.openings[i] || {};
        logHistory({ type: "poison-cured", pid: owner, targetPid: owner, name: opening.name || opening.title || "", anime: opening.anime || "", round, label: "Médico de a bordo" });
      }
      (ui.invoked[owner] || []).forEach((entry, idx) => {
        if (!entry || entry.destroyed || !entry.poisoned) return;
        ui.invoked[owner][idx] = { ...entry, poisoned: false };
        logHistory({ type: "poison-cured", pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round, label: "Médico de a bordo" });
      });
    }
    // 3) Veneno: -1★ por ronda, mínimo 1★ (nunca destruye); termina al llegar a 1★.
    for (let owner = 0; owner < 2; owner += 1) {
      for (let i = 0; i < game.results.length; i += 1) {
        const result = game.results[i];
        const opening = game.openings[i];
        if (!result || !opening || result.winner !== owner || result.destroyed || !result.poisoned) continue;
        const starsNow = cardStars(opening, owner, result);
        if (starsNow <= 1) {
          result.poisoned = false;
          logHistory({ type: "poison-end", pid: owner, targetPid: owner, name: opening.name || opening.title || "", anime: opening.anime || "", round });
          continue;
        }
        const loss = isMarcoCard(opening) ? 0 : 1;
        if (loss) addCardStars(opening, owner, result, -1);
        const starsAfter = cardStars(opening, owner, result);
        logHistory({ type: "poison-tick", pid: owner, targetPid: owner, name: opening.name || opening.title || "", anime: opening.anime || "", round, amount: loss });
        if (starsAfter <= 1) {
          result.poisoned = false;
          logHistory({ type: "poison-end", pid: owner, targetPid: owner, name: opening.name || opening.title || "", anime: opening.anime || "", round });
        }
      }
      for (let idx = 0; idx < (ui.invoked[owner] || []).length; idx += 1) {
        const entry = ui.invoked[owner][idx];
        if (!entry || entry.destroyed || !entry.poisoned) continue;
        const pseudo = invokedCardPseudo(entry);
        const starsNow = cardStars(entry, owner, pseudo);
        if (starsNow <= 1) {
          ui.invoked[owner][idx] = { ...entry, poisoned: false };
          logHistory({ type: "poison-end", pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round });
          continue;
        }
        const loss = isMarcoCard(entry) ? 0 : 1;
        if (loss) {
          if (isSanjiCard(entry, pseudo)) ui.invoked[owner][idx] = { ...entry, starDelta: Number(entry.starDelta || 0) - 1 };
          else {
            const base = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
            ui.invoked[owner][idx] = { ...entry, stars: base - 1 };
          }
        }
        const updated = ui.invoked[owner][idx];
        const starsAfter = cardStars(updated, owner, invokedCardPseudo(updated));
        logHistory({ type: "poison-tick", pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round, amount: loss });
        if (starsAfter <= 1) {
          ui.invoked[owner][idx] = { ...updated, poisoned: false };
          logHistory({ type: "poison-end", pid: owner, targetPid: owner, name: entry.name || entry.title || "", anime: entry.anime || "", round });
        }
      }
    }
    // 4) Quemadura: -1★ por ronda durante burnTurns; sin mínimo, a 0★ se destruye
    // por el camino normal (clearWonResult / destroyInvokedAt).
    for (let owner = 0; owner < 2; owner += 1) {
      for (let i = 0; i < game.results.length; i += 1) {
        const result = game.results[i];
        const opening = game.openings[i];
        if (!result || !opening || result.winner !== owner || result.destroyed) continue;
        const turns = Number(result.burnTurns || 0);
        if (turns <= 0) continue;
        result.burnTurns = Math.max(0, turns - 1);
        const starsNow = cardStars(opening, owner, result);
        let destroyed = false;
        let loss = 0;
        if (!isMarcoCard(opening)) {
          if (starsNow <= 1) {
            destroyed = clearWonResult(result);
            if (destroyed) result.slotFreed = true;
          } else {
            addCardStars(opening, owner, result, -1);
            loss = 1;
          }
        }
        logHistory({ type: "burn-tick", pid: owner, targetPid: owner, name: opening.name || opening.title || "", anime: opening.anime || "", round, amount: loss, count: result.burnTurns, destroyed: Boolean(destroyed) });
      }
      for (let idx = 0; idx < (ui.invoked[owner] || []).length; idx += 1) {
        const entry = ui.invoked[owner][idx];
        if (!entry || entry.destroyed) continue;
        const turns = Number(entry.burnTurns || 0);
        if (turns <= 0) continue;
        ui.invoked[owner][idx] = { ...entry, burnTurns: Math.max(0, turns - 1) };
        const current = ui.invoked[owner][idx];
        const pseudo = invokedCardPseudo(current);
        const starsNow = cardStars(current, owner, pseudo);
        let destroyed = false;
        let loss = 0;
        if (!isMarcoCard(current)) {
          if (starsNow <= 1) {
            destroyed = destroyInvokedAt(owner, idx, starsNow);
          } else {
            if (isSanjiCard(current, pseudo)) ui.invoked[owner][idx] = { ...current, starDelta: Number(current.starDelta || 0) - 1 };
            else {
              const base = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(current, owner, pseudo);
              ui.invoked[owner][idx] = { ...current, stars: base - 1 };
            }
            loss = 1;
          }
        }
        const afterEntry = ui.invoked[owner][idx] || current;
        const remaining = Number(afterEntry.burnTurns || 0);
        logHistory({ type: "burn-tick", pid: owner, targetPid: owner, name: current.name || current.title || "", anime: current.anime || "", round, amount: loss, count: remaining, destroyed: Boolean(destroyed) });
      }
    }
    // 5) Planeta destruido (Freeza): cada ronda, un jugador al azar con huecos disponibles pierde 1 hueco permanente.
    if (game.planetDestroyed) {
      const candidates = [0, 1].filter((ownerPid) => S.maxItemsFor(game, ownerPid) > 0);
      if (candidates.length) {
        const pick = candidates[Math.floor(Math.random() * candidates.length)];
        if (!Array.isArray(game.slotLoss)) game.slotLoss = [0, 0];
        game.slotLoss[pick] = Math.max(0, Number(game.slotLoss[pick] || 0) + 1);
        logHistory({ type: "planet-slot", pid: pick, targetPid: pick, round, amount: 1 });
        showToast(`☄️ El planeta destruido se cobra un hueco de equipo de ${playerName(pick)}.`);
      }
    }
  }
  function onRoundResolved(index) {
    const game = ui.game;
    if (!game) return;
    const result = game.results[index];
    const entry = game.openings[index];
    const name = entry ? (entry.name || entry.title || "") : "";
    ui.abilitySnapshots[index] = snapshotAbilities();
    if (abilitiesActive()) {
      // Last round's infinite/peek are consumed now; new grants may re-arm them.
      ui.activeInfinite = [false, false];
      ui.peekNext = [false, false];
      ui.ulquiorraPeek = [null, null];
    }
    if (result.winner !== null && result.winner !== undefined) {
      if (abilitiesActive()) {
        if (ui.activeDouble[result.winner]) {
          result.doublePoints = true;
          result.doubleMult = doubleMultFor(result.winner);
          ui.activeDouble[result.winner] = false;
          const wonId = String(entry.id);
          if (!ui.protectedIds[result.winner].includes(wonId)) ui.protectedIds[result.winner].push(wonId);
        }
        if (ui.bonusNext[result.winner]) {
          result.bonusPoints = Number(result.bonusPoints || 0) + Number(ui.bonusNext[result.winner] || 0);
          ui.bonusNext[result.winner] = 0;
          ui.bonusNextLabel[result.winner] = "";
        }
        if (ui.refundNext[result.winner]) {
          const refundPct = Math.min(100, Math.max(0, Number(ui.refundNext[result.winner]) || 0));
          if (refundPct > 0) result.price = Math.max(0, Math.floor(Number(result.price || 0) * (100 - refundPct) / 100));
          ui.refundNext[result.winner] = 0;
        }
        if (ui.discountNext[result.winner]) {
          result.price = Math.max(0, Number(result.price || 0) - (Number(ui.discountNext[result.winner]) || 1));
          ui.discountNext[result.winner] = 0;
        }
        ensureCardStars(entry, result.winner, result);
        if (result.stars < 1) result.stars = 1;
        if (result.taunt === undefined) result.taunt = false;
        if (result.poisoned === undefined) result.poisoned = false;
        if (result.burnTurns === undefined) result.burnTurns = 0;
        if (Array.isArray(ui.nextPurchaseStarPenalty) && Number(ui.nextPurchaseStarPenalty[result.winner] || 0) > 0) {
          const penalty = Number(ui.nextPurchaseStarPenalty[result.winner]) || 0;
          ui.nextPurchaseStarPenalty[result.winner] = 0;
          const starsBeforePenalty = cardStars(entry, result.winner, result);
          const penaltyLoss = Math.min(penalty, Math.max(0, starsBeforePenalty - 1));
          if (penaltyLoss > 0) addCardStars(entry, result.winner, result, -penaltyLoss);
          logHistory({ type: "star-penalty", pid: result.winner, name, anime: entry.anime || "", round: index + 1, amount: penaltyLoss });
          if (penaltyLoss > 0) showToast(`🌟 «${name}» entra con ${penaltyLoss} estrella menos por Star Platinum.`);
        }
        if (Array.isArray(ui.zonaPending) && ui.zonaPending[result.winner]) {
          ui.zonaPending[result.winner] = false;
          const zonaStars = cardStars(entry, result.winner, result);
          const zonaHalf = Math.max(1, Math.floor(zonaStars / 2));
          if (zonaHalf < zonaStars) addCardStars(entry, result.winner, result, zonaHalf - zonaStars);
          showToast(`🌀 Zona: «${name}» entra con ${zonaHalf}★.`);
        }
        const abilityNow = abilityFor(entry);
        applyOnBuySpecial(result.winner, entry, abilityNow, result, index, index + 1, false);
        if (abilityNow && MANUAL_EFFECTS.has(abilityNow.effect)) {
          awardManualAbility(result.winner, entry, index, result);
        } else {
          applyAutoAbility(result.winner, entry, index, result);
        }
        grantAiOnJoin(result.winner, entry);
        grantZenitsuBonuses();
        if (collectionIds(result.winner).has(ID.chika)) {
          const chikaItem = S.itemsFor(game, result.winner).find(({ opening }) => String(opening.id) === ID.chika);
          if (chikaItem) {
            const chikaPoints = paramForEntry(chikaItem.opening, "points") ?? 1;
            addCardStars(chikaItem.opening, result.winner, chikaItem.result, chikaPoints);
            logHistory({ type: "chika", pid: result.winner, name: chikaItem.opening.name || "", round: index + 1, amount: chikaPoints });
          }
        }
      }
      logHistory({
        type: "buy", pid: result.winner, name, anime: entry.anime || "",
        price: result.price, round: index + 1,
        free: result.price === 0 && typeof result.bid === "number",
      });
    } else if (result.unsold) {
      logHistory({ type: "unsold", name, anime: entry.anime || "", round: index + 1 });
    }
    if (abilitiesActive()) {
      [0, 1].forEach((ownerPid) => {
        S.itemsFor(game, ownerPid)
          .filter(({ opening, result }) => !result.destroyed && (hasEffect(opening, "income-per-round-end") || result.copiedPassive === "income-per-round-end"))
          .forEach(({ opening, result }) => {
            const eurosNow = result.copiedPassive === "income-per-round-end" && !hasEffect(opening, "income-per-round-end") ? (result.copiedParams && result.copiedParams.euros !== undefined ? result.copiedParams.euros : 1) : (paramForEntry(opening, "euros") ?? 1);
            if (Array.isArray(game.moneyBonus)) game.moneyBonus[ownerPid] += eurosNow;
            logHistory({ type: "income-end", pid: ownerPid, name: opening.name || opening.title || "", anime: opening.anime || "", round: index + 1, amount: eurosNow, label: (abilityFor(opening) || {}).label || "" });
          });
      });
      [0, 1].forEach((ownerPid) => {
        S.itemsFor(game, ownerPid)
          .filter(({ opening, result }) => !result.destroyed && (hasEffect(opening, "rent-per-round") || result.copiedPassive === "rent-per-round"))
          .forEach(({ opening, result }) => {
            const rentAmount = result.copiedPassive === "rent-per-round" && !hasEffect(opening, "rent-per-round") ? (result.copiedParams && result.copiedParams.amount !== undefined ? result.copiedParams.amount : 1) : (paramForEntry(opening, "amount") ?? 1);
            const rivalSaldo = S.saldoBefore(game, 1 - ownerPid, index + 1);
            const stolenRent = Math.min(rentAmount, Math.max(0, rivalSaldo));
            if (Array.isArray(game.moneyBonus) && stolenRent) {
              game.moneyBonus[ownerPid] += stolenRent;
              game.moneyBonus[1 - ownerPid] -= stolenRent;
              logHistory({ type: "rent-steal", pid: ownerPid, targetPid: 1 - ownerPid, name: opening.name || opening.title || "", anime: opening.anime || "", round: index + 1, amount: stolenRent, label: (abilityFor(opening) || {}).label || "" });
            }
          });
      });
      [0, 1].forEach((ownerPid) => {
        const jinwoo = S.itemsFor(game, ownerPid).find(({ opening, result }) => !result.destroyed && (hasEffect(opening, "point-per-round-end") || result.copiedPassive === "point-per-round-end"));
        if (jinwoo) {
          const jinwooPoints = (abilityFor(jinwoo.opening) ? paramOf(abilityFor(jinwoo.opening), "points") : undefined) ?? (jinwoo.result.copiedParams && jinwoo.result.copiedParams.points !== undefined ? jinwoo.result.copiedParams.points : undefined) ?? 1;
          addCardStars(jinwoo.opening, ownerPid, jinwoo.result, jinwooPoints);
          logHistory({ type: "jinwoo-point", pid: ownerPid, name: jinwoo.opening.name || "", anime: jinwoo.opening.anime || "", round: index + 1, amount: jinwooPoints, label: (abilityFor(jinwoo.opening) || {}).label || "Monarca" });
          if (!jinwoo.result.shieldEver && cardStars(jinwoo.opening, ownerPid, jinwoo.result) >= 5) {
            jinwoo.result.shield = true;
            jinwoo.result.shieldEver = true;
            logHistory({ type: "jinwoo-shield", pid: ownerPid, name: jinwoo.opening.name || "", anime: jinwoo.opening.anime || "", round: index + 1, label: (abilityFor(jinwoo.opening) || {}).label || "Monarca" });
          }
        }
      });
      [0, 1].forEach((ownerPid) => grantPuckRegen(ownerPid));
      [0, 1].forEach((ownerPid) => {
        S.itemsFor(game, ownerPid)
          .filter(({ opening, result }) => !result.destroyed && (hasEffect(opening, "senku-mana-round") || result.copiedPassive === "senku-mana-round"))
          .forEach(({ opening, result }) => {
            const senkuCopied = result.copiedPassive === "senku-mana-round" && !hasEffect(opening, "senku-mana-round");
            const senkuAmount = senkuCopied ? (result.copiedParams && result.copiedParams.amount !== undefined ? result.copiedParams.amount : 1) : (paramForEntry(opening, "amount") ?? 1);
            const senkuCost = senkuCopied ? (result.copiedParams && result.copiedParams.cost !== undefined ? result.copiedParams.cost : 1) : (paramForEntry(opening, "cost") ?? 1);
            if (S.saldoBefore(game, ownerPid, index + 1) >= senkuCost) {
              if (!Array.isArray(game.maxMana)) game.maxMana = [3, 3];
              if (!Array.isArray(game.mana)) game.mana = [3, 3];
              game.maxMana[ownerPid] = (game.maxMana[ownerPid] || 0) + senkuAmount;
              game.mana[ownerPid] = Math.min(manaCapFor(ownerPid), (game.mana[ownerPid] || 0) + senkuAmount);
              game.moneyBonus[ownerPid] = (game.moneyBonus[ownerPid] || 0) - senkuCost;
              logHistory({ type: "senku-mana", pid: ownerPid, targetPid: ownerPid, name: opening.name || opening.title || "", anime: opening.anime || "", round: index + 1, amount: senkuAmount, cost: senkuCost, label: (abilityFor(opening) || {}).label || "" });
            }
          });
      });
      [0, 1].forEach((ownerPid) => {
        const yamiItem = S.itemsFor(game, ownerPid).find(({ opening, result }) => !result.destroyed && !result.exodiaDone && (hasEffect(opening, "exodia-pair") || result.copiedPassive === "exodia-pair"));
        if (!yamiItem) return;
        const byAnime = new Map();
        S.itemsFor(game, ownerPid).forEach(({ opening, result }) => {
          if (result.destroyed || String(opening.id) === String(yamiItem.opening.id)) return;
          const anime = opening.anime || "";
          if (!anime) return;
          byAnime.set(anime, (byAnime.get(anime) || 0) + 1);
        });
        const pairAnime = [...byAnime.entries()].find(([, count]) => count >= 2);
        if (!pairAnime) return;
        const exodiaStars = (yamiItem.result.copiedPassive === "exodia-pair" && !hasEffect(yamiItem.opening, "exodia-pair") ? (yamiItem.result.copiedParams && yamiItem.result.copiedParams.stars !== undefined ? yamiItem.result.copiedParams.stars : 10) : (paramForEntry(yamiItem.opening, "stars") ?? 10));
        yamiItem.result.exodiaDone = true;
        addCardStars(yamiItem.opening, ownerPid, yamiItem.result, exodiaStars);
        logHistory({ type: "exodia-pair", pid: ownerPid, name: yamiItem.opening.name || "", anime: pairAnime[0], round: index + 1, label: (abilityFor(yamiItem.opening) || {}).label || "Exodia", amount: exodiaStars });
        showToast(`👁️ Exodia: ¡${pairAnime[0]} en pareja! Yami Yuugi gana ${exodiaStars} estrellas.`);
      });
      endOfRoundStates(game, index);
    }
  }
  const GALLERY_EXCLUDED_KEY = "openingAuctionExcludedV1";
  const GALLERY_POOLS_KEY = "openingAuctionPoolsV1";
  const GALLERY_POOLS_LEGACY_KEY = "openingAuctionPullsV1";
  const IMAGE_CHOICES_KEY = "openingAuctionImageChoicesV1";
  const CONFIG_KEY = "openingAuctionConfigV1";
  const GAME_KEY = "openingAuctionGameV1";
  const AUTO_PASS_KEY = "openingAuctionAutoPassV1";

  function readStorage(key) {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function writeStorage(key, value) {
    try {
      localStorage.setItem(key, value);
      return true;
    } catch {
      return false;
    }
  }

  function removeStorage(key) {
    try {
      localStorage.removeItem(key);
      return true;
    } catch {
      return false;
    }
  }

  function loadAutoPassSetting() {
    const raw = readStorage(AUTO_PASS_KEY);
    return raw === null ? true : raw !== "0" && raw !== "false";
  }

  function saveAutoPassSetting(enabled) {
    writeStorage(AUTO_PASS_KEY, enabled ? "1" : "0");
  }

  function syncAutoPassUi() {
    if (els.configAutoPass) els.configAutoPass.checked = ui.autoPass !== false;
  }

  function loadImageChoices() {
    try {
      const saved = JSON.parse(readStorage(IMAGE_CHOICES_KEY) || "{}");
      return saved && typeof saved === "object" ? saved : {};
    } catch {
      return {};
    }
  }

  function saveImageChoices(choices) {
    return writeStorage(IMAGE_CHOICES_KEY, JSON.stringify(choices));
  }

  function loadExcluded() {
    try {
      return new Set(JSON.parse(readStorage(GALLERY_EXCLUDED_KEY) || "[]").map(String));
    } catch {
      return new Set();
    }
  }

  function persistPools() { try { writeStorage(GALLERY_POOLS_KEY, JSON.stringify(pools)); return true; } catch { return false; } } // autosave en este navegador; el horneado viaja en el archivo
  function loadPools() {
    const bakedPools = bakedEditorData.pools && typeof bakedEditorData.pools === "object" && !Array.isArray(bakedEditorData.pools) ? bakedEditorData.pools : {};
    let raw = readStorage(GALLERY_POOLS_KEY);
    if (raw === null) {
      const legacy = readStorage(GALLERY_POOLS_LEGACY_KEY);
      if (legacy !== null) raw = legacy; // adopción única desde la clave antigua de pulls
    }
    try {
      const saved = JSON.parse(raw || "{}");
      return { ...bakedPools, ...(saved && typeof saved === "object" ? saved : {}) };
    } catch {
      return bakedPools;
    }
  }

  const excluded = loadExcluded();
  const pools = loadPools();
  let detailCharacter = null;
  let detailChoice = null;
  let galleryReturnFocus = null;
  let detailReturnFocus = null;

  function saveExcluded() {
    writeStorage(GALLERY_EXCLUDED_KEY, JSON.stringify([...excluded]));
  }

  function setSelectValue(select, value) {
    if (!select) return;
    const wanted = String(value);
    if ([...select.options].some((option) => option.value === wanted)) select.value = wanted;
  }

  function loadSavedConfig() {
    try {
      const saved = JSON.parse(readStorage(CONFIG_KEY) || "null");
      return saved && typeof saved === "object" ? saved : null;
    } catch {
      return null;
    }
  }

  function applySavedConfig() {
    const saved = loadSavedConfig();
    if (!saved) return;
    if (Array.isArray(saved.names)) {
      saved.names.forEach((name, pid) => {
        if (els.playerInputs[pid] && typeof name === "string") els.playerInputs[pid].value = name;
      });
    }
    if (saved.starter === 1 || saved.starter === "1") ui.starter = 1;
    else if (saved.starter === "random") ui.starter = "random";
    else if (saved.starter === 0 || saved.starter === "0") ui.starter = 0;
    setSelectValue(els.configTheme, saved.theme);
    setSelectValue(els.configGender, saved.gender);
    setSelectValue(els.configPool, saved.pool);
    setSelectValue(els.configCatalog, saved.catalog);
    setSelectValue(els.configEra, saved.era);
    setSelectValue(els.configMode, saved.mode);
    setSelectValue(els.configOrder, saved.order);
    setSelectValue(els.configClip, saved.clip);
    if (Number.isInteger(saved.count) && saved.count >= 2 && saved.count <= 20) {
      els.configCount.value = String(saved.count);
    }
    if (Number.isInteger(saved.money) && saved.money >= 1 && saved.money <= 9999) {
      els.configMoney.value = String(saved.money);
    }
    if (els.configMana && Number.isInteger(saved.mana) && saved.mana >= 0 && saved.mana <= 9) {
      els.configMana.value = String(saved.mana);
    }
  }

  function saveConfig(config, names) {
    writeStorage(CONFIG_KEY, JSON.stringify({
      names,
      starter: ui.starter,
      theme: config.theme,
      gender: config.gender,
      pool: config.poolChoice,
      count: config.count,
      catalog: els.configCatalog.value,
      era: config.era,
      mode: config.gameMode,
      order: config.startOrder,
      clip: config.clipMode,
      money: config.startingMoney,
        mana: config.startingMana ?? 3,
    }));
  }

  function saveGame() {
    if (!ui.game || S.auctionOver(ui.game)) return;
    writeStorage(GAME_KEY, JSON.stringify({
      version: 1,
      savedAt: new Date().toISOString(),
      game: ui.game,
      ui: {
        theme: ui.theme,
        gender: ui.gender,
        era: ui.era,
        count: ui.count,
        catalogLimit: ui.catalogLimit,
        catalogAll: ui.catalogAll,
        clipMode: ui.clipMode,
        gameMode: ui.gameMode,
        startOrder: ui.startOrder,
        revealed: [...ui.revealed],
        clipStarts: [...ui.clipStarts.entries()],
        fixedPoolActive: ui.fixedPoolActive,
        historyLog: ui.historyLog,
        pendingAbilities: ui.pendingAbilities,
      turnActive: ui.turnActive ?? null,
      turnPassed: ui.turnPassed || [false, false],
      turnRound: ui.turnRound ?? -1,
        activeInfinite: ui.activeInfinite,
        activeDouble: ui.activeDouble,
        peekNext: ui.peekNext,
        ulquiorraPeek: ui.ulquiorraPeek,
        negateArmed: ui.negateArmed,
        invoked: ui.invoked,
        bonusNext: ui.bonusNext,
        bonusNextLabel: ui.bonusNextLabel,
        abilitySnapshots: ui.abilitySnapshots,
        silenced: ui.silenced || [false, false],
        manualCostPlus: ui.manualCostPlus || [0, 0],
        nextPurchaseStarPenalty: ui.nextPurchaseStarPenalty || [0, 0],
        zonaPending: ui.zonaPending || [false, false],
        perfectCopyArmed: ui.perfectCopyArmed || [false, false],
        perfectCopyQueue: (ui.perfectCopyQueue || [null, null]).map((copy) => (copy ? { ...copy } : copy)),
    discountNext: ui.discountNext,
    refundNext: ui.refundNext,

        protectedIds: ui.protectedIds,
      },
    }));
  }

  function clearGameSave() {
    removeStorage(GAME_KEY);
  }

  function validGameSave(saved) {
    if (!saved || saved.version !== 1 || !saved.game || !saved.ui) return false;
    const game = saved.game;
    const state = saved.ui;
    if (!Array.isArray(game.players) || game.players.length !== 2) return false;
    if (!game.players.every((player) => player && typeof player.name === "string")) return false;
    if (!Array.isArray(game.openings) || !game.openings.length) return false;
    if (!game.openings.every((opening) => opening && typeof opening === "object")) return false;
    if (!Array.isArray(game.results) || game.results.length !== game.openings.length) return false;
    if (!Array.isArray(game.bids) || game.bids.length !== game.openings.length) return false;
    if (!Number.isInteger(game.index) || game.index < 0 || game.index >= game.openings.length) return false;
    if (game.starter !== 0 && game.starter !== 1) return false;
    if (game.mode !== "spoken" && game.mode !== "blind") return false;
    if (game.startOrder !== undefined && game.startOrder !== "alternate" && game.startOrder !== "loser") return false;
    if (!Number.isInteger(game.startingMoney) || game.startingMoney < 1) return false;
    if (!Number.isInteger(game.maxItems) || game.maxItems < 1) return false;
    const resultsOk = game.results.every((result) => result
      && (result.winner === null || result.winner === 0 || result.winner === 1)
      && (result.price === null || (typeof result.price === "number" && Number.isFinite(result.price)))
      && typeof result.unsold === "boolean");
    if (!resultsOk) return false;
    const bidsOk = game.bids.every((bid) => Array.isArray(bid) && bid.length === 2
      && bid.every((value) => typeof value === "number" && Number.isFinite(value)));
    if (!bidsOk) return false;
    if (state.theme !== "openings" && state.theme !== "characters") return false;
    try {
      return !S.auctionOver(game);
    } catch {
      return false;
    }
  }

  function loadGameSave() {
    try {
      const saved = JSON.parse(readStorage(GAME_KEY) || "null");
      if (saved && saved.game && Array.isArray(saved.game.results)) {
        const migrateResult = (r) => { if (r && !Number.isInteger(r.stars) && Number.isInteger(r.hp)) r.stars = r.hp; if (r) delete r.hp; };
        saved.game.results.forEach(migrateResult);
        ((saved.ui || {}).abilitySnapshots || []).forEach((snap) => { if (snap && Array.isArray(snap.results)) snap.results.forEach(migrateResult); });
        [0, 1].forEach((pid) => { const list = (saved.ui || {}).invoked && saved.ui.invoked[pid]; if (Array.isArray(list)) list.forEach((e) => { if (e && !Number.isInteger(e.stars) && Number.isInteger(e.hp)) e.stars = e.hp; if (e) delete e.hp; }); });
      }
      return validGameSave(saved) ? saved : null;
    } catch {
      return null;
    }
  }

  function updateContinueButton() {
    if (els.btnContinue) els.btnContinue.hidden = !loadGameSave();
  }

  function resumeGame() {
    const saved = loadGameSave();
    if (!saved) return;
    const state = saved.ui;
    ui.game = saved.game;
    ui.game.planetDestroyed = Boolean(ui.game.planetDestroyed);
    if (!Array.isArray(ui.game.slotLoss)) ui.game.slotLoss = [0, 0];
    ui.theme = state.theme === "characters" ? "characters" : "openings";
    ui.gender = ["male", "female", "other"].includes(state.gender) ? state.gender : "all";
    ui.era = ["pre2010", "2010s", "2020s"].includes(state.era) ? state.era : "all";
    ui.count = Number.isInteger(state.count) ? state.count : ui.game.openings.length;
    ui.catalogLimit = Number.isInteger(state.catalogLimit) ? state.catalogLimit : ui.game.openings.length;
    ui.catalogAll = Boolean(state.catalogAll);
    ui.clipMode = state.clipMode === "random" ? "random" : "drop";
    ui.gameMode = state.gameMode === "abilities"
      ? "abilities"
      : (ui.game.mode === "blind" ? "blind" : "spoken");
    ui.startOrder = ui.game.startOrder === "loser" ? "loser" : "alternate";
    ui.fixedPoolActive = Boolean(
      state.fixedPoolActive !== undefined ? state.fixedPoolActive : state.fixedPullActive,
    );
    ui.historyLog = Array.isArray(state.historyLog) ? state.historyLog : [];
    ui.pendingAbilities = [0, 1].map((pid) => (Array.isArray(state.pendingAbilities) && Array.isArray(state.pendingAbilities[pid])
      ? state.pendingAbilities[pid]
        .filter((ability) => ability && typeof ability.effect === "string")
        .map((ability) => {
          const known = window.ABILITIES && window.ABILITIES[String(ability.id || "")];
          return {
            id: String(ability.id || ""),
            effect: ability.effect,
            label: String(ability.label || (known && known.label) || ability.effect),
            desc: String(ability.desc || (known && known.desc) || ""),
            params: ability.params && typeof ability.params === "object" ? ability.params : {},
            mana: ability.mana,
          };
        })
      : []));
    ui.turnActive = state.turnActive === 0 || state.turnActive === 1 ? state.turnActive : null;
    ui.turnPassed = Array.isArray(state.turnPassed) ? [Boolean(state.turnPassed[0]), Boolean(state.turnPassed[1])] : [false, false];
    ui.turnRound = Number.isInteger(state.turnRound) ? state.turnRound : -1;
    ui.activeInfinite = [Boolean(Array.isArray(state.activeInfinite) && state.activeInfinite[0]), Boolean(Array.isArray(state.activeInfinite) && state.activeInfinite[1])];
    ui.activeDouble = [Boolean(Array.isArray(state.activeDouble) && state.activeDouble[0]), Boolean(Array.isArray(state.activeDouble) && state.activeDouble[1])];
    ui.peekNext = [Boolean(Array.isArray(state.peekNext) && state.peekNext[0]), Boolean(Array.isArray(state.peekNext) && state.peekNext[1])];
    ui.ulquiorraPeek = [Array.isArray(state.ulquiorraPeek) ? (state.ulquiorraPeek[0] ?? null) : null, Array.isArray(state.ulquiorraPeek) ? (state.ulquiorraPeek[1] ?? null) : null];
    ui.negateArmed = [Boolean(Array.isArray(state.negateArmed) && state.negateArmed[0]), Boolean(Array.isArray(state.negateArmed) && state.negateArmed[1])];
    ui.invoked = [0, 1].map((pid) => (Array.isArray(state.invoked) && Array.isArray(state.invoked[pid])
      ? state.invoked[pid].filter((entry) => entry && typeof entry === "object")
      : []));
    ui.bonusNext = [0, 1].map((pid) => {
      const value = Array.isArray(state.bonusNext) ? state.bonusNext[pid] : 0;
      return value === true ? 2 : Number(value) || 0;
    });
    ui.bonusNextLabel = [0, 1].map((pid) => (Array.isArray(state.bonusNextLabel) && typeof state.bonusNextLabel[pid] === "string" ? state.bonusNextLabel[pid] : ""));
    ui.abilitySnapshots = Array.isArray(state.abilitySnapshots) ? state.abilitySnapshots : [];
    ui.silenced = Array.isArray(state.silenced) ? [Boolean(state.silenced[0]), Boolean(state.silenced[1])] : [false, false];
    ui.manualCostPlus = [Number((Array.isArray(state.manualCostPlus) && state.manualCostPlus[0]) || 0), Number((Array.isArray(state.manualCostPlus) && state.manualCostPlus[1]) || 0)];
    ui.nextPurchaseStarPenalty = [Number((Array.isArray(state.nextPurchaseStarPenalty) && state.nextPurchaseStarPenalty[0]) || 0), Number((Array.isArray(state.nextPurchaseStarPenalty) && state.nextPurchaseStarPenalty[1]) || 0)];
    ui.zonaPending = [Boolean(Array.isArray(state.zonaPending) && state.zonaPending[0]), Boolean(Array.isArray(state.zonaPending) && state.zonaPending[1])];
    ui.perfectCopyArmed = [Boolean(Array.isArray(state.perfectCopyArmed) && state.perfectCopyArmed[0]), Boolean(Array.isArray(state.perfectCopyArmed) && state.perfectCopyArmed[1])];
    ui.perfectCopyQueue = Array.isArray(state.perfectCopyQueue) ? state.perfectCopyQueue.map((copy) => (copy && typeof copy === "object" ? { ...copy } : null)) : [null, null];
    ui.discountNext = [Number((Array.isArray(state.discountNext) && state.discountNext[0]) || 0), Number((Array.isArray(state.discountNext) && state.discountNext[1]) || 0)];
    ui.refundNext = [Number((Array.isArray(state.refundNext) && state.refundNext[0]) || 0), Number((Array.isArray(state.refundNext) && state.refundNext[1]) || 0)];

    ui.protectedIds = [0, 1].map((pid) => (Array.isArray(state.protectedIds) && Array.isArray(state.protectedIds[pid])
      ? state.protectedIds[pid].map(String)
      : []));
    ui.targeting = null;
    ui.names = ui.game.players.map((player) => player.name);
    ui.startingMoney = ui.game.startingMoney;
    ui.revealed = new Set((Array.isArray(state.revealed) ? state.revealed : [])
      .filter((index) => Number.isInteger(index) && index >= 0 && index < ui.game.openings.length));
    ui.clipStarts = new Map((Array.isArray(state.clipStarts) ? state.clipStarts : [])
      .filter((pair) => Array.isArray(pair) && Number.isInteger(pair[0]) && typeof pair[1] === "number"));
    initDots([effectiveCap(0), effectiveCap(1)]);
    resetBlindInputs();
    showScreen("game");
    renderIndex({ autoplay: true });
  }

  function genderLabel(value, theme = "characters") {
    if (theme !== "characters" || value === "all") return "";
    return value === "male" ? "Tíos" : value === "female" ? "Tías" : "Otros";
  }

  function eraLabel(era) {
    if (era === "pre2010") return "Clásicos hasta 2009";
    if (era === "2010s") return "2010s";
    if (era === "2020s") return "2020s";
    return "";
  }

  function eraMatches(year, era) {
    if (!era || era === "all") return true;
    const value = Number(year);
    if (!Number.isFinite(value)) return false;
    if (era === "pre2010") return value <= 2009;
    if (era === "2010s") return value >= 2010 && value <= 2019;
    if (era === "2020s") return value >= 2020;
    return true;
  }

  function sourceForConfig(theme, gender = "all", era = "all") {
    if (theme === "characters") {
      const available = characterCatalog.filter((character) => !excluded.has(String(character.id)));
      if (gender === "male") return available.filter((character) => character.gender === "Male");
      if (gender === "female") return available.filter((character) => character.gender === "Female");
      if (gender === "other") return available.filter((character) => character.gender !== "Male" && character.gender !== "Female");
      return available;
    }
    return catalog.filter((opening) => eraMatches(opening.year, era));
  }

  function setupName(pid) {
    return els.playerInputs[pid].value.trim() || `Jugador ${pid + 1}`;
  }

  function syncStarterNames() {
    els.starterNames[0].textContent = setupName(0);
    els.starterNames[1].textContent = setupName(1);
  }

  function showScreen(name) {
    if (name !== "game") stopGameVideo();
    if (name !== "results") pauseResultVideos();
    els.screens.forEach((screen) => {
      screen.classList.toggle("is-active", screen.id === `screen-${name}`);
    });
    ui.screen = name;
    window.scrollTo(0, 0);
    if (name === "setup") {
      window.setTimeout(() => els.playerInputs[0].focus({ preventScroll: true }), 80);
    } else if (name === "results") {
      window.setTimeout(() => els.btnRematch.focus({ preventScroll: true }), 80);
    } else if (name === "start") {
      updateContinueButton();
      window.setTimeout(() => els.btnPlay.focus({ preventScroll: true }), 80);
    }
  }

  function showToast(message) {
    els.toast.textContent = message;
    els.toast.classList.add("is-visible");
    window.clearTimeout(ui.toastTimer);
    ui.toastTimer = window.setTimeout(() => {
      els.toast.classList.remove("is-visible");
    }, 2800);
  }

  function cleanAnimeName(anime) {
    return String(anime || "").trim().replace(/^\[+/, "").replace(/[\[\]]+$/, "").trim();
  }

  function openingInfo(opening) {
    return [cleanAnimeName(opening && opening.anime), opening && opening.season, opening && opening.year]
      .filter((part) => part !== null && part !== undefined && String(part).trim() !== "")
      .join(" · ");
  }

  function installImageFallback(image, character) {
    if (!image || !character || !Array.isArray(character.images) || character.images.length < 2) return;
    image.addEventListener("error", () => {
      if (image.dataset.fallbackTried) return;
      image.dataset.fallbackTried = "1";
      const fallback = character.images[1];
      if (fallback && image.src !== fallback) image.src = fallback;
    });
  }

  function selectStarter(pid) {
    ui.starter = pid === 1 ? 1 : pid === "random" ? "random" : 0;
    els.starterButtons.forEach((button) => {
      const selected = button.dataset.starter === String(ui.starter);
      button.classList.toggle("is-selected", selected);
      button.setAttribute("aria-pressed", String(selected));
    });
  }

  function syncConfigUi() {
    const count = Number(els.configCount.value) || S.OPENINGS_PER_GAME;
    const isCharacters = els.configTheme.value === "characters";
    els.configCountLabel.textContent = isCharacters ? "Personajes" : "Openings";
    const catalogAll = els.configCatalog.value === "all";
    const limit = Number(els.configCatalog.value) || 400;
    const poolChoice = els.configPool.value;
    let limitLabel = catalogAll ? "Todos" : `Top ${limit}`;
    if (isCharacters && (poolChoice === "pinky" || poolChoice === "todos" || poolChoice === "habilidades" || poolChoice.startsWith("custom:"))) {
      const customName = poolChoice.startsWith("custom:") ? poolChoice.slice(7) : "";
      const keep = new Set((customName ? pools[customName] || [] : (poolChoice === "pinky" ? window.PINKY_IDS : poolChoice === "todos" ? window.FULL_POOL_IDS : abilityPoolIds()) || []).map(String));
      const genderValue = els.configGender.value;
      const available = characterCatalog.filter((character) =>
        keep.has(String(character.id)) &&
        (genderValue === "male" ? character.gender === "Male"
          : genderValue === "female" ? character.gender === "Female"
          : genderValue === "other" ? character.gender !== "Male" && character.gender !== "Female"
          : true)).length;
      const effective = catalogAll ? available : Math.min(limit, available);
      const poolName = customName ? `«${customName}»` : poolChoice === "pinky" ? "Pinky" : poolChoice === "todos" ? "Todos" : "⚡ Habilidades";
      limitLabel = effective >= available ? `Pool ${poolName} · ${available}` : `Top ${effective} · Pool ${poolName}`;
    }
    const moneyValue = Number(els.configMoney.value);
    const shownMoney = Number.isFinite(moneyValue) && moneyValue > 0 ? Math.floor(moneyValue) : S.STARTING_MONEY;
    const abilityOption = els.configMode.querySelector('option[value="abilities"]');
    if (abilityOption) abilityOption.disabled = !isCharacters;
    if (!isCharacters && els.configMode.value === "abilities") els.configMode.value = "spoken";
    const blind = els.configMode.value === "blind";
    const loserOpens = !blind && els.configOrder.value === "loser";
    const theme = els.configTheme.value === "characters" ? "characters" : "openings";
    const noun = theme === "characters" ? "personajes" : "openings";
    const gender = els.configGender.value;
    const genderText = genderLabel(gender, theme);
    const era = els.configEra.value;
    const eraText = theme === "openings" && era !== "all" ? " · " + eraLabel(era) : "";
    els.starterField.hidden = blind;
    els.configOrder.closest(".config-field").hidden = blind;
    els.configEra.closest(".config-field").hidden = theme !== "openings";
    els.configClip.closest(".config-field").hidden = theme === "characters";
    els.configGender.closest(".config-field").hidden = theme !== "characters";
    els.configPool.closest(".config-field").hidden = theme !== "characters";
    els.configPoolEdit.hidden = !(theme === "characters" && poolChoice.startsWith("custom:"));
    els.setupCopy.textContent = blind
      ? "Poneos nombre. Los dos pujáis a la vez y nadie ve el número hasta pulsar Revelar."
      : loserOpens
        ? "Poneos nombre. El que elijáis abre la primera puja; después abre quien pierda cada ronda."
        : "Poneos nombre. El que elijáis abre la primera puja; después se alterna en cada ronda.";
    const maxItems = Math.max(1, Math.floor(count / 2));
    els.setupFineprint.textContent = count + " " + noun + (genderText ? " · " + genderText : "") + eraText + " · " + limitLabel + (els.configMode.value === "abilities" ? " · Habilidades" : "") + " · " + shownMoney + " € por jugador · máximo " + maxItems + " por cabeza";
  }

  function readConfig() {
    const count = Number(els.configCount.value);
    const catalogAll = els.configCatalog.value === "all";
    const catalogValue = Number(els.configCatalog.value);
    const startingMoney = Number(els.configMoney.value);
    const startingMana = els.configMana ? Math.max(0, Math.min(9, Math.floor(Number(els.configMana.value) || 0))) : 3;
    const theme = els.configTheme.value === "characters" ? "characters" : "openings";
    const gameMode = els.configMode.value === "blind"
      ? "blind"
      : (els.configMode.value === "abilities" && theme === "characters" ? "abilities" : "spoken");
    const startOrder = gameMode === "blind" || els.configOrder.value !== "loser" ? "alternate" : "loser";
    const clipMode = els.configClip.value === "random" ? "random" : "drop";
    const gender = ["male", "female", "other"].includes(els.configGender.value)
      ? els.configGender.value
      : "all";
    const era = ["pre2010", "2010s", "2020s"].includes(els.configEra.value) ? els.configEra.value : "all";
    const poolValue = els.configPool.value;
    let poolChoice = "personalizada";
    if (poolValue === "pinky" || poolValue === "todos" || poolValue === "habilidades") {
      poolChoice = poolValue;
    } else if (poolValue.startsWith("custom:") && Object.prototype.hasOwnProperty.call(pools, poolValue.slice(7))) {
      poolChoice = poolValue;
    }
    const source = sourceForConfig(theme, gender, era);

    if (!Number.isInteger(count) || count < 2 || count > 20) {
      throw new Error("Elige entre 2 y 20 rondas.");
    }
    if (!Number.isInteger(startingMoney) || startingMoney < 1 || startingMoney > 9999) {
      throw new Error("El dinero inicial tiene que ser un número entero entre 1 y 9999.");
    }

    return {
      count,
      catalogAll,
      // Límite pedido sin recortar: el efectivo se calcula en startGame sobre la fuente ya filtrada por la pool.
      catalogLimit: catalogAll
        ? source.length
        : Number.isFinite(catalogValue) && catalogValue > 0 ? catalogValue : source.length,
      gameMode,
      startOrder,
      clipMode,
      startingMoney,
      startingMana,
      theme,
      gender,
      poolChoice,
      era: theme === "openings" ? era : "all",
    };
  }

  function openSetup() {
    ui.names = [els.playerInputs[0].value, els.playerInputs[1].value];
    els.setupError.hidden = true;
    syncStarterNames();
    selectStarter(ui.starter);
    syncConfigUi();
    showScreen("setup");
  }

  function startGame() {
    const names = [setupName(0), setupName(1)];
    els.setupError.hidden = true;

    if (names[0].toLowerCase() === names[1].toLowerCase()) {
      els.setupError.textContent = "Poneos nombres distintos para no liar la subasta.";
      els.setupError.hidden = false;
      return;
    }

    let config;
    try {
      config = readConfig();
    } catch (error) {
      els.setupError.textContent = error.message;
      els.setupError.hidden = false;
      return;
    }

    if (config.theme === "characters" && config.poolChoice === "pinky") {
      setExcludedToPool(window.PINKY_IDS);
    } else if (config.theme === "characters" && config.poolChoice === "todos") {
      setExcludedToPool(window.FULL_POOL_IDS);
    } else if (config.theme === "characters" && config.poolChoice === "habilidades") {
      setExcludedToPool(abilityPoolIds());
    } else if (config.theme === "characters" && config.poolChoice.startsWith("custom:")) {
      const customPool = pools[config.poolChoice.slice(7)];
      if (customPool) setExcludedToPool(customPool);
    }
    const source = sourceForConfig(config.theme, config.gender, config.era);
    const noun = config.theme === "characters" ? "personajes" : "openings";
    const ranked = source.map((entry, index) => ({ ...entry, rank: index + 1 }));
    ui.fixedPoolActive = S.fixedPoolActive(
      characterCatalog.map((character) => character.id),
      [...excluded],
      window.PINKY_IDS,
      window.FULL_POOL_IDS,
    );
    const effectiveLimit = config.catalogAll ? source.length : Math.min(source.length, config.catalogLimit);
    const pool = ranked.slice(0, effectiveLimit);
    if (pool.length < config.count || !pool.length) {
      els.setupError.textContent = `La selección no tiene ${noun} suficientes para esa partida.`;
      els.setupError.hidden = false;
      return;
    }

    const starter = ui.starter === "random" ? Math.floor(Math.random() * 2) : ui.starter;
    ui.names = names;
    ui.count = config.count;
    ui.catalogAll = config.catalogAll;
    ui.catalogLimit = effectiveLimit;
    ui.gameMode = config.gameMode;
    ui.startOrder = config.startOrder;
    ui.clipMode = config.theme === "characters" ? "drop" : config.clipMode;
    ui.startingMoney = config.startingMoney;
    ui.theme = config.theme;
    ui.gender = config.gender;
    ui.era = config.era;
    ui.clipStarts = new Map();
    ui.game = S.createGame(names, starter, pool, undefined, {
      count: pool.length,
      maxItems: Math.max(1, Math.floor(config.count / 2)),
      startingMoney: config.startingMoney,
      mode: config.gameMode,
      clipMode: ui.clipMode,
      startOrder: config.startOrder,
    });
    saveConfig(config, names);
    resetMatchExtras();
    const startMana = Math.max(0, Math.min(9, Math.floor(Number(config.startingMana ?? 3)) || 0));
    ui.game.mana = [startMana, startMana];
    ui.game.maxMana = [startMana, startMana];
    initDots([effectiveCap(0), effectiveCap(1)]);
    ui.revealed = new Set();
    resetBlindInputs();
    showScreen("game");
    renderIndex({ autoplay: true });
  }

  function renderIndex({ autoplay }) {
    const game = ui.game;
    if (!game) return;
    const index = game.index;
    const opening = game.openings[index];
    const result = game.results[index];
    const known = ui.revealed.has(index) || S.isResolved(result);
    const isCharacter = ui.theme === "characters";

    if (S.isResolved(result)) ui.revealed.add(index);
    ui.current = opening;
    ui.mode = isCharacter ? "character" : "clip";
    ui.playStarted = false;
    ui.videoError = false;
    ui.retryCount = 0;
    ui.clipEnded = isCharacter;
    ui.biddingOpen = isCharacter || known;

    els.screenGame.classList.toggle("is-blind", game.mode === "blind");
    els.screenGame.classList.toggle("is-character", isCharacter);
    els.progressLabel.textContent = isCharacter ? "PERSONAJE" : "OPENING";
    els.openingNumber.textContent = String(index + 1);
    els.progressTotal.textContent = `/ ${game.openings.length}`;
    els.progressTrack.setAttribute("aria-valuenow", String(index + 1));
    els.progressTrack.setAttribute("aria-valuemax", String(game.openings.length));
    els.progressBar.style.width = `${((index + 1) / game.openings.length) * 100}%`;
    els.titleReveal.classList.toggle("is-visible", isCharacter || known);
    els.openingTitle.textContent = isCharacter ? opening.name : opening.title;
    const subtitle = isCharacter ? opening.anime : openingInfo(opening);
    els.openingSubtitle.textContent = subtitle;
    els.openingSubtitle.hidden = !subtitle;
    if (els.openingStars) {
      const showStars = abilitiesActive() && isCharacter;
      els.openingStars.hidden = !showStars;
      if (els.openingAbilityDesc) els.openingAbilityDesc.hidden = true;
      if (showStars) {
        const currentResult = game.results[index];
        if (String(opening.id) === "909" && currentResult && currentResult.winner !== 0 && currentResult.winner !== 1) {
          if (currentResult.kenpachiCoinFor !== "909") {
            currentResult.kenpachiCoinFor = "909";
            currentResult.kenpachiCoinHeads = Math.random() < 0.5;
          }
          if (!currentResult.kenpachiCoinToasted && (known || game.mode !== "blind")) {
            currentResult.kenpachiCoinToasted = true;
            showCoinAnim(currentResult.kenpachiCoinHeads);
            showToast(currentResult.kenpachiCoinHeads ? "🪙 Kenpachi: ¡cara! Vale 5★ en esta puja." : "🪙 Kenpachi: cruz. Se queda en sus estrellas base.");
          }
        }
        const stars = currentResult && (currentResult.winner === 0 || currentResult.winner === 1)
          ? cardStars(opening, currentResult.winner, currentResult)
          : winStarsValue(opening, undefined, null);
        const ability = abilityFor(opening);
        els.openingStars.classList.toggle("is-platinum", stars > 5);
        els.openingStars.textContent = (stars > 5 ? `${stars} ★` : "★".repeat(Math.max(0, Math.min(5, stars))) + "☆".repeat(Math.max(0, 5 - stars))) + (ability ? ` · ${abilitySymbol(ability)} ${ability.label}` : "");
        els.openingStars.title = ability ? (ability.desc || ability.label) : "";
        if (els.openingAbilityDesc && ability) {
          els.openingAbilityDesc.hidden = false;
          els.openingAbilityDesc.textContent = `${abilitySymbol(ability)} ${ability.label}\n${ability.desc || ability.label}${kwText(ability)}`;
        }
      }
    }
    if (els.peekNext) {
      const nextOpening = game.openings[index + 1];
      const showPeek = abilitiesActive() && isCharacter && (ui.peekNext[0] || ui.peekNext[1] || ui.ulquiorraPeek[0] === index + 1 || ui.ulquiorraPeek[1] === index + 1 || ulquiorraTargetIndex(0) === index || ulquiorraTargetIndex(1) === index) && nextOpening;
      els.peekNext.hidden = !showPeek;
      if (showPeek) {
        els.peekNext.textContent = `👀 Siguiente: ${nextOpening.name || nextOpening.title || ""}`;
      }
    }
    els.titleReveal.querySelector(".title-reveal__kicker").textContent = isCharacter
      ? "PERSONAJE REVELADO"
      : "OPENING REVELADO";
    els.videoShell.classList.toggle("is-character", isCharacter);
    els.characterImage.hidden = !isCharacter;
    if (isCharacter) {
      try {
        const savedChoices = JSON.parse(localStorage.getItem("openingAuctionImageChoicesV1") || "{}") || {};
        if (savedChoices[String(opening.id)]) opening.image = savedChoices[String(opening.id)];
      } catch {
        // Use the catalog image if the saved choice is unreadable.
      }
      els.videoShell.style.setProperty("--character-bg", `url("${displayImage(opening, ui.game && ui.game.results[ui.game.index])}")`);
      delete els.characterImage.dataset.fallbackTried;
      els.characterImage.src = displayImage(opening, ui.game && ui.game.results[ui.game.index]);
      els.characterImage.onerror = () => { if (opening.images && opening.images[1] && els.characterImage.src !== opening.images[1]) els.characterImage.src = opening.images[1]; };
      els.characterImage.alt = opening.name;
    } else {
      els.videoShell.style.removeProperty("--character-bg");
      els.characterImage.removeAttribute("src");
    }
    els.btnReplay.hidden = isCharacter || !known;
    els.btnFull.hidden = isCharacter || !known;
    els.btnFull.textContent = "Ver completo";
    els.stageNote.textContent = isCharacter
      ? "Puja abierta."
      : known
        ? clipNote()
        : "";
    els.btnReveal.hidden = true;
    els.video.controls = false;
    els.videoClickLayer.hidden = isCharacter;
    if (isCharacter) {
      els.video.pause();
      clearClipTimer();
      clearRetryTimer();
      clearLoadTimer();
      clearPlayTimer();
      ui.loadToken += 1;
      ui.awaitingLoad = false;
    }
    resetBlindInputs();

    updatePanels();
    updateChrome();
    updateNext();
    if (!isCharacter) loadOpening(opening, autoplay && !known);
    saveGame();
  }

  function updateChrome() {
    const game = ui.game;
    if (!game) return;
    const index = game.index;
    const result = game.results[index];
    const resolved = S.isResolved(result);
    const blind = game.mode === "blind";
    const isCharacter = ui.theme === "characters";
    const turn = ui.biddingOpen ? S.turnFor(game, index) : null;

    els.turnBadge.classList.remove("is-p1", "is-p2", "is-blind");

    if (!ui.biddingOpen) {
      els.stageBadgeText.textContent = "ESCUCHANDO · 10 S";
      els.turnBadge.textContent = blind ? "Puja a ciegas" : "Abre la puja: —";
      if (blind) els.turnBadge.classList.add("is-blind");
      els.progressCaption.textContent = "Escuchando el opening...";
      els.gameHint.textContent = "Escuchad el opening. La puja empieza después.";
    } else {
      els.stageBadgeText.textContent = result.winner !== null
        ? "ADJUDICADO"
        : result.unsold
          ? "SIN VENDER"
          : isCharacter
            ? "PERSONAJE"
            : "A LA VENTA";

      if (result.winner !== null) {
        els.turnBadge.textContent = `Ganó ${playerName(result.winner)}`;
        els.turnBadge.classList.add(result.winner === 0 ? "is-p1" : "is-p2");
        els.progressCaption.textContent = `${playerName(result.winner)} · ${money(result.price)}`;
      } else if (result.unsold) {
        els.turnBadge.textContent = "Nadie se lo llevó";
        els.progressCaption.textContent = "Sin vender";
      } else if (blind) {
        els.turnBadge.textContent = "Puja a ciegas";
        els.turnBadge.classList.add("is-blind");
        els.progressCaption.textContent = "Pujas secretas";
      } else if (turn !== null) {
        els.turnBadge.textContent = `Abre la puja: ${playerName(turn)}`;
        els.turnBadge.classList.add(turn === 0 ? "is-p1" : "is-p2");
        els.progressCaption.textContent = "Puja abierta";
      } else {
        els.turnBadge.textContent = "Nadie puede pujar";
        els.progressCaption.textContent = "Puja cerrada";
      }

      els.gameHint.textContent = resolved
        ? (isCharacter
            ? "Resultado apuntado. Siguiente personaje cuando queráis."
            : "Resultado apuntado. Siguiente opening cuando queráis.")
        : "";
    }
  }

  function manaCapFor(pid) {
    const caps = (ui.game && ui.game.maxMana) || [3, 3];
    return Math.max(1, Number(caps[pid] || 3));
  }
  function manaValue(pid) {
    return Math.max(0, Math.min(manaCapFor(pid), Number((ui.game.mana || [3, 3])[pid] || 0)));
  }

  function setManaVal(pid) {
    const el = els.manaVals[pid];
    if (!el) return;
    const value = manaValue(pid);
    el.textContent = "◆".repeat(value) + "◇".repeat(Math.max(0, manaCapFor(pid) - value));
    const prev = el.dataset.mana;
    el.dataset.mana = String(value);
    if (prev !== undefined && prev !== String(value)) {
      el.classList.remove("mana--gain", "mana--spend");
      void el.offsetWidth;
      el.classList.add(value > Number(prev) ? "mana--gain" : "mana--spend");
      clearTimeout(el._manaFlashTimer);
      el._manaFlashTimer = setTimeout(() => el.classList.remove("mana--gain", "mana--spend"), 750);
    }
  }

  function updatePanels() {
    const game = ui.game;
    if (!game) return;
    const index = game.index;
    const result = game.results[index];
    const resolved = S.isResolved(result);
    const blind = game.mode === "blind";

    for (let pid = 0; pid < 2; pid += 1) {
      const canWin = S.canPlayerWin(game, pid, index);
      const saldoBefore = S.saldoBefore(game, pid, index);
      const items = S.slotItemsBefore(game, pid, index) + (S.occupiesSlot(result, pid) ? 1 : 0);
      const rawBid = Number(game.bids[index][pid]) || 0;
      const unlimited = isUnlimited(pid);
      const bid = blind ? rawBid : S.setBid(game, pid, index, rivalEvenRestricted(pid) ? evenBidFor(pid, rawBid, saldoBefore) : rawBid, 1, unlimited);
      const displayBid = result.winner === pid ? result.price : bid;

      els.names[pid].textContent = game.players[pid].name;
      els.saldos[pid].textContent = money(saldoBefore - (result.winner === pid ? result.price : 0)) + (unlimited ? " ∞" : "");
      els.itemCounts[pid].textContent = `${items} / ${effectiveCap(pid)}`;
      syncDots(pid, effectiveCap(pid));
      els.dots[pid].querySelectorAll("span").forEach((dot, dotIndex) => {
        dot.classList.toggle("is-filled", dotIndex < items);
      });

      els.panels[pid].classList.toggle("is-locked", !canWin && result.winner !== pid);
      els.panels[pid].classList.toggle("is-winner", result.winner === pid);

      const minEvenBid = paramForId(ID.itachi, "rival-even-bids", "minBid") ?? 2;
      const cantBidEven = !unlimited && rivalEvenRestricted(pid) && saldoBefore < minEvenBid;
      const locked = !ui.biddingOpen || resolved || !canWin || cantBidEven;
      els.bids[pid].disabled = locked;
      els.bids[pid].max = String(unlimited ? 9999 : Math.max(1, saldoBefore));
      els.bids[pid].value = String(displayBid);
      els.minus[pid].disabled = locked || displayBid <= (rivalEvenRestricted(pid) ? minEvenBid : 1);
      els.plus[pid].disabled = locked || (!unlimited && displayBid >= saldoBefore);
      els.win[pid].disabled = locked;
      els.win[pid].textContent = result.winner === pid ? "Ganador" : "Ganó esta puja";

      if (blind) {
        const input = els.blindInputs[pid];
        const hint = input.parentElement.querySelector(".blind-hint");
        input.disabled = locked;
        input.hidden = resolved;
        els.blindValues[pid].hidden = !resolved;
        els.blindValues[pid].textContent = money(rawBid);
        hint.hidden = resolved;
        hint.textContent = !canWin
          ? (items >= effectiveCap(pid) ? "Máximo alcanzado." : "Sin saldo.")
          : "Solo se ve el cursor";
      }

      let note = "";
      if (result.winner === pid) {
        note = result.price === 0 && typeof result.bid === "number"
          ? `0 € ∞ (pujó ${money(result.bid)}).`
          : `Ganó por ${money(result.price)}`;
      } else if (result.unsold) {
        note = blind ? "Sin vender." : "";
      } else if (blind && resolved) {
        note = "No gana.";
      } else if (!canWin) {
        note = items >= effectiveCap(pid)
          ? `Máximo de ${effectiveCap(pid)} ${ui.theme === "characters" ? "personajes" : "openings"} alcanzado.`
          : "Sin saldo para pujar.";
      } else if (cantBidEven && !resolved) {
        note = `Itachi: pujas pares desde ${minEvenBid} €; con ${saldoBefore} € no puedes pujar.`;
      } else if (blind) {
        note = "Puja secreta.";
      } else if (ui.biddingOpen && !resolved) {
        note = S.turnFor(game, index) === pid ? "Abre la puja." : "";
      }
      els.winNotes[pid].textContent = note;

      // Points are only tallied at the end (results screen), never live.
      els.pointsBlocks[pid].hidden = true;
      els.manaBlocks[pid].hidden = !abilitiesActive();
      if (abilitiesActive()) setManaVal(pid);
      renderAbilities(pid);
      renderOwnedStrip(pid);
    }
  }

  function deletableRivalItems(pid) {
    if (!ui.game) return [];
    const rival = 1 - pid;
    return S.itemsFor(ui.game, rival).filter(({ opening }) => !isImmortal(opening) && !ui.protectedIds[rival].includes(String(opening.id)));
  }

  // Miniaturas de las cartas ganadas, visibles en el panel sin abrir la colección.
  function renderOwnedStrip(pid) {
    const strip = els.ownedStrips[pid];
    const movedStrip = els.ownedMovedStrips && els.ownedMovedStrips[pid];
    if (!strip) return;
    const all = ui.game ? collectionEntries(pid) : [];
    const fillStrip = (el, list, asMoved) => {
      if (!el) return;
      el.hidden = !list.length;
      const sig = list.map(({ opening, result }) => String(opening.id) + (result && result.bunnyForm ? "B" : "") + (result && result.shield ? "H" : "") + (String(opening.id) === "246" && ui.game && ui.game.results.some((entry) => entry.destroyed && entry.destroyedOwner === pid) ? "S" : "")).join(",");
      if (el.dataset.sig === sig) return;
      el.dataset.sig = sig;
      el.replaceChildren();
      list.forEach(({ opening, result }) => {
        const img = document.createElement("img");
        if (asMoved) img.className = "is-moved";
        if (result.shield) img.classList.add("is-shielded");
        img.src = displayImage(opening, result) || opening.cover || "";
        img.onerror = () => { if (opening.images && opening.images[1] && img.src !== opening.images[1]) img.src = opening.images[1]; };
        img.alt = "";
        img.loading = "lazy";
        const name = opening.name || opening.title || "";
        const payer = result.paidBy !== undefined ? ` · la pagó ${playerName(result.paidBy)}` : "";
        img.title = result.invoked ? `${name} · Invocada · gratis`
          : `${name} · ${money(result.price ?? 0)}${result.stolenMakima ? ` · robada por Makima${payer}` : result.movedFrom !== undefined ? ` · regalada/movida${payer}` : ""}`;
        if (result.shield) img.title += " · 🛡️ escudo";
        el.append(img);
      });
    };
    fillStrip(strip, all.filter(({ result }) => !isMovedResult(result)), false);
    fillStrip(movedStrip, all.filter(({ result }) => isMovedResult(result)), true);
  }

  function renderAbilities(pid) {
    const block = els.abilitiesBlocks[pid];
    if (!block) return;
    block.hidden = !abilitiesActive();
    block.replaceChildren();
    if (!abilitiesActive() || !ui.game) return;

    const descByEffect = (effect) => {
      const found = Object.values(window.ABILITIES || {}).find((ability) => ability.effect === effect);
      return found ? found.desc || found.label : "";
    };
    const addBadge = (text, effect) => {
      const badge = document.createElement("span");
      badge.className = "ability-badge";
      badge.textContent = text;
      badge.title = descByEffect(effect);
      block.append(badge);
    };
    if (ui.activeInfinite[pid]) addBadge("∞ Dinero infinito activo", "infinite-next");
    if (ui.activeDouble[pid]) addBadge("Puntos ×2 activo", "double-points-next");
    if (ui.bonusNext[pid]) addBadge(`${ui.bonusNextLabel[pid] || "Geass"} listo (+${ui.bonusNext[pid] === true ? 2 : ui.bonusNext[pid]} ★)`, "bonus2-next");
    if (ui.discountNext[pid]) addBadge(`Descuento −${Number(ui.discountNext[pid]) || 1} € listo`, "half-fire-next");
    if (ui.peekNext[pid]) addBadge("👀 Mira la siguiente", "peek-next");
    if (ui.negateArmed[pid]) addBadge("Oscuridad lista", "negate-rival-ability");

    // Manual abilities stay pending until the player chooses to use them.
    (ui.pendingAbilities[pid] || []).forEach((pending, pendingIndex) => {
      if (!MANUAL_EFFECTS.has(pending.effect)) return;
      const button = document.createElement("button");
      button.type = "button";
      button.className = "ability-btn";
      button.dataset.player = String(pid);
      button.dataset.manualIndex = String(pendingIndex);
      button.textContent = `⚡ ${pending.label} · ${"◆".repeat(abilityManaCost(pid, pending.id, pending.effect, pending.params, pending.mana))}`;
      button.title = pending.desc || pending.label;
      button.disabled = !canUseAbilityNow(pid, pending.effect) || pendingSourceDestroyed(pid, pending);
      block.append(button);
    });

    // Nanami is the one manual exception: discard him for a full refund.
    const nanami = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.nanami);
    if (nanami) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "ability-btn";
      button.dataset.player = String(pid);
      button.dataset.discardNanami = "1";
      button.textContent = "Descartar a Nanami";
      button.title = "Te devuelven lo que pagaste por él.";
      button.disabled = !canUseAbilityNow(pid, "discard-nanami");
      block.append(button);
    }
  }

  // After using an ability: repaint the game panels, or the results screen
  // when the match is already over (pending abilities stay usable there).
  function refreshAfterAbility() {
    const inResults = els.screenResults.classList.contains("is-active");
    if (inResults) renderResults();
    else {
      updatePanels();
      // Un uso en esta misma puja puede cambiar la forma de la carta en
      // escena (Mai/Goku): hay que repintar la foto grande al instante.
      if (ui.theme === "characters" && ui.game) {
        const opening = ui.game.openings[ui.game.index];
        if (opening) {
          const shown = displayImage(opening, ui.game.results[ui.game.index]);
          els.characterImage.src = shown;
          els.videoShell.style.setProperty("--character-bg", `url("${shown}")`);
        }
      }
      updateNext();
    }
    return inResults;
  }

  function discardNanami(pid) {
    if (!ui.game || !abilitiesActive()) return;
    ensureTurnPhase();
    if (!canUseAbilityNow(pid, "discard-nanami")) { showToast("No es tu turno: descartar a Nanami se usa en tu turno de acciones o durante una puja."); return; }
    const item = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.nanami);
    if (!item) return;
    const name = item.opening.name || item.opening.title || "";
    const paid = item.result.price ?? 0;
    const payer = item.result.paidBy ?? item.result.winner;
    if (!clearWonResult(item.result)) {
      showToast("No se puede descartar a Nanami: Anya impide su muerte.");
      return;
    }
    if ((payer === 0 || payer === 1) && paid > 0 && Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[payer] += paid;
    logHistory({ type: "discard", pid, name, anime: item.opening.anime || "", round: item.index + 1 });
    showToast(`Descartas a Nanami: te devuelven ${money(paid)}.`);
    renderHistory();
    if (!refreshAfterAbility()) {
      updateChrome();
      saveGame();
    }
    maybeAutoPass();
  }

    const BID_EFFECTS = new Set(["peek-next", "reroll-current", "extend-slots", "discard-nanami", "ulquiorra-peek", "win-current-auction"]);
  function turnActivePidForRound(index) {
    const result = ui.game && ui.game.results[index];
    if (result && (result.winner === 0 || result.winner === 1)) return 1 - result.winner;
    return ui.game ? 1 - S.turnFor(ui.game, index) : 0;
  }
  function bothPassed() {
    return Boolean(ui.turnPassed && ui.turnPassed[0] && ui.turnPassed[1]);
  }
  function ensureTurnPhase() {
    if (!abilitiesActive() || !ui.game) return;
    const index = ui.game.index;
    if (ui.turnRound === index) return;
    if (!S.isResolved(ui.game.results[index])) return;
    ui.turnActive = turnActivePidForRound(index);
    ui.turnPassed = [false, false];
    ui.turnRound = index;
  }
  function canUseAbilityNow(pid, effect) {
    if (!abilitiesActive()) return true;
    if (MANUAL_EFFECTS.has(effect) && Array.isArray(ui.silenced) && ui.silenced[pid]) return false;
    if (ui.screen === "results") return ui.turnActive === pid;
    const current = ui.game && ui.game.results[ui.game.index];
    if (!current || !S.isResolved(current)) return BID_EFFECTS.has(effect);
    ensureTurnPhase();
    return ui.turnActive === pid;
  }
  function initResultsTurnPhase() {
    if (!abilitiesActive() || !ui.game) return;
    const last = ui.game.results.length - 1;
    if (last < 0) return;
    ui.turnRound = last;
    ui.turnActive = turnActivePidForRound(last);
    ui.turnPassed = [false, false];
  }
  function hasUsableManualForPid(pid) {
    if (!abilitiesActive() || !ui.game) return false;
    const nanami = S.itemsFor(ui.game, pid).find(({ opening, result }) => String(opening.id) === ID.nanami && !result.destroyed);
    if (nanami && canUseAbilityNow(pid, "discard-nanami")) return true;
    if (Array.isArray(ui.silenced) && ui.silenced[pid]) return false;
    for (const pending of (ui.pendingAbilities[pid] || [])) {
      if (!pending || !MANUAL_EFFECTS.has(pending.effect)) continue;
      if (pendingSourceDestroyed(pid, pending)) continue;
      if (!canUseAbilityNow(pid, pending.effect)) continue;
      const cost = abilityManaCost(pid, pending.id, pending.effect, pending.params, pending.mana);
      if (Number((ui.game.mana || [3, 3])[pid] || 0) < cost) continue;
      const source = findSourceItem(pid, pending.id);
      if (source && pending.limit === "oncePerGame" && hasUsedOnce(source.result, pending.effect)) continue;
      if (source && pending.limit === "oncePerRound" && hasUsedRound(source.result, pending.effect, ui.turnRound)) continue;
      return true;
    }
    return false;
  }
  let autoPassBusy = false;
  function maybeAutoPass() {
    if (!abilitiesActive() || !ui.game || ui.autoPass === false) return false;
    if (ui.screen !== "game" && ui.screen !== "results") return false;
    if (ui.targeting || autoPassBusy) return false;
    autoPassBusy = true;
    let changed = false;
    try {
      for (let guard = 0; guard < 6; guard += 1) {
        if (!ui.game || ui.targeting) break;
        if (ui.screen === "results") {
          if (ui.finalPoints) break;
        } else if (ui.screen === "game") {
          if (!S.isResolved(ui.game.results[ui.game.index])) break;
          ensureTurnPhase();
        } else {
          break;
        }
        const pid = ui.turnActive;
        if (pid !== 0 && pid !== 1) break;
        if (ui.turnPassed && ui.turnPassed[0] && ui.turnPassed[1]) break;
        if (hasUsableManualForPid(pid)) break;
        passTurn(pid);
        changed = true;
      }
    } finally {
      autoPassBusy = false;
    }
    return changed;
  }
  function passTurn(fromPid) {
    if (!abilitiesActive() || !ui.game) return;
    ensureTurnPhase();
    if (ui.turnActive === null || ui.turnActive === undefined) return;
    if (fromPid !== undefined && fromPid !== ui.turnActive) return;
    const pid = ui.turnActive;
    if (!Array.isArray(ui.turnPassed)) ui.turnPassed = [false, false];
    ui.turnPassed[pid] = true;
    if (Array.isArray(ui.silenced) && ui.silenced[pid]) ui.silenced[pid] = false;
    const izukuItem = S.itemsFor(ui.game, pid).find(({ opening, result }) => String(opening.id) === "89028" && !result.destroyed && !isMovedResult(result));
    const izukuInvoked = izukuItem ? null : (ui.invoked[pid] || []).find((c) => !c.destroyed && String(c.id) === "89028");
    if (izukuItem || izukuInvoked) {
      const izukuHeads = Math.random() < 0.5;
      showCoinAnim(izukuHeads);
      const izukuEntry = izukuItem ? izukuItem.opening : izukuInvoked;
      if (izukuHeads) {
        if (izukuItem) addCardStars(izukuItem.opening, pid, izukuItem.result, 1);
        else izukuInvoked.starDelta = (izukuInvoked.starDelta || 0) + 1;
      }
      logHistory({ type: "izuku-coin", pid, targetPid: pid, name: izukuEntry.name || izukuEntry.title || "Izuku Midoriya", anime: izukuEntry.anime || "", round: ui.game.index + 1, heads: izukuHeads, label: "Plus Ultra" });
    }
    saveGame();
    if (!ui.turnPassed[1 - pid]) {
      ui.turnActive = 1 - pid;
      if (ui.screen === "results") renderResults();
      else { renderAbilities(0); renderAbilities(1); refreshAfterAbility(); }
      maybeAutoPass();
      return;
    }
    if (ui.screen === "results") renderResults();
    else goNext();
    maybeAutoPass();
  }
  function abilityManaCost(pid, id, effect, params, baseMana) {
    const fixedMana = params && params.__fixedMana;
    if (fixedMana !== undefined && fixedMana !== null) return Math.max(0, Math.floor(Number(fixedMana) || 0));
    const stockMana = window.ABILITIES && window.ABILITIES[String(id || "")] ? window.ABILITIES[String(id || "")].mana : undefined;
    const rawBase = baseMana !== undefined && baseMana !== null ? baseMana : stockMana;
    const base = Number.isFinite(Number(rawBase)) ? Math.max(0, Math.floor(Number(rawBase))) : 1;
    let cost = base;
    if (effect === "bankai" && ui.game) {
    const item = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === String(id));
    const uses = item && item.result ? Number(item.result.bankaiUses || 0) : 0;
    const extra = params && params.extraMana !== undefined ? Math.max(0, Math.floor(Number(params.extraMana) || 0)) : (Number(paramDefault("bankai", "extraMana")) || 1);
      cost = base + uses * extra;
    }
    if (MANUAL_EFFECTS.has(effect)) cost += Number((ui.manualCostPlus || [])[pid] || 0);
    if (ui.game && id) {
      const kurokoItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === String(id));
      const kurokoOff = kurokoItem && kurokoItem.result ? Number(kurokoItem.result.kurokoDiscount || 0) : 0;
      if (kurokoOff > 0) cost = Math.max(1, cost - kurokoOff);
    }
    return cost;
  }
    function findSourceItem(pid, id, aliveOnly) {
    if (!ui.game || id === undefined || id === null || id === "") return undefined;
    const key = String(id);
    for (const poolPid of [pid, 1 - pid]) {
      const found = S.itemsFor(ui.game, poolPid).find(({ opening, result }) => String(opening.id) === key && (!aliveOnly || !result.destroyed));
      if (found) return found;
    }
    return undefined;
  }
  function isShikamaruBlocked(entry, pid, result) {
    if (!entry || String(entry.id) === "2007" || !ui.game) return false;
    const enemyWon = S.itemsFor(ui.game, 1 - pid).find(({ opening, result: res }) => !res.destroyed && (hasEffect(opening, "shikamaru-aura") || res.copiedPassive === "shikamaru-aura"));
    const enemyInvoked = enemyWon ? null : (ui.invoked[1 - pid] || []).find((opening) => !opening.destroyed && hasEffect(opening, "shikamaru-aura"));
    const holder = enemyWon ? enemyWon.opening : enemyInvoked;
    if (!holder) return false;
    const maxStars = paramForEntry(holder, "maxStars") ?? paramDefault("shikamaru-aura", "maxStars", 2);
    return cardStars(entry, pid, result) <= maxStars;
  }
  function ulquiorraTargetIndex(pid) {
    if (!ui.game) return -1;
    for (let idx = 0; idx < ui.game.openings.length; idx += 1) {
      if (ui.game.openings[idx] && String(ui.game.openings[idx].id) === "1081" && ui.game.results[idx] && ui.game.results[idx].winner === pid) return idx + 1;
    }
    return -1;
  }
function activateManualAbilityInner(pid, abilityIndex, asCopy) {
    if (!ui.game || !abilitiesActive()) return;
    const ability = ui.pendingAbilities[pid][abilityIndex];
    if (!ability || !MANUAL_EFFECTS.has(ability.effect)) return;
    const P = (key, fallback) => { const v = paramOf(ability, key); return v === undefined ? fallback : v; };
    if (Array.isArray(ui.silenced) && ui.silenced[pid]) { showToast("🔇 Estás silenciado: no puedes usar habilidades de maná hasta que acabe tu próximo turno."); return; }
    const hancockSourceItem = findSourceItem(pid, ability.id);
    if (hancockSourceItem && hancockSourceItem.result.hancockBlocked) { showToast(`«${ability.label}» está petrificada: no puede usar su habilidad.`); return; }
    if (hancockSourceItem && hancockSourceItem.result.abilityDisabled) { showToast(`«${ability.label}» está inutilizada: no puede usar su habilidad.`); return; }
        if (hancockSourceItem && isShikamaruBlocked(hancockSourceItem.opening, pid, hancockSourceItem.result)) { showToast(`«${ability.label}» está detenida por Shikamaru: no puede usar su habilidad.`); return; }
    if (ability.effect === "chrollo-copy") {
      const chrolloItem = findSourceItem(pid, ability.id, true);
      if (chrolloItem && ability.limit === "oncePerGame" && hasUsedOnce(chrolloItem.result, "chrollo-copy")) { showToast("Cazador de habilidades: solo 1 vez por partida."); return; }
      const chrolloHasTarget = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !result.abilityDisabled && !result.hancockBlocked && abilityFor(opening) && MANUAL_EFFECTS.has(abilityFor(opening).effect) && abilityFor(opening).effect !== "chrollo-copy");
      if (!chrolloHasTarget) { showToast("El rival no tiene habilidades manuales disponibles que copiar."); return; }
    }
    ensureTurnPhase();
    if (!asCopy && !canUseAbilityNow(pid, ability.effect)) { showToast(ui.screen === "results" || (ui.game && S.isResolved(ui.game.results[ui.game.index])) ? "No es tu turno: usa tus ⚡ cuando te toque." : "Esto se usa en tu turno de acciones, al acabar la puja."); return; }
    if (tauntRestrictionActive(pid, ability.effect) && !tauntLegalTaunters(pid, ability.effect, ability.params, ability.id).length) {
      showToast(`😡 No puedes lanzar «${ability.label}»: la provocación enemiga no ofrece un objetivo válido.`);
      return;
    }
    if (["poison-strike", "burn-one", "fire-strike", "poison-one"].includes(ability.effect)) {
      const hasTarget = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result))
        || (ui.invoked[1 - pid] || []).some((entry) => !entry.destroyed && !isUntargetable(entry));
      if (!hasTarget) { showToast(`«${ability.label}»: el rival no tiene cartas elegibles.`); return; }
    }
    if (ability.effect === "taunt-burn-random") {
      const aceSource = findSourceItem(pid, ability.id, true);
      if (aceSource && ability.limit === "oncePerGame" && hasUsedOnce(aceSource.result, "taunt-burn-random")) { showToast("Puño de fuego: solo 1 vez por partida."); return; }
      const targets = tauntFilteredEnemyTargets(pid, "taunt-burn-random", ability.params, ability.id, true);
      if (!targets.length) { showToast(`«${ability.label}»: no hay enemigos elegibles para quemar.`); return; }
    }
    if (ability.effect === "burn-all-enemies") {
      const hasTarget = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result))
        || (ui.invoked[1 - pid] || []).some((entry) => !entry.destroyed && !isUntargetable(entry));
      if (!hasTarget) { showToast(`«${ability.label}»: el rival no tiene cartas elegibles para quemar.`); return; }
    }
    if (ability.effect === "invoke-random-females") {
      const candidates = characterCatalog.filter((character) => character.gender === "Female" && Boolean(abilityFor(character)) && !alreadySummonedOrOwned(character.id));
      if (!candidates.length) { showToast(`«${ability.label}»: no quedan personajes femeninos con habilidad por invocar.`); return; }
    }
    if (ability.effect === "clean-one-destroyed") {
      const hasDestroyed = ui.game.results.some((entry) => entry && entry.destroyed && entry.destroyedOwner === pid)
        || (ui.invoked[pid] || []).some((entry) => entry && entry.destroyed);
      if (!hasDestroyed) { showToast(`«${ability.label}»: no tienes cartas eliminadas que limpiar.`); return; }
    }
    if (ability.effect === "clean-destroyed") {
      const source = findSourceItem(pid, ability.id, true);
      if (!source) { showToast(`«${ability.label}»: la carta ya no está en tu equipo.`); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(source.result, "clean-destroyed")) { showToast(`«${ability.label}»: solo 1 vez por partida.`); return; }
      const hasDestroyed = ui.game.results.some((entry) => entry && entry.destroyed)
        || [0, 1].some((ownerPid) => (ui.invoked[ownerPid] || []).some((entry) => entry && entry.destroyed));
      if (!hasDestroyed) { showToast(`«${ability.label}»: no hay cartas eliminadas que limpiar.`); return; }
    }
    if (ability.effect === "newgate-quake") {
      if (!findSourceItem(pid, ability.id, true)) { showToast(`${ability.label}: ya no está en tu equipo.`); return; }
      if (!livingEnemyTargets(pid, true, true).length) { showToast(`«${ability.label}»: el rival no tiene cartas elegibles a las que golpear.`); return; }
    }
    if (ability.effect === "switch-team-enemy") {
      if (!findSourceItem(pid, ability.id, true)) { showToast(`${ability.label}: ya no está en tu equipo.`); return; }
      const switchMaxStars = P("maxStars", 2);
      const switchEnemyPid = 1 - pid;
      const switchSlotOk = S.itemsFor(ui.game, switchEnemyPid).some(({ opening, result }) => (
        !result.destroyed && !isUntargetable(opening, result) && cardStars(opening, switchEnemyPid, result) <= switchMaxStars
      ));
      const switchInvOk = (ui.invoked[switchEnemyPid] || []).some((entry) => (
        entry && !entry.destroyed && !isUntargetable(entry) && cardStars(entry, switchEnemyPid, invokedCardPseudo(entry)) <= switchMaxStars
      ));
      if (!switchSlotOk && !switchInvOk) {
        showToast(`«${ability.label}»: el rival no tiene cartas de ${switchMaxStars}★ o menos que puedas cambiar.`);
        return;
      }
    }
    if (ability.effect === "double-stars") {
      const doubleItemNow = findSourceItem(pid, ability.id, true);
      if (!doubleItemNow || hasUsedOnce(doubleItemNow.result, "double-stars")) {
        showToast(doubleItemNow ? `${ability.label}: solo 1 vez por partida.` : `${ability.label}: ya no está en tu equipo.`);
        return;
      }
    }
    if (ability.effect === "roll-stars-shield") {
      if (!findSourceItem(pid, ability.id, true)) { showToast(`${ability.label}: ya no está en tu equipo.`); return; }
    }
    if (ability.effect === "delete-cheapest-rival" && !deletableItems(pid).length) {
      showToast("El rival no tiene cartas borrables: guarda la habilidad.");
      return;
    }
    if (ability.effect === "delete-random-rival" && !deletableItems(pid, true).length) {
      showToast("El rival no tiene cartas borrables: guarda la habilidad.");
      return;
    }
    if (ability.effect === "discard-delete-rival") {
      const targets = deletableItems(pid).filter(({ opening }) => {
        const charIndex = characterIndexById.get(String(opening.id));
        return charIndex !== undefined && baseStarsForIndex(charIndex) <= P("maxStars", 4);
      });
      if (!targets.length) {
        showToast(`El rival no tiene cartas de ${P("maxStars", 4)}★ o menos borrables: guarda «Por el rey».`);
        return;
      }
    }
    if (ability.effect === "ulquiorra-peek") {
      const currentU = ui.game.results[ui.game.index];
      if (!currentU || (currentU.winner !== null && currentU.winner !== undefined) || currentU.unsold || !(ui.ulquiorraPeek[pid] === ui.game.index || ulquiorraTargetIndex(pid) === ui.game.index)) {
        showToast("El cambio de Ulquiorra solo vale en la puja siguiente sin resolver.");
        return;
      }
    }
    if (ability.effect === "reroll-current") {
      const current = ui.game.results[ui.game.index];
      if (!current || (current.winner !== null && current.winner !== undefined) || current.unsold) {
        showToast("El reroll solo vale durante una puja sin resolver.");
        return;
      }
    }
    if (ability.effect === "explosion-both") {
      const ownIndex = (S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "89361") || {}).index;
      const ownCandidates = S.itemsFor(ui.game, pid).filter((item) => item.index !== ownIndex && !isImmortal(item.opening) && !ui.protectedIds[pid].includes(String(item.opening.id)));
      if (!ownCandidates.length && !deletableItems(pid, false, Number(P("canHitUntargetable", 0)) > 0).length) {
        showToast("No hay cartas que puedan explotar: guarda «¡Explosión!».");
        return;
      }
    }
    if (ability.effect === "swap-one-anime" && !S.itemsFor(ui.game, pid).some(({ opening }) => String(opening.id) !== "11")) {
      showToast("No tienes cartas propias para intercambiar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "pay5-delete-any" && S.saldoBefore(ui.game, pid, ui.game.results.length) < P("cost", 5)) {
      showToast(`No tienes ${P("cost", 5)} € para pagar la eliminación: guarda la habilidad.`);
      return;
    }
    if (ability.effect === "revive-own-destroyed" && !ui.game.results.some((entry) => entry.destroyed && entry.destroyedOwner === pid) && !(ui.invoked[pid] || []).some((c) => c.destroyed)) {
      showToast("No tienes cartas destruidas para revivir: guarda la habilidad.");
      return;
    }
    if (ability.effect === "poison-rival-card" && !S.itemsFor(ui.game, 1 - pid).length) {
      showToast("El rival no tiene cartas que envenenar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "renji-roar" && !S.itemsFor(ui.game, 1 - pid).length) {
      showToast("El rival no tiene cartas a las que rugir: guarda la habilidad.");
      return;
    }
    if (ability.effect === "karma-sting") {
      const karmaItemNow = findSourceItem(pid, ability.id, true);
      if (!karmaItemNow) { showToast("Karma ya no está en tu equipo."); return; }
      const karmaStarsNow = cardStars(karmaItemNow.opening, pid, karmaItemNow.result);
      const karmaTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isMovedResult(result) && !isUntargetable(opening, result) && !isMarcoCard(opening) && cardStars(opening, 1 - pid, result) < karmaStarsNow);
      if (!karmaTargetNow) { showToast("Karma: el rival no tiene cartas vivas con menos estrellas que él."); return; }
    }
    if (ability.effect === "steal-up-to-3-stars" && !S.itemsFor(ui.game, 1 - pid).some(({ opening }) => {
      const charIndex = characterIndexById.get(String(opening.id));
      return charIndex !== undefined && baseStarsForIndex(charIndex) <= P("maxStars", 3)
        && !ui.protectedIds[1 - pid].includes(String(opening.id)) && !isImmortal(opening) && !isUntargetable(opening);
    })) {
      showToast(`El rival no tiene cartas de ${P("maxStars", 3)}★ o menos robables: guarda «Bungee Gum».`);
      return;
    }
    if (ability.effect === "send-last-won") {
      const usoppItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.usopp);
      const afterUsopp = usoppItem ? S.itemsFor(ui.game, pid).filter(({ index: itemIndex }) => itemIndex > usoppItem.index) : [];
      if (!afterUsopp.length) {
        showToast("No has ganado ninguna carta después de Usopp: guarda la habilidad.");
        return;
      }
    }
    if (ability.effect === "alluka-trade-revive") {
      const hasDestroyed = ui.game.results.some((entry) => entry.destroyed && entry.destroyedOwner === pid) || (ui.invoked[pid] || []).some((c) => c.destroyed);
      const hasSacrifice = [0, 1].some((ownerPid) => S.itemsFor(ui.game, ownerPid).some(({ opening }) => String(opening.id) !== ID.alluka && !ui.protectedIds[ownerPid].includes(String(opening.id)) && !isImmortal(opening)));
      if (!hasDestroyed) {
        showToast("No tienes cartas destruidas para revivir: guarda la habilidad.");
        return;
      }
      if (!hasSacrifice) {
        showToast("No hay otra carta viva para sacrificar: guarda la habilidad.");
        return;
      }
    }
    if (ability.effect === "switch-team-self" && !Boolean(findSourceItem(pid, ability.id))) {
      showToast("Sasuke ya no está en tu equipo: guarda la habilidad.");
      return;
    }
    if (ability.effect === "equalize-ally-points" && !S.itemsFor(ui.game, pid).some(({ opening }) => String(opening.id) !== String(ability.id))) {
      showToast("No tienes otro aliado para igualar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "copy-ability" && !ui.game.openings.some((opening, openingIndex) => String(opening.id) !== ID.kakashi && abilityFor(opening) && MANUAL_EFFECTS.has(abilityFor(opening).effect) && ui.game.results[openingIndex] && ui.game.results[openingIndex].winner === 1 - pid && !ui.game.results[openingIndex].destroyed)) {
      showToast("No hay ninguna habilidad que copiar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "move-up-to-3-stars" && ![0, 1].some((ownerPid) => S.itemsFor(ui.game, ownerPid).some(({ opening, result }) => {
      const charIndex = characterIndexById.get(String(opening.id));
      return !result.destroyed && charIndex !== undefined && baseStarsForIndex(charIndex) <= P("maxStars", 3) && !isUntargetable(opening);
    }))) {
      showToast(`No hay cartas de ${P("maxStars", 3)}★ o menos movibles: guarda la habilidad.`);
      return;
    }
    if (ability.effect === "minus-two-enemies" && !S.itemsFor(ui.game, 1 - pid).length) {
      showToast("El rival no tiene cartas que debilitar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "pay5-invoke-ally" && S.saldoBefore(ui.game, pid, ui.game.results.length) < P("cost", 5)) {
      showToast(`No tienes ${P("cost", 5)} € para invocar un aliado: guarda la habilidad.`);
      return;
    }
    if (ability.effect === "law-swap") {
      const lawItemNow = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "13767");
      if (!lawItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(lawItemNow.result, "law-swap"))) {
        showToast("Law ya no puede intercambiar posiciones.");
        return;
      }
    }
    if (ability.effect === "discard-delete-rival" && !S.itemsFor(ui.game, pid).some(({ opening }) => String(opening.id) === "mal-12300")) {
      showToast("Neferpitou ya no está en tu equipo.");
      return;
    }
    if (ability.effect === "transform-own" && !S.itemsFor(ui.game, pid).some(({ opening }) => String(opening.id) !== "mal-2455" && !ui.protectedIds[pid].includes(String(opening.id)))) {
      showToast("No tienes cartas propias para transformar: guarda la habilidad.");
      return;
    }
    if (ability.effect === "win-current-auction") {
      const gojouItemNow = findSourceItem(pid, ability.id, true);
      if (!gojouItemNow) { showToast("Gojou ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(gojouItemNow.result, "win-current-auction")) { showToast("Infinito: solo 1 vez por partida."); return; }
      const currentWin = ui.game.results[ui.game.index];
      if (ui.screen === "results" || ui.game.finished || !currentWin || S.isResolved(currentWin)) { showToast("Infinito: solo vale durante una puja sin resolver."); return; }
      if (!S.canPlayerWin(ui.game, pid, ui.game.index)) { showToast("Infinito: no tienes hueco o saldo para ganar la puja."); return; }
    }
    if (ability.effect === "divide-stars" && !S.itemsFor(ui.game, 1 - pid).length) {
      showToast(`El rival no tiene cartas que dividir: guarda «${ability.label}».`);
      return;
    }
    if (ability.effect === "divide-stars" && ui.turnRound !== ui.game.results.length - 1) {
      const zoroItemNow = findSourceItem(pid, ability.id);
      if (zoroItemNow && ability.limit === "oncePerRound" && hasUsedRound(zoroItemNow.result, "divide-stars", ui.turnRound)) {
        showToast(`${ability.label}: solo 1 vez por ronda (sin límite en la ronda final).`);
        return;
      }
    }
    if (ability.effect === "rival-damage" || ability.effect === "destroy-planet") {
      const holderItemNow = findSourceItem(pid, ability.id, true);
      if (!holderItemNow) { showToast(`${ability.label}: ya no está en tu equipo.`); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(holderItemNow.result, ability.effect)) {
        showToast(`${ability.label}: solo 1 vez por partida.`);
        return;
      }
    }
    if (ability.effect === "rival-damage") {
      const rivalSlotOk = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result));
      const rivalInvOk = (ui.invoked[1 - pid] || []).some((entryInv) => entryInv && !entryInv.destroyed && !isUntargetable(entryInv));
      if (!rivalSlotOk && !rivalInvOk) { showToast(`${ability.label}: el rival no tiene cartas elegibles.`); return; }
    }
    if (ability.effect === "bless-lowest-ally") {
      const hasAlly = S.itemsFor(ui.game, pid).some(({ result }) => !result.destroyed) || (ui.invoked[pid] || []).some((entryInv) => entryInv && !entryInv.destroyed);
      if (!hasAlly) { showToast(`${ability.label}: no tienes cartas vivas a las que dar estrellas.`); return; }
    }
    if (ability.effect === "invoke-pikachu") {
      const ashItem = findSourceItem(pid, ability.id);
      if (!ashItem || (ability.limit === "oncePerGame" && hasUsedOnce(ashItem.result, "invoke-pikachu"))) {
        showToast(ashItem ? "Ya has invocado a Pikachu en esta partida." : "Ash ya no está en tu equipo.");
        return;
      }
    }
    if (ability.effect === "purge-invoked" && !(ui.invoked[1 - pid] || []).length) {
      showToast("El rival no tiene cartas invocadas o robadas que destruir: guarda «Final Flash».");
      return;
    }
    if (ability.effect === "bankai") {
      const ichigoItemPre = findSourceItem(pid, ability.id);
      if (!ichigoItemPre) { showToast("Ichigo ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerRound" && hasUsedRound(ichigoItemPre.result, "bankai", ui.turnRound)) { showToast("Bankai: solo 1 vez por ronda."); return; }
    }
    if (ability.effect === "expand-team-slot" && ability.limit === "oncePerGame") {
      const maiItemPre = findSourceItem(pid, ability.id);
      if (maiItemPre && hasUsedOnce(maiItemPre.result, "expand-team-slot")) { showToast("Pata de conejo: solo 1 vez por partida."); return; }
    }
    if (ability.effect === "explosion-both" && ability.limit === "oncePerGame") {
      const meguminItemPre = findSourceItem(pid, ability.id);
      if (meguminItemPre && hasUsedOnce(meguminItemPre.result, "explosion-both")) { showToast("¡Explosión!: solo 1 vez por partida."); return; }
    }
    if (ability.effect === "steal-mana" && (ability.limit === "oncePerRound" || ability.limit === "oncePerGame")) {
      const marinItem = findSourceItem(pid, ability.id);
      if (marinItem && ability.limit === "oncePerGame" && hasUsedOnce(marinItem.result, "steal-mana")) { showToast("Manos rápidas: solo 1 vez por partida."); return; }
      if (marinItem && ability.limit === "oncePerRound" && hasUsedRound(marinItem.result, "steal-mana", ui.turnRound)) { showToast("Manos rápidas: solo 1 vez por turno."); return; }
    }
    if (ability.effect === "invoke-puck" || ability.effect === "invoke-sukuna") {
      const summonerItem = findSourceItem(pid, ability.id);
      if (!summonerItem || (ability.limit === "oncePerGame" && hasUsedOnce(summonerItem.result, ability.effect))) {
        showToast(summonerItem ? `${ability.label}: ya lo has invocado en esta partida.` : `${ability.label}: el invocador ya no está en tu equipo.`);
        return;
      }
    }
    if (ability.effect === "retumbar" && !S.itemsFor(ui.game, 1 - pid).length && !(ui.invoked[1 - pid] || []).length) {
      showToast("El rival no tiene cartas a las que retumbar: guarda «Retumbar».");
      return;
    }
    if (ability.effect === "steal-3-stars" && ability.limit === "oncePerRound") { const kanekiItemNow = findSourceItem(pid, ability.id); if (kanekiItemNow && hasUsedRound(kanekiItemNow.result, "steal-3-stars", ui.turnRound)) { showToast("Hambre: solo 1 vez por turno."); return; } }
    if (ability.effect === "steal-3-stars" && !S.itemsFor(ui.game, 1 - pid).length) {
      showToast("El rival no tiene cartas a las que robar estrellas.");
      return;
    }
    if (ability.effect === "geass-transfer" && (!S.itemsFor(ui.game, pid).length || !S.itemsFor(ui.game, 1 - pid).length)) {
      showToast(`${ability.label}: necesitas una carta tuya y una del rival.`);
      return;
    }
    if (ability.effect === "unprotect" && !S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => ui.protectedIds[1 - pid].includes(String(opening.id)) || result.protected || result.shield)) {
      showToast("El rival no tiene cartas protegidas ni con escudo.");
      return;
    }
    if (ability.effect === "extend-slots") {
      const frierenItem = findSourceItem(pid, ability.id);
      if (frierenItem && ability.limit === "oncePerGame" && hasUsedOnce(frierenItem.result, "extend-slots")) { showToast("Mil años: solo 1 vez por partida."); return; }
    }
    if (ability.effect === "crush-below") {
      const holderItem = findSourceItem(pid, ability.id);
      if (!holderItem) { showToast("El portador ya no está en tu equipo."); return; }
      const crushLimitNow = paramOf(ability, "starsLimit") ?? 0;
      const crushHolderStarsNow = cardStars(holderItem.opening, pid, holderItem.result);
      const crushQualifiesNow = (starsNow) => (crushLimitNow > 0 ? starsNow <= crushLimitNow : starsNow < crushHolderStarsNow);
      const crushTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening) && crushQualifiesNow(cardStars(opening, 1 - pid, result)))
        || (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !isUntargetable(entryInv) && !isMarcoCard(entryInv) && crushQualifiesNow(cardStars(entryInv, 1 - pid, { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) })));
      if (!crushTargetNow) { showToast("El rival no tiene cartas elegibles a las que aplastar: guarda la habilidad."); return; }
    }
    if (ability.effect === "psychic-destroy-weaker") {
      const holderItem = findSourceItem(pid, ability.id);
      if (!holderItem) { showToast("Kusuo ya no está en tu equipo."); return; }
      const holderStarsNow = cardStars(holderItem.opening, pid, holderItem.result);
      const slotOk = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening) && cardStars(opening, 1 - pid, result) < holderStarsNow);
      const invOk = (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !isUntargetable(entryInv) && !isMarcoCard(entryInv) && cardStars(entryInv, 1 - pid, { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) }) < holderStarsNow);
      if (!slotOk && !invOk) { showToast("Kusuo: el rival no tiene cartas elegibles con menos estrellas que él (sin protección ni escudo)."); return; }
    }
    if (ability.effect === "demon-hunt" || ability.effect === "flame-alchemy") {
      const holderItem = findSourceItem(pid, ability.id);
      if (!holderItem) { showToast(`${ability.label}: ya no está en tu equipo.`); return; }
      const slotOk = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening));
      const invOk = (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !isUntargetable(entryInv) && !isMarcoCard(entryInv));
      if (!slotOk && !invOk) { showToast(`${ability.label}: el rival no tiene cartas elegibles.`); return; }
    }
    if (ability.effect === "beerus-hakai") {
      const beerusItem = findSourceItem(pid, ability.id);
      if (!beerusItem || (ability.limit === "oncePerGame" && hasUsedOnce(beerusItem.result, "beerus-hakai"))) { showToast(beerusItem ? "Hakai: solo 1 vez por partida." : "Beerus ya no está en tu equipo."); return; }
      if (!S.itemsFor(ui.game, 1 - pid).length) { showToast("El rival no tiene cartas que eliminar: guarda «Hakai»."); return; }
    }
    if (pendingSourceDestroyed(pid, ability)) {
      showToast(ability.label + ": su carta está eliminada; la habilidad no puede usarse hasta que reviva.");
      return;
    }
    if (ability.effect === "buu-cookie") {
      const buuItemNow = findSourceItem(pid, ability.id);
      if (!buuItemNow || buuItemNow.result.destroyed || buuItemNow.result.cookie) {
        showToast("Majin Buu no puede transformar: ya no está en tu equipo o es una galleta.");
        return;
      }
      if (!S.itemsFor(ui.game, 1 - pid).length) {
        showToast("El rival no tiene cartas que convertir en galleta.");
        return;
      }
    }
    if (ability.effect === "steal-one-star-men") {
      const makimaItemNow = findSourceItem(pid, ability.id);
      if (makimaItemNow && ability.limit === "oncePerGame" && hasUsedOnce(makimaItemNow.result, "steal-one-star-men")) { showToast("Control: solo 1 vez por partida."); return; }
    }
    if (ability.effect === "pochita-bite") {
      const pochitaItemNow = findSourceItem(pid, ability.id);
      if (pochitaItemNow && ability.limit === "oncePerGame" && hasUsedOnce(pochitaItemNow.result, "pochita-bite")) { showToast("Mordisco: solo 1 vez por partida."); return; }
      if (!S.itemsFor(ui.game, 1 - pid).length) { showToast("El rival no tiene cartas que morder: guarda «Mordisco»."); return; }
    }
    if (ability.effect === "transform-five") {
      const gintokiItemNow = findSourceItem(pid, ability.id);
      if (gintokiItemNow && ability.limit === "oncePerGame" && hasUsedOnce(gintokiItemNow.result, "transform-five")) { showToast("Transformación: solo 1 vez por partida."); return; }
    }
    if (ability.effect === "saitama-punch" && !deletableItems(pid).length) { showToast("El rival no tiene cartas eliminables: guarda «Golpe serio»."); return; }
    if (ability.effect === "galaxy-impact") {
      const garpItemNow = findSourceItem(pid, ability.id);
      if (!garpItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(garpItemNow.result, "galaxy-impact"))) { showToast(garpItemNow ? "Galaxy Impact: solo 1 vez por partida." : "Garp ya no está en tu equipo."); return; }
      const galaxyTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening))
        || (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !isUntargetable(entryInv) && !isMarcoCard(entryInv));
      if (!galaxyTargetNow) { showToast("El rival no tiene cartas elegibles para Galaxy Impact (vivas)."); return; }
    }
    if (ability.effect === "kamusari") {
      const shanksItemNow = findSourceItem(pid, ability.id);
      if (!shanksItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(shanksItemNow.result, "kamusari"))) { showToast(shanksItemNow ? "Kamusari: solo 1 vez por partida." : "Shanks ya no está en tu equipo."); return; }
      if (!S.itemsFor(ui.game, 1 - pid).length) { showToast("El rival no tiene cartas para Kamusari."); return; }
    }
    if (ability.effect === "nobara-sting") {
      const nobaraItemNow = findSourceItem(pid, ability.id, true);
      if (!nobaraItemNow) { showToast("Nobara ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(nobaraItemNow.result, "nobara-sting")) { showToast("Clavo de paja: solo 1 vez por partida."); return; }
      const nobaraTargetNow = (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !ui.protectedIds[1 - pid].includes(String(entryInv.id)) && !isImmortal(entryInv) && !isUntargetable(entryInv) && !isMarcoCard(entryInv));
      if (!nobaraTargetNow) { showToast("Nobara: el rival no tiene invocaciones elegibles."); return; }
    }
    if (ability.effect === "bakugou-dice") {
      const bakugouItemNow = findSourceItem(pid, ability.id, true);
      if (!bakugouItemNow) { showToast("Bakugou ya no está en tu equipo."); return; }
      const bakugouTargetsNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening))
        || (ui.invoked[1 - pid] || []).some((entryInv) => !entryInv.destroyed && !isUntargetable(entryInv) && !isMarcoCard(entryInv));
      if (!bakugouTargetsNow) { showToast("Bakugou: ninguna carta del rival es elegible (viva)."); return; }
    }
    if (ability.effect === "garou-hunt") {
      const garouItemNow = findSourceItem(pid, ability.id, true);
      if (!garouItemNow) { showToast("Garou ya no está en tu equipo."); return; }
      const garouLimitNow = paramOf(ability, "starsLimit") ?? 3;
      const garouTargetsNow = S.itemsFor(ui.game, 1 - pid).filter(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening) && cardStars(opening, 1 - pid, result) <= garouLimitNow);
      if (!garouTargetsNow.length) { showToast(`Garou: ninguna carta del rival cumple los requisitos (viva y de ${garouLimitNow}★ o menos).`); return; }
    }
    if (ability.effect === "titan-form") {
      const titanItemNow = findSourceItem(pid, ability.id, true);
      if (!titanItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(titanItemNow.result, "titan-form"))) { showToast(titanItemNow ? "Titán Colosal: solo 1 vez por partida." : "Armin ya no está en tu equipo."); return; }
    }
    if (ability.effect === "odokawa-discard") {
      const odokawaItemNow = findSourceItem(pid, ability.id, true);
      if (!odokawaItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(odokawaItemNow.result, "odokawa-discard"))) { showToast(odokawaItemNow ? "Último viaje: solo 1 vez por partida." : "Odokawa ya no está en tu equipo."); return; }
      const odokawaCostNow = paramOf(ability, "euros") ?? 10;
      if (S.saldoBefore(ui.game, pid, ui.game.results.length) < odokawaCostNow) { showToast(`Odokawa: necesitas ${odokawaCostNow} € para hacer el viaje.`); return; }
      const odokawaAllyNow = S.itemsFor(ui.game, pid).some(({ opening, result }) => String(opening.id) !== String(ability.id) && !result.destroyed && !isMovedResult(result));
      if (!odokawaAllyNow) { showToast("Odokawa: no tienes otra carta aliada viva en hueco para eliminar."); return; }
    }
    if (ability.effect === "final-flash") {
      const vegetaItemNow = findSourceItem(pid, ability.id);
      if (!vegetaItemNow || (ability.limit === "oncePerGame" && hasUsedOnce(vegetaItemNow.result, "final-flash"))) { showToast(vegetaItemNow ? "Final Flash: solo 1 vez por partida." : "Vegeta ya no está en tu equipo."); return; }
      const finalFlashTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isUntargetable(opening, result) && !isMarcoCard(opening));
      if (!finalFlashTargetNow) { showToast("El rival no tiene cartas elegibles para Final Flash."); return; }
    }
    if (ability.effect === "marco-heal") {
      const marcoItemNow = findSourceItem(pid, ability.id);
      if (!marcoItemNow) { showToast("Marco ya no está en tu equipo."); return; }
      const healableNow = S.itemsFor(ui.game, pid).some(({ opening, result }) => {
        if (result.destroyed) return false;
        const idxNow = characterIndexById.get(String(opening.id));
        return idxNow !== undefined && cardStars(opening, pid, result) < baseStarsForIndex(idxNow);
      });
      if (!healableNow) { showToast("Ningún aliado está por debajo de sus estrellas base: guarda la curación."); return; }
    }
    if (ability.effect === "death-note" && !Boolean(findSourceItem(pid, ability.id))) { showToast("Light ya no está en tu equipo."); return; }
    if (ability.effect === "askeladd-double") {
      const askeladdItemNow = findSourceItem(pid, ability.id);
      if (!askeladdItemNow || askeladdItemNow.result.destroyed) { showToast("Askeladd ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(askeladdItemNow.result, "askeladd-double")) { showToast("Guerrero elegido: solo 1 vez por partida."); return; }
      const askeladdCostNow = paramOf(ability, "euros") ?? 5;
      if (S.saldoBefore(ui.game, pid, ui.game.results.length) < askeladdCostNow) { showToast(`Askeladd: necesitas ${askeladdCostNow} € para elegir guerrero.`); return; }
      const askeladdStarsNow = cardStars(askeladdItemNow.opening, pid, askeladdItemNow.result);
      const askeladdAllyNow = S.itemsFor(ui.game, pid).some(({ opening, result }) => String(opening.id) !== String(ability.id) && !result.destroyed && !isMovedResult(result) && cardStars(opening, pid, result) < askeladdStarsNow);
      if (!askeladdAllyNow) { showToast("Askeladd: ningún aliado vivo tiene menos estrellas que él."); return; }
    }
    if (ability.effect === "hancock-stone") {
      const hancockItemNow = findSourceItem(pid, ability.id, true);
      if (!hancockItemNow) { showToast("Hancock ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(hancockItemNow.result, "hancock-stone")) { showToast("Mero Mero: solo 1 vez por partida."); return; }
      const hancockTargetStarsNow = paramOf(ability, "targetStars") ?? 1;
      const hancockTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => opening.gender === "Male" && !result.destroyed && !isMovedResult(result) && !isUntargetable(opening, result) && !isMarcoCard(opening) && cardStars(opening, 1 - pid, result) > hancockTargetStarsNow);
      if (!hancockTargetNow) { showToast("Hancock: el rival no tiene hombres vivos con más de " + hancockTargetStarsNow + " estrella(s)."); return; }
    }
    if (ability.effect === "kuroko-discount") {
      const kurokoItemNow = findSourceItem(pid, ability.id, true);
      if (!kurokoItemNow) { showToast("Kuroko ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(kurokoItemNow.result, "kuroko-discount")) { showToast("Pase fantasma: solo 1 vez por partida."); return; }
      const kurokoTargetNow = S.itemsFor(ui.game, pid).some(({ opening, result }) => {
        const allyAbility = abilityFor(opening);
        if (!allyAbility || !MANUAL_EFFECTS.has(allyAbility.effect) || result.destroyed || isMovedResult(result) || result.kurokoDiscount) return false;
        return abilityManaCost(pid, opening.id, allyAbility.effect, allyAbility.params, allyAbility.mana) >= 2;
      });
      if (!kurokoTargetNow) { showToast("Kuroko: ningún aliado tiene una habilidad manual de 2 o más de maná sin abaratar."); return; }
    }
    if (ability.effect === "netero-sacrifice") {
      const neteroItemNow = findSourceItem(pid, ability.id, true);
      if (!neteroItemNow) { showToast("Netero ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(neteroItemNow.result, "netero-sacrifice")) { showToast("Corazón del cazador: solo 1 vez por partida."); return; }
      const neteroStarsNow = cardStars(neteroItemNow.opening, pid, neteroItemNow.result);
      const neteroTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isMovedResult(result) && !isUntargetable(opening, result) && !isMarcoCard(opening) && cardStars(opening, 1 - pid, result) > neteroStarsNow);
      if (!neteroTargetNow) { showToast("Netero: el rival no tiene cartas vivas con más estrellas que él."); return; }
    }
    if (ability.effect === "dazai-sacrifice") {
      const dazaiItemNow = findSourceItem(pid, ability.id, true);
      if (!dazaiItemNow) { showToast("Dazai ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(dazaiItemNow.result, "dazai-sacrifice")) { showToast("Indigno de ser humano: solo 1 vez por partida."); return; }
      const dazaiTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isMovedResult(result) && !isUntargetable(opening, result) && !isMarcoCard(opening));
      if (!dazaiTargetNow) { showToast("Dazai: el rival no tiene cartas vivas elegibles."); return; }
    }
    if (ability.effect === "social-pressure" || ability.effect === "star-platinum" || ability.effect === "anti-magic" || ability.effect === "magic-donut" || ability.effect === "cavalry-charge") {
      const stateItemNow = findSourceItem(pid, ability.id, true);
      if (!stateItemNow) { showToast(`«${ability.label}»: su carta ya no está en tu equipo.`); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(stateItemNow.result, ability.effect)) { showToast(`«${ability.label}»: solo 1 vez por partida.`); return; }
      if (ability.effect === "magic-donut" && S.saldoBefore(ui.game, pid, ui.game.results.length) < 5) { showToast("Donut mágico: necesitas 5 € para pagarlo."); return; }
      if (ability.effect === "cavalry-charge") {
        const chargeAllyOk = S.itemsFor(ui.game, pid).some(({ result }) => !result.destroyed);
        const chargeEnemyOk = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isMovedResult(result) && !ui.protectedIds[1 - pid].includes(String(opening.id)) && !result.protected && !isImmortal(opening, result) && !isUntargetable(opening, result) && !isMarcoCard(opening));
        if (!chargeAllyOk) { showToast("Carga de caballería: no tienes aliados vivos."); return; }
        if (!chargeEnemyOk) { showToast("Carga de caballería: el rival no tiene cartas elegibles."); return; }
      }
    }
    if (ability.effect === "rem-silence") {
      const remItemNow = findSourceItem(pid, ability.id, true);
      if (!remItemNow) { showToast("Rem ya no está en tu equipo."); return; }
      if (ability.limit === "oncePerGame" && hasUsedOnce(remItemNow.result, "rem-silence")) { showToast(`${ability.label}: solo 1 vez por partida.`); return; }
      const remTargetNow = S.itemsFor(ui.game, 1 - pid).some(({ opening, result }) => !result.destroyed && !isMovedResult(result) && !isUntargetable(opening, result) && !isMarcoCard(opening) && !result.abilityDisabled && !result.hancockBlocked && abilityFor(opening) && MANUAL_EFFECTS.has(abilityFor(opening).effect));
      if (!remTargetNow) { showToast("Rem: el rival no tiene cartas vivas con habilidad manual disponibles."); return; }
    }
    if (ability.effect === "koro-teach") {
      const koroItemNow = findSourceItem(pid, ability.id);
      if (!koroItemNow) { showToast("Koro-sensei ya no está en tu equipo."); return; }
      const koroStarsNow = cardStars(koroItemNow.opening, pid, koroItemNow.result);
      const weakerAlliesNow = S.itemsFor(ui.game, pid).filter(({ opening, result }) => String(opening.id) !== String(ability.id) && !result.destroyed && cardStars(opening, pid, result) < koroStarsNow);
      if (!weakerAlliesNow.length) { showToast("Koro-sensei: ningún aliado tiene menos estrellas que él."); return; }
    }
    if (ability.effect === "protect-buff") {
      const rukiaItemNow = findSourceItem(pid, ability.id);
      if (!rukiaItemNow || rukiaItemNow.result.destroyed) { showToast("Rukia ya no está en tu equipo."); return; }
      const otherAlliesNow = S.itemsFor(ui.game, pid).some(({ opening, result }) => String(opening.id) !== String(ability.id) && !result.destroyed);
      if (!otherAlliesNow) { showToast("Rukia: no tienes otra carta viva a la que proteger."); return; }
    }
    const manaCost = abilityManaCost(pid, ability.id, ability.effect, ability.params, ability.mana);
    if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
    if (ui.game.mana[pid] < manaCost) {
      showToast(`Sin maná suficiente (necesitas ${manaCost}).`);
      return;
    }
    ui.game.mana[pid] -= manaCost;
    { // Nagisa observer: +1 star per paid manual activation by own team
      const nagWon = S.itemsFor(ui.game, pid).filter(({ opening, result: nagRes }) => !nagRes.destroyed && ui.game.results.includes(nagRes) && hasEffect(opening, "nagisa-observer"));
      nagWon.forEach(({ opening, result: nagRes }) => addCardStars(opening, pid, nagRes, 1));
      const nagInv = (ui.invoked[pid] || []).filter((opening) => !opening.destroyed && hasEffect(opening, "nagisa-observer"));
      nagInv.forEach((opening) => { opening.starDelta = (opening.starDelta || 0) + 1; });
      if (nagWon.length || nagInv.length) showToast("👀 Nagisa gana 1 estrella por la activación de tu equipo.");
    }
    const round = ui.game.index + 1;
    const label = ability.label;
    const desc = ability.desc || "";

    // Kise (perfect-copy): captura la próxima manual del rival con su maná efectivo pagado.
    if ((ui.perfectCopyArmed || [])[1 - pid]) {
      const kiseItem = S.itemsFor(ui.game, 1 - pid).find(({ opening, result: kiseResult }) => !kiseResult.destroyed && (hasEffect(opening, "perfect-copy") || kiseResult.copiedPassive === "perfect-copy"));
      if (kiseItem) {
        ui.perfectCopyArmed[1 - pid] = false;
        if (!Array.isArray(ui.perfectCopyQueue)) ui.perfectCopyQueue = [null, null];
        ui.perfectCopyQueue[1 - pid] = {
          id: String(kiseItem.opening.id),
          effect: ability.effect,
          label: ability.label,
          desc: ability.desc || "",
          params: { ...(ability.params || {}), __fixedMana: manaCost },
          mana: manaCost,
          limit: "unlimited",
          trigger: "manual",
        };
      }
    }

    if (ability.effect === "self-taunt") {
      const darkItem = findSourceItem(pid, ability.id, true);
      const darkInv = (ui.invoked[pid] || []).find((entry) => entry && !entry.destroyed && String(entry.id) === String(ability.id));
      if (darkItem || darkInv) {
        tauntOwnSource(pid, ability.id, label, round);
        const nameT = darkItem ? darkItem.opening.name : darkInv.name;
        showToast(`😡 ${label}: «${nameT || "Darkness"}» provoca a los rivales mientras esté viva.`);
      }
    } else if (ability.effect === "taunt-burn-random") {
      const aceItem = findSourceItem(pid, ability.id, true);
      if (aceItem && ability.limit === "oncePerGame") markUsedOnce(aceItem.result, "taunt-burn-random");
      const aceInvIdx = (ui.invoked[pid] || []).findIndex((entry) => entry && !entry.destroyed && String(entry.id) === String(ability.id));
      if (aceInvIdx >= 0) ui.invoked[pid][aceInvIdx] = { ...ui.invoked[pid][aceInvIdx], taunt: true };
      tauntOwnSource(pid, ability.id, label, round);
      const targets = tauntFilteredEnemyTargets(pid, "taunt-burn-random", ability.params, ability.id, true);
      if (targets.length) {
        const pick = targets[Math.floor(Math.random() * targets.length)];
        markBurned(pick, pick.owner, pid, label, round);
        showToast(`😡🔥 ${label}: Ace provoca y quema a «${pick.opening.name || pick.opening.title || ""}».`);
      } else {
        showToast(`😡 ${label}: Ace provoca a los rivales.`);
      }
    } else if (ability.effect === "burn-all-enemies") {
      let burnedCount = 0;
      S.itemsFor(ui.game, 1 - pid).forEach(({ opening, result, index: targetIndex }) => {
        if (result.destroyed || isUntargetable(opening, result)) return;
        if (markBurned({ kind: "slot", owner: 1 - pid, index: targetIndex, opening, result }, 1 - pid, pid, label, round)) burnedCount += 1;
      });
      (ui.invoked[1 - pid] || []).forEach((entry, idx) => {
        if (!entry || entry.destroyed || isUntargetable(entry)) return;
        if (markBurned({ kind: "invoked", owner: 1 - pid, invokedIndex: idx, opening: entry }, 1 - pid, pid, label, round)) burnedCount += 1;
      });
      showToast(`🔥 ${label}: ${burnedCount} carta(s) enemiga(s) quedan quemadas.`);
    } else if (ability.effect === "invoke-random-females") {
      const poolFemales = characterCatalog.filter((character) => character.gender === "Female" && Boolean(abilityFor(character)) && !alreadySummonedOrOwned(character.id));
      let summoned = 0;
      for (let k = 0; k < 3 && poolFemales.length; k += 1) {
        const pickedIdx = Math.floor(Math.random() * poolFemales.length);
        const picked = poolFemales.splice(pickedIdx, 1)[0];
        pushInvoked(pid, { ...picked });
        grantAiOnJoin(pid, picked);
        fireJoinEffects(pid, picked);
        logHistory({ type: "invoke", pid, name: picked.name || "", anime: picked.anime || "", round, label });
        summoned += 1;
      }
      showToast(`🧒 ${label}: Shinnosuke invoca a ${summoned} personaje(s) femenino(s) al azar.`);
    } else if (ability.effect === "poison-strike" || ability.effect === "burn-one" || ability.effect === "fire-strike" || ability.effect === "poison-one") {
      ui.targeting = { pid, effect: ability.effect, label, desc, sourceId: ability.id };
      const targetMsg = {
        "poison-strike": "Elige una carta enemiga para quitarle 1★ y envenenarla.",
        "burn-one": "Elige una carta enemiga para quemarla.",
        "fire-strike": "Elige una carta enemiga para quitarle 1★ y quemarla.",
        "poison-one": "Elige una carta enemiga para envenenarla.",
      }[ability.effect];
      showToast(`⚡ ${label}: ${targetMsg}`);
      openHistory();
    } else if (ability.effect === "clean-one-destroyed") {
      ui.targeting = { pid, effect: "clean-one-destroyed", label, desc, sourceId: ability.id };
      showToast(`🧹 ${label}: elige una carta aliada eliminada para limpiarla.`);
      openHistory();
    } else if (ability.effect === "clean-destroyed") {
      const source = findSourceItem(pid, ability.id, true);
      if (source && ability.limit === "oncePerGame") markUsedOnce(source.result, "clean-destroyed");
      let cleaned = 0;
      (ui.game.results || []).forEach((res, idx) => {
        if (res && res.destroyed) {
          ui.game.results[idx] = { winner: null, price: null, unsold: true, taunt: false, poisoned: false, burnTurns: 0 };
          cleaned += 1;
        }
      });
      [0, 1].forEach((ownerPid) => {
        const list = ui.invoked[ownerPid] || [];
        const kept = list.filter((entryInv) => !entryInv.destroyed);
        cleaned += list.length - kept.length;
        ui.invoked[ownerPid] = kept;
      });
      logHistory({ type: "clean-destroyed", pid, round, label, amount: cleaned });
      showToast(`🧹 ${label}: ${cleaned} carta(s) eliminada(s) salen del tablero.`);
    } else if (ability.effect === "win-current-auction") {
      const gojouItem = findSourceItem(pid, ability.id, true);
      if (gojouItem) {
        markUsedOnce(gojouItem.result, "win-current-auction");
        const winIndex = ui.game.index;
        if (!Array.isArray(ui.game.bids[winIndex])) ui.game.bids[winIndex] = ui.game.mode === "blind" ? [0, 0] : [1, 1];
        if (!(Number(ui.game.bids[winIndex][pid]) >= 1)) ui.game.bids[winIndex][pid] = 1;
        if (S.recordWinner(ui.game, pid, winIndex, { free: true })) {
          onRoundResolved(winIndex);
          showToast(`⚡ ${label}: ganas la puja sin pagar nada.`);
        } else {
          showToast(`⚡ ${label}: no se pudo ganar la puja.`);
        }
      }
      ui.targeting = null;
      refreshGame();
      return;
    } else if (ability.effect === "steal-one-star-men") {
      const makimaItemNow = findSourceItem(pid, ability.id);
      if (makimaItemNow) markUsedOnce(makimaItemNow.result, "steal-one-star-men");
      const stolenManual = S.itemsFor(ui.game, 1 - pid).filter(({ opening }) => baseStars(opening) <= (P("maxStars", 2)));
      stolenManual.forEach((item) => {
        moveCardResult(item.result, pid);
        item.result.stolenMakima = true;
        item.result.slotFreed = true;
        recordSlotLoss(1 - pid, pid, item.opening, round, label);
      });
      stolenManual.forEach((item) => grantAiOnJoin(pid, item.opening));
      if (stolenManual.length) { logHistory({ type: "makima", pid, targetPid: 1 - pid, name: `${stolenManual.length} carta(s) de 1-${P("maxStars", 2)}★`, round, label }); showToast(`🌀 ${label}: robas ${stolenManual.length} carta(s) del rival a tu equipo sin ocupar hueco.`); }
      else showToast(`🌀 ${label}: el rival no tiene cartas de 1-${P("maxStars", 2)}★ para robar.`);
    } else if (ability.effect === "death-note") {
      ui.targeting = { pid, effect: "death-note", label, desc, sourceId: ability.id };
      showToast("Elige una carta del rival para eliminarla con la Nota de muerte.");
      openHistory();
    } else if (ability.effect === "pochita-bite") {
      ui.targeting = { pid, effect: "pochita-bite", label, desc, sourceId: ability.id };
      showToast("Elige una carta del rival para morderla (−1 estrella).");
      openHistory();
    } else if (ability.effect === "transform-five") {
      const gintokiItem = findSourceItem(pid, ability.id);
      if (gintokiItem) {
        const seenIds = new Set(ui.game.openings.map((o) => String(o.id)));
        (ui.invoked[0] || []).concat(ui.invoked[1] || []).forEach((c) => seenIds.add(String(c.id)));
        const candidates = characterCatalog.filter((c) => {
          const ci = characterIndexById.get(String(c.id));
          return ci !== undefined && baseStarsForIndex(ci) >= 5 && !seenIds.has(String(c.id));
        });
        const picked = candidates[Math.floor(Math.random() * candidates.length)];
        if (!picked) {
          showToast(`✨ ${label}: no quedan personajes de 5★ por descubrir.`);
        } else {
          const prevName = gintokiItem.opening.name || "";
          const gIdx = gintokiItem.index;
          ui.game.openings[gIdx] = { ...picked };
          const curStarsT = cardStars(picked, pid, gintokiItem.result);
          if (curStarsT < 5) addCardStars(picked, pid, gintokiItem.result, 5 - curStarsT);
          else if (curStarsT > 5) damageCardStars(picked, pid, gintokiItem.result, curStarsT - 5);
          markUsedOnce(gintokiItem.result, "transform-five");
          const newAbilityT = abilityFor(picked);
          logHistory({ type: "transform-five", pid, name: `${prevName} → ${picked.name || ""}`, anime: picked.anime || "", round, label });
          if (newAbilityT && MANUAL_EFFECTS.has(newAbilityT.effect)) awardManualAbility(pid, picked, gIdx, gintokiItem.result);
          else if (newAbilityT) applyAutoAbility(pid, picked, gIdx, gintokiItem.result);
          showToast(`✨ ${label}: te transformas en «${picked.name || ""}» (5★) y ganas su habilidad.`);
        }
      }
    } else if (ability.effect === "saitama-punch") {
      const punchTargets = deletableItems(pid);
      if (punchTargets.length) {
        const punchTarget = punchTargets.reduce((best, item) => {
          const sBest = cardStars(best.opening, 1 - pid, best.result);
          const sItem = cardStars(item.opening, 1 - pid, item.result);
          if (sItem !== sBest) return sItem > sBest ? item : best;
          return Number(item.result.price || 0) > Number(best.result.price || 0) ? item : best;
        }, punchTargets[0]);
        clearWonResult(punchTarget.result);
        logHistory({ type: "saitama-punch", pid, targetPid: 1 - pid, name: punchTarget.opening.name || punchTarget.opening.title || "", anime: punchTarget.opening.anime || "", round: punchTarget.index + 1, label });
        showToast(`👊 ${label}: eliminas a «${punchTarget.opening.name}», la carta más fuerte del rival.`);
      }
    } else if (ability.effect === "delete-cheapest-rival") {
      const rivals = deletableItems(pid);
      const target = rivals.reduce((best, item) => (Number(item.result.price || 0) < Number(best.result.price || 0) ? item : best), rivals[0]);
      clearWonResult(target.result);
      logHistory({ type: "delete", pid, targetPid: 1 - pid, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round: target.index + 1, label });
      showToast(`💀 ${label}: eliminas a «${target.opening.name}» (la más barata del rival).`);
    } else if (ability.effect === "delete-random-rival") {
      const rivals = deletableItems(pid, true);
      const target = rivals[Math.floor(Math.random() * rivals.length)];
      if (ui.protectedIds[1 - pid].includes(String(target.opening.id)) || target.result.protected) {
        showToast(`🛡️ ${label}: «${target.opening.name}» está protegida.`);
      } else if (target.result.shield) {
        target.result.shield = false;
        triggerShieldBurst(1 - pid, target.opening, { entry: target.opening, pid: 1 - pid, result: target.result });
        showToast(`🛡️ ${label}: «${target.opening.name}» pierde el escudo.`);
      } else {
        clearWonResult(target.result);
        logHistory({ type: "delete", pid, targetPid: 1 - pid, name: target.opening.name || target.opening.title || "", anime: target.opening.anime || "", round: target.index + 1, label });
        showToast(`⚔️ ${label}: eliminas a «${target.opening.name}» (al azar).`);
      }
    } else if (ability.effect === "explosion-both") {
      const ownItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "89361");
      const ownIndex = ownItem ? ownItem.index : undefined;
      const candidates = [
        ...deletableItems(pid, false, Number(P("canHitUntargetable", 0)) > 0).map((item) => ({ item, owner: 1 - pid })),
        ...S.itemsFor(ui.game, pid)
          .filter((item) => item.index !== ownIndex && !isImmortal(item.opening) && !ui.protectedIds[pid].includes(String(item.opening.id)))
          .map((item) => ({ item, owner: pid })),
      ];
      if (candidates.length) {
        const pick = candidates[Math.floor(Math.random() * candidates.length)];
        if (ownItem && ability.limit === "oncePerGame") markUsedOnce(ownItem.result, "explosion-both");
        clearWonResult(pick.item.result);
        logHistory({ type: "explosion", pid, targetPid: pick.owner, name: pick.item.opening.name || pick.item.opening.title || "", anime: pick.item.opening.anime || "", round: pick.item.index + 1, label });
        showToast(`💥 ${label}: eliminas a «${pick.item.opening.name}» (${pick.owner === pid ? "tu carta" : "del rival"}, al azar).`);
      }
    } else if (ability.effect === "coin-toss") {
      const heads = Math.random() < 0.5;
      logHistory({ type: "coin", pid, name: "Saitama", round, label, coin: heads ? "cara" : "cruz" });
      showCoinAnim(heads); // solo animación: el objetivo se abre ya, sin esperar al temporizador
      if (heads) {
        ui.targeting = { pid, effect: "coin-delete", label, desc, coin: "cara" };
        showToast("🪙 Cara: elige una carta del rival para eliminarla.");
        openHistory();
      } else {
        showToast("🪙 Cruz: ¡nada! Saitama no elimina esta vez.");
      }
    } else if (ability.effect === "law-swap") {
      const lawItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "13767");
      if (!lawItem) return;
      markUsedOnce(lawItem.result, "law-swap"); // spent even though Law changes team below
      ui.targeting = { pid, effect: "law-swap", label, desc, sourceId: ability.id, phase: "first" };
      showToast("Elige la primera carta para intercambiar.");
      openHistory();
    } else if (ability.effect === "swap-one-anime") {
      ui.targeting = { pid, effect: "swap-one-anime", label, desc };
      showToast("Elige una carta de TU equipo para intercambiar por otra aleatoria de su mismo anime.");
      openHistory();
    } else if (ability.effect === "transform-own") {
      const own = S.itemsFor(ui.game, pid).filter(({ opening }) => (
        String(opening.id) !== "mal-2455" && !ui.protectedIds[pid].includes(String(opening.id))
      ));
      if (own.length) {
        const target = own[Math.floor(Math.random() * own.length)];
        const replacement = exchangePoolChar((candidate) => {
          const charIndex = characterIndexById.get(String(candidate.id));
          return charIndex !== undefined && baseStarsForIndex(charIndex) >= P("minStars", 1);
        }, target.index);
        if (replacement) {
          logHistory({ type: "transform", pid, name: `${target.opening.name || target.opening.title || ""} → ${replacement.name || ""}`, anime: replacement.anime || "", round: target.index + 1, label });
          ui.game.openings[target.index] = { ...replacement };
        }
      }
      showToast(desc ? `⚡ ${label}: ${desc}` : `⚡ ${label}`);
    } else if (ability.effect === "peek-next") {
      ui.peekNext[pid] = true;
      logHistory({ type: "ability-use", pid, round, label, effect: ability.effect });
      showToast(`👀 ${label}: ${desc}`);
      renderIndex({ autoplay: false });
    } else if (ability.effect === "reroll-current") {
      const idx = ui.game.index;
      const replacement = randomPoolChar(null, idx);
      if (replacement) {
        const oldName = ui.game.openings[idx].name || ui.game.openings[idx].title || "";
        ui.game.openings[idx] = { ...replacement };
        S.clearResult(ui.game, idx);
        ui.game.bids[idx] = ui.game.mode === "blind" ? [0, 0] : [1, 1];
        resetBlindInputs();
        logHistory({ type: "reroll", pid, name: `${oldName} → ${replacement.name || ""}`, anime: replacement.anime || "", round: idx + 1, label });
        showToast(`🎲 Trueno: «${oldName}» fuera, entra «${replacement.name}». Las pujas se reinician. Puedes usarla otra vez en otra puja.`);
        renderIndex({ autoplay: false });
      }
    } else if (ability.effect === "ulquiorra-peek") {
      const idx = ui.game.index;
      const replacement = randomPoolChar(null, idx);
      if (replacement) {
        const oldName = (ui.game.openings[idx] || {}).name || "";
        ui.game.openings[idx] = { ...replacement };
        S.clearResult(ui.game, idx);
        ui.game.bids[idx] = ui.game.mode === "blind" ? [0, 0] : [1, 1];
        resetBlindInputs();
        ui.ulquiorraPeek[pid] = null;
        logHistory({ type: "reroll", pid, name: `${oldName} → ${replacement.name || ""}`, anime: replacement.anime || "", round: idx + 1, label });
        showToast(`🎲 ${label}: «${oldName}» fuera, entra «${replacement.name}». Las pujas se reinician. El cambio gratis se agota.`);
        renderIndex({ autoplay: false });
      }
    } else if (ability.effect === "karma-sting") {
      ui.targeting = { pid, effect: "karma-sting", label, desc, sourceId: ability.id };
      showToast(`Elige una carta enemiga con menos estrellas que Karma para hacerle ${P("damage", 1)} de daño.`);
      openHistory();
    } else if (ability.effect === "steal-up-to-3-stars") {
      ui.targeting = { pid, effect: "steal-up-to-3-stars", label, desc };
      showToast(`Elige una carta de ${P("maxStars", 3)}★ o menos del rival para robarla.`);
      openHistory();
    } else if (ability.effect === "send-last-won") {
      const usoppItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.usopp);
      const lastWon = usoppItem ? S.itemsFor(ui.game, pid).filter(({ index: itemIndex }) => itemIndex > usoppItem.index) : [];
      const gift = lastWon[lastWon.length - 1];
      if (gift) {
        gift.result.movedFrom = pid;
        gift.result.slotFreed = true;
        moveCardResult(gift.result, 1 - pid);
        // One use only: consuming the pending entry hides the button everywhere.
        ui.pendingAbilities[pid] = ui.pendingAbilities[pid].filter((pending) => pending.effect !== "send-last-won");
        logHistory({ type: "usopp-send", pid, targetPid: 1 - pid, name: gift.opening.name || gift.opening.title || "", anime: gift.opening.anime || "", round: gift.index + 1, label });
        showToast(`🎁 ${label}: regalas a «${gift.opening.name}» al rival.`);
      }
    } else if (ability.effect === "switch-team-self") {
      const ownItem = findSourceItem(pid, ability.id);
      if (ownItem) {
        ownItem.result.movedFrom = pid;
        ownItem.result.slotFreed = true;
        moveCardResult(ownItem.result, 1 - pid);
        logHistory({ type: "sasuke-switch", pid, targetPid: 1 - pid, name: ownItem.opening.name || ownItem.opening.title || "", anime: ownItem.opening.anime || "", round: ownItem.index + 1, label });
        showToast(`🌀 ${label}: Sasuke cambia al equipo rival.`);
      }
    } else if (ability.effect === "equalize-ally-points") {
      ui.targeting = { pid, effect: "equalize-ally-points", label, desc, sourceId: ability.id };
      showToast("Elige un aliado para igualar sus estrellas a las de Bentham.");
      openHistory();
    } else if (ability.effect === "copy-ability") {
      ui.targeting = { pid, effect: "copy-ability", label, desc };
      showToast("Elige un personaje de la partida para copiar su habilidad.");
      openHistory();
    } else if (ability.effect === "move-up-to-3-stars") {
      ui.targeting = { pid, effect: "move-up-to-3-stars", label, desc };
      showToast(`Elige una carta de ${P("maxStars", 3)}★ o menos para moverla al otro equipo.`);
      openHistory();
    } else if (ability.effect === "minus-two-enemies") {
      ui.targeting = { pid, effect: "minus-two-enemies", label, desc, sourceId: ability.id, remaining: P("count", 2) };
      showToast(`Elige una carta del rival (−${P("damage", 1)} ★).`);
      openHistory();
    } else if (ability.effect === "renji-roar") {
      ui.targeting = { pid, effect: "renji-roar", label, desc, sourceId: ability.id };
      showToast(`Elige una carta del rival (−${P("damage", 1)} ★); Renji ganará ${P("gain", 1)}★.`);
      openHistory();
    } else if (ability.effect === "pay5-invoke-ally") {
      const invokedAlly = randomPoolChar((candidate) => {
        const charIndex = characterIndexById.get(String(candidate.id));
        return charIndex !== undefined && baseStarsForIndex(charIndex) <= P("maxStars", 2);
      }, ui.game.index);
      if (invokedAlly) {
        ui.game.moneyBonus[pid] -= P("cost", 5);
        pushInvoked(pid, { ...invokedAlly });
        grantAiOnJoin(pid, invokedAlly);
        fireJoinEffects(pid, invokedAlly);
        logHistory({ type: "wiz-invoke", pid, name: invokedAlly.name || "", anime: invokedAlly.anime || "", round, label, amount: P("cost", 5) });
        showToast(`🔮 ${label}: invocas a «${invokedAlly.name}» pagando ${P("cost", 5)} €.`);
      }
    } else if (ability.effect === "split-money") {
      const saldo0 = S.saldoBefore(ui.game, 0, ui.game.results.length);
      const saldo1 = S.saldoBefore(ui.game, 1, ui.game.results.length);
      const total = saldo0 + saldo1;
      const ownerTarget = Math.ceil(total / 2);
      const rivalTarget = Math.floor(total / 2);
      const ownerSaldo = pid === 0 ? saldo0 : saldo1;
      const rivalSaldo = pid === 0 ? saldo1 : saldo0;
      ui.game.moneyBonus[pid] += ownerTarget - ownerSaldo;
      ui.game.moneyBonus[1 - pid] += rivalTarget - rivalSaldo;
      logHistory({ type: "split-money", pid, round, label, amount0: ownerTarget, amount1: rivalTarget });
      showToast(`🏴‍☠️ ${label}: el dinero queda ${money(ownerTarget)} / ${money(rivalTarget)}.`);
    } else if (ability.effect === "manual-dice-money") {
      const roll = 1 + Math.floor(Math.random() * P("sides", 6));
      if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += roll;
      showDiceAnim(roll, `🎲 ${label}: +${roll} €`);
      logHistory({ type: "dice", pid, name: "Bulma", round, label, roll, sides: P("sides", 6) });
    } else if (ability.effect === "divide-stars") {
      ui.targeting = { pid, effect: "divide-stars", label, desc, sourceId: ability.id };
      showToast("Elige una carta del rival para dividir sus estrellas (hacia abajo).");
      openHistory();
    } else if (ability.effect === "bless-lowest-ally") {
      const blessStars = Math.max(0, Math.floor(P("stars", 2)));
      let best = null;
      S.itemsFor(ui.game, pid).forEach(({ opening, result: allyResult, index: allyIndex }) => {
        if (!allyResult || allyResult.destroyed) return;
        const starsNow = cardStars(opening, pid, allyResult);
        if (!best || starsNow < best.starsNow) best = { kind: "slot", opening, result: allyResult, index: allyIndex, starsNow };
      });
      (ui.invoked[pid] || []).forEach((entryInv, invIdx) => {
        if (!entryInv || entryInv.destroyed) return;
        const starsNow = cardStars(entryInv, pid, invokedCardPseudo(entryInv));
        if (!best || starsNow < best.starsNow) best = { kind: "invoked", invokedIndex: invIdx, opening: entryInv, starsNow };
      });
      if (best && blessStars > 0) {
        if (best.kind === "invoked") addInvokedStars(pid, best.invokedIndex, blessStars);
        else addCardStars(best.opening, pid, best.result, blessStars);
        logHistory({ type: "ally-buff", pid, name: best.opening.name || best.opening.title || "", anime: best.opening.anime || "", round, amount: blessStars, label });
        showToast(`✨ ${label}: «${best.opening.name || best.opening.title || ""}» gana +${blessStars}★.`);
      }
    } else if (ability.effect === "rival-damage") {
      ui.targeting = { pid, effect: "rival-damage", label, desc, sourceId: ability.id };
      showToast(`💥 ${label}: elige una carta enemiga para infligirle ${P("damage", 2)}★ de daño.`);
      openHistory();
    } else if (ability.effect === "destroy-planet") {
      const freezaItem = findSourceItem(pid, ability.id, true);
      if (freezaItem) {
        if (ability.limit === "oncePerGame") markUsedOnce(freezaItem.result, ability.effect);
        ui.game.planetDestroyed = true;
        logHistory({ type: "planet-destroyed", pid, name: freezaItem.opening.name || freezaItem.opening.title || "", anime: freezaItem.opening.anime || "", round, label });
        showToast(`☄️ ${label}: ¡el planeta queda destruido! Cada ronda se perderá un hueco de equipo al azar.`);
      }
    } else if (ability.effect === "invoke-pikachu") {
      const ashItem = findSourceItem(pid, ability.id);
      const pikachu = characterCatalog.find((c) => String(c.id) === "mal-3891");
      if (ashItem && pikachu) {
        markUsedOnce(ashItem.result, "invoke-pikachu");
        pushInvoked(pid, { ...pikachu });
        grantAiOnJoin(pid, pikachu);
        fireJoinEffects(pid, pikachu);
        logHistory({ type: "invoke", pid, name: pikachu.name || "", anime: pikachu.anime || "", round, label });
        showToast("⚡ " + label + ": " + pikachu.name + " entra en tu equipo (no ocupa hueco).");
      }
    } else if (ability.effect === "purge-invoked") {
      const purged = (ui.invoked[1 - pid] || []).filter((c) => !c.destroyed && !isImmortal(c));
      ui.invoked[1 - pid] = (ui.invoked[1 - pid] || []).filter((c) => c.destroyed || isImmortal(c)); // la inmortalidad nunca se destruye
      logHistory({ type: "purge", pid, targetPid: 1 - pid, round, label, count: purged.length, names: purged.map((c) => c.name || c.title || "").join(", ") });
      showToast("💥 " + label + ": destruyes " + purged.length + " carta(s) invocada(s) o robada(s) del rival.");
    } else if (ability.effect === "newgate-quake") {
      const quakeSource = findSourceItem(pid, ability.id, true);
      const quakeDmg = Math.max(0, Math.floor(P("damage", 3)));
      const quakeCount = Math.max(0, Math.floor(P("count", 2)));
      const quakePool = livingEnemyTargets(pid, true, true);
      const quakePicks = [];
      while (quakePicks.length < quakeCount && quakePool.length) {
        quakePicks.push(quakePool.splice(Math.floor(Math.random() * quakePool.length), 1)[0]);
      }
      let quakeHits = 0;
      let quakeDestroyed = 0;
      quakePicks.forEach((t) => {
        quakeHits += 1;
        const src = quakeSource ? { entry: quakeSource.opening, pid, result: quakeSource.result } : null;
        if (t.kind === "slot") {
          if (damageCardStars(t.opening, t.owner, t.result, quakeDmg, false, src)) quakeDestroyed += 1;
        } else if (damageInvokedStars(t.owner, t.invokedIndex, quakeDmg)) quakeDestroyed += 1;
      });
      logHistory({ type: "newgate-quake", pid, targetPid: 1 - pid, round, label, amount: quakeDmg, count: quakeHits, destroyed: quakeDestroyed });
      showToast(`💥 ${label}: ${quakeHits} carta(s) enemiga(s) al azar pierden ${quakeDmg}★${quakeDestroyed ? ` (${quakeDestroyed} destruida(s))` : ""}.`);
    } else if (ability.effect === "switch-team-enemy") {
      ui.targeting = { pid, effect: "switch-team-enemy", label, desc, sourceId: ability.id };
      showToast(`🌀 ${label}: elige una carta enemiga de ${P("maxStars", 2)}★ o menos para cambiarla a tu equipo.`);
      openHistory();
    } else if (ability.effect === "double-stars") {
      const doubleItem = findSourceItem(pid, ability.id, true);
      if (doubleItem) {
        const doubleNow = cardStars(doubleItem.opening, pid, doubleItem.result);
        const doubleMult = Math.max(0, Math.floor(P("mult", 2)));
        addCardStars(doubleItem.opening, pid, doubleItem.result, doubleNow * Math.max(0, doubleMult - 1));
        doubleItem.result.starMult = (Number(doubleItem.result.starMult) || 1) * doubleMult;
        markUsedOnce(doubleItem.result, "double-stars");
        logHistory({ type: "double-stars", pid, targetPid: pid, name: doubleItem.opening.name || doubleItem.opening.title || "", anime: doubleItem.opening.anime || "", round, label, amount: doubleNow, mult: doubleMult });
        showToast(`💥 ${label}: «${doubleItem.opening.name || "Annie"}» pasa a ${doubleNow * doubleMult} estrella(s) (×${doubleMult}).`);
      }
    } else if (ability.effect === "roll-stars-shield") {
      const hanmaItem = findSourceItem(pid, ability.id, true);
      if (hanmaItem) {
        const hanmaStars = Math.max(0, Math.floor(P("stars", 67)));
        const hanmaShield = Number(P("shield", 1)) > 0;
        addCardStars(hanmaItem.opening, pid, hanmaItem.result, hanmaStars);
        if (hanmaShield) hanmaItem.result.shield = true;
        logHistory({ type: "stars-shield", pid, name: hanmaItem.opening.name || "", anime: hanmaItem.opening.anime || "", round, label, amount: hanmaStars, shield: hanmaShield });
        showToast(`💪 ${label}: gana +${hanmaStars}★${hanmaShield ? " y un escudo" : ""}.`);
      }
    } else if (ability.effect === "titan-form") {
      const titanItem = findSourceItem(pid, ability.id);
      if (titanItem && !titanItem.result.destroyed) {
        const titanStarsNow = cardStars(titanItem.opening, pid, titanItem.result);
        const titanMult = P("mult", 3);
        addCardStars(titanItem.opening, pid, titanItem.result, titanStarsNow * (titanMult - 1));
        markUsedOnce(titanItem.result, "titan-form");
        logHistory({ type: "titan-form", pid, targetPid: pid, name: titanItem.opening.name || titanItem.opening.title || "", anime: titanItem.opening.anime || "", round: ui.game.index + 1, label, amount: titanStarsNow, mult: titanMult });
        showToast(`💥 ¡Titán Colosal! «${titanItem.opening.name || "Armin"}» pasa a ${titanStarsNow * titanMult} estrella(s).`);
      }
    } else if (ability.effect === "steal-mana") {
      const marinItem = findSourceItem(pid, ability.id);
      if (marinItem) { if (abilityFor(marinItem.opening)?.limit === "oncePerGame") markUsedOnce(marinItem.result, "steal-mana"); else markUsedRound(marinItem.result, "steal-mana", ui.turnRound); }
      if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
      const rivalMana = 1 - pid;
      const beforeMana = Math.max(0, Number(ui.game.mana[rivalMana] || 0));
      const stolenMana = Math.min(P("amount", 1), beforeMana);
      ui.game.mana[rivalMana] = beforeMana - stolenMana;
      logHistory({ type: "steal-mana", pid, targetPid: rivalMana, round, label, amount: stolenMana });
      showToast(stolenMana ? "✨ " + label + ": robas " + stolenMana + " de maná al rival." : "✨ " + label + ": el rival no tenía maná que robar.");
    } else if (ability.effect === "silence-rival") {
      if (!Array.isArray(ui.silenced)) ui.silenced = [false, false];
      ui.silenced[1 - pid] = true;
      logHistory({ type: "silence", pid, targetPid: 1 - pid, round, label });
      showToast("❄️ " + label + ": el rival no podrá usar habilidades de maná hasta que acabe su próximo turno.");
    } else if (ability.effect === "social-pressure") {
      const yuuItem = findSourceItem(pid, ability.id);
      if (yuuItem) markUsedOnce(yuuItem.result, "social-pressure");
      if (!Array.isArray(ui.game.teamBonusSlots)) ui.game.teamBonusSlots = [0, 0];
      ui.game.teamBonusSlots[1 - pid] = Math.max(0, Number(ui.game.teamBonusSlots[1 - pid] || 0) - 1);
      logHistory({ type: "social-pressure", pid, targetPid: 1 - pid, round, label, amount: 1 });
      showToast(`🧠 ${label}: ${playerName(1 - pid)} pierde 1 hueco de equipo el resto de la partida.`);
    } else if (ability.effect === "star-platinum") {
      const jojoItem = findSourceItem(pid, ability.id);
      if (jojoItem) markUsedOnce(jojoItem.result, "star-platinum");
      if (!Array.isArray(ui.silenced)) ui.silenced = [false, false];
      ui.silenced[1 - pid] = true;
      if (!Array.isArray(ui.nextPurchaseStarPenalty)) ui.nextPurchaseStarPenalty = [0, 0];
      ui.nextPurchaseStarPenalty[1 - pid] = Number(ui.nextPurchaseStarPenalty[1 - pid] || 0) + 1;
      logHistory({ type: "star-platinum", pid, targetPid: 1 - pid, round, label });
      showToast(`🕐 ${label}: ${playerName(1 - pid)} queda silenciado y su próxima compra pierde 1★.`);
    } else if (ability.effect === "anti-magic") {
      const astaItem = findSourceItem(pid, ability.id);
      if (astaItem) markUsedOnce(astaItem.result, "anti-magic");
      if (!Array.isArray(ui.manualCostPlus)) ui.manualCostPlus = [0, 0];
      ui.manualCostPlus[1 - pid] = Number(ui.manualCostPlus[1 - pid] || 0) + 1;
      logHistory({ type: "anti-magic", pid, targetPid: 1 - pid, round, label });
      showToast(`🚫 ${label}: las manuales de ${playerName(1 - pid)} cuestan +1 maná el resto de la partida.`);
    } else if (ability.effect === "magic-donut") {
      const shinobuItem = findSourceItem(pid, ability.id);
      if (shinobuItem) {
        markUsedOnce(shinobuItem.result, "magic-donut");
        if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] -= 5;
        const donutRoll = 1 + Math.floor(Math.random() * 2);
        if (donutRoll === 1) {
          if (!Array.isArray(ui.game.maxMana)) ui.game.maxMana = [3, 3];
          if (!Array.isArray(ui.game.mana)) ui.game.mana = [3, 3];
          ui.game.maxMana[pid] = Number(ui.game.maxMana[pid] || 0) + 1;
          ui.game.mana[pid] = Number(ui.game.mana[pid] || 0) + 1;
        } else {
          addCardStars(shinobuItem.opening, pid, shinobuItem.result, 1);
        }
        showDiceAnim(donutRoll, `🍩 ${label}: 1d2 = ${donutRoll}`);
        logHistory({ type: "magic-donut", pid, round, label, amount: donutRoll, sides: 2 });
        showToast(donutRoll === 1 ? `🍩 ${label}: +1 maná máximo y +1 maná actual.` : `🍩 ${label}: Shinobu gana +1★.`);
      }
    } else if (ability.effect === "cavalry-charge") {
      ui.targeting = { pid, effect: "cavalry-charge", label, desc, sourceId: ability.id, phase: "ally" };
      showToast("Elige 1 aliado vivo (puede ser Erwin) para la carga.");
      openHistory();
    } else if (ability.effect === "bankai") {
      const ichigoItem = findSourceItem(pid, ability.id);
      if (ichigoItem) {
        markUsedRound(ichigoItem.result, "bankai", ui.turnRound);
        const uses = Number(ichigoItem.result.bankaiUses || 0) + 1;
        ichigoItem.result.bankaiUses = uses;
        const gain = P("start", 1) + (uses - 1) * P("step", 1);
        addCardStars(ichigoItem.opening, pid, ichigoItem.result, gain);
        logHistory({ type: "bankai", pid, name: ichigoItem.opening.name || "", round, label, amount: gain, uses });
        showToast("🗡️ " + label + " (uso " + uses + "): Ichigo gana " + gain + " estrella(s).");
      }
    } else if (ability.effect === "retumbar") {
      const dmg = P("damage", 1);
      const retSourceItem = findSourceItem(pid, ability.id);
      let hits = 0; let destroyedCount = 0;
      S.itemsFor(ui.game, 1 - pid).slice().forEach(({ opening, result: targetResult }) => {
        if (targetResult.destroyed) return;
        hits += 1;
        if (damageCardStars(opening, 1 - pid, targetResult, dmg, false, retSourceItem ? { entry: retSourceItem.opening, pid, result: retSourceItem.result } : null)) destroyedCount += 1;
      });
      (ui.invoked[1 - pid] || []).slice().forEach((entryInv) => {
        const idxNow = (ui.invoked[1 - pid] || []).indexOf(entryInv);
        if (idxNow < 0 || entryInv.destroyed) return;
        const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
        const starsNow = cardStars(entryInv, 1 - pid, pseudo);
        hits += 1;
        if (starsNow - dmg <= 0) { if (destroyInvokedAt(1 - pid, idxNow, starsNow)) destroyedCount += 1; }
        else {
          if (isSanjiCard(entryInv, pseudo)) ui.invoked[1 - pid][idxNow] = { ...entryInv, starDelta: Number(entryInv.starDelta || 0) - dmg };
          else ui.invoked[1 - pid][idxNow] = { ...entryInv, stars: (Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entryInv, 1 - pid, pseudo)) - dmg };
          delete ui.invoked[1 - pid][idxNow].hp;
        }
      });
      logHistory({ type: "retumbar", pid, targetPid: 1 - pid, round, label, amount: dmg, count: hits, destroyed: destroyedCount });
      showToast(`💥 ${label}: ${hits} carta(s) del rival pierden ${dmg} estrella(s)${destroyedCount ? ` (${destroyedCount} destruida(s))` : ""}.`);
    } else if (ability.effect === "geass-transfer") {
      ui.targeting = { pid, effect: "geass-transfer", label, desc, sourceId: ability.id, phase: "ally" };
      showToast(`🟢 Elige un ALIADO que ganará ${P("gain", 1)}★…`);
      openHistory();
    } else if (ability.effect === "askeladd-double") {
      ui.targeting = { pid, effect: "askeladd-double", label, desc, sourceId: ability.id };
      showToast(`Elige un aliado con menos estrellas que Askeladd para duplicar las suyas (pagas ${P("euros", 5)} €).`);
      openHistory();
    } else if (ability.effect === "hancock-stone") {
      ui.targeting = { pid, effect: "hancock-stone", label, desc, sourceId: ability.id };
      showToast(`Elige un hombre del rival con más de ${P("targetStars", 1)} estrella(s) para petrificarlo.`);
      openHistory();
    } else if (ability.effect === "kuroko-discount") {
      ui.targeting = { pid, effect: "kuroko-discount", label, desc, sourceId: ability.id };
      showToast(`Elige un aliado cuya habilidad cueste 2 o más de maná para abaratarla en ${P("amount", 1)} el resto de la partida.`);
      openHistory();
    } else if (ability.effect === "netero-sacrifice") {
      ui.targeting = { pid, effect: "netero-sacrifice", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga con más estrellas que Netero para eliminarla contigo.");
      openHistory();
    } else if (ability.effect === "dazai-sacrifice") {
      ui.targeting = { pid, effect: "dazai-sacrifice", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga en hueco para eliminarla junto a Dazai.");
      openHistory();
    } else if (ability.effect === "rem-silence") {
      ui.targeting = { pid, effect: "rem-silence", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga viva con habilidad manual para inutilizársela el resto de la partida.");
      openHistory();
    } else if (ability.effect === "koro-teach") {
      ui.targeting = { pid, effect: "koro-teach", label, desc, sourceId: ability.id, picks: [], pickedNames: [] };
      showToast(`Elige una carta de tu equipo con menos estrellas que Koro-sensei para multiplicar x${P("mult", 2)} (1/${P("count", 2)}).`);
      openHistory();
    } else if (ability.effect === "invoke-puck") {
      const emiliaItem = findSourceItem(pid, ability.id);
      const puck = characterCatalog.find((c) => String(c.id) === "mal-137541");
      if (emiliaItem && puck) {
        markUsedOnce(emiliaItem.result, "invoke-puck");
        pushInvoked(pid, { ...puck });
        grantAiOnJoin(pid, puck);
        fireJoinEffects(pid, puck);
        logHistory({ type: "invoke", pid, name: puck.name || "", anime: puck.anime || "", round, label });
        showToast("⚡ " + label + ": Puck entra en tu equipo (no ocupa hueco).");
      }
    } else if (ability.effect === "invoke-sukuna") {
      const yuujiItem = findSourceItem(pid, ability.id);
      const sukuna = characterCatalog.find((c) => String(c.id) === "mal-175198");
      if (yuujiItem && sukuna) {
        markUsedOnce(yuujiItem.result, "invoke-sukuna");
        pushInvoked(pid, { ...sukuna });
        grantAiOnJoin(pid, sukuna);
        fireJoinEffects(pid, sukuna);
        logHistory({ type: "invoke", pid, name: sukuna.name || "", anime: sukuna.anime || "", round, label });
        showToast("⚡ " + label + ": Sukuna entra en tu equipo (no ocupa hueco).");
      }
    } else if (ability.effect === "steal-3-stars") {
      ui.targeting = { pid, effect: "steal-3-stars", label, desc, sourceId: ability.id };
      showToast(`Elige una carta del rival para robarle ${P("amount", 3)} estrella(s).`);
      openHistory();
    } else if (ability.effect === "unprotect") {
      ui.targeting = { pid, effect: "unprotect", label, desc };
      showToast("Elige una carta protegida del rival para desprotegerla.");
      openHistory();
    } else if (ability.effect === "crush-below") {
      const holderItem = findSourceItem(pid, ability.id);
      if (!holderItem) return;
      const limitParam = P("starsLimit", 0);
      const holderStars = cardStars(holderItem.opening, pid, holderItem.result);
      let destroyedCount = 0;
      let shieldSaved = 0;
      S.itemsFor(ui.game, 1 - pid).slice().forEach(({ opening, result: targetResult }) => {
        if (targetResult.destroyed || isUntargetable(opening, targetResult)) return;
        const targetStars = cardStars(opening, 1 - pid, targetResult);
        const qualifies = limitParam > 0 ? targetStars <= limitParam : targetStars < holderStars;
        if (!qualifies) return;
        const hadAbsorb = absorbsDirected(1 - pid, opening, targetResult);
        if (damageCardStars(opening, 1 - pid, targetResult, Math.max(1, targetStars), false, { entry: holderItem.opening, pid, result: holderItem.result })) destroyedCount += 1;
        else if (hadAbsorb) shieldSaved += 1;
      });
      (ui.invoked[1 - pid] || []).slice().forEach((entryInv) => {
        if (isImmortal(entryInv) || isUntargetable(entryInv)) return; // la inmortalidad nunca se destruye
        if (isMarcoCard(entryInv)) return; // Marco nunca pierde estrellas
        const idxNow = (ui.invoked[1 - pid] || []).indexOf(entryInv);
        if (idxNow < 0 || entryInv.destroyed) return;
        if (absorbInvokedHit(1 - pid, idxNow)) {
          shieldSaved += 1;
          return;
        }
        const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
        const targetStars = cardStars(entryInv, 1 - pid, pseudo);
        const qualifies = limitParam > 0 ? targetStars <= limitParam : targetStars < holderStars;
        if (!qualifies) return;
        if (destroyInvokedAt(1 - pid, idxNow, targetStars)) destroyedCount += 1;
      });
      logHistory({ type: "crush-below", pid, targetPid: 1 - pid, round, label, count: destroyedCount, hits: destroyedCount + shieldSaved, limit: limitParam > 0 ? limitParam : holderStars });
      showToast(`💥 ${label}: destruyes ${destroyedCount} carta(s) del rival${shieldSaved ? ` y ${shieldSaved} se salva por su escudo` : ""}.`);
    } else if (ability.effect === "psychic-destroy-weaker") {
      ui.targeting = { pid, effect: "psychic-destroy-weaker", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga con menos estrellas que Kusuo para destruirla.");
      openHistory();
    } else if (ability.effect === "demon-hunt") {
      ui.targeting = { pid, effect: "demon-hunt", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga: Aki pierde 1★ y el objetivo recibe 2★ de daño.");
      openHistory();
    } else if (ability.effect === "flame-alchemy") {
      ui.targeting = { pid, effect: "flame-alchemy", label, desc, sourceId: ability.id };
      showToast("Elige una carta enemiga: pierde 3★ y Roy gana escudo.");
      openHistory();
    } else if (ability.effect === "yumeko-roll") {
      const yumekoItem = findSourceItem(pid, ability.id, true);
      if (!yumekoItem) { showToast("Yumeko ya no está en tu equipo."); return; }
      const yumekoSides = Math.max(2, Math.floor(P("sides", 13)) || 13);
      const yumekoNeeded = Math.max(1, Math.floor(P("needed", 13)) || 13);
      const yumekoStars = Math.max(0, Math.floor(P("stars", 10)) || 0);
      const yumekoRoll = 1 + Math.floor(Math.random() * yumekoSides);
      const yumekoWon = yumekoRoll === yumekoNeeded;
      if (yumekoWon) { addCardStars(yumekoItem.opening, pid, yumekoItem.result, yumekoStars); yumekoItem.result.shield = true; }
      showDiceAnim(yumekoRoll, `🎲 ${yumekoItem.opening.name || label}: ${yumekoRoll}${yumekoWon ? ` ¡${yumekoNeeded}! +${yumekoStars}★ y escudo` : ""}`);
      logHistory({ type: "yumeko-roll", pid, targetPid: pid, name: yumekoItem.opening.name || "", anime: yumekoItem.opening.anime || "", round, label, amount: yumekoRoll, sides: yumekoSides, needed: yumekoNeeded, stars: yumekoStars, won: yumekoWon });
      showToast(yumekoWon ? `🎲 ${label}: ¡sale ${yumekoRoll}! Yumeko gana ${yumekoStars} estrellas y un escudo.` : `🎲 ${label}: 1d${yumekoSides} = ${yumekoRoll}. Sin efecto.`);
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    } else if (ability.effect === "karasuma-drill") {
      const drillStars = Math.max(0, Math.floor(P("stars", 1)));
      let drillCount = 0;
      S.itemsFor(ui.game, pid).forEach(({ opening, result: drillRes }) => {
        if (drillRes.destroyed || !ui.game.results.includes(drillRes)) return;
        addCardStars(opening, pid, drillRes, drillStars); drillCount += 1;
      });
      (ui.invoked[pid] || []).forEach((opening) => { if (opening.destroyed) return; opening.starDelta = (opening.starDelta || 0) + drillStars; drillCount += 1; });
      logHistory({ type: "karasuma-drill", pid, targetPid: pid, round, label, amount: drillStars, count: drillCount });
      showToast(`💪 ${label}: +${drillStars} estrella a tus ${drillCount} cartas.`);
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    } else if (ability.effect === "galaxy-impact") {
      const garpItem = findSourceItem(pid, ability.id);
      if (!garpItem) return;
      markUsedOnce(garpItem.result, "galaxy-impact");
      const dmg = P("damage", 3);
      let hits = 0; let destroyedCount = 0; let shieldSaved = 0;
      S.itemsFor(ui.game, 1 - pid).slice().forEach(({ opening, result: targetResult }) => {
        if (targetResult.destroyed || isUntargetable(opening, targetResult)) return;
        if (isMarcoCard(opening)) return; // Marco nunca pierde estrellas
        const hadAbsorb = absorbsDirected(1 - pid, opening, targetResult);
        if (damageCardStars(opening, 1 - pid, targetResult, dmg, false, garpItem ? { entry: garpItem.opening, pid, result: garpItem.result } : null)) { destroyedCount += 1; hits += 1; }
        else if (hadAbsorb) shieldSaved += 1;
        else hits += 1;
      });
      (ui.invoked[1 - pid] || []).slice().forEach((entryInv) => {
        if (isImmortal(entryInv) || isUntargetable(entryInv)) return; // la inmortalidad nunca se destruye
        if (isMarcoCard(entryInv)) return; // Marco nunca pierde estrellas
        const idxNow = (ui.invoked[1 - pid] || []).indexOf(entryInv);
        if (idxNow < 0 || entryInv.destroyed) return;
        if (absorbInvokedHit(1 - pid, idxNow)) {
          shieldSaved += 1;
          return;
        }
        const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
        const starsNow = cardStars(entryInv, 1 - pid, pseudo);
        hits += 1;
        if (starsNow - dmg <= 0) { if (destroyInvokedAt(1 - pid, idxNow, starsNow)) destroyedCount += 1; }
        else {
          if (isSanjiCard(entryInv, pseudo)) ui.invoked[1 - pid][idxNow] = { ...entryInv, starDelta: Number(entryInv.starDelta || 0) - dmg };
          else ui.invoked[1 - pid][idxNow] = { ...entryInv, stars: (Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entryInv, 1 - pid, pseudo)) - dmg };
          delete ui.invoked[1 - pid][idxNow].hp;
        }
      });
      logHistory({ type: "galaxy-impact", pid, targetPid: 1 - pid, round, label, amount: dmg, count: hits, destroyed: destroyedCount });
      showToast(`☄️ ${label}: ${hits} carta(s) del rival pierden ${dmg} estrella(s)${destroyedCount ? ` (${destroyedCount} destruida(s))` : ""}${shieldSaved ? ` y ${shieldSaved} se salva por su escudo` : ""}.`);
    } else if (ability.effect === "beerus-hakai") {
      ui.targeting = { pid, effect: "beerus-hakai", label, desc, sourceId: ability.id };
      showToast("Elige la carta enemiga que Hakai eliminará (solo 1 vez).");
      openHistory();
    } else if (ability.effect === "buu-cookie") {
      ui.targeting = { pid, effect: "buu-cookie", label, desc, sourceId: ability.id };
      showToast("Elige una carta del rival para convertirla en galleta.");
      openHistory();
    } else if (ability.effect === "kamusari") {
      ui.targeting = { pid, effect: "kamusari", label, desc, sourceId: ability.id };
      showToast("Elige una carta del rival para dejarla con 1 estrella (solo 1 vez).");
      openHistory();
    } else if (ability.effect === "nobara-sting") {
      ui.targeting = { pid, effect: "nobara-sting", label, desc, sourceId: ability.id };
      showToast(`Elige una invocación rival para infligirle ${P("damage", 2)} de daño.`);
      openHistory();
    } else if (ability.effect === "chrollo-copy") {
      ui.targeting = { pid, effect: "chrollo-copy", label, desc, sourceId: ability.id };
      showToast("Elige una carta rival cuya habilidad manual quieres usar.");
      openHistory();
    } else if (ability.effect === "bakugou-dice") {
      if (Number(P("aoe", 0)) > 0) {
        const bakugouItem = findSourceItem(pid, ability.id);
        if (!bakugouItem) return;
        const bakugouSides = Math.max(2, Math.floor(P("sides", 2)) || 2);
        const bakugouRoll = 1 + Math.floor(Math.random() * bakugouSides);
        let hits = 0; let destroyedCount = 0; let shieldSaved = 0;
        S.itemsFor(ui.game, 1 - pid).forEach(({ opening: targetOpening, result: targetResult }) => {
          if (targetResult.destroyed || isUntargetable(targetOpening, targetResult)) return;
          if (isMarcoCard(targetOpening)) return;
          const hadAbsorb = absorbsDirected(1 - pid, targetOpening, targetResult);
          if (damageCardStars(targetOpening, 1 - pid, targetResult, bakugouRoll, false, { entry: bakugouItem.opening, pid, result: bakugouItem.result })) destroyedCount += 1;
          if (hadAbsorb) shieldSaved += 1;
          else hits += 1;
        });
        (ui.invoked[1 - pid] || []).slice().forEach((entryInv) => {
          if (entryInv.destroyed || isImmortal(entryInv) || isUntargetable(entryInv)) return; // la inmortalidad nunca se destruye
          if (isMarcoCard(entryInv)) return;
          const idxNow = (ui.invoked[1 - pid] || []).indexOf(entryInv);
          if (idxNow < 0) return;
          if (absorbInvokedHit(1 - pid, idxNow)) {
            shieldSaved += 1;
            return;
          }
          const pseudo = { price: 0, unsold: false, invoked: true, destroyed: false, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
          const starsNow = cardStars(entryInv, 1 - pid, pseudo);
          hits += 1;
          if (starsNow - bakugouRoll <= 0) {
            if (destroyInvokedAt(1 - pid, idxNow, starsNow)) destroyedCount += 1;
          } else if (isSanjiCard(entryInv, pseudo)) {
            entryInv.starDelta = Number(entryInv.starDelta || 0) - bakugouRoll;
          } else {
            ui.invoked[1 - pid][idxNow] = { ...entryInv, stars: Math.max(0, starsNow - bakugouRoll) };
            delete ui.invoked[1 - pid][idxNow].hp;
          }
        });
        logHistory({ type: "bakugou-dice", pid, targetPid: 1 - pid, round, label, amount: bakugouRoll, sides: bakugouSides, count: hits, destroyed: destroyedCount });
        showToast(`💥 ${label}: 1d${bakugouSides} = ${bakugouRoll} en área. ${hits} carta(s) rival(es) afectadas${destroyedCount ? `, ${destroyedCount} destruida(s)` : ""}${shieldSaved ? `, ${shieldSaved} salva(s) por escudo` : ""}.`);
      } else {
        ui.targeting = { pid, effect: "bakugou-dice", label, desc, sourceId: ability.id };
        showToast(`Elige una carta enemiga para lanzarle 1d${P("sides", 2)}.`);
        openHistory();
      }
    } else if (ability.effect === "garou-hunt") {
      ui.targeting = { pid, effect: "garou-hunt", label, desc, sourceId: ability.id };
      showToast(`Elige una carta enemiga de ${P("starsLimit", 3)}★ o menos para eliminarla.`);
      openHistory();
    } else if (ability.effect === "odokawa-discard") {
      ui.targeting = { pid, effect: "odokawa-discard", label, desc, sourceId: ability.id };
      showToast(`Elige una carta aliada viva en hueco para ir con Odokawa a tus invocaciones (pagas ${P("euros", 10)} €).`);
      openHistory();
    } else if (ability.effect === "final-flash") {
      ui.targeting = { pid, effect: "final-flash", label, desc, sourceId: ability.id };
      showToast("Elige la carta del rival que recibe el golpe principal de Final Flash (solo 1 vez); las demás pierden 1 estrella.");
      openHistory();
    } else if (ability.effect === "marco-heal") {
      ui.targeting = { pid, effect: "marco-heal", label, desc, sourceId: ability.id };
      showToast("Elige una carta de tu equipo para curarla a sus estrellas base.");
      openHistory();
    } else if (ability.effect === "expand-team-slot") {
      const maiItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.mai);
      if (maiItem) {
        maiItem.result.bunnyForm = true;
        markUsedOnce(maiItem.result, "expand-team-slot");
        if (!Array.isArray(ui.game.teamBonusSlots)) ui.game.teamBonusSlots = [0, 0];
        ui.game.teamBonusSlots[pid] = Number(ui.game.teamBonusSlots[pid] || 0) + P("slots", 1);
        logHistory({ type: "mai-expand", pid, name: maiItem.opening.name || "", anime: maiItem.opening.anime || "", round: maiItem.index + 1, label, amount: P("slots", 1) });
        showToast(`🐰 ${label}: tu equipo gana ${P("slots", 1)} hueco(s) más y Mai sale con su traje de coneja.`);
      }
    } else if (ability.effect === "protect-choice") {
      ui.targeting = { pid, effect: "protect-choice", label, desc };
      showToast("Elige una de tus cartas para protegerla.");
      openHistory();
    } else if (ability.effect === "protect-buff") {
      ui.targeting = { pid, effect: "protect-buff", label, desc, sourceId: ability.id };
      showToast(`Elige otra carta de tu equipo para protegerla y darle +${P("stars", 1)}★.`);
      openHistory();
    } else if (ability.effect === "discard-delete-rival") {
      const pitouItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "mal-12300");
      if (!pitouItem) return;
      ui.targeting = { pid, effect: "discard-delete-rival", label, desc, sourceIndex: pitouItem.index };
      showToast(`Elige una carta de ${P("maxStars", 4)}★ o menos del rival… ¡y Neferpitou se descarta!`);
      openHistory();
    } else if (ability.effect === "extend-slots") {
      const frierenApply = findSourceItem(pid, ability.id);
      if (frierenApply) markUsedOnce(frierenApply.result, "extend-slots");
      ui.game.maxItems = (ui.game.maxItems ?? S.MAX_ITEMS) + P("slots", 1);
      logHistory({ type: "extend", pid, round, label, amount: P("slots", 1) });
      showToast(`🏛️ ${label}: la subasta gana ${P("slots", 1)} hueco(s) para cada jugador (${ui.game.maxItems} en total).`);
    } else if (ability.effect === "poison-rival-card") {
      ui.targeting = { pid, effect: "poison-rival-card", label, desc, sourceId: ability.id };
      showToast(`Elige una carta del rival para envenenarla (−${P("damage", 1)} estrellas para siempre).`);
      openHistory();
    } else if (ability.effect === "pay5-delete-any") {
      ui.targeting = { pid, effect: "pay5-delete-any", label, desc };
      showToast(`Elige una carta del rival para eliminarla pagando ${P("cost", 5)} €.`);
      openHistory();
    } else if (ability.effect === "revive-own-destroyed") {
      ui.targeting = { pid, effect: "revive-own-destroyed", label, desc };
      showToast("Elige una de tus cartas destruidas para revivirla.");
      openHistory();
    } else if (ability.effect === "alluka-trade-revive") {
      ui.targeting = { pid, effect: "alluka-trade-revive", label, desc };
      showToast("Elige una carta destruida de tu equipo para revivirla a cambio de otro aliado al azar.");
      openHistory();
    } else if (ability.effect === "protect-all-destroy-self") {
      const darkItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === "89363");
      if (darkItem) {
        S.itemsFor(ui.game, pid).forEach(({ opening }) => {
          const id = String(opening.id);
          if (!ui.protectedIds[pid].includes(id)) ui.protectedIds[pid].push(id);
        });
        clearWonResult(darkItem.result);
        logHistory({ type: "darkness", pid, name: darkItem.opening.name || "Darkness", anime: darkItem.opening.anime || "", round: darkItem.index + 1, label });
        showToast(`🛡️ ${label}: todo tu equipo queda protegido y Darkness se elimina.`);
      }
    } else if (ability.effect === "coin-steal-money") {
      const rival = 1 - pid;
      const heads = Math.random() < 0.5;
      logHistory({ type: "reze-coin", pid, round, label, coin: heads ? "cara" : "cruz" });
      showCoinAnim(heads);
      setTimeout(() => {
        if (!ui.game) return;
        if (!Array.isArray(ui.game.moneyBonus)) return;
        if (heads) {
          ui.game.moneyBonus[pid] += P("amount", 5);
          showToast(`💣 ¡Cara! Ganas ${P("amount", 5)} €.`);
        } else {
          const loss = Math.min(P("loseAmount", 2), Math.max(0, S.saldoBefore(ui.game, pid, ui.game.results.length)));
          ui.game.moneyBonus[pid] -= loss;
          showToast(`💣 Cruz: pierdes ${money(loss)}.`);
        }
        if (!refreshAfterAbility()) saveGame();
      }, 1000);
    }
    if (ui.targeting) ui.targeting.manaCost = manaCost;
    if (ui.targeting) ui.targeting.params = ability.params || {};
    if (els.historyModal && !els.historyModal.hidden) renderHistory();
    if (!refreshAfterAbility()) saveGame();
  }

  // Perfect Copy (Kise): lanza la copia cuando el rival ya no está eligiendo objetivo.
  function launchPerfectCopy() {
    if (!ui.game || !abilitiesActive()) return;
    [0, 1].forEach((pid) => {
      const copy = (ui.perfectCopyQueue || [])[pid];
      if (!copy) return;
      if (ui.targeting && ui.targeting.pid === 1 - pid) return;
      ui.perfectCopyQueue[pid] = null;
      ui.pendingAbilities[pid] = ui.pendingAbilities[pid] || [];
      ui.pendingAbilities[pid].push(copy);
      const copyIndex = ui.pendingAbilities[pid].length - 1;
      activateManualAbilityInner(pid, copyIndex, true);
      if (ui.pendingAbilities[pid][copyIndex] === copy) ui.pendingAbilities[pid].splice(copyIndex, 1);
    });
  }

  function activateManualAbility(pid, abilityIndex) {
    activateManualAbilityInner(pid, abilityIndex, false);
    launchPerfectCopy();
    maybeAutoPass();
  }

  function targetOwnerPid() {
    if (!ui.targeting) return null;
    if (ui.targeting.effect === "cavalry-charge") return ui.targeting.phase === "enemy" ? 1 - ui.targeting.pid : ui.targeting.pid;
    if (ui.targeting.effect === "geass-transfer") return ui.targeting.phase === "enemy" ? 1 - ui.targeting.pid : ui.targeting.pid;
    if (ui.targeting.effect === "shield-ally-choice") return ui.targeting.pid;
    return ui.targeting.effect === "protect-choice" || ui.targeting.effect === "swap-one-anime" || ui.targeting.effect === "revive-own-destroyed" || ui.targeting.effect === "alluka-trade-revive" || ui.targeting.effect === "clean-one-destroyed" || ui.targeting.effect === "equalize-ally-points" || ui.targeting.effect === "marco-heal" || ui.targeting.effect === "koro-teach" || ui.targeting.effect === "protect-buff" || ui.targeting.effect === "odokawa-discard" || ui.targeting.effect === "askeladd-double" || ui.targeting.effect === "kuroko-discount" ? ui.targeting.pid : 1 - ui.targeting.pid;
  }

  function refundTargetingMana() {
    if (ui.game && ui.targeting && ui.targeting.manaCost && Array.isArray(ui.game.mana)) {
      ui.game.mana[ui.targeting.pid] = Math.min(manaCapFor(ui.targeting.pid), ui.game.mana[ui.targeting.pid] + ui.targeting.manaCost);
    }
  }

  function finishKoroTeaching() {
    const t = ui.targeting;
    if (!t || !ui.game) return;
    const multNow = targetingParam("mult", 2);
    logHistory({ type: "koro-teach", pid: t.pid, targetPid: t.pid, name: (t.pickedNames || []).join(", "), round: ui.game.index + 1, label: t.label, mult: multNow });
    ui.targeting = null;
    renderHistory();
    if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
  }

  function cancelTargeting() {
    if (ui.targeting && ui.targeting.effect === "koro-teach" && (ui.targeting.picks || []).length) { finishKoroTeaching(); return; }
    refundTargetingMana();
    ui.targeting = null;
    if (els.historyModal && !els.historyModal.hidden) renderHistory();
  }

  function resolveInvokedTargetInner(invokedIndex) {
    if (!ui.game || !ui.targeting || (!INVOKED_TARGET_EFFECTS.has(ui.targeting.effect) && ui.targeting.effect !== "revive-own-destroyed" && ui.targeting.effect !== "alluka-trade-revive")) return;
    const { pid, label } = ui.targeting;
    const isReviveInvoked = ui.targeting.effect === "revive-own-destroyed" || ui.targeting.effect === "alluka-trade-revive" || ui.targeting.effect === "clean-one-destroyed";
    const owner = isReviveInvoked ? pid : 1 - pid;
    const entry = (ui.invoked[owner] || [])[invokedIndex];
    if (!entry) return;
    const name = entry.name || entry.title || "";
    if (ui.targeting.effect === "clean-one-destroyed") {
      if (!entry.destroyed) return;
      ui.invoked[owner].splice(invokedIndex, 1);
      logHistory({ type: "clean-one-destroyed", pid, targetPid: pid, name, anime: entry.anime || "", round: ui.game.index + 1, label });
      ui.targeting = null;
      showToast(`🧹 ${label}: «${name}» sale del tablero y libera su hueco.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (entry.destroyed && !isReviveInvoked) return;
    if (isUntargetable(entry)) {
      showToast(`«${name}» no puede ser objetivo de habilidades.`);
      return;
    }
    const pseudo = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entry.bonusPoints || 0), stars: Number.isInteger(entry.stars) ? entry.stars : (Number.isInteger(entry.hp) ? entry.hp : undefined), starDelta: Number(entry.starDelta || 0), shield: Boolean(entry.shield), taunt: Boolean(entry.taunt), poisoned: Boolean(entry.poisoned), burnTurns: Number(entry.burnTurns || 0) };
    const starsNow = cardStars(entry, owner, pseudo);
    if (tauntRestrictionActive(pid, ui.targeting.effect)) {
      const legal = tauntLegalTaunters(pid, ui.targeting.effect, ui.targeting.params || {}, ui.targeting.sourceId || TAUNT_SOURCE_FALLBACK[ui.targeting.effect] || "");
      const isLegal = Boolean(entry.taunt) && legal.some((lt) => lt.kind === "invoked" && lt.invokedIndex === invokedIndex);
      if (!isLegal) {
        showToast(`😡 «${name}» no puede ser objetivo: debes elegir a una carta que provoque.`);
        return;
      }
    }
    if (isReviveInvoked) {
      if (!entry.destroyed) return;
      let sacrificeInv = null;
      if (ui.targeting.effect === "alluka-trade-revive") {
        const sacCands = [0, 1].flatMap((ownerPid) => S.itemsFor(ui.game, ownerPid).filter(({ opening, result: sacRes }) => !sacRes.destroyed && String(opening.id) !== String(ID.alluka) && !ui.protectedIds[ownerPid].includes(String(opening.id)) && !isImmortal(opening)));
        if (!sacCands.length) { showToast("Alluka: no hay carta viva para sacrificar."); return; }
        sacrificeInv = sacCands[Math.floor(Math.random() * sacCands.length)];
      }
      const revivedEntry = { ...entry };
      delete revivedEntry.destroyed;
      ui.invoked[owner][invokedIndex] = revivedEntry;
      if (sacrificeInv) clearWonResult(sacrificeInv.result);
      if (ui.targeting.effect === "alluka-trade-revive") {
        logHistory({ type: "alluka", pid, targetPid: pid, name, anime: entry.anime || "", round: ui.game.index + 1, label, sacrificeName: sacrificeInv.opening.name || sacrificeInv.opening.title || "" });
        showToast(`🌸 ${label}: «${name}» vuelve y «${sacrificeInv.opening.name || sacrificeInv.opening.title || ""}» se sacrifica.`);
      } else {
        logHistory({ type: "revive", pid, targetPid: pid, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(`💚 ${label}: «${name}» vuelve a tus invocaciones.`);
      }
      ui.targeting = null;
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (ui.targeting.effect === "rival-damage") {
      const dmgNow = Math.max(0, Math.floor(targetingParam("damage", 2)));
      const destroyed = damageInvokedStars(owner, invokedIndex, dmgNow);
      const dmgSource = findSourceItem(pid, ui.targeting.sourceId || "mal-4318");
      if (dmgSource) markUsedOnce(dmgSource.result, "rival-damage");
      logHistory({ type: "rival-damage", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: dmgNow, destroyed: Boolean(destroyed) });
      ui.targeting = null;
      showToast(destroyed ? `💥 ${label}: «${name}» queda destruida.` : `💥 ${label}: «${name}» recibe ${dmgNow}★ de daño.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (ui.targeting.effect === "switch-team-enemy") {
      const switchMaxStars = targetingParam("maxStars", 2);
      if (starsNow > switchMaxStars) {
        showToast(`«${name}» tiene ${starsNow}★: solo puedes cambiar cartas de ${switchMaxStars}★ o menos.`);
        return;
      }
      if (ui.protectedIds[owner].includes(String(entry.id)) || entry.shield) {
        absorbInvokedHit(owner, invokedIndex);
        ui.targeting = null;
        renderHistory();
        if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
        return;
      }
      ui.invoked[owner].splice(invokedIndex, 1);
      if (!ui.invoked[pid]) ui.invoked[pid] = [];
      ui.invoked[pid].push({ ...entry });
      logHistory({ type: "switch-team-enemy", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
      ui.targeting = null;
      showToast(`🌀 ${label}: «${name}» cambia a tu equipo.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (ui.targeting.effect === "nobara-sting") {
      if (ui.protectedIds[owner].includes(String(entry.id)) || pseudo.protected || isMarcoCard(entry)) { showToast(`«${name}» está protegida y «${label}» no puede sobre ella.`); return; }
      const nobaraItem = findSourceItem(pid, ui.targeting.sourceId || "133700");
      if (!nobaraItem || nobaraItem.result.destroyed) { showToast("Nobara ya no está en tu equipo."); return; }
      markUsedOnce(nobaraItem.result, "nobara-sting");
      const nobaraDmg = Math.max(0, Math.floor(targetingParam("damage", 2)) || 0);
      if (entry.shield) {
        ui.invoked[owner][invokedIndex] = { ...entry, shield: false };
        logHistory({ type: "nobara-sting", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: 0 });
        showToast(`📌 ${label}: «${name}» pierde el escudo.`);
        triggerShieldBurst(owner, entry, null);
      } else if (starsNow - nobaraDmg <= 0) {
        destroyInvokedAt(owner, invokedIndex, starsNow);
        logHistory({ type: "nobara-sting", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: nobaraDmg });
        showToast(`📌 ${label}: infliges ${nobaraDmg} de daño a «${name}».`);
      } else {
        const nobaraBase = Number.isInteger(entry.stars) ? entry.stars : (Number.isInteger(entry.hp) ? entry.hp : starsNow);
        if (isSanjiCard(entry, pseudo)) ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - nobaraDmg };
        else ui.invoked[owner][invokedIndex] = { ...entry, stars: nobaraBase - nobaraDmg };
        logHistory({ type: "nobara-sting", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: nobaraDmg });
        showToast(`📌 ${label}: infliges ${nobaraDmg} de daño a «${name}».`);
      }
      ui.targeting = null;
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (ui.targeting.effect === "bakugou-dice") {
      if (entry.shield || ui.protectedIds[owner].includes(String(entry.id)) || isMarcoCard(entry)) {
        showToast(`«${name}» no puede ser objetivo de «${label}».`);
        return;
      }
      const bakugouSidesInv = Math.max(2, Math.floor(targetingParam("sides", 2)) || 2);
      const bakugouRollInv = 1 + Math.floor(Math.random() * bakugouSidesInv);
      if (starsNow - bakugouRollInv <= 0) {
        destroyInvokedAt(owner, invokedIndex, starsNow);
      } else if (isSanjiCard(entry, pseudo)) {
        ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - bakugouRollInv };
        delete ui.invoked[owner][invokedIndex].hp;
      } else {
        const baseInv = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
        ui.invoked[owner][invokedIndex] = { ...entry, stars: baseInv - bakugouRollInv };
        delete ui.invoked[owner][invokedIndex].hp;
      }
      logHistory({ type: "bakugou-dice", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: bakugouRollInv, sides: bakugouSidesInv });
      showToast(`💥 ${label}: 1d${bakugouSidesInv} = ${bakugouRollInv}. «${name}» pierde ${bakugouRollInv} estrella(s).`);
      ui.targeting = null;
      renderHistory();
      if (!refreshAfterAbility()) {
        updateChrome();
        saveGame();
      }
      return;
    }
    if (ui.targeting.effect === "burn-one" || ui.targeting.effect === "poison-one" || ui.targeting.effect === "poison-strike" || ui.targeting.effect === "fire-strike") {
      if (ui.protectedIds[owner].includes(String(entry.id)) || entry.shield) {
        absorbInvokedHit(owner, invokedIndex);
        ui.targeting = null;
        renderHistory();
        if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
        return;
      }
      if (ui.targeting.effect === "burn-one") {
        ui.invoked[owner][invokedIndex] = { ...entry, burnTurns: 3 };
        logHistory({ type: "burned", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(`🔥 ${label}: «${name}» queda quemada (3 rondas).`);
      } else if (ui.targeting.effect === "poison-one") {
        ui.invoked[owner][invokedIndex] = { ...entry, poisoned: true };
        logHistory({ type: "poisoned", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(`☠️ ${label}: «${name}» queda envenenada.`);
      } else if (ui.targeting.effect === "poison-strike") {
        const died = starsNow - 1 <= 0 ? (destroyInvokedAt(owner, invokedIndex, starsNow), true) : false;
        if (!died) {
          if (isSanjiCard(entry, pseudo)) ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - 1, poisoned: true };
          else {
            const base = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
            ui.invoked[owner][invokedIndex] = { ...entry, stars: base - 1, poisoned: true };
          }
        }
        logHistory({ type: "poison-strike", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: 1, destroyed: Boolean(died) });
        if (!died) logHistory({ type: "poisoned", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(died ? `☠️ ${label}: «${name}» queda destruida.` : `☠️ ${label}: «${name}» pierde 1★ y queda envenenada.`);
      } else {
        const died = starsNow - 1 <= 0 ? (destroyInvokedAt(owner, invokedIndex, starsNow), true) : false;
        if (!died) {
          if (isSanjiCard(entry, pseudo)) ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - 1, burnTurns: 3 };
          else {
            const base = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
            ui.invoked[owner][invokedIndex] = { ...entry, stars: base - 1, burnTurns: 3 };
          }
        }
        logHistory({ type: "fire-strike", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: 1, destroyed: Boolean(died) });
        if (!died) logHistory({ type: "burned", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(died ? `🔥 ${label}: «${name}» queda destruida.` : `🔥 ${label}: «${name}» pierde 1★ y queda quemada (3 rondas).`);
      }
      ui.targeting = null;
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (ui.targeting.effect === "psychic-destroy-weaker" || ui.targeting.effect === "demon-hunt" || ui.targeting.effect === "flame-alchemy") {
      if (ui.protectedIds[owner].includes(String(entry.id)) || pseudo.protected) { showToast(`«${name}» está protegida y «${label}» no puede sobre ella.`); return; }
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      if (entry.shield) { showToast(`«${name}» tiene escudo y «${label}» no puede sobre ella.`); return; }
      const starSourceId = ui.targeting.sourceId || (ui.targeting.effect === "psychic-destroy-weaker" ? "90107" : ui.targeting.effect === "demon-hunt" ? "137081" : "68");
      const starSourceItem = findSourceItem(pid, starSourceId);
      if (!starSourceItem) { showToast("La carta que usa la habilidad ya no está en tu equipo."); return; }
      if (ui.targeting.effect === "psychic-destroy-weaker") {
        const kusuoStars = cardStars(starSourceItem.opening, pid, starSourceItem.result);
        if (starsNow >= kusuoStars) { showToast(`«${name}» tiene ${starsNow}★: Kusuo solo destruye a quien tenga menos que él (${kusuoStars}★).`); return; }
        destroyInvokedAt(owner, invokedIndex, starsNow);
        logHistory({ type: "psychic-destroy", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: starsNow, limit: kusuoStars });
        showToast(`💥 ${label}: «${name}» queda destruida.`);
      } else if (ui.targeting.effect === "demon-hunt") {
        damageCardStars(starSourceItem.opening, pid, starSourceItem.result, 1);
        const huntBase = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
        if (starsNow - 2 <= 0) destroyInvokedAt(owner, invokedIndex, starsNow);
        else if (isSanjiCard(entry, pseudo)) ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - 2 };
        else ui.invoked[owner][invokedIndex] = { ...entry, stars: huntBase - 2 };
        logHistory({ type: "demon-hunt", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: starsNow });
        showToast(`😈 ${label}: Aki pierde 1★ y «${name}» recibe 2★ de daño.`);
      } else {
        const flameBase = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
        const flameDied = starsNow - 2 <= 0;
        if (flameDied) destroyInvokedAt(owner, invokedIndex, starsNow);
        else if (isSanjiCard(entry, pseudo)) ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - 2, burnTurns: 3 };
        else ui.invoked[owner][invokedIndex] = { ...entry, stars: flameBase - 2, burnTurns: 3 };
        logHistory({ type: "flame-alchemy", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: 2, destroyed: Boolean(flameDied) });
        if (!flameDied) logHistory({ type: "burned", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label });
        showToast(flameDied ? `🔥 ${label}: «${name}» pierde 2★ y queda destruida.` : `🔥 ${label}: «${name}» pierde 2★ y queda quemada (3 rondas).`);
      }
      ui.targeting = null;
      renderHistory();
      if (!refreshAfterAbility()) {
        updateChrome();
        saveGame();
      }
      return;
    }
    const dmgNow = targetingParam("damage", 1);
    if (starsNow <= targetingParam("killAt", 1) || starsNow - dmgNow <= 0) {
      destroyInvokedAt(owner, invokedIndex, starsNow);
      logHistory({ type: "akame-kill", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: targetingParam("killAt", 1) });
      showToast(`☠️ ${label}: «${name}» se queda sin estrellas… ¡eliminada!`);
    } else if (isSanjiCard(entry, pseudo)) {
      ui.invoked[owner][invokedIndex] = { ...entry, starDelta: Number(entry.starDelta || 0) - dmgNow };
      delete ui.invoked[owner][invokedIndex].hp;
      logHistory({ type: "poison", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: dmgNow });
      showToast(`☠️ ${label}: «${name}» pierde ${dmgNow} estrella${dmgNow === 1 ? "" : "s"}.`);
    } else {
      const baseNow = Number.isInteger(pseudo.stars) ? pseudo.stars : winStarsValue(entry, owner, pseudo);
      ui.invoked[owner][invokedIndex] = { ...entry, stars: baseNow - dmgNow };
      delete ui.invoked[owner][invokedIndex].hp;
      logHistory({ type: "poison", pid, targetPid: owner, name, anime: entry.anime || "", round: ui.game.index + 1, label, amount: dmgNow });
      showToast(`☠️ ${label}: «${name}» pierde ${dmgNow} estrella${dmgNow === 1 ? "" : "s"}.`);
    }
    ui.targeting = null;
    renderHistory();
    if (!refreshAfterAbility()) {
      updateChrome();
      saveGame();
    }
  }

  function resolveTarget(index) {
    resolveTargetInner(index);
    launchPerfectCopy();
  }

  function resolveInvokedTarget(invokedIndex) {
    resolveInvokedTargetInner(invokedIndex);
    launchPerfectCopy();
  }

  function resolveTargetInner(index) {
    if (!ui.game || !ui.targeting) return;
    const { pid, effect, label } = ui.targeting;
    const result = ui.game.results[index];
    // Efectos que aceptan cualquier dueño (Rust usa el dueño real, no 1-pid).
    const owner = (effect === "law-swap" || effect === "move-up-to-3-stars" || effect === "copy-ability")
      && result && (result.winner === 0 || result.winner === 1)
      ? result.winner
      : targetOwnerPid();
    const entry = ui.game.openings[index];
    const name = entry ? (entry.name || entry.title || "") : "";
    if (effect === "chrollo-copy") {
      const chrolloSource = findSourceItem(pid, ui.targeting.sourceId || "58", true);
      const enemyAbility = entry ? abilityFor(entry) : null;
      if (!chrolloSource || !enemyAbility || !MANUAL_EFFECTS.has(enemyAbility.effect) || enemyAbility.effect === "chrollo-copy" || result.destroyed || result.abilityDisabled || result.hancockBlocked) {
        ui.targeting = null;
        showToast("Cazador de habilidades: esa carta no tiene una habilidad manual disponible.");
        renderHistory();
        return;
      }
      const firstSteal = !hasUsedOnce(chrolloSource.result, "chrollo-copy");
      markUsedOnce(chrolloSource.result, "chrollo-copy");
      // Primera copia gratis; las siguientes pagan el coste de la habilidad copiada.
      const fakePending = { id: entry.id, effect: enemyAbility.effect, label: enemyAbility.label || entry.name || "", desc: enemyAbility.desc || "", mana: firstSteal ? 0 : Math.max(0, Number(enemyAbility.mana) || 0), params: enemyAbility.params || {}, limit: enemyAbility.limit || "unlimited", trigger: enemyAbility.trigger || "manual" };
      ui.pendingAbilities[pid] = ui.pendingAbilities[pid] || [];
      ui.pendingAbilities[pid].push(fakePending);
      const fakeIndex = ui.pendingAbilities[pid].length - 1;
      activateManualAbility(pid, fakeIndex);
      if (ui.pendingAbilities[pid][fakeIndex] === fakePending) ui.pendingAbilities[pid].splice(fakeIndex, 1);
      if (ui.targeting && ui.targeting.effect === "chrollo-copy") { ui.targeting = null; renderHistory(); }
      return;
    }
    if (effect === "askeladd-double") {
      const askeladdSourceId = String(ui.targeting.sourceId || "13020");
      const askeladdItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === askeladdSourceId);
      if (!askeladdItem || askeladdItem.result.destroyed) { showToast("Askeladd ya no está en tu equipo."); return; }
      if (String(entry.id) === askeladdSourceId) { showToast("Elige otro aliado, no a Askeladd."); return; }
      if (!result || result.winner !== pid || result.destroyed || isMovedResult(result)) { showToast("Elige una carta aliada viva que ocupe hueco."); return; }
      const askeladdStarsNow = cardStars(askeladdItem.opening, pid, askeladdItem.result);
      const askeladdTargetStars = cardStars(entry, pid, result);
      if (askeladdTargetStars >= askeladdStarsNow) { showToast(`«${name}» tiene ${askeladdTargetStars}★: Askeladd solo duplica a aliados con menos estrellas que él (${askeladdStarsNow}★).`); return; }
      const askeladdEuros = targetingParam("euros", 5);
      if (S.saldoBefore(ui.game, pid, ui.game.results.length) < askeladdEuros) { showToast(`Askeladd: necesitas ${askeladdEuros} € para elegir guerrero.`); return; }
      const askeladdMult = targetingParam("mult", 2);
      markUsedOnce(askeladdItem.result, "askeladd-double");
      addCardStars(entry, pid, result, askeladdTargetStars * (askeladdMult - 1));
      ui.game.moneyBonus[pid] -= askeladdEuros;
      logHistory({ type: "askeladd-double", pid, targetPid: pid, name, anime: entry.anime || "", round: index + 1, label, amount: askeladdTargetStars, mult: askeladdMult, euros: askeladdEuros });
      ui.targeting = null;
      showToast(`⚔️ ${label}: «${name}» duplica a ${askeladdTargetStars * askeladdMult}★. Pagas ${askeladdEuros} €.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "hancock-stone") {
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      if (String(entry.gender || "") !== "Male") { showToast(`«${name}» no es un hombre: Mero Mero solo afecta a hombres.`); return; }
      const hancockItem = findSourceItem(pid, ui.targeting.sourceId || "16342");
      if (!hancockItem || hancockItem.result.destroyed) { showToast("Hancock ya no está en tu equipo."); return; }
      const hancockTargetStars = targetingParam("targetStars", 1);
      const hancockStarsNow = cardStars(entry, owner, result);
      if (hancockStarsNow <= hancockTargetStars) { showToast(`«${name}» ya tiene ${hancockStarsNow} estrella(s).`); return; }
      const hancockAbsorbed = absorbsDirected(owner, entry, result);
      markUsedOnce(hancockItem.result, "hancock-stone");
      if (hancockAbsorbed) absorbDirectedHit(owner, entry, result);
      else damageCardStars(entry, owner, result, hancockStarsNow - hancockTargetStars);
      if (!hancockAbsorbed) result.hancockBlocked = true;
      logHistory({ type: "hancock-stone", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: hancockStarsNow, to: hancockTargetStars });
      ui.targeting = null;
      showToast(hancockAbsorbed ? `🗿 ${label}: «${name}» absorbe la petrificación con su escudo/protección.` : `🗿 ${label}: «${name}» queda a ${hancockTargetStars} estrella(s) y petrificado (no puede usar su habilidad).`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "kuroko-discount") {
      const kurokoSourceId = String(ui.targeting.sourceId || "mal-18769");
      const kurokoItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === kurokoSourceId);
      if (!kurokoItem || kurokoItem.result.destroyed) { showToast("Kuroko ya no está en tu equipo."); return; }
      if (String(entry.id) === kurokoSourceId) { showToast("Elige otro aliado, no a Kuroko."); return; }
      if (!result || result.winner !== pid || result.destroyed || isMovedResult(result)) { showToast("Elige una carta aliada viva que ocupe hueco."); return; }
      const kurokoAllyAbility = abilityFor(entry);
      if (!kurokoAllyAbility || !MANUAL_EFFECTS.has(kurokoAllyAbility.effect)) { showToast(`«${name}» no tiene una habilidad manual que abaratar.`); return; }
      if (result.kurokoDiscount) { showToast(`La habilidad de «${name}» ya está abaratada.`); return; }
      const kurokoCurrentCost = abilityManaCost(pid, entry.id, kurokoAllyAbility.effect, kurokoAllyAbility.params, kurokoAllyAbility.mana);
      if (kurokoCurrentCost < 2) { showToast(`La habilidad de «${name}» cuesta ${kurokoCurrentCost}◆: solo puedes abaratar las de 2 o más.`); return; }
      const kurokoOff = targetingParam("amount", 1);
      markUsedOnce(kurokoItem.result, "kuroko-discount");
      result.kurokoDiscount = kurokoOff;
      logHistory({ type: "kuroko-discount", pid, targetPid: pid, name, anime: entry.anime || "", round: index + 1, label, amount: kurokoOff, from: kurokoCurrentCost, to: Math.max(1, kurokoCurrentCost - kurokoOff) });
      ui.targeting = null;
      showToast(`🏀 ${label}: la habilidad de «${name}» ahora cuesta ${Math.max(1, kurokoCurrentCost - kurokoOff)}◆ el resto de la partida.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "netero-sacrifice") {
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      const neteroSourceId = String(ui.targeting.sourceId || "mal-14489");
      const neteroItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === neteroSourceId);
      if (!neteroItem || neteroItem.result.destroyed) { showToast("Netero ya no está en tu equipo."); return; }
      const neteroStarsNow = cardStars(neteroItem.opening, pid, neteroItem.result);
      const neteroTargetStars = cardStars(entry, owner, result);
      if (neteroTargetStars <= neteroStarsNow) { showToast(`«${name}» tiene ${neteroTargetStars}★: solo puedes eliminar a quien tenga más que Netero (${neteroStarsNow}★).`); return; }
      const neteroAbsorbed = absorbsDirected(owner, entry, result);
      markUsedOnce(neteroItem.result, "netero-sacrifice");
      if (neteroAbsorbed) absorbDirectedHit(owner, entry, result);
      else damageCardStars(entry, owner, result, 999, true);
      damageCardStars(neteroItem.opening, pid, neteroItem.result, 999, true);
      logHistory({ type: "netero-sacrifice", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: neteroTargetStars, from: neteroStarsNow });
      ui.targeting = null;
      showToast(neteroAbsorbed ? `💥 ${label}: el escudo/protección de «${name}» absorbe el golpe; Netero se sacrifica.` : `💥 ${label}: Netero y «${name}» eliminados.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "dazai-sacrifice") {
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      const dazaiSourceId = String(ui.targeting.sourceId || "89198");
      const dazaiItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === dazaiSourceId);
      if (!dazaiItem || dazaiItem.result.destroyed) { showToast("Dazai ya no está en tu equipo."); return; }
      const dazaiTargetStars = cardStars(entry, owner, result);
      const dazaiAbsorbed = absorbsDirected(owner, entry, result);
      markUsedOnce(dazaiItem.result, "dazai-sacrifice");
      if (dazaiAbsorbed) absorbDirectedHit(owner, entry, result);
      else damageCardStars(entry, owner, result, 999, true);
      damageCardStars(dazaiItem.opening, pid, dazaiItem.result, 999, true);
      logHistory({ type: "dazai-sacrifice", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: dazaiTargetStars });
      ui.targeting = null;
      showToast(dazaiAbsorbed ? `💥 ${label}: el escudo/protección de «${name}» absorbe el golpe; Dazai se sacrifica.` : `💥 ${label}: Dazai y «${name}» eliminados.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "rem-silence") {
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      const remSourceId = String(ui.targeting.sourceId || "88575");
      const remItem = findSourceItem(pid, remSourceId, true);
      if (!remItem) { showToast("Rem ya no está en tu equipo."); return; }
      const remEnemyAbility = abilityFor(entry);
      if (result.destroyed || isMovedResult(result) || result.abilityDisabled || result.hancockBlocked || !remEnemyAbility || !MANUAL_EFFECTS.has(remEnemyAbility.effect)) { showToast(`«${name}» no tiene una habilidad manual disponible que inutilizar.`); return; }
      markUsedOnce(remItem.result, "rem-silence");
      if (absorbDirectedHit(owner, entry, result)) {
        logHistory({ type: "rem-silence", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
        ui.targeting = null;
        renderHistory();
        if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
        return;
      }
      result.abilityDisabled = true;
      logHistory({ type: "rem-silence", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`❄️ ${label}: la habilidad de «${name}» queda inutilizada el resto de la partida.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "koro-teach") {
      if (!result || !entry) return;
      const koroSourceId = String(ui.targeting.sourceId || "65643");
      const koroItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === koroSourceId);
      if (!koroItem) { showToast("Koro-sensei ya no está en tu equipo."); return; }
      if (String(entry.id) === koroSourceId) { showToast("Koro-sensei no se multiplica a sí mismo."); return; }
      const picks = ui.targeting.picks || (ui.targeting.picks = []);
      const pickedNames = ui.targeting.pickedNames || (ui.targeting.pickedNames = []);
      if (picks.includes(index)) { showToast(`«${entry.name || entry.title || ""}» ya está en la clase.`); return; }
      if (result.winner !== pid || result.destroyed) { showToast("Elige una carta viva de tu equipo."); return; }
      const koroStarsNow = cardStars(koroItem.opening, pid, koroItem.result);
      const starsNow = cardStars(entry, pid, result);
      if (starsNow >= koroStarsNow) { showToast(`«${entry.name || entry.title || ""}» tiene ${starsNow}★: Koro-sensei solo multiplica a aliados con menos estrellas que él (${koroStarsNow}★).`); return; }
      const multNow = targetingParam("mult", 2);
      addCardStars(entry, pid, result, starsNow * (multNow - 1));
      picks.push(index);
      pickedNames.push(entry.name || entry.title || "");
      const totalNow = targetingParam("count", 2);
      const hasMore = S.itemsFor(ui.game, pid).some(({ opening: o2, result: r2 }) => !r2.destroyed && String(o2.id) !== koroSourceId && !picks.includes(ui.game.openings.indexOf(o2)) && cardStars(o2, pid, r2) < koroStarsNow);
      if (picks.length < totalNow && hasMore) {
        showToast(`📚 «${entry.name || entry.title || ""}» pasa a ${cardStars(entry, pid, result)}★. Elige otra carta (${picks.length}/${totalNow}).`);
        renderHistory();
        if (!refreshAfterAbility()) saveGame();
        return;
      }
      finishKoroTeaching();
      showToast(`📚 ${label}: ${pickedNames.join(", ")} multiplican sus estrellas x${multNow}.`);
      return;
    }
    if (effect === "geass-transfer") {
      if (!result || !entry) return;
      if (!ui.targeting.phase || ui.targeting.phase === "ally") {
        if (result.winner !== pid || result.destroyed) { showToast("🟢 Elige una carta viva de tu equipo (la que gana estrellas)."); return; }
        ui.targeting.phase = "enemy";
        ui.targeting.allyIndex = index;
        showToast("🔴 Ahora elige una carta del rival que perderá " + targetingParam("damage", 1) + " estrella(s).");
        renderHistory();
        return;
      }
      if (result.winner !== 1 - pid || result.destroyed) { showToast("🔴 Elige una carta viva del rival (la que pierde estrellas)."); return; }
      if (isUntargetable(entry, result)) { showToast(`«${entry.name || entry.title || ""}» no puede ser objetivo de habilidades.`); return; }
      const allyResult = ui.game.results[ui.targeting.allyIndex];
      const allyEntry = ui.game.openings[ui.targeting.allyIndex];
      const gainNow = targetingParam("gain", 1);
      const dmgNow = targetingParam("damage", 1);
      if (allyResult && allyEntry && allyResult.winner === pid && !allyResult.destroyed) addCardStars(allyEntry, pid, allyResult, gainNow);
      damageCardStars(entry, 1 - pid, result, dmgNow);
      logHistory({ type: "geass-transfer", pid, targetPid: 1 - pid, name: entry.name || entry.title || "", anime: entry.anime || "", round: index + 1, label, amount: dmgNow, gain: gainNow, allyName: allyEntry ? allyEntry.name || "" : "" });
      ui.targeting = null;
      showToast(`👁️ ${label}: 🟢 «${allyEntry ? allyEntry.name || "" : ""}» +${gainNow}★ y 🔴 «${entry.name || entry.title || ""}» −${dmgNow}★.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "shield-ally-choice") {
      if (!result || result.winner !== pid || result.destroyed || isMovedResult(result)) { showToast("Elige un aliado vivo que ocupe hueco."); return; }
      if (ui.targeting.sourceIndex !== null && ui.targeting.sourceIndex !== undefined && index === ui.targeting.sourceIndex) { showToast("Shinji no se escuda a sí mismo."); return; }
      result.shield = true;
      logHistory({ type: "shield-ally", pid, targetPid: pid, name: entry.name || entry.title || "", anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🛡️ ${label}: «${entry.name || entry.title || ""}» gana un escudo.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "rival-damage") {
      if (!result || result.winner !== owner || result.destroyed) return;
      const dmgNow = Math.max(0, Math.floor(targetingParam("damage", 2)));
      const destroyed = damageCardStars(entry, owner, result, dmgNow);
      const dmgSource = findSourceItem(pid, ui.targeting.sourceId || "mal-4318");
      if (dmgSource) markUsedOnce(dmgSource.result, "rival-damage");
      logHistory({ type: "rival-damage", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: dmgNow, destroyed: Boolean(destroyed) });
      ui.targeting = null;
      showToast(destroyed ? `💥 ${label}: «${name}» queda destruida.` : `💥 ${label}: «${name}» recibe ${dmgNow}★ de daño.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    if (effect === "cavalry-charge") {
      if (ui.targeting.phase !== "enemy") {
        if (!result || result.winner !== pid || result.destroyed) { showToast("Elige 1 aliado vivo."); return; }
        ui.targeting.phase = "enemy";
        ui.targeting.allyIndex = index;
        showToast("Ahora elige 1 enemigo: ambos serán destruidos.");
        renderHistory();
        return;
      }
      const chargeAllyIndex = ui.targeting.allyIndex;
      const chargeAllyResult = chargeAllyIndex !== undefined ? ui.game.results[chargeAllyIndex] : null;
      const chargeAllyEntry = chargeAllyIndex !== undefined ? ui.game.openings[chargeAllyIndex] : null;
      if (!chargeAllyResult || !chargeAllyEntry || chargeAllyResult.destroyed || chargeAllyResult.winner !== pid) {
        ui.targeting = null;
        showToast("Tu aliado ya no está vivo: la carga se cancela.");
        renderHistory();
        return;
      }
      if (!result || result.winner !== 1 - pid || result.destroyed) { showToast("Elige 1 enemigo vivo."); return; }
      if (ui.protectedIds[1 - pid].includes(String(entry.id)) || result.protected) { showToast(`«${name}» está protegida y «${label}» no puede sobre ella.`); return; }
      if (isUntargetable(entry, result)) { showToast(`«${name}» no puede ser objetivo de habilidades.`); return; }
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      const chargeSource = findSourceItem(pid, ui.targeting.sourceId || "46496");
      if (chargeSource) markUsedOnce(chargeSource.result, "cavalry-charge");
      clearWonResult(result);
      clearWonResult(chargeAllyResult);
      logHistory({ type: "cavalry-charge", pid, targetPid: 1 - pid, name, allyName: chargeAllyEntry.name || chargeAllyEntry.title || "", anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🐎 ${label}: «${chargeAllyEntry.name || ""}» y «${name}» quedan destruidos.`);
      renderHistory();
      if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
      return;
    }
    const validTarget = (effect === "revive-own-destroyed" || effect === "alluka-trade-revive" || effect === "clean-one-destroyed")
      ? (result && result.destroyed && result.destroyedOwner === pid)
      : (effect === "law-swap")
        ? Boolean(result && (result.winner === 0 || result.winner === 1) && !result.slotFreed && !result.stolenMakima && result.movedFrom === undefined)
        : (effect === "copy-ability" || effect === "move-up-to-3-stars")
          ? Boolean(result && (result.winner === 0 || result.winner === 1))
          : Boolean(result && result.winner === owner);
    if (!result || !entry || !validTarget) return;
    if (owner === 1 - pid && tauntRestrictionActive(pid, effect)) {
      const legal = tauntLegalTaunters(pid, effect, ui.targeting.params || {}, ui.targeting.sourceId || TAUNT_SOURCE_FALLBACK[effect] || "");
      const isLegal = Boolean(result.taunt) && legal.some((lt) => lt.kind === "slot" && lt.index === index);
      if (!isLegal) {
        showToast(`😡 «${name}» no puede ser objetivo: debes elegir a una carta que provoque.`);
        return;
      }
    }
    if (effect !== "revive-own-destroyed" && effect !== "alluka-trade-revive" && effect !== "clean-one-destroyed" && effect !== "copy-ability" && effect !== "marco-heal" && effect !== "protect-buff") {
      // Invulnerabilidad (untargetable) excluye; inmortal ya no: solo frena la
      // destrucción y el suelo de estrellas.
      if (isUntargetable(entry, result)) {
        showToast(`«${name}» no puede ser objetivo de habilidades.`);
        return;
      }
      // Escudo/protección absorben el efecto dirigido (el escudo se gasta y el
      // portador gana su bono). Los efectos de daño lo hacen en damageCardStars.
      if (effect !== "unprotect" && !STAR_DAMAGE_EFFECTS.has(effect) && owner !== pid && absorbDirectedHit(owner, entry, result)) {
        // La habilidad queda absorbida pero se consume como una activación normal.
        const srcItem = ui.targeting.sourceId ? findSourceItem(pid, ui.targeting.sourceId) : null;
        if (srcItem) markUsedOnce(srcItem.result, effect);
        if (effect === "pay5-delete-any" && Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] -= targetingParam("cost", 5);
        ui.targeting = null;
        renderHistory();
        if (!refreshAfterAbility()) { updateChrome(); saveGame(); }
        return;
      }
    }

    if (effect === "coin-delete") {
      if (ui.protectedIds[owner].includes(String(entry.id))) {
        showToast(`«${name}» está protegida y no se puede borrar.`);
        return;
      }
      const coin = ui.targeting.coin || "cara";
      clearWonResult(result);
      logHistory({ type: "coin-delete", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, coin });
      ui.targeting = null;
      showToast(`«${name}» eliminada con el golpe serio.`);
    } else if (effect === "law-swap") {
      if (ui.protectedIds[result.winner].includes(String(entry.id)) || result.protected) {
        showToast(`«${name}» está protegida y no se puede intercambiar.`);
        return;
      }
      if (result.destroyed) { showToast(`«${name}» está destruida.`); return; }
      if (ui.targeting.phase !== "second") {
        ui.targeting.phase = "second";
        ui.targeting.firstIndex = index;
        showToast(`Primera carta: «${name}». Elige la segunda para intercambiar.`);
        renderHistory();
        return;
      }
      if (index === ui.targeting.firstIndex) { showToast("Elige una segunda carta distinta."); return; }
      const firstResult = ui.game.results[ui.targeting.firstIndex];
      const firstEntry = ui.game.openings[ui.targeting.firstIndex];
      const firstOwner = firstResult ? firstResult.winner : undefined;
      const firstName = firstEntry ? firstEntry.name || firstEntry.title || "" : "";
      if (!firstResult || !firstEntry || firstResult.destroyed || ui.protectedIds[firstOwner].includes(String(firstEntry.id)) || firstResult.protected) {
        ui.targeting = null;
        showToast("La primera carta ya no se puede intercambiar.");
        renderHistory();
        return;
      }
      moveCardResult(firstResult, result.winner);
      delete firstResult.movedFrom;
      delete firstResult.stolenMakima;
      delete firstResult.slotFreed;
      moveCardResult(result, firstOwner);
      delete result.movedFrom;
      delete result.stolenMakima;
      delete result.slotFreed;
      logHistory({ type: "law-swap", pid, targetPid: result.winner, name: firstName, secondName: name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`Intercambias a «${firstName}» por «${name}».`);
    } else if (effect === "discard-delete-rival") {
      if (ui.protectedIds[owner].includes(String(entry.id))) {
        showToast(`«${name}» está protegida y no se puede eliminar.`);
        return;
      }
      const targetIndex = characterIndexById.get(String(entry.id));
      if (targetIndex === undefined || baseStarsForIndex(targetIndex) > targetingParam("maxStars", 4)) {
        showToast(`«${name}» tiene más de ${targetingParam("maxStars", 4)}★: Por el rey solo elimina cartas de ${targetingParam("maxStars", 4)}★ o menos.`);
        return;
      }
      const pitouResult = ui.game.results[ui.targeting.sourceIndex];
      clearWonResult(result);
      if (pitouResult && pitouResult.winner === pid) clearWonResult(pitouResult);
      logHistory({ type: "pitou", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`👑 Por el rey: eliminas a «${name}» y Neferpitou se descarta.`);
    } else if (effect === "swap-one-anime") {
      if (String(entry.id) === "11") {
        showToast("No puedes intercambiar a Edward.");
        return;
      }
      const replacement = exchangePoolChar((candidate) => candidate.anime === entry.anime, index);
      if (!replacement) {
        showToast("No hay reemplazos de ese anime disponibles.");
        return;
      }
      logHistory({ type: "swap", pid, name: `${name} → ${replacement.name || ""}`, anime: entry.anime || "", round: index + 1, label });
      ui.game.openings[index] = { ...replacement };
      ui.targeting = null;
      showToast(`🔁 ${label}: «${name}» → «${replacement.name}».`);
    } else if (effect === "clean-one-destroyed") {
      ui.game.results[index] = { winner: null, price: null, unsold: true, taunt: false, poisoned: false, burnTurns: 0 };
      logHistory({ type: "clean-one-destroyed", pid, targetPid: pid, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🧹 ${label}: «${name}» sale del tablero y libera su hueco.`);
    } else if (effect === "burn-one") {
      markBurned({ kind: "slot", owner, index, opening: entry, result }, owner, pid, label, index + 1);
      ui.targeting = null;
      showToast(`🔥 ${label}: «${name}» queda quemada (3 rondas).`);
    } else if (effect === "poison-one") {
      markPoisoned({ kind: "slot", owner, index, opening: entry, result }, pid, label, index + 1);
      ui.targeting = null;
      showToast(`☠️ ${label}: «${name}» queda envenenada.`);
    } else if (effect === "poison-strike") {
      const beforeStars = cardStars(entry, owner, result);
      const died = damageCardStars(entry, owner, result, 1, false, null);
      logHistory({ type: "poison-strike", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: 1, destroyed: Boolean(died) });
      if (!died) markPoisoned({ kind: "slot", owner, index, opening: entry, result }, pid, label, index + 1);
      ui.targeting = null;
      showToast(died ? `☠️ ${label}: «${name}» queda destruida.` : `☠️ ${label}: «${name}» pierde 1★ (${Math.max(1, beforeStars - 1)}★) y queda envenenada.`);
    } else if (effect === "fire-strike") {
      const died = damageCardStars(entry, owner, result, 1, false, null);
      logHistory({ type: "fire-strike", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: 1, destroyed: Boolean(died) });
      if (!died) markBurned({ kind: "slot", owner, index, opening: entry, result }, owner, pid, label, index + 1);
      ui.targeting = null;
      showToast(died ? `🔥 ${label}: «${name}» queda destruida.` : `🔥 ${label}: «${name}» pierde 1★ y queda quemada (3 rondas).`);
    } else if (effect === "poison-rival-card") {
      const starsNow = cardStars(entry, owner, result);
      const dmgNow = targetingParam("damage", 1);
      if (starsNow <= targetingParam("killAt", 1) && !result.shield) {
        clearWonResult(result);
        logHistory({ type: "akame-kill", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: targetingParam("killAt", 1) });
        ui.targeting = null;
        showToast(`☠️ ${label}: «${name}» se queda sin estrellas… ¡eliminada!`);
      } else if (damageCardStars(entry, owner, result, dmgNow)) {
        logHistory({ type: "akame-kill", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: targetingParam("killAt", 1) });
        ui.targeting = null;
        showToast(`☠️ ${label}: «${name}» se queda sin estrellas… ¡eliminada!`);
      } else {
        logHistory({ type: "poison", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: dmgNow });
        ui.targeting = null;
        showToast(`☠️ ${label}: «${name}» pierde ${dmgNow} estrella${dmgNow === 1 ? "" : "s"}.`);
      }
    } else if (effect === "pay5-delete-any") {
      if (ui.protectedIds[owner].includes(String(entry.id))) {
        showToast(`«${name}» está protegida y no se puede eliminar.`);
        return;
      }
      if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] -= targetingParam("cost", 5);
      clearWonResult(result);
      logHistory({ type: "yor", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: targetingParam("cost", 5) });
      ui.targeting = null;
      showToast(`🌹 ${label}: eliminas a «${name}» pagando ${targetingParam("cost", 5)} €.`);
    } else if (effect === "revive-own-destroyed") {
      result.winner = pid;
      result.price = result.destroyedPrice ?? 0;
      if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += result.destroyedPrice ?? 0;
      result.unsold = false;
      delete result.destroyed;
      delete result.destroyedOwner;
      delete result.destroyedPrice;
      delete result.slotFreed;
      delete result.movedFrom;
      grantAiOnJoin(pid, entry);
      logHistory({ type: "revive", pid, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`💚 ${label}: «${name}» vuelve a tu equipo.`);
    } else if (effect === "karma-sting") {
      if (isMarcoCard(entry)) { showToast(`«${name}» es Marco: nunca pierde estrellas.`); return; }
      const karmaItem = findSourceItem(pid, ui.targeting.sourceId || "71933");
      if (!karmaItem || karmaItem.result.destroyed) { showToast("Karma ya no está en tu equipo."); return; }
      const karmaStarsNow = cardStars(karmaItem.opening, pid, karmaItem.result);
      const karmaTargetStars = cardStars(entry, owner, result);
      if (karmaTargetStars >= karmaStarsNow) { showToast(`«${name}» tiene ${karmaTargetStars}★: Karma solo daña a quien tenga menos que él (${karmaStarsNow}★).`); return; }
      const karmaDamage = targetingParam("damage", 1);
      const karmaDied = damageCardStars(entry, owner, result, karmaDamage);
      logHistory({ type: "karma-sting", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: karmaDamage, destroyed: karmaDied });
      ui.targeting = null;
      showToast(karmaDied ? `🃏 ${label}: «${name}» eliminada.` : `🃏 ${label}: «${name}» recibe ${karmaDamage} de daño.`);
    } else if (effect === "steal-up-to-3-stars") {
      result.stolenMakima = true;
      result.slotFreed = true;
      recordSlotLoss(owner, pid, entry, index + 1, label);
      moveCardResult(result, pid);
      grantAiOnJoin(pid, entry);
      logHistory({ type: "hisoka", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🃏 ${label}: envías a «${name}» a tus invocaciones.`);
    } else if (effect === "alluka-trade-revive") {
      const revivedPrice = result.destroyedPrice ?? 0;
      result.winner = pid;
      result.price = revivedPrice;
      result.unsold = false;
      delete result.destroyed;
      delete result.destroyedOwner;
      delete result.destroyedPrice;
      delete result.slotFreed;
      delete result.movedFrom;
      if (Array.isArray(ui.game.moneyBonus)) ui.game.moneyBonus[pid] += revivedPrice;
      const sacrificePool = [0, 1].flatMap((ownerPid) => S.itemsFor(ui.game, ownerPid).filter(({ opening, index: itemIndex }) => itemIndex !== index && String(opening.id) !== ID.alluka && !ui.protectedIds[ownerPid].includes(String(opening.id)) && !isImmortal(opening)));
      const sacrifice = sacrificePool.length ? sacrificePool[Math.floor(Math.random() * sacrificePool.length)] : null;
      if (sacrifice) clearWonResult(sacrifice.result);
      logHistory({ type: "alluka", pid, name, sacrificeName: sacrifice ? (sacrifice.opening.name || sacrifice.opening.title || "") : "", anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(sacrifice ? `🌸 ${label}: «${name}» revive, pero muere «${sacrifice.opening.name}».` : `🌸 ${label}: «${name}» revive.`);
    } else if (effect === "equalize-ally-points") {
      const benthamItem = findSourceItem(pid, ui.targeting.sourceId || "");
      if (!benthamItem || String(entry.id) === String(ui.targeting.sourceId || "")) {
        showToast("Elige otro aliado para copiar.");
        return;
      }
      const benthamPoints = cardStars(benthamItem.opening, pid, benthamItem.result);
      const targetPoints = cardStars(entry, pid, result);
      const deltaStars = targetPoints - benthamPoints;
      if (deltaStars >= 0) addCardStars(benthamItem.opening, pid, benthamItem.result, deltaStars);
      else damageCardStars(benthamItem.opening, pid, benthamItem.result, -deltaStars);
      logHistory({ type: "equalize", pid, name, round: index + 1, label, to: targetPoints });
      ui.targeting = null;
      showToast(`🎭 ${label}: Bentham copia las estrellas de «${name}» y ahora vale ${targetPoints} estrellas.`);
    } else if (effect === "minus-two-enemies") {
      damageCardStars(entry, owner, result, targetingParam("damage", 1));
      logHistory({ type: "minus-enemy", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: targetingParam("damage", 1) });
      if (ui.targeting.remaining > 1 && S.itemsFor(ui.game, 1 - pid).some(({ result: rivalResult }) => !rivalResult.destroyed)) {
        ui.targeting.remaining -= 1;
        showToast(`🕷️ ${label}: «${name}» pierde ${targetingParam("damage", 1)} estrella(s). Elige otra carta del rival.`);
        renderHistory();
        if (!refreshAfterAbility()) saveGame();
        return;
      }
      ui.targeting = null;
      showToast(`🕷️ ${label}: «${name}» pierde ${targetingParam("damage", 1)} estrella(s).`);
    } else if (effect === "divide-stars") {
      const curStars = cardStars(entry, owner, result);
      const toStars = Math.floor(curStars / Math.max(1, targetingParam("divisor", 2)));
      if (toStars <= 0) damageCardStars(entry, owner, result, Math.max(1, curStars));
      else damageCardStars(entry, owner, result, curStars - toStars);
      const zoroItem = findSourceItem(pid, ui.targeting.sourceId || "62");
      if (zoroItem) markUsedRound(zoroItem.result, "divide-stars", ui.turnRound);
      logHistory({ type: "divide", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, from: curStars, to: Math.max(0, toStars) });
      ui.targeting = null;
      showToast(toStars <= 0 ? "⚔️ " + label + ": «" + name + "» se divide hasta 0… ¡eliminada!" : "⚔️ " + label + ": «" + name + "» pasa de " + curStars + "★ a " + toStars + "★.");
    } else if (effect === "renji-roar") {
      const renjiItem = findSourceItem(pid, ui.targeting.sourceId || "mal-906");
      if (!renjiItem) {
        showToast("Renji ya no está en tu equipo.");
        return;
      }
      const renjiDied = damageCardStars(entry, owner, result, targetingParam("damage", 1));
      addCardStars(renjiItem.opening, pid, renjiItem.result, targetingParam("gain", 1));
      logHistory({ type: "renji-roar", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, gain: targetingParam("gain", 1), amount: targetingParam("damage", 1), destroyed: renjiDied });
      ui.targeting = null;
      showToast(renjiDied ? `⚔️ ${label}: «${name}» se queda sin estrellas… ¡eliminada! Renji gana ${targetingParam("gain", 1)}★.` : `⚔️ ${label}: «${name}» pierde ${targetingParam("damage", 1)} estrella(s) y Renji gana ${targetingParam("gain", 1)}★.`);
    } else if (effect === "steal-3-stars") {
      const kanekiItem = findSourceItem(pid, ui.targeting.sourceId || "87275");
      if (!kanekiItem) { showToast("Kaneki ya no está en tu equipo."); return; }
      markUsedRound(kanekiItem.result, "steal-3-stars", ui.turnRound);
      const beforeStars = cardStars(entry, owner, result);
      damageCardStars(entry, owner, result, targetingParam("amount", 3));
      const afterStars = result.destroyed ? 0 : cardStars(entry, owner, result);
      const lostStars = result.destroyed ? Math.min(beforeStars, targetingParam("amount", 3)) : Math.max(0, beforeStars - afterStars);
      if (lostStars > 0) addCardStars(kanekiItem.opening, pid, kanekiItem.result, lostStars);
      logHistory({ type: "steal-3", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: lostStars });
      ui.targeting = null;
      showToast(result.destroyed ? `🩸 ${label}: «${name}» se queda sin estrellas… ¡eliminada! Kaneki gana ${lostStars}★.` : `🩸 ${label}: «${name}» pierde ${lostStars} estrella(s) y Kaneki las gana.`);
    } else if (effect === "unprotect") {
      const wasProtected = ui.protectedIds[owner].includes(String(entry.id)) || result.protected;
      const wasShielded = Boolean(result.shield);
      if (!wasProtected && !wasShielded) { showToast(`«${name}» no está protegida ni tiene escudo.`); return; }
      ui.protectedIds[owner] = ui.protectedIds[owner].filter((id) => String(id) !== String(entry.id));
      if (result.protected) result.protected = false;
      if (result.shield) result.shield = false;
      logHistory({ type: "unprotect", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🔓 ${label}: «${name}» pierde ${wasProtected && wasShielded ? "protección y escudo" : wasProtected ? "su protección" : "su escudo"}.`);
      if (wasShielded) triggerShieldBurst(owner, entry, { entry, pid: owner, result });
    } else if (effect === "beerus-hakai") {
      const beerusItem = findSourceItem(pid, ui.targeting.sourceId || "mal-76348");
      if (!beerusItem) { showToast("Beerus ya no está en tu equipo."); return; }
      markUsedOnce(beerusItem.result, "beerus-hakai");
      const died = damageCardStars(entry, owner, result, 999, true); // force: Hakai sí borra a Marco
      logHistory({ type: "hakai", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, destroyed: died });
      ui.targeting = null;
      showToast(died ? `💀 ${label}: «${name}» queda eliminada.` : `💀 ${label}: «${name}» resiste.`);
    } else if (effect === "buu-cookie") {
      const buuItem = findSourceItem(pid, ui.targeting.sourceId || "1012");
      if (!buuItem) {
        showToast("Majin Buu ya no está en tu equipo.");
        return;
      }
      result.cookie = true;
      const targetStarsNow = targetingParam("targetStars", 1);
      const starsBeforeCookie = cardStars(entry, owner, result);
      result.cookieBy = pid; result.cookieStarsLost = starsBeforeCookie - targetStarsNow;
      if (starsBeforeCookie > targetStarsNow) damageCardStars(entry, owner, result, starsBeforeCookie - targetStarsNow);
      else if (starsBeforeCookie < targetStarsNow) addCardStars(entry, owner, result, targetStarsNow - starsBeforeCookie);
      const selfDmgBuu = targetingParam("selfDamage", 1);
      damageCardStars(buuItem.opening, pid, buuItem.result, selfDmgBuu);
      logHistory({ type: "buu-cookie", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: selfDmgBuu, targetStars: targetStarsNow });
      ui.targeting = null;
      showToast(`🍪 ${label}: «${name}» es una galleta: no puede usar su habilidad y se queda con ${targetStarsNow} estrella(s).`);
    } else if (effect === "kamusari") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const kamusariTargetStars = targetingParam("targetStars", 1);
      const kamusariStarsNow = cardStars(entry, owner, result);
      if (kamusariStarsNow <= kamusariTargetStars) {
        showToast(`«${name}» ya está con ${kamusariStarsNow} estrella(s): elige otra carta.`);
        return;
      }
      const shanksItem = findSourceItem(pid, ui.targeting.sourceId || "727");
      if (!shanksItem) { showToast("Shanks ya no está en tu equipo."); return; }
      markUsedOnce(shanksItem.result, "kamusari");
      damageCardStars(entry, owner, result, kamusariStarsNow - kamusariTargetStars);
      logHistory({ type: "kamusari", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, targetStars: kamusariTargetStars });
      ui.targeting = null;
      showToast(`⚔️ ${label}: «${name}» se queda con ${kamusariTargetStars} estrella(s).`);
    } else if (effect === "bakugou-dice") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const bakugouItem = findSourceItem(pid, ui.targeting.sourceId || "88892", true);
      if (!bakugouItem) { showToast("Bakugou ya no está en tu equipo."); return; }
      const bakugouSides = Math.max(2, Math.floor(targetingParam("sides", 2)) || 2);
      const bakugouRoll = 1 + Math.floor(Math.random() * bakugouSides);
      damageCardStars(entry, owner, result, bakugouRoll);
      logHistory({ type: "bakugou-dice", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: bakugouRoll, sides: bakugouSides });
      ui.targeting = null;
      showToast(`💥 ${label}: 1d${bakugouSides} = ${bakugouRoll}. «${name}» pierde ${bakugouRoll} estrella(s).`);
    } else if (effect === "garou-hunt") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const garouLimit = targetingParam("starsLimit", 3);
      const garouStarsNow = cardStars(entry, owner, result);
      if (garouStarsNow > garouLimit) {
        showToast(`«${name}» tiene ${garouStarsNow} estrella(s): solo puedes eliminar a las de ${garouLimit}★ o menos.`);
        return;
      }
      const garouItem = findSourceItem(pid, ui.targeting.sourceId || "89277", true);
      if (!garouItem) { showToast("Garou ya no está en tu equipo."); return; }
      damageCardStars(entry, owner, result, 999);
      logHistory({ type: "garou-hunt", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: garouStarsNow, limit: garouLimit });
      ui.targeting = null;
      showToast(`💀 ${label}: «${name}» eliminada.`);
    } else if (effect === "psychic-destroy-weaker") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const kusuoItem = findSourceItem(pid, ui.targeting.sourceId || "90107");
      if (!kusuoItem) { showToast("Kusuo ya no está en tu equipo."); return; }
      const kusuoStars = cardStars(kusuoItem.opening, pid, kusuoItem.result);
      const kusuoTargetStars = cardStars(entry, owner, result);
      if (kusuoTargetStars >= kusuoStars) {
        showToast(`«${name}» tiene ${kusuoTargetStars}★: Kusuo solo destruye a quien tenga menos que él (${kusuoStars}★).`);
        return;
      }
      damageCardStars(entry, owner, result, 999, false, { entry: kusuoItem.opening, pid, result: kusuoItem.result });
      logHistory({ type: "psychic-destroy", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: kusuoTargetStars, limit: kusuoStars });
      ui.targeting = null;
      showToast(`💥 ${label}: «${name}» queda destruida.`);
    } else if (effect === "demon-hunt") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const akiItem = findSourceItem(pid, ui.targeting.sourceId || "137081");
      if (!akiItem) { showToast("Aki ya no está en tu equipo."); return; }
      const huntTargetStars = cardStars(entry, owner, result);
      damageCardStars(akiItem.opening, pid, akiItem.result, 1);
      damageCardStars(entry, owner, result, 2, false, { entry: akiItem.opening, pid, result: akiItem.result });
      logHistory({ type: "demon-hunt", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: huntTargetStars });
      ui.targeting = null;
      showToast(`😈 ${label}: Aki pierde 1★ y «${name}» recibe 2★ de daño.`);
    } else if (effect === "flame-alchemy") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const royItem = findSourceItem(pid, ui.targeting.sourceId || "68");
      if (!royItem) { showToast("Roy ya no está en tu equipo."); return; }
      const royDied = damageCardStars(entry, owner, result, 2, false, { entry: royItem.opening, pid, result: royItem.result });
      logHistory({ type: "flame-alchemy", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: 2, destroyed: Boolean(royDied) });
      if (!royDied) markBurned({ kind: "slot", owner, index, opening: entry, result }, owner, pid, label, index + 1);
      ui.targeting = null;
      showToast(royDied ? `🔥 ${label}: «${name}» pierde 2★ y queda destruida.` : `🔥 ${label}: «${name}» pierde 2★ y queda quemada (3 rondas).`);
    } else if (effect === "odokawa-discard") {
      const odokawaItem = findSourceItem(pid, ui.targeting.sourceId || "mal-191215", true);
      if (!odokawaItem) { showToast("Odokawa ya no está en tu equipo."); return; }
      if (String(entry.id) === String(ui.targeting.sourceId || "mal-191215")) { showToast("Elige otra carta aliada, no a Odokawa."); return; }
      if (!result || result.winner !== pid || result.destroyed || isMovedResult(result)) { showToast("Elige una carta aliada viva que ocupe hueco."); return; }
      const odokawaEuros = targetingParam("euros", 10);
      if (S.saldoBefore(ui.game, pid, ui.game.results.length) < odokawaEuros) { showToast(`Odokawa: necesitas ${odokawaEuros} € para hacer el viaje.`); return; }
      markUsedOnce(odokawaItem.result, "odokawa-discard");
      result.movedFrom = pid;
      result.slotFreed = true;
      moveCardResult(result, pid);
      odokawaItem.result.movedFrom = pid;
      odokawaItem.result.slotFreed = true;
      moveCardResult(odokawaItem.result, pid);
      damageCardStars(entry, pid, result, 999, true);
      damageCardStars(odokawaItem.opening, pid, odokawaItem.result, 999, true);
      ui.game.moneyBonus[pid] -= odokawaEuros;
      logHistory({ type: "odokawa-discard", pid, targetPid: pid, name, anime: entry.anime || "", round: index + 1, label, amount: odokawaEuros });
      ui.targeting = null;
      showToast(`🚕 ${label}: Odokawa y «${name}» van a tus invocaciones y se eliminan. Pagas ${odokawaEuros} €.`);
    } else if (effect === "final-flash") {
      if (isMarcoCard(entry)) {
        showToast(`«${name}» es Marco: nunca pierde estrellas.`);
        return;
      }
      const vegetaItem = findSourceItem(pid, ui.targeting.sourceId || "913");
      if (!vegetaItem) { showToast("Vegeta ya no está en tu equipo."); return; }
      markUsedOnce(vegetaItem.result, "final-flash");
      const ffTargetDmg = targetingParam("targetDamage", 2);
      const ffSplashDmg = targetingParam("splashDamage", 1);
      const ffMainDied = damageCardStars(entry, owner, result, ffTargetDmg);
      let ffSplashHits = 0; let ffDestroyed = ffMainDied ? 1 : 0; let ffShieldSaved = 0;
      S.itemsFor(ui.game, owner).slice().forEach(({ opening: splashOpening, result: splashResult }) => {
        if (String(splashOpening.id) === String(entry.id)) return;
        if (splashResult.destroyed || isUntargetable(splashOpening, splashResult)) return;
        if (isMarcoCard(splashOpening)) return; // Marco nunca pierde estrellas
        const hadAbsorbSplash = absorbsDirected(owner, splashOpening, splashResult);
        if (damageCardStars(splashOpening, owner, splashResult, ffSplashDmg)) { ffDestroyed += 1; ffSplashHits += 1; }
        else if (hadAbsorbSplash) ffShieldSaved += 1;
        else ffSplashHits += 1;
      });
      (ui.invoked[owner] || []).slice().forEach((entryInv) => {
        if (entryInv.destroyed) return;
        if (isImmortal(entryInv) || isUntargetable(entryInv)) return; // la inmortalidad nunca se destruye
        if (isMarcoCard(entryInv)) return; // Marco nunca pierde estrellas
        const idxSplash = (ui.invoked[owner] || []).indexOf(entryInv);
        if (idxSplash < 0) return;
        if (absorbInvokedHit(owner, idxSplash)) {
          ffShieldSaved += 1;
          return;
        }
        const pseudoSplash = { price: 0, unsold: false, invoked: true, bonusPoints: Number(entryInv.bonusPoints || 0), stars: Number.isInteger(entryInv.stars) ? entryInv.stars : undefined, starDelta: Number(entryInv.starDelta || 0) };
        const splashStarsNow = cardStars(entryInv, owner, pseudoSplash);
        ffSplashHits += 1;
        if (splashStarsNow - ffSplashDmg <= 0) { if (destroyInvokedAt(owner, idxSplash, splashStarsNow)) ffDestroyed += 1; }
        else {
          if (isSanjiCard(entryInv, pseudoSplash)) ui.invoked[owner][idxSplash] = { ...entryInv, starDelta: Number(entryInv.starDelta || 0) - ffSplashDmg };
          else ui.invoked[owner][idxSplash] = { ...entryInv, stars: (Number.isInteger(pseudoSplash.stars) ? pseudoSplash.stars : winStarsValue(entryInv, owner, pseudoSplash)) - ffSplashDmg };
          delete ui.invoked[owner][idxSplash].hp;
        }
      });
      logHistory({ type: "final-flash", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: ffSplashDmg, targetAmount: ffTargetDmg, count: ffSplashHits, destroyed: ffDestroyed });
      ui.targeting = null;
      showToast(`💥 ${label}: «${name}» pierde ${ffTargetDmg} estrella(s)${ffSplashHits ? ` y ${ffSplashHits} carta(s) más del rival pierde(n) ${ffSplashDmg}` : ""}${ffDestroyed ? ` (${ffDestroyed} destruida(s))` : ""}${ffShieldSaved ? ` y ${ffShieldSaved} se salva por su escudo` : ""}.`);
    } else if (effect === "marco-heal") {
      const healIdx = characterIndexById.get(String(entry.id));
      if (healIdx === undefined) return;
      const healBase = baseStarsForIndex(healIdx);
      const healStarsNow = cardStars(entry, owner, result);
      if (healStarsNow >= healBase) {
        showToast(`«${name}» ya está en sus ${healBase} estrella(s) base: elige otra carta.`);
        return;
      }
      addCardStars(entry, owner, result, healBase - healStarsNow);
      logHistory({ type: "marco-heal", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: healBase - healStarsNow });
      ui.targeting = null;
      showToast(`🩺 ${label}: «${name}» se cura y vuelve a ${healBase} estrella(s).`);
    } else if (effect === "death-note") {
      if (ui.protectedIds[owner].includes(String(entry.id)) || result.protected) {
        showToast(`«${name}» está protegida y no se puede eliminar.`);
        return;
      }
      clearWonResult(result);
      logHistory({ type: "death-note", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`💀 ${label}: «${name}» queda eliminada.`);
    } else if (effect === "pochita-bite") {
      const pochitaItemR = findSourceItem(pid, ui.targeting.sourceId || "170266");
      if (pochitaItemR) markUsedOnce(pochitaItemR.result, "pochita-bite");
      const biteDied = damageCardStars(entry, owner, result, targetingParam("damage", 1));
      logHistory({ type: "pochita-bite", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label, amount: targetingParam("damage", 1), destroyed: biteDied });
      ui.targeting = null;
      showToast(biteDied ? `🦷 ${label}: «${name}» se queda sin estrellas… ¡eliminada!` : `🦷 ${label}: «${name}» pierde ${targetingParam("damage", 1)} estrella(s).`);
    } else if (effect === "copy-ability") {
      const sourceAbility = abilityFor(entry);
      const kakashiItem = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.kakashi);
      if (!sourceAbility || !kakashiItem) {
        showToast("Kakashi ya no puede copiar esa habilidad.");
        return;
      }
      if (!MANUAL_EFFECTS.has(sourceAbility.effect)) {
        showToast("Solo se pueden copiar habilidades activables (⚡), no pasivas.");
        return;
      }
      awardManualAbility(pid, entry, index, result);
      showToast(`📋 ${label}: copias «${sourceAbility.label}» de ${name} para usarla cuando quieras.`);
      logHistory({ type: "copy-ability", pid, targetPid: result.winner, name, anime: entry.anime || "", round: index + 1, label, copiedLabel: sourceAbility.label });
      ui.targeting = null;
    } else if (effect === "move-up-to-3-stars") {
      const fromPid = result.winner;
      result.movedFrom = fromPid;
      result.slotFreed = true;
      recordSlotLoss(fromPid, 1 - fromPid, entry, index + 1, label);
      moveCardResult(result, 1 - fromPid);
      logHistory({ type: "move-card", pid, targetPid: fromPid, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🌀 ${label}: «${name}» se mueve al otro equipo.`);
    } else if (effect === "switch-team-enemy") {
      const switchMaxStars = targetingParam("maxStars", 2);
      const switchStarsNow = cardStars(entry, owner, result);
      if (switchStarsNow > switchMaxStars) {
        showToast(`«${name}» tiene ${switchStarsNow}★: solo puedes cambiar cartas de ${switchMaxStars}★ o menos.`);
        return;
      }
      result.movedFrom = owner;
      result.slotFreed = true;
      recordSlotLoss(owner, pid, entry, index + 1, label);
      moveCardResult(result, pid);
      logHistory({ type: "switch-team-enemy", pid, targetPid: owner, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`🌀 ${label}: «${name}» cambia a tu equipo.`);
    } else if (effect === "protect-choice") {
      if (!ui.protectedIds[pid].includes(String(entry.id))) ui.protectedIds[pid].push(String(entry.id));
      logHistory({ type: "protect", pid, name, anime: entry.anime || "", round: index + 1, label });
      ui.targeting = null;
      showToast(`«${name}» queda protegida.`);
    } else if (effect === "protect-buff") {
      if (String(entry.id) === String(ui.targeting.sourceId || "319")) { showToast("Rukia no puede protegerse a sí misma."); return; }
      if (!ui.protectedIds[pid].includes(String(entry.id))) ui.protectedIds[pid].push(String(entry.id));
      const buffStars = targetingParam("stars", 1);
      addCardStars(entry, pid, result, buffStars);
      logHistory({ type: "protect-buff", pid, targetPid: pid, name, anime: entry.anime || "", round: index + 1, label, amount: buffStars });
      ui.targeting = null;
      showToast(`«${name}» queda protegida y gana ${buffStars} estrella(s).`);
    } else {
      return;
    }
    renderHistory();
    if (!refreshAfterAbility()) {
      updateChrome();
      saveGame();
    }
  }

  function historyLogText(entry) {
    const who = entry.pid !== undefined && ui.game ? playerName(entry.pid) : "";
    const targetWho = entry.targetPid !== undefined && ui.game ? playerName(entry.targetPid) : "";
    switch (entry.type) {
      case "buy":
        return `Ronda ${entry.round} · ${who} compró ${entry.name}${entry.anime ? ` (${entry.anime})` : ""} por ${entry.free ? "0 € ∞ (dinero infinito)" : money(entry.price)}`;
      case "ability":
        return `Ronda ${entry.round} · ${who} gana la habilidad «${entry.label}» con ${entry.name}`;
      case "ability-auto":
        return `Ronda ${entry.round} · ${who} activa «${entry.label}» con ${entry.name}`;
      case "ability-use":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»`;
      case "ability-ready":
        return `Ronda ${entry.round} · ${who} guarda «${entry.label}» de ${entry.name} para usarla cuando quiera`;
      case "law-swap":
        return `Ronda ${entry.round} · ${who} intercambia a ${entry.name} por ${entry.secondName ?? ""} de ${targetWho}`;
      case "pitou":
        return `Ronda ${entry.round} · ${who} se descarta por el rey y elimina a ${entry.name} de ${targetWho}`;
      case "extend":
        return `Ronda ${entry.round} · ${who} amplía la subasta con «${entry.label}» (+${entry.amount ?? 1} hueco(s) para cada jugador)`;
      case "negate":
        return `Ronda ${entry.round} · Oscuridad de ${targetWho || who} anula «${entry.label}» de ${entry.name}`;
      case "steal-star":
        return entry.amount
          ? `Ronda ${entry.round} · ${who} quita ${Math.abs(entry.amount)} punto(s) a la mejor carta del rival con «${entry.label}» (${entry.name})`
          : `Ronda ${entry.round} · ${who} roba 1★ con «${entry.label}» (${entry.name})`;
      case "swap":
        return `Ronda ${entry.round} · ${who} intercambia (mismo anime): ${entry.name}`;
      case "transform":
        return `Ronda ${entry.round} · ${who} transforma: ${entry.name}`;
      case "makima":
        return `Ronda ${entry.round} · ${who} roba con «${entry.label}»: ${entry.name}`;
      case "invoke":
        return `Ronda ${entry.round} · ${who} invoca a ${entry.name}${entry.anime ? ` (${entry.anime})` : ""}`;
      case "quint-invoked":
        return `Ronda ${entry.round} · ${who} recibe a ${entry.name} en sus invocaciones (2★ base, sin hueco)`;
      case "invoked-join":
        return `Ronda ${entry.round} · ${who} recibe a ${entry.name} en sus invocaciones (sin hueco)`;
      case "shield-ally":
        return `Ronda ${entry.round} · ${who} da un escudo a ${entry.name} con «${entry.label}»`;
      case "panda-invoked":
        return `Ronda ${entry.round} · ${who} recibe a ${entry.name} en sus invocaciones (sin hueco)`;
      case "quint-win":
        return `Ronda ${entry.round} · ${who} reúne a las cinco quintillizas y gana la partida`;
      case "zerotwo-coin": {
        const killText = entry.name ? `, elimina a ${entry.name} de ${targetWho}` : "";
        const bonusText = entry.bonus ? ` y Hiro le da +${entry.bonus}★` : "";
        return `Ronda ${entry.round} · ${who} con «${entry.label}» elimina una carta al azar${killText}${bonusText}`;
      }
      case "ichigo-drain":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: el rival pierde ${entry.amount ?? 1} de maná`;
      case "discard":
        return `Ronda ${entry.round} · ${who} descartó a ${entry.name} y recuperó lo pagado`;
      case "income-end":
        return `Ronda ${entry.round} · ${who} gana ${entry.amount ?? 1} € con «${entry.label}» (${entry.name}) al acabar la puja`;
      case "senku-mana":
        return `Ronda ${entry.round} · ${who} genera ${entry.amount ?? 1} maná (actual y máximo) con «${entry.label}» (${entry.name}) pero gasta ${entry.cost ?? 1} € al acabar la puja`;
      case "rent-steal":
        return `Ronda ${entry.round} · ${who} roba ${entry.amount ?? 1} € a ${targetWho} con «${entry.label}» (${entry.name}) al acabar la puja`;
      case "ally-buff":
        return `Ronda ${entry.round} · ${who} da +${entry.amount ?? 2}★ a ${entry.name} con «${entry.label}»`;
      case "protect-random":
        return `Ronda ${entry.round} · ${who} protege a ${entry.name} al azar con «${entry.label}»`;
      case "sasuke-switch":
        return `Ronda ${entry.round} · ${who} cambia a ${entry.name} al equipo rival con «${entry.label}»`;
      case "equalize":
        return `Ronda ${entry.round} · ${who} copia las estrellas de ${entry.name} con «${entry.label}»: ahora vale ${entry.to}★`;
      case "dice":
        return `Ronda ${entry.round} · ${who} tiró ${entry.dice > 1 ? `${entry.dice}d${entry.sides ?? 6}` : `un 1d${entry.sides ?? 6}`} con «${entry.label}» (${entry.name}): ¡${entry.roll}!`;
      case "dice-stars":
        return `Ronda ${entry.round} · ${who} tiró un 1d${entry.sides ?? 6} con «${entry.label}» (${entry.name}): ¡+${entry.roll ?? "?"}★${entry.shield ? " y escudo" : ""}!`;
      case "izuku-coin":
        return entry.heads ? `Ronda ${entry.round} · ${who} tira la moneda con «${entry.label}» (${entry.name}): ¡cara, +1★!` : `Ronda ${entry.round} · ${who} tira la moneda con «${entry.label}» (${entry.name}): cruz, sin suerte`;
      case "refund-cost":
        return `Ronda ${entry.round} · ${who} recupera ${money(entry.amount ?? 0)} al comprar a ${entry.name} con «${entry.label}»`;
      case "todoroki-coin":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con ${entry.name}: ${entry.heads ? `cara, +${entry.amount ?? 2}★` : `cruz, +${entry.amount ?? 1} de maná máximo`}`;
      case "refund-next":
        return `Ronda ${entry.round} · ${who} activa «${entry.label}» con ${entry.name}: la siguiente compra devuelve el ${entry.amount ?? 50} %`;
      case "nobara-sting":
        return `Ronda ${entry.round} · ${who} inflige ${entry.amount ?? 2} de daño con «${entry.label}» a ${entry.name} de ${targetWho}`;
      case "kazuma":
        return `Ronda ${entry.round} · ${who} gana 1 € de Kazuma al empezar la puja`;
      case "chika":
        return `Ronda ${entry.round} · ${who} gana +${entry.amount ?? 1} punto(s) con Chika (${entry.name})`;
      case "reroll":
        return `Ronda ${entry.round} · ${who} usa «${entry.label || "Velocidad del rayo"}» y cambia la carta: ${entry.name}`;
      case "mai-expand":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con ${entry.name}: +${entry.amount ?? 1} hueco(s) de equipo`;
      case "hisoka":
        return `Ronda ${entry.round} · ${who} envía a ${entry.name} de ${targetWho} a sus invocaciones con «${entry.label}»`;
      case "karma-sting":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y hace ${entry.amount ?? 1} de daño a ${entry.name} de ${targetWho}${entry.destroyed ? ": eliminada" : ""}`;
      case "usopp-send":
        return `Ronda ${entry.round} · ${who} regala a ${entry.name} a ${targetWho} con «${entry.label}»`;
      case "akame-kill":
        return `Ronda ${entry.round} · ${who} elimina a ${entry.name} de ${targetWho} con «${entry.label}» (solo valía ${entry.amount ?? 1} punto(s))`;
      case "copy-ability":
        return `Ronda ${entry.round} · ${who} copia «${entry.copiedLabel || ""}» de ${entry.name} con «${entry.label}»`;
      case "move-card":
        return `Ronda ${entry.round} · ${who} mueve a ${entry.name} al equipo de ${targetWho} con «${entry.label}»`;
      case "switch-team-enemy":
        return `Ronda ${entry.round} · ${who} cambia a ${entry.name} de ${targetWho} a su equipo con «${entry.label}»`;
      case "coin-steal-stars":
        return entry.heads
          ? `Ronda ${entry.round} · ${who} lanza la moneda con «${entry.label}» (${entry.name}): cara, roba ${money(entry.amount ?? 0)} a ${targetWho}`
          : `Ronda ${entry.round} · ${who} lanza la moneda con «${entry.label}» (${entry.name}): cruz, gana +${entry.amount ?? 0}★`;
      case "newgate-quake":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.count ?? 0} carta(s) enemiga(s) al azar pierden ${entry.amount ?? 3}★${entry.destroyed ? ` (${entry.destroyed} destruida(s))` : ""}`;
      case "shield-burst":
        return `Ronda ${entry.round} · «${entry.name}» pierde el escudo e inflige ${entry.amount ?? 4}★ a ${entry.secondName || "una carta enemiga"} con «${entry.label}»`;
      case "double-stars":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con ${entry.name}: ${entry.amount ?? "?"}★ ×${entry.mult ?? 2}`;
      case "dice-stars":
        return `Ronda ${entry.round} · ${who} hace perder ${entry.amount ?? 1} estrellas a ${entry.name} de ${targetWho} con «${entry.label}»`;
      case "divide":
        return `Ronda ${entry.round} · ${who} divide las estrellas de ${entry.name} de ${targetWho} con «${entry.label}»: ${entry.from}★ → ${entry.to}★`;
      case "purge":
        return `Ronda ${entry.round} · ${who} destruye con «${entry.label}» las cartas invocadas/robadas del rival (${entry.count}): ${entry.names}`;
      case "death-note":
        return `Ronda ${entry.round} · ${who} elimina a ${entry.name} de ${targetWho} con «${entry.label}»`;
      case "pochita-bite":
        return `Ronda ${entry.round} · ${who} muerde con «${entry.label}» a ${entry.name} de ${targetWho}${entry.destroyed ? ": eliminada" : `: −${entry.amount ?? 1}★`}`;
      case "transform-five":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y se transforma: ${entry.name}`;
      case "saitama-punch":
        return `Ronda ${entry.round} · ${who} elimina con «${entry.label}» a ${entry.name} de ${targetWho}, su carta más fuerte`;
      case "koro-teach":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con Koro-sensei y multiplica las estrellas x${entry.mult ?? 2} de: ${entry.name}`;
      case "askeladd-double":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con Askeladd y multiplica las estrellas x${entry.mult ?? 2} de: ${entry.name} (pagando ${entry.euros ?? 5} €)`;
      case "kuroko-discount":
        return `Ronda ${entry.round} · ${who} abarata con «${entry.label}» la habilidad de ${entry.name}: de ${entry.from}◆ a ${entry.to}◆ el resto de la partida`;
      case "netero-sacrifice":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y se elimina con ${entry.name} de ${targetWho} (${entry.from}★ contra ${entry.amount}★)`;
      case "rem-silence":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» e inutiliza la habilidad de ${entry.name} de ${targetWho} el resto de la partida`;
      case "dazai-sacrifice":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y se elimina con ${entry.name} de ${targetWho} (${entry.amount ?? "?"}★)`;
      case "hancock-stone":
        return `Ronda ${entry.round} · ${who} petrifica a ${entry.name} de ${targetWho} con «${entry.label}»: queda a ${entry.to ?? 1} estrella(s) y no puede usar su habilidad`;
      case "steal-mana":
        return `Ronda ${entry.round} · ${who} roba ${entry.amount ?? 0} de maná a ${targetWho} con «${entry.label}»`;
      case "silence":
        return `Ronda ${entry.round} · ${who} silencia a ${targetWho} con «${entry.label}»: sin habilidades de maná hasta que acabe su próximo turno`;
      case "social-pressure":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${targetWho} pierde 1 hueco de equipo`;
      case "star-platinum":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: silencia a ${targetWho} y su próxima compra pierde 1★`;
      case "star-penalty":
        return `Ronda ${entry.round} · ${who}: ${entry.name} entra con ${entry.amount ?? 1} estrella(s) menos por Star Platinum`;
      case "anti-magic":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: las manuales de ${targetWho} cuestan +1 maná`;
      case "magic-donut":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: paga 5 € y tira 1d${entry.sides ?? 2} = ${entry.amount ?? "?"} (${entry.amount === 1 ? "+1 maná máximo y actual" : "+1★"})`;
      case "cavalry-charge":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.allyName ?? ""} y ${entry.name} de ${targetWho} quedan destruidos`;
      case "bankai":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» (${entry.name}, uso ${entry.uses}): +${entry.amount ?? 1}★`;
      case "crush-below":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y destruye ${entry.count} carta(s) del rival (límite ${entry.limit ?? "?"}★)`;
      case "psychic-destroy":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: destruida (${entry.amount ?? "?"}★ < ${entry.limit ?? "?"}★)`;
      case "demon-hunt":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: Aki pierde 1★ y ${entry.name} de ${targetWho} recibe 2★ de daño (tenía ${entry.amount ?? "?"}★)`;
      case "flame-alchemy":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: −2★ y queda quemada${entry.destroyed ? " (destruida)" : ""}`;
      case "hakai":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: ${entry.destroyed ? "eliminada" : "resiste"}`;
      case "karasuma-drill":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: +${entry.amount ?? 1} estrella(s) a todo su equipo (${entry.count ?? 0} cartas)`;
      case "yumeko-roll":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: tira 1d${entry.sides ?? 20} y sale ${entry.amount ?? "?"}${entry.won ? ` ¡${entry.needed ?? 13}! Gana ${entry.stars ?? 10} estrellas y un escudo.` : ""}`;
      case "irina-steal":
        return `Ronda ${entry.round} · ${who} roba con «${entry.label}» ${entry.amount ?? 1} de maná máximo a ${targetWho}`;
      case "galaxy-impact":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: todas las cartas vivas de ${targetWho} pierden ${entry.amount ?? 3} estrella(s)`;
      case "kamusari":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: queda con ${entry.targetStars ?? 1} estrella(s)`;
      case "garou-hunt":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: eliminada (${entry.amount ?? "?"}★, límite ${entry.limit ?? 3}★)`;
      case "bakugou-dice":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: 1d${entry.sides ?? 2} = ${entry.amount ?? "?"} de daño`;
      case "titan-form":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» con ${entry.name}: ${entry.amount ?? "?"}★ ×${entry.mult ?? 3}`;
      case "odokawa-discard":
        return `Ronda ${entry.round} · ${who} paga ${entry.amount ?? 10} € con «${entry.label}» y ${entry.name} y Odokawa van a sus invocaciones y se eliminan (sin ocupar hueco)`;
      case "final-flash":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: pierde ${entry.targetAmount ?? 2} estrella(s) y ${entry.count ?? 0} carta(s) más del rival pierden ${entry.amount ?? 1}`;
      case "marco-heal":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» y cura a ${entry.name} (+${entry.amount ?? 0}★)`;
      case "retumbar":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.count} carta(s) del rival pierden ${entry.amount ?? 1} estrella(s)`;
      case "geass-transfer":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.allyName} gana ${entry.gain ?? 1}★ y ${entry.name} de ${targetWho} pierde ${entry.amount ?? 1}★`;
      case "slot-loss":
        return `Ronda ${entry.round} · ${who} pierde ${entry.amount ?? 1} hueco(s) de equipo: ${targetWho} se lleva a ${entry.name} con «${entry.label}»`;
      case "planet-destroyed":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» (${entry.name}): ¡el planeta queda destruido! Cada ronda se perderá un hueco de equipo al azar`;
      case "planet-slot":
        return `Ronda ${entry.round} · el planeta destruido le quita ${entry.amount ?? 1} hueco(s) de equipo a ${who}`;
      case "rival-damage":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: ${entry.destroyed ? "destruida" : `recibe ${entry.amount ?? 2}★ de daño`}`;
      case "one-star-purge":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho} (1★)${entry.destroyed ? ": eliminada" : ": el golpe es absorbido"}`;
      case "stars-shield":
        return `Ronda ${entry.round} · ${who} gana +${entry.amount ?? 0}★${entry.shield ? " y un escudo" : ""} con «${entry.label}» (${entry.name})`;
      case "satan-gold":
        return `Ronda ${entry.round} · ${who} gana ${entry.amount ?? 10} € con «${entry.label}» (${entry.name}) al comprarlo`;
      case "cookie-restore":
        return `Ronda ${entry.round} · al morir Majin Buu, ${entry.name} de ${targetWho} deja de ser galleta y recupera sus estrellas`;
      case "buu-cookie":
        return `Ronda ${entry.round} · ${who} convierte en galleta a ${entry.name} de ${targetWho} con «${entry.label}»: sin usar su habilidad y queda con ${entry.targetStars ?? 1} estrella(s) (Buu pierde ${entry.amount ?? 1}★)`;
      case "steal-3":
        return `Ronda ${entry.round} · ${who} roba ${entry.amount ?? 0} estrella(s) a ${entry.name} de ${targetWho} con «${entry.label}»`;
      case "unprotect":
        return `Ronda ${entry.round} · ${who} desprotege a ${entry.name} de ${targetWho} con «${entry.label}»`;
      case "protected-shield":
        return `Ronda ${entry.round} · la protección de ${entry.name} absorbe el golpe${entry.amount ? `: gana ${entry.amount}★` : ""}`;
      case "guts-shield":
        return `Ronda ${entry.round} · el escudo de ${entry.name} se rompe: gana ${entry.amount ?? 2}★`;
      case "shanks-shield":
        return `Ronda ${entry.round} · el escudo de ${entry.name} se rompe y absorbe el daño`;
      case "team-plus":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» (${entry.name}): todo su equipo gana ${entry.amount ?? 1}★`;
      case "puck-regen":
        return `Ronda ${entry.round} · ${who} recupera ${entry.amount ?? 1} de maná con «Puck» (${entry.name}) al empezar su turno`;
      case "sukuna-purge":
        return `Ronda ${entry.round} · Sukuna destruye ${entry.count} invocación(es) al entrar`;
      case "mana-max":
        return `Ronda ${entry.round} · ${who} aumenta su maná máximo en ${entry.amount ?? 1} con «${entry.label}» (${entry.name})`;
      case "renji-roar":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.name} de ${targetWho} ${entry.destroyed ? "se queda sin estrellas y es eliminada" : `pierde ${entry.amount ?? 1} estrella(s)`} y Renji gana ${entry.gain ?? 1}★`;
      case "jinwoo-point":
        return `Ronda ${entry.round} · ${who} gana ${entry.amount ?? 1} punto(s) con «${entry.label}» (${entry.name}) al acabar la puja`;
      case "jinwoo-shield":
        return `Ronda ${entry.round} · ${who} consigue un escudo con «${entry.label}» (${entry.name}) al llegar a 5★`;
      case "exodia-pair":
        return `Ronda ${entry.round} · ${who} activa «${entry.label}» con ${entry.anime} en pareja: Yami Yuugi gana ${entry.amount ?? 10}★`;
      case "mana-regen":
        return `Ronda ${entry.round} · ${who} recupera ${entry.amount ?? 1} de maná con «${entry.label}» (${entry.name}) al comprarla`;
      case "wiz-invoke":
        return `Ronda ${entry.round} · ${who} invoca a ${entry.name} con «${entry.label}» pagando ${entry.amount ?? 5} €`;
      case "split-money":
        return `Ronda ${entry.round} · ${who} divide el dinero con «${entry.label}»: ${entry.amount0} € / ${entry.amount1} €`;
      case "miyuki-summon":
        return `Ronda ${entry.round} · ${who} invoca a ${entry.name} en el equipo de ${targetWho} con «${entry.label}»`;
      case "komugi-summon":
        return `Ronda ${entry.round} · ${who} invoca a Meruem con «${entry.label}»: será la siguiente carta`;
      case "poison":
        return `Ronda ${entry.round} · ${who} envenena a ${entry.name} de ${targetWho}: −${entry.amount ?? 1} ★`;
      case "taunt":
        return `Ronda ${entry.round} · ${who} provoca con «${entry.label}» (${entry.name}): 😡 las habilidades enemigas de un solo objetivo deben elegirla`;
      case "poisoned":
        return `Ronda ${entry.round} · ${who} envenena a ${entry.name} de ${targetWho} con «${entry.label}»: ☠ −1★ al final de cada ronda (mínimo 1★)`;
      case "poison-tick":
        return `Ronda ${entry.round} · ☠ ${entry.name} de ${who} pierde ${entry.amount ?? 1}★ por veneno`;
      case "poison-end":
        return `Ronda ${entry.round} · el veneno de ${entry.name} de ${who} termina al llegar a 1★`;
      case "poison-cured":
        return `Ronda ${entry.round} · 🩺 Chopper cura el veneno de ${entry.name} de ${targetWho}`;
      case "burned":
        return `Ronda ${entry.round} · ${who} quema a ${entry.name} de ${targetWho} con «${entry.label}»: 🔥 −1★ al final de cada ronda durante 3 rondas`;
      case "burn-tick":
        if (entry.destroyed) return `Ronda ${entry.round} · 🔥 ${entry.name} de ${who} queda calcinada y destruida por la quemadura`;
        return `Ronda ${entry.round} · 🔥 ${entry.name} de ${who} pierde ${entry.amount ?? 1}★ por quemadura (quedan ${entry.count ?? 0} ronda(s))`;
      case "poison-strike":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: −1★ y ${entry.destroyed ? "destruida" : "envenenada"}`;
      case "fire-strike":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}» sobre ${entry.name} de ${targetWho}: −1★ y ${entry.destroyed ? "destruida" : "quemada"}`;
      case "clean-one-destroyed":
        return `Ronda ${entry.round} · ${who} limpia a ${entry.name} (eliminada): sale del tablero y libera su hueco`;
      case "clean-destroyed":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: ${entry.amount ?? 0} carta(s) eliminada(s) salen del tablero`;
      case "darkness":
        return `Ronda ${entry.round} · ${who} protege a todo su equipo con «${entry.label}» y se elimina`;
      case "reze-coin":
        return `Ronda ${entry.round} · ${who} lanzó la moneda con «${entry.label}»: ¡${entry.coin}!`;
      case "yor":
        return `Ronda ${entry.round} · ${who} paga ${entry.amount ?? 5} € y elimina a ${entry.name} de ${targetWho}`;
      case "revive":
        return `Ronda ${entry.round} · ${who} revive a ${entry.name}`;
      case "alluka":
        return `Ronda ${entry.round} · ${who} usa «${entry.label}»: revive a ${entry.name} y muere ${entry.sacrificeName}`;
      case "money-per-rival":
        return `Ronda ${entry.round} · ${who} gana ${entry.amount} € con «${entry.label}» (${entry.name})`;
      case "steal-5":
        return `Ronda ${entry.round} · ${who} roba ${entry.amount} € a ${targetWho} con «${entry.label}»`;
      case "explosion":
        return `Ronda ${entry.round} · ¡Explosión! ${who} borró a ${entry.name} de ${targetWho}`;
      case "coin":
        return `Ronda ${entry.round} · ${who} lanzó la moneda con ${entry.name}: ¡${entry.coin}!`;
      case "coin-delete":
        return `Ronda ${entry.round} · ${who} eliminó a ${entry.name} de ${targetWho} (moneda: ${entry.coin})`;
      case "delete":
        return `Ronda ${entry.round} · ${who} borró ${entry.name} de ${targetWho}`;
      case "steal":
        return `Ronda ${entry.round} · ${who} robó ${entry.name} a ${targetWho}`;
      case "protect":
        return `Ronda ${entry.round} · ${who} protegió ${entry.name}`;
      case "protect-buff":
        return `Ronda ${entry.round} · ${who} protegió ${entry.name} y le dio +${entry.amount ?? 1}★ con «${entry.label}»`;
      case "unsold":
        return `Ronda ${entry.round} · Sin vender: ${entry.name}`;
      case "change":
        return `Ronda ${entry.round} · Resultado cambiado (vuelve a estar en juego)`;
      default:
        return "";
    }
  }

  function renderHistoryLog(target) {
    target.replaceChildren();
    ui.historyLog.forEach((entry) => {
      const text = historyLogText(entry);
      if (!text) return;
      const item = document.createElement("li");
      item.textContent = text;
      target.append(item);
    });
  }

  function renderHistory() {
    if (!ui.game) return;
    const owner = targetOwnerPid();
    els.historyTargetHint.hidden = !ui.targeting;
    const geassPhase = ui.targeting && ui.targeting.effect === "geass-transfer" ? (ui.targeting.phase === "enemy" ? "take" : "give") : null;
    if (els.historyTargetHint && els.historyTargetHint.classList) {
      els.historyTargetHint.classList.toggle("is-give", geassPhase === "give");
      els.historyTargetHint.classList.toggle("is-take", geassPhase === "take");
    }
    if (ui.targeting) {
      const prefix = geassPhase === "give" ? "🟢 Das estrellas: " : geassPhase === "take" ? "🔴 Quitas estrellas: " : "";
      els.historyTargetText.textContent = `${prefix}Elige una carta de ${playerName(owner)} para «${ui.targeting.label}»${ui.targeting.desc ? `: ${ui.targeting.desc}` : ""}`;
    }
    const koroStarsRender = ui.targeting && ui.targeting.effect === "koro-teach" && ui.game
      ? (() => { const src = S.itemsFor(ui.game, ui.targeting.pid).find(({ opening }) => String(opening.id) === String(ui.targeting.sourceId || "65643")); return src ? cardStars(src.opening, ui.targeting.pid, src.result) : null; })()
      : null;
    const askeladdStarsRender = ui.targeting && ui.targeting.effect === "askeladd-double" && ui.game
      ? (() => { const src = S.itemsFor(ui.game, ui.targeting.pid).find(({ opening }) => String(opening.id) === String(ui.targeting.sourceId || "13020")); return src ? cardStars(src.opening, ui.targeting.pid, src.result) : null; })()
      : null;
    const neteroStarsRender = ui.targeting && ui.targeting.effect === "netero-sacrifice" && ui.game
      ? (() => { const src = S.itemsFor(ui.game, ui.targeting.pid).find(({ opening }) => String(opening.id) === String(ui.targeting.sourceId || "mal-14489")); return src ? cardStars(src.opening, ui.targeting.pid, src.result) : null; })()
      : null;
    const kusuoStarsRender = ui.targeting && ui.targeting.effect === "psychic-destroy-weaker" && ui.game
      ? (() => { const src = S.itemsFor(ui.game, ui.targeting.pid).find(({ opening }) => String(opening.id) === String(ui.targeting.sourceId || "90107")); return src ? cardStars(src.opening, ui.targeting.pid, src.result) : null; })()
      : null;

    [0, 1].forEach((pid) => {
      els.historyNames[pid].textContent = playerName(pid);
      const container = els.historyItems[pid];
      container.replaceChildren();
      const won = collectionEntries(pid);
      const byIndex = (a, b) => a.index - b.index;
      const items = won.filter((entry) => entry.index >= 0 && !isMovedResult(entry.result))
        .concat(destroyedEntries(pid)).sort(byIndex)
        .concat(won.filter((entry) => entry.index >= 0 && isMovedResult(entry.result)).sort(byIndex))
        .concat(won.filter((entry) => entry.index < 0));
      if (!items.length) {
        const empty = document.createElement("div");
        empty.className = "history-empty";
        empty.textContent = "Sin cartas todavía.";
        container.append(empty);
        return;
      }
      items.forEach(({ opening, result, index }) => {
        const card = document.createElement("div");
        card.className = "history-card";
        if (result.stolenMakima) card.classList.add("is-stolen");
        if (isMovedResult(result)) card.classList.add("is-moved");
        if (result.destroyed) card.classList.add("is-destroyed");
        if (result.shield) card.classList.add("is-shielded");
        card.dataset.index = String(index);
        card.dataset.owner = String(pid);
        if (result.invoked) {
          const invokedIndex = (ui.invoked[pid] || []).indexOf(opening);
          if (invokedIndex >= 0) card.dataset.invokedIndex = String(invokedIndex);
        }
        const isProtected = ui.protectedIds[pid].includes(String(opening.id));
        const charIndex = characterIndexById.get(String(opening.id));
        const pitouBlocked = ui.targeting && ui.targeting.effect === "discard-delete-rival"
          && (isProtected || charIndex === undefined || baseStarsForIndex(charIndex) > targetingParam("maxStars", 4));
        const swapBlocked = ui.targeting && ui.targeting.effect === "swap-one-anime" && String(opening.id) === "11";
        const koroBlocked = ui.targeting && ui.targeting.effect === "koro-teach"
          && (koroStarsRender === null || String(opening.id) === String(ui.targeting.sourceId || "65643") || (ui.targeting.picks || []).includes(index) || cardStars(opening, pid, result) >= koroStarsRender);
        const askeladdBlocked = ui.targeting && ui.targeting.effect === "askeladd-double"
          && (askeladdStarsRender === null || String(opening.id) === String(ui.targeting.sourceId || "13020") || isMovedResult(result) || cardStars(opening, pid, result) >= askeladdStarsRender);
        const kurokoBlocked = ui.targeting && ui.targeting.effect === "kuroko-discount"
          && (String(opening.id) === String(ui.targeting.sourceId || "mal-18769") || isMovedResult(result) || result.kurokoDiscount || !abilityFor(opening) || !MANUAL_EFFECTS.has(abilityFor(opening).effect) || abilityManaCost(pid, opening.id, abilityFor(opening).effect, abilityFor(opening).params, abilityFor(opening).mana) < 2);
        const neteroBlocked = ui.targeting && ui.targeting.effect === "netero-sacrifice"
          && (neteroStarsRender === null || String(opening.id) === String(ui.targeting.sourceId || "mal-14489") || isMovedResult(result) || cardStars(opening, pid, result) <= neteroStarsRender);
        const hancockBlocked = ui.targeting && ui.targeting.effect === "hancock-stone"
          && (String(opening.id) === String(ui.targeting.sourceId || "16342") || opening.gender !== "Male" || isMovedResult(result) || result.hancockBlocked || cardStars(opening, pid, result) <= targetingParam("targetStars", 1));
        const remBlocked = ui.targeting && ui.targeting.effect === "rem-silence"
          && (String(opening.id) === String(ui.targeting.sourceId || "88575") || isMovedResult(result) || result.abilityDisabled || result.hancockBlocked || !abilityFor(opening) || !MANUAL_EFFECTS.has(abilityFor(opening).effect));
        const dazaiBlocked = ui.targeting && ui.targeting.effect === "dazai-sacrifice"
          && (String(opening.id) === String(ui.targeting.sourceId || "89198") || isMovedResult(result) || isProtected || result.protected);
        const odokawaBlocked = ui.targeting && ui.targeting.effect === "odokawa-discard"
          && (String(opening.id) === String(ui.targeting.sourceId || "mal-191215") || isMovedResult(result));
        const bakugouBlocked = ui.targeting && ui.targeting.effect === "bakugou-dice"
          && (isProtected || result.protected);
        const starTargetBlocked = ui.targeting && (ui.targeting.effect === "psychic-destroy-weaker" || ui.targeting.effect === "demon-hunt" || ui.targeting.effect === "flame-alchemy")
          && (isProtected || result.protected
            || (ui.targeting.effect === "psychic-destroy-weaker" && (kusuoStarsRender === null || cardStars(opening, pid, result) >= kusuoStarsRender)));
        const cavalryBlocked = ui.targeting && ui.targeting.effect === "cavalry-charge" && ui.targeting.phase === "enemy" && (isProtected || result.protected);
        const shieldAllyBlocked = ui.targeting && ui.targeting.effect === "shield-ally-choice"
          && (isMovedResult(result) || (ui.targeting.sourceIndex !== null && ui.targeting.sourceIndex !== undefined && index === ui.targeting.sourceIndex));
      const rukiaBlocked = ui.targeting && ui.targeting.effect === "protect-buff" && String(opening.id) === String(ui.targeting.sourceId || "319");
        const reviveTarget = ui.targeting && (ui.targeting.effect === "revive-own-destroyed" || ui.targeting.effect === "alluka-trade-revive") && result.destroyed && result.destroyedOwner === pid;
        const cleanTarget = ui.targeting && ui.targeting.effect === "clean-one-destroyed" && result.destroyed && result.destroyedOwner === pid;
        const invokedPos = result.invoked ? (ui.invoked[pid] || []).indexOf(opening) : -1;
        const tauntBlocked = (() => {
          if (!ui.targeting || owner !== 1 - ui.targeting.pid) return false;
          if (!tauntRestrictionActive(ui.targeting.pid, ui.targeting.effect)) return false;
          if (!(result && result.taunt)) return true;
          const legal = tauntLegalTaunters(ui.targeting.pid, ui.targeting.effect, ui.targeting.params || {}, ui.targeting.sourceId || TAUNT_SOURCE_FALLBACK[ui.targeting.effect] || "");
          if (index >= 0) return !legal.some((lt) => lt.kind === "slot" && lt.index === index);
          return invokedPos < 0 || !legal.some((lt) => lt.kind === "invoked" && lt.invokedIndex === invokedPos);
        })();
        const copyTarget = ui.targeting && ui.targeting.effect === "copy-ability" && !result.destroyed && abilityFor(opening) && String(opening.id) !== ID.kakashi && !isUntargetable(opening, result) && result.winner === 1 - ui.targeting.pid;
        const moveTarget = ui.targeting && ui.targeting.effect === "move-up-to-3-stars" && index >= 0 && !result.destroyed && !isUntargetable(opening, result)
          && characterIndexById.get(String(opening.id)) !== undefined && baseStarsForIndex(characterIndexById.get(String(opening.id))) <= targetingParam("maxStars", 3);
        const chrolloTarget = ui.targeting && ui.targeting.effect === "chrollo-copy" && !result.destroyed && result.winner === 1 - ui.targeting.pid && abilityFor(opening) && MANUAL_EFFECTS.has(abilityFor(opening).effect) && abilityFor(opening).effect !== "chrollo-copy" && !result.abilityDisabled && !result.hancockBlocked && !isUntargetable(opening, result);
        const lawTarget = ui.targeting && ui.targeting.effect === "law-swap" && !result.destroyed && !result.slotFreed && !result.stolenMakima && result.movedFrom === undefined;
        const switchEnemyBlocked = ui.targeting && ui.targeting.effect === "switch-team-enemy" && cardStars(opening, pid, result) > targetingParam("maxStars", 2);
        const targetable = lawTarget || chrolloTarget || copyTarget || moveTarget || (ui.targeting && owner === pid && !pitouBlocked && !swapBlocked && !koroBlocked && !askeladdBlocked && !kurokoBlocked && !neteroBlocked && !remBlocked && !dazaiBlocked && !odokawaBlocked && !bakugouBlocked && !hancockBlocked && !rukiaBlocked && !starTargetBlocked && !cavalryBlocked && !shieldAllyBlocked && !switchEnemyBlocked && !tauntBlocked && (ui.targeting.effect !== "nobara-sting" || index < 0) && (reviveTarget || cleanTarget || !result.destroyed) && (index >= 0 || INVOKED_TARGET_EFFECTS.has(ui.targeting.effect)) && !isUntargetable(opening));
        if (targetable) card.classList.add("is-targetable");

        const image = document.createElement("img");
        image.className = "history-card__image";
        image.src = displayImage(opening, result) || opening.cover || "";
    image.onerror = () => { if (opening.images && opening.images[1] && image.src !== opening.images[1]) image.src = opening.images[1]; };
        image.alt = opening.name || opening.title || "";
        image.loading = "lazy";

        const body = document.createElement("div");
        body.className = "history-card__body";
        const title = document.createElement("strong");
        title.textContent = opening.name || opening.title || "";
        const anime = document.createElement("span");
        anime.textContent = opening.anime || "";
        const meta = document.createElement("span");
        meta.className = "history-card__meta";
        meta.textContent = result.invoked
          ? "Invocada · gratis"
          : result.destroyed
            ? `Ronda ${index + 1} · ✕ Eliminada`
            : `Ronda ${index + 1} · ${result.price === 0 && typeof result.bid === "number" ? `0 € ∞ (pujó ${money(result.bid)})` : money(result.price ?? 0)}${result.stolenMakima ? ` · robada por Makima${result.paidBy !== undefined ? ` · la pagó ${playerName(result.paidBy)}` : ""}` : result.movedFrom !== undefined ? ` · regalada/movida${result.paidBy !== undefined ? ` · la pagó ${playerName(result.paidBy)}` : ""}` : ""}`;
        body.append(title, anime, meta);
        if (abilitiesActive()) {
          const starsNow = cardStars(opening, pid, result);
          const shownStars = Math.max(0, Math.min(5, starsNow));
          const starLine = document.createElement("span");
          starLine.className = "history-card__stars" + (starsNow > 5 ? " is-platinum" : "");
          starLine.textContent = starsNow > 5 ? `${starsNow} ★` : "★".repeat(shownStars) + "☆".repeat(5 - shownStars);
          body.append(starLine);
          const cardAbility = abilityFor(opening);
          if (cardAbility) {
            const isManualPending = MANUAL_EFFECTS.has(cardAbility.effect)
              && ui.pendingAbilities[pid].some((pending) => String(pending.id) === String(opening.id));
            const ongoing = !result.destroyed && (isManualPending || PASSIVE_EFFECTS.has(cardAbility.effect) || cardAbility.effect.startsWith("conditional")
              || cardAbility.effect === "combo-five"
              || cardAbility.effect === "dynamic-stars-sanji"
              || (cardAbility.effect === "infinite-next" && ui.activeInfinite[pid])
              || (cardAbility.effect === "double-points-next" && ui.activeDouble[pid])
              || (cardAbility.effect === "peek-next" && ui.peekNext[pid])
              || (cardAbility.effect === "negate-rival-ability" && ui.negateArmed[pid])
              || (cardAbility.effect === "discard-refund" && !result.invoked));
            const abilityLine = document.createElement("span");
            abilityLine.className = `history-card__ability ${ongoing ? "is-pending" : "is-used"}`;
            abilityLine.textContent = `${abilitySymbol(cardAbility)} ${cardAbility.label} — ${cardAbility.desc || ""} (${ongoing ? "activa" : "usada"})${kwText(cardAbility)}`;
            abilityLine.title = cardAbility.desc || cardAbility.label;
            body.append(abilityLine);
          }
        }
        if (isProtected) {
          const badge = document.createElement("span");
          badge.className = "history-card__badge";
          badge.textContent = "Protegida";
          body.append(badge);
        }
        if (result.shield) {
          const shieldBadge = document.createElement("span");
          shieldBadge.className = "history-card__badge is-shield-badge";
          shieldBadge.textContent = "🛡️ Escudo";
          body.append(shieldBadge);
        }
        const addStateBadge = (cls, text) => {
          const stateBadge = document.createElement("span");
          stateBadge.className = `history-card__badge ${cls}`;
          stateBadge.textContent = text;
          body.append(stateBadge);
        };
        if (result.taunt) addStateBadge("is-taunt-badge", "😡 Provoca");
        if (result.poisoned) addStateBadge("is-poisoned-badge", "☠ Envenenada");
        if (Number(result.burnTurns || 0) > 0) addStateBadge("is-burned-badge", `🔥 Quemada · ${Number(result.burnTurns)}`);
        card.append(image, body);
        container.append(card);
      });
    });

    renderHistoryLog(els.historyLog);
  }

  function openHistory() {
    renderHistory();
    els.historyModal.hidden = false;
  }

  function closeHistory() {
    els.historyModal.hidden = true;
    ui.targeting = null;
  }

  function updateNext() {
    const game = ui.game;
    if (!game) return;
    const result = game.results[game.index];
    const resolved = S.isResolved(result);
    const noEligible = S.eligiblePlayers(game, game.index).length === 0;
    if (resolved) ensureTurnPhase();
    els.btnNext.disabled = !resolved || (abilitiesActive() && resolved && !bothPassed());
    const lastCard = game.index === game.openings.length - 1;
    const nextBlocked = !lastCard && ![0, 1].some((pid) => S.canPlayerWin(game, pid, game.index + 1));
    els.btnNextLabel.textContent = lastCard || nextBlocked
      ? "Ver resultados"
      : "Siguiente";
    els.btnPrev.disabled = game.index === 0;
    els.btnClear.hidden = !resolved || (result.unsold && noEligible);
    els.btnUnsold.hidden = resolved || !ui.biddingOpen || game.mode === "blind";
    if (els.btnPassTurn) els.btnPassTurn.hidden = !(abilitiesActive() && resolved && !bothPassed());
    if (els.btnPassTurn) els.btnPassTurn.classList.toggle("is-turn", Boolean(abilitiesActive() && resolved && !bothPassed() && (ui.turnActive === 0 || ui.turnActive === 1)));
    (els.btnPassTurns || []).forEach((btn, pid) => {
      if (!btn) return;
      const show = abilitiesActive() && resolved && !bothPassed();
      btn.hidden = !show;
      btn.disabled = ui.turnActive !== pid;
      btn.classList.toggle("is-turn", show && ui.turnActive === pid);
    });
    if (els.turnBanner) {
      const showBanner = abilitiesActive() && resolved && !bothPassed() && ui.turnActive !== null && ui.turnActive !== undefined;
      els.turnBanner.hidden = !showBanner;
      if (showBanner) els.turnBanner.textContent = `Turno de ${playerName(ui.turnActive)}: usa tus ⚡ y pulsa Pasar turno`;
    }
    els.btnReveal.hidden = !(game.mode === "blind"
      && ui.biddingOpen
      && !resolved
      && S.eligiblePlayers(game, game.index).length > 0);
  }

  function resetBlindInputs() {
    els.blindInputs.forEach((input, pid) => {
      input.value = "";
      input.hidden = false;
      input.disabled = false;
      const hint = input.parentElement.querySelector(".blind-hint");
      hint.hidden = false;
      hint.textContent = "Solo se ve el cursor";
      els.blindValues[pid].hidden = true;
      els.blindValues[pid].textContent = "0 €";
    });
  }

  function onBlindInput(pid) {
    if (!ui.game || ui.game.mode !== "blind" || !ui.biddingOpen) return;
    const input = els.blindInputs[pid];
    input.value = input.value.replace(/\D/g, "").slice(0, 4);
  }

  function revealBlind() {
    if (!ui.game || ui.game.mode !== "blind" || !ui.biddingOpen) return;
    const index = ui.game.index;
    if (S.isResolved(ui.game.results[index])) return;

    const bids = els.blindInputs.map((input, pid) => (
      S.canPlayerWin(ui.game, pid, index) ? Number(input.value || 0) : 0
    ));

    for (let pid = 0; pid < 2; pid += 1) {
      if (!S.canPlayerWin(ui.game, pid, index)) continue;
      if (bids[pid] > S.saldoBefore(ui.game, pid, index)) {
        showToast(`La puja de ${playerName(pid)} supera su saldo.`);
        els.blindInputs[pid].focus();
        return;
      }
    }

    let outcome;
    try {
      outcome = S.blindOutcome(ui.game, index, bids);
    } catch (error) {
      showToast(error.message);
      return;
    }
    if (!outcome) return;

    ui.game.bids[index] = [bids[0], bids[1]];
    if (outcome.winner === null) {
      S.markUnsold(ui.game, index);
      onRoundResolved(index);
      showToast(outcome.tie ? "Empate: nadie se lo lleva." : "Sin pujas: sin vender.");
    } else {
      ui.game.bids[index][outcome.winner] = outcome.price;
      if (!S.recordWinner(ui.game, outcome.winner, index)) {
        showToast("No se pudo registrar la puja.");
        return;
      }
      onRoundResolved(index);
      showToast(`Gana ${playerName(outcome.winner)} por ${money(outcome.price)}.`);
    }
    refreshGame();
  }

  function showLoadingOverlay() {
    els.overlay.classList.remove("is-hidden");
    els.overlaySpinner.hidden = false;
    els.overlayText.textContent = "Cargando opening...";
    els.overlayPlay.hidden = true;
    els.overlaySkip.hidden = false;
    els.overlaySkip.textContent = "Saltar los 10 s";
  }

  function showPlayOverlay(message) {
    els.overlay.classList.remove("is-hidden");
    els.overlaySpinner.hidden = true;
    els.overlayText.textContent = message;
    els.overlayPlay.hidden = false;
    els.overlayPlay.textContent = "Escuchar 10 s";
    els.overlaySkip.hidden = false;
    els.overlaySkip.textContent = "Saltar los 10 s";
  }

  function showVideoError() {
    ui.videoError = true;
    els.overlay.classList.remove("is-hidden");
    els.overlaySpinner.hidden = true;
    els.overlayText.textContent = "No se pudo cargar este opening. Puedes reintentar o saltar el clip.";
    els.overlayPlay.hidden = false;
    els.overlayPlay.textContent = "Reintentar";
    els.overlaySkip.hidden = false;
    els.overlaySkip.textContent = "Saltar los 10 s";
    els.stageBadgeText.textContent = "ERROR DE VÍDEO";
    els.stageNote.textContent = "El opening sigue en la subasta.";
  }

  function hideOverlay() {
    els.overlay.classList.add("is-hidden");
  }

  function clearClipTimer() {
    if (ui.clipTimer) {
      window.clearTimeout(ui.clipTimer);
      ui.clipTimer = null;
    }
  }

  function clearRetryTimer() {
    if (ui.retryTimer) {
      window.clearTimeout(ui.retryTimer);
      ui.retryTimer = null;
    }
  }

  function clearLoadTimer() {
    if (ui.loadTimer) {
      window.clearTimeout(ui.loadTimer);
      ui.loadTimer = null;
    }
  }

  function clearPlayTimer() {
    if (ui.playTimer) {
      window.clearTimeout(ui.playTimer);
      ui.playTimer = null;
    }
  }

  function preloadNextOpening() {
    if (!ui.game || ui.theme === "characters") return;
    const next = ui.game.openings[ui.game.index + 1];
    if (!next || !next.video) return;
    if (ui.preloadSrc === next.video && ui.preloadVideo) return;
    if (!ui.preloadVideo) {
      ui.preloadVideo = document.createElement("video");
      ui.preloadVideo.muted = true;
      ui.preloadVideo.playsInline = true;
      ui.preloadVideo.preload = "auto";
    }
    ui.preloadVideo.src = next.video;
    ui.preloadSrc = next.video;
    ui.preloadVideo.load();
  }

  function startClipTimer() {
    clearClipTimer();
    // timeupdate is the main stop; this is only a safety net for throttled tabs.
    ui.clipTimer = window.setTimeout(() => {
      if (ui.mode !== "clip" || !ui.playStarted) return;
      if (els.video.currentTime >= ui.clipEnd - 0.5 || els.video.ended) finishClip();
    }, (CLIP_SECONDS + 0.8) * 1000);
  }

  function loadOpening(opening, autoplay) {
    const video = els.video;
    clearRetryTimer();
    clearLoadTimer();
    clearPlayTimer();
    const token = ui.loadToken + 1;
    ui.loadToken = token;
    ui.awaitingLoad = true;
    ui.autoplayOnLoad = autoplay;
    ui.videoError = false;
    ui.playStarted = false;
    ui.clipEnded = false;
    ui.mode = "clip";
    video.controls = false;
    els.videoClickLayer.hidden = false;
    ui.clipStart = Number(opening.start) || 0;
    ui.clipEnd = ui.clipStart + CLIP_SECONDS;
    clearClipTimer();
    video.pause();
    video.poster = opening.cover || "";
    video.src = opening.video;
    video.load();
    showLoadingOverlay();
    ui.loadTimer = window.setTimeout(() => {
      if (token !== ui.loadToken) return;
      if (!ui.awaitingLoad) return;
      onError();
    }, 12000);

    const onMeta = () => {
      if (token !== ui.loadToken) return;
      clearLoadTimer();
      ui.awaitingLoad = false;
      ui.retryCount = 0;
      ui.videoError = false;
      const duration = Number.isFinite(video.duration) && video.duration > 0
        ? video.duration
        : ui.clipEnd + 1;
      const index = ui.game ? ui.game.index : 0;
      const maxStart = Math.max(0, duration - 0.25);
      let chosen = Number(opening.start) || 0;
      if (ui.clipMode === "random" && ui.clipStarts.has(index)) {
        chosen = ui.clipStarts.get(index);
      } else if (ui.clipMode === "random") {
        const room = Math.max(0, duration - CLIP_SECONDS - 0.25);
        chosen = room > 0 ? Math.random() * room : 0;
      }
      ui.clipStart = Math.max(0, Math.min(chosen, maxStart));
      ui.clipEnd = Math.min(duration, ui.clipStart + CLIP_SECONDS);
      ui.clipStarts.set(index, ui.clipStart);
      if (ui.game && !S.isResolved(ui.game.results[ui.game.index])) preloadNextOpening();
      ui.clipEnded = false;
      video.controls = false;
      els.videoClickLayer.hidden = false;
      try {
        video.currentTime = ui.clipStart;
      } catch (error) {
        // If the browser refuses the seek, the clip still starts from the current point.
      }
      if (ui.autoplayOnLoad) {
        ui.playTimer = window.setTimeout(() => {
          if (token !== ui.loadToken) return;
          if (ui.playStarted || ui.videoError) return;
          showPlayOverlay("El vídeo tarda en arrancar. Toca para escuchar o salta.");
        }, 6000);
        attemptPlay(token);
      } else {
        video.pause();
        if (ui.biddingOpen) {
          hideOverlay();
          updateChrome();
        } else {
          showPlayOverlay("Toca para escuchar el opening.");
        }
      }
    };

    const onError = () => {
      if (token !== ui.loadToken) return;
      clearLoadTimer();
      clearPlayTimer();
      if (ui.retryCount < 4) {
        ui.retryCount += 1;
        showLoadingOverlay();
        els.overlayText.textContent = `Reintentando (${ui.retryCount}/4)...`;
        clearRetryTimer();
        ui.retryTimer = window.setTimeout(() => {
          if (token !== ui.loadToken) return;
          loadOpening(ui.current, ui.autoplayOnLoad);
        }, 1500 * ui.retryCount);
        return;
      }
      showVideoError();
    };

    video.addEventListener("loadedmetadata", onMeta, { once: true });
    video.addEventListener("error", onError, { once: true });
  }

  function attemptPlay(token) {
    const promise = els.video.play();
    if (!promise) return;
    promise.catch((error) => {
      if (token !== ui.loadToken) return;
      clearPlayTimer();
      if (error && error.name === "AbortError") return;
      showPlayOverlay("El navegador ha bloqueado el audio. Toca para escuchar.");
    });
  }

  function finishClip() {
    if (ui.mode !== "clip") return;
    clearClipTimer();
    clearPlayTimer();
    ui.clipEnded = true;
    els.video.pause();
    if (ui.game && !ui.revealed.has(ui.game.index)) {
      revealCurrent();
    } else {
      updateChrome();
    }
  }

  function revealCurrent() {
    if (!ui.game || !ui.current) return;
    const index = ui.game.index;
    ui.revealed.add(index);
    ui.biddingOpen = true;
    ui.clipEnded = true;
    els.titleReveal.classList.add("is-visible");
    els.openingTitle.textContent = ui.current.title;
    els.btnReplay.hidden = false;
    els.btnFull.hidden = false;
    els.btnFull.textContent = "Ver completo";
    els.stageNote.textContent = clipNote();
    hideOverlay();
    updateChrome();
    updatePanels();
    updateNext();

    if (S.eligiblePlayers(ui.game, index).length === 0) {
      S.markUnsold(ui.game, index);
      showToast("Nadie puede pujar: sin vender.");
      refreshGame();
      return;
    }

    if (ui.game.mode === "blind") {
      const first = S.eligiblePlayers(ui.game, index)[0];
      window.setTimeout(() => els.blindInputs[first].focus({ preventScroll: true }), 60);
    }
  }

  function onStep(event) {
    const button = event.currentTarget;
    if (button.disabled || !ui.game || !ui.biddingOpen) return;
    const pid = Number(button.dataset.player);
    const delta = Number(button.dataset.delta);
    const index = ui.game.index;
    const current = ui.game.bids[index][pid];
    const minEven = paramForId(ID.itachi, "rival-even-bids", "minBid") ?? 2;
    const requested = isUnlimited(pid) || !rivalEvenRestricted(pid)
      ? current + delta
      : delta < 0
        ? Math.max(minEven, (current + delta) % 2 ? current + delta - 1 : current + delta)
        : evenBidFor(pid, current + delta, S.saldoBefore(ui.game, pid, index));
    const next = S.setBid(ui.game, pid, index, requested, 1, isUnlimited(pid));
    els.bids[pid].value = String(next);
    updatePanels();
  }

  function onBidInput(pid) {
    if (!ui.game || !ui.biddingOpen) return;
    const raw = els.bids[pid].value;
    if (raw === "") return;
    const requested = isUnlimited(pid) || !rivalEvenRestricted(pid) ? Number(raw) : evenBidFor(pid, Number(raw), S.saldoBefore(ui.game, pid, ui.game.index));
    const value = S.setBid(ui.game, pid, ui.game.index, requested, 1, isUnlimited(pid));
    if (raw !== String(value)) els.bids[pid].value = String(value);
    updatePanels();
  }

  function onBidBlur(pid) {
    if (!ui.game) return;
    const raw = els.bids[pid].value;
    const requested = isUnlimited(pid) || !rivalEvenRestricted(pid) ? (raw === "" ? 1 : Number(raw)) : evenBidFor(pid, raw === "" ? 1 : Number(raw), S.saldoBefore(ui.game, pid, ui.game.index));
    const value = S.setBid(ui.game, pid, ui.game.index, requested, 1, isUnlimited(pid));
    els.bids[pid].value = String(value);
    updatePanels();
  }

  function recordWin(pid) {
    if (!ui.game || !ui.biddingOpen) return;
    const free = isUnlimited(pid);
    if (!free && rivalEvenRestricted(pid)) {
      const minEvenWin = paramForId(ID.itachi, "rival-even-bids", "minBid") ?? 2;
      const saldoNow = S.saldoBefore(ui.game, pid, ui.game.index);
      const bidNow = Number(ui.game.bids[ui.game.index][pid]) || 0;
      if (saldoNow < minEvenWin || bidNow < minEvenWin || bidNow % 2 !== 0) {
        showToast(`Itachi te obliga a pujar pares desde ${minEvenWin} €. Con ${saldoNow} € no puedes pujar.`);
        return;
      }
    }
    if (!S.recordWinner(ui.game, pid, ui.game.index, free ? { free: true } : undefined)) {
      showToast("No se pudo registrar esa puja. Revisa el saldo.");
      return;
    }
    onRoundResolved(ui.game.index);
    refreshGame();
  }

  function clearCurrent() {
    if (!ui.game) return;
    const index = ui.game.index;
    const hadLater = ui.game.results.slice(index + 1).some(S.isResolved);
    restoreAbilitySnapshot(index);
    clearResultsFrom(index);
    logHistory({ type: "change", round: index + 1 });
    refreshGame();
    if (hadLater) showToast("Resultado borrado. Los openings posteriores se reinician.");
  }

  function markUnsold() {
    if (!ui.game || !ui.biddingOpen) return;
    const index = ui.game.index;
    if (S.isResolved(ui.game.results[index])) return;
    S.markUnsold(ui.game, index);
    onRoundResolved(index);
    refreshGame();
  }

  function refreshGame() {
    updateChrome();
    updatePanels();
    updateNext();
    maybeAutoPass();
    saveGame();
  }

  function goNext() {
    if (!ui.game) return;
    if (!S.isResolved(ui.game.results[ui.game.index])) {
      showToast(ui.game.mode === "blind"
        ? "Escribid las pujas y pulsad «Revelar pujas»."
        : "Marca quién gana o pulsa «Sin vender».");
      return;
    }
    [0, 1].forEach((pidU) => { if ((ui.ulquiorraPeek[pidU] === ui.game.index || ulquiorraTargetIndex(pidU) === ui.game.index)) { ui.ulquiorraPeek[pidU] = null; ui.pendingAbilities[pidU] = ui.pendingAbilities[pidU].filter((p) => p.effect !== "ulquiorra-peek"); } });
    if (refreshQuintWin() !== undefined) { ui.game.finished = true; showResults(); return; }
    if (abilitiesActive() && !bothPassed()) { ensureTurnPhase(); if (!bothPassed()) { showToast("Passad el turno los dos para seguir."); return; } }
    const nextIndex = ui.game.index + 1;
    const deckEnd = nextIndex >= ui.game.openings.length;
    const bothBlocked = !deckEnd && ![0, 1].some((pid) => S.canPlayerWin(ui.game, pid, nextIndex));
    if (deckEnd || bothBlocked) {
      ui.game.finished = true; // endless auction: nobody can buy the next card
      showResults();
      return;
    }
    ui.game.index = nextIndex;
    ui.turnRound = -1;
    ui.turnActive = null;
    ui.turnPassed = [false, false];
    renderIndex({ autoplay: true });
  }

  function goPrev() {
    if (!ui.game || ui.game.index === 0) return;
    els.video.pause();
    clearClipTimer();
    const target = ui.game.index - 1;
    restoreAbilitySnapshot(target);
    clearResultsFrom(target);
    ui.game.index = target;
    renderIndex({ autoplay: false });
  }

  function replayClip() {
    if (!ui.current) return;
    ui.mode = "clip";
    ui.playStarted = false;
    ui.clipEnded = false;
    ui.videoError = false;
    clearClipTimer();
    clearLoadTimer();
    clearPlayTimer();
    els.video.pause();
    els.video.controls = false;
    els.videoClickLayer.hidden = false;
    els.video.currentTime = ui.clipStart;
    els.btnFull.textContent = "Ver completo";
    els.stageNote.textContent = clipNote();
    hideOverlay();
    els.video.play().catch(() => {
      showPlayOverlay("El navegador ha bloqueado el audio. Toca para escuchar.");
    });
  }

  function toggleFull() {
    if (!ui.current) return;
    const video = els.video;

    if (ui.mode === "full") {
      ui.mode = "clip";
      ui.playStarted = false;
      ui.clipEnded = false;
      clearClipTimer();
      clearPlayTimer();
      video.pause();
      video.controls = false;
      els.videoClickLayer.hidden = false;
      if (ui.game && (ui.revealed.has(ui.game.index) || S.isResolved(ui.game.results[ui.game.index]))) {
        els.titleReveal.classList.add("is-visible");
      }
      video.currentTime = ui.clipStart;
      els.btnFull.textContent = "Ver completo";
      els.stageBadgeText.textContent = "ESCUCHANDO · 10 S";
      els.stageNote.textContent = clipNote();
      hideOverlay();
      video.play().catch(() => {
        showPlayOverlay("El navegador ha bloqueado el audio. Toca para escuchar.");
      });
      return;
    }

    ui.mode = "full";
    ui.playStarted = false;
    clearClipTimer();
    clearPlayTimer();
    const resumeAt = Number.isFinite(video.currentTime) ? video.currentTime : ui.clipStart;
    video.controls = true;
    els.videoClickLayer.hidden = true;
    els.btnFull.textContent = "Volver al clip";
    els.stageBadgeText.textContent = "VÍDEO COMPLETO";
    els.stageNote.textContent = "Vídeo completo. Usa los controles para moverte.";
    hideOverlay();
    try {
      video.currentTime = resumeAt;
    } catch (error) {
      // The native controls still work if the seek is rejected.
    }
    video.play().catch(() => {
      showPlayOverlay("El navegador ha bloqueado el audio. Toca para escuchar.");
    });
  }

  function toggleVideoFromLayer() {
    if (!ui.current || ui.mode !== "clip") return;
    const video = els.video;
    if (video.controls) return;
    if (ui.clipEnded) {
      replayClip();
      return;
    }
    if (video.paused) {
      if (video.currentTime < ui.clipStart || video.currentTime > ui.clipEnd) {
        video.currentTime = ui.clipStart;
      }
      video.play().catch(() => showToast("No se pudo reproducir el vídeo."));
    } else {
      video.pause();
    }
  }

  function onOverlayPlay() {
    if (!ui.current) return;
    if (ui.videoError) {
      ui.retryCount = 0;
      loadOpening(ui.current, true);
      return;
    }
    const video = els.video;
    if (video.paused) {
      if (video.currentTime < ui.clipStart || video.currentTime > ui.clipEnd) {
        video.currentTime = ui.clipStart;
      }
      video.play().catch(() => showToast("No se pudo reproducir el vídeo."));
    }
  }

  function onOverlaySkip() {
    if (!ui.current) return;
    clearRetryTimer();
    clearLoadTimer();
    clearPlayTimer();
    ui.loadToken += 1;
    ui.awaitingLoad = false;
    ui.videoError = false;
    els.video.pause();
    clearClipTimer();
    revealCurrent();
  }

  function quitGame() {
    if (!window.confirm("¿Salir de la partida? Se perderá el progreso.")) return;
    clearGameSave();
    showScreen("start");
  }

  function showResults() {
    if (!ui.game) return;
    if (!S.auctionOver(ui.game)) {
      showToast("Todavía quedan openings sin cerrar.");
      return;
    }
    clearGameSave();
    stopGameVideo();
    initResultsTurnPhase();
    showScreen("results");
    renderResults();
    maybeAutoPass();
  }

  function pauseResultVideos() {
    els.screenResults.querySelectorAll("video").forEach((video) => video.pause());
  }

  function stopGameVideo() {
    ui.loadToken += 1;
    clearClipTimer();
    clearRetryTimer();
    clearLoadTimer();
    clearPlayTimer();
    ui.retryCount = 0;
    els.video.pause();
    els.video.controls = false;
    els.videoClickLayer.hidden = false;
    ui.clipEnded = false;
    ui.mode = "clip";
    if (els.video.getAttribute("src")) {
      els.video.removeAttribute("src");
      els.video.load();
    }
    ui.biddingOpen = false;
    ui.current = null;
    ui.awaitingLoad = false;
    if (ui.preloadVideo) {
      ui.preloadVideo.removeAttribute("src");
      ui.preloadVideo.load();
      ui.preloadVideo = null;
    }
    ui.preloadSrc = "";
  }

  function resultVideoCard(opening, result, index) {
    const card = document.createElement("article");
    card.className = "result-card";

    const head = document.createElement("div");
    head.className = "result-card__head";
    const number = document.createElement("span");
    number.textContent = `#${opening.rank ?? index + 1}`;
    const title = document.createElement("h3");
    title.textContent = opening.title;
    const year = document.createElement("small");
    year.textContent = opening.year ? String(opening.year) : "";
    head.append(number, title);
    if (year.textContent) head.append(year);

    const clipStart = ui.clipStarts.has(index)
      ? ui.clipStarts.get(index)
      : (Number(opening.start) || 0);
    const dropLabel = ui.clipMode === "random" ? "Volver al clip" : "Volver al drop";

    const anime = document.createElement("p");
    anime.className = "result-video__anime";
    anime.textContent = cleanAnimeName(opening.anime);

    const video = document.createElement("video");
    video.className = "result-video";
    video.controls = true;
    video.playsInline = true;
    video.preload = "none";
    video.poster = opening.cover || "";
    video.src = opening.video;
    video.dataset.mode = "clip";
    video.addEventListener("loadedmetadata", () => {
      if (video.dataset.mode !== "full") {
        try {
          video.currentTime = clipStart;
        } catch (error) {
          // The native controls still work if the seek is rejected.
        }
      }
    });

    const wrap = document.createElement("div");
    wrap.className = "result-video-wrap";
    const play = document.createElement("button");
    play.type = "button";
    play.className = "btn btn--primary btn--sm result-play";
    play.textContent = "▶ Reproducir";
    const retry = document.createElement("button");
    retry.type = "button";
    retry.className = "btn btn--primary btn--sm result-retry";
    retry.textContent = "Reintentar vídeo";
    retry.hidden = true;
    let watchTimer = null;
    const clearWatch = () => {
      if (watchTimer) {
        window.clearTimeout(watchTimer);
        watchTimer = null;
      }
    };
    const armWatch = () => {
      clearWatch();
      watchTimer = window.setTimeout(() => {
        if (ui.screen !== "results" || video.readyState >= 3) return;
        play.hidden = true;
        retry.hidden = false;
        retry.textContent = "Reintentar vídeo";
      }, 12000);
    };
    const startVideo = () => {
      play.hidden = true;
      retry.hidden = true;
      clearWatch();
      try {
        video.load();
        const promise = video.play();
        armWatch();
        if (promise && promise.catch) {
          promise.catch(() => {
            clearWatch();
            retry.hidden = false;
            showToast("No se pudo reproducir el vídeo.");
          });
        }
      } catch (error) {
        retry.hidden = false;
        showToast("No se pudo reproducir el vídeo.");
      }
    };
    play.addEventListener("click", startVideo);
    retry.addEventListener("click", startVideo);
    video.addEventListener("error", () => {
      clearWatch();
      play.hidden = true;
      retry.hidden = false;
    });
    video.addEventListener("playing", () => {
      clearWatch();
      play.hidden = true;
      retry.hidden = true;
    });
    wrap.append(video, play, retry);

    const foot = document.createElement("div");
    foot.className = "result-card__foot";
    const price = document.createElement("span");
    price.className = "result-card__price";
    price.innerHTML = "Pujado por <b></b>";
    price.querySelector("b").textContent = money(result.price);
    const full = document.createElement("button");
    full.type = "button";
    full.className = "btn btn--quiet btn--sm";
    full.textContent = "Ver completo";
    full.addEventListener("click", () => {
      if (video.dataset.mode === "full") {
        video.dataset.mode = "clip";
        video.pause();
        try {
          video.currentTime = clipStart;
        } catch (error) {
          // Si aún no hay metadatos, el salto se aplica al cargar.
        }
        full.textContent = "Ver completo";
        return;
      }
      video.dataset.mode = "full";
      play.hidden = true;
      retry.hidden = true;
      try {
        video.currentTime = 0;
      } catch (error) {
        // Si aún no hay metadatos, el vídeo empieza igualmente desde el principio.
      }
      full.textContent = dropLabel;
      const promise = video.play();
      armWatch();
      if (promise && promise.catch) {
        promise.catch(() => {
          clearWatch();
          retry.hidden = false;
          showToast("No se pudo reproducir el vídeo.");
        });
      }
    });
    foot.append(price, full);

    card.append(head, anime, wrap, foot);
    return card;
  }

  function resultCharacterCard(character, result, index, pid) {
    const card = document.createElement("article");
    card.className = "result-card result-character-card";
    if (result.stolenMakima) card.classList.add("is-stolen");
    if (isMovedResult(result)) card.classList.add("is-moved");
    if (result.destroyed) card.classList.add("is-destroyed");
    if (result.shield) card.classList.add("is-shielded");

    const head = document.createElement("div");
    head.className = "result-card__head";
    const number = document.createElement("span");
    number.textContent = `#${character.rank ?? index + 1}`;
    const title = document.createElement("h3");
    title.textContent = character.name;
    head.append(number, title);

    const image = document.createElement("img");
    image.className = "result-character__image";
    image.src = displayImage(character, result);
    image.alt = character.name;
    image.loading = "eager";
    installImageFallback(image, character);

    const anime = document.createElement("p");
    anime.className = "result-character__anime";
    anime.textContent = character.anime;

    const foot = document.createElement("div");
    foot.className = "result-card__foot";
    const price = document.createElement("span");
    price.className = "result-card__price";
    price.innerHTML = "Pujado por <b></b>";
    price.querySelector("b").textContent = result.destroyed
      ? "✕ Eliminada"
      : (result.price === 0 && typeof result.bid === "number")
        ? "0 € ∞"
        : money(result.price);
    if (!result.destroyed && result.paidBy !== undefined && result.paidBy !== pid) {
      price.append(document.createTextNode(` · la pagó ${playerName(result.paidBy)}`));
    }
    foot.append(price);

    const parts = [head, anime];
    if (abilitiesActive() && pid !== undefined && !result.destroyed) {
      const starsNow = cardStars(character, pid, result);
      const shownStars = Math.max(0, Math.min(5, starsNow));
      const starLine = document.createElement("span");
      starLine.className = "result-card__stars" + (starsNow > 5 ? " is-platinum" : "");
      starLine.textContent = starsNow > 5 ? `${starsNow} ★` : "★".repeat(shownStars) + "☆".repeat(5 - shownStars);
      parts.push(starLine);
    }
    if (!result.destroyed) {
      const stateBadges = [];
      if (result.taunt) stateBadges.push(["is-taunt-badge", "😡 Provoca"]);
      if (result.poisoned) stateBadges.push(["is-poisoned-badge", "☠ Envenenada"]);
      if (Number(result.burnTurns || 0) > 0) stateBadges.push(["is-burned-badge", `🔥 Quemada · ${Number(result.burnTurns)}`]);
      if (stateBadges.length) {
        const badgesRow = document.createElement("span");
        badgesRow.className = "history-card__badges";
        stateBadges.forEach(([cls, text]) => {
          const badge = document.createElement("span");
          badge.className = `history-card__badge ${cls}`;
          badge.textContent = text;
          badgesRow.append(badge);
        });
        parts.push(badgesRow);
      }
    }
    card.append(...parts, image, foot);
    return card;
  }

  function hasUsableAbilities() {
    if (!abilitiesActive() || !ui.game) return false;
    return [0, 1].some((pid) => (
      (ui.pendingAbilities[pid] || []).some((pending) => MANUAL_EFFECTS.has(pending.effect))
      || S.itemsFor(ui.game, pid).some(({ opening }) => String(opening.id) === ID.nanami)
    ));
  }

  // Final points appear only once every pending ability has been used (or the
  // players press "Ver puntuación final"); never live during the match.
  function finalPointsShown() {
    return abilitiesActive() && (ui.finalPoints || bothPassed() || !hasUsableAbilities());
  }

  // Pending manual abilities remain usable on the results screen.
  function renderResultsAbilities(pid) {
    const block = els.resultsAbilities[pid];
    if (!block) return;
    block.replaceChildren();
    block.hidden = true;
    if (!abilitiesActive() || !ui.game || ui.finalPoints) return;
    (ui.pendingAbilities[pid] || []).forEach((pending, pendingIndex) => {
      if (!MANUAL_EFFECTS.has(pending.effect)) return;
      const button = document.createElement("button");
      button.type = "button";
      button.className = "ability-btn";
      button.dataset.manualIndex = String(pendingIndex);
      button.textContent = `⚡ ${pending.label} · ${"◆".repeat(abilityManaCost(pid, pending.id, pending.effect, pending.params, pending.mana))}`;
      button.title = pending.desc || pending.label;
      button.disabled = !canUseAbilityNow(pid, pending.effect) || pendingSourceDestroyed(pid, pending);
      block.append(button);
    });
    const nanami = S.itemsFor(ui.game, pid).find(({ opening }) => String(opening.id) === ID.nanami);
    if (nanami) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "ability-btn";
      button.dataset.discardNanami = "1";
      button.textContent = "Descartar a Nanami";
      button.title = "Te devuelven lo que pagaste por él.";
      button.disabled = !canUseAbilityNow(pid, "discard-nanami");
      block.append(button);
    }
    block.hidden = !block.children.length;
  }

  function renderResults() {
    els.screenResults.classList.toggle("is-characters", ui.theme === "characters");
    const totals = S.finalTotals(ui.game);
    const maxOwned = Math.max(...totals.map((player) => player.items.length));
    els.screenResults.classList.toggle("has-five", ui.theme === "characters" && maxOwned >= 5);
    totals.forEach((player, pid) => {
      els.resultsNames[pid].textContent = player.name;
      els.resultsSaldos[pid].textContent = money(player.saldo);
      if (els.resultsManas[pid]) {
        els.resultsManas[pid].hidden = !abilitiesActive();
        if (abilitiesActive()) {
          const mv = manaValue(pid);
          els.resultsManas[pid].textContent = "Maná " + "◆".repeat(mv) + "◇".repeat(Math.max(0, manaCapFor(pid) - mv));
        }
      }
      els.resultsPoints[pid].hidden = !finalPointsShown();
      if (finalPointsShown()) els.resultsPoints[pid].textContent = `${pointsForPlayer(pid)} ★`;
      renderResultsAbilities(pid);
      els.resultsItems[pid].replaceChildren();

      const destroyed = destroyedEntries(pid);
      if (!player.items.length && !destroyed.length) {
        const empty = document.createElement("div");
        empty.className = "result-empty";
        empty.textContent = ui.theme === "characters"
          ? "No se llevó ningún personaje."
          : "No se llevó ningún opening.";
        els.resultsItems[pid].append(empty);
        return;
      }

      const orderedItems = player.items.filter(({ result }) => !isMovedResult(result))
        .concat(player.items.filter(({ result }) => isMovedResult(result)));
      orderedItems.forEach(({ opening, result, index }) => {
        els.resultsItems[pid].append(
          ui.theme === "characters"
            ? resultCharacterCard(opening, result, index, pid)
            : resultVideoCard(opening, result, index),
        );
      });
      if (ui.theme === "characters") {
        collectionEntries(pid)
          .filter(({ result }) => result.invoked)
          .forEach(({ opening, result }) => {
            const catalogIndex = characterIndexById.get(String(opening.id));
            els.resultsItems[pid].append(resultCharacterCard(opening, result, catalogIndex === undefined ? 0 : catalogIndex, pid));
          });
        destroyed.forEach(({ opening, result, index }) => {
          els.resultsItems[pid].append(resultCharacterCard(opening, result, index, pid));
        });
      }
    });

    const unsold = ui.game.results
      .map((result, index) => {
        if (!result.unsold || result.destroyed) return null;
        const item = ui.game.openings[index];
        return ui.theme === "characters" ? item.name : item.title;
      })
      .filter(Boolean);
    els.resultsHistory.hidden = !ui.historyLog.length;
    if (ui.historyLog.length) renderHistoryLog(els.resultsHistoryLog);
    els.unsoldNote.hidden = unsold.length === 0;
    els.unsoldNote.textContent = unsold.length
      ? `Sin vender: ${unsold.join(" · ")}`
      : "";
    els.resultsLead.textContent = ui.theme === "characters"
      ? "Aquí están vuestros personajes y lo que os queda en el bolsillo. El resto es cosa vuestra."
      : "Aquí están vuestros openings y lo que os queda en el bolsillo. El resto es cosa vuestra.";
    if (abilitiesActive()) {
      if (!finalPointsShown()) {
        els.resultsLead.textContent = (ui.turnActive === 0 || ui.turnActive === 1) ? `Turno de ${playerName(ui.turnActive)}: usa tus ⚡ pendientes y pulsa Pasar turno; «Ver puntuación final» al terminar los dos.` : "Usa tus habilidades ⚡ pendientes en vuestras columnas y, cuando terminéis, pulsad «Ver puntuación final».";
      } else {
        const quintWinner = ui.game.instantWinner !== undefined ? ui.game.instantWinner : computeQuintWinner();
        const points = [pointsForPlayer(0), pointsForPlayer(1)];
        els.resultsLead.textContent = quintWinner !== undefined
          ? `🏆 Ganador: ${playerName(quintWinner)} (¡las cinco quintillizas!)`
          : points[0] === points[1]
          ? `🏆 Empate a estrellas: ${points[0]} ★ cada uno.`
          : `🏆 Ganador por estrellas: ${playerName(points[0] > points[1] ? 0 : 1)} (${Math.max(...points)} ★)`;
      }
    }
    if (els.btnFinalPoints) {
      els.btnFinalPoints.hidden = !(abilitiesActive() && hasUsableAbilities() && !ui.finalPoints && bothPassed());
    }
    if (els.btnPassTurnResults) {
      const passPhaseResults = Boolean(abilitiesActive() && !ui.finalPoints && hasUsableAbilities() && !bothPassed());
      els.btnPassTurnResults.forEach((btn, idx) => {
        if (!btn) return;
        btn.hidden = !passPhaseResults;
        btn.disabled = ui.turnActive !== idx;
        btn.classList.toggle("is-turn", passPhaseResults && ui.turnActive === idx);
      });
    }
    const kind = ui.theme === "characters" ? "Personajes" : "Openings";
    const genderText = ui.theme === "characters" ? genderLabel(ui.gender, "characters") : "";
    const eraText = ui.theme === "openings" && ui.era !== "all" ? eraLabel(ui.era) : "";
    const scope = ui.catalogAll
      ? (ui.theme === "characters" && ui.fixedPoolActive ? `Pool · ${ui.catalogLimit}` : "Todos")
      : `Top ${ui.catalogLimit}`;
    els.resultsTop.textContent = kind + " · " + scope + (genderText ? " · " + genderText : "") + (eraText ? " · " + eraText : "");
    els.resultsNote.hidden = ui.theme === "characters";
    els.resultsNote.textContent = ui.theme === "characters"
      ? ""
      : ui.clipMode === "random"
        ? "El play de cada vídeo empieza en el clip aleatorio. «Ver completo» lo reproduce desde el principio."
        : "El play de cada vídeo empieza en el drop. «Ver completo» lo reproduce desde el principio.";
    maybeAutoPass();
  }

  function rematch() {
    if (!ui.game) return;
    const names = ui.game.players.map((player) => player.name);
    const starter = ui.game.starter;
    const source = sourceForConfig(ui.theme, ui.gender, ui.era);
    const ranked = source.map((entry, index) => ({ ...entry, rank: index + 1 }));
    ui.fixedPoolActive = S.fixedPoolActive(
      characterCatalog.map((character) => character.id),
      [...excluded],
      window.PINKY_IDS,
      window.FULL_POOL_IDS,
    );
    const effectiveLimit = ui.catalogAll ? source.length : Math.min(source.length, ui.catalogLimit);
    const pool = ranked.slice(0, effectiveLimit);
    ui.catalogLimit = effectiveLimit;
    ui.clipStarts = new Map();
    ui.game = S.createGame(names, starter, pool, undefined, {
      count: pool.length,
      maxItems: Math.max(1, Math.floor(ui.count / 2)),
      startingMoney: ui.startingMoney,
      mode: ui.gameMode,
      clipMode: ui.theme === "characters" ? "drop" : ui.clipMode,
      startOrder: ui.startOrder,
    });
    resetMatchExtras();
    const rematchManaRaw = els.configMana ? Number(els.configMana.value) : NaN;
    const rematchStartMana = Number.isFinite(rematchManaRaw) ? Math.max(0, Math.min(9, Math.floor(rematchManaRaw))) : 3;
    ui.game.maxMana = [rematchStartMana, rematchStartMana];
    ui.game.mana = [...ui.game.maxMana];
    initDots([effectiveCap(0), effectiveCap(1)]);
    ui.revealed = new Set();
    resetBlindInputs();
    showScreen("game");
    renderIndex({ autoplay: true });
  }

  function searchKey(value) {
    return String(value || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  function focusTick(id) {
    const tick = els.galleryGrid.querySelector('[data-char-id="' + String(id) + '"]');
    if (tick) tick.focus({ preventScroll: true });
  }

  function renderGallery() {
    const gender = els.galleryGender.value;
    const query = searchKey(ui.gallerySearch);
    const fragment = document.createDocumentFragment();
    const included = characterCatalog.filter((character) => !excluded.has(String(character.id))).length;
    const rows = characterCatalog
      .map((character, index) => ({ character, index }))
      .filter(({ character }) => {
        if (gender === "male" && character.gender !== "Male") return false;
        if (gender === "female" && character.gender !== "Female") return false;
        if (gender === "other" && (character.gender === "Male" || character.gender === "Female")) return false;
        if (ui.animeFilter && character.anime !== ui.animeFilter) return false;
        if (els.galleryOnlyAbilities && els.galleryOnlyAbilities.checked && !abilityFor(character)) return false;
        if (query && !searchKey(character.name + " " + character.anime).includes(query)) return false;
        return true;
      });
    if (ui.gallerySort === "favorites") rows.sort((a, b) => (Number(b.character.favorites) || 0) - (Number(a.character.favorites) || 0) || a.index - b.index);
    else if (ui.gallerySort === "name") rows.sort((a, b) => a.character.name.localeCompare(b.character.name, "es", { sensitivity: "base" }));
    else if (ui.gallerySort === "anime") rows.sort((a, b) => a.character.anime.localeCompare(b.character.anime, "es", { sensitivity: "base" }) || a.character.name.localeCompare(b.character.name, "es", { sensitivity: "base" }));

    rows.forEach(({ character, index }) => {
      const id = String(character.id);
      const isIncluded = !excluded.has(id);

      const card = document.createElement("article");
      card.className = "gallery-card";
      card.tabIndex = 0;

      const image = document.createElement("img");
      image.src = character.image;
      image.alt = character.name;
      image.loading = "lazy";
      installImageFallback(image, character);

      const rank = document.createElement("span");
      rank.className = "gallery-rank";
      rank.textContent = `#${index + 1}`;

      const name = document.createElement("strong");
      name.textContent = character.name;

      const anime = document.createElement("button");
      anime.type = "button";
      anime.className = "gallery-anime";
      anime.textContent = character.anime;
      anime.title = `Ver todos los personajes de ${character.anime}`;
      anime.addEventListener("click", (event) => {
        event.stopPropagation();
        setAnimeFilter(character.anime);
      });
      anime.addEventListener("keydown", (event) => event.stopPropagation());

      const stars = document.createElement("span");
      stars.className = "gallery-card__stars";
      const starCount = baseStars(character);
      stars.textContent = "★".repeat(starCount);
      stars.setAttribute("aria-label", `${starCount} estrellas`);

      const cardAbility = abilityFor(character);
      let abilityLine = null;
      if (cardAbility) {
        abilityLine = document.createElement("button");
        abilityLine.type = "button";
        abilityLine.className = "gallery-card__ability";
        abilityLine.textContent = `${abilitySymbol(cardAbility)} ${cardAbility.label}`;
        abilityLine.title = cardAbility.desc || cardAbility.label;
        abilityLine.addEventListener("click", (event) => {
          event.stopPropagation();
          const expanded = abilityLine.classList.toggle("is-expanded");
          abilityLine.textContent = expanded
            ? `${abilitySymbol(cardAbility)} ${cardAbility.label} — ${cardAbility.desc || ""}${kwText(cardAbility)}`
            : `${abilitySymbol(cardAbility)} ${cardAbility.label}`;
        });
        abilityLine.addEventListener("keydown", (event) => event.stopPropagation());
      }

      const tick = document.createElement("button");
      tick.type = "button";
      tick.className = "gallery-tick";
      tick.dataset.charId = id;
      tick.classList.toggle("is-checked", isIncluded);
      tick.textContent = isIncluded ? "✓" : "";
      tick.setAttribute("aria-pressed", String(isIncluded));
      tick.setAttribute("aria-label", `${isIncluded ? "Quitar" : "Añadir"} a ${character.name} de la pool`);
      tick.addEventListener("click", (event) => {
        event.stopPropagation();
        if (excluded.has(id)) excluded.delete(id);
        else excluded.add(id);
        ui.fixedPoolActive = false;
        saveExcluded();
        renderGallery();
        focusTick(id);
      });

      const meta = document.createElement("div");
      meta.className = "gallery-card__meta";
      meta.append(rank, tick);
      card.append(image, meta, name, anime, stars, ...(abilityLine ? [abilityLine] : []));
      card.addEventListener("click", () => openDetail(character));
      card.addEventListener("keydown", (event) => {
        if (event.target !== card) return;
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          openDetail(character);
        }
      });
      fragment.append(card);
    });

    ui.galleryVisibleIds = rows.map(({ character }) => String(character.id));
    els.galleryGrid.replaceChildren(fragment);
    const count = document.getElementById("gallery-count");
    if (count) {
      count.textContent = rows.length + " visibles · " + included + " / " + characterCatalog.length + " en la pool";
    }
    if (els.galleryAnimeFilter) {
      els.galleryAnimeFilter.hidden = !ui.animeFilter;
      els.galleryAnimeFilter.textContent = ui.animeFilter ? `Anime: ${ui.animeFilter}` : "";
    }
    if (els.galleryAnimeClear) els.galleryAnimeClear.hidden = !ui.animeFilter;
  }

  function includeVisibleCharacters() {
    ui.galleryVisibleIds.forEach((id) => excluded.delete(String(id)));
    ui.fixedPoolActive = false;
    saveExcluded();
    renderGallery();
  }

  function excludeVisibleCharacters() {
    ui.galleryVisibleIds.forEach((id) => excluded.add(String(id)));
    ui.fixedPoolActive = false;
    saveExcluded();
    renderGallery();
  }

  function setAnimeFilter(anime) {
    ui.animeFilter = anime;
    els.galleryGrid.scrollTop = 0;
    renderGallery();
  }

  function clearAnimeFilter() {
    ui.animeFilter = "";
    els.galleryGrid.scrollTop = 0;
    renderGallery();
  }

  function abilityPoolIds() {
    const abilities = window.ABILITIES || {};
    return characterCatalog.filter((character) => Object.prototype.hasOwnProperty.call(abilities, String(character.id))).map((character) => character.id);
  }

  function syncConfigPools() {
    const select = els.configPool;
    if (!select) return;
    const current = select.value;
    const options = [
      { value: "personalizada", label: "Personalizada" },
      { value: "pinky", label: "Pinky · " + (window.PINKY_IDS || []).length },
      { value: "todos", label: "Todos · " + (window.FULL_POOL_IDS || []).length },
      { value: "habilidades", label: "⚡ Solo habilidades · " + abilityPoolIds().length },
    ];
    for (const name of Object.keys(pools)) {
      options.push({ value: "custom:" + name, label: "Pool «" + name + "» · " + pools[name].length });
    }
    select.replaceChildren();
    for (const option of options) {
      const el = document.createElement("option");
      el.value = option.value;
      el.textContent = option.label;
      select.append(el);
    }
    select.value = options.some((option) => option.value === current) ? current : "personalizada";
  }

  function renderPools() {
    const select = $("gallery-saved-pools");
    if (!select) return;
    const selected = select.value;
    select.replaceChildren();
    const empty = document.createElement("option");
    empty.value = "";
    empty.textContent = "—";
    select.append(empty);
    const pinky = document.createElement("option");
    pinky.value = "__pinky__";
    pinky.textContent = "Pinky";
    select.append(pinky);
    const completa = document.createElement("option");
    completa.value = "__completa__";
    completa.textContent = "Completa";
    select.append(completa);
    Object.keys(pools).forEach((name) => {
      const option = document.createElement("option");
      option.value = name;
      option.textContent = name;
      select.append(option);
    });
    if ([...select.options].some((option) => option.value === selected)) select.value = selected;
    updatePoolActions();
    syncConfigPools();
  }

  function openDetail(character) {
    detailCharacter = character;
    detailReturnFocus = document.activeElement;
    const modal = $("character-detail");
    if (!modal) return;
    const choices = loadImageChoices();
    const images = Array.isArray(character.images) && character.images.length
      ? character.images
      : [character.image];
    detailChoice = images.includes(choices[String(character.id)])
      ? choices[String(character.id)]
      : images[0];

    $("detail-image").src = detailChoice;
    $("detail-image").alt = character.name;
    $("detail-name").textContent = character.name;
    $("detail-anime").textContent = character.anime;
    const favorites = Number(character.favorites) || 0;
    if (els.detailFavorites) {
      els.detailFavorites.hidden = !favorites;
      els.detailFavorites.textContent = favorites ? "Favoritos: " + favorites.toLocaleString("es-ES") : "";
    }
    if (els.detailAbility) {
      const detailAbility = abilityFor(character);
      const detailStars = baseStars(character);
      els.detailAbility.hidden = !detailAbility;
      els.detailAbility.textContent = detailAbility
        ? `${"★".repeat(detailStars)} · ${abilitySymbol(detailAbility)} ${detailAbility.label} — ${detailAbility.desc || ""}${kwText(detailAbility)}`
        : "";
    }
    if (els.detailLinks) {
      els.detailLinks.replaceChildren();
      const links = [];
      if (String(character.id).startsWith("mal-")) {
        links.push(["MyAnimeList", "https://myanimelist.net/character/" + String(character.id).slice(4)]);
      }
      const anilistId = (character.images || []).map((url) => {
        const match = String(url).match(/anilistcdn\/character\/large\/b?(\d+)(?:-|\.)/);
        return match ? match[1] : "";
      }).find(Boolean);
      if (anilistId) links.push(["AniList", "https://anilist.co/character/" + anilistId]);
      links.forEach(([label, href]) => {
        const anchor = document.createElement("a");
        anchor.href = href;
        anchor.textContent = label;
        anchor.target = "_blank";
        anchor.rel = "noopener noreferrer";
        els.detailLinks.append(anchor);
      });
    }

    $("detail-in-pool").checked = !excluded.has(String(character.id));

    const host = $("detail-images");
    host.replaceChildren();
    images.forEach((url) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "detail-image-option";
      button.classList.toggle("is-selected", url === detailChoice);
      const image = document.createElement("img");
      image.src = url;
      image.alt = "";
      image.loading = "lazy";
      button.append(image);
      button.addEventListener("click", () => {
        detailChoice = url;
        $("detail-image").src = url;
        [...host.children].forEach((other) => other.classList.toggle("is-selected", other === button));
      });
      host.append(button);
    });
    modal.hidden = false;
    window.setTimeout(() => els.detailClose.focus({ preventScroll: true }), 20);
  }

  function closeDetail() {
    const modal = $("character-detail");
    if (modal) modal.hidden = true;
    if (detailReturnFocus && detailReturnFocus.isConnected) {
      detailReturnFocus.focus({ preventScroll: true });
    }
    detailReturnFocus = null;
  }

  function saveDetail() {
    const character = detailCharacter;
    if (!character) return;
    const choices = loadImageChoices();
    if (detailChoice) {
      choices[String(character.id)] = detailChoice;
      character.image = detailChoice;
      saveImageChoices(choices);
    }
    if ($("detail-in-pool").checked) excluded.delete(String(character.id));
    else excluded.add(String(character.id));
    ui.fixedPoolActive = false;
    saveExcluded();
    closeDetail();
    renderGallery();
  }

  function savePool() {
    const name = els.galleryPoolName.value.trim();
    if (!name) {
      showToast("Escribe un nombre para la pool.");
      return;
    }
    if (name === "__pinky__" || name === "__completa__") {
      showToast("Ese nombre está reservado.");
      return;
    }
    const isUpdate = Boolean(pools[name]) && name === els.gallerySavedPools.value;
    if (pools[name] && !isUpdate && !window.confirm("Ya existe la pool «" + name + "». ¿Sobrescribirla?")) return;
    pools[name] = characterCatalog
      .filter((character) => !excluded.has(String(character.id)))
      .map((character) => String(character.id));
    if (!persistPools()) {
      showToast("No se pudo guardar la pool.");
      return;
    }
    els.galleryPoolName.value = "";
    renderPools();
    els.gallerySavedPools.value = name;
    updatePoolActions();
    showToast(isUpdate ? "Pool «" + name + "» actualizada." : "Pool «" + name + "» guardada.");
  }

  function updatePoolActions() {
    if (!els.galleryDeletePool) return;
    const value = els.gallerySavedPools ? els.gallerySavedPools.value : "";
    els.galleryDeletePool.disabled = !value || value.startsWith("__");
    if (els.galleryRenamePool) els.galleryRenamePool.disabled = !value || value.startsWith("__");
  }

  function deletePool() {
    const name = els.gallerySavedPools.value;
    if (!name) return;
    if (name.startsWith("__")) {
      showToast("Las pools fijas no se pueden borrar.");
      return;
    }
    if (!window.confirm("¿Borrar la pool «" + name + "»?")) return;
    delete pools[name];
    if (!persistPools()) {
      showToast("No se pudo borrar la pool.");
      return;
    }
    renderPools();
    updatePoolActions();
    showToast("Pool «" + name + "» borrada.");
  }

  function renamePool() {
    const oldName = els.gallerySavedPools.value;
    if (!oldName || oldName.startsWith("__") || !pools[oldName]) return;
    const newName = els.galleryPoolName.value.trim();
    if (!newName) {
      showToast("Escribe el nombre nuevo en el campo de pool.");
      return;
    }
    if (newName === oldName) {
      showToast("Ese ya es el nombre de la pool.");
      return;
    }
    if (newName === "__pinky__" || newName === "__completa__") {
      showToast("Ese nombre está reservado.");
      return;
    }
    if (pools[newName]) {
      showToast("Ya existe una pool «" + newName + "». Elige otro nombre.");
      return;
    }
    const menuPointedHere = els.configPool.value === "custom:" + oldName;
    const ids = pools[oldName];
    delete pools[oldName];
    pools[newName] = ids;
    if (!persistPools()) {
      delete pools[newName];
      pools[oldName] = ids;
      showToast("No se pudo guardar la pool.");
      return;
    }
    renderPools();
    els.gallerySavedPools.value = newName;
    els.galleryPoolName.value = newName;
    updatePoolActions();
    if (menuPointedHere) {
      els.configPool.value = "custom:" + newName;
      syncConfigUi();
    }
    showToast("Pool «" + oldName + "» renombrada a «" + newName + "».");
  }

  // Easy editor: Tinder-style custom base stars + custom ability overlay.
  function knownEffects() {
    const effects = new Set();
    Object.values(window.ABILITIES || {}).forEach((a) => { if (a && a.effect) effects.add(a.effect); });
    MANUAL_EFFECTS.forEach((e) => effects.add(e));
    PASSIVE_EFFECTS.forEach((e) => effects.add(e));
    Object.keys(window.EFFECT_INFO || {}).forEach((e) => effects.add(e));
    return effects;
  }
  let editorIndex = 0;
  let editorAbilityLoadedId = "";
  let editorNameDraft = null;
  let editorRenderedId = "";
  const editorUndoStack = [];
  function customStarsCount() {
    return Object.entries(customStars).filter(([id, v]) => characterIndexById.has(id) && validStars(v) !== null).length;
  }
  function renderEditorStar() {
    if (!characterCatalog.length) return;
    editorIndex = Math.max(0, Math.min(characterCatalog.length - 1, editorIndex));
    const ch = characterCatalog[editorIndex];
    els.editorImg.src = ch.image || ch.cover || "";
    els.editorImg.onerror = () => { if (ch.images && ch.images[1] && els.editorImg.src !== ch.images[1]) els.editorImg.src = ch.images[1]; };
    els.editorImg.alt = ch.name || "";
    els.editorName.textContent = ch.name || "";
    els.editorAnime.textContent = ch.anime || "";
    const custom = validStars(customStars[String(ch.id)]);
    els.editorCurrent.textContent = custom !== null ? `Guardada: ${"★".repeat(custom)}` : `Por posición: ${"★".repeat(baseStarsForIndex(editorIndex))}`;
    els.editorProgress.textContent = `Con estrella propia: ${customStarsCount()} / ${characterCatalog.length} · #${editorIndex + 1}`;
    if (String(ch.id) !== editorRenderedId) { editorNameDraft = null; editorRenderedId = String(ch.id); }
    if (els.editorNameInput) els.editorNameInput.value = editorNameDraft !== null ? editorNameDraft : (ch.name || "");
    if (String(ch.id) !== editorAbilityLoadedId) {
      loadEditorAbility(String(ch.id));
    }
    const ab = abilityFor(ch);
    if (els.editorAbilityCurrent) els.editorAbilityCurrent.textContent = ab ? `Habilidad actual: ${ab.label || ab.effect} — ${ab.desc || ""} (${customAbilities[String(ch.id)] ? "editada por ti" : "original"})` : "Sin habilidad.";
    if (els.editorBakedInfo) {
      const countOf = (k) => bakedEditorData && bakedEditorData[k] ? Object.keys(bakedEditorData[k]).length : 0;
      els.editorBakedInfo.textContent = `Datos guardados en este archivo: ${countOf("stars")} estrellas · ${countOf("names")} nombres · ${countOf("abilities")} habilidades · ${countOf("pools")} pools. Sesión en este navegador: ${Object.keys(customStars).length} estrellas · ${Object.keys(customNames).length} nombres · ${Object.keys(customAbilities).length} habilidades · ${Object.keys(pools).length} pools.`;
    }
    syncEditorListSelection();
  }
  function editorAdvance() {
    if (editorIndex < characterCatalog.length - 1) editorIndex += 1;
    else showToast("Fin de la lista. Pulsa Atrás para revisarla.");
  }
  function editorPrev() {
    editorIndex = Math.max(0, editorIndex - 1);
    renderEditorStar();
  }
  function editorSaveName() {
    const ch = characterCatalog[editorIndex];
    if (!ch || !els.editorNameInput) return;
    const texto = validCustomName(els.editorNameInput.value);
    if (texto === null) { showToast("Escribe un nombre."); return; }
    customNames[String(ch.id)] = texto;
    const ok = saveJsonMap(CUSTOM_NAMES_KEY, customNames);
    applyCustomNames();
    renderEditorStar();
    renderEditorAbilitySearch();
    showToast(ok ? "Nombre guardado." : "No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }
  function editorRestoreName() {
    const ch = characterCatalog[editorIndex];
    if (!ch) return;
    delete customNames[String(ch.id)];
    const ok = saveJsonMap(CUSTOM_NAMES_KEY, customNames);
    applyCustomNames();
    renderEditorStar();
    renderEditorAbilitySearch();
    showToast(ok ? "Nombre original restaurado." : "No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }
  function editorSetStars(n) {
    const ch = characterCatalog[editorIndex];
    if (!ch) return;
    editorUndoStack.push({ id: String(ch.id), prev: customStars[String(ch.id)] });
    customStars[String(ch.id)] = n;
    const ok = saveJsonMap(CUSTOM_STARS_KEY, customStars);
    renderEditorStar();
    renderEditorAbilitySearch();
    if (!ok) showToast("No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }
  function editorUndo() {
    const last = editorUndoStack.pop();
    if (!last) { showToast("Nada que deshacer."); return; }
    if (last.prev === undefined) delete customStars[last.id];
    else customStars[last.id] = last.prev;
    const ok = saveJsonMap(CUSTOM_STARS_KEY, customStars);
    const idx = characterIndexById.get(last.id);
    if (idx !== undefined) editorIndex = idx;
    renderEditorStar();
    renderEditorAbilitySearch();
    if (!ok) showToast("No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }
  function editorResetStars() {
    Object.keys(customStars).forEach((k) => delete customStars[k]);
    const ok = saveJsonMap(CUSTOM_STARS_KEY, customStars);
    renderEditorStar();
    renderEditorAbilitySearch();
    showToast(ok ? "Estrellas personalizadas restablecidas." : "No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }
  let editorEffectsLoaded = false;
  function fillEditorEffects() {
    if (editorEffectsLoaded) return;
    editorEffectsLoaded = true;
    els.editorAbilityEffect.replaceChildren();
    [...knownEffects()].sort().forEach((effect) => {
      const opt = document.createElement("option");
      opt.value = effect;
      opt.textContent = effect;
      els.editorAbilityEffect.append(opt);
    });
  }
  let editorDescManual = false;
  function editorResolvedDesc(effect, params) {
    const info = effectInfo(effect);
    return info && info.desc ? renderDescTemplate(info.desc, resolveAbilityParams(effect, null, params || {})) : null;
  }
  function editorCurrentParams() {
    const out = {};
    if (!els.editorAbilityParams) return out;
    els.editorAbilityParams.querySelectorAll("input[data-param-key]").forEach((input) => {
      const key = input.dataset.paramKey;
      const def = Number(input.dataset.paramDef);
      const value = clampParamValue(def, Number(input.min), Number(input.max), input.value);
      if (value !== def) out[key] = value;
    });
    return out;
  }
  function renderEditorParams() {
    const effect = els.editorAbilityEffect.value;
    const info = effectInfo(effect);
    if (!els.editorAbilityExplain || !els.editorAbilityParams) return;
    els.editorAbilityExplain.textContent = info && info.explain ? `Qué hace: ${info.explain}` : "";
    els.editorAbilityParams.replaceChildren();
    const id = editorAbilityLoadedId;
    const stock = id ? (window.ABILITIES || {})[id] : null;
    const custom = id ? customAbilities[id] : null;
    const current = resolveAbilityParams(effect, stock && stock.params, custom && custom.params);
    (info && info.params ? info.params : []).forEach(([key, label, def, min, max]) => {
      const field = document.createElement("label");
      field.className = "editor-field";
      field.textContent = label;
      const input = document.createElement("input");
      input.type = "number";
      input.min = String(min);
      input.max = String(max);
      input.value = String(current[key] !== undefined ? current[key] : def);
      input.dataset.paramKey = key;
      input.dataset.paramDef = String(def);
      input.addEventListener("input", () => {
        if (!editorDescManual) {
          const generated = editorResolvedDesc(effect, editorCurrentParams());
          if (generated !== null) els.editorAbilityDesc.value = generated;
        }
      });
      field.append(input);
      els.editorAbilityParams.append(field);
    });
  }
  function loadEditorAbility(id) {
    editorAbilityLoadedId = String(id || "");
    const custom = customAbilities[String(id)];
    const stock = (window.ABILITIES || {})[String(id)];
    const src = custom || stock;
    if (src) {
      els.editorAbilityEffect.value = src.effect || "";
      els.editorAbilityLabel.value = src.label || "";
      els.editorAbilityDesc.value = src.desc || "";
      els.editorAbilityMana.value = src.mana ?? 1;
      if (els.editorAbilityTrigger) els.editorAbilityTrigger.value = src.trigger || "";
      if (els.editorAbilityLimit) els.editorAbilityLimit.value = src.limit || "";
    } else {
      els.editorAbilityLabel.value = "";
      els.editorAbilityDesc.value = "";
      els.editorAbilityMana.value = 1;
      if (els.editorAbilityTrigger) els.editorAbilityTrigger.value = "";
      if (els.editorAbilityLimit) els.editorAbilityLimit.value = "";
    }
    const infoNow = effectInfo(els.editorAbilityEffect.value);
    editorDescManual = Boolean(custom && custom.desc && infoNow && infoNow.desc && custom.desc !== editorResolvedDesc(els.editorAbilityEffect.value, custom.params || {}));
    if (!custom && infoNow && infoNow.desc) els.editorAbilityDesc.value = editorResolvedDesc(els.editorAbilityEffect.value, (stock && stock.params) || {});
    renderEditorParams();
    els.editorAbilityCurrent.textContent = src ? `Habilidad actual: ${src.label || src.effect} — ${src.desc || ""} (${custom ? "editada por ti" : "original"})${kwText(abilityFor(characterCatalog[editorIndex]))}` : "Sin habilidad.";
  }
  function editorCharMarks(c) {
    const marks = [];
    if (validStars(customStars[String(c.id)]) !== null) marks.push("★");
    if (validCustomName(customNames[String(c.id)]) !== null) marks.push("✎");
    if (customAbilities[String(c.id)]) marks.push("⚡");
    return marks.join(" ");
  }
  function syncEditorListSelection(scroll = true) {
    if (!els.editorAbilityResults) return;
    const ch = characterCatalog[editorIndex];
    els.editorAbilityResults.querySelectorAll(".editor-list-row").forEach((row) => {
      const active = Boolean(ch && row.dataset.id === String(ch.id));
      row.classList.toggle("is-selected", active);
      row.setAttribute("aria-selected", active ? "true" : "false");
      if (active && scroll) row.scrollIntoView({ block: "nearest" });
    });
  }
  function selectEditorCharacter(index) {
    editorIndex = Math.max(0, Math.min(characterCatalog.length - 1, index));
    renderEditorStar();
  }
  function renderEditorAbilitySearch() {
    const box = els.editorAbilityResults;
    if (!box) return;
    const q = (els.editorAbilitySearch.value || "").trim().toLowerCase();
    const qNum = q.replace(/^#/, "");
    const scrollTop = box.scrollTop;
    box.replaceChildren();
    const matches = characterCatalog.filter((c, i) => !q || String(c.name || "").toLowerCase().includes(q) || String(stockNames.get(String(c.id)) || "").toLowerCase().includes(q) || String(c.anime || "").toLowerCase().includes(q) || String(i + 1) === qNum);
    matches.forEach((c) => {
      const idx = characterIndexById.get(String(c.id));
      const row = document.createElement("button");
      row.type = "button";
      row.className = "editor-list-row";
      row.dataset.id = String(c.id);
      row.dataset.index = String(idx === undefined ? 0 : idx);
      row.setAttribute("role", "option");
      const num = document.createElement("span");
      num.className = "editor-list-num";
      num.textContent = `#${(idx === undefined ? 0 : idx) + 1}`;
      const img = document.createElement("img");
      img.className = "editor-list-thumb";
      img.src = c.image || c.cover || "";
      img.alt = "";
      img.loading = "lazy";
      img.onerror = () => { if (c.images && c.images[1] && img.src !== c.images[1]) img.src = c.images[1]; };
      const main = document.createElement("span");
      main.className = "editor-list-main";
      const nm = document.createElement("strong");
      nm.textContent = c.name || "";
      const an = document.createElement("small");
      an.textContent = c.anime || "";
      main.append(nm, an);
      const marks = document.createElement("span");
      marks.className = "editor-list-marks";
      marks.textContent = editorCharMarks(c);
      row.append(num, img, main, marks);
      box.append(row);
    });
    if (els.editorListCount) els.editorListCount.textContent = `(${matches.length})`;
    box.scrollTop = scrollTop;
    syncEditorListSelection(false);
  }
  function editorSaveAbility(notify = true) {
    const id = editorAbilityLoadedId;
    const ch = characterCatalog[editorIndex];
    if (!id || !ch) { if (notify) showToast("Elige primero un personaje en la lista."); return null; }
    const effect = els.editorAbilityEffect.value;
    if (!knownEffects().has(effect)) { if (notify) showToast("Elige un efecto válido."); return null; }
    const savedAbility = { effect, label: els.editorAbilityLabel.value.trim(), desc: els.editorAbilityDesc.value.trim(), mana: Math.max(0, Math.min(9, Math.floor(Number.isFinite(Number(els.editorAbilityMana.value)) ? Number(els.editorAbilityMana.value) : 1))) };
    const savedParams = editorCurrentParams();
    if (Object.keys(savedParams).length) savedAbility.params = savedParams;
    if (els.editorAbilityTrigger && els.editorAbilityTrigger.value) savedAbility.trigger = els.editorAbilityTrigger.value;
    if (els.editorAbilityLimit && els.editorAbilityLimit.value) savedAbility.limit = els.editorAbilityLimit.value;
    customAbilities[id] = savedAbility;
    const ok = saveJsonMap(CUSTOM_ABILITIES_KEY, customAbilities);
    loadEditorAbility(id);
    renderEditorStar();
    renderEditorAbilitySearch();
    if (notify) showToast(ok ? `Habilidad guardada para ${ch.name}.` : "No se pudo guardar: el navegador bloqueó el almacenamiento.");
    return ok;
  }
  let editorBakedBaseline = null;
  function editorDataSnapshot() {
    return JSON.stringify({ stars: customStars, names: customNames, abilities: customAbilities, pools });
  }
  function editorDirtySinceOpen() {
    return editorBakedBaseline !== null && editorDataSnapshot() !== editorBakedBaseline;
  }
  function editorSaveAll() {
    const id = editorAbilityLoadedId;
    const ch = characterCatalog[editorIndex];
    if (!id || !ch) { showToast("Elige primero un personaje en la lista."); return; }
    const texto = els.editorNameInput ? validCustomName(els.editorNameInput.value) : null;
    if (texto === null) { showToast("Escribe un nombre para el personaje."); return; }
    if (texto === (stockNames.get(id) || "")) delete customNames[id];
    else customNames[id] = texto;
    applyCustomNames();
    editorNameDraft = texto;
    const stock = S.starsForIndex(editorIndex);
    const current = baseStarsForIndex(editorIndex);
    if (current === stock) delete customStars[id];
    else customStars[id] = current;
    const okAbility = editorSaveAbility(false);
    if (okAbility === null) { showToast("Elige un efecto válido."); return; }
    const okNames = saveJsonMap(CUSTOM_NAMES_KEY, customNames);
    const okStars = saveJsonMap(CUSTOM_STARS_KEY, customStars);
    renderEditorStar();
    renderEditorAbilitySearch();
    const displayName = characterCatalog[editorIndex].name || ch.name;
    if (!(okAbility && okNames && okStars)) { showToast("No se pudo guardar todo: el navegador bloqueó el almacenamiento."); return; }
    if (downloadGameWithData()) { editorBakedBaseline = editorDataSnapshot(); showToast(`Todo guardado para ${displayName} y juego descargado: reemplaza el archivo anterior por el descargado.`); }
  }
  function editorRemoveAbility() {
    const id = editorAbilityLoadedId;
    const ch = characterCatalog[editorIndex];
    if (!id || !ch) { showToast("Elige primero un personaje en la lista."); return; }
    delete customAbilities[id];
    const ok = saveJsonMap(CUSTOM_ABILITIES_KEY, customAbilities);
    loadEditorAbility(id);
    renderEditorStar();
    renderEditorAbilitySearch();
    showToast(ok ? `Habilidad personalizada quitada de ${ch.name}: vuelve la original.` : "No se pudo guardar: el navegador bloqueó el almacenamiento.");
  }

  function downloadGameWithData() {
    const data = { stars: customStars, names: customNames, abilities: customAbilities, pools };
    const json = JSON.stringify(data).replace(/</g, "\\u003c");
    const html = "<!DOCTYPE html>\n" + document.documentElement.outerHTML;
    const startMark = "/*BAKED_START*/";
    const endMark = "/*BAKED_END*/";
    const start = html.indexOf(startMark);
    const end = start >= 0 ? html.indexOf(endMark, start) : -1;
    if (start < 0 || end < 0) { showToast("Esta página no lleva el bloque de datos: abre OpeningAuction.html, no la versión de desarrollo."); return false; }
    const replaced = html.slice(0, start + startMark.length) + json + html.slice(end);
    const blob = new Blob([replaced], { type: "text/html" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = "OpeningAuction.html";
    document.body.append(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    return true;
  }

  function exportData() {
    const data = {
      app: "OpeningAuction",
      version: 1,
      excluded: [...excluded],
      pools,
      imageChoices: loadImageChoices(),
      customStars,
      customAbilities,
      customNames,
    };
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = "opening-auction-data.json";
    document.body.append(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  async function importData(file) {
    const text = await file.text();
    let data;
    try {
      data = JSON.parse(text);
    } catch {
      throw new Error("El archivo no es un JSON válido.");
    }
    if (!data || data.app !== "OpeningAuction") {
      throw new Error("Ese archivo no es una exportación de Opening Auction.");
    }
    const cleanIds = (list) => (Array.isArray(list) ? list : [])
      .map((id) => String(id))
      .filter(Boolean);
    const cleanPools = {};
    const incomingPools = data.pools && typeof data.pools === "object" ? data.pools : data.pulls;
    if (incomingPools && typeof incomingPools === "object") {
      Object.entries(incomingPools).forEach(([name, ids]) => {
        if (name && !name.startsWith("__")) cleanPools[name] = cleanIds(ids);
      });
    }
    const cleanChoices = {};
    if (data.imageChoices && typeof data.imageChoices === "object") {
      Object.entries(data.imageChoices).forEach(([id, url]) => {
        if (id && typeof url === "string" && url) cleanChoices[id] = url;
      });
    }
    const nextExcluded = cleanIds(data.excluded);
    if (!writeStorage(GALLERY_EXCLUDED_KEY, JSON.stringify(nextExcluded))) throw new Error("No se pudo importar la selección.");
    if (!persistPools()) throw new Error("No se pudieron importar las pools.");
    if (!writeStorage(IMAGE_CHOICES_KEY, JSON.stringify(cleanChoices))) throw new Error("No se pudieron importar las imágenes.");
    let cleanStars = null;
    let cleanAbilities = null;
    let cleanNames = null;
    if (Object.prototype.hasOwnProperty.call(data, "customStars") && data.customStars && typeof data.customStars === "object") {
      cleanStars = {};
      Object.entries(data.customStars).forEach(([id, value]) => {
        const stars = validStars(value);
        if (characterIndexById.has(id) && stars !== null) cleanStars[id] = stars;
      });
    }
    if (Object.prototype.hasOwnProperty.call(data, "customAbilities") && data.customAbilities && typeof data.customAbilities === "object") {
      cleanAbilities = {};
      const effects = knownEffects();
      Object.entries(data.customAbilities).forEach(([id, ability]) => {
        if (!characterIndexById.has(id) || !ability || typeof ability !== "object") return;
        if (typeof ability.effect !== "string" || !effects.has(ability.effect)) return;
        cleanAbilities[id] = {
          effect: ability.effect,
          label: String(ability.label || "").slice(0, 120),
          desc: String(ability.desc || "").slice(0, 500),
          mana: Math.max(0, Math.min(9, Math.floor(Number.isFinite(Number(ability.mana)) ? Number(ability.mana) : 1))),
        };
        if (typeof ability.altImage === "string" && ability.altImage) cleanAbilities[id].altImage = ability.altImage;
        if (ability.params && typeof ability.params === "object") {
          const cleanedParams = resolveAbilityParams(ability.effect, null, ability.params);
          const infoClean = effectInfo(ability.effect);
          const keptParams = {};
          (infoClean && infoClean.params ? infoClean.params : []).forEach(([key, , def]) => { if (cleanedParams[key] !== def) keptParams[key] = cleanedParams[key]; });
          if (Object.keys(keptParams).length) cleanAbilities[id].params = keptParams;
        }
      });
    }
    if (Object.prototype.hasOwnProperty.call(data, "customNames") && data.customNames && typeof data.customNames === "object") {
      cleanNames = {};
      Object.entries(data.customNames).forEach(([id, value]) => {
        const name = validCustomName(value);
        if (characterIndexById.has(id) && name !== null) cleanNames[id] = name;
      });
    }
    if (cleanStars) {
      Object.keys(customStars).forEach((id) => delete customStars[id]);
      Object.assign(customStars, cleanStars);
    }
    if (cleanAbilities) {
      Object.keys(customAbilities).forEach((id) => delete customAbilities[id]);
      Object.assign(customAbilities, cleanAbilities);
    }
    if (cleanNames) {
      Object.keys(customNames).forEach((id) => delete customNames[id]);
      Object.assign(customNames, cleanNames);
      applyCustomNames();
    }
    excluded.clear();
    nextExcluded.forEach((id) => excluded.add(id));
    Object.keys(pools).forEach((name) => delete pools[name]);
    Object.assign(pools, cleanPools);
    ui.fixedPoolActive = false;
    renderPools();
    renderGallery();
    updatePoolActions();
    showToast("Datos importados.");
  }

  function setExcludedToPool(ids) {
    const keep = new Set((ids || []).map(String));
    excluded.clear();
    characterCatalog.forEach((character) => {
      if (!keep.has(String(character.id))) excluded.add(String(character.id));
    });
    saveExcluded();
  }

  function editCustomPool() {
    const value = els.configPool.value;
    if (!value.startsWith("custom:")) return;
    const name = value.slice(7);
    if (!pools[name]) return;
    setExcludedToPool(pools[name]);
    ui.fixedPoolActive = false;
    openGallery();
    els.gallerySavedPools.value = name;
    els.galleryPoolName.value = name;
    updatePoolActions();
  }

  function applyPool() {
    const name = $("gallery-saved-pools").value;
    if (!name) return;
    const fixed = name === "__pinky__" ? "Pinky" : name === "__completa__" ? "Completa" : "";
    if (!fixed && !pools[name]) return;
    const ids =
      fixed === "Pinky"
        ? window.PINKY_IDS || []
        : fixed === "Completa"
          ? window.FULL_POOL_IDS || []
          : pools[name];
    setExcludedToPool(ids);
    if (!fixed) els.galleryPoolName.value = name;
    ui.fixedPoolActive = Boolean(fixed);
    renderGallery();
    updatePoolActions();
    showToast(fixed ? `Pool ${fixed} aplicada.` : `Pool «${name}» aplicada.`);
  }

  function selectAllCharacters() {
    excluded.clear();
    ui.fixedPoolActive = false;
    saveExcluded();
    renderGallery();
  }

  function selectNoCharacters() {
    characterCatalog.forEach((character) => excluded.add(String(character.id)));
    ui.fixedPoolActive = false;
    saveExcluded();
    renderGallery();
  }

  function openGallery() {
    galleryReturnFocus = document.activeElement;
    renderPools();
    renderGallery();
    els.galleryModal.hidden = false;
    document.body.style.overflow = "hidden";
    window.setTimeout(() => { if (els.gallerySearch) els.gallerySearch.focus({ preventScroll: true }); }, 20);
  }

  function closeGallery() {
    closeDetail();
    els.galleryModal.hidden = true;
    document.body.style.overflow = "";
    if (galleryReturnFocus && galleryReturnFocus.isConnected) {
      galleryReturnFocus.focus({ preventScroll: true });
    }
    galleryReturnFocus = null;
  }

  function focusableElements(container) {
    if (!container) return [];
    return [...container.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')]
      .filter((element) => !element.hidden && element.offsetParent !== null);
  }

  function trapFocus(event, container) {
    const items = focusableElements(container);
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus({ preventScroll: true });
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus({ preventScroll: true });
    }
  }

  function initDots(caps) {
    const capsList = Array.isArray(caps) ? caps : [caps, caps];
    els.dots.forEach((host, pid) => {
      host.replaceChildren();
      const cap = Number.isInteger(capsList[pid]) && capsList[pid] >= 1 ? capsList[pid] : S.MAX_ITEMS;
      for (let i = 0; i < cap; i += 1) {
        host.append(document.createElement("span"));
      }
    });
  }

  function syncDots(pid, cap) {
    const host = els.dots[pid];
    if (!host || host.querySelectorAll("span").length === cap) return;
    host.replaceChildren();
    for (let i = 0; i < cap; i += 1) {
      host.append(document.createElement("span"));
    }
  }

  // Normal slots only. Invoked / Makima-stolen / moved cards sit in the
  // unlimited yellow slots below and never consume a normal slot.
  function effectiveCap(pid) {
    return S.maxItemsFor(ui.game, pid);
  }

  function bindEvents() {
    els.btnPlay.addEventListener("click", openSetup);
    els.btnContinue.addEventListener("click", resumeGame);
    els.btnGallery.addEventListener("click", openGallery);
    els.btnGalleryClose.addEventListener("click", closeGallery);
    let gallerySearchTimer = null;
    els.gallerySearch.addEventListener("input", () => {
      ui.gallerySearch = els.gallerySearch.value;
      clearTimeout(gallerySearchTimer);
      gallerySearchTimer = setTimeout(() => {
        els.galleryGrid.scrollTop = 0;
        renderGallery();
      }, 150);
    });
    els.gallerySort.addEventListener("change", () => {
      ui.gallerySort = els.gallerySort.value;
      els.galleryGrid.scrollTop = 0;
      renderGallery();
    });
    els.galleryGender.addEventListener("change", () => {
      els.galleryGrid.scrollTop = 0;
      renderGallery();
    });
    if (els.galleryOnlyAbilities) {
      els.galleryOnlyAbilities.addEventListener("change", () => {
        els.galleryGrid.scrollTop = 0;
        renderGallery();
      });
    }
    els.galleryAnimeClear.addEventListener("click", clearAnimeFilter);
    els.gallerySelectAll.addEventListener("click", selectAllCharacters);
    els.gallerySelectNone.addEventListener("click", selectNoCharacters);
    els.galleryIncludeVisible.addEventListener("click", includeVisibleCharacters);
    els.galleryExcludeVisible.addEventListener("click", excludeVisibleCharacters);
    els.gallerySavePool.addEventListener("click", savePool);
    els.galleryPoolName.addEventListener("keydown", (event) => {
      if (event.key === "Enter") savePool();
    });
    els.galleryDeletePool.addEventListener("click", deletePool);
    els.galleryRenamePool.addEventListener("click", renamePool);
    els.configPoolEdit.addEventListener("click", editCustomPool);
    els.gallerySavedPools.addEventListener("change", () => {
      applyPool();
      updatePoolActions();
    });
    els.btnExportData.addEventListener("click", exportData);
    els.btnEditor.addEventListener("click", () => { editorBakedBaseline = editorDataSnapshot(); fillEditorEffects(); showScreen("editor"); renderEditorStar(); renderEditorAbilitySearch(); });
    els.btnEditorBack.addEventListener("click", () => {
      if (editorDirtySinceOpen() && downloadGameWithData()) {
        editorBakedBaseline = editorDataSnapshot();
        showToast("Cambios de la sesión horneados y descargados: reemplaza tu archivo por el descargado.");
      }
      showScreen("start");
    });
    document.querySelectorAll(".editor-star-btn").forEach((button) => {
      button.addEventListener("click", () => editorSetStars(Number(button.dataset.stars) || 1));
    });
    els.editorSkip.addEventListener("click", () => { editorAdvance(); renderEditorStar(); });
    els.editorUndo.addEventListener("click", editorUndo);
    els.editorReset.addEventListener("click", editorResetStars);
    els.editorPrev.addEventListener("click", editorPrev);
    els.editorNameSave.addEventListener("click", editorSaveName);
    if (els.editorNameInput) els.editorNameInput.addEventListener("input", () => { editorNameDraft = els.editorNameInput.value; });
    els.editorNameRestore.addEventListener("click", editorRestoreName);
    els.editorAbilitySearch.addEventListener("input", renderEditorAbilitySearch);
    els.editorAbilityResults.addEventListener("click", (event) => {
      const row = event.target.closest(".editor-list-row");
      if (row) selectEditorCharacter(Number(row.dataset.index));
    });
    els.editorAbilityEffect.addEventListener("change", () => {
      editorDescManual = false;
      const generated = editorResolvedDesc(els.editorAbilityEffect.value, editorCurrentParams());
      if (generated !== null) els.editorAbilityDesc.value = generated;
      if (els.editorAbilityTrigger) els.editorAbilityTrigger.value = "";
      if (els.editorAbilityLimit) els.editorAbilityLimit.value = ((window.KEYWORD_DEFAULTS || {})[els.editorAbilityEffect.value] || {}).limit || "";
      renderEditorParams();
    });
    els.editorAbilityDesc.addEventListener("input", () => { editorDescManual = true; });
    els.editorAbilitySave.addEventListener("click", editorSaveAll);
    els.editorAbilityRemove.addEventListener("click", editorRemoveAbility);
    els.btnImportData.addEventListener("click", () => els.importDataFile.click());
    els.importDataFile.addEventListener("change", async () => {
      const file = els.importDataFile.files[0];
      if (!file) return;
      try {
        await importData(file);
      } catch (error) {
        showToast(error.message || "No se pudo importar el archivo.");
      } finally {
        els.importDataFile.value = "";
      }
    });
    $("detail-close").addEventListener("click", closeDetail);
    $("detail-save").addEventListener("click", saveDetail);
    $("character-detail").addEventListener("click", (event) => {
      if (event.target.id === "character-detail") closeDetail();
    });
    els.galleryModal.addEventListener("click", (event) => {
      if (event.target === els.galleryModal) closeGallery();
    });
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        if (els.characterDetail && !els.characterDetail.hidden) closeDetail();
        else if (!els.historyModal.hidden) closeHistory();
        else if (!els.galleryModal.hidden) closeGallery();
      } else if (event.key === "Tab" && !els.galleryModal.hidden) {
        trapFocus(event, els.characterDetail.hidden ? els.galleryPanel : els.detailPanel);
      }
    });
    els.btnSetupBack.addEventListener("click", () => showScreen("start"));
    els.playerInputs.forEach((input) => input.addEventListener("input", syncStarterNames));
    els.starterButtons.forEach((button) => {
      button.addEventListener("click", () => {
        const value = button.dataset.starter;
        selectStarter(value === "random" ? "random" : Number(value));
      });
    });
    els.btnCompetitive?.addEventListener("click", () => {
      const setVal = (el, v) => { if (!el) return; el.value = v; el.dispatchEvent(new Event("change", { bubbles: true })); };
      setVal(els.configTheme, "characters");
      setVal(els.configGender, "all");
      setVal(els.configPool, "habilidades");
      if (els.configCount) { els.configCount.value = "10"; els.configCount.dispatchEvent(new Event("input", { bubbles: true })); }
      setVal(els.configCatalog, "all");
      setVal(els.configMode, "abilities");
      setVal(els.configOrder, "loser");
      if (els.configMoney) { els.configMoney.value = "30";
      if (els.configMana) els.configMana.value = "5"; els.configMoney.dispatchEvent(new Event("input", { bubbles: true })); }
      syncConfigUi();
      showToast("Formato competitivo seleccionado.");
    });
    els.btnStart.addEventListener("click", startGame);
    els.playerInputs.forEach((input) => {
      input.addEventListener("keydown", (event) => {
        if (event.key === "Enter") startGame();
      });
    });

    [els.configTheme, els.configGender, els.configPool, els.configCount, els.configCatalog, els.configMode, els.configEra, els.configOrder, els.configClip].forEach((field) => {
      field.addEventListener("change", syncConfigUi);
    });
    els.configMoney.addEventListener("input", syncConfigUi);
    els.configCount.addEventListener("input", syncConfigUi);
    els.characterImage.addEventListener("error", () => {
      const character = ui.current;
      if (!character || els.characterImage.dataset.fallbackTried) return;
      if (!Array.isArray(character.images) || character.images.length < 2) return;
      els.characterImage.dataset.fallbackTried = "1";
      const fallback = character.images[1];
      if (fallback && els.characterImage.src !== fallback) els.characterImage.src = fallback;
    });
    els.btnQuit.addEventListener("click", quitGame);
    els.btnPrev.addEventListener("click", goPrev);
    els.btnNext.addEventListener("click", goNext);
    if (els.btnPassTurn) els.btnPassTurn.addEventListener("click", () => passTurn());
    (els.btnPassTurnResults || []).forEach((btn) => { if (btn) btn.addEventListener("click", () => passTurn(Number(btn.dataset.player))); });
    (els.btnPassTurns || []).forEach((btn) => { if (btn) btn.addEventListener("click", () => passTurn(Number(btn.dataset.player))); });
    els.btnClear.addEventListener("click", clearCurrent);
    els.btnUnsold.addEventListener("click", markUnsold);
    els.btnReplay.addEventListener("click", replayClip);
    els.btnFull.addEventListener("click", toggleFull);
    els.btnReveal.addEventListener("click", revealBlind);
    els.btnHistory.addEventListener("click", openHistory);
    els.ownedStrips.forEach((strip) => {
      if (strip) strip.addEventListener("click", openHistory);
    });
    (els.ownedMovedStrips || []).forEach((strip) => {
      if (strip) strip.addEventListener("click", openHistory);
    });
    els.historyClose.addEventListener("click", closeHistory);
    els.historyTargetCancel.addEventListener("click", cancelTargeting);
    els.abilitiesBlocks.forEach((block, pid) => {
      block.addEventListener("click", (event) => {
        const button = event.target.closest(".ability-btn");
        if (!button || button.disabled) return;
        if (button.dataset.discardNanami) discardNanami(pid);
        else if (button.dataset.manualIndex !== undefined) activateManualAbility(pid, Number(button.dataset.manualIndex));
      });
    });
    els.resultsAbilities.forEach((block, pid) => {
      if (!block) return;
      block.addEventListener("click", (event) => {
        const button = event.target.closest(".ability-btn");
        if (!button || button.disabled) return;
        if (button.dataset.discardNanami) discardNanami(pid);
        else if (button.dataset.manualIndex !== undefined) activateManualAbility(pid, Number(button.dataset.manualIndex));
      });
    });
    els.historyItems.forEach((container) => {
      container.addEventListener("click", (event) => {
        const card = event.target.closest(".history-card.is-targetable");
        if (!card || !ui.targeting) return;
        if (card.dataset.invokedIndex !== undefined) resolveInvokedTarget(Number(card.dataset.invokedIndex));
        else resolveTarget(Number(card.dataset.index));
      });
    });
    els.videoClickLayer.addEventListener("click", toggleVideoFromLayer);
    els.overlayPlay.addEventListener("click", onOverlayPlay);
    els.overlaySkip.addEventListener("click", onOverlaySkip);

    for (let pid = 0; pid < 2; pid += 1) {
      els.bids[pid].addEventListener("input", () => onBidInput(pid));
      els.bids[pid].addEventListener("blur", () => onBidBlur(pid));
      els.blindInputs[pid].addEventListener("input", () => onBlindInput(pid));
      els.win[pid].addEventListener("click", () => recordWin(pid));
      els.minus[pid].addEventListener("click", onStep);
      els.plus[pid].addEventListener("click", onStep);
    }

    els.video.addEventListener("playing", () => {
      if (!ui.current || !ui.game) return;
      clearPlayTimer();
      hideOverlay();
      if (ui.mode === "clip") {
        ui.playStarted = true;
        startClipTimer();
        if (!ui.biddingOpen) els.stageBadgeText.textContent = "ESCUCHANDO · 10 S";
        else els.stageBadgeText.textContent = "REPRODUCIENDO";
      } else {
        els.stageBadgeText.textContent = "VÍDEO COMPLETO";
      }
    });

    els.video.addEventListener("timeupdate", () => {
      if (ui.mode !== "clip" || !ui.playStarted) return;
      if (els.video.currentTime >= ui.clipEnd - 0.05) finishClip();
    });

    els.video.addEventListener("ended", () => {
      if (ui.mode === "clip") {
        finishClip();
      } else {
        els.btnFull.textContent = "Volver al clip";
        els.stageNote.textContent = "Fin del vídeo. Vuelve al clip cuando quieras.";
      }
    });

    els.video.addEventListener("pause", () => {
      clearPlayTimer();
      if (ui.mode === "clip") clearClipTimer();
    });

    if (els.configAutoPass) {
      els.configAutoPass.addEventListener("change", () => {
        ui.autoPass = Boolean(els.configAutoPass.checked);
        saveAutoPassSetting(ui.autoPass);
      });
    }
    els.btnRematch.addEventListener("click", rematch);
    els.btnResultsMenu.addEventListener("click", () => showScreen("start"));
    els.btnResultsStart.addEventListener("click", () => showScreen("start"));
    if (els.btnFinalPoints) {
      els.btnFinalPoints.addEventListener("click", () => {
        ui.finalPoints = true;
        renderResults();
      });
    }
  }

  function init() {
    els.catalogCount.textContent = String(catalog.length);
    if (els.charactersCount) els.charactersCount.textContent = String(characterCatalog.length);
    ui.autoPass = loadAutoPassSetting();
    syncConfigPools();
    applySavedConfig();
    syncAutoPassUi();
    initDots();
    bindEvents();
    syncStarterNames();
    syncConfigUi();
    selectStarter(ui.starter);
    updateContinueButton();
    showScreen("start");
  }

  init();
})();
