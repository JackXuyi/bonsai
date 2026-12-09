#!/usr/bin/env node
/**
 * CI helper: validate TAURI updater private key and write it for tauri-action.
 *
 * Env in:
 *   RAW_KEY   — GitHub secret TAURI_SIGNING_PRIVATE_KEY (base64 of minisign secret)
 *   RAW_PASS  — optional password (may be empty)
 *   RUNNER_TEMP / GITHUB_ENV — provided by Actions
 *
 * Writes key file without trailing newline (ASCII 10 breaks minisign decode),
 * appends TAURI_SIGNING_PRIVATE_KEY(+_PASSWORD) to GITHUB_ENV.
 *
 * Pure Node so Windows default pwsh and macOS bash both work — no shell: bash.
 */
import fs from "node:fs";
import path from "node:path";
import process from "node:process";

function fail(msg) {
  console.error(`::error::${msg}`);
  process.exit(1);
}

const raw = process.env.RAW_KEY ?? "";
if (!raw.trim()) {
  fail(
    "TAURI_SIGNING_PRIVATE_KEY secret is empty. Set it to the full contents of .secrets/tauri-updater.key",
  );
}

const cleaned = raw.replace(/\s+/g, "");
let decoded;
try {
  decoded = Buffer.from(cleaned, "base64").toString("utf8");
} catch (e) {
  fail(`TAURI_SIGNING_PRIVATE_KEY base64 decode failed: ${e}`);
}

// Buffer.from base64 is lenient; reject garbage that doesn't round-trip-ish
if (!cleaned || Buffer.from(cleaned, "base64").length === 0) {
  fail("TAURI_SIGNING_PRIVATE_KEY base64 decode failed: empty result");
}

if (!decoded.includes("secret key")) {
  fail(
    "Decoded key missing 'secret key' — upload the .key private file, not the pubkey.",
  );
}

const tempRoot = process.env.RUNNER_TEMP || process.env.TMPDIR || "/tmp";
const keyPath = path.join(tempRoot, "tauri-updater.key");
// no trailing \\n — avoids "Invalid symbol 10, offset …"
fs.writeFileSync(keyPath, cleaned, { encoding: "utf8" });

const githubEnv = process.env.GITHUB_ENV;
if (!githubEnv) {
  fail("GITHUB_ENV is not set (not running inside GitHub Actions?)");
}

const pass = process.env.RAW_PASS ?? "";
fs.appendFileSync(
  githubEnv,
  `TAURI_SIGNING_PRIVATE_KEY=${keyPath}\nTAURI_SIGNING_PRIVATE_KEY_PASSWORD=${pass}\n`,
  { encoding: "utf8" },
);

console.log("updater private key format OK");
