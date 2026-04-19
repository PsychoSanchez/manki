use crate::models::DictionaryEntry;
use regex::Regex;

#[cfg(target_os = "macos")]
use std::ffi::{c_char, CString};

/// Plain-text definitions from `native/dictionary_helper.m` (DictionaryServices; linked as static lib).
const LOOKUP_BUF: usize = 2 * 1024 * 1024;

#[cfg(target_os = "macos")]
extern "C" {
    fn dcs_lookup_de(word: *const c_char, out: *mut c_char, out_len: usize) -> i32;
    fn dcs_list_dictionaries(out: *mut c_char, out_len: usize) -> i32;
}

#[cfg(target_os = "macos")]
pub fn run_lookup_de(word: &str) -> Option<String> {
    let cword = CString::new(word).ok()?;
    let mut buf = vec![0u8; LOOKUP_BUF];
    let rc = unsafe {
        dcs_lookup_de(
            cword.as_ptr(),
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
        )
    };
    if rc != 0 {
        return None;
    }
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let s = String::from_utf8_lossy(&buf[..n]).into_owned();
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(not(target_os = "macos"))]
pub fn run_lookup_de(_word: &str) -> Option<String> {
    None
}

const POS_LABELS: &[&str] = &[
    "schwaches Verb",
    "starkes Verb",
    "unregelmäßiges Verb",
    "Modalverb",
    "Hilfsverb",
    "Substantiv, maskulin",
    "Substantiv, feminin",
    "Substantiv, neutrum",
    "Substantiv",
    "Adjektiv",
    "Adverb",
    "Präposition",
    "Konjunktion",
    "Partikel",
    "Interjektion",
];

pub fn parse_entry(raw: String) -> DictionaryEntry {
    let tv_re = Regex::new(r"TYPISCHE VERBINDUNGEN\s+").unwrap();
    let syn_re = Regex::new(r"SYNONYME\s+").unwrap();
    let def_boundary_re = Regex::new(r"\.\s+[a-zäöüß]").unwrap();

    let tv_match = tv_re.find(&raw);
    let syn_match = syn_re.find(&raw);

    let head_end = tv_match
        .map(|m| m.start())
        .or_else(|| syn_match.map(|m| m.start()))
        .unwrap_or(raw.len());
    let head_segment = &raw[..head_end];

    let part_of_speech = head_segment.splitn(4, " | ").nth(2).and_then(|s| {
        let s = s.trim();
        POS_LABELS
            .iter()
            .find(|&&label| s.starts_with(label))
            .map(|&l| l.to_string())
    });

    let typical_connections = if let Some(tv) = tv_match {
        let body_end = syn_match.map(|m| m.start()).unwrap_or(raw.len());
        let body = raw[tv.end()..body_end].trim().trim_end_matches('.');
        body.split(", ")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        vec![]
    };

    let (synonyms, definition) = if let Some(syn) = syn_match {
        let syn_body = raw[syn.end()..].trim();

        if let Some(boundary) = def_boundary_re.find(syn_body) {
            let syn_text = syn_body[..boundary.start()].trim();
            let def_start = boundary.end() - 1;
            let def_block = syn_body[def_start..].trim();

            let synonyms: Vec<String> = syn_text
                .split("; ")
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            let definition = def_block
                .splitn(2, ": ")
                .next()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            (synonyms, definition)
        } else {
            let synonyms: Vec<String> = syn_body
                .split("; ")
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            (synonyms, None)
        }
    } else {
        (vec![], None)
    };

    DictionaryEntry {
        raw,
        part_of_speech,
        definition,
        translation: None,
        synonyms,
        typical_connections,
    }
}

/// Fetches an English translation gloss from the English Wiktionary REST API.
///
/// Returns up to three sense glosses joined with `"; "`, or `None` if the word
/// is not found, the network is unavailable, or the request times out (3 s).
/// Uppercases the first Unicode scalar (rest unchanged). Used when the REST title for a
/// lowercase lemma is a different page (e.g. `hund` vs noun `Hund` on English Wiktionary).
fn capitalize_first(s: &str) -> String {
    let mut it = s.chars();
    match it.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().chain(it).collect(),
    }
}

async fn fetch_wiktionary_definition_json(
    title: &str,
    instance_id: &str,
) -> Option<serde_json::Value> {
    let mut url =
        reqwest::Url::parse("https://en.wiktionary.org/api/rest_v1/page/definition").ok()?;
    // No trailing slash on the base — see comment in fetch path below.
    url.path_segments_mut().ok()?.push(title);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .user_agent(format!(
            "manki/{} instance_id/{}",
            env!("CARGO_PKG_VERSION"),
            instance_id
        ))
        .build()
        .ok()?;

    let body = client.get(url).send().await.ok()?.text().await.ok()?;
    serde_json::from_str(&body).ok()
}

fn german_gloss_from_definition_json(resp: &serde_json::Value) -> Option<String> {
    let defs = resp["de"]
        .as_array()?
        .first()?
        .get("definitions")?
        .as_array()?;

    let html_re = Regex::new(r"<[^>]+>").unwrap();
    let senses: Vec<String> = defs
        .iter()
        .take(3)
        .filter_map(|d| d["definition"].as_str())
        .map(|s| html_re.replace_all(s, "").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if senses.is_empty() {
        None
    } else {
        Some(senses.join("; "))
    }
}

fn push_title_candidate(out: &mut Vec<String>, s: String) {
    if !s.is_empty() && !out.iter().any(|x| x == &s) {
        out.push(s);
    }
}

/// Titles to try on English Wiktionary (page names are case-sensitive; lemmas differ by POS).
fn wiktionary_titles_for_query(trimmed: &str) -> Vec<String> {
    let mut titles = Vec::new();
    push_title_candidate(&mut titles, trimmed.to_string());
    push_title_candidate(&mut titles, capitalize_first(trimmed));
    let lower = trimmed.to_lowercase();
    push_title_candidate(&mut titles, lower.clone());
    push_title_candidate(&mut titles, capitalize_first(&lower));
    titles
}

pub async fn fetch_wiktionary_translation(word: &str, instance_id: &str) -> Option<String> {
    let w = word.trim();
    if w.is_empty() {
        return None;
    }

    for title in wiktionary_titles_for_query(w) {
        let Some(resp) = fetch_wiktionary_definition_json(&title, instance_id).await else {
            continue;
        };
        if let Some(gloss) = german_gloss_from_definition_json(&resp) {
            return Some(gloss);
        }
    }
    None
}

/// Development helper for `cargo run --example dictionary_smoke` (process main thread).
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub fn smoke_list_dictionary_catalog() -> Result<String, String> {
    let mut buf = vec![0u8; LOOKUP_BUF];
    let rc = unsafe { dcs_list_dictionaries(buf.as_mut_ptr() as *mut c_char, buf.len()) };
    if rc != 0 {
        return Err(format!(
            "dcs_list_dictionaries failed with code {rc} (1=no data, 2=args, 3=trunc, 9=exception)"
        ));
    }
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    Ok(String::from_utf8_lossy(&buf[..n]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalize_first_unicode() {
        assert_eq!(capitalize_first("hund"), "Hund");
        assert_eq!(capitalize_first("straße"), "Straße");
        assert_eq!(capitalize_first("Hund"), "Hund");
    }

    #[test]
    fn wiktionary_title_candidates_dedup() {
        assert_eq!(
            wiktionary_titles_for_query("hund"),
            vec!["hund".to_string(), "Hund".to_string()]
        );
        let t = wiktionary_titles_for_query("Hund");
        assert_eq!(t[0], "Hund");
        assert_eq!(t.len(), 2);
        assert!(t.contains(&"hund".to_string()));
    }

    #[test]
    fn parse_entry_extracts_pos_typical_and_synonyms() {
        let raw = "Haus | Haus | Substantiv, neutrum | Gebäude. TYPISCHE VERBINDUNGEN \
                   ein Haus, zum Haus SYNONYME Wohnung; Behausung";
        let e = parse_entry(raw.to_string());
        assert_eq!(e.part_of_speech.as_deref(), Some("Substantiv, neutrum"));
        assert_eq!(e.typical_connections, &["ein Haus", "zum Haus"]);
        assert_eq!(e.synonyms, vec!["Wohnung", "Behausung"]);
    }
}
