import fs from "node:fs/promises";
import vm from "node:vm";

const charactersSource = await fs.readFile("characters.js", "utf8");
const context = { window: {} };
vm.runInNewContext(charactersSource, context);
const characters = context.window.CHARACTERS;
const images = JSON.parse(await fs.readFile("data/top10-images.json", "utf8"));
const byId = new Map(characters.map((character) => [String(character.id), character]));
let applied = 0;

for (const [id, urls] of Object.entries(images)) {
  const character = byId.get(String(id));
  if (!character || !Array.isArray(urls) || !urls.length) continue;
  character.images = urls.slice(0, 5);
  character.image = character.images[0];
  applied += 1;
}

const output = `/* Catálogo generado por scripts/build-characters.mjs. No editar a mano. */\nwindow.CHARACTERS = ${JSON.stringify(characters, null, 2)};\nwindow.CHARACTERS_META = ${JSON.stringify({ count: characters.length, generatedAt: new Date().toISOString() }, null, 2)};\n`;
await fs.writeFile("characters.js", output, "utf8");
console.log(`Aplicadas 5 imágenes a ${applied} personajes. characters.js actualizado.`);
