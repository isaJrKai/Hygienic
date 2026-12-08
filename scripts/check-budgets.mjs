import { readdir, stat } from "node:fs/promises";
import { join } from "node:path";

const limits = { js: 150 * 1024, css: 40 * 1024, enhance: 4 * 1024, image: 180 * 1024 };
const failures = [];
async function walk(dir) {
  let entries;
  try { entries = await readdir(dir, { withFileTypes: true }); } catch { return []; }
  const files = [];
  for (const entry of entries) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) files.push(...await walk(path));
    else files.push(path);
  }
  return files;
}
for (const file of await walk("static")) {
  const size = (await stat(file)).size;
  if (file.endsWith(".js") && size > limits.js) failures.push(`${file}: ${size} bytes exceeds JS budget ${limits.js}`);
  if (file.endsWith(".css") && size > limits.css) failures.push(`${file}: ${size} bytes exceeds CSS budget ${limits.css}`);
  if (file.endsWith("enhance.js") && size > limits.enhance) failures.push(`${file}: ${size} bytes exceeds enhancement budget ${limits.enhance}`);
  if (/\.(png|jpe?g|webp|avif)$/i.test(file) && size > limits.image) failures.push(`${file}: ${size} bytes exceeds image budget ${limits.image}`);
}
if (failures.length) {
  console.error(failures.join("\n"));
  process.exit(1);
}
console.log("Frontend asset size budgets passed.");
