import fs from "node:fs/promises";

const ENDPOINT = "https://graphql.anilist.co";
const PAGES = 8;
const PER_PAGE = 50;
const QUERY = `
  query ($page: Int) {
    Page(page: $page, perPage: ${PER_PAGE}) {
      characters(sort: FAVOURITES_DESC) {
        id
        name { full }
        favourites
        gender
        image { large }
        media(page: 1, perPage: 1, sort: POPULARITY_DESC) {
          nodes { title { romaji english } format }
        }
      }
    }
  }
`;

async function request(page) {
  for (let attempt = 0; attempt < 5; attempt += 1) {
    try {
      const response = await fetch(ENDPOINT, {
        method: "POST",
        headers: { "Content-Type": "application/json", Accept: "application/json" },
        body: JSON.stringify({ query: QUERY, variables: { page } }),
      });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const payload = await response.json();
      if (payload.errors?.length) throw new Error(payload.errors.map((error) => error.message).join("; "));
      return payload.data.Page.characters;
    } catch (error) {
      if (attempt === 4) throw error;
      await new Promise((resolve) => setTimeout(resolve, 1200 * (attempt + 1)));
    }
  }
  return [];
}

function cleanTitle(titles) {
  const title = titles?.english || titles?.romaji || "";
  return String(title).replace(/\s+/g, " ").trim();
}

async function main() {
  const seen = new Set();
  const characters = [];

  for (let page = 1; page <= PAGES; page += 1) {
    const list = await request(page);
    for (const character of list) {
      if (seen.has(character.id) || characters.length >= 400) continue;
      const name = String(character.name?.full || "").replace(/\s+/g, " ").trim();
      const image = character.image?.large || "";
      const anime = cleanTitle(character.media?.nodes?.[0]?.title);
      if (!name || !image || !anime) continue;
      seen.add(character.id);
      characters.push({
        kind: "character",
        id: character.id,
        name,
        anime,
        image,
        gender: character.gender || "",
        favorites: Number(character.favourites) || 0,
      });
    }
    console.log(`Página ${page}: ${characters.length} personajes`);
  }

  if (characters.length < 400) {
    throw new Error(`Solo se obtuvieron ${characters.length} personajes.`);
  }

  const output = `/* Catálogo generado por scripts/build-characters.mjs. No editar a mano. */\nwindow.CHARACTERS = ${JSON.stringify(characters, null, 2)};\nwindow.CHARACTERS_META = ${JSON.stringify({ count: characters.length, generatedAt: new Date().toISOString() }, null, 2)};\n`;
  await fs.writeFile("characters.js", output, "utf8");
  console.log(`Escritos ${characters.length} personajes en characters.js`);
  console.log(characters.slice(0, 5).map((character) => `${character.name} — ${character.anime}`).join("\n"));
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
