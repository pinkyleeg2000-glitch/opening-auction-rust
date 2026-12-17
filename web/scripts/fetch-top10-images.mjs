import fs from "node:fs/promises";

const targets = [
  { id: 127691, tags: ["gojo_satoru"] },
  { id: 45627, tags: ["levi_ackerman", "levi_(shingeki_no_kyojin)"] },
  { id: 40, tags: ["monkey_d._luffy", "luffy_monkey"] },
  { id: 27, tags: ["killua_zoldyck"] },
  { id: 40882, tags: ["eren_yeager"] },
  { id: 62, tags: ["roronoa_zoro", "zoro_roronoa"] },
  { id: 417, tags: ["lelouch_lamperouge", "lelouch_vi_britannia"] },
  { id: 88572, tags: ["emilia_(re:zero)", "emilia_(re:zero_kara_hajimeru_isekai_seikatsu)"] },
  { id: 71, tags: ["l_(death_note)", "lawliet_l"] },
  { id: 87275, tags: ["kaneki_ken"] },
];

const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124 Safari/537.36";
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const result = {};

async function query(tag) {
  const url = `https://safebooru.org/index.php?page=dapi&s=post&q=index&tags=${encodeURIComponent(tag)}+rating:general&json=1&limit=40`;
  const response = await fetch(url, { headers: { "User-Agent": UA } });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const payload = await response.json();
  return Array.isArray(payload) ? payload : payload.posts || [];
}

for (const target of targets) {
  const found = [];
  const seen = new Set();
  for (const tag of target.tags) {
    try {
      const posts = await query(tag);
      for (const post of posts) {
        if (found.length >= 5) break;
        const width = Number(post.width) || 0;
        const height = Number(post.height) || 0;
        if (!width || height <= width) continue;
        const url = post.sample_url || post.file_url || post.preview_url;
        if (!url || seen.has(url)) continue;
        seen.add(url);
        found.push(url);
      }
    } catch (error) {
      console.warn(`  ${target.id} ${tag}: ${error.message}`);
    }
    await sleep(400);
    if (found.length >= 5) break;
  }
  result[target.id] = found;
  console.log(`${target.id}: ${found.length} imágenes`);
}

await fs.mkdir("data", { recursive: true });
await fs.writeFile("data/top10-images.json", JSON.stringify(result, null, 2), "utf8");
console.log("Escrito data/top10-images.json");
