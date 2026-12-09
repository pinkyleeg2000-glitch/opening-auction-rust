import fs from "node:fs/promises";
import path from "node:path";

const root = process.cwd();
const read = (file) => fs.readFile(path.join(root, file), "utf8");

let html = await read("index.html");
const css = await read("styles.css");
const scripts = ["openings.js", "characters.js", "pinky.js", "state.js", "app.js"];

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
