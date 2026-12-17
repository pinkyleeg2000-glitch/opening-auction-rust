import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (file) => fs.readFile(path.join(root, file), "utf8");

let html = await read("index.html");
const css = await read("styles.css");
let bakedData = JSON.parse(await read("editor-data.json").catch(() => "{}"));
const bakedIsEmpty = (d) => !d || ["stars", "names", "abilities", "pools"].every((k) => !d[k] || Object.keys(d[k]).length === 0);
if (bakedIsEmpty(bakedData)) {
  try {
    const existingHtml = await read("OpeningAuction.html");
    const prevMatch = existingHtml.match(/\/\*BAKED_START\*\/([\s\S]*?)\/\*BAKED_END\*\//);
    if (prevMatch) {
      const prevData = JSON.parse(prevMatch[1]);
      if (!bakedIsEmpty(prevData)) bakedData = prevData;
    }
  } catch { /* sin build previo: se hornea vacio */ }
}
const bakedJson = JSON.stringify(bakedData).replace(/</g, "\\u003c");
html = html.replace(
  '<script src="app.js"></script>',
  '<script>window.BAKED_EDITOR_DATA = /*BAKED_START*/' + bakedJson + '/*BAKED_END*/;</script>' + '<script src="app.js"></script>',
);
const scripts = ["openings.js", "characters.js", "pinky.js", "abilities.js", "state.js", "app.js"];

html = html.replace(
  /<link\s+rel="stylesheet"\s+href="styles\.css"\s*\/?>/,
  `<style>\n${css.replace(/<\/style/gi, "<\\/style")}\n</style>`,
);

for (const file of scripts) {
  const code = await read(file);
  const tag = new RegExp(`<script\\s+src="${file.replace(/\./g, "\\.")}"><\\/script>`);
  if (!tag.test(html)) throw new Error(`No se encontró la etiqueta de ${file} en index.html`);
  html = html.replace(tag, () => `<script>\n${code.replace(/<\/script/gi, "<\\/script")}\n</script>`);
}

if (/<script\s+src=|<link\s+rel="stylesheet"/.test(html)) {
  throw new Error("Quedan referencias externas en el HTML final.");
}

const out = path.join(root, "OpeningAuction.html");
await fs.writeFile(out, html, "utf8");
console.log(`Escrito ${out} (${(Buffer.byteLength(html) / 1024).toFixed(1)} KB)`);
