//! at.isnot lenses: turns an atproto record into an `at.isnot.review` subject.
//! Built as a wasm cdylib with a plain buffer ABI; see the package README.

use std::collections::HashMap;
use std::sync::OnceLock;

use panproto_lens::Lens;
use panproto_protocols::atproto;
use panproto_schema::Schema;
use serde_json::{json, Map, Value};
use unicode_segmentation::UnicodeSegmentation;

struct LensSource {
    nsid: &'static str,
    document: &'static str,
    lexicon: &'static str,
}

/// Every supported collection. Adding a lens means adding its document and
/// source lexicon under the package and one entry here.
const SOURCES: &[LensSource] = &[
    LensSource {
        nsid: "social.popfeed.feed.review",
        document: include_str!("../lenses/social.popfeed.feed.review.json"),
        lexicon: include_str!("../lexicons/social/popfeed/feed/review.json"),
    },
    LensSource {
        nsid: "games.gamesgamesgamesgames.game",
        document: include_str!("../lenses/games.gamesgamesgamesgames.game.json"),
        lexicon: include_str!("../lexicons/games/gamesgamesgamesgames/game.json"),
    },
    LensSource {
        nsid: "org.passingreads.book.registration",
        document: include_str!("../lenses/org.passingreads.book.registration.json"),
        lexicon: include_str!("../lexicons/org/passingreads/book/registration.json"),
    },
    LensSource {
        nsid: "buzz.bookhive.book",
        document: include_str!("../lenses/buzz.bookhive.book.json"),
        lexicon: include_str!("../lexicons/buzz/bookhive/book.json"),
    },
    LensSource {
        nsid: "buzz.bookhive.catalogBook",
        document: include_str!("../lenses/buzz.bookhive.catalogBook.json"),
        lexicon: include_str!("../lexicons/buzz/bookhive/catalogBook.json"),
    },
    LensSource {
        nsid: "fyi.atstore.listing.review",
        document: include_str!("../lenses/fyi.atstore.listing.review.json"),
        lexicon: include_str!("../lexicons/fyi/atstore/listing/review.json"),
    },
    LensSource {
        nsid: "fyi.atstore.listing.detail",
        document: include_str!("../lenses/fyi.atstore.listing.detail.json"),
        lexicon: include_str!("../lexicons/fyi/atstore/listing/detail.json"),
    },
    LensSource {
        nsid: "app.bsky.feed.post",
        document: include_str!("../lenses/app.bsky.feed.post.json"),
        lexicon: include_str!("../lexicons/app/bsky/feed/post.json"),
    },
    LensSource {
        nsid: "site.standard.document",
        document: include_str!("../lenses/site.standard.document.json"),
        lexicon: include_str!("../lexicons/site/standard/document.json"),
    },
    LensSource {
        nsid: "site.standard.publication",
        document: include_str!("../lenses/site.standard.publication.json"),
        lexicon: include_str!("../lexicons/site/standard/publication.json"),
    },
    LensSource {
        nsid: "network.cosmik.card",
        document: include_str!("../lenses/network.cosmik.card.json"),
        lexicon: include_str!("../lexicons/network/cosmik/card.json"),
    },
    LensSource {
        nsid: "place.stream.livestream",
        document: include_str!("../lenses/place.stream.livestream.json"),
        lexicon: include_str!("../lexicons/place/stream/livestream.json"),
    },
    LensSource {
        nsid: "fm.plyr.track",
        document: include_str!("../lenses/fm.plyr.track.json"),
        lexicon: include_str!("../lexicons/fm/plyr/track.json"),
    },
    LensSource {
        nsid: "work.sequential.series",
        document: include_str!("../lenses/work.sequential.series.json"),
        lexicon: include_str!("../lexicons/work/sequential/series.json"),
    },
    LensSource {
        nsid: "sh.tangled.repo",
        document: include_str!("../lenses/sh.tangled.repo.json"),
        lexicon: include_str!("../lexicons/sh/tangled/repo.json"),
    },
    LensSource {
        nsid: "app.rocksky.song",
        document: include_str!("../lenses/app.rocksky.song.json"),
        lexicon: include_str!("../lexicons/app/rocksky/song.json"),
    },
    LensSource {
        nsid: "app.rocksky.album",
        document: include_str!("../lenses/app.rocksky.album.json"),
        lexicon: include_str!("../lexicons/app/rocksky/album.json"),
    },
    LensSource {
        nsid: "app.rocksky.artist",
        document: include_str!("../lenses/app.rocksky.artist.json"),
        lexicon: include_str!("../lexicons/app/rocksky/artist.json"),
    },
];

// panproto drops ref-typed properties from lens output (ISNOT-qvqp), and `identifiers`
// is read straight from the untransformed source record rather than the lens view (see
// `apply_lens`), so it can't come from a computed/renamed field either way.
// `extensions["at.isnot"]["identifiers"]` names, per output key, where to find that
// identifier on the source record: either a field already holding it as-is, or (for a
// value embedded in a URL, e.g. a Spotify track/album link) the field plus which path
// segment must precede the id.
enum IdentifiersSpec {
    /// Legacy form: a single field on the source record that already holds a flat
    /// `{key: value, ...}` object of identifiers, used as-is.
    Field(String),
    /// `{outputKey: sourceField}` or `{outputKey: {field, urlSegmentAfter}}`.
    Map(Vec<(String, IdentifierSource)>),
}

struct IdentifierSource {
    field: String,
    // When set, the value is the URL's last path segment (query string stripped), taken
    // only if the segment immediately before it equals this — e.g. "track" for
    // `.../track/<id>?si=...`. A link shaped some other way yields no identifier at all,
    // rather than a wrong one (a lens must not derive a spotifyAlbumId from a track link).
    url_segment_after: Option<String>,
}

// Some lenses need a title assembled from two source fields rather than a single one
// (`"{title} ({artist})"`), which `apply_expr` can't do (it only sees the one field's own
// value) and `extensions["at.isnot"]["title"]`'s dotted-path fallback doesn't either (it
// tries each path independently, not combined). `titleTemplate` names `base` and `detail`
// dotted paths on the source record; the title is `"{base} ({detail})"` when `detail` is
// present and non-blank, else just `base`.
struct TitleTemplate {
    base: String,
    detail: String,
}

struct Prepared {
    schema: Schema,
    lens: Lens,
    identifiers: Option<IdentifiersSpec>,
    // Titles nested inside ref/union-typed properties are out of a lens's reach for the
    // same reason as identifiers, so `extensions["at.isnot"]["title"]` lists dotted paths on
    // the source record to try when the view has no title; `$rkey` means the uri's record key.
    title_paths: Vec<String>,
    title_template: Option<TitleTemplate>,
}

fn parse_identifier_source(spec: &Value) -> Option<IdentifierSource> {
    match spec {
        Value::String(field) => Some(IdentifierSource { field: field.clone(), url_segment_after: None }),
        Value::Object(m) => Some(IdentifierSource {
            field: m.get("field")?.as_str()?.to_owned(),
            url_segment_after: m.get("urlSegmentAfter").and_then(Value::as_str).map(str::to_owned),
        }),
        _ => None,
    }
}

fn parse_identifiers_spec(v: &Value) -> Option<IdentifiersSpec> {
    if let Some(field) = v.as_str() {
        return Some(IdentifiersSpec::Field(field.to_owned()));
    }
    let entries = v
        .as_object()?
        .iter()
        .filter_map(|(key, spec)| Some((key.clone(), parse_identifier_source(spec)?)))
        .collect();
    Some(IdentifiersSpec::Map(entries))
}

fn prepare(src: &LensSource) -> Result<Prepared, String> {
    let fail = |stage: &str, e: String| format!("{}: {stage}: {e}", src.nsid);
    let lexicon: Value = serde_json::from_str(src.lexicon).map_err(|e| fail("lexicon", e.to_string()))?;
    let schema = atproto::parse_lexicon(&lexicon).map_err(|e| fail("lexicon", e.to_string()))?;
    let doc = panproto_lens_dsl::eval::eval_json(src.document).map_err(|e| fail("lens", e.to_string()))?;
    let at_isnot = doc.extensions.get("at.isnot");
    let identifiers = at_isnot.and_then(|v| v.get("identifiers")).and_then(parse_identifiers_spec);
    let title_paths = at_isnot
        .and_then(|v| v.get("title"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let title_template = at_isnot.and_then(|v| v.get("titleTemplate")).and_then(Value::as_object).and_then(|o| {
        Some(TitleTemplate {
            base: o.get("base")?.as_str()?.to_owned(),
            detail: o.get("detail")?.as_str()?.to_owned(),
        })
    });
    let compiled = panproto_lens_dsl::compile(&doc, &format!("{}:body", src.nsid), &|_| None)
        .map_err(|e| fail("lens", e.to_string()))?;
    let lens = compiled
        .instantiate(&schema, &atproto::protocol())
        .map_err(|e| fail("lens", e.to_string()))?;
    Ok(Prepared { schema, lens, identifiers, title_paths, title_template })
}

fn registry() -> Result<&'static HashMap<&'static str, Prepared>, String> {
    static REGISTRY: OnceLock<Result<HashMap<&'static str, Prepared>, String>> = OnceLock::new();
    REGISTRY
        .get_or_init(|| SOURCES.iter().map(|s| prepare(s).map(|p| (s.nsid, p))).collect())
        .as_ref()
        .map_err(Clone::clone)
}

pub fn collections() -> Vec<&'static str> {
    SOURCES.iter().map(|s| s.nsid).collect()
}

/// Resolve a `{"uri","cid","record"}` JSON input to the output documented in the spec.
pub fn resolve(input: &str) -> Value {
    match resolve_inner(input) {
        Ok(v) => v,
        Err(e) => json!({ "error": e }),
    }
}

fn resolve_inner(input: &str) -> Result<Value, String> {
    let input: Value = serde_json::from_str(input).map_err(|e| format!("input is not JSON: {e}"))?;
    let uri = input.get("uri").and_then(Value::as_str).ok_or("input.uri must be a string")?;
    let cid = input.get("cid").and_then(Value::as_str).ok_or("input.cid must be a string")?;
    let record = input.get("record").and_then(Value::as_object).ok_or("input.record must be an object")?;
    let nsid = collection_of(uri)
        .or_else(|| record.get("$type").and_then(Value::as_str))
        .ok_or("cannot determine the record's collection")?;
    let (supported, title, kind, identifiers) = match registry()?.get(nsid) {
        Some(prepared) => {
            let (t, k, i) = apply_lens(prepared, uri, nsid, record)?;
            (true, t, k, i)
        }
        None => {
            let (t, k, i) = guess(uri, record);
            (false, t, k, i)
        }
    };
    Ok(json!({ "supported": supported, "subject": finalize(uri, cid, title, kind, identifiers) }))
}

fn collection_of(uri: &str) -> Option<&str> {
    let mut parts = uri.strip_prefix("at://")?.split('/');
    parts.next()?; // authority
    let collection = parts.next().filter(|c| !c.is_empty())?;
    parts.next().filter(|rkey| !rkey.is_empty())?;
    Some(collection)
}

type Fields = (String, String, Vec<(String, String)>);

fn apply_lens(p: &Prepared, uri: &str, nsid: &str, record: &Map<String, Value>) -> Result<Fields, String> {
    let body = format!("{nsid}:body");
    let instance = panproto_inst::parse_json(&p.schema, &body, &Value::Object(record.clone()))
        .map_err(|e| format!("record does not match {nsid}: {e}"))?;
    let (view, _complement) = panproto_lens::get(&p.lens, &instance).map_err(|e| format!("lens failed for {nsid}: {e}"))?;
    let view = panproto_inst::to_json(&p.lens.tgt_schema, &view);
    // A view with no title is legal (e.g. popfeed's title is optional): fall back to the same
    // name-like fields `guess` uses, over the untransformed source record. `finalize` falls back
    // to the uri if that also comes up empty. A `titleTemplate` (combining two source fields)
    // takes priority over the view's own title, which is at most one source field's value.
    let title = p
        .title_template
        .as_ref()
        .and_then(|t| render_title_template(t, uri, record))
        .or_else(|| view.get("title").and_then(Value::as_str).map(str::to_owned))
        .or_else(|| p.title_paths.iter().find_map(|path| title_at(uri, record, path)))
        .or_else(|| title_candidate(record))
        .unwrap_or_default();
    let kind = view.get("type").and_then(Value::as_str).unwrap_or("").to_owned();
    let identifiers = resolve_identifiers(p.identifiers.as_ref(), record);
    Ok((title, kind, identifiers))
}

fn render_title_template(t: &TitleTemplate, uri: &str, record: &Map<String, Value>) -> Option<String> {
    let base = title_at(uri, record, &t.base)?;
    match title_at(uri, record, &t.detail) {
        Some(detail) if !detail.trim().is_empty() => Some(format!("{base} ({detail})")),
        _ => Some(base),
    }
}

fn resolve_identifiers(spec: Option<&IdentifiersSpec>, record: &Map<String, Value>) -> Vec<(String, String)> {
    match spec {
        None => Vec::new(),
        Some(IdentifiersSpec::Field(f)) => record.get(f).and_then(Value::as_object).map(string_entries).unwrap_or_default(),
        Some(IdentifiersSpec::Map(entries)) => entries
            .iter()
            .filter_map(|(key, source)| {
                let raw = record.get(&source.field).and_then(Value::as_str)?;
                let value = match &source.url_segment_after {
                    Some(after) => url_segment_after(raw, after)?,
                    None => raw.to_owned(),
                };
                Some((key.clone(), value))
            })
            .collect(),
    }
}

/// The last path segment of `url` (query string stripped), if the segment before it is
/// exactly `after` — e.g. `url_segment_after("https://x/track/9?si=1", "track")` is
/// `Some("9")`, but `url_segment_after("https://x/album/9", "track")` is `None`.
fn url_segment_after(url: &str, after: &str) -> Option<String> {
    let path = url.split('?').next().unwrap_or(url);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let last = *segments.last()?;
    (segments.len() >= 2 && segments[segments.len() - 2] == after).then(|| last.to_owned())
}

fn title_at(uri: &str, record: &Map<String, Value>, path: &str) -> Option<String> {
    if path == "$rkey" {
        return uri.rsplit('/').next().map(str::to_owned);
    }
    let mut cur = Some(&Value::Object(record.clone()));
    for key in path.split('.') {
        cur = cur.and_then(|v| match key.parse::<usize>() {
            Ok(i) if v.is_array() => v.get(i),
            _ => v.get(key),
        });
    }
    cur.and_then(Value::as_str).map(str::to_owned)
}

fn string_entries(m: &Map<String, Value>) -> Vec<(String, String)> {
    m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned()))).collect()
}

const TITLE_FIELDS: &[&str] = &["title", "name", "displayName", "text"];
const IDENTIFIER_FIELDS: &[&str] = &["isbn", "isbn10", "isbn13", "asin", "doi"];

fn title_candidate(record: &Map<String, Value>) -> Option<String> {
    TITLE_FIELDS.iter().find_map(|f| record.get(*f).and_then(Value::as_str)).map(str::to_owned)
}

fn guess(uri: &str, record: &Map<String, Value>) -> Fields {
    let title = title_candidate(record).unwrap_or_else(|| uri.to_owned());
    let identifiers = record
        .iter()
        .filter(|(k, _)| k.ends_with("Id") || k.ends_with("ID") || IDENTIFIER_FIELDS.contains(&k.as_str()))
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
        .collect();
    (title, String::new(), identifiers)
}

const MAX_TITLE_GRAPHEMES: usize = 256;
const MAX_TITLE_BYTES: usize = 2560;
const MAX_TYPE_BYTES: usize = 64;
const MAX_IDENTIFIERS: usize = 32;
const MAX_KEY_BYTES: usize = 64;
const MAX_VALUE_BYTES: usize = 512;

fn finalize(uri: &str, cid: &str, title: String, kind: String, mut identifiers: Vec<(String, String)>) -> Value {
    let title: String = title.trim().graphemes(true).take(MAX_TITLE_GRAPHEMES).collect();
    let title = truncate_bytes(&title, MAX_TITLE_BYTES);
    let title = if title.is_empty() { uri.to_owned() } else { title };
    let kind = truncate_bytes(&kind, MAX_TYPE_BYTES);
    identifiers.retain(|(k, v)| k.len() <= MAX_KEY_BYTES && v.len() <= MAX_VALUE_BYTES);
    identifiers.sort();
    identifiers.dedup();
    identifiers.truncate(MAX_IDENTIFIERS);
    let mut subject = json!({ "uri": uri, "cid": cid, "title": title, "type": kind });
    if !identifiers.is_empty() {
        subject["identifiers"] = identifiers.into_iter().map(|(k, v)| json!({ "key": k, "value": v })).collect();
    }
    subject
}

fn truncate_bytes(s: &str, max: usize) -> String {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}

// ---- buffer ABI ----------------------------------------------------------
// Host writes input at alloc(len), calls a function, reads [u32 len][bytes] at
// the returned pointer, then dealloc(ptr, 4 + len). See the package README.

fn to_result(out: String) -> *mut u8 {
    let out = out.into_bytes();
    let mut buf = Vec::with_capacity(4 + out.len());
    buf.extend_from_slice(&(out.len() as u32).to_le_bytes());
    buf.extend_from_slice(&out);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: u32) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len as usize);
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    ptr
}

/// # Safety
/// `ptr` must come from `alloc` (with the same `len`) or be a result pointer
/// (with `len` = 4 + payload length).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: u32) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len as usize) });
}

/// # Safety
/// `ptr` must point at `len` readable bytes written by the host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn resolve_subject(ptr: *const u8, len: u32) -> *mut u8 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    let input = std::str::from_utf8(bytes).unwrap_or("");
    to_result(resolve(input).to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn supported_collections() -> *mut u8 {
    to_result(serde_json::to_string(&collections()).expect("static list serialises"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::path::Path;

    fn fixtures(dir: &Path, out: &mut Vec<(String, Value)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                fixtures(&path, out);
            } else if path.extension().is_some_and(|e| e == "json") {
                let text = std::fs::read_to_string(&path).unwrap();
                out.push((path.display().to_string(), serde_json::from_str(&text).unwrap()));
            }
        }
    }

    #[test]
    fn every_fixture_matches() {
        let mut all = Vec::new();
        fixtures(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata")), &mut all);
        assert!(all.len() >= 4, "expected at least four fixtures, found {}", all.len());
        for (name, fixture) in all {
            let out = resolve(&fixture["input"].to_string());
            assert_eq!(out, fixture["expected"], "{name}");
        }
    }

    #[test]
    fn supported_collections_lists_every_source() {
        assert!(collections().contains(&"social.popfeed.feed.review"));
        assert_eq!(collections().len(), SOURCES.len());
    }

    #[test]
    fn title_is_trimmed_and_capped_at_256_graphemes() {
        let long = "é".repeat(300);
        let subject = finalize("at://x/y/z", "cid", format!("  {long}  "), "movie".into(), vec![]);
        assert_eq!(subject["title"].as_str().unwrap().chars().count(), 256);
        let empty = finalize("at://x/y/z", "cid", "   ".into(), "".into(), vec![]);
        assert_eq!(empty["title"], "at://x/y/z");
    }

    #[test]
    fn identifiers_are_sorted_deduped_capped_and_size_limited() {
        let mut ids: Vec<(String, String)> = (0..40).map(|i| (format!("k{i:02}"), "v".into())).collect();
        ids.push(("k00".into(), "v".into()));
        ids.push(("a".repeat(65), "v".into()));
        ids.push(("ok".into(), "v".repeat(513)));
        ids.push(("aaa".into(), "z".into()));
        let subject = finalize("at://x/y/z", "cid", "t".into(), "".into(), ids);
        let out = subject["identifiers"].as_array().unwrap();
        assert_eq!(out.len(), 32);
        assert_eq!(out[0], json!({"key": "aaa", "value": "z"}));
        assert_eq!(out[1], json!({"key": "k00", "value": "v"}));
        assert!(out.iter().all(|i| i["key"].as_str().unwrap().len() <= 64 && i["value"].as_str().unwrap().len() <= 512));
        let none = finalize("at://x/y/z", "cid", "t".into(), "".into(), vec![]);
        assert!(none.get("identifiers").is_none());
    }
}
