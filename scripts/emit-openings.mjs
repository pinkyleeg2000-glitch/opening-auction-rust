import fs from "node:fs/promises";
import path from "node:path";

const BASE_FILE = path.resolve("data/openings.base.json");
const DROPS_FILE = path.resolve("data/drops.json");
const OUT_FILE = path.resolve("openings.js");

function basename(url) {
  try {
    return decodeURIComponent(new URL(url).pathname.split("/").pop() || "");
  } catch {
    return "";
  }
}

// "Major S1 T1" ya dice la temporada; "Dandadan T1" necesita la etiqueta.
function displayTitle(title) {
  const text = String(title || "").replace(/\s*\((?:ONA|TV|TV Short)\)(?=\s*(?:T\d+|$))/i, "").trim();
  const finalPart = text.match(/^(.*?)\s+Part\s+(\d+)\s+Final$/i);
  if (finalPart) return `${finalPart[1]} Final Part ${finalPart[2]}`;
  if (!/ T1$/i.test(text)) return text;
  const base = text.replace(/ T1$/i, "").trim();
  const hasSeason = /\b(?:Part\s+\d+|S\d+|Season\s+\d+|\d+(?:st|nd|rd|th)\s+Season|The Final Season|Final Season|The Second Raid|Kanketsu-hen|II|III|IV|V)\b/i.test(base);
  return hasSeason ? base : text;
}

async function main() {
  const base = JSON.parse(await fs.readFile(BASE_FILE, "utf8"));
  let drops = {};
  try {
    drops = JSON.parse(await fs.readFile(DROPS_FILE, "utf8"));
  } catch {
    drops = {};
  }

  const openings = base.slice(0, 400).map((entry) => {
    const key = basename(entry.audio);
    const start = Number(drops[key] ?? entry.start ?? 42);
    return {
      title: displayTitle(entry.title),
      anime: entry.anime,
      season: entry.season,
      year: entry.year,
      video: entry.video,
      cover: entry.cover,
      start: Number.isFinite(start) ? Math.round(start * 10) / 10 : 42,
    };
  });

  const output = `/* Catalogo generado por scripts/emit-openings.mjs. No editar a mano. */\nwindow.OPENINGS = ${JSON.stringify(openings, null, 2)};\nwindow.OPENINGS_META = ${JSON.stringify({ count: openings.length, generatedAt: new Date().toISOString() }, null, 2)};\n`;
  await fs.writeFile(OUT_FILE, output, "utf8");
  const withDrops = openings.filter((opening) => drops[basename(base.find((entry) => entry.video === opening.video)?.audio)] !== undefined).length;
  console.log(`Escritos ${openings.length} openings en ${OUT_FILE}`);
  console.log(`Con drop analizado: ${withDrops}/${openings.length}`);
  for (const opening of openings.slice(0, 8)) {
    console.log(`  ${opening.title} — inicio ${opening.start}s — ${opening.video}`);
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
