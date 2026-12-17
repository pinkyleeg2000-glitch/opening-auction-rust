import fs from "node:fs/promises";
import vm from "node:vm";

const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";
const CACHE_FILE = "data/mal-images.json";
const REVIEW_FILE = "image-review-all.html";
const DELAY = 450;
const WORKERS = 2;

const known = {
  "Itsuki Nakano": "https://cdn.myanimelist.net/images/characters/5/437010.jpg",
  "Keisuke Baji": "https://cdn.myanimelist.net/images/characters/10/387998.jpg",
  "Power": "https://cdn.myanimelist.net/images/characters/7/494969.jpg",
  "Maomao": "https://cdn.myanimelist.net/images/characters/16/371204.jpg",
  "Ryuk": "https://cdn.myanimelist.net/images/characters/10/59125.jpg",
  "Lucy Heartfilia": "https://cdn.myanimelist.net/images/characters/7/67774.jpg",
  "Meguru Bachira": "https://cdn.myanimelist.net/images/characters/14/491180.jpg",
};

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function getText(url, tries = 3) {
  for (let attempt = 0; attempt < tries; attempt += 1) {
    try {
      const response = await fetch(url, {
        headers: { "User-Agent": UA, Accept: "text/html" },
        redirect: "follow",
      });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return await response.text();
    } catch (error) {
      if (attempt === tries - 1) throw error;
      await sleep(1200 * (attempt + 1));
    }
  }
  return "";
}

function firstCharacterId(html) {
  const match = html.match(/\/character\/(\d+)\/[^"'<> ]+/);
  return match ? match[1] : "";
}

function firstCharacterImage(html) {
  const match = html.match(/https:\/\/cdn\.myanimelist\.net\/images\/characters\/[^"'<> ]+?\.(?:jpg|jpeg|png|webp)/i);
  return match ? match[0] : "";
}

async function findMalImage(character) {
  if (known[character.name]) {
    return { image: known[character.name], malId: "", source: "known" };
  }
  const queries = [
    `${character.name} ${character.anime}`,
    character.name,
  ];
  for (const query of queries) {
    try {
      const search = await getText(`https://myanimelist.net/character.php?q=${encodeURIComponent(query)}`);
      const id = firstCharacterId(search);
      if (!id) {
        await sleep(DELAY);
        continue;
      }
      await sleep(DELAY);
      const page = await getText(`https://myanimelist.net/character/${id}`);
      const image = firstCharacterImage(page);
      if (image) return { image, malId: id, source: "mal" };
    } catch (error) {
      // Try the next query.
    }
    await sleep(DELAY);
  }
  return { image: "", malId: "", source: "missing" };
}

async function loadCharacters() {
  const code = await fs.readFile("characters.js", "utf8");
  const context = { window: {} };
  vm.createContext(context);
  vm.runInContext(code, context);
  return context.window.CHARACTERS;
}

async function loadCache() {
  try {
    return JSON.parse(await fs.readFile(CACHE_FILE, "utf8"));
  } catch {
    return {};
  }
}

async function main() {
  const characters = await loadCharacters();
  const cache = await loadCache();
  let cursor = 0;
  let changed = 0;

  async function worker() {
    while (cursor < characters.length) {
      const index = cursor;
      cursor += 1;
      const character = characters[index];
      if (cache[character.name]?.image) continue;

      const result = await findMalImage(character);
      cache[character.name] = {
        name: character.name,
        anime: character.anime,
        gender: character.gender || "",
        rank: index + 1,
        ...result,
      };
      changed += 1;
      if (changed % 20 === 0) {
        await fs.writeFile(CACHE_FILE, JSON.stringify(cache, null, 2), "utf8");
        console.log(`Progreso ${Object.keys(cache).length}/${characters.length}`);
      }
      await sleep(DELAY);
    }
  }

  await Promise.all(Array.from({ length: WORKERS }, () => worker()));
  await fs.writeFile(CACHE_FILE, JSON.stringify(cache, null, 2), "utf8");

  const rows = characters.map((character, index) => {
    const proposal = cache[character.name] || {};
    return {
      rank: index + 1,
      name: character.name,
      anime: character.anime,
      gender: character.gender || "",
      current: character.image,
      proposal: proposal.image || "",
      malId: proposal.malId || "",
    };
  });

  const found = rows.filter((row) => row.proposal).length;
  const cards = rows.map((row) => `
      <article class="review-card" data-name="${escapeAttr(row.name)}" data-anime="${escapeAttr(row.anime)}" data-found="${row.proposal ? "1" : "0"}">
        <header><span>#${row.rank}</span><h2>${escapeHtml(row.name)}</h2><small>${escapeHtml(row.anime)}</small></header>
        <div class="compare">
          <figure><img loading="lazy" src="${escapeAttr(row.current)}" alt="${escapeAttr(row.name)} actual"><figcaption>Opción 1 · AniList</figcaption></figure>
          <figure class="${row.proposal ? "proposal" : "missing"}">
            ${row.proposal ? `<img loading="lazy" src="${escapeAttr(row.proposal)}" alt="${escapeAttr(row.name)} opción 2">` : "<div class=\"no-image\">Sin propuesta</div>"}
            <figcaption>Opción 2 · MyAnimeList</figcaption>
          </figure>
        </div>
      </article>`).join("\n");

  const html = `<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Revisión de los 400 personajes · Opening Auction</title>
<style>
:root{color-scheme:dark;--bg:#08070f;--panel:#151226;--line:rgba(255,255,255,.12);--text:#f4f1ff;--muted:#a8a1bd;--cyan:#4be3d6;--pink:#ff4f9a}
*{box-sizing:border-box}body{margin:0;padding:26px 18px 60px;background:radial-gradient(circle at 10% 6%,rgba(143,107,255,.2),transparent 32%),var(--bg);color:var(--text);font-family:ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif}
.wrap{width:min(1500px,100%);margin:0 auto}.top{display:flex;justify-content:space-between;align-items:center;gap:16px}a{color:var(--cyan)}h1{margin:18px 0 8px;font-size:clamp(2rem,4vw,3.6rem);line-height:1}.lead{max-width:900px;color:var(--muted);line-height:1.6}.note{padding:11px 14px;border:1px solid rgba(75,227,214,.3);border-radius:12px;background:rgba(75,227,214,.07);color:#c8fffb;font-size:.84rem}
.tools{display:flex;flex-wrap:wrap;gap:10px;margin:18px 0}.tools input,.tools select{background:#141020;color:var(--text);border:1px solid var(--line);border-radius:10px;padding:9px 12px;font:inherit}.tools .count{color:var(--muted);font-size:.8rem;align-self:center}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:12px}.review-card{padding:10px;border:1px solid var(--line);border-radius:16px;background:var(--panel)}.review-card header{display:flex;align-items:baseline;gap:8px;flex-wrap:wrap;margin-bottom:8px}.review-card header span{color:var(--cyan);font-weight:800}.review-card h2{margin:0;font-size:1rem}.review-card small{color:var(--muted);font-size:.68rem}
.compare{display:grid;grid-template-columns:1fr 1fr;gap:7px}figure{margin:0;padding:6px;border:1px solid var(--line);border-radius:10px;background:rgba(0,0,0,.2)}figure img{display:block;width:100%;aspect-ratio:2/3;object-fit:contain;border-radius:7px;background:#05040a}figcaption{margin-top:5px;color:var(--muted);font-size:.62rem;text-align:center}.proposal figcaption{color:var(--cyan)}.no-image{display:grid;place-items:center;aspect-ratio:2/3;border-radius:7px;background:rgba(255,255,255,.04);color:var(--muted);font-size:.7rem;text-align:center}
.back{display:inline-flex;margin-top:24px;padding:10px 14px;border:1px solid var(--line);border-radius:10px;color:var(--text);text-decoration:none;background:rgba(255,255,255,.04)}
</style>
</head>
<body>
<main class="wrap">
<div class="top"><strong>OPENING AUCTION · REVISIÓN</strong><a href="OpeningAuction.html">Volver al juego</a></div>
<h1>Los 400, opción 1 vs opción 2.</h1>
<p class="lead">Opción 1 es la imagen actual de AniList. Opción 2 es la propuesta de MyAnimeList. <strong>Ninguna está aplicada al juego</strong>: esta página es solo para revisar. Hay ${found} propuestas encontradas de ${rows.length}.</p>
<p class="note">Si quieres la opción 2 en todos, dímelo y aplico las ${found} encontradas; las que faltan se quedan como están o las busco a mano.</p>
<div class="tools">
  <input id="search" type="search" placeholder="Buscar personaje o anime">
  <select id="filter"><option value="all">Todos</option><option value="found">Solo con propuesta</option><option value="missing">Solo sin propuesta</option></select>
  <span class="count" id="count"></span>
</div>
<div class="grid" id="grid">${cards}
</div>
<a class="back" href="OpeningAuction.html">Abrir el juego</a>
</main>
<script>
const cards = [...document.querySelectorAll('.review-card')];
const search = document.getElementById('search');
const filter = document.getElementById('filter');
const count = document.getElementById('count');
function apply() {
  const q = search.value.trim().toLowerCase();
  const mode = filter.value;
  let visible = 0;
  for (const card of cards) {
    const text = (card.dataset.name + ' ' + card.dataset.anime).toLowerCase();
    const found = card.dataset.found === '1';
    const ok = (!q || text.includes(q)) && (mode === 'all' || (mode === 'found' && found) || (mode === 'missing' && !found));
    card.hidden = !ok;
    if (ok) visible += 1;
  }
  count.textContent = visible + ' visibles';
}
search.addEventListener('input', apply);
filter.addEventListener('change', apply);
apply();
</script>
</body>
</html>`;

  await fs.writeFile(REVIEW_FILE, html, "utf8");
  console.log(`Escritas ${rows.length} filas; ${found} con propuesta en ${REVIEW_FILE}`);
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[char]));
}
function escapeAttr(value) {
  return escapeHtml(value);
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
