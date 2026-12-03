import { readFileSync } from 'node:fs';

/**
 * Locale coverage check.
 *
 * `ru.json` is the reference dictionary. The check fails on:
 * - a key present in one language and missing in the other;
 * - a mismatched set of `{{placeholders}}`;
 * - a non-string leaf, or an empty message.
 *
 * i18next plural suffixes (`_one`, `_few`, `_many`, `_other`) are compared as
 * a group: Russian needs three forms where English needs two, so requiring an
 * exact key match there would be wrong.
 */
const read = (name) =>
  JSON.parse(readFileSync(new URL(`../src/locales/${name}.json`, import.meta.url), 'utf8'));

const PLURAL_SUFFIXES = ['_zero', '_one', '_two', '_few', '_many', '_other'];

/** Flatten to `path -> message`, collapsing plural variants to their base key. */
function flatten(node, prefix = '', out = new Map()) {
  for (const [key, value] of Object.entries(node)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (value && typeof value === 'object') {
      flatten(value, path, out);
      continue;
    }
    const suffix = PLURAL_SUFFIXES.find((candidate) => path.endsWith(candidate));
    const base = suffix ? path.slice(0, -suffix.length) : path;
    const entry = out.get(base) ?? { placeholders: new Set(), variants: 0, empty: false };
    entry.variants += 1;
    if (typeof value !== 'string') {
      entry.invalid = true;
    } else {
      if (value.trim() === '') entry.empty = true;
      for (const match of value.matchAll(/\{\{\s*([\w.]+)\s*\}\}/g)) {
        entry.placeholders.add(match[1]);
      }
    }
    out.set(base, entry);
  }
  return out;
}

const reference = flatten(read('ru'));
const target = flatten(read('en'));
const problems = [];

for (const key of reference.keys()) {
  if (!target.has(key)) problems.push(`en is missing "${key}"`);
}
for (const key of target.keys()) {
  if (!reference.has(key)) problems.push(`ru is missing "${key}"`);
}
for (const [key, entry] of reference) {
  const other = target.get(key);
  if (!other) continue;
  const left = [...entry.placeholders].sort().join(',');
  const right = [...other.placeholders].sort().join(',');
  if (left !== right) {
    problems.push(`placeholders differ for "${key}": ru={${left}} en={${right}}`);
  }
}
for (const [name, dictionary] of [
  ['ru', reference],
  ['en', target],
]) {
  for (const [key, entry] of dictionary) {
    if (entry.invalid) problems.push(`${name}:"${key}" is not a string`);
    if (entry.empty) problems.push(`${name}:"${key}" is empty`);
  }
}

if (problems.length > 0) {
  console.error(`Locale check failed (${problems.length}):`);
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}

console.log(`locales are in sync: ${reference.size} keys, ru and en`);
