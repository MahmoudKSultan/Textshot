#!/usr/bin/env node
/**
 * Synchronize version across package.json, src-tauri/Cargo.toml, and src-tauri/tauri.conf.json.
 * Usage:
 *   node scripts/bump-version.mjs --check        (verify all manifests match)
 *   node scripts/bump-version.mjs 0.2.0          (update all manifests to 0.2.0)
 */
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "..");
const pkgPath = path.join(root, "package.json");
const cargoPath = path.join(root, "src-tauri", "Cargo.toml");
const tauriPath = path.join(root, "src-tauri", "tauri.conf.json");

const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
const tauri = JSON.parse(fs.readFileSync(tauriPath, "utf8"));
const cargoRaw = fs.readFileSync(cargoPath, "utf8");
const cargoMatch = cargoRaw.match(/^version\s*=\s*"([^"]+)"/m);
const cargoVer = cargoMatch ? cargoMatch[1] : null;

const arg = process.argv[2];

if (!arg || arg === "--check") {
  console.log(`package.json:    ${pkg.version}`);
  console.log(`Cargo.toml:      ${cargoVer}`);
  console.log(`tauri.conf.json: ${tauri.version}`);
  if (pkg.version !== cargoVer || pkg.version !== tauri.version) {
    console.error("ERROR: Version mismatch across manifests!");
    process.exit(1);
  }
  console.log("OK: All manifest versions match.");
  process.exit(0);
}

if (!/^\d+\.\d+\.\d+(-[a-zA-Z0-9.-]+)?$/.test(arg)) {
  console.error(`Invalid semver version: ${arg}`);
  process.exit(1);
}

pkg.version = arg;
tauri.version = arg;
const updatedCargo = cargoRaw.replace(/^version\s*=\s*"[^"]+"/m, `version = "${arg}"`);

fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + "\n", "utf8");
fs.writeFileSync(tauriPath, JSON.stringify(tauri, null, 2) + "\n", "utf8");
fs.writeFileSync(cargoPath, updatedCargo, "utf8");
console.log(`Synchronized all manifests to version ${arg}`);
