// Factual map locations for the Treasure Map mod for worldsmith by worldsmithh.
import { readFile, writeFile } from 'node:fs/promises';

const map = 'https://jeanropke.github.io/GTAVIMap/';
const openMap = 'https://fbritoferreira.github.io/gta6/';
const collections = [
  ['literature', 'native-magazine-collections', 'native_reading_collectibles', 92],
  ['book-swaps', 'native-book-swaps', 'native_book_swaps', 7],
  ['watches', 'native-luxury-watches', 'native_luxury_watches', 39],
  ['underwater', 'native-scanning-collections', 'native_underwater_discoveries', 33],
  ['flamingos', 'native-cocaine-flamingos', 'native_cocaine_flamingos', 125],
  ['waink-landmarks', 'native-scanning-collections', 'native_waink_landmarks', 31],
  ['waink-curiosities', 'native-scanning-collections', 'native_waink_curiosities', 35],
  ['waink-sculptures', 'native-scanning-collections', 'native_waink_sculptures', 23],
  ['waink-billboards', 'native-scanning-collections', 'native_waink_peewees_billboards', 4],
  ['waink-tags', 'native-scanning-collections', 'native_waink_no_flusher_tags', 15],
  ['ahol', 'native-scanning-collections', 'native_ahol_street_art', 112],
];

async function getJson(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${response.status} ${url}`);
  return response.json();
}

function table(rows, sources, progress) {
  const ids = new Set();
  const lines = rows.map(({ category, id, en, pt, x, y, z }) => {
    const key = `${category}/${id}`;
    if (ids.has(key)) throw new Error(`Duplicate location ${key}`);
    ids.add(key);
    if (![x, y].every(n => Number.isFinite(n) && Math.abs(n) < 16384) || (z != null && !Number.isFinite(z))) {
      throw new Error(`Invalid coordinates for ${key}`);
    }
    if (!en || !pt || [en, pt].some(name => /[\t\r\n]/.test(name))) throw new Error(`Invalid label for ${key}`);
    const progressId = progress.get(key) ?? '';
    progress.delete(key);
    return [category, id, en, pt, x.toFixed(3), y.toFixed(3), z?.toFixed(3) ?? '', progressId].join('\t');
  });
  return [...sources.map(source => `# ${source}`), 'category\tid\tname_en\tname_pt_BR\tx\ty\tz\tprogress_id', ...lines, ''].join('\n');
}

const sources = [...new Set(collections.map(([, file]) => file))];
const [en, pt, bottlesData, ...datasets] = await Promise.all([
  getJson(`${map}locales/en.json`),
  getJson(`${map}locales/pt.json`),
  getJson(`${openMap}data/locations.json`),
  ...sources.map(file => getJson(`${map}data/gtavi/${file}.json`)),
]);
const groups = new Map(datasets.flat().map(group => [group.key, group]));
const pointsByCategory = new Map();

for (const [category, , groupKey, expected] of collections) {
  const group = groups.get(groupKey);
  if (group?.markers.length !== expected) {
    throw new Error(`${category}: expected ${expected} locations, received ${group?.markers.length ?? 0}`);
  }
  if (category === 'literature') {
    const titles = new Set(group.markers.map(point => point.key.replace(/_\d+$/, '')));
    if (titles.size !== 27) throw new Error(`Expected 27 reading titles, received ${titles.size}`);
  }
  const points = group.markers.map((point, index) => {
    const id = point.key;
    const nativeName = lookup => lookup[`base.${id}.name`];
    const defaultName = lookup => lookup[`base.${groupKey}.marker_name`] ?? lookup[`base.${groupKey}.name`];
    const title = nativeName(en) ?? defaultName(en);
    const localTitle = nativeName(pt) ?? (nativeName(en) ? title : defaultName(pt));
    if (!title || !localTitle) throw new Error(`Missing label for ${id}`);
    const addIndex = !nativeName(en) || category === 'ahol' || category === 'literature';
    const number = category === 'literature' ? Number(id.match(/\d+$/)[0]) : index + 1;
    const suffix = addIndex ? ` #${number}` : '';
    return { category, id, en: `${title}${suffix}`, pt: `${localTitle}${suffix}`, x: point.x, y: point.y, z: point.z };
  });
  pointsByCategory.set(category, points);
}

const bottles = bottlesData.filter(point => point.kind === 'bottle').sort((a, b) => a.id.localeCompare(b.id));
if (bottles.length !== 6) throw new Error(`Expected six bottle locations, received ${bottles.length}`);
pointsByCategory.set('bottles', bottles.map((point, index) => ({
  category: 'bottles', id: point.id,
  en: `Message in a bottle #${index + 1}`, pt: `Mensagem em garrafa #${index + 1}`,
  // Inverse of the Open GTA 6 Map documented game-to-map conversion.
  x: point.x * 32 - 16384, y: 16384 - point.y * 32, z: null,
})));

const attribution = 'Location data and EN/PT names by GTAVIMap (jeanropke), https://jeanropke.github.io/GTAVIMap/ .';
const literature = ['literature', 'book-swaps', 'watches', 'bottles', 'underwater'];
const waink = ['flamingos', 'waink-landmarks', 'waink-curiosities', 'waink-sculptures', 'waink-billboards', 'waink-tags', 'ahol'];
const verified = await readFile(new URL('collectible-progress.tsv', import.meta.url), 'utf8');
const progress = new Map();
for (const line of verified.split(/\r?\n/)) {
  if (!line || line.startsWith('#') || line === 'category\tid\tprogress_id') continue;
  const [category, id, hash, ...rest] = line.split('\t');
  const key = `${category}/${id}`;
  if (!category || !id || !/^[a-f0-9]{8}$/.test(hash) || rest.length || progress.has(key)) {
    throw new Error(`Invalid progress association ${line}`);
  }
  progress.set(key, hash);
}
const readingTable = table(literature.flatMap(key => pointsByCategory.get(key)), [
  attribution,
  'Bottle coordinates from Open GTA 6 Map (fbritoferreira and contributors), https://github.com/fbritoferreira/gta6 , CC BY 4.0 https://creativecommons.org/licenses/by/4.0/ . Converted from the map grid to game metres and given EN/PT display names.',
  'Counts refer to map spots, including alternative locations. The bottle source does not give elevation.',
], progress);
const scanTable = table(waink.flatMap(key => pointsByCategory.get(key)), [attribution], progress);
if (progress.size) throw new Error(`Catalog locations missing for ${[...progress.keys()].join(', ')}`);
await Promise.all([
  writeFile(new URL('collectibles-literature.tsv', import.meta.url), readingTable, 'utf8'),
  writeFile(new URL('collectibles-waink.tsv', import.meta.url), scanTable, 'utf8'),
]);
console.log([...pointsByCategory].map(([category, points]) => `${category}: ${points.length}`).join('\n'));
