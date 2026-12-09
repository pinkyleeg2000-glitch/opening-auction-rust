const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";
const html = await fetch("https://myanimelist.net/character.php", { headers: { "User-Agent": UA } }).then((r) => r.text());
const start = html.indexOf("Lelouch_Lamperouge");
const blockStart = html.lastIndexOf("<tr", start);
const blockEnd = html.indexOf("</tr>", start);
const block = html.slice(blockStart, blockEnd + 5);
console.log(block.slice(0, 7000));
