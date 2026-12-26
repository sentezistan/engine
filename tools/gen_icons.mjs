// Rasterizes data/brand/*.svg into the PNG and ICO files named in data/brand/brand.toml.
// Usage: npm i sharp (anywhere), then NODE_PATH=<dir>/node_modules node tools/gen_icons.mjs
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";

const sharp = createRequire(import.meta.url)("sharp");
const root = new URL("..", import.meta.url).pathname;
const toml = readFileSync(root + "data/brand/brand.toml", "utf8");
const value = (key) => JSON.parse(toml.match(new RegExp(`^${key} = (.+)$`, "m"))[1]);

const logo = (svg, px) =>
  sharp(readFileSync(root + svg))
    .resize(px, px)
    .png()
    .toBuffer();

const logoPx = value("logo_px");
writeFileSync(root + value("logo_on_dark"), await logo(value("on_dark_svg"), logoPx));
writeFileSync(root + value("logo_on_light"), await logo(value("on_light_svg"), logoPx));

async function dib(size) {
  const edge = Math.max(1, value("edge_width") * size);
  const tile = Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}">` +
      `<rect x="${edge / 2}" y="${edge / 2}" width="${size - edge}" height="${size - edge}" ` +
      `rx="${value("radius") * size}" fill="${value("color")}" stroke="${value("edge_color")}" stroke-width="${edge}"/></svg>`,
  );
  const inner = Math.round(value("logo_scale") * size);
  const rgba = await sharp(tile)
    .composite([{ input: await logo(value("on_dark_svg"), inner), gravity: "centre" }])
    .ensureAlpha()
    .raw()
    .toBuffer();
  const maskRow = Math.ceil(size / 32) * 4;
  const out = Buffer.alloc(40 + size * size * 4 + maskRow * size);
  out.writeUInt32LE(40, 0);
  out.writeInt32LE(size, 4);
  out.writeInt32LE(size * 2, 8);
  out.writeUInt16LE(1, 12);
  out.writeUInt16LE(32, 14);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const s = (y * size + x) * 4;
      const d = 40 + ((size - 1 - y) * size + x) * 4;
      out.set([rgba[s + 2], rgba[s + 1], rgba[s], rgba[s + 3]], d);
    }
  return out;
}

const sizes = value("sizes");
const images = await Promise.all(sizes.map(dib));
const header = Buffer.alloc(6 + 16 * sizes.length);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(sizes.length, 4);
let offset = header.length;
sizes.forEach((size, i) => {
  const at = 6 + 16 * i;
  header.writeUInt8(size % 256, at);
  header.writeUInt8(size % 256, at + 1);
  header.writeUInt16LE(1, at + 4);
  header.writeUInt16LE(32, at + 6);
  header.writeUInt32LE(images[i].length, at + 8);
  header.writeUInt32LE(offset, at + 12);
  offset += images[i].length;
});
writeFileSync(root + value("app_icon"), Buffer.concat([header, ...images]));
