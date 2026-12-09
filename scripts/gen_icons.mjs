// Generate app / tray icons from the Concept A mark (assistant + growth).
//
// App icon: leaf-green tile + white glyph (Dock / bundle).
// Tray icon: white glyph on transparent (macOS menu bar; use as template).
//
//   pnpm icons
//
// Source of truth: src-tauri/icons/mark.svg

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync, mkdirSync, rmSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Resvg } from "@resvg/resvg-js";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");
const outDir = resolve(root, "src-tauri/icons");
const markPath = resolve(outDir, "mark.svg");

/** Matches frontend --leaf / brand green. */
const LEAF = "#4c8c2b";

function loadMark(fill = "#ffffff") {
  let svg = readFileSync(markPath, "utf8");
  // Bake fill so tray/app variants stay explicit.
  svg = svg.replaceAll('fill="#ffffff"', `fill="${fill}"`);
  return svg;
}

/** App tile: solid green square + white mark, with inner padding. */
function appSvg() {
  const mark = loadMark("#ffffff");
  const inner = mark
    .replace(/<svg[^>]*>/, "")
    .replace(/<\/svg>\s*$/, "")
    .replace(/<title[\s\S]*?<\/title>/, "");
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">
  <rect width="256" height="256" fill="${LEAF}"/>
  <g transform="translate(28 20) scale(0.78)">${inner}</g>
</svg>`;
}

/** Tray: white glyph only, padded for 16–18 pt menu bar. */
function traySvg() {
  const mark = loadMark("#ffffff");
  return mark.replace(
    /viewBox="0 0 256 256"/,
    'viewBox="-24 -16 304 288"'
  );
}

function renderPng(svg, size) {
  const resvg = new Resvg(svg, {
    fitTo: { mode: "width", value: size },
    background: "rgba(0,0,0,0)",
  });
  return resvg.render().asPng();
}

function writeIcon(file, svg, size) {
  const out = resolve(outDir, file);
  writeFileSync(out, renderPng(svg, size));
  console.log(`wrote ${out} (${size}x${size})`);
}

mkdirSync(outDir, { recursive: true });

// Dock / bundle master — `tauri icon` derives .icns / .ico / sized PNGs.
// Only shipping a lone 1024 PNG makes macOS bundle fail with
// `No matching IconType` (needs a real .icns layer set).
writeIcon("icon.png", appSvg(), 1024);

// macOS menu-bar tray: white silhouette, transparent ground (not from tauri icon).
writeIcon("tray.png", traySvg(), 64);

const sourcePng = resolve(outDir, "icon.png");
const tauri = spawnSync(
  "pnpm",
  ["tauri", "icon", sourcePng, "-o", outDir],
  { cwd: root, encoding: "utf8", shell: process.platform === "win32" }
);
if (tauri.status !== 0) {
  console.error(tauri.stderr || tauri.stdout);
  process.exit(tauri.status ?? 1);
}

// `tauri icon` also emits iOS/Android/Appx assets we don't ship; drop them.
for (const name of [
  "ios",
  "android",
  "StoreLogo.png",
  "Square30x30Logo.png",
  "Square44x44Logo.png",
  "Square71x71Logo.png",
  "Square89x89Logo.png",
  "Square107x107Logo.png",
  "Square142x142Logo.png",
  "Square150x150Logo.png",
  "Square284x284Logo.png",
  "Square310x310Logo.png",
]) {
  rmSync(resolve(outDir, name), { recursive: true, force: true });
}

// Tray must survive `tauri icon` overwriting neighbors; rewrite last.
writeIcon("tray.png", traySvg(), 64);
console.log("bundle icons ready (icns/ico/png sizes)");
