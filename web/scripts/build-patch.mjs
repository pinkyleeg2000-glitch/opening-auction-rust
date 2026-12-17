// Builds OpeningAuction-parche.html: a copy of OpeningAuction.html with the
// user's exported data embedded as first-run defaults (seeds localStorage
// keys only when absent). Source build is left untouched.
// Usage: node scripts/build-patch.mjs   (expects mis-datos.json in project root)
import { readFileSync, writeFileSync, existsSync } from "node:fs";

const dataPath = "mis-datos.json";
if (!existsSync(dataPath)) {
  console.error(`Missing ${dataPath}: export your data in the game (Exportar datos) and save it as ${dataPath} in the project root.`);
  process.exit(1);
}
const data = JSON.parse(readFileSync(dataPath, "utf8"));
const FIELD_TO_KEY = {
  excluded: "openingAuctionExcludedV1",
  pools: "openingAuctionPoolsV1",
  imageChoices: "openingAuctionImageChoicesV1",
  customStars: "openingAuctionCustomStarsV1",
  customAbilities: "openingAuctionCustomAbilitiesV1",
  customNames: "openingAuctionCustomNamesV1",
};
const embedded = {};
for (const [field, key] of Object.entries(FIELD_TO_KEY)) {
  if (Object.prototype.hasOwnProperty.call(data, field)) embedded[key] = JSON.stringify(data[field]);
}
if (!Object.keys(embedded).length) {
  console.error("mis-datos.json has none of the expected fields; nothing to embed.");
  process.exit(1);
}
const seed = `<script>try{var EMBEDDED=${JSON.stringify(embedded)};for(var k in EMBEDDED){if(window.localStorage.getItem(k)===null)window.localStorage.setItem(k,EMBEDDED[k]);}}catch(e){}</script>`;
const html = readFileSync("OpeningAuction.html", "utf8");
const at = html.indexOf("<script>");
if (at < 0) { console.error("No <script> anchor found in OpeningAuction.html"); process.exit(1); }
const out = html.slice(0, at) + seed + html.slice(at);
writeFileSync("OpeningAuction-parche.html", out);
const check = readFileSync("OpeningAuction-parche.html", "utf8");
const count = check.split("EMBEDDED=").length - 1;
console.log(`Escrito OpeningAuction-parche.html (${(out.length / 1024).toFixed(1)} KB), EMBEDDED count=${count}, keys=${Object.keys(embedded).join(",")}`);
if (count !== 1) process.exit(1);
