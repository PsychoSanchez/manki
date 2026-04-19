use crate::models::DictionaryEntry;
use regex::Regex;

#[cfg(target_os = "macos")]
use std::ffi::{c_char, CString};

/// Plain-text definitions from `native/dictionary_helper.m` (DictionaryServices; linked as static lib).
const LOOKUP_BUF: usize = 2 * 1024 * 1024;

#[cfg(target_os = "macos")]
extern "C" {
    fn dcs_lookup_de(word: *const c_char, out: *mut c_char, out_len: usize) -> i32;
    fn dcs_lookup_ge(word: *const c_char, out: *mut c_char, out_len: usize) -> i32;
    fn dcs_list_dictionaries(out: *mut c_char, out_len: usize) -> i32;
}

#[cfg(target_os = "macos")]
fn run_lookup_de(word: &str) -> Option<String> {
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
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(target_os = "macos")]
fn run_lookup_ge(word: &str) -> Option<String> {
    let cword = CString::new(word).ok()?;
    let mut buf = vec![0u8; LOOKUP_BUF];
    let rc = unsafe {
        dcs_lookup_ge(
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
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(not(target_os = "macos"))]
fn run_lookup_de(_word: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
fn run_lookup_ge(_word: &str) -> Option<String> {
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

const EN_POS_LABELS: &[&str] = &[
    "transitive verb",
    "intransitive verb",
    "reflexive verb",
    "adjective",
    "adverb",
    "feminine noun",
    "masculine noun",
    "neuter noun",
    "noun",
    "preposition",
    "conjunction",
    "particle",
];

/// First whitespace-delimited token of `s` (after trim), and the rest.
fn first_token_rest(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    let i = s.find(char::is_whitespace)?;
    Some((&s[..i], s[i..].trim_start()))
}

/// Oxford sense line may start with `A ` / `B ` before the English POS label.
fn strip_leading_sense_letter(s: &str) -> &str {
    let t = s.trim_start();
    let mut it = t.char_indices();
    let Some((_, ch)) = it.next() else {
        return t;
    };
    if !ch.is_ascii_uppercase() {
        return t;
    }
    let Some((_, sp)) = it.next() else {
        return t;
    };
    if sp != ' ' {
        return t;
    }
    it.as_str().trim_start()
}

/// Strips a leading sub-sense index like `1 ` or `2. ` after the POS.
fn strip_leading_sense_number(s: &str) -> &str {
    let t = s.trim_start();
    let mut i = 0usize;
    let b = t.as_bytes();
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return t;
    }
    if i < b.len() && (b[i] == b'.' || b[i] == b')') {
        i += 1;
    }
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    t[i..].trim_start()
}

/// Oxford often returns `lemma <POS> gloss…` with no ` | ` separators; older layouts use pipes.
fn extract_ge_translation(ge_text: &str, lemma: &str) -> Option<String> {
    let before_examples = ge_text.split('▸').next()?.trim();

    let body = if before_examples.contains(" | ") {
        before_examples
            .splitn(4, " | ")
            .nth(2)
            .unwrap_or(before_examples)
            .trim()
    } else {
        before_examples
    };

    let after_lemma = if let Some((first, rest)) = first_token_rest(body) {
        if first.to_lowercase() == lemma.to_lowercase() {
            rest
        } else {
            body
        }
    } else {
        body
    };

    let mut result = strip_leading_sense_letter(after_lemma);

    let mut labels: Vec<&str> = EN_POS_LABELS.iter().copied().collect();
    labels.sort_by_key(|s| usize::MAX.saturating_sub(s.len()));

    for &pos in &labels {
        if let Some(stripped) = result.strip_prefix(pos) {
            result = stripped.trim_start();
            break;
        }
    }

    result = strip_leading_sense_number(result);

    let result = result.trim_end_matches(';').trim().to_string();
    if result.is_empty() { None } else { Some(result) }
}

fn parse_entry(raw: String) -> DictionaryEntry {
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

pub fn lookup_word(word: &str) -> Result<DictionaryEntry, String> {
    // DE lookup is required — its failure is the user-visible error.
    // DictionaryServices must run on the main thread (see native/dictionary_helper.m); do not offload GE.
    let de_text = run_lookup_de(word)
        .ok_or_else(|| format!("No definition found for '{word}'"))?;

    let mut entry = parse_entry(de_text);

    // GE result is optional: if lookup fails or the dictionary isn't active, translation stays None.
    if let Some(ge_text) = run_lookup_ge(word) {
        entry.translation = extract_ge_translation(&ge_text, word);
    }

    Ok(entry)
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
    fn extract_ge_translation_strips_pos_and_example() {
        let s = "aussuchen | aussuchen | transitive verb to pick out; to choose ▸ ein Kleid ~";
        assert_eq!(
            extract_ge_translation(s, "aussuchen").as_deref(),
            Some("to pick out; to choose")
        );
    }

    #[test]
    fn extract_ge_translation_feminine_noun() {
        let s = "Katze | Katze | feminine noun cat ▸ die ~";
        assert_eq!(
            extract_ge_translation(s, "Katze").as_deref(),
            Some("cat")
        );
    }

    /// Oxford German Dictionary often uses `lemma <POS> gloss` without ` | ` delimiters.
    #[test]
    fn extract_ge_oxford_plain_line() {
        let s = "aussuchen transitive verb choose; pick";
        assert_eq!(
            extract_ge_translation(s, "aussuchen").as_deref(),
            Some("choose; pick")
        );
    }

    #[test]
    fn extract_ge_oxford_sense_letter_and_number() {
        let s = "suchen A transitive verb 1 look for; (intensiver) search for";
        assert_eq!(
            extract_ge_translation(s, "suchen").as_deref(),
            Some("look for; (intensiver) search for")
        );
    }

    /// Representative Oxford-style GE lines (fixtures, not live dictionary calls).
    #[test]
    fn extract_ge_fixture_words() {
        let cases = [
            (
                "gehen B intransitive verb 1 go; walk; leave ▸ …",
                "gehen",
                "go; walk; leave",
            ),
            (
                "Haus neuter noun house; home ▸ das ~",
                "Haus",
                "house; home",
            ),
            (
                "Wasser A neuter noun water ▸ ~-waage",
                "Wasser",
                "water",
            ),
            (
                "helfen transitive verb help; assist ▸ jdm ~",
                "helfen",
                "help; assist",
            ),
            (
                "denken intransitive verb 1 think; consider ▸ an etw(Akk) ~",
                "denken",
                "think; consider",
            ),
            (
                "suchen transitive verb 2 seek; try to obtain",
                "suchen",
                "seek; try to obtain",
            ),
            (
                "suchen | suchen | A transitive verb 1 look for ▸ …",
                "suchen",
                "look for",
            ),
            (
                "Glück | Glück | neuter noun luck; happiness ▸ ~ haben",
                "Glück",
                "luck; happiness",
            ),
        ];
        for (text, lemma, want) in cases {
            assert_eq!(
                extract_ge_translation(text, lemma).as_deref(),
                Some(want),
                "lemma={lemma:?} text={text:?}"
            );
        }
    }

    #[test]
    fn parse_entry_extracts_pos_typical_and_synonyms() {
        // No ". ␣a" synonym tail — entire block is synonyms (see def_boundary_re in parse_entry).
        let raw = "Haus | Haus | Substantiv, neutrum | Gebäude. TYPISCHE VERBINDUNGEN \
                   ein Haus, zum Haus SYNONYME Wohnung; Behausung";
        let e = parse_entry(raw.to_string());
        assert_eq!(e.part_of_speech.as_deref(), Some("Substantiv, neutrum"));
        assert_eq!(e.typical_connections, &["ein Haus", "zum Haus"]);
        assert_eq!(e.synonyms, vec!["Wohnung", "Behausung"]);
    }
}
