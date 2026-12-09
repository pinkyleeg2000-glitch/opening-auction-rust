import fs from "node:fs/promises";
import vm from "node:vm";

const gameSource = await fs.readFile("characters.js", "utf8");
const gameContext = { window: {} };
vm.runInNewContext(gameSource, gameContext);
const characters = gameContext.window.CHARACTERS;
if (!Array.isArray(characters)) throw new Error("characters.js no contiene CHARACTERS");

const data = JSON.parse(await fs.readFile("personajes-elegidos.json", "utf8"));
const kept = data.kept;
if (!Array.isArray(kept)) throw new Error("personajes-elegidos.json no contiene kept");

function tokens(value) {
  return String(value || "")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .sort();
}

function sameName(a, b) {
  const left = tokens(a);
  const right = tokens(b);
  if (!left.length || !right.length) return false;
  if (left.join(" ") === right.join(" ")) return true;
  if (left.length < 2 || right.length < 2) return false;
  const small = left.length < right.length ? left : right;
  const large = left.length < right.length ? right : left;
  return small.every((token) => large.includes(token));
}

function originalImage(url) {
  return String(url || "").replace("/r/100x156", "");
}

const used = new Set();
const pinkyIds = [];
let matched = 0;
let added = 0;

for (const entry of kept) {
  const candidates = characters.filter((character) => sameName(character.name, entry.name));
  let character = candidates.find((candidate) => !used.has(String(candidate.id))) || null;
  if (character && candidates.length > 1) {
    const byAnime = candidates.find(
      (candidate) =>
        !used.has(String(candidate.id)) &&
        tokens(candidate.anime).some((token) => tokens(entry.anime).includes(token)),
    );
    if (byAnime) character = byAnime;
  }

  const malImage = originalImage(entry.image);
  if (character) {
    matched += 1;
  } else {
    character = {
      kind: "character",
      id: `mal-${entry.id}`,
      name: entry.name,
      anime: entry.anime,
      image: malImage,
      images: [malImage],
      gender: "",
      rank: entry.rank,
      favorites: entry.favorites || 0,
    };
    characters.push(character);
    added += 1;
  }

  const existingImages = Array.isArray(character.images)
    ? character.images
    : character.image
      ? [character.image]
      : [];
  character.images = [malImage, ...existingImages].filter(
    (url, index, list) => url && list.indexOf(url) === index,
  );
  character.image = malImage;
  used.add(String(character.id));
  pinkyIds.push(String(character.id));
}

const output = `/* Catálogo generado. Pinky añadido por scripts/merge-pinky.mjs. */\nwindow.CHARACTERS = ${JSON.stringify(characters, null, 2)};\nwindow.CHARACTERS_META = ${JSON.stringify({ count: characters.length, pinky: pinkyIds.length, generatedAt: new Date().toISOString() }, null, 2)};\n`;
await fs.writeFile("characters.js", output, "utf8");
const pinkyOutput = `window.PINKY_IDS = ${JSON.stringify(pinkyIds, null, 2)};\n`;
await fs.writeFile("pinky.js", pinkyOutput, "utf8");
console.log(`Pinky: ${pinkyIds.length}; coincidencias ${matched}; añadidos ${added}; catálogo ${characters.length}`);
console.log(`Sin género entre los añadidos: ${characters.filter((character) => String(character.id).startsWith("mal-") && !character.gender).length}`);
