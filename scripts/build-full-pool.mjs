import fs from "node:fs/promises";
import vm from "node:vm";

const RESCUED_FILE =
  process.env.RESCUED_FILE || "data/personajes-rechazados-elegidos.json";
const EXTRAS_FILE = "data/full-pool-extras.json";
const CACHE_FILE = "data/anilist-full-pool.json";
const QUERY = `
  query ($search: String) {
    Page(page: 1, perPage: 25) {
      characters(search: $search) {
        id
        name { full alternative }
        gender
        favourites
        image { large }
        media(page: 1, perPage: 10, sort: POPULARITY_DESC) {
          nodes {
            title { romaji english }
            synonyms
            format
          }
        }
      }
    }
  }
`;

// Alias map applied after merging. Keep exact-match keys; add variants here.
const CHARACTER_ALIASES = {
  "Kazuto Kirigaya": "Kirito",
  "Kojirou": "James",
};
const ANIME_ALIASES = {
  "Kagejitsu!": "The Eminence in Shadow",
  "Ao no Hako": "Blue Box",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru": "Oregairu",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru.": "Oregairu",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru. OVA": "Oregairu",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru. Zoku OVA": "Oregairu",
  "My Teen Romantic Comedy SNAFU": "Oregairu",
  "My Teen Romantic Comedy SNAFU TOO!": "Oregairu",
  "My Teen Romantic Comedy SNAFU Climax!": "Oregairu",
  "My Teen Romantic Comedy SNAFU OVA": "Oregairu",
  "My Teen Romantic Comedy SNAFU TOO! OVA": "Oregairu",
  "My Hero Academia Season 2": "My Hero Academia",
  "My Hero Academia Season 3": "My Hero Academia",
  "Attack on Titan Final Season": "Attack on Titan",
  "Attack on Titan Season 2": "Attack on Titan",
  "Attack on Titan Season 3": "Attack on Titan",
  "Demon Slayer -Kimetsu no Yaiba- The Movie: Mugen Train": "Demon Slayer: Kimetsu no Yaiba",
  "Demon Slayer: Kimetsu no Yaiba Swordsmith Village Arc": "Demon Slayer: Kimetsu no Yaiba",
  "JUJUTSU KAISEN Season 2": "JUJUTSU KAISEN",
  "JUJUTSU KAISEN Season 3: The Culling Game Part 1": "JUJUTSU KAISEN",
  "HAIKYU!! TO THE TOP": "HAIKYU!!",
  "HAIKYU!! 2nd Season": "HAIKYU!!",
  "HAIKYU!! 3rd Season": "HAIKYU!!",
  "Haikyuu!!: Bakemono-tachi no Iku Tokoro": "HAIKYU!!",
  "Re:ZERO -Starting Life in Another World- Season 2": "Re:ZERO -Starting Life in Another World-",
  "OSHI NO KO Season 2": "OSHI NO KO",
  "Assassination Classroom Second Season": "Assassination Classroom",
  "The Seven Deadly Sins: Revival of the Commandments": "The Seven Deadly Sins",
  "That Time I Got Reincarnated as a Slime Season 3": "That Time I Got Reincarnated as a Slime",
  "Sword Art Online II": "Sword Art Online",
  "Sword Art Online: Alicization": "Sword Art Online",
  "JoJo's Bizarre Adventure (TV)": "JoJo's Bizarre Adventure",
  "JoJo's Bizarre Adventure: Golden Wind": "JoJo's Bizarre Adventure",
  "JoJo's Bizarre Adventure: Part 7–Steel Ball Run": "JoJo's Bizarre Adventure",
  "Dragon Ball Z: Broly - The Legendary Super Saiyan": "Dragon Ball Z",
  "Dragon Ball Z: Battle of Gods": "Dragon Ball Z",
  "Pokémon the Series: XY": "Pokémon",
  "InuYasha the Movie 3: Swords of an Honorable Ruler": "InuYasha",
  "Danganronpa 3: The End of Hope’s Peak High School - Future Arc": "Danganronpa 3: The End of Hope’s Peak High School",
  "Danganronpa 3: The End of Hope’s Peak High School - Despair Arc": "Danganronpa 3: The End of Hope’s Peak High School",
  "Spy x Family: Family Portrait": "SPY x FAMILY",
  "Made in Abyss: Mezameru Shinpi": "Made in Abyss",
  "Kizumonogatari Part 1: Tekketsu": "Kizumonogatari",
  "Evangelion: 3.0 You Can (Not) Redo": "Neon Genesis Evangelion",
  "Initial D 4th Stage": "Initial D",
  "Natsume's Book of Friends Season 1": "Natsume's Book of Friends",
  "Fruits Basket (2019)": "Fruits Basket",
  "Hunter x Hunter (2011)": "Hunter x Hunter",
  "Little Witch Academia (TV)": "Little Witch Academia",
  "Ranma1/2 (2024)": "Ranma ½",
  "Yu Yu Hakusho: Ghostfiles": "Yu Yu Hakusho",
  "Seraph of the End: Vampire Reign": "Seraph of the End",
  "Baki the Grappler": "Baki",
  "Hellsing Ultimate": "Hellsing",
  "Fate/stay night: Unlimited Blade Works": "Fate/stay night",
  "Parasyte -the maxim-": "Parasyte",
  "Hajime no Ippo: The Fighting!": "Hajime no Ippo",
  "GTO: Great Teacher Onizuka": "Great Teacher Onizuka",
  "Sword Oratoria: Is it Wrong to Try to Pick Up Girls in a Dungeon? On the Side": "Is It Wrong to Try to Pick Up Girls in a Dungeon?",
  "The Last: Naruto the Movie": "Naruto",
  "Kyoto Animation: Megane-hen": "Beyond the Boundary",
  "Death Billiards": "Death Parade",
  "Letter Bee: Light and Blue Night Fantasy": "Letter Bee",
  "Pingu in the City": "Pingu",
  "NieR:Automata Ver1.1a": "NieR:Automata",
};
// Search names only; the displayed name is never replaced by these.
const SEARCH_ALIASES = {
  "Obito Uchiha": "Tobi",
  "Ken Ryuuguuji": "Ken Ryuuguji",
  "Gokuu Black": "Goku Black",
  "Kokushibou": "Kokushibo",
  "Takopii": "Takopi",
  "Hanako-kun": "Hanako",
  "Mirio Toogata": "Mirio Togata",
  "Pack": "Puck",
  "Thorfinn": "Thorfinn Karlsefni",
  "Bond Forger": "Bond",
  "Garp Monkey D.": "Garp",
};
const MATCH_ANIME_ALIASES = {
  "Kagejitsu!": "The Eminence in Shadow",
  "Ao no Hako": "Blue Box",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru": "My Teen Romantic Comedy SNAFU",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru.": "My Teen Romantic Comedy SNAFU",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru. OVA": "My Teen Romantic Comedy SNAFU",
  "Yahari Ore no Seishun Love Comedy wa Machigatteiru. Zoku OVA": "My Teen Romantic Comedy SNAFU",
};

const STOP_WORDS = new Set([
  "the", "a", "an", "and", "of", "to", "in", "on", "no", "wa", "ga", "ni", "wo",
  "o", "part", "season", "movie", "ova", "tv", "special", "specials", "ii", "iii",
]);

function tokens(value) {
  return String(value || "")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean);
}

function nameKey(value) {
  return tokens(value).sort().join(" ");
}

function sameName(a, b) {
  const left = tokens(a).sort();
  const right = tokens(b).sort();
  if (!left.length || !right.length) return false;
  if (left.join(" ") === right.join(" ")) return true;
  if (left.length < 2 || right.length < 2) return false;
  const small = left.length < right.length ? left : right;
  const large = left.length < right.length ? right : left;
  return small.every((token) => large.includes(token));
}

function titleOverlap(a, b) {
  const left = new Set(tokens(a).filter((token) => !STOP_WORDS.has(token)));
  const right = new Set(tokens(b).filter((token) => !STOP_WORDS.has(token)));
  let overlap = 0;
  for (const token of left) if (right.has(token)) overlap += 1;
  return overlap;
}

function originalImage(url) {
  return String(url || "").replace(/cdn\.myanimelist\.net\/r\/\d+x\d+\//, "cdn.myanimelist.net/");
}

function aliasName(name) {
  return CHARACTER_ALIASES[String(name || "").trim()] || name;
}

function normalizeAnimeTitle(anime) {
  const raw = String(anime || "").trim();
  if (ANIME_ALIASES[raw]) return ANIME_ALIASES[raw];
  let value = raw;
  value = value.replace(/\s*\((?:TV|\d{4})\)\s*$/i, "");
  value = value.replace(/\s+(?:Season|Part|Cour)\s+\d+.*$/i, "");
  value = value.replace(/\s+\d+(?:st|nd|rd|th)\s+Season.*$/i, "");
  value = value.replace(/\s+(?:The\s+)?Final\s+Season.*$/i, "");
  value = value.replace(/\s+(?:Second|Third|Fourth|Fifth)\s+Season.*$/i, "");
  value = value.replace(/\s+(?:OVA|ONA|Movie|Special|Specials|Recap|TV)\s*$/i, "");
  return value.trim() || raw;
}

function aliasAnime(anime) {
  return normalizeAnimeTitle(anime);
}

function searchName(name) {
  return SEARCH_ALIASES[String(name || "").trim()] || name;
}

function matchAnime(anime) {
  return MATCH_ANIME_ALIASES[String(anime || "").trim()] || anime;
}

function normalizeForCache(value) {
  return String(value || "").trim();
}

function candidateNames(candidate) {
  return [candidate?.name?.full, ...(candidate?.name?.alternative || [])].filter(Boolean);
}

function nameStrength(query, candidate) {
  const wanted = tokens(query).sort();
  if (!wanted.length) return 0;
  let best = 0;
  for (const variant of candidateNames(candidate)) {
    const value = tokens(variant).sort();
    if (!value.length) continue;
    if (wanted.join(" ") === value.join(" ")) {
      best = Math.max(best, 2);
      continue;
    }
    const small = wanted.length < value.length ? wanted : value;
    const large = wanted.length < value.length ? value : wanted;
    if (small.every((token) => large.includes(token))) best = Math.max(best, 1);
  }
  return best;
}

function mediaChoice(candidate, anime) {
  const wanted = matchAnime(anime);
  const nodes = Array.isArray(candidate?.media?.nodes) ? candidate.media.nodes : [];
  let best = null;
  let bestScore = 0;
  for (const node of nodes) {
    const titles = [node.title?.romaji, node.title?.english, ...(node.synonyms || [])].filter(Boolean);
    let score = 0;
    for (const title of titles) score = Math.max(score, titleOverlap(wanted, title));
    if (score > bestScore) {
      bestScore = score;
      best = node;
    }
  }
  const fallback = nodes[0] || null;
  const node = best || fallback;
  return {
    title: node?.title?.english || node?.title?.romaji || "",
    score: bestScore,
    node,
  };
}

function pickCandidate(name, anime, cacheEntry) {
  const candidates = Array.isArray(cacheEntry?.candidates) ? cacheEntry.candidates : [];
  const scored = candidates
    .map((candidate) => ({
      candidate,
      media: mediaChoice(candidate, anime),
      strength: nameStrength(name, candidate),
    }))
    .filter((item) => item.strength > 0 && item.media.score > 0)
    .sort(
      (a, b) =>
        b.media.score - a.media.score ||
        b.strength - a.strength ||
        (b.candidate.favourites || 0) - (a.candidate.favourites || 0),
    );
  return scored[0] || null;
}

async function loadContext(file) {
  const source = await fs.readFile(file, "utf8");
  const context = { window: {} };
  vm.runInNewContext(source, context);
  return context.window;
}

async function readJson(file, fallback) {
  try {
    return JSON.parse(await fs.readFile(file, "utf8"));
  } catch (error) {
    if (error.code === "ENOENT" && fallback !== undefined) return fallback;
    throw error;
  }
}

async function request(search) {
  for (let attempt = 0; attempt < 6; attempt += 1) {
    const response = await fetch("https://graphql.anilist.co", {
      method: "POST",
      headers: { "Content-Type": "application/json", Accept: "application/json" },
      body: JSON.stringify({ query: QUERY, variables: { search } }),
    });
    if (response.status === 429) {
      const retryAfter = Number(response.headers.get("retry-after")) || 60;
      console.warn(`  429; esperando ${retryAfter}s`);
      await new Promise((resolve) => setTimeout(resolve, retryAfter * 1000));
      continue;
    }
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const payload = await response.json();
    if (payload.errors?.length) throw new Error(payload.errors.map((error) => error.message).join("; "));
    return payload.data.Page.characters.map((candidate) => ({
      id: candidate.id,
      name: candidate.name,
      gender: candidate.gender,
      favourites: candidate.favourites,
      image: candidate.image,
      media: candidate.media,
    }));
  }
  throw new Error(`Sin respuesta para «${search}»`);
}

async function main() {
  const charactersWindow = await loadContext("characters.js");
  const characters = charactersWindow.CHARACTERS;
  const pinkyWindow = await loadContext("pinky.js");
  const pinkyIds = pinkyWindow.PINKY_IDS.map(String);
  if (!Array.isArray(characters) || !Array.isArray(pinkyIds)) {
    throw new Error("No se pudieron leer characters.js o pinky.js");
  }
  if (![630, 632, 641].includes(characters.length)) {
    throw new Error(`Catálogo inicial ${characters.length}, se esperaban 630, 632 o 641`);
  }
  if (pinkyIds.length !== 481) throw new Error(`Pinky ${pinkyIds.length}, se esperaban 481`);

  const pinkyData = await readJson("personajes-elegidos.json");
  const rescuedData = await readJson(RESCUED_FILE);
  const extrasData = await readJson(EXTRAS_FILE);
  const pinkyKept = pinkyData.kept;
  const rescued = rescuedData.kept;
  const extras = Array.isArray(extrasData) ? extrasData : extrasData.kept;
  if (pinkyKept.length !== 481) throw new Error(`personajes-elegidos.json: ${pinkyKept.length}`);
  if (rescued.length !== 149) throw new Error(`${RESCUED_FILE}: ${rescued.length}, se esperaban 149`);
  if (!Array.isArray(extras) || extras.length !== 2) {
    throw new Error(`${EXTRAS_FILE}: se esperaban 2 personajes extra`);
  }

  const pinkyMal = new Map(pinkyKept.map((entry) => [String(entry.id), entry]));
  const rescuedMal = new Map(rescued.map((entry) => [String(entry.id), entry]));
  const overlap = [...rescuedMal.keys()].filter((id) => pinkyMal.has(id));
  if (overlap.length) throw new Error(`Solape Pinky/rescatados por MAL id: ${overlap.join(", ")}`);
  const unionMal = new Set([...pinkyMal.keys(), ...rescuedMal.keys()]);
  if (unionMal.size !== 630) throw new Error(`Unión MAL ${unionMal.size}, se esperaban 630`);

  const cache = await readJson(CACHE_FILE, {});
  const toEnrich = [
    ...characters.filter((character) => String(character.id).startsWith("mal-")),
    ...rescued,
  ];
  const queries = new Map();
  for (const entry of toEnrich) {
    const key = normalizeForCache(searchName(entry.name));
    if (!queries.has(key)) queries.set(key, { name: key, anime: entry.anime });
  }
  let fetched = 0;
  for (const [key, query] of queries) {
    if (cache[key]?.candidates) continue;
    if (fetched > 0) await new Promise((resolve) => setTimeout(resolve, 700));
    const candidates = await request(key);
    cache[key] = { query: key, fetchedAt: new Date().toISOString(), candidates };
    fetched += 1;
    if (fetched % 10 === 0 || fetched === 1) {
      await fs.mkdir("data", { recursive: true });
      await fs.writeFile(CACHE_FILE, JSON.stringify(cache, null, 2), "utf8");
      console.log(`AniList ${fetched}/${queries.size} (${query.anime})`);
    }
  }
  await fs.mkdir("data", { recursive: true });
  await fs.writeFile(CACHE_FILE, JSON.stringify(cache, null, 2), "utf8");

  const byId = new Map(characters.map((character) => [String(character.id), character]));
  const pinkySet = new Set(pinkyIds);
  const sourceByPinkyId = new Map(pinkyIds.map((id, index) => [String(id), pinkyKept[index]]));
  const usedTargets = new Set();
  const resolved = new Map();
  const created = [];
  const audit = {
    rescuedMatchedExtra: [],
    rescuedNew: [],
    rescuedMatchedPinky: [],
    ambiguousRescued: [],
    duplicateTargets: [],
    anilistCollisions: [],
    correctedNumericPinky: [],
    extrasAdded: [],
    extrasReused: [],
    unresolvedGender: [],
    unresolvedAniList: [],
  };

  function findMatch(entry) {
    return pickCandidate(
      searchName(entry.name),
      entry.anime,
      cache[normalizeForCache(searchName(entry.name))],
    );
  }

  function applyMalCharacter(character, entry, candidate) {
    character.name = aliasName(entry.name);
    character.anime = aliasAnime(
      (candidate && mediaChoice(candidate, entry.anime).title) || entry.anime,
    );
    character.gender = candidate?.gender || "";
    const malImage = originalImage(entry.image);
    character.images = [malImage, candidate?.image?.large].filter(Boolean);
    character.image = malImage;
    character.favorites = Number(entry.favorites) || character.favorites || 0;
    character.rank = entry.rank;
  }

  function correctNumericPinky(candidate, malCharacter) {
    const numeric = byId.get(String(candidate.id));
    if (!numeric || !/^\d+$/.test(String(numeric.id)) || !pinkySet.has(String(numeric.id))) {
      return false;
    }
    const source = sourceByPinkyId.get(String(numeric.id));
    if (!source) return false;
    if (String(source.id) === String(malCharacter.id).slice(4)) return false;
    const sourceMatch = findMatch(source);
    if (!sourceMatch || String(sourceMatch.candidate.id) === String(numeric.id)) return false;
    applyMalCharacter(numeric, source, sourceMatch.candidate);
    audit.correctedNumericPinky.push({
      id: numeric.id,
      name: numeric.name,
      sourceMalId: source.id,
      previousAnilistId: candidate.id,
      sourceAnilistId: sourceMatch.candidate.id,
    });
    return true;
  }

  function fallbackMatch(entry) {
    const candidates = characters.filter((character) => sameName(character.name, entry.name));
    const withAnime = candidates.filter((character) => titleOverlap(character.anime, entry.anime) > 0);
    if (withAnime.length === 1) return { candidate: withAnime[0], media: mediaChoice(withAnime[0], entry.anime) };
    return null;
  }

  for (const entry of rescued) {
    const match = findMatch(entry) || fallbackMatch(entry);
    let target = null;
    if (match) {
      const id = String(match.candidate.id);
      target = byId.get(id) || null;
      if (target && pinkySet.has(id)) {
        audit.rescuedMatchedPinky.push({ rescued: entry, target: target.id });
      }
    }
    if (target && usedTargets.has(String(target.id))) {
      audit.duplicateTargets.push({ rescued: entry, target: target.id });
      target = null;
    }
    if (target) {
      usedTargets.add(String(target.id));
      resolved.set(String(entry.id), String(target.id));
      if (pinkySet.has(String(target.id))) continue;
      audit.rescuedMatchedExtra.push({
        rescued: entry.id,
        target: target.id,
        name: target.name,
        anime: target.anime,
      });
      const anilistImage = match.candidate.image?.large || (target.image?.includes("anilistcdn") ? target.image : "");
      const images = [originalImage(entry.image), anilistImage].filter(Boolean);
      target.images = images;
      target.image = images[0];
      const matchedAnime = mediaChoice(match.candidate, entry.anime).title;
      if (matchedAnime) target.anime = aliasAnime(matchedAnime);
      if (!target.gender && match.candidate.gender) target.gender = match.candidate.gender;
      continue;
    }

    const key = `mal-${entry.id}`;
    const existing = byId.get(key);
    const matchAni = match?.candidate || null;
    if (existing) {
      applyMalCharacter(existing, entry, matchAni);
      resolved.set(String(entry.id), key);
      if (!existing.gender) audit.unresolvedGender.push({ id: existing.id, name: existing.name });
      if (!matchAni) audit.unresolvedAniList.push({ id: existing.id, name: existing.name, anime: entry.anime });
      continue;
    }
    const id = key;
    const malImage = originalImage(entry.image);
    const character = {
      kind: "character",
      id,
      name: aliasName(entry.name),
      anime: aliasAnime((matchAni && mediaChoice(matchAni, entry.anime).title) || entry.anime),
      image: malImage,
      gender: matchAni?.gender || "",
      favorites: Number(entry.favorites) || 0,
      rank: entry.rank,
      images: [malImage, matchAni?.image?.large].filter(Boolean),
    };
    characters.push(character);
    byId.set(id, character);
    resolved.set(String(entry.id), id);
    created.push(character);
    audit.rescuedNew.push({ rescued: entry.id, target: id, name: character.name, anime: character.anime });
    if (!character.gender) audit.unresolvedGender.push({ id: character.id, name: character.name });
    if (!matchAni) audit.unresolvedAniList.push({ id: character.id, name: character.name, anime: entry.anime });
  }

  const extraResolved = [];
  for (const extra of extras) {
    const malImage = originalImage(extra.image);
    const anilistImage = extra.anilistImage || "";
    const existing =
      byId.get(String(extra.id)) ||
      characters.find(
        (character) =>
          sameName(character.name, extra.name) &&
          titleOverlap(character.anime, extra.anime) > 0,
      ) ||
      null;
    let character = existing;
    if (character) {
      character.name = aliasName(extra.name);
      character.anime = aliasAnime(extra.anime);
      character.image = malImage;
      character.images = [malImage, anilistImage].filter(Boolean);
      character.gender = extra.gender || character.gender;
      audit.extrasReused.push({ id: character.id, name: character.name });
    } else {
      const id = String(extra.id);
      character = {
        kind: "character",
        id,
        name: aliasName(extra.name),
        anime: aliasAnime(extra.anime),
        image: malImage,
        gender: extra.gender || "",
        favorites: Number(extra.favorites) || 0,
        images: [malImage, anilistImage].filter(Boolean),
      };
      characters.push(character);
      byId.set(id, character);
      created.push(character);
      audit.extrasAdded.push({ id, name: character.name, anime: character.anime });
    }
    extraResolved.push({ id: String(character.id), name: character.name });
  }

  // Enrich the 241 Pinky characters that came straight from MAL.
  for (const character of characters.filter((entry) => String(entry.id).startsWith("mal-"))) {
    const entry = pinkyMal.get(String(character.id).slice(4));
    if (!entry) continue;
    const match = findMatch(entry);
    if (match) {
      const candidate = match.candidate;
      const collision =
        byId.has(String(candidate.id)) &&
        String(candidate.id) !== String(character.id) &&
        pinkySet.has(String(candidate.id));
      if (collision && !correctNumericPinky(candidate, character)) {
        audit.anilistCollisions.push({
          id: character.id,
          name: character.name,
          anilistId: candidate.id,
          anilistName: candidate.name?.full,
          collideWith: byId.get(String(candidate.id))?.name,
        });
      }
      applyMalCharacter(character, entry, candidate);
    } else {
      applyMalCharacter(character, entry, null);
      audit.unresolvedAniList.push({ id: character.id, name: character.name, anime: entry.anime });
    }
    if (!character.gender) audit.unresolvedGender.push({ id: character.id, name: character.name });
  }

  const fullSet = new Set(pinkyIds);
  for (const entry of rescued) {
    const id = resolved.get(String(entry.id));
    if (!id) throw new Error(`Rescatado sin resolver: ${entry.id} ${entry.name}`);
    fullSet.add(id);
  }
  for (const extra of extraResolved) fullSet.add(extra.id);
  if (fullSet.size !== 632) {
    throw new Error(`Pool completa ${fullSet.size}, se esperaban 632 (colisiones: ${JSON.stringify(audit.duplicateTargets)})`);
  }

  const fullCharacters = characters.filter((character) => fullSet.has(String(character.id)));
  for (const character of created) {
    if (!fullCharacters.includes(character)) fullCharacters.push(character);
  }

  const fanArt = /safebooru|gelbooru|danbooru|pixiv|zerochan|deviantart/i;
  // Revisión manual: géneros que AniList no resuelve pero son conocidos.
  const GENDER_OVERRIDES = {
    Inuyasha: "Male",
    Kite: "Male",
    Pikachu: "Male",
    Takopii: "Male",
    "Jesus Christ": "Male",
    Pack: "Male",
    "Taichi Yagami": "Male",
    "Jinzouningen 18-gou": "Female",
    "Biscuit Krueger": "Female",
  };
  // Kusuo Saiki quedaba asignado a Assassination Classroom por un cameo en AniList.
  const CHARACTER_ANIME_OVERRIDES = {
    "Kusuo Saiki": "The Disastrous Life of Saiki K.",
  };
  for (const character of fullCharacters) {
    character.name = aliasName(character.name);
    character.anime = aliasAnime(character.anime);
    if (GENDER_OVERRIDES[character.name]) character.gender = GENDER_OVERRIDES[character.name];
    if (CHARACTER_ANIME_OVERRIDES[character.name]) character.anime = CHARACTER_ANIME_OVERRIDES[character.name];
    const images = Array.isArray(character.images) && character.images.length
      ? character.images
      : [character.image].filter(Boolean);
    const seenImages = new Set();
    character.images = images.filter((url) => {
      if (!url || fanArt.test(url)) return false;
      const key = (() => {
        try {
          const parsed = new URL(url);
          return `${parsed.host}${parsed.pathname}`;
        } catch {
          return url;
        }
      })();
      if (seenImages.has(key)) return false;
      seenImages.add(key);
      return true;
    });
    character.image = character.images[0] || character.image;
  }

  const finalIds = fullCharacters.map((character) => String(character.id));
  if (new Set(finalIds).size !== finalIds.length) throw new Error("Hay ids duplicados en el catálogo final");
  for (const id of pinkyIds) {
    if (!fullSet.has(id)) throw new Error(`Falta el id de Pinky ${id} en la pool completa`);
    if (!fullCharacters.some((character) => String(character.id) === id)) {
      throw new Error(`Falta la ficha de Pinky ${id} en el catálogo final`);
    }
  }
  if (fullCharacters.length !== 632) throw new Error(`Catálogo final ${fullCharacters.length}`);

  const unknownGender = fullCharacters.filter((character) => !character.gender);
  const missingImages = fullCharacters.filter((character) => !character.image);
  const identityGroups = new Map();
  for (const character of fullCharacters) {
    const id = String(character.id);
    let identity = id;
    let source = null;
    if (id.startsWith("mal-")) {
      const malId = id.slice(4);
      source = pinkyMal.get(malId) || rescuedMal.get(malId) || null;
    } else if (/^\d+$/.test(id) && sourceByPinkyId.has(id)) {
      source = sourceByPinkyId.get(id);
    }
    if (source) {
      const match = findMatch(source);
      if (match) identity = String(match.candidate.id);
    }
    if (!identity) continue;
    if (!identityGroups.has(identity)) identityGroups.set(identity, []);
    identityGroups.get(identity).push(`${character.id}:${character.name} (${character.anime})`);
  }
  const identityDuplicates = [...identityGroups.entries()]
    .filter(([, list]) => list.length > 1)
    .map(([identity, list]) => ({ identity, list }));
  const rescuedNewIds = rescued
    .filter(
      (entry) =>
        !audit.rescuedMatchedExtra.some((item) => String(item.rescued) === String(entry.id)) &&
        !audit.rescuedMatchedPinky.some((item) => String(item.rescued.id) === String(entry.id)),
    )
    .map((entry) => String(entry.id));
  const summary = {
    generatedAt: new Date().toISOString(),
    catalog: fullCharacters.length,
    pinky: pinkyIds.length,
    fullPool: fullSet.size,
    rescued: rescued.length,
    rescuedMatchedExtra: audit.rescuedMatchedExtra.length,
    rescuedMatchedExtras: audit.rescuedMatchedExtra.map((item) => ({
      rescued: item.rescued,
      target: item.target,
      name: item.name,
      anime: item.anime,
    })),
    rescuedNew: rescuedNewIds.length,
    extrasAdded: audit.extrasAdded,
    extrasReused: audit.extrasReused,
    extras: extraResolved,
    animeTitles: new Set(fullCharacters.map((character) => character.anime)).size,
    unknownGender: unknownGender.length,
    unknownGenderIds: unknownGender.map((character) => `${character.id}:${character.name}`),
    missingImages: missingImages.length,
    identityDuplicates,
    anilistCollisions: audit.anilistCollisions,
    correctedNumericPinky: audit.correctedNumericPinky,
    unresolvedAniList: audit.unresolvedAniList,
    unresolvedRescuedAmbiguous: audit.ambiguousRescued,
    duplicateTargets: audit.duplicateTargets,
    rescuedMatchedPinky: audit.rescuedMatchedPinky.map((item) => item.rescued.id),
    rescuedNewIds,
  };

  // Pinky se escribe en orden de catálogo (mejor a peor). La lista guardada sigue el mismo
  // orden para que sourceByPinkyId se mantenga posicional en pasadas futuras.
  const pinkyOrdered = finalIds.filter((id) => pinkySet.has(id));
  const pinkyKeptOrdered = pinkyOrdered.map((id) => sourceByPinkyId.get(id));
  if (pinkyKeptOrdered.length !== pinkyIds.length || pinkyKeptOrdered.some((entry) => !entry)) {
    throw new Error("No se pudo reordenar Pinky al orden de catálogo");
  }

  const charactersOut = `/* Catálogo generado por scripts/build-full-pool.mjs. No editar a mano. */\nwindow.CHARACTERS = ${JSON.stringify(fullCharacters, null, 2)};\nwindow.CHARACTERS_META = ${JSON.stringify({ count: fullCharacters.length, pinky: pinkyIds.length, fullPool: fullSet.size, generatedAt: summary.generatedAt }, null, 2)};\n`;
  await fs.writeFile("characters.js", charactersOut, "utf8");
  const pinkyOut = `window.PINKY_IDS = ${JSON.stringify(pinkyOrdered, null, 2)};\nwindow.FULL_POOL_IDS = ${JSON.stringify(finalIds, null, 2)};\n`;
  await fs.writeFile("pinky.js", pinkyOut, "utf8");
  await fs.writeFile("personajes-elegidos.json", JSON.stringify({ ...pinkyData, kept: pinkyKeptOrdered }, null, 2), "utf8");
  await fs.writeFile("data/full-pool-audit.json", JSON.stringify(summary, null, 2), "utf8");

  console.log(JSON.stringify(summary, null, 2));
  console.log(`\nCatálogo ${fullCharacters.length}; Pinky ${pinkyIds.length}; Completa ${fullSet.size}`);
  console.log(`Rescatados reutilizados: ${audit.rescuedMatchedExtra.length}; nuevos: ${rescuedNewIds.length}`);
  console.log(`Sin género: ${unknownGender.length}`);
  for (const entry of audit.rescuedMatchedExtra.slice(0, 100)) {
    console.log(`  ${entry.rescued} -> ${entry.target} ${entry.name} (${entry.anime})`);
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
