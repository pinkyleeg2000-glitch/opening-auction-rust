import fs from "node:fs/promises";
import vm from "node:vm";

const htmlPath = "tinder.html";
const dataPath = "mal-top.js";

const html = await fs.readFile(htmlPath, "utf8");
const source = await fs.readFile(dataPath, "utf8");
const context = { window: {} };
vm.runInNewContext(source, context);
const top = context.window.MAL_TOP;
if (!Array.isArray(top) || !top.length) throw new Error("mal-top.js no contiene window.MAL_TOP");

const extras = [
  {
    rank: 1960,
    id: 148495,
    name: "Aina Yoshiwara",
    anime: "Grand Blue",
    image: "https://cdn.myanimelist.net/images/characters/12/640981.jpg",
    favorites: 0,
  },
  {
    rank: 1961,
    id: 124753,
    name: "Yunyun",
    anime: "KonoSuba",
    image: "https://cdn.myanimelist.net/images/characters/3/594265.jpg",
    favorites: 0,
  },
];

const dataScript = `<script>
(function () {
  const NAME_ALIASES = {
    "Dustiness, Lalatina Ford": "Darkness",
    "Lalatina Ford Dustiness": "Darkness",
    "Satoshi": "Ash Ketchum"
  };
  const ANIME_ALIASES = [
    [/^Kiseijuu/i, "Parasyte"],
    [/^Shingeki no Kyojin/i, "Attack on Titan"],
    [/^Sousou no Frieren/i, "Frieren"],
    [/^Yuusha$/i, "Frieren"],
    [/Ore dake Level Up na Ken/i, "Solo Leveling"],
    [/^Echo$/i, "Solo Leveling"],
    [/^Kono ?Suba/i, "KonoSuba"],
    [/^Re:Zero/i, "Re:Zero"],
    [/^Boku no Hero Academia/i, "My Hero Academia"],
    [/^Kimetsu no Yaiba/i, "Demon Slayer"],
    [/^Jujutsu Kaisen/i, "Jujutsu Kaisen"],
    [/^One Piece/i, "One Piece"],
    [/^Naruto/i, "Naruto"],
    [/^Bleach/i, "Bleach"],
    [/^Fairy Tail/i, "Fairy Tail"],
    [/^Grand Blue/i, "Grand Blue"],
    [/^Sword Art Online/i, "Sword Art Online"]
  ];

  function popularName(raw) {
    const original = String(raw || "").trim();
    if (NAME_ALIASES[original]) return NAME_ALIASES[original];
    if (original.includes(",")) {
      const [surname, given] = original.split(",", 2).map((part) => part.trim());
      const formatted = [given, surname].filter(Boolean).join(" ");
      return NAME_ALIASES[formatted] || formatted || original;
    }
    return original;
  }

  function cleanAnime(raw) {
    const original = String(raw || "").trim();
    for (const [pattern, value] of ANIME_ALIASES) {
      if (pattern.test(original)) return value;
    }
    return original
      .replace(/\\s+(?:Season|Part|Final Season|The Final Season)\\s*\\d*/gi, "")
      .replace(/\\s+\\d+(?:st|nd|rd|th)\\s+Season/gi, "")
      .replace(/\\s*:\\s*.*(?:Movie|OVA|ONA|Special|Recap|PV|Picture Drama|Manner Movie|Announcement|Mini|Shorts|Pilot|Trailer).*$/i, "")
      .trim() || original;
  }

  const extras = ${JSON.stringify(extras)};
  window.MAL_TOP = ${JSON.stringify(top)}.concat(extras).map((character) => ({
    ...character,
    name: popularName(character.name),
    anime: cleanAnime(character.anime)
  }));
})();
</script>`;

if (!html.includes('<script src="mal-top.js"></script>')) {
  throw new Error("tinder.html ya no tiene el script externo mal-top.js");
}
const output = html
  .replace('<script src="mal-top.js"></script>', dataScript)
  .replace("No se pudo cargar mal-top.js", "No se pudo cargar el catálogo.");
await fs.writeFile(htmlPath, output, "utf8");
console.log(`tinder.html standalone escrito: ${top.length + extras.length} personajes, ${Buffer.byteLength(output)} bytes`);
console.log("Ejemplos:", output.includes('"Darkness"') ? "Darkness OK" : "Darkness MISSING", output.includes('"Ash Ketchum"') ? "Ash OK" : "Ash MISSING");
