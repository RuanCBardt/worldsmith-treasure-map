// Treasure Map data for worldsmith by worldsmithh. See README.md for source credits.
import { randomUUID } from 'node:crypto';
import { readFile, rename, rm, writeFile } from 'node:fs/promises';

const source = 'https://jeanropke.github.io/GTAVIMap/';
const knownHashesUrl = 'https://raw.githubusercontent.com/NotHGM/gta6-hash-database/main/data/save/collectibles.tsv';
const labelsPath = new URL('collectible-text-keys.tsv', import.meta.url);
const hashPattern = /^[0-9a-f]{8}$/;
const sourceLocales = {
  en: 'en', fr: 'fr', de: 'de', it: 'it', es: 'es-ES', 'pt-BR': 'pt', pl: 'pl', ru: 'ru', ko: 'ko',
  'zh-TW': 'zh-Hant', ja: 'ja', 'es-MX': 'es-419', 'zh-CN': 'zh-Hans',
};
const columnNames = [
  'id', 'set', 'name', 'x', 'y', 'z', 'locale_key', 'set_locale_key', 'set_pt_BR', 'name_pt_BR',
];

async function fetchText(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`${url} returned HTTP ${response.status}`);
  return response.text();
}

async function fetchPlaceToSaveId() {
  const page = await fetchText(source);
  const bundlePath = page.match(/src="\.\/(assets\/index-[\w-]+\.js)"/)?.[1];
  if (!bundlePath) throw new Error('GTAVIMap’s application asset was not found');
  const bundle = await fetchText(new URL(bundlePath, source));
  const indexPath = bundle.match(/\.\/(gtavi-save-index-[\w-]+\.js)/)?.[1];
  if (!indexPath) throw new Error('GTAVIMap’s collectible save index was not found');
  const index = await fetchText(new URL(`assets/${indexPath}`, source));
  const data = index.match(/JSON\.parse\(`(\{"native_cards_[^`]+)\`\)/)?.[1];
  if (!data) throw new Error('GTAVIMap’s collectible save index has an unfamiliar format');
  return JSON.parse(data);
}

async function loadTextKeys() {
  let text;
  try {
    text = await readFile(labelsPath, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return new Map();
    throw error;
  }

  const [header, ...lines] = text.replace(/\r?\n$/, '').split(/\r?\n/);
  if (header !== 'id\tlocale_key\tset_locale_key') throw new Error('Invalid text key table header');
  const labels = new Map();
  for (const line of lines) {
    const [id, card, set, ...rest] = line.split('\t');
    if (rest.length || !hashPattern.test(id) || labels.has(id)
        || ![card, set].every((key) => key === '' || hashPattern.test(key))) {
      throw new Error(`Invalid text key table row for ${id}`);
    }
    labels.set(id, { card, set });
  }
  return labels;
}

function label(translation, key) {
  const value = translation[`base.${key}.name`];
  if (typeof value !== 'string' || !value.trim() || /[\t\r\n]/.test(value)) {
    throw new Error(`Missing or invalid display name for ${key}`);
  }
  return value;
}

function buildRows(sets, places, english, portuguese, knownHashesText, labels) {
  const hashes = new Set(knownHashesText.split(/\r?\n/).flatMap((line) => {
    const [id, , category] = line.split('\t');
    return category === 'collectible cards' ? [id] : [];
  }));
  if (sets.length !== 18 || hashes.size !== 480) throw new Error('Unexpected card catalog size');

  const seenPlaces = new Set();
  const seenCards = new Map();
  const rows = [];
  for (const set of sets) {
    const setName = label(english, set.key);
    const setNamePt = label(portuguese, set.key);
    const setCards = new Set();
    for (const marker of set.markers) {
      const id = places[set.key]?.[marker.key];
      if (!hashes.has(id) || seenPlaces.has(marker.key)
          || ![marker.x, marker.y, marker.z].every(Number.isFinite)) {
        throw new Error(`Invalid position record for ${marker.key}`);
      }
      const name = label(english, marker.key);
      const namePt = label(portuguese, marker.key);
      const identity = `${set.key}\t${name}\t${namePt}`;
      if (seenCards.has(id) && seenCards.get(id) !== identity) {
        throw new Error(`Conflicting display names for card ${id}`);
      }
      const keys = labels.get(id);
      seenCards.set(id, identity);
      seenPlaces.add(marker.key);
      setCards.add(id);
      rows.push([id, setName, name, marker.x, marker.y, marker.z,
        keys?.card ?? '', keys?.set ?? '', setNamePt, namePt]);
    }
    if (setCards.size !== set.collectionSize) throw new Error(`Card count mismatch for ${set.key}`);
  }
  if (seenCards.size !== hashes.size) throw new Error('The catalog does not cover all known cards');
  for (const id of labels.keys()) {
    if (!hashes.has(id)) throw new Error(`Unknown card in the text key table: ${id}`);
  }
  rows.sort((a, b) => a[1].localeCompare(b[1], 'en') || a[2].localeCompare(b[2], 'en'));
  return rows;
}

function buildLocalizedRows(sets, places, translations) {
  return Object.entries(translations).flatMap(([locale, translation]) => {
    const cards = new Map();
    for (const set of sets) {
      const setName = label(translation, set.key);
      for (const marker of set.markers) {
        const id = places[set.key][marker.key];
        const name = label(translation, marker.key);
        const existing = cards.get(id);
        if (existing && (existing[2] !== setName || existing[3] !== name)) {
          throw new Error(`Conflicting display names for ${id} in ${locale}`);
        }
        cards.set(id, [locale, id, setName, name]);
      }
    }
    return [...cards.values()];
  });
}

async function writeTable(filename, header, rows) {
  const destination = new URL(filename, import.meta.url);
  const tsv = [header, ...rows].map((row) => row.join('\t')).join('\n') + '\n';
  const tempPath = new URL(`${filename}-${randomUUID()}.tmp`, import.meta.url);
  try {
    await writeFile(tempPath, tsv, { encoding: 'utf8', flag: 'wx' });
    await rename(tempPath, destination);
  } finally {
    await rm(tempPath, { force: true });
  }
}

async function main() {
  const locales = Object.entries(sourceLocales).map(async ([locale, sourceLocale]) => {
    const json = await fetchText(new URL(`locales/${sourceLocale}.json`, source));
    return [locale, JSON.parse(json)];
  });
  const [setsJson, places, hashes, labels, localized] = await Promise.all([
    fetchText(new URL('data/gtavi/native-collectible-cards.json', source)),
    fetchPlaceToSaveId(),
    fetchText(knownHashesUrl),
    loadTextKeys(),
    Promise.all(locales),
  ]);
  const sets = JSON.parse(setsJson);
  const names = Object.fromEntries(localized);
  const rows = buildRows(sets, places, names.en, names['pt-BR'], hashes, labels);
  const localizedRows = buildLocalizedRows(sets, places, names);
  await writeTable('collectible-cards.tsv', columnNames, rows);
  await writeTable('collectible-cards-locales.tsv', ['locale', 'id', 'set', 'name'], localizedRows);
  console.log(`Exported ${rows.length} locations and ${localizedRows.length} names in ${localized.length} languages.`);
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
