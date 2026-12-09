import fs from "node:fs/promises";
import path from "node:path";
import { spawnSync } from "node:child_process";

const BASE_FILE = path.resolve("data/openings.base.json");
const DROPS_FILE = path.resolve("data/drops.json");
const TMP_DIR = path.resolve("tmp/audio");
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const CONCURRENCY = 3;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function basename(url) {
  return decodeURIComponent(new URL(url).pathname.split("/").pop() || "");
}

async function readDrops() {
  try {
    return JSON.parse(await fs.readFile(DROPS_FILE, "utf8"));
  } catch {
    return {};
  }
}

function analyze(buffer) {
  if (!buffer || buffer.length < 8000 * 2 * 12) return null;
  const samples = new Int16Array(buffer.buffer, buffer.byteOffset, Math.floor(buffer.length / 2));
  const sampleRate = 8000;
  const frameSize = sampleRate / 4;
  const frameCount = Math.floor(samples.length / frameSize);
  const frames = new Float64Array(frameCount);

  for (let frame = 0; frame < frameCount; frame += 1) {
    let sum = 0;
    const offset = frame * frameSize;
    for (let i = offset; i < offset + frameSize; i += 1) {
      const value = samples[i] / 32768;
      sum += value * value;
    }
    frames[frame] = Math.sqrt(sum / frameSize);
  }

  const smooth = new Float64Array(frameCount);
  for (let frame = 0; frame < frameCount; frame += 1) {
    let sum = 0;
    let count = 0;
    for (let j = Math.max(0, frame - 2); j <= Math.min(frameCount - 1, frame + 2); j += 1) {
      sum += frames[j];
      count += 1;
    }
    smooth[frame] = sum / count;
  }

  const windowFrames = 40;
  const startFrame = Math.min(48, Math.max(0, frameCount - windowFrames));
  const endFrame = Math.max(startFrame, frameCount - windowFrames);
  let bestStart = startFrame;
  let bestEnergy = -1;

  let energy = 0;
  for (let i = startFrame; i < startFrame + windowFrames; i += 1) energy += smooth[i];

  for (let start = startFrame; start <= endFrame; start += 1) {
    if (start > startFrame) {
      energy -= smooth[start - 1];
      energy += smooth[start + windowFrames - 1];
    }
    if (energy > bestEnergy) {
      bestEnergy = energy;
      bestStart = start;
    }
  }

  const peak = bestStart / 4;
  const duration = samples.length / sampleRate;
  const start = Math.max(8, Math.min(peak - 5, duration - 10));
  return Math.round(start * 10) / 10;
}

async function downloadAudio(url) {
  for (let attempt = 0; attempt < 3; attempt += 1) {
    try {
      const response = await fetch(url, {
        headers: { "user-agent": UA },
        signal: AbortSignal.timeout(90000),
      });
      if (!response.ok) throw new Error(`${response.status} ${response.statusText}`);
      return Buffer.from(await response.arrayBuffer());
    } catch (error) {
      if (attempt === 2) throw error;
      await sleep(800 * (attempt + 1));
    }
  }
  return null;
}

async function processEntry(entry) {
  const name = basename(entry.audio);
  const file = path.join(TMP_DIR, name);
  try {
    if (!(await fs.stat(file).catch(() => null))) {
      const buffer = await downloadAudio(entry.audio);
      await fs.writeFile(file, buffer);
    }
    const result = spawnSync(
      "ffmpeg",
      ["-v", "error", "-i", file, "-ac", "1", "-ar", "8000", "-f", "s16le", "pipe:1"],
      { maxBuffer: 64 * 1024 * 1024 },
    );
    if (result.status !== 0) throw new Error(result.stderr?.toString() || "ffmpeg falló");
    return analyze(result.stdout);
  } finally {
    await fs.unlink(file).catch(() => {});
  }
}

async function main() {
  const entries = JSON.parse(await fs.readFile(BASE_FILE, "utf8"));
  const drops = await readDrops();
  await fs.mkdir(TMP_DIR, { recursive: true });

  const pending = entries.filter((entry) => entry.audio && !(basename(entry.audio) in drops));
  console.log(`Openings: ${entries.length} · pendientes: ${pending.length} · ya calculados: ${Object.keys(drops).length}`);

  let done = 0;
  let cursor = 0;

  async function worker(workerId) {
    while (cursor < pending.length) {
      const entry = pending[cursor];
      cursor += 1;
      const name = basename(entry.audio);
      try {
        const start = await processEntry(entry);
        if (start !== null) drops[name] = start;
      } catch (error) {
        console.warn(`  fallo ${name}: ${error.message}`);
      }
      done += 1;
      if (done % 10 === 0 || done === pending.length) {
        await fs.writeFile(DROPS_FILE, JSON.stringify(drops, null, 2), "utf8");
        console.log(`  ${done}/${pending.length} analizados`);
      }
    }
  }

  await Promise.all(Array.from({ length: CONCURRENCY }, (_, index) => worker(index + 1)));
  await fs.writeFile(DROPS_FILE, JSON.stringify(drops, null, 2), "utf8");
  console.log(`Drops guardados: ${Object.keys(drops).length}`);
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
