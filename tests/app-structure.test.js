// Structural checks: the single-file build must contain the UI the app.js expects.
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const root = path.join(__dirname, "..");
const read = (name) => fs.readFileSync(path.join(root, name), "utf8");

test("index.html tiene los controles de la tanda guardada/reanudable", () => {
  const html = read("index.html");
  for (const id of ["btn-continue", "gallery-search", "gallery-sort", "config-era"]) {
    assert.ok(html.includes(`id="${id}"`), `falta #${id} en index.html`);
  }
  const otros = html.match(/value="other"/g) || [];
  assert.ok(otros.length >= 2, "el género Otros debe existir en setup y en galería");
});

test("app.js no referencia el DOM muerto character-options", () => {
  assert.ok(!read("app.js").includes("character-options"));
});

test("OpeningAuction.html es el archivo único con la interfaz nueva", () => {
  const single = read("OpeningAuction.html");
  assert.ok(single.includes("Continuar partida"));
  assert.ok(single.includes("Clásicos hasta 2009"));
  assert.ok(single.includes("gallery-pull-name"));
});
