import { readFileSync } from 'node:fs';

/**
 * Version consistency check.
 *
 * `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and
 * `src-tauri/catalog/Cargo.toml` must carry the same version: the release
 * workflow validates the git tag against `package.json`, while the installer
 * and the About screen read the Tauri and Cargo values. A silent drift produces
 * installers named after one version and an About dialog reporting another.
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
