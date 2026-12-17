import fs from "node:fs/promises";
import vm from "node:vm";

const source = await fs.readFile("characters.js", "utf8");
const context = { window: {} };
vm.runInNewContext(source, context);
const characters = context.window.CHARACTERS;
const meta = context.window.CHARACTERS_META;

const malPaths = {
  127691: "15/422168.jpg",
  45627: "2/241413.jpg",
  40: "9/310307.jpg",
  27: "2/327920.jpg",
  40882: "10/216895.jpg",
  62: "3/100534.jpg",
  417: "8/406163.jpg",
  88572: "16/551926.jpg",
  71: "10/249647.jpg",
  87275: "15/307255.jpg",
};

const query = `query ($id: Int) { Character(id: $id) { image { large } } }`;
const anilist = {};

for (const id of Object.keys(malPaths)) {
  const response = await fetch("https://graphql.anilist.co", {
    method: "POST",
    headers: { "Content-Type": "application/json", Accept: "application/json" },
    body: JSON.stringify({ query, variables: { id: Number(id) } }),
  });
  if (!response.ok) {
    console.error(`AniList ${id}: HTTP ${response.status}`);
    continue;
  }
  const payload = await response.json();
  const image = payload?.data?.Character?.image?.large;
  if (image) anilist[id] = image;
  else console.error(`AniList ${id}: sin imagen`);
  await new Promise((resolve) => setTimeout(resolve, 350));
}

let updated = 0;
for (const character of characters) {
  const id = String(character.id);
  if (!malPaths[id]) continue;
  const mal = `https://cdn.myanimelist.net/images/characters/${malPaths[id]}`;
  const current = anilist[id];
  character.images = current ? [mal, current] : [mal];
  character.image = mal;
  updated += 1;
}

if (updated !== 10) throw new Error(`Actualizados ${updated}, se esperaban 10`);
const output = `/* Catálogo generado. No editar a mano. */\nwindow.CHARACTERS = ${JSON.stringify(characters, null, 2)};\nwindow.CHARACTERS_META = ${JSON.stringify(meta, null, 2)};\n`;
await fs.writeFile("characters.js", output, "utf8");
console.log(`Top 10 actualizado: MAL primera, AniList segunda. AniList disponibles: ${Object.keys(anilist).length}/10`);
