# Opening Auction

Juego local para dos jugadores: se subastan openings o personajes de anime. En los modos normales nadie gana; en el modo Habilidades gana quien junta más estrellas.

El proyecto activo es el port a Rust (`opening-auction-rust/`), con motor `oa-core`, cliente WASM y salas online. La versión web original (`web/`) queda **congelada como legado** y no se actualiza.

## Abrir

- **Online (producción):** <https://subasta-anime.pages.dev> (cliente Rust; salas en `https://subasta-anime-ws.pinkyleeg2000.workers.dev`).
- **Local (Rust):** `cargo run -p oa-server` y abrir <http://127.0.0.1:3000>, o `trunk serve` en `opening-auction-rust/client/`.
- **Legado JS:** **`web/OpeningAuction.html`** sigue disponible como referencia histórica, sin mantenimiento.

Necesita internet para los vídeos/portadas de openings (AnimeThemes) y las imágenes de personajes (MAL/AniList). Las fuentes de Google son opcionales: si fallan, se usan las del sistema.

## Modos

- **Openings:** se reproduce un clip de 10 s desde el drop o un fragmento aleatorio. Después se revela el título y empieza la puja.
- **Personajes:** se muestra directamente la imagen, el nombre y el anime. Sin espera, sin clip y sin botones de vídeo. La puja empieza al instante.

En los dos modos se mantienen las mismas opciones: 2–20 rondas, Top 10/100/200/300/400 o **Todos**, puja estándar, a ciegas o **Habilidades** (solo en Personajes), dinero inicial configurable, máximo la mitad de las cartas por jugador y sin ganador declarado (salvo en Habilidades). En puja estándar, el primer turno puede ser Jugador 1, Jugador 2 o **Aleatorio**, y el orden de apertura puede ser **Alternar** o **Pierde y abre**. En openings, el filtro **Época** limita el catálogo (clásicos hasta 2009, años 10 o años 20). La configuración se recuerda al recargar y la partida en curso se guarda sola: al volver verás el botón **Continuar partida** (en puja a ciegas solo se guardan las pujas ya reveladas). Durante la partida, **Ver colección** muestra las cartas ya compradas de cada jugador (nombre, anime, ronda y precio) y el registro de eventos; el mismo registro aparece en Resultados. En el modo **Habilidades** cada personaje suma puntos por su posición en el catálogo (de 1 a 5 estrellas) y algunos famosos conceden habilidades que se activan con un botón (dinero infinito, borrar o robar una carta rival, puntos ×2 o proteger una carta); al final gana quien junta más estrellas.

En **Ver personajes** puedes elegir la imagen de cada ficha, crear pools con nombre (con aviso si sobrescribes una existente), renombrarlas y borrarlas — al crearlas aparecen al instante en el menú inicial para elegirlas, el botón **Editar** del menú abre la galería con esa pool ya aplicada para ajustarla, y guardar cambios sobre la pool seleccionada la actualiza sin aviso, buscar por nombre o anime, ordenar (Top, favoritos, A–Z, anime), incluir/excluir de una vez solo los personajes visibles y filtrar por género (Todos/Tíos/Tías/Otros) y por anime pulsando el título de una tarjeta; el botón «Ver todos los animes» quita ese filtro. Los filtros solo cambian la vista: no modifican los ticks ni las pools guardadas. El desplegable incluye las pools fijas **Pinky** (481 personajes) y **Completa** (632); en todas las pools el Top se corta dentro de la propia pool (ordenada de mejor a peor por favoritos), no sobre el catálogo global. Con **Exportar/Importar datos** puedes guardar pools, exclusiones e imágenes elegidas en un JSON y compartirlo o restaurarlo en otro navegador.

## Puja a ciegas

Cada jugador escribe su número en su casilla. El número no se ve; solo el cursor. No hay botón «Listo»: cuando los dos han escrito, se pulsa **Revelar pujas**. Mínimo 0 €. Gana la puja más alta; un empate o un 0/0 quedan sin vender.

## Resultados

- Openings: tarjetas con vídeo, controles nativos, `Reproducir` y `Ver completo`/`Volver al clip`. Los vídeos cargan bajo demanda y tienen `Reintentar` si el host falla.
- Personajes: tarjetas con imagen, nombre, anime y precio, sin vídeo.
- No hay ranking. La app muestra las colecciones y el dinero restante; en Habilidades sí declara ganador por estrellas.

## Archivos

| Archivo | Función |
| --- | --- |
| `opening-auction-rust/` | **Juego activo (Rust: core, cliente, servidor, worker)** |
| `web/OpeningAuction.html` | Legado JS congelado (sin mantenimiento) |
| `web/index.html` | Fuente de la interfaz |
| `web/styles.css` | Estilos |
| `web/app.js` | Lógica de pantallas, pujas, vídeo e imágenes |
| `web/state.js` | Estado y reglas de la partida |
| `web/openings.js` | Catálogo de 400 openings |
| `web/characters.js` | Catálogo de 632 personajes (Pinky 481 + rescatados + extras) |
| `web/abilities.js` | Habilidades del modo Habilidades y sus parámetros (`EFFECT_INFO`) |
| `web/scripts/` | Generadores de catálogos y del archivo único |
| `web/tests/state.test.js` | Pruebas de las reglas |
| `web/tests/app-structure.test.js` | Comprobación de la estructura del HTML único |
| `web/tests/abilities-behavior.test.js` | Pruebas de comportamiento de habilidades (dinero, maná, estrellas) |
| `opening-auction-rust/core/` | Motor de reglas y habilidades (`oa-core`) |
| `opening-auction-rust/client/` | Cliente WASM (Leptos + Trunk) |
| `opening-auction-rust/server/` | Servidor local Axum/WebSocket |
| `opening-auction-rust/cloudflare/` | Worker de salas online |

## Probar y desplegar (Rust)

```powershell
cd opening-auction-rust
cargo test -p oa-core
cargo check -p oa-client -p oa-server

# Cliente a producción (Pages, rama main)
cd client; trunk build --release; cd ..
npx wrangler pages deploy client/dist --project-name subasta-anime --branch main

# Worker de salas
cd cloudflare; npx wrangler deploy
```

## Regenerar

Requiere Node 18+, `ffmpeg` en el PATH e internet para los catálogos.

```bash
node web/scripts/build-openings.mjs
node web/scripts/analyze-drops.mjs
node web/scripts/emit-openings.mjs
node web/scripts/build-characters.mjs
node web/scripts/merge-pinky.mjs
node web/scripts/build-full-pool.mjs
node web/scripts/build-single.mjs
```

`build-full-pool.mjs` une los 481 de Pinky con los 149 rescatados y los 2 extras (`web/data/full-pool-extras.json`), normaliza los títulos de anime, completa género/imagen con AniList (con correcciones manuales de género y de anime para casos concretos) y deja `web/pinky.js` con `PINKY_IDS` (481) y `FULL_POOL_IDS` (632).

`build-single.mjs` genera `web/OpeningAuction.html` con CSS, lógica y los dos catálogos incrustados.

## Pruebas

```bash
node --test web/tests/
```

## Notas

- AnimeThemes devuelve ocasionalmente `503 Service Temporarily Unavailable`. La app tiene watchdog, reintentos y botón `Saltar`/`Reintentar`.
- Las imágenes de personajes son oficiales: MAL original primero y AniList como segunda opción cuando existe. Nada de fan art. Si cambian de URL, hay que regenerar `web/characters.js`.
- El mapa de alias de nombres/anime está en `web/scripts/build-full-pool.mjs`. Los alias conocidos se aplican al catálogo sin tocar el nombre guardado en la pool. Las variantes de temporada/película/OVA se agrupan bajo el título base del anime.
- No hay ranking. El modo Habilidades sí muestra ganador por estrellas al final.
