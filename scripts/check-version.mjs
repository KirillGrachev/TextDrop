import { readFileSync } from 'node:fs';

/**
 * Version consistency check.
 *
 * `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and
 * `src-tauri/catalog/Cargo.toml` must carry the same version: the release
 * workflow validates the git tag against `package.json`, while the installer
 * and the About screen read the Tauri and Cargo values. A silent drift produces
 * installers named after one version and an About dialog reporting another.
 *
 * It also pairs the Tauri npm packages with their Rust crates. `tauri build`
 * refuses to run when the two sides differ in major or minor, and nothing else
 * in CI runs the CLI: the release workflow was the first place that noticed.
 */
const read = (relative) => readFileSync(new URL(relative, import.meta.url), 'utf8');

const packageVersion = JSON.parse(read('../package.json')).version;
const tauriVersion = JSON.parse(read('../src-tauri/tauri.conf.json')).version;
const cargoVersion = read('../src-tauri/Cargo.toml').match(/^version = "([^"]+)"/m)?.[1];
const coreVersion = read('../src-tauri/catalog/Cargo.toml').match(/^version = "([^"]+)"/m)?.[1];

const versions = { packageVersion, tauriVersion, cargoVersion, coreVersion };
const mismatched = Object.entries(versions).filter(([, value]) => value !== packageVersion);

if (mismatched.length > 0) {
  console.error('Version mismatch:', versions);
  process.exit(1);
}

console.log(`version ${packageVersion} is consistent across ${Object.keys(versions).length} files`);

/** Major and minor of a resolved version, or null when it cannot be parsed. */
function majorMinor(value) {
  const match = /^(\d+)\.(\d+)\./.exec(value ?? '');
  return match ? `${match[1]}.${match[2]}` : null;
}

const npmLock = JSON.parse(read('../package-lock.json'));
const cargoLock = read('../src-tauri/Cargo.lock');

/**
 * Both sides are read from lockfiles, not from the manifests: a caret range
 * says what is allowed, the lockfile says what the CLI will actually load.
 */
const npmVersion = (name) => npmLock.packages?.[`node_modules/${name}`]?.version;

function crateVersion(crate) {
  const block = cargoLock
    .split('[[package]]')
    .find((entry) => entry.includes(`name = "${crate}"\n`));
  return block?.match(/version = "([^"]+)"/)?.[1];
}

const pairs = [
  ['@tauri-apps/api', 'tauri'],
  ['@tauri-apps/plugin-clipboard-manager', 'tauri-plugin-clipboard-manager'],
  ['@tauri-apps/plugin-dialog', 'tauri-plugin-dialog'],
];

const drifted = [];
for (const [npmName, crate] of pairs) {
  const npm = npmVersion(npmName);
  const rust = crateVersion(crate);
  const npmMinor = majorMinor(npm);
  const rustMinor = majorMinor(rust);
  if (!npmMinor || !rustMinor) {
    drifted.push(
      `${npmName} (${npm ?? 'missing from package-lock.json'}) vs ${crate} (${rust ?? 'missing from Cargo.lock'})`,
    );
  } else if (npmMinor !== rustMinor) {
    drifted.push(`${npmName} ${npm} vs ${crate} ${rust} — need the same major.minor on both sides`);
  }
}

if (drifted.length > 0) {
  console.error('Tauri npm/Rust version drift — `tauri build` refuses to run:');
  for (const line of drifted) console.error('  ' + line);
  process.exit(1);
}

console.log(`tauri npm/Rust pairs share a major.minor: ${pairs.length} checked`);
