#!/usr/bin/env node
/**
 * Rebuild the Android launcher icons from src-tauri/icons/icon-source.svg.
 *
 * `pnpm tauri icon` generates every other platform from that file, but for Android it writes a
 * flat background colour plus the whole artwork as the foreground. The launcher then masks the
 * artwork a second time and the rounded tile shows up inside the mask, which looks wrong.
 *
 * Android wants the two layers apart: a background that fills the mask and a glyph sized for the
 * safe zone. This script produces exactly that. Run it after every `tauri icon`.
 *
 *   node scripts/android-icons.mjs
 */

import { Resvg } from '@resvg/resvg-js';
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const source = join(root, 'src-tauri/icons/icon-source.svg');
const res = join(root, 'src-tauri/gen/android/app/src/main/res');

// Legacy launcher icon sizes, in dp.
const LEGACY = { mdpi: 48, hdpi: 72, xhdpi: 96, xxhdpi: 144, xxxhdpi: 192 };
// Adaptive layers are 108dp with the outer 18dp reserved for the mask.
const LAYER = { mdpi: 108, hdpi: 162, xhdpi: 216, xxhdpi: 324, xxxhdpi: 432 };
// The glyph has to sit inside the 72dp safe zone of the 108dp layer.
const GLYPH_SCALE_FOR_LAYER = 0.64;

const svg = readFileSync(source, 'utf8');

/** Drop a whole top-level group, keeping the surrounding document valid. */
function without(id, markup) {
  const pattern = new RegExp(`\\n  <g id="${id}"[\\s\\S]*?</g>`, 'g');
  return markup.replace(pattern, '');
}

/** Rewrite the glyph group's scale while it stays centred on the canvas. */
function withGlyphScale(scale, markup) {
  return markup.replace(
    /(<g id="glyph"[^>]*?)scale\([\d.]+\)/,
    `$1scale(${scale})`,
  );
}

const backgroundOnly = without('glyph', svg);
const glyphOnly = withGlyphScale(
  GLYPH_SCALE_FOR_LAYER,
  without('background', svg),
);

function render(markup, px) {
  const png = new Resvg(markup, {
    fitTo: { mode: 'width', value: px },
  }).render();
  return png.asPng();
}

function write(path, data) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, data);
}

if (!existsSync(res)) {
  console.error(
    `No Android project at ${res}. Run \`pnpm tauri android init\` first.`,
  );
  process.exit(1);
}

for (const [density, px] of Object.entries(LEGACY)) {
  const dir = join(res, `mipmap-${density}`);
  const legacy = render(svg, px);
  write(join(dir, 'ic_launcher.png'), legacy);
  write(join(dir, 'ic_launcher_round.png'), legacy);
}

for (const [density, px] of Object.entries(LAYER)) {
  const dir = join(res, `mipmap-${density}`);
  write(join(dir, 'ic_launcher_bg.png'), render(backgroundOnly, px));
  write(join(dir, 'ic_launcher_foreground.png'), render(glyphOnly, px));
}

// ldpi predates the densities above and only ships the square icon. The two 512px store
// icons ship alongside the launcher icons but no longer come from `tauri icon` on their own.
write(join(res, 'mipmap-ldpi', 'ic_launcher.png'), render(svg, 36));
for (const name of ['ic_launcher-web.png', 'playstore-icon.png']) {
  write(join(res, name), render(svg, 512));
}

for (const name of ['ic_launcher.xml', 'ic_launcher_round.xml']) {
  const path = join(res, 'mipmap-anydpi-v26', name);
  if (!existsSync(path)) continue;
  write(
    path,
    `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_bg"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
</adaptive-icon>
`,
  );
}

console.log('Android launcher icons rebuilt from icon-source.svg');
