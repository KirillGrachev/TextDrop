import { readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

/**
 * Bundle budget.
 *
 * The whole frontend is embedded into the executable by
 * `tauri::generate_context!`, so every kilobyte ships inside the installer and
 * is parsed by the WebView at startup. A dependency that quietly doubles the
 * bundle should fail the build rather than be discovered after release.
 *
 * Budgets are bytes of the emitted files (not gzipped), with headroom over the
 * current build. Raise them deliberately in the same commit that grows the
 * bundle, never to make an unrelated PR green.
 */
const distDir = fileURLToPath(new URL('../dist', import.meta.url));

const BUDGETS = {
  js: 700 * 1024,
  css: 80 * 1024,
  total: 900 * 1024,
};

function walk(dir) {
  const files = [];
  for (const entry of readdirSync(dir)) {
    const full = path.join(dir, entry);
    if (statSync(full).isDirectory()) {
      files.push(...walk(full));
    } else {
      files.push(full);
    }
  }
  return files;
}

let files;
try {
  files = walk(distDir);
} catch {
  console.error('dist/ is missing: run `npm run build` before the bundle check');
  process.exit(1);
}

const sizes = { js: 0, css: 0, total: 0 };
for (const file of files) {
  const size = statSync(file).size;
  sizes.total += size;
  if (file.endsWith('.js')) sizes.js += size;
  if (file.endsWith('.css')) sizes.css += size;
}

const failures = Object.entries(BUDGETS).filter(([key, budget]) => sizes[key] > budget);
for (const [key, size] of Object.entries(sizes)) {
  console.log(
    `${key.padEnd(5)} ${(size / 1024).toFixed(1)} KiB / ${(BUDGETS[key] / 1024).toFixed(0)} KiB`,
  );
}

if (failures.length > 0) {
  console.error(
    `Bundle budget exceeded: ${failures.map(([key]) => key).join(', ')}. ` +
      'Trim the dependency or raise the budget explicitly in this commit.',
  );
  process.exit(1);
}

console.log('bundle is within budget');
