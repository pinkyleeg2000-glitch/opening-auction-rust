# Habilidades de personajes (Lote 68) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cambiar o crear la habilidad de 30 personajes en el juego JS y en el port Rust, manteniendo ambos motores equivalentes, y regenerar datos, tests de partidas completas y `web/OpeningAuction.html`.

**Architecture:** Se editan las fuentes JS (`web/abilities.js` para datos, `web/app.js` para lógica, `web/editor-data.json` para estrellas base), se porta cada cambio a `opening-auction-rust/core/src/engine.rs`, se regeneran los datos del port con `convert-data.mjs`, y al final se regeneran los 42 tests `full_game_seed*_matches_js` con `verify-full-game-tests.mjs --apply` y se reconstruye el HTML.

**Tech Stack:** JS (juego), Rust (port `oa-core`), Node 20 para tests.

**Spec:** `docs/superpowers/specs/2026-12-17-habilidades-personajes-design.md`

## Global Constraints

- `web/characters.js` es generado: nunca editarlo a mano.
- `web/OpeningAuction.html` nunca se edita a mano; se reconstruye con `node web/scripts/build-single.mjs` (solo en la última tarea).
- Los datos del port (`opening-auction-rust/data/*`) solo se regeneran con `node opening-auction-rust/tools/convert-data.mjs`, nunca a mano.
- Estrellas base solo en `web/editor-data.json` (`stars`), no en código.
- JS y Rust deben comportarse igual y consumir la RNG en el mismo orden: cada efecto que tire dados debe hacer exactamente las mismas llamadas a `rng` en ambos motores.
- Los literales de partidas completas solo se regeneran UNA vez, al final (Task 8), con `verify-full-game-tests.mjs --apply` (que se niega si algo no cuadra). Hasta entonces correr los tests Rust con `-- --skip full_game`.
- Node 20 para los tests JS: `& "C:\Users\lluis\AppData\Local\Temp\opencode\node20\node.exe" --test web/tests/` (el `node` del PATH es 16 y no soporta `--test`).
- El número de entradas de `web/abilities.js` puede subir de 156: hay `assert_eq!(catalog.len(), 156)` dentro del módulo `full_game_seeds_tests` que se regenera en Task 8.
- No hay `git` en este entorno: no hay pasos de commit.
- Límites y maná de cada habilidad: exactamente los de la tabla del spec.

## Review Focus

- **Anya (`no-death-aura`)** debe interceptar TODAS las vías de destrucción (daño que deja a 0★, eliminaciones directas, sacrificios, veneno, invocadas y ella misma). Una vía sin cubrir rompe la promesa «nadie muere» en silencio.
- **Orden de la RNG**: un efecto nuevo que tire dados con distinto número de llamadas en JS y Rust hace divergir los 42 seeds.
- **Protecciones**: intocable/protegida/inmortal/escudo en cada efecto dirigido nuevo (Kusuo, Aki, Roy, Erwin, Joutarou).
- **Pasivas dinámicas** (`ally-stars-bonus`, `titan-curiosity`, `precision-shot`) recalculadas en cada consulta, nunca cacheadas: si el aliado muere, el bonus desaparece.
- **Límites 1/partida y 1/ronda** marcados en ambos motores en el mismo momento (si no, se puede usar dos veces en uno de los dos).

---

### Task 1: Datos y límites (fase 1 del spec)

**Files:**
- Modify: `web/abilities.js` (entradas `"127222"`, `"5"`)
- Modify: `web/editor-data.json` (estrellas base de `133676`, `723`, `22037`, `64769`, `138100`, `46496`, `mal-36976`)
- Generated: `opening-auction-rust/data/*` (vía `convert-data.mjs`)

**Interfaces:**
- Consumes: entradas existentes `expand-team-slot` y `bankai`.
- Produces: estrellas base fijadas para los efectos de las tareas siguientes; `expand-team-slot` de Mai y `bankai` de Ichigo limitados en ambos motores.

- [ ] **Step 1: Editar datos**
  - Mai (127222): añadir `limit: "oncePerGame"` a su `expand-team-slot`.
  - Ichigo (5): añadir `limit: "oncePerRound"` a `bankai`.
  - `web/editor-data.json`: `stars` 3 para Marin, Nami, Hitagi, Hinata, Anya, Erwin; 2 para Murasakibara (donde el editor guarda el override por id; copiar la forma de un id que ya tenga `stars`).
- [ ] **Step 2: Regenerar datos del port**

  Run: `node opening-auction-rust/tools/convert-data.mjs`
  Expected: sin error; `opening-auction-rust/data/baked_stars.json` refleja las nuevas estrellas.

- [ ] **Step 3: Test Rust de límites**

  Añadir en el módulo de tests de habilidades de `engine.rs` un test `fn bankai_once_per_round() { ... }` que active `bankai` dos veces en la misma ronda y compruebe que la segunda no tiene efecto / no queda pendiente, y otro `fn mai_slot_once_per_game() { ... }` análogo. Seguir el patrón `pendp(...)` existente (p. ej. `engine.rs:7546`).

- [ ] **Step 4: Verificar**
  - `cargo test -p oa-core -- --skip full_game` (en `opening-auction-rust`) → todo pasa.
  - `& "C:\Users\lluis\AppData\Local\Temp\opencode\node20\node.exe" --test web/tests/` → todo pasa.

---

### Task 2: Reutilización con params (Megumin, Megumi, Spike, Inosuke)

**Files:**
- Modify: `web/abilities.js` (entradas `89361`, `126635`, `1`, `129130`)
- Modify: `web/app.js` (targeting de `explosion-both`; `applyAutoAbility` en `web/app.js:996`; resolución de `refund-half-self`)
- Modify: `opening-auction-rust/core/src/engine.rs` (mismos cuatro efectos)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: primitiva de invocación usada por `pay5-invoke-ally`/`invoke-pikachu`; primitiva `refund-half-self` (Rust ya la tiene en `engine.rs:3349`).
- Produces:
  - Param `canHitUntargetable: true` en `explosion-both` (Megumin): la elegibilidad del objetivo deja pasar intocables.
  - Efecto `invoke-random-1star` (pasiva al comprar, Megumi): invoca al equipo del dueño una carta aleatoria del catálogo con 1★ base que no esté en juego. Consume exactamente 1 tirada de RNG, índice `floor(r * candidatos.len())`.
  - Param `manaBonus: 1` en `refund-half-self` (Spike): además de devolver la mitad (redondeo abajo) gana +1 maná máximo y +1 maná actual. Si su efecto actual no es `refund-half-self`, sustituirlo por él con ese param.
  - Efecto `star-drain-all-enemies` (pasiva al comprar, Inosuke): cada enemigo vivo (invocadas incluidas) pierde 1★; el escudo absorbe el golpe y desaparece; las protegidas no se tocan; no elige objetivo.

- [ ] **Step 1: Tests que fallan**
  - JS: en `web/tests/abilities-behavior.test.js`, un test por efecto (`explosion-both` con intocable elegible, Megumi invoca una carta que no está en juego, Spike devuelve mitad y +1 maná, Inosuke baja 1★ a todos los rivales vivos).
  - Rust: tests `megumin_explosion_hits_untargetable`, `megumi_invokes_random_1star`, `spike_refund_half_adds_mana`, `inosuke_drains_all_enemies` con `pendp(...)`.
- [ ] **Step 2: Ejecutar y ver fallar**

  Run: `cargo test -p oa-core megumin_explosion -- --skip full_game` y el test JS equivalente.
  Expected: FAIL (efecto/param no reconocido).

- [ ] **Step 3: Implementar JS**
  - `explosion-both`: en el filtro de objetivos y en la resolución, permitir intocables cuando `canHitUntargetable`.
  - `applyAutoAbility`: casos `invoke-random-1star` (usar la misma función de invocación existente; una sola `Math.random()`) y `star-drain-all-enemies` (recorrer enemigos vivos; reutilizar el aplicador de daño/protección existente).
  - `refund-half-self`: aplicar `manaBonus` (máximo y actual).
- [ ] **Step 4: Implementar Rust**

  Espejo en `engine.rs`: misma semántica y **mismo número de llamadas a `rng`** (1 tirada en Megumi). Para Inosuke, reutilizar el helper de daño de estrellas existente (el de `crush-below`).
- [ ] **Step 5: Regenerar datos y verificar**

  Run: `node opening-auction-rust/tools/convert-data.mjs`, luego `cargo test -p oa-core -- --skip full_game` y `node20 --test web/tests/`.
  Expected: PASS en ambos.

---

### Task 3: Daño dirigido de estrellas (Kusuo, Aki, Roy)

**Files:**
- Modify: `web/abilities.js` (`90107`, `137081`, `68`)
- Modify: `web/app.js` (resolución manual ~`web/app.js:3556`, targeting ~`web/app.js:4742`)
- Modify: `opening-auction-rust/core/src/engine.rs` (resolución ~`engine.rs:2470`, activación manual ~`engine.rs:1832`)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: helper de daño de estrellas de `crush-below`; filtros de targeting existentes (protegida/intocable/inmortal).
- Produces: tres efectos manuales nuevos:
  - `psychic-destroy-weaker` (Kusuo, maná 2): elige UNA enemiga viva con estrellas estrictamente menores que las de Kusuo y la destruye; respeta protegidas, escudos, inmortales e intocables. Sustituye `crush-below`.
  - `demon-hunt` (Aki, maná 0): elige una enemiga; Aki pierde 1★ y el objetivo recibe 3★ de daño (a 0★ se destruye). Sustituye `combo-five`.
  - `flame-alchemy` (Roy, maná 2): elige una enemiga; pierde 3★ y Roy gana escudo.
- Targeting: pueden elegir huecos e invocadas; intocables no elegibles por defecto.

- [ ] **Step 1: Tests que fallan**

  JS: `Kusuo destruye una enemiga con menos estrellas`, `Kusuo no puede elegir una enemiga con más estrellas`, `Aki pierde 1★ y el objetivo 3★`, `Roy quita 3★ y gana escudo`.
  Rust: `kusuo_destroy_weaker_enemy`, `kusuo_respects_protection`, `aki_hunt_damage`, `roy_flame_shield`.

- [ ] **Step 2: Ejecutar y ver fallar**

  Run: `cargo test -p oa-core kusuo -- --skip full_game`
  Expected: FAIL.

- [ ] **Step 3: Implementar JS** (resolución + caso de targeting para cada efecto).
- [ ] **Step 4: Implementar Rust** (espejo; sin RNG en estos efectos).
- [ ] **Step 5: Regenerar datos y verificar** (`convert-data.mjs`, `cargo test -p oa-core -- --skip full_game`, `node20 --test web/tests/`).

---

### Task 4: Pasivas dinámicas (Izumi, Kyouko, Hange, Midorima)

**Files:**
- Modify: `web/abilities.js` (`66173`, `66171`, `71121`, `mal-22253`)
- Modify: `web/app.js` (cálculo de estrellas efectivas de `cardStars`; estrellas base `baseStars`)
- Modify: `opening-auction-rust/core/src/engine.rs` (cálculo de estrellas, ~`engine.rs:486`)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: `cardStars` (JS) y la función de estrellas efectivas (Rust); `collectionEntries`-equivalente para contar invocadas.
- Produces: pasivas calculadas en cada consulta (nunca cacheadas):
  - `ally-stars-bonus` con params `partnerId` y `bonus`: Izumi `{partnerId:"66171", bonus:5}`, Kyouko `{partnerId:"66173", bonus:5}`. Solo si el partner está vivo en el mismo equipo.
  - `titan-curiosity` `{thresholdStars:10, bonus:5}`: +5★ si alguna carta viva de la partida tiene más de 10★.
  - `precision-shot` `{anime:"<valor anime de las 7 cartas de Kuroko>", bonusPer:3}`: +3★ por cada personaje vivo de ese anime en la partida (ambos equipos, ella incluida). Leer el valor exacto de `web/characters.js` para `mal-22253`.

- [ ] **Step 1: Tests que fallan**

  JS: `Izumi gana 5★ con Kyouko vivo y pierde el bonus al morir ella`, `Hange gana 5★ si hay una carta de más de 10★`, `Midorima suma 3★ por carta de Kuroko viva`.
  Rust: `izumi_kyouko_dynamic_bonus`, `hange_titan_curiosity`, `midorima_counts_kuroko`.

- [ ] **Step 2: Ejecutar y ver fallar**

  Run: `cargo test -p oa-core izumi_ -- --skip full_game`
  Expected: FAIL.

- [ ] **Step 3: Implementar JS** en el cálculo de estrellas efectivas.
- [ ] **Step 4: Implementar Rust** en el cálculo equivalente.
- [ ] **Step 5: Regenerar datos y verificar** (`convert-data.mjs`, `cargo test -p oa-core -- --skip full_game`, `node20 --test web/tests/`).

---

### Task 5: Pasivas al comprar (Hitagi, Hinata, Murasakibara, Kagami)

**Files:**
- Modify: `web/abilities.js` (`22037`, `64769`, `mal-36976`, `mal-18770`)
- Modify: `web/app.js` (`applyAutoAbility`)
- Modify: `opening-auction-rust/core/src/engine.rs` (`apply_auto_ability_at`, ~`engine.rs:3001`)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: lista de invocadas del jugador (`game.invoked`), cálculo de estrellas base, helper de escudo existente, helper de invocación.
- Produces:
  - `enter-as-invoked` (Hitagi): al comprarse pasa a las invocadas de su dueño: no ocupa hueco, cuenta estrellas/puntos y puede recibir escudos.
  - `mana-surge` `{maxMana:2, refill:2}` (Hinata): +2 maná máximo y rellena 2 de maná actual.
  - `absolute-defense` (Murasakibara): un aliado vivo aleatorio (excluyéndose si hay otros) gana escudo. 1 tirada de RNG.
  - `impossible-jump` `{invokeId:"mal-18769"}` (Kagami): invoca a Kuroko si no está ya en la partida.

- [ ] **Step 1: Tests que fallan**

  JS: `Hitagi entra como invocada sin ocupar hueco`, `Hinata sube maná máximo y actual`, `Murasakibara escuda a un aliado`, `Kagami invoca a Kuroko una sola vez`.
  Rust: `hitagi_enters_invoked`, `hinata_mana_surge`, `murasakibara_shield_ally`, `kagami_invokes_kuroko`.

- [ ] **Step 2: Ejecutar y ver fallar** (`cargo test -p oa-core hitagi -- --skip full_game` → FAIL).
- [ ] **Step 3: Implementar JS.**
- [ ] **Step 4: Implementar Rust** (1 tirada de RNG en Murasakibara en ambos; Kagami sin RNG).
- [ ] **Step 5: Regenerar datos y verificar** (`convert-data.mjs`, `cargo test -p oa-core -- --skip full_game`, `node20 --test web/tests/`).

---

### Task 6: Estados manuales (Yuu, Joutarou, Asta, Shinobu, Erwin)

**Files:**
- Modify: `web/abilities.js` (`121102`, `4003`, `123285`, `23602`, `46496`)
- Modify: `web/app.js` (Estado `ui`, resolución manual, coste `abilityManaCost`)
- Modify: `opening-auction-rust/core/src/engine.rs` + `state.rs` (campos nuevos en `GameState`/`Result`)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: `silenced` (ya existe), `teamBonusSlots` (ya existe), flags de límite por partida.
- Produces:
  - `social-pressure` (Yuu, maná 3, 1/partida): el rival pierde 1 hueco (`teamBonusSlots`, mínimo 0) el resto de la partida; las cartas ya colocadas no se descartan.
  - `star-platinum` (Joutarou, maná 1, 1/partida): silencia al rival hasta el final de su siguiente turno y su próxima compra pierde 1★ (mínimo 1★; solo compras, no invocadas). Estado nuevo: `next_purchase_star_penalty[2]`.
  - `anti-magic` (Asta, maná 1, 1/partida): las manuales del rival cuestan +1 maná el resto de la partida. Estado nuevo: `manual_cost_plus[2]`, aplicado en `abilityManaCost`/equivalente Rust.
  - `magic-donut` (Shinobu, maná 0, 1/partida): solo si hay ≥5 €; paga 5 € y tira 1d2 (1 tirada): 1 → +1 maná máximo recargado; 2 → +1★ a sí misma.
  - `cavalry-charge` (Erwin, maná 1, 1/partida): targeting en dos pasos (1 aliado vivo, puede ser él mismo; 1 enemigo que respeta protección/inmortalidad/intocabilidad como `netero-sacrifice`/`dazai-sacrifice`); ambos destruidos ocupando hueco; el escudo no salva del sacrificio.
- Nombres de estado JS: `ui.manualCostPlus = [0,0]`, `ui.nextPurchaseStarPenalty = [0,0]`.

- [ ] **Step 1: Tests que fallan**

  JS: `Yuu quita un hueco al rival`, `Joutarou silencia y penaliza la próxima compra`, `Asta encarece las manuales del rival`, `Shinobu paga 5 y aplica 1d2`, `Erwin sacrifica aliado y enemigo`.
  Rust: `yuu_slot_loss`, `joutarou_silence_and_penalty`, `asta_manual_cost_plus`, `shinobu_donut_dice`, `erwin_cavalry_charge`.

- [ ] **Step 2: Ejecutar y ver fallar** (`cargo test -p oa-core yuu_ -- --skip full_game` → FAIL).
- [ ] **Step 3: Implementar JS** (resolución + targeting de Erwin en dos pasos + coste).
- [ ] **Step 4: Implementar Rust** (espejo; 1 tirada de RNG en Shinobu).
- [ ] **Step 5: Regenerar datos y verificar** (`convert-data.mjs`, `cargo test -p oa-core -- --skip full_game`, `node20 --test web/tests/`).

---

### Task 7: Efectos complejos (Anya, Akashi, Aomine, Kise, Nezuko)

**Files:**
- Modify: `web/abilities.js` (`138100`, `mal-42038`, `36820`, `mal-21332`, `127518`)
- Modify: `web/app.js` (ruta central de destrucción, `applyAutoAbility`, pendientes, copia de habilidades)
- Modify: `opening-auction-rust/core/src/engine.rs` (helper de destrucción, `apply_auto_ability_at`, pendientes)
- Test: `web/tests/abilities-behavior.test.js`, tests de `engine.rs`

**Interfaces:**
- Consumes: helper de destrucción de bajo nivel de cada motor, cola de pendientes (`Pend` en Rust), `mark_used_once`.
- Produces:
  - `no-death-aura` (Anya): global mientras esté viva (cualquier equipo): ninguna carta baja de 1★; toda vía de destrucción (daño a 0★, eliminación directa, sacrificio, veneno, invocadas, ella misma) se intercepta y deja la carta a 1★. Implementar en el punto único de destrucción; antes, `grep` de toda asignación `destroyed = true`/`result.destroyed` en ambos motores y encaminarlas por el helper.
  - `emperor-eye` `{spread:5}` (Akashi): al comprar, +1★ a cada aliado vivo en orden de hueco hasta repartir 5.
  - `zona` (Aomine, 1/partida al comprar): la próxima carta que gane o invoque el rival entra con la mitad de sus estrellas finales (redondeo abajo, mínimo 1). Estado nuevo: `ui.zonaPending = [false,false]` / campo equivalente en Rust.
  - `perfect-copy` (Kise, 1/partida al comprar): copia la próxima manual del rival. Al usarla el rival: se encola un pendiente de Kise con el mismo `effect` y `params`, maná = maná efectivo pagado (tras descuentos), objetivos nuevos elegidos al copiar, fuente = Kise, sin heredar límites del original, y la copia se lanza al copiarse. La habilidad del rival se resuelve igual.
  - `demon-blood` (Nezuko): si una carta muere en la partida y Nezuko está viva en su equipo: Nezuko +6★ y un aliado vivo aleatorio gana escudo (1 tirada de RNG).

- [ ] **Step 1: Tests que fallan**

  JS: `Anya impide morir por daño, por eliminación directa y por sacrificio (ambos equipos)`, `Akashi reparte 5★`, `Aomine deja al rival con la mitad al entrar`, `Kise copia y lanza la manual del rival`, `Nezuko sube al morir una carta`.
  Rust: `anya_blocks_all_deaths`, `akashi_spreads_five`, `aomine_halves_next_rival_card`, `kise_copies_next_manual`, `nezuko_on_death`.

- [ ] **Step 2: Ejecutar y ver fallar** (`cargo test -p oa-core anya_ -- --skip full_game` → FAIL).
- [ ] **Step 3: Implementar JS** (empezando por Anya y su punto único de destrucción).
- [ ] **Step 4: Implementar Rust** (espejo; 1 tirada de RNG en Nezuko).
- [ ] **Step 5: Regenerar datos y verificar** (`convert-data.mjs`, `cargo test -p oa-core -- --skip full_game`, `node20 --test web/tests/`).

---

### Task 8: Regeneración final y verificación completa

**Files:**
- Generated: `opening-auction-rust/data/*`, literales de `engine.rs` (módulo `full_game_seeds_tests`), `web/OpeningAuction.html`
- Modify: `opening-auction-rust/README.md` (registrar el lote 68)

**Interfaces:**
- Consumes: todo lo anterior.

- [ ] **Step 1: Regenerar datos del port**

  Run: `node opening-auction-rust/tools/convert-data.mjs`
  Expected: sin error.

- [ ] **Step 2: Comparar los 42 tests de partidas completas**

  Run: `node opening-auction-rust/tools/verify-full-game-tests.mjs`
  Expected: 42/42 `ok`. Si alguno falla, arreglar el motor que diverge (JS o Rust) y repetir; NO aplicar todavía.

- [ ] **Step 3: Aplicar los literales**

  Run: `node opening-auction-rust/tools/verify-full-game-tests.mjs --apply`
  Expected: «engine.rs regenerado desde JS». Ejecutar otra vez sin `--apply`: 42/42 ok y con `--apply`: «nada que cambiar».

- [ ] **Step 4: Suites completas**
  - `cargo test -p oa-core` (en `opening-auction-rust`) → todos pasan (364 + nuevos).
  - `& "C:\Users\lluis\AppData\Local\Temp\opencode\node20\node.exe" --test web/tests/` → todos pasan.

- [ ] **Step 5: Reconstruir el HTML**

  Run: `node web/scripts/build-single.mjs`
  Expected: `web/OpeningAuction.html` actualizado (timestamp nuevo).

- [ ] **Step 6: Registrar el lote** en `opening-auction-rust/README.md` con una línea al estilo de las anteriores (lote 68: habilidades de 30 personajes JS+port, tests regenerados).
