// The names in Rust are stable asset IDs. All artwork is Keyline Rounded.
import { readFileSync, writeFileSync } from 'node:fs';
import sharp from 'sharp';
import { icons } from '@iconify-json/keyline-icons';
const aliases = JSON.parse(readFileSync(new URL('./keyline.json', import.meta.url)));
for (const [name, id] of Object.entries(aliases)) {
  const { body } = icons.icons[id];
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">' + body + '</svg>\n';
  writeFileSync(new URL('./assets/icons/' + name + '.svg', import.meta.url), svg);
  if (['PreviousIcon', 'PlayIcon', 'PauseIcon', 'NextIcon'].includes(name)) {
    const white = svg.replaceAll('currentColor', '#fff');
    const png = await sharp(Buffer.from(white), { density: 384 }).resize(128).png().toBuffer();
    writeFileSync(new URL('./assets/taskbar/' + name + '.png', import.meta.url), png);
  }
}
