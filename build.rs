//! Build every language pack in `assets/languages` into the program (`languages.rs`: one entry per
//! `<tag>.ftl`, so adding a language is adding its file), cut Noto Sans SC to the characters the
//! packs need, and give the Windows program its icon (`assets/icon.png` at the sizes Explorer and
//! the taskbar ask for) and its version information (the product's name and version, which
//! Explorer's Details tab shows and code signing checks), written as a compiled resource file
//! (`.res`) that the MSVC linker takes directly, so no resource compiler is needed. Other targets
//! build without the resource.

use std::collections::BTreeSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use allsorts::binary::read::ReadScope;
use allsorts::font::{Font, MatchingPresentation};
use allsorts::subset::{CmapTarget, SubsetProfile, subset};
use allsorts::tables::{Fixed, FontTableProvider, OpenTypeFont};

/// Icon sizes in the resource; Windows picks the nearest for each place it shows one.
const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const LANG_EN_US: u16 = 0x0409;
/// The code page of the version strings: 1200, UTF-16.
const CODE_PAGE_UTF16: u16 = 1200;
/// The program's name as people see it, the same as the window's title (`TITLE` in `app.rs`).
const PRODUCT: &str = "MP4 Split N Join";

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.png");
    println!("cargo:rerun-if-changed=NOTICE");
    println!("cargo:rerun-if-changed=build.rs");
    let packs = languages();
    chinese(&packs);
    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !windows_msvc {
        return;
    }
    let source = image::load_from_memory_with_format(include_bytes!("assets/icon.png"), image::ImageFormat::Png).expect("assets/icon.png is a PNG").into_rgba8();
    let images: Vec<(u32, Vec<u8>)> = SIZES
        .iter()
        .map(|&size| {
            let scaled = if size == source.width() { source.clone() } else { image::imageops::resize(&source, size, size, image::imageops::FilterType::Lanczos3) };
            let mut png = Vec::new();
            scaled.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).expect("PNG encoding");
            (size, png)
        })
        .collect();
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("program.res");
    std::fs::write(&out, resource_file(&images)).expect("write program.res");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// `languages.rs` in OUT_DIR: `PACKS`, each language pack's tag (its file name, such as `de` or
/// `pt-BR`) and text, English first. A build without `en.ftl` fails: English is the fallback.
/// Returns the packs' tags and files.
fn languages() -> Vec<(String, PathBuf)> {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("assets").join("languages");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut tags: Vec<(String, PathBuf)> = std::fs::read_dir(&dir).expect("assets/languages").filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "ftl")).map(|p| (p.file_stem().expect("a file name").to_string_lossy().into_owned(), p)).collect();
    for (tag, path) in &tags {
        assert!(!tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{}: name a pack by its language tag, such as de.ftl or pt-BR.ftl", path.display());
        println!("cargo:rerun-if-changed={}", path.display());
    }
    tags.sort_by_key(|(tag, _)| (tag != "en", tag.clone()));
    assert!(tags.first().is_some_and(|(tag, _)| tag == "en"), "assets/languages/en.ftl is missing: English is every other pack's fallback");
    let entries: String = tags.iter().map(|(tag, path)| format!("    ({tag:?}, include_str!({:?})),\n", path.display().to_string())).collect();
    let code = format!("/// Each language pack built in: its tag and its Fluent text, English first.\npub const PACKS: &[(&str, &str)] = &[\n{entries}];\n");
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("languages.rs"), code).expect("write languages.rs");
    tags
}

/// Noto Sans SC (`assets/fonts/noto-sans-sc`, a variable font of 17.8 MB) cut to the characters
/// the packs use that Atkinson Hyperlegible Next does not have, at the three weights the window
/// draws: `noto-sans-sc-400.ttf`, `-600` and `-700` in OUT_DIR. The window's words in Chinese are
/// all there; other Chinese text, such as a file name, comes from the system's fonts.
fn chinese(packs: &[(String, PathBuf)]) {
    let fonts = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("assets").join("fonts");
    let (latin, source) = (fonts.join("atkinson-hyperlegible-next").join("atkinson-hyperlegible-next-400.ttf"), fonts.join("noto-sans-sc").join("noto-sans-sc.ttf"));
    println!("cargo:rerun-if-changed={}", latin.display());
    println!("cargo:rerun-if-changed={}", source.display());
    let used: BTreeSet<char> = packs.iter().flat_map(|(_, path)| std::fs::read_to_string(path).expect("a language pack").chars().collect::<Vec<_>>()).filter(|c| !c.is_ascii()).collect();
    let latin = std::fs::read(&latin).expect("Atkinson Hyperlegible Next");
    let latin = ReadScope::new(&latin).read::<OpenTypeFont<'_>>().expect("Atkinson Hyperlegible Next reads as a font");
    let mut latin = Font::new(latin.table_provider(0).expect("its first face")).expect("Atkinson Hyperlegible Next's tables");
    let needed: Vec<char> = used.into_iter().filter(|&c| glyph(&mut latin, c) == 0).collect();
    let source = std::fs::read(&source).expect("assets/fonts/noto-sans-sc/noto-sans-sc.ttf");
    let source = ReadScope::new(&source).read::<OpenTypeFont<'_>>().expect("Noto Sans SC reads as a font");
    let source = source.table_provider(0).expect("its first face");
    for weight in [400u16, 600, 700] {
        let (static_font, _) = allsorts::variations::instance(&source, &[Fixed::from(f32::from(weight))]).unwrap_or_else(|e| panic!("Noto Sans SC at weight {weight}: {e:?}"));
        let font = ReadScope::new(&static_font).read::<OpenTypeFont<'_>>().expect("the instance reads as a font");
        let ids = glyph_ids(&font, &needed);
        let cut = subset(&font.table_provider(0).expect("its first face"), &ids, &SubsetProfile::Minimal, CmapTarget::Unicode).unwrap_or_else(|e| panic!("cutting Noto Sans SC at weight {weight}: {e:?}"));
        write_out(&format!("noto-sans-sc-{weight}.ttf"), &cut);
    }
}

/// The glyphs of `chars` that `font` has, after glyph 0 (`.notdef`, which a cut font must keep),
/// each once.
fn glyph_ids(font: &OpenTypeFont<'_>, chars: &[char]) -> Vec<u16> {
    let mut font = Font::new(font.table_provider(0).expect("its first face")).expect("the font's tables");
    let mut ids = vec![0];
    for &c in chars {
        let id = glyph(&mut font, c);
        if id != 0 && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// `c`'s glyph in `font`, or 0 when it has none.
fn glyph<T: FontTableProvider>(font: &mut Font<T>, c: char) -> u16 {
    font.lookup_glyph_index(c, MatchingPresentation::NotRequired, None).0
}

fn write_out(name: &str, bytes: &[u8]) {
    let path = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join(name);
    std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// A resource file in the 32 bit format: the empty first entry, one RT_ICON per image (PNG data,
/// which Windows reads since Vista), the RT_GROUP_ICON that lists them as icon 1, and the
/// RT_VERSION.
fn resource_file(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut res = Vec::new();
    entry(&mut res, 0, 0, &[], 0, 0);
    for (i, (_, png)) in images.iter().enumerate() {
        entry(&mut res, RT_ICON, i as u16 + 1, png, 0x1010, LANG_EN_US);
    }
    let mut group = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes()); // reserved
    group.extend_from_slice(&1u16.to_le_bytes()); // 1 = icon
    group.extend_from_slice(&(images.len() as u16).to_le_bytes());
    for (i, (size, png)) in images.iter().enumerate() {
        let side = if *size >= 256 { 0 } else { *size as u8 }; // 0 means 256
        group.extend_from_slice(&[side, side, 0, 0]); // width, height, colours, reserved
        group.extend_from_slice(&1u16.to_le_bytes()); // planes
        group.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        group.extend_from_slice(&(png.len() as u32).to_le_bytes());
        group.extend_from_slice(&(i as u16 + 1).to_le_bytes()); // the RT_ICON's id
    }
    entry(&mut res, RT_GROUP_ICON, 1, &group, 0x1030, LANG_EN_US);
    entry(&mut res, RT_VERSION, 1, &version_info(), 0x0030, LANG_EN_US);
    res
}

/// The version resource (`VS_VERSIONINFO`): the fixed part with the file and product version as
/// numbers, then the strings (one table, US English in UTF-16) and the translation they are in.
/// The version comes from Cargo.toml and the copyright line from NOTICE, so they never disagree.
fn version_info() -> Vec<u8> {
    let number = |name: &str| std::env::var(name).expect(name).parse::<u16>().expect("a version number part below 65536");
    let (major, minor, patch) = (number("CARGO_PKG_VERSION_MAJOR"), number("CARGO_PKG_VERSION_MINOR"), number("CARGO_PKG_VERSION_PATCH"));
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let prerelease = !std::env::var("CARGO_PKG_VERSION_PRE").unwrap_or_default().is_empty();
    let copyright = include_str!("NOTICE").lines().next().unwrap_or_default().trim();
    let high = (u32::from(major) << 16) | u32::from(minor);
    let low = u32::from(patch) << 16;
    let mut fixed = Vec::new();
    // signature, structure version, file version, product version, the flags that are set
    // (prerelease only), Windows NT, an application, no subtype, no date
    for value in [0xFEEF_04BD, 0x0001_0000, high, low, high, low, 0x3F, if prerelease { 0x2 } else { 0 }, 0x0004_0004, 1, 0, 0, 0] {
        fixed.extend_from_slice(&value.to_le_bytes());
    }
    let strings = [("FileDescription", PRODUCT), ("FileVersion", version.as_str()), ("InternalName", "mp4splitnjoin"), ("LegalCopyright", copyright), ("OriginalFilename", "mp4splitnjoin.exe"), ("ProductName", PRODUCT), ("ProductVersion", version.as_str())];
    let strings: Vec<Vec<u8>> = strings
        .iter()
        .map(|(key, value)| {
            let text = utf16z(value);
            block(key, &text, (text.len() / 2) as u16, true, &[])
        })
        .collect();
    let table = block(&format!("{LANG_EN_US:04X}{CODE_PAGE_UTF16:04X}"), &[], 0, true, &children(&strings));
    let string_info = block("StringFileInfo", &[], 0, true, &table);
    let mut translation = LANG_EN_US.to_le_bytes().to_vec();
    translation.extend_from_slice(&CODE_PAGE_UTF16.to_le_bytes());
    let var_info = block("VarFileInfo", &[], 0, true, &block("Translation", &translation, 4, false, &[]));
    block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &children(&[string_info, var_info]))
}

/// One block of the version resource: its length, its value's length (in characters for text, in
/// bytes otherwise), its type (1 text, 0 binary), its key in UTF-16 ending in a zero, padding to 4
/// bytes, its value, padding, then its children. Every block starts 4 byte aligned.
fn block(key: &str, value: &[u8], value_length: u16, text: bool, children: &[u8]) -> Vec<u8> {
    let mut b = vec![0, 0]; // the length, written last
    b.extend_from_slice(&value_length.to_le_bytes());
    b.extend_from_slice(&u16::from(text).to_le_bytes());
    b.extend_from_slice(&utf16z(key));
    pad(&mut b);
    b.extend_from_slice(value);
    if !children.is_empty() {
        pad(&mut b);
        b.extend_from_slice(children);
    }
    let length = u16::try_from(b.len()).expect("a version block under 64 KiB");
    b[..2].copy_from_slice(&length.to_le_bytes());
    b
}

/// Blocks one after another, each starting 4 byte aligned.
fn children(blocks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for b in blocks {
        pad(&mut out);
        out.extend_from_slice(b);
    }
    out
}

/// Text as UTF-16, little endian, ending in a zero.
fn utf16z(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn pad(bytes: &mut Vec<u8>) {
    while !bytes.len().is_multiple_of(4) {
        bytes.push(0);
    }
}

/// One resource with a numeric type and name: a 32 byte header, the data, padding to 4 bytes.
fn entry(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8], flags: u16, lang: u16) {
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&[0xFF, 0xFF]);
    res.extend_from_slice(&kind.to_le_bytes());
    res.extend_from_slice(&[0xFF, 0xFF]);
    res.extend_from_slice(&name.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes()); // data version
    res.extend_from_slice(&flags.to_le_bytes());
    res.extend_from_slice(&lang.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes()); // version
    res.extend_from_slice(&0u32.to_le_bytes()); // characteristics
    res.extend_from_slice(data);
    pad(res);
}
