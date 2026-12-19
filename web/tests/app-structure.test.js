// Structural checks: the single-file build must contain the UI the app.js expects.
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.join(__dirname, "..");
const read = (name) => fs.readFileSync(path.join(root, name), "utf8");

test("index.html tiene los controles de la tanda guardada/reanudable", () => {
  const html = read("index.html");
  for (const id of ["btn-continue", "gallery-search", "gallery-sort", "config-era"]) {
    assert.ok(html.includes(`id="${id}"`), `falta #${id} en index.html`);
  }
  const otros = html.match(/value="other"/g) || [];
  assert.ok(otros.length >= 2, "el género Otros debe existir en setup y en galería");
});

test("app.js no referencia el DOM muerto character-options", () => {
  assert.ok(!read("app.js").includes("character-options"));
});

test("app.js deriva la pool fija de las exclusiones en empezar y revancha", () => {
  const app = read("app.js");
  const derivations = app.match(/ui\.fixedPoolActive = S\.fixedPoolActive\(/g) || [];
  assert.equal(derivations.length, 2, "startGame y rematch deben derivar la pool fija");
  assert.ok(app.includes("window.PINKY_IDS") && app.includes("window.FULL_POOL_IDS"));
});

test("el Top se corta dentro de la pool, sin bypass por pool fija", () => {
  const app = read("app.js");
  assert.ok(!app.includes("fixedPoolActive || config.catalogAll"), "startGame no debe ignorar el Top en pools fijas");
  assert.ok(!app.includes("fixedPoolActive || ui.catalogAll"), "rematch no debe ignorar el Top en pools fijas");
  assert.equal((app.match(/ranked\.slice\(0, effectiveLimit\)/g) || []).length, 2, "startGame y rematch cortan con el límite efectivo");
  assert.ok(app.includes("Top ${effective} · Pool ${poolName}"), "el resumen muestra el Top efectivo dentro de la pool");
});

test("PINKY_IDS y FULL_POOL_IDS van en orden de catálogo (mejor a peor)", () => {
  const load = (name) => {
    const context = { window: {} };
    vm.runInNewContext(read(name), context);
    return context.window;
  };
  const catalogIds = load("characters.js").CHARACTERS.map((character) => String(character.id));
  const { PINKY_IDS, FULL_POOL_IDS } = load("pinky.js");
  const sigueCatalogo = (ids) => {
    const keep = new Set(ids.map(String));
    return ids.map(String).join(",") === catalogIds.filter((id) => keep.has(id)).join(",");
  };
  assert.ok(sigueCatalogo(PINKY_IDS), "PINKY_IDS debe ser una subsecuencia del catálogo en orden");
  assert.ok(sigueCatalogo(FULL_POOL_IDS), "FULL_POOL_IDS debe ser una subsecuencia del catálogo en orden");
});

test("las pools propias aparecen en el menú y se pueden renombrar/actualizar", () => {
  const app = read("app.js");
  const html = read("index.html");
  assert.ok(app.includes("function syncConfigPools()"), "syncConfigPools debe poblar el selector del menú");
  assert.ok(app.includes("syncConfigPools();\n    applySavedConfig();"), "el menú se sincroniza antes de aplicar la config guardada");
  assert.ok(app.includes('startsWith("custom:")'), "las pools propias se identifican con el prefijo custom:");
  assert.ok(app.includes("function renamePool()"), "debe existir renombrar pool");
  assert.ok(app.includes("function editCustomPool()"), "debe existir el atajo Editar desde el menú");
  assert.ok(app.includes("isUpdate"), "guardar la pool seleccionada la actualiza sin confirmar");
  assert.ok(html.includes('id="config-pool-edit"'), "falta el botón Editar junto al selector de pool");
  assert.ok(html.includes('id="gallery-rename-pool"'), "falta el botón Renombrar pool en la galería");
});

test("OpeningAuction.html es el archivo único con la interfaz nueva", () => {
  const single = read("OpeningAuction.html");
  assert.ok(single.includes("Continuar partida"));
  assert.ok(single.includes("Clásicos hasta 2009"));
  assert.ok(single.includes("gallery-pool-name"));
});

test("modo Habilidades e historial están en HTML, build y archivo único", () => {
  const html = read("index.html");
  const app = read("app.js");
  const build = read("scripts/build-single.mjs");
  assert.ok(html.includes('value="abilities"'), "falta la opción Habilidades en el select Puja");
  assert.ok(html.includes("Ver colección"), "falta el botón del historial en la partida");
  assert.ok(html.includes('id="history-log"'), "falta el registro del historial");
  assert.ok(html.includes('<script src="abilities.js"></script>'), "falta el script abilities.js");
  assert.ok(build.includes('"abilities.js"'), "build-single debe empaquetar abilities.js");
  assert.ok(read("abilities.js").includes("infinite-next"), "abilities.js debe definir los efectos");
  assert.ok(app.includes("function renderHistory()"), "app.js debe pintar la colección");
  assert.ok(app.includes("onRoundResolved"), "app.js debe registrar compras y habilidades");
  assert.ok(app.includes('startsWith("custom:")'), "las pools custom no deben romperse");
  assert.ok(app.includes("applyAutoAbility"), "las habilidades se aplican automáticamente al ganar");
  assert.ok(app.includes("Ganador por estrellas"), "en Habilidades gana quien junta más estrellas");
  assert.ok(app.includes("detailAbility"), "el detalle de la galería explica la habilidad");
  assert.ok(html.includes('id="peek-next"'), "falta el aviso de la carta siguiente (peek)");
  const abilities = read("abilities.js");
  assert.ok(abilities.includes("transform-own"), "Orochimaru debe transformar cartas");
  assert.ok(abilities.includes("negate-rival-ability"), "Teach debe anular habilidades rivales");
  assert.ok(abilities.includes("steal-one-star-men"), "Makima debe robar todas las cartas de 1★ del rival");
  assert.ok(!app.includes('opening.gender === "Male" && starsForOpening(opening) === 1'), "Makima ya no filtra por género");
  assert.ok(abilities.includes("0 €"), "Gojou debe mostrar que la puja sale gratis (0 €)");
  assert.ok(abilities.includes("swap-one-anime"), "Edward debe intercambiar de 1 en 1");
  assert.ok(abilities.includes("explosion-both"), "Megumin debe explotar en ambos equipos");
  assert.ok(abilities.includes("coin-toss"), "Saitama debe lanzar la moneda al llegar");
  assert.ok(app.includes("openingStars.title"), "el tooltip debe explicar la habilidad antes de pujar");
  assert.ok(abilities.includes("law-swap"), "Trafalgar Law debe intercambiar posiciones");
  assert.ok(app.includes("PASSIVE_EFFECTS"), "las pasivas deben llevar otro símbolo (✦)");
  assert.ok(app.includes("MANUAL_EFFECTS"), "algunas activables se usan cuando quieras (pendientes)");
  assert.ok(app.includes("result.unsold = true"), "borrar una carta debe cerrar la ronda (bug: no se podía terminar)");
  assert.ok(abilities.includes("borra una carta aleatoria (tuya o del rival)"), "Megumin borra solo 1 carta al azar en total");
  assert.ok(abilities.includes("Borra una carta aleatoria (tuya o del rival, salvo protegidas e inmortales)"), "la plantilla de Megumin respeta protegidas e inmortales");
  assert.ok(abilities.includes("Cuando quieras: borra una carta aleatoria (tuya o del rival)."), "Megumin decide cuando explotar");
  assert.ok(app.includes('effect: "swap-one-anime"'), "Edward elige que carta de su equipo intercambiar");
  assert.ok(abilities.includes("conditional-plus1-no-kurapika"), "Chrollo debe valer +1 si Kurapika no está en el rival");
  assert.ok(abilities.includes("conditional-double-chrollo"), "Kurapika debe valer ×2 si Chrollo está en el rival");
  assert.ok(app.includes("abilityPoolIds"), "debe existir la pool de solo personajes con habilidad");
  assert.ok(app.includes('"habilidades"'), "el selector Pool debe aceptar la pool de habilidades");
  assert.ok(html.includes('id="results-abilities-0"'), "faltan los botones de habilidades en resultados");
  assert.ok(app.includes("renderResultsAbilities"), "las pendientes deben poder usarse tras la última carta");
  assert.ok(app.includes("refreshAfterAbility"), "usar una habilidad en resultados debe repintar el ganador");
  assert.ok(app.includes("auctionOver"), "la subasta continua debe cerrar con auctionOver");
  assert.ok(read("state.js").includes("function auctionOver"), "state.js debe definir auctionOver");
  assert.ok(read("state.js").includes("function deckExhausted"), "state.js debe detectar la baraja agotada");
  assert.ok(!app.includes("return alt;"), "la imagen SSJ de Goku no debe devolver una variable inexistente");
  assert.ok(app.includes("return ability.altImage"), "las formas alternativas deben salir de ability.altImage");
  const refreshSlice = app.slice(app.indexOf("function refreshAfterAbility"), app.indexOf("function discardNanami"));
  assert.ok(refreshSlice.includes("displayImage"), "usar una habilidad debe repintar la foto grande en la misma puja");
  assert.ok(refreshSlice.includes("characterImage"), "el repintado debe tocar la foto grande de la puja actual");
  assert.ok(refreshSlice.includes("updateNext()"), "tras la habilidad, el botón siguiente debe reflejar hueco y fin de baraja");
  assert.ok(app.includes("count: pool.length"), "la baraja es la fuente filtrada entera");
  assert.ok(app.includes("effectiveCap"), "los huecos normales no cuentan invocadas ni movidas (amarillos infinitos)");
  assert.ok(app.includes("isMovedResult"), "invocadas, robadas y movidas comparten el tratamiento amarillo");
  assert.ok(app.includes("paidBy"), "las cartas que cambian de equipo las sigue pagando quien las compró");
  assert.ok(abilities.includes("discard-delete-rival"), "Neferpitou debe descartarse para eliminar");
  assert.ok(abilities.includes("Por el rey"), "la habilidad de Neferpitou se llama Por el rey");
  assert.ok(abilities.includes("extend-slots"), "Frieren debe poder ampliar la subasta");
  assert.ok(app.includes("ui.game.maxItems"), "Frieren suma un hueco a cada jugador");
  assert.ok(html.includes('id="btn-final-points"'), "falta el botón de puntuación final en resultados");
  assert.ok(app.includes("finalPointsShown"), "los puntos solo se calculan al final, no en vivo");
  assert.ok(app.includes("Ver puntuación final"), "la puntuación final se revela tras usar las pendientes");
  assert.ok(abilities.includes("Borra la carta más barata del rival"), "Light debe poder usarse cuando quieras");
  assert.ok(/MANUAL_EFFECTS = new Set\(\[[^\]]*"delete-cheapest-rival"/.test(app), "Light debe estar en MANUAL_EFFECTS");
  assert.ok(app.includes("baseStars"), "Sanji debe mostrar sus 5★ base");
  assert.ok(html.includes('id="gallery-only-abilities"'), "la galería debe filtrar solo con habilidad");
  assert.ok(app.includes("galleryOnlyAbilities"), "el filtro de galería debe aplicarse al pintar las tarjetas");
  assert.ok(html.includes('id="owned-0"'), "faltan los iconos de cartas ganadas en el panel");
  assert.ok(app.includes("renderOwnedStrip"), "el panel debe pintar las miniaturas de lo ganado");
  assert.ok(html.includes('id="opening-ability-desc"'), "falta el texto legible de la habilidad antes de pujar");
  assert.ok(app.includes("openingAbilityDesc"), "la descripción de la habilidad debe verse sin tooltip");
  assert.ok(abilities.includes("reroll-current"), "Killua debe hacer reroll de la puja actual");
  assert.ok(abilities.includes("dice-points"), "Naruto debe tirar un dado 1d6 de puntos");
  assert.ok(abilities.includes("money-per-rival"), "Eren debe ganar 2 € por personaje rival");
  assert.ok(abilities.includes("bonus2-next"), "Lelouch debe dar +2 pts a la próxima ganada");
  assert.ok(abilities.includes("minus1-rival-men"), "Boa Hancock debe quitar 1 punto a los hombres rivales");
  assert.ok(abilities.includes("steal-5-euros"), "Nami debe robar 5 € al rival");
  assert.ok(abilities.includes("dice-money"), "Gon debe ganar dinero con un dado 1d6");
  assert.ok(abilities.includes("income-per-round"), "Kazuma debe dar 1 € al inicio de cada puja");
  assert.ok(abilities.includes("chika-point"), "Chika debe dar +1 punto por victoria de su equipo");
  assert.ok(abilities.includes("saiyan-bonus"), "Goku debe ganar +10 pts si destruyen a un compañero");
  assert.ok(html.includes('id="ability-anim"'), "falta el overlay de animación de moneda/dados");
  assert.ok(app.includes("showDiceAnim"), "debe animarse la tirada de dado");
  assert.ok(app.includes("showCoinAnim"), "debe animarse la moneda de Saitama");
  assert.ok(app.includes("destroyedEntries"), "las cartas destruidas deben seguir viéndose");
  assert.ok(app.includes("is-destroyed"), "las destruidas llevan la clase de la cruz");
  assert.ok(read("styles.css").includes(".is-destroyed"), "la cruz ✕ debe estar en el CSS");
  assert.ok(read("abilities.js").includes("poison-rival-card"), "Akame debe envenenar cartas rivales");
  assert.ok(read("abilities.js").includes("protect-all-destroy-self"), "Darkness debe proteger a todo el equipo eliminándose");
  assert.ok(read("abilities.js").includes("coin-steal-money"), "Reze debe robar dinero con la moneda");
  assert.ok(read("abilities.js").includes("pay5-delete-any"), "Yor debe borrar pagando 5 €");
  assert.ok(read("abilities.js").includes("revive-own-destroyed"), "Tanjiro debe revivir cartas propias destruidas");
  assert.ok(read("abilities.js").includes("zenitsu-bonus"), "Zenitsu debe valer +5 si el rival tiene una carta más cara");
  assert.ok(read("abilities.js").includes("ai-per-incorporation"), "Ai debe ganar puntos por incorporaciones del equipo");
  assert.ok(read("abilities.js").includes("comeback-bonus"), "Ayanokouji debe premiar la remontada");
  assert.ok(read("abilities.js").includes("mikey-vengeance"), "Mikey debe sumar por cartas destruidas");
  assert.ok(read("abilities.js").includes("half-fire-next"), "Shouto debe abaratar y sumar en la próxima ganada");
  assert.ok(read("app.js").includes("destroyedPrice"), "las destruidas deben guardar su precio para revivirlas");
  assert.ok(read("app.js").includes("if (!clearWonResult(item.result))"), "Nanami no se descarta si Anya impide la muerte");
  assert.ok(read("app.js").includes("moneyBonus[payer] += paid"), "Nanami debe devolver lo pagado al pagador real");
  assert.ok(!read("app.js").includes("checkSets"), "los sets se han quitado del juego");
  assert.ok(read("app.js").includes("discountNext"), "Shouto necesita el descuento pendiente de la próxima ganada");
  assert.ok(abilities.includes("Cuando quieras: borra una carta aleatoria"), "Levi debe decidirse cuando quiera");
  assert.ok(app.includes('ability.effect === "delete-random-rival"'), "Levi debe ser manual, no automático");
  assert.ok(abilities.includes("Cuando quieras: una carta tuya al azar"), "Orochimaru debe marcarse como manual");
  assert.ok(abilities.includes("alluka-trade-revive"), "Alluka debe revivir a cambio de otro aliado");
  assert.ok(app.includes("alluka-trade-revive"), "Alluka debe estar entre las manuales");
  assert.ok(!app.includes("function activateAbility"), "el código muerto de activación v1 debe estar borrado");
  assert.ok(!app.includes("kazumaIncome"), "el estado muerto kazumaIncome debe estar borrado");
  assert.ok(app.includes("abilitySnapshots: ui.abilitySnapshots"), "los snapshots deben persistir en el guardado");
  assert.ok(app.includes("refundTargetingMana"), "cancelar un objetivo debe devolver el maná");
  assert.ok((app.split("ui.game.mana[pid] -= manaCost").length - 1) === 1, "el maná debe descontarse una sola vez");
  assert.ok(app.includes("bonusNextLabel"), "el badge del bono debe decir Geass/Ambidextro según su origen");
  assert.ok(app.includes("abilitySnapshots"), "al volver atrás deben rebobinarse las habilidades de la ronda");
  assert.ok(app.includes("result.stars"), "cada carta debe guardar sus estrellas directas");
  assert.ok(app.includes("damageCardStars"), "veneno y Parásito deben bajar estrellas, no puntos bonus");
  assert.ok(abilities.includes("128106"), "Chizuru debe robar 1 € al entrar en el equipo");
  assert.ok(abilities.includes("expand-team-slot"), "Mai debe expandir un hueco de su equipo");
  assert.ok(app.includes("Sin maná suficiente"), "las activables deben comprobar el maná");
  assert.ok(read("state.js").includes("mana: [3, 3]"), "cada equipo empieza con 3 de maná");
  assert.ok(abilities.includes('"128106"'), "Chizuru debe robar 1 € al incorporarse");
  assert.ok(abilities.includes('"127222"'), "Mai debe expandir un hueco de su equipo");
  assert.ok(abilities.includes("442481"), "Mai debe tener su imagen coneja en abilities");
  assert.ok(abilities.includes("46566"), "Goku debe tener su imagen Super Saiyan en abilities");
  assert.ok(app.includes("displayImage"), "las formas coneja/SSJ deben verse en los renders");
  assert.ok(abilities.includes("leftover-to-points"), "Cid debe valer +1 por euro sobrante");
  assert.ok(app.includes('copiedPassive === "leftover-to-points"') && app.includes("pointsForPlayer"), "el saldo final solo suma en pointsForPlayer");
  assert.ok(abilities.includes("copy-ability"), "Kakashi debe copiar habilidades (incluso pasivas)");
  assert.ok(abilities.includes("invoke-pochita"), "Denji debe invocar a Pochita");
  assert.ok(abilities.includes("summon-miyuki"), "Kaguya debe invocar a Miyuki según el precio");
  assert.ok(abilities.includes("kaguya-five-stars"), "Miyuki debe valer 5★ si Kaguya está viva");
  assert.ok(abilities.includes("move-up-to-3-stars"), "Mob debe mover cartas de 3★ o menos");
  assert.ok(abilities.includes("minus-two-enemies"), "Doflamingo debe quitar 1 estrella a 2 enemigos");
  assert.ok(abilities.includes("point-per-round-end"), "Jinwoo debe ganar 1 punto al acabar cada puja");
  assert.ok(abilities.includes("pay5-invoke-ally"), "Wiz debe invocar un aliado de 2★ o menos por 5 €");
  assert.ok(abilities.includes("split-money"), "Buggy debe dividir el dinero entre ambos equipos");
  assert.ok(app.includes("copiedPassive"), "la pasiva copiada por Kakashi debe aplicarse a su carta");
  assert.ok(abilities.includes("income-per-round-end"), "Aqua y Kazuma deben dar 1 € al acabar cada puja");
  assert.ok(!abilities.includes("income-on-win"), "ya no debe haber ingreso solo al comprar");
  assert.ok(abilities.includes("protect-random-ally"), "Orihime debe proteger a un aliado aleatorio");
  assert.ok(abilities.includes("switch-team-self"), "Sasuke debe poder cambiar de equipo");
  assert.ok(abilities.includes("equalize-ally-points"), "Bentham debe igualar los puntos de un aliado");
  assert.ok(app.includes("income-end"), "el ingreso por puja acabada debe registrarse");
  assert.ok(app.includes("resolveInvokedTarget"), "Akame debe poder envenenar invocadas");
  assert.ok(abilities.includes("refund-on-win"), "Yamada debe devolver su precio al comprarla");
  assert.ok(abilities.includes("manual-dice-money"), "Bulma debe tirar el dado de dinero cuando quieras");
  assert.ok(abilities.includes("summon-next-meruem"), "Komugi debe invocar a Meruem como siguiente carta");
  assert.ok(app.includes("komugi-summon"), "al comprar a Komugi, Meruem debe ser la siguiente carta");
  assert.ok(app.includes("akame-kill"), "Akame debe eliminar a quien solo vale 1 punto");
});

test("la galería de pools muestra estrellas y habilidad en cada tarjeta", () => {
  const app = read("app.js");
  assert.ok(app.includes("gallery-card__stars"), "cada tarjeta debe mostrar sus estrellas");
  assert.ok(app.includes("gallery-card__ability"), "las tarjetas con habilidad deben marcarla con ⚡");
  assert.ok(app.includes("S.starsForIndex(index)"), "las estrellas salen del índice de catálogo");
});

// Mafuyu es max-mana-up desde el lote Pikachu: sube máximo (+1) y actual (+1) al comprarla.
test("Mafuyu Satou (136844) sube el maná máximo al comprarla y el contador muestra huecos con flash", () => {
  const load = (name) => {
    const context = { window: {} };
    vm.runInNewContext(read(name), context);
    return context.window;
  };
  const abilities = load("abilities.js").ABILITIES;
  const mafuyu = abilities["136844"];
  assert.ok(mafuyu, "Mafuyu Satou (136844) debe tener habilidad");
  assert.equal(mafuyu.effect, "max-mana-up", "su efecto sube el maná máximo y el actual al comprarla");
  assert.ok(!("mana" in mafuyu), "es automática al ganar, sin botón ni coste");
  const app = read("app.js");
  assert.ok(app.includes('ability.effect === "max-mana-up"'), "la resolución aplica la subida de maná al ganar o invocar");
  assert.ok(app.includes("ui.game.maxMana[pid]") && app.includes("applyOnBuySpecial(result.winner"), "la subida suma al máximo guardado");
  assert.ok(app.includes("◇"), "el contador muestra los huecos (llenos y vacíos)");
  assert.ok(app.includes("mana--gain") && app.includes("mana--spend"), "cambiar de maná hace flash");
  assert.ok(app.includes('"mana-max"'), "la subida queda en el historial");
  const css = read("styles.css");
  assert.ok(css.includes(".mana--gain") && css.includes(".mana--spend"), "el flash tiene estilos");
});

test("auditoría 2026-12: guardas de escudo y snapshot ampliado están cableados", () => {
  const app = read("app.js");
  assert.ok(app.includes("function absorbDirectedHit(") && app.includes("const absorbsDirected ="), "escudo/protección se absorben en una guarda unificada, no por caso");
  assert.ok(app.includes("absorbDirectedHit(owner, entry, result)") && app.includes("if (hancockAbsorbed)") && app.includes("if (neteroAbsorbed)") && app.includes("if (dazaiAbsorbed)"), "Hancock/Netero/Dazai usan la absorción compartida");
  assert.ok(app.includes("INVOKED_TARGET_EFFECTS.has(ui.targeting.effect)"), "las habilidades que apuntan invocadas usan la lista compartida (Bakugou incluido)");
  assert.ok(app.includes('"bakugou-dice"') && app.includes('"poison-strike"'), "la lista de efectos sobre invocadas incluye Bakugou y los nuevos");
  assert.ok(app.includes("maxItems: game ? game.maxItems"), "el snapshot guarda maxItems para rebobinar a Frieren");
  assert.ok(app.includes("delete result.movedFrom;"), "revivir limpia la marca de movida/invocada");
  assert.ok(app.includes("if (hiroAlive && stars > 0)"), "el bonus de Hiro de Zero Two ya no depende de un dado");
});

test("la última página muestra el maná junto al dinero que queda", () => {
  const html = read("index.html");
  assert.ok(html.includes('id="results-mana-0"') && html.includes('id="results-mana-1"'), "ambas columnas de resultados tienen su contador de maná");
  const app = read("app.js");
  assert.ok(app.includes("resultsManas"), "app.js recoge los contadores de la última página");
  assert.ok(app.includes("function manaValue(pid)"), "el maná se calcula con la misma ayuda que el contador de partida");
  const rr = app.slice(app.indexOf("function renderResults()"));
  assert.ok(rr.includes("resultsManas[pid]"), "renderResults rellena el maná al entrar en la última página");
  assert.ok(rr.includes("abilitiesActive()"), "el contador solo se muestra en modo Habilidades");
  assert.ok(read("styles.css").includes(".results-mana"), "el contador de la última página tiene estilo");
});

test("editor-data hornea las nuevas estrellas base de Orochimaru, Neferpitou y el lote gameplay 3", () => {
  const data = JSON.parse(read("editor-data.json"));
  assert.equal(data.stars["mal-2455"], 3);
  assert.equal(data.stars["mal-12300"], 3);
  assert.equal(data.stars["154224"], 3);
  assert.equal(data.stars["2751"], 4);
  assert.equal(data.stars["mal-907"], 4);
  assert.equal(data.stars["121102"], 3);
  assert.equal(data.stars["46490"], 3);
});

test("Lote 68-2: estados, personajes nuevos y opción auto-pasar cableados en web y cliente", () => {
  const html = read("index.html");
  const app = read("app.js");
  const abilities = read("abilities.js");
  const client = read("../opening-auction-rust/client/src/main.rs");
  assert.ok(html.includes('id="config-autopass"') && html.includes("checked"), "falta el checkbox auto-pasar activado por defecto");
  assert.ok(app.includes("AUTO_PASS_KEY") && app.includes("openingAuctionAutoPassV1"), "el ajuste auto-pasar se persiste en localStorage");
  assert.ok(app.includes("function maybeAutoPass") && app.includes("function hasUsableManualForPid"), "falta la lógica de auto-pasar");
  assert.ok(app.includes("endOfRoundStates") && app.includes("poison-cured") && app.includes("burn-tick"), "faltan ticks de veneno/quemadura y Chopper");
  assert.ok(app.includes("TAUNT_TARGET_EFFECTS") && app.includes("tauntLegalTaunters"), "falta la lógica de provocación");
  assert.ok(app.includes("AUTO_PASS_KEY") && app.includes("AUTO_PASS_KEY"), "clave auto-pasar");
  assert.ok(client.includes("load_auto_pass") && client.includes("openingAuctionAutoPassV1"), "el cliente Rust persiste auto-pasar");
  assert.ok(client.includes("auto_pass_phase") && client.includes("has_usable_manual"), "el cliente Rust usa auto-pasar");
  const data = JSON.parse(read("editor-data.json"));
  assert.equal(data.stars["309"], 2, "Chopper debe tener 2★ base horneadas");
  for (const effect of ["max-mana-per-round", "self-taunt", "poison-strike", "taunt-burn-random", "burn-one", "burn-all-enemies", "fire-strike", "poison-one", "chopper-aura", "invoke-random-females", "clean-one-destroyed"]) {
    assert.ok(abilities.includes(effect), `falta el efecto ${effect}`);
  }
  for (const id of ["88350", "89363", "63351", "2072", "mal-141624", "68", "129133", "5187", "136070", "309", "mal-2951", "mal-5833", "mal-187463"]) {
    assert.ok(abilities.includes(`"${id}": {`), `falta la habilidad stock de ${id}`);
  }
  assert.ok(abilities.includes("mano") || abilities.includes("Médico de a bordo"), "Chopper debe tener habilidad");
  assert.ok(!abilities.includes("Al comprarla: limpia todas las cartas eliminadas"), "Kafka ya no limpia al comprarla");
  assert.ok(abilities.includes("Cuando quieras: limpia todas las cartas eliminadas"), "Kafka es manual");
  assert.ok(app.includes("🔥") && app.includes("😡") && app.includes("☠"), "faltan badges de estados");
  assert.ok(client.includes("😡") && client.includes("☠") && client.includes("🔥"), "faltan badges de estados en el cliente");
  assert.ok(client.includes("is-taunt-badge") && client.includes("is-poisoned-badge") && client.includes("is-burned-badge"), "faltan clases de badge en el cliente");
  assert.ok(app.includes("is-taunt-badge") && app.includes("is-poisoned-badge") && app.includes("is-burned-badge"), "faltan clases de badge en web");
});
