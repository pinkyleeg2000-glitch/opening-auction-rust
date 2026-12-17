import fs from "node:fs/promises";

const BASE = "https://myanimelist.net/character.php";
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";
const OFFSETS = Array.from({ length: 40 }, (_, index) => index * 50);
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function text(value) {
  return String(value || "")
    .replace(/<[^>]+>/g, "")
    .replace(/&amp;/g, "&")
    .replace(/&#039;/g, "'")
    .replace(/&quot;/g, '"')
    .replace(/\s+/g, " ")
    .trim();
}

async function fetchPage(offset) {
  const url = offset === 0 ? BASE : `${BASE}?limit=${offset}`;
  for (let attempt = 0; attempt < 4; attempt += 1) {
    try {
      const response = await fetch(url, { headers: { "User-Agent": UA } });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return await response.text();
    } catch (error) {
      if (attempt === 3) throw error;
      await sleep(1200 * (attempt + 1));
    }
  }
  return "";
}

function parseRows(html) {
  const blocks = html.split('<tr class="ranking-list"').slice(1);
  const rows = [];
  for (const block of blocks) {
    const rank = block.match(/pepole-rank-text[^>]*>(\d+)</)?.[1];
    const id = block.match(/\/character\/(\d+)\//)?.[1];
    const name = text(block.match(/class="fs14 fw-b">([^<]+)</)?.[1]);
    const animeBlock = block.match(/<td class="animeography">([\s\S]*?)<\/td>/)?.[1] || "";
    const anime = text(animeBlock.match(/<a href="https:\/\/myanimelist\.net\/anime\/[^"]+">([^<]+)<\/a>/)?.[1]);
    const favorites = block.match(/<td class="favorites">\s*([\d,]+)/)?.[1];
    const srcset = block.match(/data-srcset="([^"]+)"/)?.[1] || "";
    const image = (srcset.match(/https:\/\/cdn\.myanimelist\.net\/r\/100x156\/[^"\s,]+/) || [])[0]
      || (block.match(/data-src="([^"]+)"/)?.[1] || "").replace("/r/50x78/", "/r/100x156/");
    if (!rank || !id || !name || !anime || !image) continue;
    rows.push({
      rank: Number(rank),
      id: Number(id),
      name,
      anime,
      image,
      favorites: Number(String(favorites || "").replace(/,/g, "")) || 0,
    });
  }
  return rows;
}

const byId = new Map();
for (let i = 0; i < OFFSETS.length; i += 1) {
  const offset = OFFSETS[i];
  const html = await fetchPage(offset);
  const rows = parseRows(html);
  for (const row of rows) byId.set(row.id, row);
  console.log(`offset ${offset}: ${rows.length} filas (${byId.size} únicos)`);
  await sleep(700);
}

const characters = [...byId.values()].sort((a, b) => a.rank - b.rank);
await fs.mkdir("data", { recursive: true });
await fs.writeFile("data/mal-top.json", JSON.stringify(characters, null, 2), "utf8");
const output = `/* Catálogo generado por scripts/build-mal-top.mjs. No editar a mano. */\nwindow.MAL_TOP = ${JSON.stringify(characters, null, 2)};\nwindow.MAL_TOP_META = ${JSON.stringify({ count: characters.length, generatedAt: new Date().toISOString() }, null, 2)};\n`;
await fs.writeFile("mal-top.js", output, "utf8");
console.log(`Escritos ${characters.length} personajes con anime en mal-top.js`);
console.log(characters.slice(0, 5).map((item) => `#${item.rank} ${item.name} — ${item.anime}`).join("\n"));
