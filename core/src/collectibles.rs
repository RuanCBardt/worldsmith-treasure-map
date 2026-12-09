// worldsmith by worldsmithh and the worldsmith contributors (GPL-3.0-or-later). See NOTICE.md.

use crate::locate::Game;
use crate::mem::{ptr_ok, read, read_bytes};
use crate::scriptthread::{
    GET_ENTITY_COORDS, GET_ID_OF_THIS_THREAD, GET_WAYPOINT_COORDS, IS_WAYPOINT_ACTIVE,
    PLAYER_PED_ID, native, to_v3, v3,
};
use crate::shape::Act;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Write;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const PAGE: usize = 500;
const CARDS: usize = PAGE + 1;
const SETS: usize = PAGE + 2;
const CARD_SET_LAST: usize = SETS + 63;
const LAYERS: usize = CARD_SET_LAST + 1;
pub const LAST: usize = LAYERS + EXTRA_KEYS.len() - 1;
pub const ACTION: usize = 271;

const SHOW: u64 = 0;
const CATEGORY: u64 = 1;
const MISSING: u64 = 2;
const COMPLETE: u64 = 3;
const SET: u64 = 2 << 32;
const CARD: u64 = 3 << 32;
const LAYER: u64 = 4 << 32;
const SHOW_LAYER: u64 = 5 << 32;
const LAYER_COMPLETE: u64 = 6;
const FLAMINGOS: usize = 5;
const LITERATURE: usize = 1;
const FLAMINGO_LINKS: &str = "flamingo-progress-locations.tsv";

const EXTRA_KEYS: [&str; 12] = [
    "literature",
    "book-swaps",
    "watches",
    "bottles",
    "flamingos",
    "waink-landmarks",
    "waink-curiosities",
    "waink-sculptures",
    "waink-billboards",
    "waink-tags",
    "ahol",
    "underwater",
];
const DATA_FILES: [&str; 2] = ["collectibles-literature.tsv", "collectibles-waink.tsv"];

// The collectible map style is visible on the pause map. Ambient card pickups use a
// different base style whose inherited visibility excludes the pause map.
const MAP_STYLE: u64 = 0xDE4F_6F5C;
const CARD_SPRITE: u64 = 0xE731_E022;
const CARD_CATEGORY_LABEL: u64 = 0x35FA_3557;
const COLLECTIBLE_LABEL: u64 = 0x0616_8B38;
const BOOK_SPRITE: u64 = 0x41CA_9950;
const WATCH_SPRITE: u64 = 0x4979_802D;
const BOTTLE_SPRITE: u64 = 0x66E2_5AD0;
const PHOTO_SPRITE: u64 = 0xA4B3_2D50;
const DIVE_SPRITE: u64 = 0xF0FE_EE5C;
const PACKAGE_SPRITE: u64 = 0x4153_12ED;
const ADD_BLIP: u64 = 0x0969_2FFD_AAB2_62AC;
const SET_SPRITE: u64 = 0xF812_ADA3_8B08_B2CD;
const SET_BLIP_TEXT: u64 = 0xDDBB_343E_2839_E45E;
const BLIP_EXISTS: u64 = 0xBF7F_4C4E_327D_05E8;
const REMOVE_BLIP: u64 = 0xB855_5AB5_0D3C_3625;
const PLAYER_ADD_ROUTE_TO_COORD: u64 = 0x6D02_8598_F91F_EBEC;
const TEXT_EXISTS: u64 = 0x8BA6_C1B4_5C84_9525;
const GET_GAME_LANGUAGE: u64 = 0x397C_A033_246E_825A;
const COLLECTABLE_GET_CATEGORY: u64 = 0xE5A1_6109_8DA2_AD0D;
const COLLECTABLE_GET_NUM_FOUND: u64 = 0xB2C3_7E96_07C2_C225;
const COLLECTABLE_GET_TIME_FOUND: u64 = 0x6D7D_3C8D_8C39_5577;
const IS_THREAD_ACTIVE: u64 = 0x2705_9BE8_B916_51C9;
// The Xbox Series 1.0.2.1 map app sets this byte on open and clears it on close.
const MAP_VISIT_TRACKING: u64 = 0x098F_8088;
const COLLECTIBLE_MANAGER: u64 = 0x09DC_62B8;
const GAME_LANGUAGES: [&str; 13] = [
    "en", "fr", "de", "it", "es", "pt-BR", "pl", "ru", "ko", "zh-TW", "ja", "es-MX", "zh-CN",
];
const REGIONAL_LANGUAGES: &[(&str, &str)] = &[
    ("pt", "pt-BR"),
    ("es-es", "es"),
    ("es-419", "es-MX"),
    ("zh", "zh-CN"),
    ("zh-hans", "zh-CN"),
    ("zh-hant", "zh-TW"),
];
const PINS_PER_TICK: usize = 8;
const CHECKS_PER_TICK: usize = 32;
const PROGRESS_INTERVAL: Duration = Duration::from_secs(1);

struct Spot {
    progress_id: Option<u32>,
    layer: usize,
    name: String,
    name_pt: Option<String>,
    label_hash: u32,
    at: [f32; 3],
}

struct Set {
    name: String,
    name_pt: Option<String>,
    spots: Vec<usize>,
    ids: Vec<u32>,
}

#[derive(Default)]
struct Catalog {
    sets: Vec<Set>,
    spots: Vec<Spot>,
    ids: Vec<u32>,
    extra: [Vec<usize>; EXTRA_KEYS.len()],
    progress_ids: Vec<u32>,
    literature_ids: HashSet<u32>,
}

#[derive(Default)]
struct MapPins {
    owner: u32,
    revision: Option<(usize, u32)>,
    handles: HashMap<usize, u32>,
    changes: VecDeque<usize>,
}

#[derive(Default)]
struct Progress {
    found: HashSet<u32>,
    revision: usize,
    scanned: HashSet<u32>,
    cursor: usize,
    resume_at: Option<Instant>,
    flamingos: HashMap<usize, u32>,
    literature: Option<LiteratureParts>,
}

struct Destination {
    spot: usize,
    sent: Option<Instant>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();
static COLLECTIBLE_MANAGER_SLOT: AtomicU64 = AtomicU64::new(0);
static ENABLED_LAYERS: AtomicU32 = AtomicU32::new(0);
static GAME_LANGUAGE: OnceLock<&str> = OnceLock::new();
static PINS: std::sync::LazyLock<Mutex<MapPins>> =
    std::sync::LazyLock::new(|| Mutex::new(MapPins::default()));
static PROGRESS: std::sync::LazyLock<Mutex<Progress>> =
    std::sync::LazyLock::new(|| Mutex::new(Progress {
        flamingos: read_flamingo_links(catalog()),
        ..Progress::default()
    }));
static DESTINATION: Mutex<Option<Destination>> = Mutex::new(None);

impl Catalog {
    fn parse(text: &str) -> Result<Self, usize> {
        let mut catalog = Self::default();
        let mut ids = HashSet::new();
        let mut positions = HashSet::new();
        for (line_no, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            if raw.trim().is_empty() || raw.starts_with('#') || raw.starts_with("id\t") {
                continue;
            }
            let line = line_no + 1;
            let fields: Vec<_> = raw.split('\t').map(str::trim).collect();
            let [id, set, name, x, y, z, rest @ ..] = fields.as_slice() else {
                return Err(line);
            };
            let hash = |s: &str| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok();
            let text = |i: usize| rest.get(i).filter(|s| !s.is_empty()).map(|s| s.to_string());
            let coord = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
            let id = hash(id).filter(|&id| id != 0).ok_or(line)?;
            let at = [
                coord(x).ok_or(line)?,
                coord(y).ok_or(line)?,
                if z.is_empty() {
                    0.0
                } else {
                    coord(z).ok_or(line)?
                },
            ];
            if set.is_empty() || name.is_empty() || catalog.spots.len() >= 4096 {
                return Err(line);
            }
            if !positions.insert((id, at.map(f32::to_bits))) {
                continue;
            }
            let set_index = catalog
                .sets
                .iter()
                .position(|group| group.name == *set)
                .unwrap_or(catalog.sets.len());
            if set_index > CARD_SET_LAST - SETS {
                return Err(line);
            }
            if set_index == catalog.sets.len() {
                catalog.sets.push(Set {
                    name: set.to_string(),
                    name_pt: text(2),
                    spots: Vec::new(),
                    ids: Vec::new(),
                });
            }
            let group = &mut catalog.sets[set_index];
            group.spots.push(catalog.spots.len());
            if ids.insert(id) {
                catalog.ids.push(id);
            }
            if !group.ids.contains(&id) {
                group.ids.push(id);
            }
            catalog.spots.push(Spot {
                progress_id: Some(id),
                layer: 0,
                name: name.to_string(),
                name_pt: text(3),
                label_hash: rest.first().and_then(|s| hash(s)).unwrap_or(0),
                at,
            });
        }
        catalog.progress_ids.clone_from(&catalog.ids);
        Ok(catalog)
    }

    fn append_extra(&mut self, text: &str) -> Result<(), usize> {
        let mut rows = Vec::new();
        let mut seen = HashSet::new();
        for (index, row) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            if row.trim().is_empty() || row.starts_with('#') || row.starts_with("category\t") {
                continue;
            }
            let line = index + 1;
            let fields: Vec<_> = row.split('\t').map(str::trim).collect();
            let [category, id, name, portuguese, x, y, z, progress] = fields.as_slice() else {
                return Err(line);
            };
            let layer = EXTRA_KEYS
                .iter()
                .position(|key| key == category)
                .ok_or(line)?
                + 1;
            if id.is_empty() || name.is_empty() || !seen.insert((layer, *id)) {
                return Err(line);
            }
            let coord = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
            let at = [
                coord(x).ok_or(line)?,
                coord(y).ok_or(line)?,
                if z.is_empty() {
                    0.0
                } else {
                    coord(z).ok_or(line)?
                },
            ];
            let progress_id = if progress.is_empty() {
                None
            } else {
                Some(
                    u32::from_str_radix(progress, 16)
                        .ok()
                        .filter(|&id| id != 0)
                        .ok_or(line)?,
                )
            };
            rows.push(Spot {
                progress_id,
                layer,
                name: name.to_string(),
                name_pt: (!portuguese.is_empty()).then(|| portuguese.to_string()),
                label_hash: 0,
                at,
            });
        }
        for spot in rows {
            self.extra[spot.layer - 1].push(self.spots.len());
            if let Some(id) = spot.progress_id {
                if spot.layer == LITERATURE {
                    self.literature_ids.insert(id);
                }
                if !self.progress_ids.contains(&id) {
                    self.progress_ids.push(id);
                }
            }
            self.spots.push(spot);
        }
        Ok(())
    }
}

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        let mut catalog = match crate::props::data_text("collectible-cards.tsv") {
            Some(data) => Catalog::parse(&data).unwrap_or_else(|line| {
                crate::log!("collectibles: invalid collectible-cards.tsv at line {line}");
                Catalog::default()
            }),
            None => {
                crate::log!("collectibles: collectible-cards.tsv not found");
                Catalog::default()
            }
        };
        for file in DATA_FILES {
            match crate::props::data_text(file) {
                Some(data) => {
                    if let Err(line) = catalog.append_extra(&data) {
                        crate::log!("collectibles: invalid {file} at line {line}");
                    }
                }
                None => crate::log!("collectibles: {file} not found"),
            }
        }
        if !catalog.extra[FLAMINGOS - 1].is_empty() {
            for &id in flamingo_ids() {
                if !catalog.progress_ids.contains(&id) {
                    catalog.progress_ids.push(id);
                }
            }
        }
        crate::log!(
            "collectibles: loaded {} total map spots",
            catalog.spots.len()
        );
        catalog
    })
}

pub(crate) fn load_catalog(g: &Game) {
    if g.build.name == "1.0.2.1" {
        COLLECTIBLE_MANAGER_SLOT.store(g.base + COLLECTIBLE_MANAGER, Ordering::Relaxed);
    }
    let _ = catalog();
}

struct LocalizedNames {
    set: String,
    card: String,
}

fn game_language() -> &'static str {
    GAME_LANGUAGE
        .get()
        .copied()
        .unwrap_or_else(crate::lang::code)
}

fn language_from_hash(hash: u32) -> Option<&'static str> {
    use crate::garage::joaat;

    // GET_CURRENT_LANGUAGE returns a locale hash on Xbox Series, such as
    // joaat("pt") or joaat("en"). Regional variants use the full locale tag.
    GAME_LANGUAGES
        .into_iter()
        .map(|code| (code, code))
        .chain(REGIONAL_LANGUAGES.iter().copied())
        .find_map(|(locale, code)| (joaat(&locale.to_ascii_lowercase()) == hash).then_some(code))
}

pub(crate) fn tr(key: &'static str) -> &'static str {
    crate::lang::for_code(game_language(), key)
}

pub(crate) fn map_open(g: &Game) -> bool {
    g.build.name == "1.0.2.1" && crate::mem::read::<u8>(g.base + MAP_VISIT_TRACKING) == Some(1)
}

fn localized(card_id: u32) -> Option<&'static LocalizedNames> {
    type ByLanguage = HashMap<String, HashMap<u32, LocalizedNames>>;
    static LOCALIZED: OnceLock<ByLanguage> = OnceLock::new();
    let lang = game_language();
    if lang == "en" {
        return None;
    }
    LOCALIZED
        .get_or_init(|| {
            let mut names = ByLanguage::new();
            let data = crate::props::data_text("collectible-cards-locales.tsv").unwrap_or_default();
            for line in data.lines() {
                let mut fields = line.split('\t');
                let (Some(lang), Some(id), Some(set), Some(card)) =
                    (fields.next(), fields.next(), fields.next(), fields.next())
                else {
                    continue;
                };
                let Ok(id) = u32::from_str_radix(id, 16) else {
                    continue;
                };
                if !set.is_empty() && !card.is_empty() && GAME_LANGUAGES.contains(&lang) {
                    names.entry(lang.into()).or_default().insert(
                        id,
                        LocalizedNames {
                            set: set.into(),
                            card: card.into(),
                        },
                    );
                }
            }
            names
        })
        .get(lang)?
        .get(&card_id)
}

fn fallback<'a>(english: &'a str, portuguese: Option<&'a str>) -> &'a str {
    if game_language() == "pt-BR" {
        portuguese.unwrap_or(english)
    } else {
        english
    }
}

fn set_name(set: &Set) -> &str {
    let local = set
        .spots
        .first()
        .and_then(|&spot| catalog().spots[spot].progress_id)
        .and_then(localized);
    local
        .map(|names| names.set.as_str())
        .unwrap_or_else(|| fallback(&set.name, set.name_pt.as_deref()))
}

fn layer_name(layer: usize) -> &'static str {
    match layer {
        1 => tr("Magazines, books and comics"),
        2 => tr("Book swaps"),
        3 => tr("Luxury watches"),
        4 => tr("Messages in bottles"),
        5 => tr("Cocaine flamingos"),
        6 => tr("WAiNK landmarks"),
        7 => tr("WAiNK curiosities"),
        8 => tr("WAiNK sculptures"),
        9 => tr("WAiNK Peewees billboards"),
        10 => tr("WAiNK No Flusher tags"),
        11 => tr("Ahol street art"),
        12 => tr("Underwater discoveries"),
        _ => tr("Collectible cards"),
    }
}

impl Spot {
    fn sprite(&self) -> u64 {
        match self.layer {
            0 => CARD_SPRITE,
            1 | 2 => BOOK_SPRITE,
            3 => WATCH_SPRITE,
            4 => BOTTLE_SPRITE,
            5 => PACKAGE_SPRITE,
            12 => DIVE_SPRITE,
            _ => PHOTO_SPRITE,
        }
    }
}

pub fn title(tag: usize) -> String {
    match tag {
        PAGE => tr("Collectibles").into(),
        CARDS => tr("Collectible cards").into(),
        LAYERS..=LAST => layer_name(tag - LAYERS + 1).into(),
        _ => catalog()
            .sets
            .get(tag - SETS)
            .map(set_name)
            .unwrap_or_default()
            .into(),
    }
}

pub fn back(tag: usize) -> Option<usize> {
    match tag {
        PAGE => None,
        CARDS | LAYERS..=LAST => Some(PAGE),
        _ => Some(CARDS),
    }
}

pub fn rows(_: &Game, tag: usize) -> Vec<(u64, String)> {
    let c = catalog();
    let progress = PROGRESS.lock().unwrap();
    let available = |index: usize| !progress.collected(index, &c.spots[index]);
    let ids: Vec<u64> = match tag {
        PAGE => {
            let mut ids = if c.sets.is_empty() {
                vec![MISSING]
            } else {
                vec![CATEGORY]
            };
            ids.extend(
                c.extra
                    .iter()
                    .enumerate()
                    .filter(|(_, spots)| !spots.is_empty())
                    .map(|(index, _)| LAYER | (index + 1) as u64),
            );
            ids
        }
        CARDS => std::iter::once(SHOW)
            .chain((0..c.sets.len()).map(|k| SET | k as u64))
            .collect(),
        LAYERS..=LAST => {
            let mut ids = vec![SHOW_LAYER | (tag - LAYERS + 1) as u64];
            ids.extend(
                c.extra[tag - LAYERS]
                    .iter()
                    .copied()
                    .filter(|&index| available(index))
                    .map(|index| CARD | index as u64),
            );
            if ids.len() == 1 {
                ids.push(LAYER_COMPLETE);
            }
            ids
        }
        _ => c
            .sets
            .get(tag - SETS)
            .into_iter()
            .flat_map(|s| &s.spots)
            .filter(|&&k| available(k))
            .map(|&k| CARD | k as u64)
            .collect(),
    };
    if tag >= SETS && ids.is_empty() {
        return vec![(COMPLETE, String::new())];
    }
    ids.into_iter().map(|id| (id, String::new())).collect()
}

pub fn label(id: u64, _: &str) -> String {
    let c = catalog();
    let index = id as u32 as usize;
    match id {
        SHOW => layer_toggle_label(0, tr("Show cards on map")),
        CATEGORY => format!(
            "{}  \u{25b8}  {}",
            tr("Collectible cards"),
            remaining(&c.ids)
        ),
        MISSING => tr("Card catalog unavailable").into(),
        COMPLETE => tr("All cards in this collection have been collected").into(),
        LAYER_COMPLETE => tr("No remaining locations").into(),
        _ if id >> 32 == SHOW_LAYER >> 32 => layer_toggle_label(index, tr("Show markers on map")),
        _ if id >> 32 == LAYER >> 32 => {
            let progress = PROGRESS.lock().unwrap();
            let spots = &c.extra[index - 1];
            let visible = spots
                .iter()
                .filter(|&&spot| !progress.collected(spot, &c.spots[spot]))
                .count();
            format!("{}  \u{25b8}\t{visible}", layer_name(index))
        }
        _ if id >> 32 == SET >> 32 => c
            .sets
            .get(index)
            .map(|s| format!("{}  \u{25b8}  {}", set_name(s), remaining(&s.ids)))
            .unwrap_or_default(),
        _ => c
            .spots
            .get(index)
            .map(|spot| {
                let name = (spot.layer == 0)
                    .then_some(spot.progress_id)
                    .flatten()
                    .and_then(localized)
                    .map(|names| names.card.as_str())
                    .unwrap_or_else(|| fallback(&spot.name, spot.name_pt.as_deref()));
                format!("{name}\t{:.0}, {:.0}", spot.at[0], spot.at[1])
            })
            .unwrap_or_default(),
    }
}

fn layer_toggle_label(layer: usize, name: &str) -> String {
    let on = ENABLED_LAYERS.load(Ordering::Relaxed) & (1 << layer) != 0;
    format!("{name}\t{}", if on { tr("on") } else { tr("off") })
}

pub fn hint(id: u64) -> &'static str {
    match id {
        SHOW => tr("Show or hide the card markers on the game map"),
        _ if id >> 32 == LAYER >> 32 => tr("Browse catalogued locations"),
        _ if id >> 32 == SHOW_LAYER >> 32 => tr("Show or hide this category on the map"),
        _ if id >> 32 == CARD >> 32 => tr("Select to set a GPS destination"),
        _ => "",
    }
}

pub fn act(id: u64) -> Act {
    match id {
        CATEGORY => Act::Page(CARDS),
        MISSING | COMPLETE | LAYER_COMPLETE => Act::Say(label(id, "")),
        _ if id >> 32 == SET >> 32 => Act::Page(SETS + id as u32 as usize),
        _ if id >> 32 == LAYER >> 32 => Act::Page(LAYERS + id as u32 as usize - 1),
        _ => Act::Run,
    }
}

pub fn run(g: &Game, id: u64) -> String {
    if !crate::scriptthread::available() {
        crate::log!("collectibles: game script scheduler unavailable");
        return tr("Game map connection unavailable").into();
    }
    if id == SHOW || id >> 32 == SHOW_LAYER >> 32 {
        let layer = id as u32 as usize;
        let bit = 1 << layer;
        let was_on = ENABLED_LAYERS.fetch_xor(bit, Ordering::Relaxed) & bit != 0;
        crate::log!(
            "collectibles: map layer {layer} {}",
            if was_on { "off" } else { "on" }
        );
        if map_open(g) {
            return tr("Marker changes apply when play resumes").into();
        }
        return if was_on {
            tr("Hiding map markers").into()
        } else {
            tr("Adding map markers").into()
        };
    }
    let spot = id as u32 as usize;
    let Some(entry) = catalog().spots.get(spot) else {
        return String::new();
    };
    if is_collected(spot, entry) {
        return tr("This item is already collected").into();
    }
    *DESTINATION.lock().unwrap() = Some(Destination { spot, sent: None });
    crate::log!("collectibles: queued map destination");
    if map_open(g) {
        tr("Close the map to activate the GPS route").into()
    } else {
        tr("GPS destination queued").into()
    }
}

fn is_collected(index: usize, spot: &Spot) -> bool {
    PROGRESS.lock().unwrap().collected(index, spot)
}

fn remaining(ids: &[u32]) -> String {
    let progress = PROGRESS.lock().unwrap();
    let missing = ids.iter().filter(|id| !progress.found.contains(id)).count();
    format!("{missing}/{}", ids.len())
}

pub(crate) fn progress_revision() -> Option<usize> {
    PROGRESS.try_lock().ok().map(|progress| progress.revision)
}

fn flamingo_ids() -> &'static [u32] {
    static IDS: OnceLock<Vec<u32>> = OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids = (1..=107)
            .map(|location| crate::garage::joaat(&format!("pinkflamingoslocation{location:03}a")))
            .collect::<Vec<_>>();
        for suffix in "001b 001c 001d 004b 004c 006b 020b 021b 022b 022c 022d 026b 027b 028b 039b 041b 050b 052b".split_whitespace() {
            ids.push(crate::garage::joaat(&format!("pinkflamingoslocation{suffix}")));
        }
        ids
    })
}

fn read_flamingo_links(c: &Catalog) -> HashMap<usize, u32> {
    let mut links = HashMap::new();
    let Some(text) = crate::log::beside(FLAMINGO_LINKS).and_then(|path| std::fs::read_to_string(path).ok()) else {
        return links;
    };
    let spots = &c.extra[FLAMINGOS - 1];
    let mut used = spots.iter().filter_map(|&index| c.spots[index].progress_id).collect::<HashSet<_>>();
    for line in text.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [hash, x, y, z] = fields.as_slice() else { continue };
        let (Ok(id), Ok(x), Ok(y), Ok(z)) = (u32::from_str_radix(hash, 16), x.parse(), y.parse(), z.parse()) else { continue };
        if !flamingo_ids().contains(&id) || used.contains(&id) {
            continue;
        }
        if let Some(&index) = spots.iter().find(|&&index| {
            c.spots[index].progress_id.is_none() && c.spots[index].at == [x, y, z] && !links.contains_key(&index)
        }) {
            links.insert(index, id);
            used.insert(id);
        }
    }
    links
}

fn unlinked_flamingo(c: &Catalog, links: &HashMap<usize, u32>, at: [f32; 3]) -> Option<usize> {
    let mut nearby = c.extra[FLAMINGOS - 1].iter().copied().filter(|&index| {
        let spot = &c.spots[index];
        let [x, y, z] = spot.at;
        spot.progress_id.is_none() && !links.contains_key(&index)
            && (at[0] - x).hypot(at[1] - y) <= 30.0 && (at[2] - z).abs() <= 8.0
    });
    let matched = nearby.next()?;
    nearby.next().is_none().then_some(matched)
}

fn learn_flamingo(c: &Catalog, progress: &mut Progress, before: &HashSet<u32>) {
    let mut newly_found = progress.found.difference(before).filter(|id| flamingo_ids().contains(id));
    let Some(&id) = newly_found.next() else { return };
    if newly_found.next().is_some()
        || progress.flamingos.values().any(|&linked| linked == id)
        || c.extra[FLAMINGOS - 1].iter().any(|&index| c.spots[index].progress_id == Some(id))
    {
        return;
    }
    // A saved timestamp prevents a switch to another save from being mistaken for a new break.
    let Some([found, ..]) = native(COLLECTABLE_GET_TIME_FOUND, &[id.into()]) else { return };
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else { return };
    if found == 0 || now.as_secs().abs_diff(found) > 5 {
        return;
    }
    let Some([p0, p1, ..]) = native(PLAYER_PED_ID, &[]) else { return };
    if p0 == 0 && p1 == 0 {
        return;
    }
    let Some(position) = native(GET_ENTITY_COORDS, &[p0, p1, 0]) else { return };
    let Some(index) = unlinked_flamingo(c, &progress.flamingos, to_v3(&position)) else { return };
    progress.flamingos.insert(index, id);
    if let Some(path) = crate::log::beside(FLAMINGO_LINKS) {
        let [x, y, z] = c.spots[index].at;
        let line = format!("{id:08x}\t{x}\t{y}\t{z}\n");
        if let Err(error) = std::fs::OpenOptions::new().create(true).append(true).open(path)
            .and_then(|mut file| file.write_all(line.as_bytes()))
        {
            crate::log!("collectibles: could not save flamingo location: {error}");
        }
    }
    crate::log!("collectibles: linked flamingo progress to {}", c.spots[index].name);
}

impl Progress {
    fn collected(&self, index: usize, spot: &Spot) -> bool {
        spot.progress_id
            .or_else(|| self.flamingos.get(&index).copied())
            .is_some_and(|id| self.found.contains(&id))
    }

    fn reset_scan(&mut self, now: Instant) {
        self.cursor = 0;
        self.scanned.clear();
        self.resume_at = Some(now + PROGRESS_INTERVAL);
    }

    fn scan_batch(
        &mut self,
        ids: &[u32],
        now: Instant,
        mut lookup: impl FnMut(&Self, u32) -> Option<bool>,
    ) -> bool {
        let end = (self.cursor + CHECKS_PER_TICK).min(ids.len());
        for &id in &ids[self.cursor..end] {
            match lookup(self, id) {
                Some(true) => {
                    self.scanned.insert(id);
                }
                Some(false) => {}
                None => {
                    self.reset_scan(now);
                    return false;
                }
            }
        }
        self.cursor = end;
        if end != ids.len() {
            return false;
        }
        let changed = self.revision == 0 || self.found != self.scanned;
        if changed {
            std::mem::swap(&mut self.found, &mut self.scanned);
            self.revision += 1;
        }
        self.reset_scan(now);
        changed
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CollectibleTable {
    buckets: u64,
    bucket_count: u32,
    entry_count: u32,
}

struct LiteratureParts {
    table: CollectibleTable,
    keys: HashMap<u32, Vec<u32>>,
}

impl CollectibleTable {
    fn current() -> Option<Self> {
        let slot = COLLECTIBLE_MANAGER_SLOT.load(Ordering::Relaxed);
        if slot == 0 {
            return None;
        }
        let manager = read::<u64>(slot).filter(|&p| ptr_ok(p))?;
        let [buckets, size, entries] = read::<[u64; 3]>(manager + 0x48)?;
        let (bucket_count, entry_count) = (size as u32, entries as u32);
        (ptr_ok(buckets)
            && (1..=16_384).contains(&bucket_count)
            && (1..=16_384).contains(&entry_count))
            .then_some(Self { buckets, bucket_count, entry_count })
    }

    fn literature_parts(self, titles: &HashSet<u32>) -> Option<LiteratureParts> {
        // The catalog uses title IDs. An inspectable magazine can store its progress
        // under separate keys whose records all point to the same title definition.
        let buckets = read_bytes(self.buckets, self.bucket_count as usize * 8)?;
        let mut keys = HashMap::<u32, Vec<u32>>::new();
        let mut remaining = self.entry_count;
        for bucket in buckets.chunks_exact(8) {
            let mut node = u64::from_le_bytes(bucket.try_into().ok()?);
            while node != 0 {
                if !ptr_ok(node) {
                    return None;
                }
                remaining = remaining.checked_sub(1)?;
                let [key, record, next] = read::<[u64; 3]>(node)?;
                node = next;
                if !ptr_ok(record) {
                    continue;
                }
                let definition = read::<u64>(record + 8)?;
                if !ptr_ok(definition) {
                    continue;
                }
                let title = read::<u32>(definition + 8)?;
                let key = key as u32;
                if key != title && titles.contains(&title) {
                    keys.entry(title).or_default().push(key);
                }
            }
        }
        (remaining == 0).then_some(LiteratureParts { table: self, keys })
    }
}

fn refresh_progress() {
    let Ok(mut progress) = PROGRESS.try_lock() else {
        return;
    };
    let now = Instant::now();
    if progress.resume_at.is_some_and(|at| now < at) {
        return;
    }
    let c = catalog();
    let ids = &c.progress_ids;
    let Some(&sample) = c.ids.first() else { return };
    // The game can run scripts before its collectible data has loaded. Retain
    // the last complete snapshot whenever there is no usable collectible data.
    if progress.cursor == 0 {
        if !native(COLLECTABLE_GET_CATEGORY, &[sample.into()])
            .is_some_and(|r| !matches!(r[0] as u32, 0 | u32::MAX))
        {
            progress.reset_scan(now);
            return;
        }
        if !c.literature_ids.is_empty() {
            let table = CollectibleTable::current();
            if progress.literature.as_ref().map(|parts| parts.table) != table {
                progress.literature = table.and_then(|t| t.literature_parts(&c.literature_ids));
            }
        }
    }
    let before = (progress.revision != 0 && progress.cursor + CHECKS_PER_TICK >= ids.len())
        .then(|| progress.found.clone());
    if progress.scan_batch(ids, now, |progress, id| {
        let found = native(COLLECTABLE_GET_NUM_FOUND, &[id.into()])?[0] as i32 > 0;
        if found || c.ids.contains(&id) {
            return Some(found);
        }
        let timed = native(COLLECTABLE_GET_TIME_FOUND, &[id.into()]).is_some_and(|r| r[0] as i64 > 0);
        let part_found = || {
            progress.literature.as_ref().and_then(|parts| parts.keys.get(&id))
                .is_some_and(|keys| keys.iter().any(|&key| {
                    native(COLLECTABLE_GET_NUM_FOUND, &[key.into()]).is_some_and(|r| r[0] as i32 > 0)
                }))
        };
        Some(timed || part_found())
    }) {
        if let Some(before) = before {
            learn_flamingo(c, &mut progress, &before);
        }
        crate::log!(
            "collectibles: save progress reports {} of {} trackable items found",
            progress.found.len(),
            ids.len()
        );
    }
}

impl MapPins {
    fn plan(&mut self, spots: &[Spot], progress: &Progress, layers: u32) {
        self.revision = Some((progress.revision, layers));
        self.changes.clear();
        // Release old blips before allocating new ones.
        for (index, spot) in spots.iter().enumerate() {
            let present = self.handles.contains_key(&index);
            let wanted = layers & (1 << spot.layer) != 0 && !progress.collected(index, spot);
            match (present, wanted) {
                (true, false) => self.changes.push_front(index),
                (false, true) => self.changes.push_back(index),
                _ => {}
            }
        }
    }
}

fn truth(id: u64, args: &[u64]) -> bool {
    native(id, args).is_some_and(|r| r[0] & 0xff != 0)
}

fn add_pin(spot: &Spot) -> Option<u32> {
    let [xy, z] = v3(spot.at);
    let handle = native(ADD_BLIP, &[MAP_STYLE, xy, z])?[0] as u32;
    if handle == 0 || handle == u32::MAX || !truth(BLIP_EXISTS, &[handle.into()]) {
        return None;
    }
    native(SET_SPRITE, &[handle.into(), spot.sprite(), 0]);
    let key = u64::from(spot.label_hash);
    let key = if key != 0 && truth(TEXT_EXISTS, &[key]) {
        key
    } else if spot.layer == 0 {
        CARD_CATEGORY_LABEL
    } else {
        COLLECTIBLE_LABEL
    };
    native(SET_BLIP_TEXT, &[handle.into(), key]);
    Some(handle)
}

fn remove_pin(handle: u32) {
    if truth(BLIP_EXISTS, &[handle.into()]) {
        let mut argument = [u64::from(handle), 0];
        native(REMOVE_BLIP, &[argument.as_mut_ptr() as u64]);
    }
}

fn remove_pins(pins: &mut MapPins, count: usize) {
    pins.changes.clear();
    pins.revision = None;
    let spots: Vec<_> = pins.handles.keys().take(count).copied().collect();
    for spot in spots {
        if let Some(handle) = pins.handles.remove(&spot) {
            remove_pin(handle);
        }
    }
    if pins.handles.is_empty() {
        pins.owner = 0;
    }
}

fn handle_destination() {
    let Ok(mut pending) = DESTINATION.try_lock() else {
        return;
    };
    let Some(destination) = pending.as_mut() else {
        return;
    };
    let Some(spot) = catalog().spots.get(destination.spot) else {
        *pending = None;
        return;
    };
    let [x, y, _] = spot.at;
    let now = Instant::now();
    // The game may pause script ticks while the player browses the map.
    // Start the confirmation window only after sending the destination.
    let status = if is_collected(destination.spot, spot) {
        Some(tr("This item is already collected"))
    } else if let Some(sent) = destination.sent {
        let matches = truth(IS_WAYPOINT_ACTIVE, &[])
            && native(GET_WAYPOINT_COORDS, &[]).is_some_and(|r| {
                let [wx, wy, _] = to_v3(&r);
                (wx - x).hypot(wy - y) <= 8.0
            });
        match matches {
            true => Some(tr("GPS destination set")),
            false if now.duration_since(sent) >= Duration::from_secs(2) => {
                Some(tr("The game did not set the GPS destination"))
            }
            false => None,
        }
    } else {
        let [xy, z] = v3(spot.at);
        if native(PLAYER_ADD_ROUTE_TO_COORD, &[0, xy, z]).is_some() {
            destination.sent = Some(now);
            None
        } else {
            Some(tr("The game did not set the GPS destination"))
        }
    };
    if let Some(status) = status {
        crate::log!("collectibles: destination ({x:.1}, {y:.1}): {status}");
        crate::menu::collectible_notice(status);
        *pending = None;
    }
}

pub fn frame(elected: bool) {
    if elected {
        if GAME_LANGUAGE.get().is_none()
            && let Some(result) = native(GET_GAME_LANGUAGE, &[])
        {
            let id = result[0] as u32;
            let lang = language_from_hash(id).unwrap_or_else(crate::lang::code);
            let _ = GAME_LANGUAGE.set(lang);
            crate::log!("collectibles: game language hash {id:08X} ({lang})");
        }
        refresh_progress();
        handle_destination();
    }
    let Ok(mut pins) = PINS.try_lock() else {
        return;
    };
    let layers = ENABLED_LAYERS.load(Ordering::Relaxed);
    if layers == 0 && pins.owner == 0 {
        return;
    }
    let thread = native(GET_ID_OF_THIS_THREAD, &[]).map_or(0, |r| r[0] as u32);
    if thread == 0 {
        return;
    }
    if pins.owner != 0 && thread != pins.owner {
        if !elected
            || native(IS_THREAD_ACTIVE, &[pins.owner.into(), 0]).is_none_or(|r| r[0] & 0xff != 0)
        {
            return;
        }
        // The game cleans up markers belonging to a script when that script ends.
        pins.handles.clear();
        pins.owner = 0;
        pins.revision = None;
        pins.changes.clear();
    }
    if pins.owner == 0 && !elected {
        return;
    }
    if layers == 0 {
        remove_pins(&mut pins, PINS_PER_TICK);
        return;
    }
    let spots = &catalog().spots;
    let Ok(progress) = PROGRESS.try_lock() else {
        return;
    };
    if pins.revision != Some((progress.revision, layers)) {
        pins.plan(spots, &progress, layers);
    }
    if pins.changes.is_empty() {
        return;
    }
    pins.owner = thread;
    let count = PINS_PER_TICK.min(pins.changes.len());
    for _ in 0..count {
        let Some(spot) = pins.changes.pop_front() else {
            break;
        };
        if let Some(handle) = pins.handles.remove(&spot) {
            remove_pin(handle);
        } else if let Some(handle) = add_pin(&spots[spot]) {
            pins.handles.insert(spot, handle);
        }
    }
    if pins.changes.is_empty() {
        let wanted = spots
            .iter()
            .enumerate()
            .filter(|&(index, spot)| layers & (1 << spot.layer) != 0 && !progress.collected(index, spot))
            .count();
        crate::log!(
            "collectibles: {} of {wanted} enabled map spots visible",
            pins.handles.len(),
        );
        if pins.handles.is_empty() && wanted > 0 {
            crate::menu::collectible_notice(tr("The game did not create the map markers"));
        }
    }
}

pub fn disable() {
    ENABLED_LAYERS.store(0, Ordering::Relaxed);
    *DESTINATION.lock().unwrap() = None;
}

pub fn stop() {
    disable();
    let owner = PINS.lock().unwrap().owner;
    if owner != 0 {
        crate::scriptthread::call_in(
            owner.into(),
            || false,
            Duration::from_secs(1),
            || {
                remove_pins(&mut PINS.lock().unwrap(), usize::MAX);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_live_xbox_game_language() {
        assert_eq!(language_from_hash(0xBCC4_F740), Some("pt-BR"));
        assert_eq!(language_from_hash(0x0865_9ED8), Some("en"));
        assert_eq!(
            language_from_hash(crate::garage::joaat("es-mx")),
            Some("es-MX")
        );
        assert_eq!(
            language_from_hash(crate::garage::joaat("zh-hant")),
            Some("zh-TW")
        );
    }

    #[test]
    fn shared_card_id_can_have_two_spots() {
        let catalog = Catalog::parse("# comment\n12345678\tSet\tCard\t1\t2\t3\n12345678\tSet\tCard\t4\t5\t6\n12345678\tSet\tCard\t4\t5\t6\n").unwrap();
        assert_eq!(catalog.ids, [0x1234_5678]);
        assert_eq!(catalog.sets[0].ids, [0x1234_5678]);
        assert_eq!(catalog.sets[0].spots, [0, 1]);
        assert_eq!(catalog.spots[1].at, [4.0, 5.0, 6.0]);
        let mut pins = MapPins {
            handles: HashMap::from([(0, 7), (1, 8)]),
            ..MapPins::default()
        };
        let progress = Progress {
            found: HashSet::from([0x1234_5678]),
            ..Progress::default()
        };
        pins.plan(&catalog.spots, &progress, 1);
        assert_eq!(pins.changes, [1, 0]);
    }

    #[test]
    fn map_layers_can_be_switched_independently() {
        let mut catalog = Catalog::parse("12345678\tSet\tCard\t1\t2\t3\n").unwrap();
        catalog
            .append_extra("bottles\tb1\tBottle\tGarrafa\t4\t5\t\t\n")
            .unwrap();
        assert_eq!(catalog.extra[3], [1]);
        assert_eq!(catalog.spots[1].at, [4.0, 5.0, 0.0]);
        assert_eq!(catalog.progress_ids, [0x1234_5678]);
        let mut pins = MapPins {
            handles: HashMap::from([(0, 7)]),
            ..MapPins::default()
        };
        pins.plan(&catalog.spots, &Progress::default(), 1 << 4);
        assert_eq!(pins.changes, [0, 1]);
    }

    #[test]
    fn a_failed_scan_preserves_previous_save_progress() {
        let mut progress = Progress {
            found: HashSet::from([1]),
            revision: 1,
            ..Progress::default()
        };
        let now = Instant::now();
        assert!(!progress.scan_batch(&[1, 2], now, |_, id| (id == 1).then_some(false)));
        assert_eq!(progress.found, HashSet::from([1]));
        assert!(progress.scan_batch(&[1, 2], now, |_, id| Some(id == 2)));
        assert_eq!(progress.found, HashSet::from([2]));
    }

    #[test]
    fn collected_extras_remove_their_pins_and_follow_the_loaded_save() {
        let mut catalog = Catalog::default();
        catalog.append_extra(concat!(
            "flamingos\tf1\tFlamingo\tFlamingo\t1\t2\t3\t\n",
            "waink-landmarks\tw1\tLandmark\tMarco\t11\t12\t13\taaf324b9\n",
            "underwater\tu1\tWreck\tNaufrágio\t21\t22\t-10\t01c7673a\n",
        )).unwrap();
        let flamingo = 0xee94_206d;
        assert_eq!(flamingo_ids().len(), 125);
        assert!(flamingo_ids().contains(&flamingo));
        let mut progress = Progress {
            found: HashSet::from([flamingo, 0xaaf3_24b9]),
            flamingos: HashMap::from([(0, flamingo)]),
            ..Progress::default()
        };
        let layers = (1 << 5) | (1 << 6) | (1 << 12);
        let mut pins = MapPins {
            handles: HashMap::from([(0, 10), (1, 11), (2, 12)]),
            ..MapPins::default()
        };
        pins.plan(&catalog.spots, &progress, layers);
        assert_eq!(pins.changes.iter().copied().collect::<HashSet<_>>(), HashSet::from([0, 1]));
        progress.found.clear();
        pins.plan(&catalog.spots, &progress, layers);
        assert!(pins.changes.is_empty());
    }

    #[test]
    fn flamingo_detection_requires_an_unambiguous_nearby_location() {
        let mut catalog = Catalog::default();
        catalog.append_extra(concat!(
            "flamingos\tf1\tFirst\tPrimeiro\t100\t100\t3\t\n",
            "flamingos\tf2\tSecond\tSegundo\t150\t100\t3\t\n",
        )).unwrap();
        let no_links = HashMap::new();
        assert_eq!(unlinked_flamingo(&catalog, &no_links, [106.0, 100.0, 3.0]), Some(0));
        assert_eq!(unlinked_flamingo(&catalog, &no_links, [125.0, 100.0, 3.0]), None);
        assert_eq!(unlinked_flamingo(&catalog, &no_links, [106.0, 100.0, 18.0]), None);
    }

    #[test]
    fn inspected_magazine_hides_every_copy() {
        let mut catalog = Catalog::default();
        catalog.append_extra(concat!(
            "literature\tmagazine_01\tMagazine\tRevista\t1\t2\t3\t12345678\n",
            "literature\tmagazine_02\tMagazine\tRevista\t4\t5\t6\t12345678\n",
            "literature\tother\tComic\tQuadrinho\t7\t8\t9\t90abcdef\n",
        )).unwrap();
        assert_eq!(catalog.progress_ids, [0x1234_5678, 0x90ab_cdef]);
        assert_eq!(catalog.literature_ids, HashSet::from([0x1234_5678, 0x90ab_cdef]));
        let progress = Progress { found: HashSet::from([0x1234_5678]), ..Progress::default() };
        let mut pins = MapPins { handles: HashMap::from([(0, 10), (1, 11), (2, 12)]), ..MapPins::default() };
        pins.plan(&catalog.spots, &progress, 1 << 1);
        assert_eq!(pins.changes.iter().copied().collect::<HashSet<_>>(), HashSet::from([0, 1]));
    }

    #[test]
    fn invalid_coordinates_do_not_load_a_partial_catalog() {
        assert!(matches!(
            Catalog::parse("12345678\tSet\tCard\t1\t2\t3\n12345678\tSet\tCard\tNaN\t4\t5"),
            Err(2)
        ));
    }
}
