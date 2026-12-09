const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";

async function get(url) {
  const response = await fetch(url, { headers: { "User-Agent": UA } });
  if (!response.ok) throw new Error(`${response.status} ${url}`);
  return response.text();
}

for (const [name, animeWanted] of [["Aina Yoshiwara", "Grand Blue"], ["Yunyun", "Kono Subarashii"]]) {
  const search = await get(`https://myanimelist.net/character.php?q=${encodeURIComponent(name)}`);
  const link = search.match(/href="(https:\/\/myanimelist\.net\/character\/(\d+)\/[^"]+)"/);
  if (!link) {
    console.log(name, "NO LINK");
    continue;
  }
  const page = await get(link[1]);
  const image = page.match(/https:\/\/cdn\.myanimelist\.net\/images\/characters\/[^"'\s<>]+/);
  const anime = page.match(/href="https:\/\/myanimelist\.net\/anime\/\d+\/[^"]+"[^>]*>([^<]+)<\/a>/);
  console.log(JSON.stringify({
    query: name,
    wanted: animeWanted,
    id: Number(link[2]),
    url: link[1],
    image: image?.[0] || "",
    anime: anime?.[1] || "",
  }));
}
