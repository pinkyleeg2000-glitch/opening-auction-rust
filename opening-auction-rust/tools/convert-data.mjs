// Convierte los datos del juego JS actual (solo lectura) a JSON para el port en Rust.
// Uso: node tools/convert-data.mjs  (desde la carpeta opening-auction-rust)
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const toolsDir = dirname(fileURLToPath(import.meta.url)); // .../opening-auction-rust/tools
const rustRoot = join(toolsDir, "..");
const jsRoot = join(rustRoot, "..", "web"); // raíz del proyecto JS actual

function loadWindowJs(file) {
  const ctx = { window: {} };
  vm.createContext(ctx);
  vm.runInContext(readFileSync(join(jsRoot, file), "utf8"), ctx, { filename: file });
  return ctx.window;
}

const charactersWin = loadWindowJs("characters.js");
const abilitiesWin = loadWindowJs("abilities.js");
const editorData = JSON.parse(readFileSync(join(jsRoot, "editor-data.json"), "utf8"));

const writeJson = (name, value) => {
  writeFileSync(join(rustRoot, "data", name), JSON.stringify(value, null, 1) + "\n", "utf8");
  console.log(name, Array.isArray(value) ? value.length : Object.keys(value).length);
};

const abilities = abilitiesWin.ABILITIES || {};
try {
  const previous = JSON.parse(readFileSync(join(rustRoot, "data", "abilities.json"), "utf8"));
  for (const [id, entry] of Object.entries(abilities)) {
    if (entry && typeof entry === "object" && previous[id] && previous[id].limit) entry.limit = previous[id].limit;
  }
} catch {}

writeJson("characters.json", charactersWin.CHARACTERS || []);
writeJson("abilities.json", abilities);
writeJson("effect_info.json", abilitiesWin.EFFECT_INFO || {});
writeJson("keyword_defaults.json", abilitiesWin.KEYWORD_DEFAULTS || {});
writeJson("baked_stars.json", editorData.stars || {});
writeJson("baked_names.json", editorData.names || {});
writeJson("baked_abilities.json", editorData.abilities || {});
console.log("convert-data OK");
