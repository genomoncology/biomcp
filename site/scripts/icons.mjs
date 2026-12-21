// Makes the site's icons from the brand mark: the mark, unchanged, centered on a purple tile.
//   public/favicon.svg            browser tabs
//   public/favicon.ico            browsers that ask for it by name (16, 32 and 48 px)
//   public/apple-touch-icon.png   phone home screens (180 px, square and opaque: the phone rounds it)
// Run it after a brand change and commit the three files:
//   npm run icons
import fs from 'node:fs';
import sharp from 'sharp';

const TILE = '#5B21B6';
const SCALE = 0.76;

// The drawing spans 24 to 232 across and 16 to 224 down in its 256 px box, so its middle is 128, 120.
const mark = fs.readFileSync('src/assets/biomcp-mark-dark.svg', 'utf8').match(/<svg [^>]*viewBox="0 0 256 256"[^>]*>([\s\S]*)<\/svg>/)[1];
const tile = (radius) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><rect width="256" height="256" rx="${radius}" fill="${TILE}"/>` +
  `<g transform="translate(128 128) scale(${SCALE}) translate(-128 -120)">${mark}</g></svg>\n`;
// Drawn at the size asked for, so no edge is blurred by shrinking a larger picture.
const png = (svg, size) => sharp(Buffer.from(svg), { density: (72 * size) / 256 }).resize(size, size).png({ compressionLevel: 9 });

// An .ico file is a 6-byte header, one 16-byte entry for each picture, then the pictures.
function ico(pictures) {
  const header = Buffer.alloc(6 + 16 * pictures.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(pictures.length, 4);
  let offset = header.length;
  pictures.forEach(({ size, data }, i) => {
    const at = 6 + 16 * i;
    header.writeUInt8(size, at);
    header.writeUInt8(size, at + 1);
    header.writeUInt16LE(1, at + 4);
    header.writeUInt16LE(32, at + 6);
    header.writeUInt32LE(data.length, at + 8);
    header.writeUInt32LE(offset, at + 12);
    offset += data.length;
  });
  return Buffer.concat([header, ...pictures.map((p) => p.data)]);
}

const rounded = tile(56);
fs.writeFileSync('public/favicon.svg', rounded);
fs.writeFileSync('public/favicon.ico', ico(await Promise.all([16, 32, 48].map(async (size) => ({ size, data: await png(rounded, size).toBuffer() })))));
await png(tile(0), 180).flatten({ background: TILE }).toFile('public/apple-touch-icon.png');
console.log('wrote public/favicon.svg, public/favicon.ico and public/apple-touch-icon.png');
