//! The window's text in the language chosen. Each language is a pack, `assets/languages/<tag>.ftl`
//! of Fluent messages, all built into the program (`build.rs`); English (`en.ftl`) has every
//! message. A message comes from the chosen pack when the pack has it and it formats cleanly, and
//! from English otherwise: one the pack lacks, or gets wrong (bad syntax, a variable the program
//! does not pass, nothing in it), shows in English while the rest of the pack is used, as in My
//! Service Planner's packs.
//!
//! The language follows the system's (Windows' display languages; `LANGUAGE`, `LC_ALL`,
//! `LC_MESSAGES` and `LANG` elsewhere) unless one is chosen in ⋯. The text is asked for with
//! [`t!`](crate::t): `t!("menu-keys")`, `t!("export-parts", count = n)`.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

pub use fluent_bundle::FluentArgs;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// One language pack, ready to format.
pub struct Pack {
    pub tag: &'static str,
    bundle: FluentBundle<FluentResource>,
    /// Written right to left (Arabic).
    rtl: bool,
}

/// First strong isolate and pop directional isolate: text between them keeps its own direction
/// and does not decide the direction of the line around it (Unicode's bidi algorithm, UAX #9).
const ISOLATE: (char, char) = ('\u{2068}', '\u{2069}');

impl Pack {
    /// The pack `tag` with `text`, keeping every message that parses (one that does not is
    /// left out, so it shows in English).
    pub fn load(tag: &'static str, text: &str) -> Option<Pack> {
        let id: LanguageIdentifier = tag.parse().ok()?;
        let resource = FluentResource::try_new(text.to_owned()).unwrap_or_else(|(partial, _)| partial);
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // Fluent would isolate every value; `format` isolates only those running the other way
        bundle.set_use_isolating(false);
        // a message given twice keeps the first
        let _ = bundle.add_resource(resource);
        Some(Pack { tag, bundle, rtl: writes_right_to_left(tag) })
    }

    /// Message `id` with `args`, when the pack has it and it formats without an error into
    /// something other than blanks. A text value that runs the other way from the language (a
    /// part tag or a Latin file name in Arabic, an Arabic file name in English) goes in isolated,
    /// so that the line takes its direction from the language's own words and the value keeps its
    /// order; one that runs the same way, or has no letters, goes in as it is.
    pub fn format(&self, id: &str, args: Option<&FluentArgs>) -> Option<String> {
        self.format_for(id, args, false)
    }

    /// [`Pack::format`], and on a touch screen (`touch`) the message's `.touch` text first when it
    /// has one: its words without a key or the mouse ("Open a recording", not "… (Ctrl+O)").
    pub fn format_for(&self, id: &str, args: Option<&FluentArgs>, touch: bool) -> Option<String> {
        let message = self.bundle.get_message(id)?;
        let isolated = args.and_then(|a| isolate(a, self.rtl));
        let args = isolated.as_ref().or(args);
        let touched = if touch { message.get_attribute("touch").map(|a| a.value()) } else { None };
        touched.into_iter().chain(message.value()).find_map(|pattern| {
            let mut errors = Vec::new();
            let text = self.bundle.format_pattern(pattern, args, &mut errors);
            (errors.is_empty() && !text.trim().is_empty()).then(|| text.into_owned())
        })
    }

    /// The pack's own name for its language (`language-name`), or its tag.
    pub fn name(&self) -> String {
        self.format("language-name", None).unwrap_or_else(|| self.tag.to_owned())
    }
}

/// Variables that hold one whole thing: a file or folder name, a path, a part tag, a codec. Its
/// letters keep their own order whatever the language around them (`D:\فيديو\clip.mp4` in English,
/// `D:\Videos\clip.mp4` in Arabic).
const TOKENS: [&str; 7] = ["file", "folder", "name", "first", "second", "label", "codec"];

/// `args` with each text value that would break the line's direction isolated, or `None` when
/// none would: a whole thing ([`TOKENS`]) with any letter running the other way from the language
/// (`rtl`), or other text that runs only the other way (`30 fps` in Arabic). Text in the
/// language's own letters with other words inside (a format, a sentence) goes in as it is, laid out
/// by the line around it; isolating it would set its own words in the other order.
fn isolate<'a>(args: &'a FluentArgs, rtl: bool) -> Option<FluentArgs<'a>> {
    let wrap = |k: &str, v: &FluentValue| match v {
        FluentValue::String(s) => isolated(s, rtl, TOKENS.contains(&k)),
        _ => None,
    };
    if !args.iter().any(|(k, v)| wrap(k, v).is_some()) {
        return None;
    }
    let mut out = FluentArgs::new();
    for (k, v) in args.iter() {
        match wrap(k, v) {
            Some(s) => out.set(k.to_owned(), s),
            None => out.set(k.to_owned(), v.clone()),
        }
    }
    Some(out)
}

/// `text` between isolates when it has letters running the other way from the language (`rtl`)
/// and, unless it is one whole thing (`token`), none running the language's way.
fn isolated(text: &str, rtl: bool, token: bool) -> Option<String> {
    let (ltr, rtl_letters) = directions(text);
    let (other, own) = if rtl { (ltr, rtl_letters) } else { (rtl_letters, ltr) };
    (other && (token || !own)).then(|| format!("{}{text}{}", ISOLATE.0, ISOLATE.1))
}

/// Whether `text` has letters running left to right (Latin, Devanagari, Chinese) and letters
/// running right to left (Arabic, Hebrew), outside isolates (UAX #9's bidi classes).
pub fn directions(text: &str) -> (bool, bool) {
    use unicode_bidi::BidiClass::{AL, FSI, L, LRI, PDI, R, RLI};
    let (mut depth, mut ltr, mut rtl) = (0usize, false, false);
    for c in text.chars() {
        match unicode_bidi::bidi_class(c) {
            FSI | LRI | RLI => depth += 1,
            PDI => depth = depth.saturating_sub(1),
            L if depth == 0 => ltr = true,
            R | AL if depth == 0 => rtl = true,
            _ => {}
        }
    }
    (ltr, rtl)
}

/// Message `id` from `chosen` (an index into `packs`, where English is first), or from English.
pub fn resolve(packs: &[Pack], chosen: usize, id: &str, args: Option<&FluentArgs>) -> String {
    resolve_on(packs, chosen, id, args, false)
}

/// [`resolve`], with each pack's `.touch` text first on a touch screen (`touch`): the chosen pack's,
/// then its usual text, then English's the same way.
pub fn resolve_on(packs: &[Pack], chosen: usize, id: &str, args: Option<&FluentArgs>, touch: bool) -> String {
    if chosen != 0
        && let Some(text) = packs.get(chosen).and_then(|p| p.format_for(id, args, touch))
    {
        return text;
    }
    packs.first().and_then(|p| p.format_for(id, args, touch)).unwrap_or_else(|| {
        debug_assert!(false, "`{id}` is not in en.ftl");
        String::new()
    })
}

static LOADED: LazyLock<Vec<Pack>> = LazyLock::new(|| PACKS.iter().filter_map(|&(tag, text)| Pack::load(tag, text)).collect());
static CHOSEN: AtomicUsize = AtomicUsize::new(0);

/// Android's screen is touched: no key or mouse in the window's words.
pub const TOUCH: bool = cfg!(target_os = "android");

/// Message `id` in the language in use; see [`t!`](crate::t).
pub fn text(id: &str, args: Option<&FluentArgs>) -> String {
    resolve_on(&LOADED, CHOSEN.load(Ordering::Relaxed), id, args, TOUCH)
}

/// Use the pack `tag`, or the system's language when `None` (or when no pack has that tag).
pub fn choose(tag: Option<&str>) {
    let packs: Vec<&str> = LOADED.iter().map(|p| p.tag).collect();
    let i = tag.and_then(|t| packs.iter().position(|p| p.eq_ignore_ascii_case(t))).unwrap_or_else(|| negotiate(&system_languages(), &packs));
    CHOSEN.store(i, Ordering::Relaxed);
}

/// The language in use, by its tag.
pub fn current() -> &'static str {
    LOADED.get(CHOSEN.load(Ordering::Relaxed)).map_or("en", |p| p.tag)
}

/// Whether the language in use is written right to left (Arabic).
pub fn right_to_left() -> bool {
    writes_right_to_left(current())
}

/// Whether the language `tag` is written right to left, by its script (CLDR's data).
pub fn writes_right_to_left(tag: &str) -> bool {
    tag.parse::<LanguageIdentifier>().is_ok_and(|id| id.character_direction() == unic_langid::CharacterDirection::RTL)
}

/// Every language built in: its tag and its own name for itself, English first.
pub fn available() -> Vec<(&'static str, String)> {
    LOADED.iter().map(|p| (p.tag, p.name())).collect()
}

/// `a`, `a and b`, `a, b and c`, in the language in use, with its own comma (`、` in Chinese,
/// `،` in Arabic). The items are whole things (part tags, file names): each with letters running
/// the other way from the language is isolated on its own, so that in Arabic the tags follow one
/// another right to left.
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => {
            let rtl = right_to_left();
            let rest: Vec<String> = rest.iter().map(|r| isolated(r, rtl, true).unwrap_or_else(|| r.clone())).collect();
            crate::t!("list-and", rest = rest.join(&crate::t!("list-comma")), last = last.as_str())
        }
    }
}

/// The language the system asks for, among `packs`: the first wanted tag a pack has exactly, or
/// by its language alone (`de-AT` takes `de`, or else `de-DE`), in the same script (`zh-CN` takes
/// `zh-Hans`, `zh-TW` does not); English (0) when none.
pub fn negotiate(wanted: &[String], packs: &[&str]) -> usize {
    let lang = |t: &str| t.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    for w in wanted {
        if let Some(i) = packs.iter().position(|p| p.eq_ignore_ascii_case(w)) {
            return i;
        }
        let (l, s) = (lang(w), script(w));
        let fits = |p: &&str| lang(p) == l && script(p) == s;
        if let Some(i) = packs.iter().position(|p| fits(p) && p.eq_ignore_ascii_case(&l)).or_else(|| packs.iter().position(fits)) {
            return i;
        }
    }
    0
}

/// The script a tag is written in, when it says or its language needs one: its script subtag
/// (`zh-Hant`), or for Chinese, Traditional in Taiwan, Hong Kong and Macao and Simplified elsewhere.
fn script(tag: &str) -> Option<String> {
    let parts: Vec<&str> = tag.split(['-', '_']).collect();
    if let Some(s) = parts.iter().skip(1).find(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_alphabetic())) {
        return Some(s.to_ascii_lowercase());
    }
    parts[0].eq_ignore_ascii_case("zh").then(|| if parts.iter().skip(1).any(|p| ["tw", "hk", "mo"].contains(&p.to_ascii_lowercase().as_str())) { "hant" } else { "hans" }.to_owned())
}

/// The system's languages, best first, as tags (`de-DE`).
pub fn system_languages() -> Vec<String> {
    #[cfg(windows)]
    {
        windows_languages()
    }
    #[cfg(not(windows))]
    {
        env_languages(|k| std::env::var(k).ok())
    }
}

/// From the environment as POSIX systems set it: `LANGUAGE` (a list, used unless the locale is
/// `C`), then `LC_ALL`, `LC_MESSAGES` and `LANG`; `de_DE.UTF-8` reads as `de-DE`.
pub fn env_languages(get: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let tag = |v: &str| -> Option<String> {
        let v = v.split(['.', '@']).next().unwrap_or("").trim();
        (!v.is_empty() && v != "C" && v != "POSIX").then(|| v.replace('_', "-"))
    };
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| get(k).filter(|v| !v.is_empty()));
    let mut out = Vec::new();
    if locale.as_deref().and_then(tag).is_some()
        && let Some(list) = get("LANGUAGE")
    {
        out.extend(list.split(':').filter_map(tag));
    }
    out.extend(locale.as_deref().and_then(tag));
    out
}

#[cfg(windows)]
fn windows_languages() -> Vec<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, buffer: *mut u16, size: *mut u32) -> i32;
    }
    const MUI_LANGUAGE_NAME: u32 = 0x8;
    let (mut count, mut size) = (0u32, 0u32);
    // SAFETY: asks only for the size, with no buffer.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) } == 0 || size == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0u16; size as usize];
    // SAFETY: `buffer` holds `size` u16s, as passed.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer.as_mut_ptr(), &mut size) } == 0 {
        return Vec::new();
    }
    // NUL separated, ending in two NULs
    buffer.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
}

/// Text in the language in use: `t!("menu-keys")`, or with Fluent variables,
/// `t!("export-parts", count = n)` (numbers choose plural forms; text goes in as it is).
#[macro_export]
macro_rules! t {
    ($id:literal) => {
        $crate::language::text($id, None)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::language::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::language::text($id, Some(&args))
    }};
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use super::*;

    const ENGLISH: &str = "language-name = English\nparts = { $count ->\n    [one] One part\n   *[other] { $count } parts\n}\nhello = Hello, { $who }\nonly-english = Only in English\nbroken = Fine in English\nempty = Not empty in English\n";
    const PACK: &str = "language-name = Deutsch\nparts = { $count ->\n    [one] Ein Teil\n   *[other] { $count } Teile\n}\nhello = Hallo, { $wer }\nbroken = { $\nempty = { \"\" }\n";

    #[test]
    fn a_message_a_pack_lacks_or_gets_wrong_shows_in_english() {
        let packs = [Pack::load("en", ENGLISH).unwrap(), Pack::load("de", PACK).unwrap()];
        let mut args = FluentArgs::new();
        args.set("count", 3);
        assert_eq!(resolve(&packs, 1, "parts", Some(&args)), "3 Teile", "translated, with its plural");
        args.set("count", 1);
        assert_eq!(resolve(&packs, 1, "parts", Some(&args)), "Ein Teil");
        assert_eq!(resolve(&packs, 1, "only-english", None), "Only in English", "missing from the pack");
        assert_eq!(resolve(&packs, 1, "broken", None), "Fine in English", "bad syntax in the pack");
        assert_eq!(resolve(&packs, 1, "empty", None), "Not empty in English", "nothing in it");
        let mut who = FluentArgs::new();
        who.set("who", "Ana");
        assert_eq!(resolve(&packs, 1, "hello", Some(&who)), "Hello, Ana", "a variable the program does not pass");
        assert_eq!(packs[1].name(), "Deutsch");
        assert_eq!(resolve(&packs, 0, "parts", Some(&args)), "One part", "English chosen");
    }

    #[test]
    fn the_system_language_picks_the_closest_pack() {
        let packs = ["en", "de", "pt-BR", "es-419"];
        let w = |tags: &[&str]| tags.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        assert_eq!(negotiate(&w(&["de-AT", "en-US"]), &packs), 1, "by language");
        assert_eq!(negotiate(&w(&["pt-BR"]), &packs), 2, "exactly");
        assert_eq!(negotiate(&w(&["pt-PT"]), &packs), 2, "the language's other region");
        assert_eq!(negotiate(&w(&["fr-FR", "es-MX"]), &packs), 3);
        assert_eq!(negotiate(&w(&["ja-JP"]), &packs), 0, "English when no pack fits");
        let chinese = ["en", "zh-Hans"];
        assert_eq!(negotiate(&w(&["zh-CN"]), &chinese), 1, "mainland China writes simplified characters");
        assert_eq!(negotiate(&w(&["zh-Hans-SG"]), &chinese), 1);
        assert_eq!(negotiate(&w(&["zh-TW", "en-US"]), &chinese), 0, "Taiwan writes traditional ones");
        assert_eq!(negotiate(&w(&["zh-Hant-HK"]), &chinese), 0);
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        assert_eq!(env_languages(env(&[("LANG", "de_DE.UTF-8")])), ["de-DE"]);
        assert_eq!(env_languages(env(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "fr:de")])), ["fr", "de", "en-US"]);
        assert_eq!(env_languages(env(&[("LANG", "C"), ("LANGUAGE", "fr")])), Vec::<String>::new(), "C: no language asked for");
        assert_eq!(env_languages(env(&[("LC_ALL", "pt_BR.UTF-8@x"), ("LANG", "en_US")])), ["pt-BR"]);
    }

    #[test]
    fn a_value_that_would_break_the_line_s_direction_is_isolated() {
        let english = Pack::load("en", "said = { $file }: no video\nfacts = { $format }: matching\n").unwrap();
        let arabic = Pack::load("ar", "said = { $file }: لا فيديو\nfacts = { $format }: متطابقة\n").unwrap();
        let fill = |pack: &Pack, id: &str, name: &str, value: &str| {
            let mut args = FluentArgs::new();
            args.set(name.to_owned(), value.to_owned());
            pack.format(id, Some(&args)).unwrap()
        };
        let (fsi, pdi) = ISOLATE;
        assert_eq!(fill(&arabic, "said", "file", "D:\\clip.mp4"), format!("{fsi}D:\\clip.mp4{pdi}: لا فيديو"), "a Latin path in Arabic");
        assert_eq!(fill(&arabic, "said", "file", "مقطع.mp4"), format!("{fsi}مقطع.mp4{pdi}: لا فيديو"), "a file name with Latin letters, whole");
        assert_eq!(fill(&english, "said", "file", "D:\\clip.mp4"), "D:\\clip.mp4: no video", "Latin in English: as it is");
        assert_eq!(fill(&english, "said", "file", "D:\\فيديو\\clip.mp4"), format!("{fsi}D:\\فيديو\\clip.mp4{pdi}: no video"), "an Arabic folder in English");
        assert_eq!(fill(&arabic, "said", "file", "0:03.000"), "0:03.000: لا فيديو", "no letters: as it is");
        assert_eq!(fill(&arabic, "facts", "format", "30 fps"), format!("{fsi}30 fps{pdi}: متطابقة"), "text all in Latin letters, in Arabic");
        let mixed = "H.264، 60 fps، AAC 48 كيلوهرتز أحادي";
        assert_eq!(fill(&arabic, "facts", "format", mixed), format!("{mixed}: متطابقة"), "Arabic words inside: laid out by the line");
        assert_eq!(directions(&format!("{fsi}V1-P1{pdi}، {fsi}V1-P2{pdi} و")), (false, true), "isolated text does not count");
        assert_eq!(directions("1280 × 720"), (false, false));
    }

    #[test]
    fn arabic_alone_of_the_packs_is_written_right_to_left() {
        let rtl: Vec<&str> = PACKS.iter().map(|p| p.0).filter(|t| writes_right_to_left(t)).collect();
        assert_eq!(rtl, ["ar"]);
        assert!(writes_right_to_left("he") && writes_right_to_left("ur-PK") && !writes_right_to_left("pa-Guru"));
    }

    #[test]
    fn english_has_every_message_the_window_asks_for_and_no_other() {
        let text = PACKS[0].1;
        if let Err((_, errors)) = FluentResource::try_new(text.to_owned()) {
            panic!("en.ftl has mistakes: {errors:?}");
        }
        let english = Pack::load("en", text).unwrap();
        // a message starts a line with its id and " ="
        let defined: BTreeSet<&str> = text.lines().filter_map(|l| l.split_once(" =").map(|(id, _)| id)).filter(|id| id.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).collect();
        let mut used = BTreeSet::from(["language-name".to_owned()]);
        let mut files = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("source")];
        while let Some(p) = files.pop() {
            if p.is_dir() {
                files.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            } else if p.extension().is_some_and(|x| x == "rs") {
                let code = std::fs::read_to_string(&p).unwrap();
                for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
                    // t!(" where no word goes on before it (format!(" ends the same way)
                    for (at, _) in line.match_indices("t!(\"").filter(|&(at, _)| !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')) {
                        used.extend(line[at + 4..].split('"').next().map(str::to_owned));
                    }
                }
            }
        }
        for id in &used {
            assert!(defined.contains(id.as_str()), "`{id}` is asked for but not in en.ftl");
            assert!(english.bundle.has_message(id), "`{id}` does not load from en.ftl");
        }
        let unused: Vec<_> = defined.iter().filter(|id| !used.contains(**id)).collect();
        assert!(unused.is_empty(), "in en.ftl but never asked for: {unused:?}");
    }

    /// Each message's id and the variables it uses (`$count`), from a pack's text: a message
    /// starts a line with its id and " =", and runs on through the indented lines under it.
    fn messages(text: &str) -> BTreeMap<&str, BTreeSet<&str>> {
        let mut found: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut current = None;
        for line in text.lines() {
            if let Some((id, _)) = line.split_once(" =").filter(|(id, _)| id.starts_with(|c: char| c.is_ascii_lowercase()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
                current = Some(id);
                found.entry(id).or_default();
            } else if !line.starts_with([' ', '}']) {
                current = None;
            }
            if let Some(id) = current {
                for (at, _) in line.match_indices('$') {
                    let name = line[at + 1..].split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).next().unwrap_or("");
                    found.entry(id).or_default().insert(name);
                }
            }
        }
        found
    }

    #[test]
    fn every_pack_has_every_message_and_asks_only_for_what_the_program_passes() {
        let english = messages(PACKS[0].1);
        assert!(english.len() > 200 && english["export-parts"].contains("count"), "en.ftl reads as {} messages", english.len());
        for &(tag, text) in &PACKS[1..] {
            if let Err((_, errors)) = FluentResource::try_new(text.to_owned()) {
                panic!("{tag}.ftl has mistakes: {errors:?}");
            }
            let pack = messages(text);
            let missing: Vec<_> = english.keys().filter(|id| !pack.contains_key(*id)).collect();
            let extra: Vec<_> = pack.keys().filter(|id| !english.contains_key(*id)).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{tag}.ftl lacks {missing:?} and has {extra:?} that English does not");
            for (id, names) in &pack {
                let unknown: Vec<_> = names.difference(&english[id]).collect();
                assert!(unknown.is_empty(), "{tag}.ftl: `{id}` asks for {unknown:?}, which the program does not pass");
            }
            let loaded = Pack::load(tag, text).unwrap();
            assert_ne!(loaded.name(), tag, "{tag}.ftl names its language");
        }
    }

    #[test]
    fn on_a_touch_screen_a_message_s_touch_text_comes_first() {
        let english = "language-name = English\nopen = Open (Ctrl+O)\n    .touch = Open\nplain = Plain\n";
        let german = "language-name = Deutsch\nopen = Öffnen (Strg+O)\n    .touch = Öffnen\nplain = Schlicht\n";
        let packs = [Pack::load("en", english).unwrap(), Pack::load("de", german).unwrap()];
        assert_eq!(resolve_on(&packs, 1, "open", None, true), "Öffnen");
        assert_eq!(resolve_on(&packs, 1, "open", None, false), "Öffnen (Strg+O)", "with a keyboard and a mouse");
        assert_eq!(resolve_on(&packs, 1, "plain", None, true), "Schlicht", "no touch text: the usual one");
        let packs = [Pack::load("en", english).unwrap(), Pack::load("de", "language-name = Deutsch\nopen = Öffnen (Strg+O)\n").unwrap()];
        assert_eq!(resolve_on(&packs, 1, "open", None, true), "Öffnen (Strg+O)", "the pack's own words before English's touch text");
    }

    /// The messages with a `.touch` text in a pack's text.
    fn touched(text: &str) -> BTreeSet<&str> {
        let mut out = BTreeSet::new();
        let mut current = None;
        for line in text.lines() {
            if let Some((id, _)) = line.split_once(" =").filter(|(id, _)| id.starts_with(|c: char| c.is_ascii_lowercase())) {
                current = Some(id);
            } else if line.starts_with("    .touch = ") {
                out.extend(current);
            }
        }
        out
    }

    #[test]
    fn every_pack_has_english_s_touch_texts_and_each_leaves_the_keys_out() {
        let english = touched(PACKS[0].1);
        assert!(english.contains("toolbar-open-name") && english.len() > 30, "{english:?}");
        for &(tag, text) in PACKS.iter() {
            assert_eq!(touched(text), english, "{tag}.ftl's touch texts");
            let pack = Pack::load(tag, text).unwrap();
            let names = messages(text);
            for id in &english {
                let mut args = FluentArgs::new();
                for name in &names[id] {
                    args.set(name.to_string(), "V1-P2");
                }
                let touch = pack.format_for(id, Some(&args), true).unwrap();
                assert_ne!(touch, pack.format_for(id, Some(&args), false).unwrap(), "{tag}.ftl: `{id}`'s touch text does not format");
                assert!(!touch.contains(['(', '（']) && !["Ctrl+", "Shift+", "Alt+"].iter().any(|k| touch.contains(k)), "{tag}.ftl: `{id}` keeps a key: {touch}");
            }
        }
    }
}
