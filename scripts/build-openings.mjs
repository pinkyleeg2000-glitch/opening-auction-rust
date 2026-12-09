import fs from "node:fs/promises";
import path from "node:path";

const DATASET_URL = "https://raw.githubusercontent.com/nonlooped/anime-op-ed-dataset/master/songs.json";
const ANIME_LIST_URL = "https://animethemes.moe/anime";
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const TARGET = 400;
const OUT_DIR = path.resolve("data");
const OUT_FILE = path.join(OUT_DIR, "openings.base.json");

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function norm(value) {
  return String(value || "")
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/&/g, " and ")
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
}

async function fetchText(url, { retries = 3, timeout = 30000 } = {}) {
  let lastError;
  for (let attempt = 0; attempt <= retries; attempt += 1) {
    try {
      const response = await fetch(url, {
        headers: { "user-agent": UA, "accept-language": "en-US,en;q=0.9" },
        signal: AbortSignal.timeout(timeout),
      });
      if (!response.ok) throw new Error(`${response.status} ${response.statusText}`);
      return await response.text();
    } catch (error) {
      lastError = error;
      if (attempt < retries) await sleep(500 * (attempt + 1));
    }
  }
  throw lastError;
}

function nextData(html) {
  const match = html.match(/<script id="__NEXT_DATA__" type="application\/json">([\s\S]*?)<\/script>/);
  if (!match) throw new Error("No __NEXT_DATA__ in page");
  return JSON.parse(match[1]).props.pageProps;
}

function seasonLabel(rawTitle) {
  let base = String(rawTitle || "").replace(/\s+/g, " ").trim();
  let suffix = "T1";

  const numbered = base.match(/\s+(?:(\d+)(?:st|nd|rd|th)\s+Season|Season\s+(\d+))\s*$/i);
  if (numbered) {
    suffix = `T${numbered[1] || numbered[2]}`;
    base = base.slice(0, numbered.index).trim();
  } else if (/\bThe Final Season\b/i.test(base)) {
    suffix = "Final";
    base = base.replace(/\s*:?\s*The Final Season\b/i, "").trim();
  } else if (/\bFinal Season\b/i.test(base)) {
    suffix = "Final";
    base = base.replace(/\s*:?\s*Final Season\b/i, "").trim();
  }

  return { base, suffix, label: `${base} ${suffix}`.replace(/\s+/g, " ").trim() };
}

function chooseTheme(themes, wantedSequence) {
  const ops = (themes || []).filter((theme) => theme.type === "OP");
  if (!ops.length) return null;
  return ops.find((theme) => Number(theme.sequence) === wantedSequence) || ops[0];
}

function videoScore(video) {
  const resolution = Number(video.resolution) || 0;
  let score = resolution === 720 ? 300 : resolution === 1080 ? 200 : 50;
  if (video.nc === false) score += 60;
  if (video.source === "WEB") score += 20;
  if (video.overlap === "NONE") score += 10;
  if (/v\d+/i.test(video.basename || "")) score -= 15;
  return score;
}

function pickVideo(theme) {
  const videos = [];
  for (const entry of theme.entries || []) {
    for (const video of entry.videos?.nodes || []) {
      if (video.basename) videos.push(video);
    }
  }
  videos.sort((a, b) => videoScore(b) - videoScore(a));
  return videos[0] || null;
}

function pickCover(anime) {
  const images = anime.images?.nodes || [];
  const large = images.find((image) => image.facet === "LARGE_COVER");
  return (large || images[0] || {}).link || null;
}

function wantedSequence(item) {
  const text = `${item.type_number || ""} ${item.theme_number || ""}`;
  const match = text.match(/\d+/);
  return match ? Number(match[0]) : 1;
}

async function main() {
  console.log("Descargando dataset de popularidad...");
  const songs = await (await fetch(DATASET_URL, { headers: { "user-agent": UA } })).json();

  const unique = new Map();
  for (const song of songs) {
    if (song.type !== "opening" || !song.anime) continue;
    const key = norm(song.anime);
    const current = unique.get(key);
    if (!current || Number(song.view_count || 0) > Number(current.view_count || 0)) {
      unique.set(key, song);
    }
  }
  const ranked = [...unique.values()].sort(
    (a, b) => Number(b.view_count || 0) - Number(a.view_count || 0),
  );
  console.log(`Openings únicos en el dataset: ${ranked.length}`);

  console.log("Descargando índice de AnimeThemes...");
  const listHtml = await fetchText(ANIME_LIST_URL);
  const list = nextData(listHtml).animeConnection.nodes;
  console.log(`Animes en AnimeThemes: ${list.length}`);

  const byTitle = new Map(list.map((anime) => [norm(anime.title.romaji), anime]));
  const candidates = [];
  for (const song of ranked) {
    const anime = byTitle.get(norm(song.anime));
    if (anime) candidates.push({ song, anime });
  }
  console.log(`Coincidencias exactas de título: ${candidates.length}`);

  const allowedFormats = new Set(["TV", "TV Short", "ONA"]);
  const entries = [];
  const seenVideos = new Set();
  const batchSize = 12;

  for (let start = 0; start < candidates.length && entries.length < TARGET; start += batchSize) {
    const batch = candidates.slice(start, start + batchSize);
    const pages = await Promise.all(
      batch.map(async ({ song, anime }) => {
        try {
          const html = await fetchText(`https://animethemes.moe/anime/${anime.slug}`);
          return { song, anime, page: nextData(html).anime };
        } catch (error) {
          return { song, anime, error: error.message };
        }
      }),
    );

    for (const { song, anime, page, error } of pages) {
      if (entries.length >= TARGET) break;
      if (error || !page) continue;
      if (!allowedFormats.has(page.formatLocalized)) continue;

      const theme = chooseTheme(page.themes, wantedSequence(song));
      if (!theme) continue;
      const video = pickVideo(theme);
      if (!video || seenVideos.has(video.basename)) continue;

      const title = seasonLabel(page.title.romaji || anime.title.romaji);
      const audio = video.audio?.basename || null;
      const cover = pickCover(page);
      entries.push({
        title: title.label,
        base: title.base,
        season: title.suffix,
        anime: page.title.romaji || anime.title.romaji,
        year: page.year || null,
        format: page.formatLocalized,
        slug: page.slug,
        views: Number(song.view_count || 0),
        video: `https://v.animethemes.moe/${video.basename}`,
        cover,
        audio: audio ? `https://a.animethemes.moe/${audio}` : null,
        start: 42,
      });
      seenVideos.add(video.basename);
    }

    console.log(`  ${entries.length}/${TARGET} openings · ${Math.min(start + batchSize, candidates.length)} candidatos revisados`);
    if (entries.length < TARGET && start + batchSize < candidates.length) await sleep(120);
  }

  await fs.mkdir(OUT_DIR, { recursive: true });
  await fs.writeFile(OUT_FILE, JSON.stringify(entries, null, 2), "utf8");

  console.log(`\nGuardados ${entries.length} openings en ${OUT_FILE}`);
  console.log("Muestra:");
  for (const entry of entries.slice(0, 12)) {
    console.log(`  ${entry.title} — ${entry.format} — ${entry.video}`);
  }
  if (entries.length < TARGET) {
    console.warn(`AVISO: solo ${entries.length} openings; faltan ${TARGET - entries.length}.`);
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
