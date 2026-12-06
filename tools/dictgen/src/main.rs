use flate2::{Compression, GzBuilder};
use no_more_cn_in_ko::{dense_slot, is_han, Dictionary, DENSE_LEN, MAGIC};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Readings = BTreeMap<char, char>;
type Words = BTreeMap<String, String>;

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Deserialize)]
struct Source {
    url: String,
    sha256: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned()
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("generate") => generate(args.iter().any(|a| a == "--offline")),
        Some("package") => package(args.get(1).map(Path::new)),
        _ => Err(
            "usage: cargo run -p dictgen -- generate [--offline] | package [module.wasm]".into(),
        ),
    }
}

fn sources(root: &Path, offline: bool) -> Result<BTreeMap<String, Vec<u8>>> {
    let lock: BTreeMap<String, Source> =
        serde_json::from_slice(&fs::read(root.join("data/sources.lock.json"))?)?;
    let cache = root.join(".cache/sources");
    fs::create_dir_all(&cache)?;
    let mut result = BTreeMap::new();
    for (name, source) in lock {
        let file = cache.join(&name);
        let bytes = if file.exists() {
            fs::read(&file)?
        } else {
            if offline {
                return Err(format!("missing cached source: {}", file.display()).into());
            }
            eprintln!("Downloading {name}");
            let config = ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(60)))
                .build();
            let mut response = ureq::Agent::new_with_config(config)
                .get(&source.url)
                .call()?;
            response
                .body_mut()
                .with_config()
                .limit(32 * 1024 * 1024)
                .read_to_vec()?
        };
        let actual = sha256(&bytes);
        if actual != source.sha256 {
            return Err(format!("SHA-256 mismatch for {name}: {actual}").into());
        }
        if !file.exists() {
            fs::write(&file, &bytes)?;
        }
        result.insert(name, bytes);
    }
    Ok(result)
}

fn hangul(c: char) -> bool {
    ('가'..='힣').contains(&c)
}
fn one(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}
fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    lines(text).filter_map(|line| line.split_once('\t'))
}
fn fallback(word: &str, base: &Readings) -> String {
    word.chars()
        .map(|c| base.get(&c).copied().unwrap_or(c))
        .collect()
}

#[derive(Default)]
struct Node {
    children: BTreeMap<char, usize>,
    reading: Option<String>,
}
struct GrowingTrie {
    nodes: Vec<Node>,
}
impl GrowingTrie {
    fn new() -> Self {
        Self {
            nodes: vec![Node::default()],
        }
    }
    fn insert(&mut self, key: &str, reading: &str) {
        let mut node = 0;
        for c in key.chars() {
            let next = if let Some(&next) = self.nodes[node].children.get(&c) {
                next
            } else {
                let next = self.nodes.len();
                self.nodes.push(Node::default());
                self.nodes[node].children.insert(c, next);
                next
            };
            node = next;
        }
        self.nodes[node].reading = Some(reading.to_owned());
    }
    fn convert(&self, input: &str, base: &Readings) -> String {
        let mut output = String::new();
        let mut pos = 0;
        while pos < input.len() {
            let rest = &input[pos..];
            let mut node = 0;
            let mut found = None;
            for (offset, c) in rest.char_indices() {
                let Some(&next) = self.nodes[node].children.get(&c) else {
                    break;
                };
                node = next;
                if let Some(reading) = self.nodes[node].reading.as_deref() {
                    found = Some((offset + c.len_utf8(), reading));
                }
            }
            if let Some((len, reading)) = found {
                output.push_str(reading);
                pos += len;
            } else {
                let c = rest.chars().next().unwrap();
                output.push(base.get(&c).copied().unwrap_or(c));
                pos += c.len_utf8();
            }
        }
        output
    }
}

fn generate(offline: bool) -> Result<()> {
    let root = root();
    let source = sources(&root, offline)?;
    let text = std::str::from_utf8(&source["hanja.txt"])?;
    let mut candidates: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut base = Readings::new();
    let mut original_entries = 0;
    for line in lines(text) {
        let mut fields = line.splitn(3, ':');
        let (Some(reading), Some(hanja)) = (fields.next(), fields.next()) else {
            continue;
        };
        original_entries += 1;
        if hanja.is_empty()
            || reading.is_empty()
            || !hanja.chars().all(is_han)
            || !reading.chars().all(hangul)
        {
            continue;
        }
        candidates
            .entry(hanja.to_owned())
            .or_default()
            .insert(reading.to_owned());
    }
    for (key, readings) in &candidates {
        if let Some(c) = one(key) {
            if let Some(reading) = readings.iter().filter_map(|r| one(r)).next() {
                base.insert(c, reading);
            }
        }
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(&source["Unihan.zip"]))?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        if !file.name()?.ends_with(".txt") {
            continue;
        }
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        for line in lines(&content).filter(|l| l.contains("\tkHangul\t")) {
            let fields: Vec<_> = line.splitn(3, '\t').collect();
            let cp = u32::from_str_radix(fields[0].trim_start_matches("U+"), 16)?;
            let rank = |token: &str| -> (usize, String) {
                let (reading, flags) = token.split_once(':').unwrap();
                let rank = "E01NX".chars().position(|c| flags.contains(c)).unwrap_or(5);
                (rank, reading.to_owned())
            };
            let token = fields[2]
                .split_whitespace()
                .min_by_key(|t| rank(t))
                .ok_or("missing kHangul")?;
            let reading =
                one(token.split_once(':').ok_or("bad kHangul")?.0).ok_or("non-syllable kHangul")?;
            let c = char::from_u32(cp).ok_or("invalid Unihan codepoint")?;
            if !hangul(reading) || !is_han(c) {
                return Err("unexpected Unihan reading".into());
            }
            base.insert(c, reading);
        }
    }
    // 명시적인 대표 독음 수정표를 우선 적용합니다.
    for (key, reading) in pairs(&fs::read_to_string(root.join("data/characters.tsv"))?) {
        let c = one(key)
            .filter(|c| is_han(*c))
            .ok_or("invalid character override")?;
        let r = one(reading)
            .filter(|c| hangul(*c))
            .ok_or("invalid reading override")?;
        base.insert(c, r);
    }
    let mut simplified_chars_added = 0;
    for (key, variants) in pairs(std::str::from_utf8(&source["STCharacters.txt"])?) {
        let Some(key) = one(key) else {
            continue;
        };
        if base.contains_key(&key) || !is_han(key) {
            continue;
        }
        if let Some(r) = variants
            .split_whitespace()
            .filter_map(one)
            .find_map(|c| base.get(&c).copied())
        {
            base.insert(key, r);
            simplified_chars_added += 1;
        }
    }
    let mut words = Words::new();
    for (key, readings) in &candidates {
        if key.chars().count() <= 1 {
            continue;
        }
        let default = fallback(key, &base);
        let reading = if readings.contains(&default) {
            default
        } else {
            readings.first().unwrap().clone()
        };
        words.insert(key.clone(), reading);
    }
    for (key, reading) in pairs(&fs::read_to_string(root.join("data/words.tsv"))?) {
        if key.chars().count() < 2 || !key.chars().all(is_han) || !reading.chars().all(hangul) {
            return Err(format!("invalid word override: {key}").into());
        }
        words.insert(key.to_owned(), reading.to_owned());
    }
    let original_words = words.len();
    let ts: BTreeMap<char, char> = pairs(std::str::from_utf8(&source["TSCharacters.txt"])?)
        .filter_map(|(k, v)| Some((one(k)?, one(v.split_whitespace().next()?)?)))
        .collect();
    let mut collisions = Vec::new();
    for (key, reading) in words.clone() {
        let alias: String = key
            .chars()
            .map(|c| ts.get(&c).copied().unwrap_or(c))
            .collect();
        if let Some(existing) = words.get(&alias) {
            if existing != &reading {
                collisions
                    .push(serde_json::json!({"key": alias, "kept": existing, "other": reading}));
            }
        } else {
            words.insert(alias, reading);
        }
    }
    // 기본 단어를 제거하면 내부의 짧은 예외가 노출될 수 있으므로
    // 긴 보호 단어를 함께 남기고 선택한 모든 단어를 검증합니다.
    let mut ordered: Vec<_> = words.iter().collect();
    ordered.sort_by(|(a, _), (b, _)| {
        (a.chars().count(), a.as_str()).cmp(&(b.chars().count(), b.as_str()))
    });
    let mut exceptions = Words::new();
    let mut growing = GrowingTrie::new();
    for (key, reading) in ordered {
        if growing.convert(key, &base) != *reading {
            growing.insert(key, reading);
            exceptions.insert(key.clone(), reading.clone());
        }
    }
    let binary = encode(&base, &exceptions)?;
    let dictionary = Dictionary::from_bytes(&binary)?;
    for (&key, &expected) in &base {
        if dictionary.character(key) != expected {
            return Err(format!("character regression: {key}").into());
        }
    }
    for (key, expected) in &words {
        if dictionary.convert(key) != *expected {
            return Err(format!("dictionary regression: {key}").into());
        }
    }
    fs::create_dir_all(root.join("crates/core/data"))?;
    fs::write(root.join("crates/core/data/dictionary.bin"), &binary)?;
    let report = serde_json::json!({
        "format": "NMCK0002", "unicode": "18.0.0", "original_entries": original_entries,
        "characters": base.len(), "simplified_characters_added": simplified_chars_added,
        "original_words": original_words, "generated_simplified_aliases": words.len() - original_words,
        "verified_words_in_isolation": words.len(), "exceptions_and_guard_words": exceptions.len(),
        "max_phrase_chars": exceptions.keys().map(|k| k.chars().count()).max().unwrap_or(0), "dictionary_bytes": binary.len(),
        "ambiguous_keys": candidates.values().filter(|v| v.len() > 1).count(),
        "simplified_alias_conflicts": collisions,
        "policy": "kHangul E > 0 > 1 > N > X; fallback libhangul first reading; prefer recorded character-by-character word reading, otherwise lexical first; explicit overrides win; original keys win simplified alias conflicts",
        "limits": "Selected pure-Han words verified individually. Not a contextual reading model or equivalence proof against the full lexicon on arbitrary sentences. Unknown characters are preserved."
    });
    fs::create_dir_all(root.join("dist"))?;
    fs::write(
        root.join("dist/dictionary-report.json"),
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    eprintln!(
        "Validated {} words; {} characters, {} exceptions; {} bytes",
        words.len(),
        base.len(),
        exceptions.len(),
        binary.len()
    );
    Ok(())
}

fn put32(out: &mut Vec<u8>, value: usize) -> Result<()> {
    out.extend_from_slice(&u32::try_from(value)?.to_le_bytes());
    Ok(())
}
fn encode(base: &Readings, words: &Words) -> Result<Vec<u8>> {
    let unique: BTreeSet<_> = words.values().cloned().collect();
    let ids: BTreeMap<_, _> = unique
        .iter()
        .enumerate()
        .map(|(i, r)| (r.as_str(), i as u32))
        .collect();
    let keyset: Vec<_> = words
        .iter()
        .map(|(k, r)| (k.as_bytes(), ids[r.as_str()]))
        .collect();
    let trie = yada::builder::DoubleArrayBuilder::build(&keyset)?;
    let supplementary: Vec<_> = base
        .iter()
        .filter(|(c, _)| dense_slot(**c).is_none())
        .collect();
    let mut dense = vec![0u8; DENSE_LEN];
    for (&key, &reading) in base {
        if let Some(index) = dense_slot(key) {
            dense[index * 2..index * 2 + 2].copy_from_slice(&(reading as u16).to_le_bytes());
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    put32(&mut out, base.len())?;
    put32(&mut out, trie.len())?;
    put32(&mut out, unique.len())?;
    put32(&mut out, supplementary.len())?;
    out.extend_from_slice(&dense);
    for (key, _) in &supplementary {
        out.extend_from_slice(&(**key as u32).to_le_bytes());
    }
    for (_, reading) in &supplementary {
        out.extend_from_slice(&(**reading as u16).to_le_bytes());
    }
    out.extend_from_slice(&trie);
    let mut pool = Vec::new();
    for reading in unique {
        put32(&mut out, pool.len())?;
        pool.extend_from_slice(reading.as_bytes());
    }
    put32(&mut out, pool.len())?;
    out.extend_from_slice(&pool);
    Ok(out)
}

fn package(path: Option<&Path>) -> Result<()> {
    let root = root();
    let default = root.join("target/wasm32-unknown-unknown/release/no_more_cn_in_ko_wasm.wasm");
    let wasm = fs::read(path.unwrap_or(&default))?;
    if !wasm.starts_with(b"\0asm") {
        return Err("not a WebAssembly module".into());
    }
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), Compression::best());
    encoder.write_all(&wasm)?;
    let compressed = encoder.finish()?;
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    fs::write(dist.join("no-more-cn-in-ko.wasm"), &wasm)?;
    fs::write(dist.join("no-more-cn-in-ko.wasm.gz"), &compressed)?;
    fs::write(root.join("bindings/go/converter.wasm.gz"), &compressed)?;
    fs::write(root.join("bindings/ts/converter.wasm"), &wasm)?;
    fs::write(root.join("bindings/ts/converter.wasm.gz"), &compressed)?;
    fs::copy(
        root.join("tests/fixtures.json"),
        root.join("bindings/go/testdata/fixtures.json"),
    )?;
    fs::copy(
        root.join("tests/fixtures.json"),
        root.join("bindings/python/tests/fixtures.json"),
    )?;
    for target in [
        &dist,
        &root.join("bindings/ts"),
        &root.join("bindings/go"),
        &root.join("bindings/python"),
        &root.join("crates/core"),
    ] {
        fs::copy(root.join("LICENSE"), target.join("LICENSE"))?;
        fs::copy(
            root.join("THIRD_PARTY_NOTICES.txt"),
            target.join("THIRD_PARTY_NOTICES.txt"),
        )?;
    }
    let sizes = serde_json::json!({"wasm_bytes": wasm.len(), "gzip_bytes": compressed.len(),
        "dictionary_bytes": fs::metadata(root.join("crates/core/data/dictionary.bin"))?.len(),
        "sha256": sha256(&wasm),
        "note": "File sizes only, not runtime memory. Go runtime and TS loader are additional."});
    fs::write(
        dist.join("sizes.json"),
        format!("{}\n", serde_json::to_string_pretty(&sizes)?),
    )?;
    eprintln!("WASM {} bytes; gzip {} bytes", wasm.len(), compressed.len());
    Ok(())
}
