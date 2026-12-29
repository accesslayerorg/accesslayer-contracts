// Fails when a relative link in a Markdown file points at a file that does not exist.
// Only relative targets are checked: http(s), mailto and in-page anchors are skipped.
import { readdirSync, readFileSync, existsSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const ROOT = resolve(process.cwd());
const SKIP_DIRS = new Set(['.git', 'node_modules', 'target']);
const LINK = /\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;

function* markdownFiles(dir) {
  for (const name of readdirSync(dir)) {
    if (SKIP_DIRS.has(name)) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* markdownFiles(path);
    else if (name.endsWith('.md')) yield path;
  }
}

const broken = [];
let checked = 0;
for (const file of markdownFiles(ROOT)) {
  const text = readFileSync(file, 'utf8');
  for (const match of text.matchAll(LINK)) {
    const target = match[1];
    if (/^(https?:|mailto:|#)/i.test(target)) continue;
    const pathPart = decodeURIComponent(target.split('#')[0]);
    if (!pathPart) continue;
    checked += 1;
    const resolved = resolve(dirname(file), pathPart);
    if (!existsSync(resolved)) broken.push(`${file.slice(ROOT.length + 1)} -> ${target}`);
  }
}

if (broken.length > 0) {
  console.error(`Broken relative Markdown links (${broken.length} of ${checked} checked):`);
  for (const b of broken) console.error(`  ${b}`);
  process.exit(1);
}
console.log(`All ${checked} relative Markdown links resolve.`);
