const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";
const base = "https://myanimelist.net/character.php";
const variants = [
  base,
  `${base}?limit=50`,
  `${base}?limit=50&page=2`,
  `${base}?page=2`,
  `${base}?limit=100`,
];

for (const url of variants) {
  try {
    const response = await fetch(url, { headers: { "User-Agent": UA } });
    const html = await response.text();
    const chars = [...html.matchAll(/href="https:\/\/myanimelist\.net\/character\/(\d+)\/([^"]+)"/g)]
      .map((m) => ({ id: m[1], slug: m[2] }))
      .filter((v, i, a) => a.findIndex((x) => x.id === v.id) === i)
      .slice(0, 3);
    console.log(url, "status", response.status, "len", html.length, "chars", chars);
  } catch (error) {
    console.log(url, "ERROR", error.message);
  }
}
