import { readFileSync } from 'node:fs';

/**
 * DTO contract parity between Rust and TypeScript.
 *
 * The contract exists in exactly two places: the serde models in
 * `src-tauri/catalog/src/{db,seed}/model.rs` and `src/api/contracts.ts`.
 * This check fails when a field is added, removed, renamed, or changes
 * nullability on one side only — the class of bug that otherwise surfaces as
 * `undefined` in a screen at runtime.
 *
 * It compares field names, mapped types and optionality, plus the closed sets
 * (enums) and the error-code list. It is a parity check, not a code generator:
 * both sides stay hand-written and reviewable.
 */
const read = (relative) => readFileSync(new URL(relative, import.meta.url), 'utf8');

const RUST_SOURCES = [
  '../src-tauri/catalog/src/db/model.rs',
  '../src-tauri/catalog/src/seed/model.rs',
];
const rust = RUST_SOURCES.map(read).join('\n');
const ts = read('../src/api/contracts.ts');
const problems = [];

const camel = (snake) => snake.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

/** Map a Rust field type to the TypeScript spelling used in contracts.ts. */
function mapType(rustType) {
  const type = rustType.trim();
  const option = type.match(/^Option<(.+)>$/s);
  if (option) return `${mapType(option[1])} | null`;
  const vec = type.match(/^Vec<(.+)>$/s);
  if (vec) return `${mapType(vec[1])}[]`;
  switch (type) {
    case 'i64':
    case 'i32':
    case 'u64':
    case 'usize':
      return 'number';
    case 'String':
      return 'string';
    case 'bool':
      return 'boolean';
    default:
      return type;
  }
}

/** Normalize a TS type so `A | null` and `null | A` compare equal. */
function normalizeTs(type) {
  return type
    .split('|')
    .map((part) => part.trim())
    .sort()
    .join(' | ');
}

/**
 * Parse serde DTO structs.
 *
 * Only structs that derive Serialize or Deserialize cross IPC; plain domain
 * types such as `SeedArt` are internal and have no TypeScript counterpart.
 *
 * Optionality rules:
 * - an input struct (derives Deserialize) treats `Option<T>` as an optional,
 *   nullable member: serde fills None when the key is absent;
 * - an output struct sends `Option<T>` as an explicit null, so the member is
 *   required and nullable;
 * - `skip_serializing_if = "Option::is_none"` omits the key instead, so the
 *   member is optional and never null.
 */
function rustStructs() {
  const structs = new Map();
  // The attribute body excludes `]` so each `#[...]` has exactly one match.
  // With `[^\n]*` the inner class could also swallow `]#[`, and the nested
  // quantifiers backtracked exponentially on a run of attributes (CodeQL
  // js/polynomial-redos, high). Serde attributes never contain a nested `]`.
  const pattern = /((?:#\[[^\]\n]*\]\s*)+)pub struct (\w+)\s*\{([\s\S]*?)\n\}/g;
  for (const match of rust.matchAll(pattern)) {
    const [, attributes, name, body] = match;
    if (!/Serialize|Deserialize/.test(attributes)) continue;
    const isInput = /Deserialize/.test(attributes);
    const fields = new Map();
    let skipped = false;
    for (const line of body.split('\n')) {
      const trimmed = line.trim();
      if (trimmed.startsWith('#[serde(skip_serializing_if')) {
        skipped = true;
        continue;
      }
      if (trimmed.startsWith('//') || trimmed.startsWith('#[') || trimmed.startsWith('///'))
        continue;
      const field = trimmed.match(/^pub (\w+):\s*(.+?),?$/);
      if (!field) continue;
      const rustType = field[2].replace(/,$/, '');
      const inner = rustType.trim().match(/^Option<(.+)>$/s);
      const optional = Boolean(inner) && (isInput || skipped);
      const type = inner && skipped ? mapType(inner[1]) : mapType(rustType);
      fields.set(camel(field[1]), { type, optional });
      skipped = false;
    }
    structs.set(name, fields);
  }
  return structs;
}

/** Parse `export interface` blocks from contracts.ts. */
function tsInterfaces() {
  const interfaces = new Map();
  const pattern = /export interface (\w+)\s*\{([\s\S]*?)\n\}/g;
  for (const match of ts.matchAll(pattern)) {
    const [, name, body] = match;
    const fields = new Map();
    for (const line of body.split('\n')) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith('/') || trimmed.startsWith('*')) continue;
      const field = trimmed.match(/^(\w+)(\?)?:\s*(.+?);$/);
      if (!field) continue;
      fields.set(field[1], { type: field[3], optional: Boolean(field[2]) });
    }
    interfaces.set(name, fields);
  }
  return interfaces;
}

const rustStructsByName = rustStructs();
const tsInterfacesByName = tsInterfaces();

for (const [name, rustFields] of rustStructsByName) {
  const tsFields = tsInterfacesByName.get(name);
  if (!tsFields) {
    problems.push(`contracts.ts has no interface for Rust struct ${name}`);
    continue;
  }
  for (const [field, spec] of rustFields) {
    const other = tsFields.get(field);
    if (!other) {
      problems.push(`${name}.${field} exists in Rust but not in TypeScript`);
      continue;
    }
    // A Rust Option that is skipped when absent is an optional TS member;
    // otherwise it is a required member that may be null.
    if (spec.optional !== other.optional) {
      problems.push(
        `${name}.${field} optionality differs: rust optional=${spec.optional}, ts optional=${other.optional}`,
      );
    }
    const expectedType = spec.type;
    if (normalizeTs(expectedType) !== normalizeTs(other.type)) {
      problems.push(`${name}.${field} type differs: rust=${expectedType}, ts=${other.type}`);
    }
  }
  for (const field of tsFields.keys()) {
    if (!rustFields.has(field)) {
      problems.push(`${name}.${field} exists in TypeScript but not in Rust`);
    }
  }
}

for (const name of tsInterfacesByName.keys()) {
  if (!rustStructsByName.has(name)) {
    problems.push(`Rust has no struct for TypeScript interface ${name}`);
  }
}

/** Closed sets: Rust lowercase enums against TS string unions. */
const ENUMS = ['CategoryKind', 'SortOrder', 'SeedState', 'SeedEventState'];
for (const name of ENUMS) {
  const rustEnum = rust.match(new RegExp(`pub enum ${name}\\s*\\{([\\s\\S]*?)\\n\\}`));
  const tsUnion = ts.match(new RegExp(`export type ${name} = ([^;]+);`));
  if (!rustEnum || !tsUnion) {
    problems.push(`closed set ${name} is missing on one side`);
    continue;
  }
  const rustVariants = [...rustEnum[1].matchAll(/^\s{4}(\w+),$/gm)]
    .map((match) => match[1].toLowerCase())
    .sort();
  const tsVariants = [...tsUnion[1].matchAll(/'([^']+)'/g)].map((match) => match[1]).sort();
  if (rustVariants.join(',') !== tsVariants.join(',')) {
    problems.push(`${name} variants differ: rust=[${rustVariants}] ts=[${tsVariants}]`);
  }
}

/** Error codes: every AppError code must be published to the frontend. */
const errorRs = read('../src-tauri/catalog/src/error.rs');
const rustCodes = [...errorRs.matchAll(/=> "([A-Z_]+)"/g)].map((match) => match[1]).sort();
const tsCodesBlock = ts.match(/export const ERROR_CODES = \[([\s\S]*?)\] as const/);
const tsCodes = tsCodesBlock
  ? [...tsCodesBlock[1].matchAll(/'([A-Z_]+)'/g)].map((match) => match[1]).sort()
  : [];
for (const code of rustCodes) {
  if (!tsCodes.includes(code)) problems.push(`ERROR_CODES is missing backend code ${code}`);
}
// The bridge adds one frontend-only code; anything else is drift.
const FRONTEND_ONLY = ['NOT_RUNNING_IN_DESKTOP'];
for (const code of tsCodes) {
  if (!rustCodes.includes(code) && !FRONTEND_ONLY.includes(code)) {
    problems.push(`ERROR_CODES publishes ${code}, which the backend never returns`);
  }
}

if (problems.length > 0) {
  console.error(`Contract parity failed (${problems.length}):`);
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}

console.log(
  `contract parity ok: ${rustStructsByName.size} DTOs, ${ENUMS.length} closed sets, ${rustCodes.length} error codes`,
);
