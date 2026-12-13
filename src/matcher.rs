//! Finding which entries explain a piece of error output.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::entry::{Database, Entry};

pub struct Match<'a> {
    pub entry: &'a Entry,
    /// Higher is better. Patterns matched dominate; matched length breaks ties,
    /// so a specific pattern beats a vague one.
    pub score: usize,
    pub captures: BTreeMap<String, String>,
}

/// Strip ANSI colour codes and normalise line endings.
pub fn clean(input: &str) -> String {
    static ANSI: OnceLock<Regex> = OnceLock::new();
    let ansi = ANSI.get_or_init(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07").unwrap());
    ansi.replace_all(input, "").replace("\r\n", "\n")
}

pub fn score_entry<'a>(entry: &'a Entry, text: &str) -> Option<Match<'a>> {
    let mut hits = 0;
    let mut length = 0;
    let mut captures = BTreeMap::new();
    for re in &entry.regexes {
        if let Some(caps) = re.captures(text) {
            hits += 1;
            length += caps.get(0).map_or(0, |m| m.len());
            for name in re.capture_names().flatten() {
                if let Some(m) = caps.name(name) {
                    captures.entry(name.to_string()).or_insert_with(|| m.as_str().to_string());
                }
            }
        }
    }
    (hits > 0).then(|| Match { entry, score: hits * 1000 + length.min(999), captures })
}

/// All matching entries, best first.
pub fn find<'a>(db: &'a Database, input: &str) -> Vec<Match<'a>> {
    let text = clean(input);
    let mut found: Vec<Match<'a>> = db.entries.iter().filter_map(|e| score_entry(e, &text)).collect();
    found.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.entry.front.id.cmp(&b.entry.front.id)));
    found
}

/// Replace `{name}` placeholders with captured values. Names the entry knows
/// about but that weren't captured become `<name>`; anything else is left alone,
/// so `${HOME}` or `{}` in code blocks survive.
pub fn fill(text: &str, entry: &Entry, captures: &BTreeMap<String, String>) -> String {
    let mut out = text.to_string();
    for name in entry.group_names() {
        let value = captures.get(&name).cloned().unwrap_or_else(|| format!("<{name}>"));
        out = out.replace(&format!("{{{name}}}"), &value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Entry;

    fn entry(id: &str, patterns: &[&str]) -> Entry {
        let pats: Vec<String> = patterns.iter().map(|p| format!("'{p}'")).collect();
        let src = format!(
            "+++\nid = \"{id}\"\ntitle = \"t\"\ntools = []\nmatch = [{}]\nexamples = ['x']\n+++\n## Fix\nport {{port}} ${{HOME}}\n",
            pats.join(", ")
        );
        Entry::parse("t/t.md", &src).unwrap()
    }

    #[test]
    fn strips_ansi() {
        assert_eq!(clean("\x1b[31merror\x1b[0m\r\n"), "error\n");
    }

    #[test]
    fn specific_beats_vague() {
        let db = Database {
            entries: vec![entry("t-vague", &["EADDRINUSE"]), entry("t-specific", &[r"listen EADDRINUSE: address already in use"])],
            errors: vec![],
        };
        let m = find(&db, "Error: listen EADDRINUSE: address already in use :::3000");
        assert_eq!(m[0].entry.front.id, "t-specific");
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn fills_known_placeholders_only() {
        let e = entry("t-port", &[r"in use :+(?P<port>\d+)"]);
        let m = score_entry(&e, "in use :::3000").unwrap();
        assert_eq!(m.captures["port"], "3000");
        assert_eq!(fill("port {port} ${HOME} {other}", &e, &m.captures), "port 3000 ${HOME} {other}");
        assert_eq!(fill("{port}", &e, &BTreeMap::new()), "<port>");
    }
}
