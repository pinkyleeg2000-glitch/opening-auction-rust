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
    btnPlay: $("btn-play"),
    btnContinue: $("btn-continue"),
    btnGallery: $("btn-gallery"),
    galleryModal: $("gallery-modal"),
    btnGalleryClose: $("btn-gallery-close"),
    galleryGrid: $("gallery-grid"),
    gallerySearch: $("gallery-search"),
    gallerySort: $("gallery-sort"),
    galleryGender: $("gallery-gender"),
    galleryAnimeFilter: $("gallery-anime-filter"),
    galleryAnimeClear: $("gallery-anime-clear"),
    galleryCount: $("gallery-count"),
    gallerySelectAll: $("gallery-select-all"),
    gallerySelectNone: $("gallery-select-none"),
    galleryIncludeVisible: $("gallery-include-visible"),
    galleryExcludeVisible: $("gallery-exclude-visible"),
    galleryPullName: $("gallery-pull-name"),
    gallerySavePull: $("gallery-save-pull"),
    galleryDeletePull: $("gallery-delete-pull"),
    gallerySavedPulls: $("gallery-saved-pulls"),
    btnExportData: $("btn-export-data"),
    btnImportData: $("btn-import-data"),
    importDataFile: $("import-data-file"),
    galleryPanel: document.querySelector(".gallery-panel"),
    characterDetail: $("character-detail"),
    detailPanel: document.querySelector(".character-detail__panel"),
    detailImage: $("detail-image"),
    detailName: $("detail-name"),
    detailAnime: $("detail-anime"),
    detailFavorites: $("detail-favorites"),
    detailLinks: $("detail-links"),
    detailImages: $("detail-images"),
    detailInPull: $("detail-in-pull"),
    detailSave: $("detail-save"),
    detailClose: $("detail-close"),
    btnSetupBack: $("btn-setup-back"),
    playerInputs: [$("player-0"), $("player-1")],
    starterButtons: [$("starter-0"), $("starter-1"), $("starter-random")],
    starterNames: [$("starter-name-0"), $("starter-name-1")],
    btnStart: $("btn-start"),
    setupError: $("setup-error"),
    setupCopy: $("setup-copy"),
    setupFineprint: $("setup-fineprint"),
    starterField: document.querySelector(".starter-field"),
    configTheme: $("config-theme"),
    configEra: $("config-era"),
    configGender: $("config-gender"),
    configCountLabel: $("config-count-label"),
    configCount: $("config-count"),
    configCatalog: $("config-catalog"),
    configMode: $("config-mode"),
    configOrder: $("config-order"),
    configClip: $("config-clip"),
    configMoney: $("config-money"),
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
    btnReplay: $("btn-replay"),
    btnFull: $("btn-full"),
    stageNote: $("stage-note"),
    btnPrev: $("btn-prev"),
    gameHint: $("game-hint"),
    btnReveal: $("btn-reveal"),
    btnClear: $("btn-clear"),
    btnUnsold: $("btn-unsold"),
    btnNext: $("btn-next"),
    btnNextLabel: $("btn-next-label"),
    resultsNames: [$("results-name-0"), $("results-name-1")],
    resultsSaldos: [$("results-saldo-0"), $("results-saldo-1")],
    resultsItems: [$("results-items-0"), $("results-items-1")],
    resultsNote: $("results-note"),
    resultsLead: $("results-lead"),
    resultsTop: $("results-top"),
    unsoldNote: $("unsold-note"),
    btnRematch: $("btn-rematch"),
    btnResultsMenu: $("btn-results-menu"),
    btnResultsStart: $("btn-results-start"),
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
    fixedPullActive: false,
  };

  const money = (value) => `${value} €`;
  const playerName = (pid) => ui.game.players[pid].name;
  const clipNote = () => (ui.clipMode === "random" ? "10 s Random." : "10 s Drop.");
  const GALLERY_EXCLUDED_KEY = "openingAuctionExcludedV1";
  const GALLERY_PULLS_KEY = "openingAuctionPullsV1";
  const IMAGE_CHOICES_KEY = "openingAuctionImageChoicesV1";
  const CONFIG_KEY = "openingAuctionConfigV1";
  const GAME_KEY = "openingAuctionGameV1";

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

  function loadPulls() {
    try {
      const saved = JSON.parse(readStorage(GALLERY_PULLS_KEY) || "{}");
      return saved && typeof saved === "object" ? saved : {};
    } catch {
      return {};
    }
  }

  const excluded = loadExcluded();
  const pulls = loadPulls();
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
  }

  function saveConfig(config, names) {
    writeStorage(CONFIG_KEY, JSON.stringify({
      names,
      starter: ui.starter,
      theme: config.theme,
      gender: config.gender,
      count: config.count,
      catalog: els.configCatalog.value,
      era: config.era,
      mode: config.gameMode,
      order: config.startOrder,
      clip: config.clipMode,
      money: config.startingMoney,
    }));
  }

  function saveGame() {
    if (!ui.game || S.isComplete(ui.game)) return;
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
        fixedPullActive: ui.fixedPullActive,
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
      return !S.isComplete(game);
    } catch {
      return false;
    }
  }

  function loadGameSave() {
    try {
      const saved = JSON.parse(readStorage(GAME_KEY) || "null");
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
    ui.theme = state.theme === "characters" ? "characters" : "openings";
    ui.gender = ["male", "female", "other"].includes(state.gender) ? state.gender : "all";
    ui.era = ["pre2010", "2010s", "2020s"].includes(state.era) ? state.era : "all";
    ui.count = Number.isInteger(state.count) ? state.count : ui.game.openings.length;
    ui.catalogLimit = Number.isInteger(state.catalogLimit) ? state.catalogLimit : ui.game.openings.length;
    ui.catalogAll = Boolean(state.catalogAll);
    ui.clipMode = state.clipMode === "random" ? "random" : "drop";
    ui.gameMode = ui.game.mode === "blind" ? "blind" : "spoken";
    ui.startOrder = ui.game.startOrder === "loser" ? "loser" : "alternate";
    ui.fixedPullActive = Boolean(state.fixedPullActive);
    ui.names = ui.game.players.map((player) => player.name);
    ui.startingMoney = ui.game.startingMoney;
    ui.revealed = new Set((Array.isArray(state.revealed) ? state.revealed : [])
      .filter((index) => Number.isInteger(index) && index >= 0 && index < ui.game.openings.length));
    ui.clipStarts = new Map((Array.isArray(state.clipStarts) ? state.clipStarts : [])
      .filter((pair) => Array.isArray(pair) && Number.isInteger(pair[0]) && typeof pair[1] === "number"));
    initDots(ui.game.maxItems);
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
    const limitLabel = catalogAll ? "Todos" : `Top ${limit}`;
    const moneyValue = Number(els.configMoney.value);
    const shownMoney = Number.isFinite(moneyValue) && moneyValue > 0 ? Math.floor(moneyValue) : S.STARTING_MONEY;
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
    els.setupCopy.textContent = blind
      ? "Poneos nombre. Los dos pujáis a la vez y nadie ve el número hasta pulsar Revelar."
      : loserOpens
        ? "Poneos nombre. El que elijáis abre la primera puja; después abre quien pierda cada ronda."
        : "Poneos nombre. El que elijáis abre la primera puja; después se alterna en cada ronda.";
    const maxItems = Math.max(1, Math.floor(count / 2));
    els.setupFineprint.textContent = count + " " + noun + (genderText ? " · " + genderText : "") + eraText + " · " + limitLabel + " · " + shownMoney + " € por jugador · máximo " + maxItems + " por cabeza";
  }

  function readConfig() {
    const count = Number(els.configCount.value);
    const catalogAll = els.configCatalog.value === "all";
    const catalogValue = Number(els.configCatalog.value);
    const startingMoney = Number(els.configMoney.value);
    const gameMode = els.configMode.value === "blind" ? "blind" : "spoken";
    const startOrder = gameMode === "blind" || els.configOrder.value !== "loser" ? "alternate" : "loser";
    const clipMode = els.configClip.value === "random" ? "random" : "drop";
    const theme = els.configTheme.value === "characters" ? "characters" : "openings";
    const gender = ["male", "female", "other"].includes(els.configGender.value)
      ? els.configGender.value
      : "all";
    const era = ["pre2010", "2010s", "2020s"].includes(els.configEra.value) ? els.configEra.value : "all";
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
      catalogLimit: catalogAll
        ? source.length
        : Math.min(source.length, Number.isFinite(catalogValue) ? catalogValue : source.length),
      gameMode,
      startOrder,
      clipMode,
      startingMoney,
      theme,
      gender,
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

    const source = sourceForConfig(config.theme, config.gender, config.era);
    const noun = config.theme === "characters" ? "personajes" : "openings";
    const ranked = source.map((entry, index) => ({ ...entry, rank: index + 1 }));
    const unlimited = ui.fixedPullActive || config.catalogAll;
    const pool = unlimited ? ranked : ranked.slice(0, config.catalogLimit);
    if (pool.length < config.count || !pool.length) {
      els.setupError.textContent = `La selección no tiene ${noun} suficientes para esa partida.`;
      els.setupError.hidden = false;
      return;
    }

    const starter = ui.starter === "random" ? Math.floor(Math.random() * 2) : ui.starter;
    ui.names = names;
    ui.count = config.count;
    ui.catalogAll = config.catalogAll;
    ui.catalogLimit = unlimited ? source.length : config.catalogLimit;
    ui.gameMode = config.gameMode;
    ui.startOrder = config.startOrder;
    ui.clipMode = config.theme === "characters" ? "drop" : config.clipMode;
    ui.startingMoney = config.startingMoney;
    ui.theme = config.theme;
    ui.gender = config.gender;
    ui.era = config.era;
    ui.clipStarts = new Map();
    ui.game = S.createGame(names, starter, pool, undefined, {
      count: config.count,
      startingMoney: config.startingMoney,
      mode: config.gameMode,
      clipMode: ui.clipMode,
      startOrder: config.startOrder,
    });
    saveConfig(config, names);
    initDots(ui.game.maxItems);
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
      els.videoShell.style.setProperty("--character-bg", `url("${opening.image}")`);
      delete els.characterImage.dataset.fallbackTried;
      els.characterImage.src = opening.image;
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
      const items = S.itemsBefore(game, pid, index) + (result.winner === pid ? 1 : 0);
      const rawBid = Number(game.bids[index][pid]) || 0;
      const bid = blind ? rawBid : S.setBid(game, pid, index, rawBid);
      const displayBid = result.winner === pid ? result.price : bid;

      els.names[pid].textContent = game.players[pid].name;
      els.saldos[pid].textContent = money(saldoBefore - (result.winner === pid ? result.price : 0));
      els.itemCounts[pid].textContent = `${items} / ${game.maxItems ?? S.MAX_ITEMS}`;
      els.dots[pid].querySelectorAll("span").forEach((dot, dotIndex) => {
        dot.classList.toggle("is-filled", dotIndex < items);
      });

      els.panels[pid].classList.toggle("is-locked", !canWin && result.winner !== pid);
      els.panels[pid].classList.toggle("is-winner", result.winner === pid);

      const locked = !ui.biddingOpen || resolved || !canWin;
      els.bids[pid].disabled = locked;
      els.bids[pid].max = String(Math.max(1, saldoBefore));
      els.bids[pid].value = String(displayBid);
      els.minus[pid].disabled = locked || displayBid <= 1;
      els.plus[pid].disabled = locked || displayBid >= saldoBefore;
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
          ? (items >= (game.maxItems ?? S.MAX_ITEMS) ? "Máximo alcanzado." : "Sin saldo.")
          : "Solo se ve el cursor";
      }

      let note = "";
      if (result.winner === pid) {
        note = `Ganó por ${money(result.price)}`;
      } else if (result.unsold) {
        note = blind ? "Sin vender." : "";
      } else if (blind && resolved) {
        note = "No gana.";
      } else if (!canWin) {
        note = items >= (game.maxItems ?? S.MAX_ITEMS)
          ? `Máximo de ${game.maxItems ?? S.MAX_ITEMS} ${ui.theme === "characters" ? "personajes" : "openings"} alcanzado.`
          : "Sin saldo para pujar.";
      } else if (blind) {
        note = "Puja secreta.";
      } else if (ui.biddingOpen && !resolved) {
        note = S.turnFor(game, index) === pid ? "Abre la puja." : "";
      }
      els.winNotes[pid].textContent = note;
    }
  }

  function updateNext() {
    const game = ui.game;
    if (!game) return;
    const result = game.results[game.index];
    const resolved = S.isResolved(result);
    const noEligible = S.eligiblePlayers(game, game.index).length === 0;
    els.btnNext.disabled = !resolved;
    els.btnNextLabel.textContent = game.index === game.openings.length - 1
      ? "Ver resultados"
      : "Siguiente";
    els.btnPrev.disabled = game.index === 0;
    els.btnClear.hidden = !resolved || (result.unsold && noEligible);
    els.btnUnsold.hidden = resolved || !ui.biddingOpen || game.mode === "blind";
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
      showToast(outcome.tie ? "Empate: nadie se lo lleva." : "Sin pujas: sin vender.");
    } else {
      ui.game.bids[index][outcome.winner] = outcome.price;
      if (!S.recordWinner(ui.game, outcome.winner, index)) {
        showToast("No se pudo registrar la puja.");
        return;
      }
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
    const next = S.setBid(ui.game, pid, index, current + delta);
    els.bids[pid].value = String(next);
    updatePanels();
  }

  function onBidInput(pid) {
    if (!ui.game || !ui.biddingOpen) return;
    const raw = els.bids[pid].value;
    if (raw === "") return;
    const value = S.setBid(ui.game, pid, ui.game.index, Number(raw));
    if (raw !== String(value)) els.bids[pid].value = String(value);
    updatePanels();
  }

  function onBidBlur(pid) {
    if (!ui.game) return;
    const raw = els.bids[pid].value;
    const value = S.setBid(ui.game, pid, ui.game.index, raw === "" ? 1 : Number(raw));
    els.bids[pid].value = String(value);
    updatePanels();
  }

  function recordWin(pid) {
    if (!ui.game || !ui.biddingOpen) return;
    if (!S.recordWinner(ui.game, pid, ui.game.index)) {
      showToast("No se pudo registrar esa puja. Revisa el saldo.");
      return;
    }
    refreshGame();
  }

  function clearCurrent() {
    if (!ui.game) return;
    const index = ui.game.index;
    const hadLater = ui.game.results.slice(index + 1).some(S.isResolved);
    S.clearResult(ui.game, index);
    resetBlindInputs();
    refreshGame();
    if (hadLater) showToast("Resultado borrado. Los openings posteriores se reinician.");
  }

  function markUnsold() {
    if (!ui.game || !ui.biddingOpen) return;
    S.markUnsold(ui.game, ui.game.index);
    refreshGame();
  }

  function refreshGame() {
    updateChrome();
    updatePanels();
    updateNext();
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
    if (ui.game.index === ui.game.openings.length - 1) {
      showResults();
      return;
    }
    ui.game.index += 1;
    renderIndex({ autoplay: true });
  }

  function goPrev() {
    if (!ui.game || ui.game.index === 0) return;
    els.video.pause();
    clearClipTimer();
    ui.game.index -= 1;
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
    if (!S.isComplete(ui.game)) {
      showToast("Todavía quedan openings sin cerrar.");
      return;
    }
    clearGameSave();
    stopGameVideo();
    renderResults();
    showScreen("results");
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

  function resultCharacterCard(character, result, index) {
    const card = document.createElement("article");
    card.className = "result-card result-character-card";

    const head = document.createElement("div");
    head.className = "result-card__head";
    const number = document.createElement("span");
    number.textContent = `#${character.rank ?? index + 1}`;
    const title = document.createElement("h3");
    title.textContent = character.name;
    head.append(number, title);

    const image = document.createElement("img");
    image.className = "result-character__image";
    image.src = character.image;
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
    price.querySelector("b").textContent = money(result.price);
    foot.append(price);

    card.append(head, anime, image, foot);
    return card;
  }

  function renderResults() {
    els.screenResults.classList.toggle("is-characters", ui.theme === "characters");
    const totals = S.finalTotals(ui.game);
    const maxOwned = Math.max(...totals.map((player) => player.items.length));
    els.screenResults.classList.toggle("has-five", ui.theme === "characters" && maxOwned >= 5);
    totals.forEach((player, pid) => {
      els.resultsNames[pid].textContent = player.name;
      els.resultsSaldos[pid].textContent = money(player.saldo);
      els.resultsItems[pid].replaceChildren();

      if (!player.items.length) {
        const empty = document.createElement("div");
        empty.className = "result-empty";
        empty.textContent = ui.theme === "characters"
          ? "No se llevó ningún personaje."
          : "No se llevó ningún opening.";
        els.resultsItems[pid].append(empty);
        return;
      }

      player.items.forEach(({ opening, result, index }) => {
        els.resultsItems[pid].append(
          ui.theme === "characters"
            ? resultCharacterCard(opening, result, index)
            : resultVideoCard(opening, result, index),
        );
      });
    });

    const unsold = ui.game.results
      .map((result, index) => {
        if (!result.unsold) return null;
        const item = ui.game.openings[index];
        return ui.theme === "characters" ? item.name : item.title;
      })
      .filter(Boolean);
    els.unsoldNote.hidden = unsold.length === 0;
    els.unsoldNote.textContent = unsold.length
      ? `Sin vender: ${unsold.join(" · ")}`
      : "";
    els.resultsLead.textContent = ui.theme === "characters"
      ? "Aquí están vuestros personajes y lo que os queda en el bolsillo. El resto es cosa vuestra."
      : "Aquí están vuestros openings y lo que os queda en el bolsillo. El resto es cosa vuestra.";
    const kind = ui.theme === "characters" ? "Personajes" : "Openings";
    const genderText = ui.theme === "characters" ? genderLabel(ui.gender, "characters") : "";
    const eraText = ui.theme === "openings" && ui.era !== "all" ? eraLabel(ui.era) : "";
    const scope = ui.catalogAll ? "Todos" : `Top ${ui.catalogLimit}`;
    els.resultsTop.textContent = kind + " · " + scope + (genderText ? " · " + genderText : "") + (eraText ? " · " + eraText : "");
    els.resultsNote.hidden = ui.theme === "characters";
    els.resultsNote.textContent = ui.theme === "characters"
      ? ""
      : ui.clipMode === "random"
        ? "El play de cada vídeo empieza en el clip aleatorio. «Ver completo» lo reproduce desde el principio."
        : "El play de cada vídeo empieza en el drop. «Ver completo» lo reproduce desde el principio.";
  }

  function rematch() {
    if (!ui.game) return;
    const names = ui.game.players.map((player) => player.name);
    const starter = ui.game.starter;
    const source = sourceForConfig(ui.theme, ui.gender, ui.era);
    const ranked = source.map((entry, index) => ({ ...entry, rank: index + 1 }));
    const unlimited = ui.fixedPullActive || ui.catalogAll;
    const pool = unlimited ? ranked : ranked.slice(0, ui.catalogLimit);
    ui.clipStarts = new Map();
    ui.game = S.createGame(names, starter, pool, undefined, {
      count: ui.count,
      startingMoney: ui.startingMoney,
      mode: ui.gameMode,
      clipMode: ui.theme === "characters" ? "drop" : ui.clipMode,
      startOrder: ui.startOrder,
    });
    initDots(ui.game.maxItems);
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

      const tick = document.createElement("button");
      tick.type = "button";
      tick.className = "gallery-tick";
      tick.dataset.charId = id;
      tick.classList.toggle("is-checked", isIncluded);
      tick.textContent = isIncluded ? "✓" : "";
      tick.setAttribute("aria-pressed", String(isIncluded));
      tick.setAttribute("aria-label", `${isIncluded ? "Quitar" : "Añadir"} a ${character.name} de la pull`);
      tick.addEventListener("click", (event) => {
        event.stopPropagation();
        if (excluded.has(id)) excluded.delete(id);
        else excluded.add(id);
        ui.fixedPullActive = false;
        saveExcluded();
        renderGallery();
        focusTick(id);
      });

      const meta = document.createElement("div");
      meta.className = "gallery-card__meta";
      meta.append(rank, tick);
      card.append(image, meta, name, anime);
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
      count.textContent = rows.length + " visibles · " + included + " / " + characterCatalog.length + " en la pull";
    }
    if (els.galleryAnimeFilter) {
      els.galleryAnimeFilter.hidden = !ui.animeFilter;
      els.galleryAnimeFilter.textContent = ui.animeFilter ? `Anime: ${ui.animeFilter}` : "";
    }
    if (els.galleryAnimeClear) els.galleryAnimeClear.hidden = !ui.animeFilter;
  }

  function includeVisibleCharacters() {
    ui.galleryVisibleIds.forEach((id) => excluded.delete(String(id)));
    ui.fixedPullActive = false;
    saveExcluded();
    renderGallery();
  }

  function excludeVisibleCharacters() {
    ui.galleryVisibleIds.forEach((id) => excluded.add(String(id)));
    ui.fixedPullActive = false;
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

  function renderPulls() {
    const select = $("gallery-saved-pulls");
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
    Object.keys(pulls).forEach((name) => {
      const option = document.createElement("option");
      option.value = name;
      option.textContent = name;
      select.append(option);
    });
    if ([...select.options].some((option) => option.value === selected)) select.value = selected;
    updatePullActions();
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

    $("detail-in-pull").checked = !excluded.has(String(character.id));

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
    if ($("detail-in-pull").checked) excluded.delete(String(character.id));
    else excluded.add(String(character.id));
    ui.fixedPullActive = false;
    saveExcluded();
    closeDetail();
    renderGallery();
  }

  function savePull() {
    const name = els.galleryPullName.value.trim();
    if (!name) {
      showToast("Escribe un nombre para la pull.");
      return;
    }
    if (name === "__pinky__" || name === "__completa__") {
      showToast("Ese nombre está reservado.");
      return;
    }
    if (pulls[name] && !window.confirm("Ya existe la pull «" + name + "». ¿Sobrescribirla?")) return;
    pulls[name] = characterCatalog
      .filter((character) => !excluded.has(String(character.id)))
      .map((character) => String(character.id));
    if (!writeStorage(GALLERY_PULLS_KEY, JSON.stringify(pulls))) {
      showToast("No se pudo guardar la pull.");
      return;
    }
    els.galleryPullName.value = "";
    renderPulls();
    els.gallerySavedPulls.value = name;
    updatePullActions();
    showToast("Pull «" + name + "» guardada.");
  }

  function updatePullActions() {
    if (!els.galleryDeletePull) return;
    const value = els.gallerySavedPulls ? els.gallerySavedPulls.value : "";
    els.galleryDeletePull.disabled = !value || value.startsWith("__");
  }

  function deletePull() {
    const name = els.gallerySavedPulls.value;
    if (!name) return;
    if (name.startsWith("__")) {
      showToast("Las pulls fijas no se pueden borrar.");
      return;
    }
    if (!window.confirm("¿Borrar la pull «" + name + "»?")) return;
    delete pulls[name];
    if (!writeStorage(GALLERY_PULLS_KEY, JSON.stringify(pulls))) {
      showToast("No se pudo borrar la pull.");
      return;
    }
    renderPulls();
    updatePullActions();
    showToast("Pull «" + name + "» borrada.");
  }

  function exportData() {
    const data = {
      app: "OpeningAuction",
      version: 1,
      excluded: [...excluded],
      pulls,
      imageChoices: loadImageChoices(),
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
    const cleanPulls = {};
    if (data.pulls && typeof data.pulls === "object") {
      Object.entries(data.pulls).forEach(([name, ids]) => {
        if (name && !name.startsWith("__")) cleanPulls[name] = cleanIds(ids);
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
    if (!writeStorage(GALLERY_PULLS_KEY, JSON.stringify(cleanPulls))) throw new Error("No se pudieron importar las pulls.");
    if (!writeStorage(IMAGE_CHOICES_KEY, JSON.stringify(cleanChoices))) throw new Error("No se pudieron importar las imágenes.");
    excluded.clear();
    nextExcluded.forEach((id) => excluded.add(id));
    Object.keys(pulls).forEach((name) => delete pulls[name]);
    Object.assign(pulls, cleanPulls);
    ui.fixedPullActive = false;
    renderPulls();
    renderGallery();
    updatePullActions();
    showToast("Datos importados.");
  }

  function applyPull() {
    const name = $("gallery-saved-pulls").value;
    if (!name) return;
    const fixed = name === "__pinky__" ? "Pinky" : name === "__completa__" ? "Completa" : "";
    if (!fixed && !pulls[name]) return;
    const ids =
      fixed === "Pinky"
        ? window.PINKY_IDS || []
        : fixed === "Completa"
          ? window.FULL_PULL_IDS || []
          : pulls[name];
    const keep = new Set(ids);
    excluded.clear();
    characterCatalog.forEach((character) => {
      if (!keep.has(String(character.id))) excluded.add(String(character.id));
    });
    ui.fixedPullActive = Boolean(fixed);
    saveExcluded();
    renderGallery();
    updatePullActions();
    showToast(fixed ? `Pull ${fixed} aplicada.` : `Pull «${name}» aplicada.`);
  }

  function selectAllCharacters() {
    excluded.clear();
    ui.fixedPullActive = false;
    saveExcluded();
    renderGallery();
  }

  function selectNoCharacters() {
    characterCatalog.forEach((character) => excluded.add(String(character.id)));
    ui.fixedPullActive = false;
    saveExcluded();
    renderGallery();
  }

  function openGallery() {
    galleryReturnFocus = document.activeElement;
    renderPulls();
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

  function initDots(maxItems = S.MAX_ITEMS) {
    els.dots.forEach((host) => {
      host.replaceChildren();
      for (let i = 0; i < maxItems; i += 1) {
        host.append(document.createElement("span"));
      }
    });
  }

  function bindEvents() {
    els.btnPlay.addEventListener("click", openSetup);
    els.btnContinue.addEventListener("click", resumeGame);
    els.btnGallery.addEventListener("click", openGallery);
    els.btnGalleryClose.addEventListener("click", closeGallery);
    els.gallerySearch.addEventListener("input", () => {
      ui.gallerySearch = els.gallerySearch.value;
      els.galleryGrid.scrollTop = 0;
      renderGallery();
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
    els.galleryAnimeClear.addEventListener("click", clearAnimeFilter);
    els.gallerySelectAll.addEventListener("click", selectAllCharacters);
    els.gallerySelectNone.addEventListener("click", selectNoCharacters);
    els.galleryIncludeVisible.addEventListener("click", includeVisibleCharacters);
    els.galleryExcludeVisible.addEventListener("click", excludeVisibleCharacters);
    els.gallerySavePull.addEventListener("click", savePull);
    els.galleryPullName.addEventListener("keydown", (event) => {
      if (event.key === "Enter") savePull();
    });
    els.galleryDeletePull.addEventListener("click", deletePull);
    els.gallerySavedPulls.addEventListener("change", () => {
      applyPull();
      updatePullActions();
    });
    els.btnExportData.addEventListener("click", exportData);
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
    els.btnStart.addEventListener("click", startGame);
    els.playerInputs.forEach((input) => {
      input.addEventListener("keydown", (event) => {
        if (event.key === "Enter") startGame();
      });
    });

    [els.configTheme, els.configGender, els.configCount, els.configCatalog, els.configMode, els.configEra, els.configOrder, els.configClip].forEach((field) => {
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
    els.btnClear.addEventListener("click", clearCurrent);
    els.btnUnsold.addEventListener("click", markUnsold);
    els.btnReplay.addEventListener("click", replayClip);
    els.btnFull.addEventListener("click", toggleFull);
    els.btnReveal.addEventListener("click", revealBlind);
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

    els.btnRematch.addEventListener("click", rematch);
    els.btnResultsMenu.addEventListener("click", () => showScreen("start"));
    els.btnResultsStart.addEventListener("click", () => showScreen("start"));
  }

  function init() {
    els.catalogCount.textContent = String(catalog.length);
    applySavedConfig();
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
