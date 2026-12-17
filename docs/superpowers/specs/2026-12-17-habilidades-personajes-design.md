# Lote 68 - Habilidades de personajes (diseño)

Fecha: 2026-12-17
Estado: propuesto, pendiente de aprobación

## Intención

Cambiar o crear habilidades para 30 personajes, en el juego JS y en el port Rust, manteniendo ambos equivalentes.

## Objetivos

- Cada personaje listado cumple exactamente la mecánica de la tabla.
- JS y port Rust se comportan igual; los tests de partidas completas se regeneran con `opening-auction-rust/tools/verify-full-game-tests.mjs --apply`.
- Datos regenerados: `web/editor-data.json` -> `opening-auction-rust/data/*` vía `tools/convert-data.mjs`, y `web/OpeningAuction.html` reconstruido con `web/scripts/build-single.mjs`.

## No objetivos

- No se añaden personajes nuevos al catálogo.
- No se tocan los precios de compra en € salvo donde se dice.
- No se rediseña la interfaz; solo se usan los flujos de targeting/log existentes.

## Restricciones

- `web/characters.js` es generado: no editar a mano.
- Estrellas base (1-5): se tocan en `web/editor-data.json` -> `stars` (el editor), no en el código.
- Cada efecto nuevo necesita JS (`web/app.js` + `web/abilities.js`) y Rust (`engine.rs`), más tests en ambos.
- Cambiar habilidades invalida los 42 tests `full_game_seed*_matches_js`: regenerar.
- Regla de oro del HANDOFF: nunca editar `web/OpeningAuction.html` a mano.

## Enfoques considerados

- **A. Un efecto a medida por personaje.** Máximo control, pero duplica ~25 efectos nuevos en dos motores.
- **B. Reutilizar primitivas existentes con `params`** (estrellas dinámicas, daño de estrellas, invocación, silencio, maná) y escribir efecto nuevo solo cuando nada encaja. Menos código y más fácil de portar.
- Elegido: **B**, con efectos a medida para Kise, Aomine, Yuu y Anya, que no se parecen a nada existente.

## Tabla de cambios

Formato: id | personaje | habilidad | tipo | maná | límite | mecánica.

### Solo datos (estrellas base o límites)

| Id | Personaje | Cambio |
|---|---|---|
| 127222 | Mai Sakurajima | «Bunny Girl» (ya renombrada): añadir límite 1 vez por partida a `expand-team-slot`. |
| 133676 | Marin Kitagawa | «Cosplay Enjoyer» (ya renombrada): 3★ base. Mantiene `steal-mana` (maná 1). |
| 88575 | Rem | «Corazón de sirvienta» (ya renombrada): sin cambios mecánicos. |
| 5 | Ichigo Kurosaki | «Bankai»: límite 1 vez por ronda. |
| 723 | Nami | «Gata ladrona»: 3★ base (mantiene `steal-5-euros`). |

### Reutilizar primitiva con parámetros

| Id | Personaje | Habilidad | Tipo | Maná | Límite | Mecánica |
|---|---|---|---|---|---|---|
| 89361 | Megumin | «¡Explosión!» | manual | 1 | 1/partida | Borra una carta aleatoria (tuya o rival) y ahora puede elegir cartas intocables (`canHitUntargetable`). |
| 126635 | Megumi Fushiguro | «Ritual de las sombras» | pasiva al comprar | - | - | Invoca a tu equipo una carta aleatoria del catálogo con 1★ base que no esté en juego. Sustituye `combo-five`. |
| 1 | Spike Spiegel | «Bucle temporal» (label actual) | pasiva al comprar | - | - | Te devuelven la mitad de lo pagado (redondeo abajo) y ganas +1 maná máximo recargado. |
| 129130 | Inosuke Hashibira | «Poder del jabalí» | pasiva al comprar | - | - | Todas las cartas enemigas vivas pierden 1★ (respetan escudo; las protegidas no se tocan). |

### Efecto nuevo

| Id | Personaje | Habilidad (propuesta) | Tipo | Maná | Límite | Mecánica |
|---|---|---|---|---|---|---|
| 90107 | Kusuo Saiki | «Desintegración psíquica» | manual | 2 | - | Elige UNA carta enemiga viva con menos estrellas que Kusuo y la destruye (respeta protegidas, escudos, inmortales e intocables). Sustituye `crush-below`. |
| 22037 | Hitagi Senjougahara | «Peso de cangrejo» | pasiva al comprar | - | - | Al entrar pasa a tus invocaciones: no ocupa hueco, pero cuenta estrellas, puntos y puede recibir escudos. 3★ base. |
| 66173 | Izumi Miyamura | «Piercing oculto» | pasiva dinámica | - | - | +5★ mientras Kyouko Hori esté vivo en tu equipo. |
| 66171 | Kyouko Hori | «Delantal» | pasiva dinámica | - | - | +5★ mientras Izumi Miyamura esté vivo en tu equipo. |
| 137081 | Aki Hayakawa | «Caza de demonios» | manual | 0 | - | Elige una carta enemiga: Aki pierde 1★ y el objetivo recibe 3★ de daño (si llega a 0 se destruye). Sustituye `combo-five`. |
| 64769 | Shouyou Hinata | «Remate» | pasiva al comprar | - | - | +2 maná máximo y rellena 2 de maná. 3★ base. |
| 68 | Roy Mustang | «Alquimia de llama» | manual | 2 | - | Elige una carta enemiga: pierde 3★ y Roy gana un escudo. |
| 127518 | Nezuko Kamado | «Sangre de demonio» | pasiva reactiva | - | - | Si una carta muere en la partida y Nezuko está viva en tu equipo: Nezuko +6★ y un aliado vivo aleatorio gana escudo. |
| 121102 | Yuu Ishigami | «Presión social» | manual | 3 | 1/partida | El rival pierde 1 hueco de fichar el resto de la partida. |
| 4003 | Joutarou Kuujou | «Star Platinum» | manual | 1 | 1/partida | El rival no puede usar habilidades manuales en el siguiente turno y su próxima compra pierde 1★. |
| 71121 | Hange Zoe | «Curiosidad titánica» | pasiva dinámica | - | - | +5★ mientras alguna carta viva de la partida tenga más de 10★. |
| 23602 | Shinobu Oshino | «Donut mágico» | manual | 0 | 1/partida | Paga 5 € y tira 1d2: 1 -> +1 maná máximo recargado; 2 -> +1★ a esta carta. |
| 138100 | Anya Forger | «Leer la mente» | pasiva global | - | - | Nadie muere: la carta que quedaría a 0★ se queda a 1★ (ambos equipos). 3★ base. |
| 46496 | Erwin Smith | «Carga de caballería» | manual | 1 | 1/partida | Elige 1 aliado y 1 enemigo: ambos se eliminan. 3★ base. |
| 123285 | Asta | «Anti-magia» | manual | 1 | 1/partida | Las habilidades manuales del rival cuestan +1 maná el resto de la partida. |
| mal-42038 | Seijuurou Akashi | «Emperor Eye» | pasiva al comprar | - | - | Reparte 5★ entre tu equipo: +1 a cada aliado vivo en orden de hueco hasta agotar 5. |
| 36820 | Daiki Aomine | «Zona» | pasiva al comprar | - | 1/partida | La próxima carta que gane el rival entra con la mitad de estrellas (redondeo abajo). |
| mal-21332 | Ryouta Kise | «Perfect Copy» | pasiva al comprar | - | 1/partida | Copia la próxima habilidad manual que use el rival: puedes lanzarla pagando el mismo maná que pagó el rival. |
| mal-18770 | Taiga Kagami | «Salto imposible» | pasiva al comprar | - | - | Invoca a Tetsuya Kuroko si no está ya en la partida. |
| mal-22253 | Shintarou Midorima | «Tiro de precisión» | pasiva dinámica | - | - | +3★ por cada personaje de Kuroko's Basketball vivo en la partida (ambos equipos, incluida ella). |
| mal-36976 | Atsushi Murasakibara | «Defensa absoluta» | pasiva al comprar | - | - | 2★ base. Al entrar, un aliado vivo aleatorio gana escudo (él mismo si no hay otro). |

## Reglas transversales

- Daño de estrellas: una carta a 0★ se destruye; el escudo absorbe un golpe y desaparece; las protegidas no se tocan; las inmortales no mueren; las intocables no se eligen.
- Los límites 1/partida y 1/ronda usan el mecanismo existente (`mark_used_once` / `mark_used_round` en Rust, `hasUsedOnce` / banderas `result.*` en JS).
- Las invocadas no ocupan hueco y cuentan para puntos; Hitagi se comporta como ellas.
- Los escudos son `result.shield` / `protected_ids` según el caso existente.

## Decisiones tomadas (corregibles)

- Kusuo: «menos estrellas» es estricto; el coste es 2 maná.
- Inosuke: -1★ a cada enemigo vivo, incluida invocadas; no elige objetivo.
- Hitagi: cuenta todo (estrellas, puntos, escudos), como una invocada normal.
- Anya: aplica a los dos equipos.
- Roy: «x2 de maná» se entiende como cuesta 2 maná.
- Midorima: se cuenta a sí misma.
- Akashi: reparto 1★ por aliado vivo hasta 5.
- Anya: intercepta toda destrucción (daño que deja a 0★, eliminaciones directas, sacrificios y veneno), también sobre invocadas y sobre ella misma; una carta que llegaría a 0★ por cualquier vía se queda a 1★.
- Kise: elige objetivos nuevos al copiar; la fuente es Kise («esta carta» = Kise); se lanza al copiarse (pendiente inmediato); la habilidad del rival se resuelve igual (copia, no roba); paga el maná efectivo que pagó el rival (tras descuentos); no hereda los límites del original; la copia es 1/partida.
- Aomine: mitad de las estrellas finales de entrada (valor ya congelado), mínimo 1★; aplica a toda carta que se una al equipo rival (compra o invocación).
- Yuu: hueco de equipo (`teamBonusSlots`), mínimo 0; las cartas ya colocadas no se descartan.
- Erwin: el aliado se elige entre los vivos (puede ser él mismo); el enemigo respeta protección, inmortalidad e intocabilidad como en netero/dazai; ambos quedan destruidos ocupando hueco; el escudo no salva del sacrificio.
- Efectos dirigidos nuevos (Kusuo, Aki, Roy, Erwin): pueden elegir tanto huecos como invocadas, respetando protegidas, inmortales e intocables.
- Joutarou: la próxima compra del rival pierde 1★ con mínimo 1★; solo compras (no invocadas); los escudos no interactúan; el silencio reutiliza `silenced` hasta el final del siguiente turno rival; 1/partida.
- Spike: «recargado» = además +1 maná actual.
- Murasakibara: escudo a un aliado vivo aleatorio, excluyéndose si hay otros.
- Megumi Fushiguro: «1★ base» = estrellas base del catálogo (con los overrides del editor).
- Las invocadas cuentan para las pasivas de conteo (precedente `collectionEntries`).

## Pruebas y regeneración

1. Tests JS de comportamiento por efecto (`web/tests/abilities-behavior.test.js`, `web/tests/state.test.js`).
2. Tests Rust por efecto en `engine.rs` + `cargo test -p oa-core`.
3. Regenerar los literales de partidas completas: `node opening-auction-rust/tools/verify-full-game-tests.mjs --apply` (solo si todos pasan) tras regenerar `web/tests/gen-full-game.js` si cambia su comportamiento.
4. Regenerar datos del port: `node opening-auction-rust/tools/convert-data.mjs`.
5. Reconstruir `web/OpeningAuction.html`: `node web/scripts/build-single.mjs`.

## Fases

1. Datos y límites (Mai, Marin, Rem, Ichigo, Nami + estrellas base).
2. Reutilización (Megumin, Megumi, Spike, Inosuke).
3. Efectos nuevos simples (Kusuo, Hitagi, Izumi/Kyouko, Aki, Hinata, Roy, Nezuko, Yuu, Joutarou, Hange, Shinobu, Erwin, Asta, Murasakibara).
4. Efectos nuevos complejos (Anya, Akashi, Aomine, Kise, Kagami, Midorima).
