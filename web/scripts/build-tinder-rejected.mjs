import fs from "node:fs/promises";
import vm from "node:vm";

const html = await fs.readFile("tinder.html", "utf8");
const friend = JSON.parse(await fs.readFile("personajes-elegidos.json", "utf8"));
const keptIds = new Set(friend.kept.map((character) => String(character.id)));

const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)];
const dataMatch = scripts.find((match) => match[1].includes("NAME_ALIASES") && match[1].includes("window.MAL_TOP"));
if (!dataMatch) throw new Error("No encontré el script de datos inline en tinder.html");

const context = { window: {} };
vm.runInNewContext(dataMatch[1], context);
const all = context.window.MAL_TOP;
if (!Array.isArray(all) || !all.length) throw new Error("No hay window.MAL_TOP en tinder.html");

const rejected = all.filter((character) => !keptIds.has(String(character.id)));
const dataScript = `<script>window.MAL_TOP = ${JSON.stringify(rejected).replace(/</g, "\\u003c")};</script>`;
let output = html.slice(0, dataMatch.index) + dataScript + html.slice(dataMatch.index + dataMatch[0].length);
output = output
  .replaceAll("openingAuctionTinderV1", "openingAuctionRejectedTinderV1")
  .replaceAll("openingAuctionKeptV1", "openingAuctionRejectedKeptV1")
  .replace(/Tinder de personajes/gi, "Tinder de rechazados")
  .replace("Top 2000 personajes de MyAnimeList con anime.", `Rechazados de Pinky: ${rejected.length} personajes de MyAnimeList con anime.`)
  .replaceAll("personajes-elegidos.json", "personajes-rechazados-elegidos.json");

await fs.writeFile("tinder-rechazados.html", output, "utf8");
console.log(`tinder-rechazados.html: ${rejected.length} rechazados de ${all.length} (Pinky ${keptIds.size})`);
